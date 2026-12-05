pub mod completions;
pub mod init;
pub mod list;
pub mod man;
pub mod scan;
pub mod stats;
pub mod tags;
pub mod watch;

use crate::app::cli::{GlobalOptions, OutputArgs, SelectArgs};
use crate::todo_tree::baseline::Baseline;
use crate::todo_tree::config::{CliOptions, Config};
use crate::todo_tree::core::ScanResult;
use crate::todo_tree::git;
use crate::todo_tree::parser::TodoParser;
use crate::todo_tree::printer::{OutputFormat, PrintOptions, Printer};
use crate::todo_tree::scanner::{ScanOptions, Scanner};
use anyhow::{Context, Result};
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};
use std::fmt;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct FailOnMatched {
    pub count: usize,
    pub tags: Vec<String>,
}

impl fmt::Display for FailOnMatched {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "found {} {} matching --fail-on {}",
            self.count,
            if self.count == 1 { "item" } else { "items" },
            self.tags.join(",")
        )
    }
}

impl std::error::Error for FailOnMatched {}

pub(crate) fn check_fail_on(result: &ScanResult, fail_on: Option<&[String]>) -> Result<()> {
    let Some(tags) = fail_on else {
        return Ok(());
    };

    let count = result
        .all_items()
        .iter()
        .filter(|(_, item)| tags.iter().any(|t| t.eq_ignore_ascii_case(&item.tag)))
        .count();

    if count > 0 {
        return Err(FailOnMatched {
            count,
            tags: tags.to_vec(),
        }
        .into());
    }

    Ok(())
}

pub(crate) struct Pipeline {
    pub path: PathBuf,
    pub config: Config,
    pub scan_options: ScanOptions,
    scanner: Scanner,
    refinements: Refinements,
}

impl Pipeline {
    pub(crate) fn new(
        select: &SelectArgs,
        global: &GlobalOptions,
        json: bool,
        flat: bool,
        blame: bool,
    ) -> Result<Self> {
        let path = select.path.clone().unwrap_or_else(|| PathBuf::from("."));
        let path = path.canonicalize().with_context(|| {
            format!(
                "Failed to resolve path: {}. Check that it exists and you have permission to read it.",
                path.display()
            )
        })?;

        let mut config = Config::load_or_default(&path, global.config.as_deref())?;
        config.merge_with_cli(CliOptions {
            tags: select.tags.clone(),
            include: select.include.clone(),
            exclude: select.exclude.clone(),
            json,
            flat,
            no_color: global.no_color,
            ignore_case: select.ignore_case,
            no_require_colon: select.no_require_colon,
        });
        config.tags = normalize_tags(&config.tags);

        let parser = TodoParser::with_options(
            &config.tags,
            !config.ignore_case,
            config.require_colon,
            config.custom_pattern.as_deref(),
        );
        let scan_options = ScanOptions {
            include: config.include.clone(),
            exclude: config.exclude.clone(),
            max_depth: select.depth.unwrap_or(0),
            follow_links: select.follow_links,
            hidden: select.hidden,
            threads: 0,
            respect_gitignore: true,
        };
        let refinements = Refinements::new(select, blame, &path)?;

        Ok(Self {
            scanner: Scanner::new(parser, scan_options.clone()),
            scan_options,
            path,
            config,
            refinements,
        })
    }

    pub(crate) fn run(&self, quiet: bool) -> Result<ScanResult> {
        let mut result = scan_with_progress(&self.scanner, &self.path, show_progress(quiet))?;
        self.refinements.apply(&mut result)?;
        Ok(result)
    }
}

fn normalize_tags(tags: &[String]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    tags.iter()
        .map(|tag| tag.trim().to_uppercase())
        .filter(|tag| !tag.is_empty() && seen.insert(tag.clone()))
        .collect()
}

pub(crate) fn resolve_format(
    output: &OutputArgs,
    config: &Config,
    default: OutputFormat,
) -> OutputFormat {
    match output.format {
        Some(format) => format.into(),
        None if config.json => OutputFormat::Json,
        None if config.flat || output.plain => OutputFormat::Flat,
        None if is_ci() => OutputFormat::Json,
        None => default,
    }
}

pub(crate) fn print_options(
    output: &OutputArgs,
    pipeline: &Pipeline,
    format: OutputFormat,
    quiet: bool,
) -> PrintOptions {
    let colored = !pipeline.config.no_color && !output.plain;
    PrintOptions {
        format,
        colored,
        full_paths: false,
        clickable_links: colored,
        base_path: Some(output_base(format, &pipeline.path)),
        show_summary: !quiet && format.is_human(),
        group_by_tag: output.group_by_tag,
    }
}

struct Refinements {
    root: PathBuf,
    since: Option<String>,
    baseline: Option<Baseline>,
    blame: bool,
}

impl Refinements {
    fn new(select: &SelectArgs, blame: bool, root: &Path) -> Result<Self> {
        let baseline = select.baseline.as_deref().map(Baseline::load).transpose()?;
        let refinements = Self {
            root: root.to_path_buf(),
            since: select.since.clone(),
            baseline,
            blame,
        };
        refinements.added_lines()?;
        Ok(refinements)
    }

    fn added_lines(&self) -> Result<Option<git::AddedLines>> {
        self.since
            .as_deref()
            .map(|since| git::added_lines(&self.root, since))
            .transpose()
            .map_err(Into::into)
    }

    fn apply(&self, result: &mut ScanResult) -> Result<()> {
        if let Some(added) = self.added_lines()? {
            result.retain(|path, item| git::is_added(&added, path, item.line));
        }
        if let Some(baseline) = &self.baseline {
            let options = PrintOptions {
                base_path: Some(self.root.clone()),
                ..PrintOptions::default()
            };
            baseline.subtract(result, &options);
        }
        if self.blame {
            git::blame_result(result);
        }
        Ok(())
    }
}

fn output_base(format: OutputFormat, root: &Path) -> PathBuf {
    let base = if root.is_file() {
        root.parent().unwrap_or(root)
    } else {
        root
    };
    if format == OutputFormat::Sarif {
        git::toplevel(root).unwrap_or_else(|| base.to_path_buf())
    } else {
        root.to_path_buf()
    }
}

pub(crate) fn print_result(
    printer: &Printer,
    result: &ScanResult,
    format: OutputFormat,
    quiet: bool,
) -> Result<()> {
    if quiet && result.is_empty() && format.is_human() {
        return Ok(());
    }
    printer.print(result)?;
    Ok(())
}

pub(crate) fn is_ci() -> bool {
    match std::env::var("CI") {
        Ok(value) => !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false"),
        Err(_) => false,
    }
}

pub(crate) fn show_progress(quiet: bool) -> bool {
    !quiet && !is_ci() && io::stderr().is_terminal()
}

pub(crate) fn scan_with_progress(
    scanner: &Scanner,
    path: &Path,
    enabled: bool,
) -> Result<ScanResult> {
    if !enabled {
        return Ok(scanner.scan(path)?);
    }

    std::thread::scope(|scope| {
        let handle = scope.spawn(|| scanner.scan(path));
        let start = Instant::now();
        let spinner = ProgressBar::hidden();

        while !handle.is_finished() {
            std::thread::sleep(Duration::from_millis(50));
            if spinner.is_hidden() && start.elapsed() >= Duration::from_secs(1) {
                spinner.set_draw_target(ProgressDrawTarget::stderr());
                spinner.set_style(
                    ProgressStyle::with_template("{spinner} Scanning {msg}... {elapsed}")
                        .expect("valid progress template"),
                );
                spinner.set_message(path.display().to_string());
                spinner.enable_steady_tick(Duration::from_millis(100));
            }
        }

        spinner.finish_and_clear();
        Ok(handle.join().expect("scan thread panicked")?)
    })
}
