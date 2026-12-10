use super::args::{GlobalOptions, OutputArgs, SelectArgs};
use super::suggest::closest_match;
use crate::baseline::Baseline;
use crate::config::{CliOptions, Config};
use crate::git;
use crate::model::{ScanResult, default_tag_names};
use crate::parser::{ParserOptions, TodoParser};
use crate::render::{OutputFormat, PrintOptions, Printer};
use crate::scanner::{ScanOptions, Scanner};
use anyhow::{Context, Result, bail};
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};
use std::cell::Cell;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub struct Pipeline {
    pub path: PathBuf,
    pub config: Config,
    pub scan_options: ScanOptions,
    scanner: Scanner,
    refinements: Refinements,
    tag_typos: Vec<(String, String)>,
    tag_typos_reported: Cell<bool>,
}

impl Pipeline {
    pub fn new(select: &SelectArgs, global: &GlobalOptions, blame: bool) -> Result<Self> {
        let path = select.path.clone().unwrap_or_else(|| PathBuf::from("."));
        let path = path.canonicalize().with_context(|| {
            format!(
                "Failed to resolve path: {}. Check that it exists and you have permission to read it.",
                path.display()
            )
        })?;

        let mut config = Config::load_or_default(&path, global.config.as_deref())?;
        let known_tags = normalize_tags(&[config.tags.clone(), default_tag_names()].concat());
        config.merge_with_cli(CliOptions {
            tags: select.tags.clone(),
            include: select.include.clone(),
            exclude: select.exclude.clone(),
            no_color: global.no_color,
            ignore_case: select.ignore_case,
            no_require_colon: select.no_require_colon,
        });
        config.tags = normalize_tags(&config.tags);
        let tag_typos = tag_typos(select.tags.as_deref().unwrap_or_default(), &known_tags);

        let parser = TodoParser::new(
            &config.tags,
            ParserOptions {
                ignore_case: config.ignore_case,
                require_colon: config.require_colon,
                custom_pattern: config.custom_pattern.as_deref(),
            },
        )?;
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
            tag_typos,
            tag_typos_reported: Cell::new(false),
        })
    }

    pub fn run(&self, quiet: bool) -> Result<ScanResult> {
        let mut result = scan_with_progress(&self.scanner, &self.path, show_progress(quiet))?;
        self.refinements.apply(&mut result)?;
        if !quiet && !self.tag_typos_reported.replace(true) {
            self.report_tag_typos(&result);
        }
        Ok(result)
    }

    fn report_tag_typos(&self, result: &ScanResult) {
        for (tag, suggestion) in &self.tag_typos {
            if !result.summary.tag_counts.contains_key(tag.as_str()) {
                eprintln!("No matches for tag '{tag}' (did you mean '{suggestion}'?)");
            }
        }
    }

    pub fn printer(
        &self,
        output: &OutputArgs,
        default: OutputFormat,
        quiet: bool,
    ) -> Result<Printer> {
        let format = output
            .format
            .map(OutputFormat::from)
            .or(self.config.format)
            .unwrap_or(default);
        if output.group_by_tag && format != OutputFormat::Tree {
            bail!(
                "--group-by-tag only applies to the tree format, but the output format is {}",
                format.name()
            );
        }
        let colored = !self.config.no_color;
        Ok(Printer::new(PrintOptions {
            format,
            colored,
            full_paths: false,
            clickable_links: colored,
            base_path: Some(output_base(format, &self.path)),
            show_summary: !quiet && format.is_human(),
            group_by_tag: output.group_by_tag,
        }))
    }
}

pub fn print_result(printer: &Printer, result: &ScanResult, quiet: bool) -> Result<()> {
    if quiet && result.is_empty() && printer.format().is_human() {
        return Ok(());
    }
    printer.print(result)?;
    Ok(())
}

fn is_ci() -> bool {
    match std::env::var("CI") {
        Ok(value) => !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false"),
        Err(_) => false,
    }
}

fn normalize_tags(tags: &[String]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    tags.iter()
        .map(|tag| tag.trim().to_uppercase())
        .filter(|tag| !tag.is_empty() && seen.insert(tag.clone()))
        .collect()
}

fn tag_typos(requested: &[String], known: &[String]) -> Vec<(String, String)> {
    normalize_tags(requested)
        .into_iter()
        .filter(|tag| !known.contains(tag))
        .filter_map(|tag| {
            let suggestion = closest_match(&tag, known.iter().map(String::as_str))?.to_string();
            Some((tag, suggestion))
        })
        .collect()
}

struct Refinements {
    root: PathBuf,
    since: Option<String>,
    baseline: Option<Baseline>,
    blame: bool,
}

impl Refinements {
    fn new(select: &SelectArgs, blame: bool, root: &Path) -> Result<Self> {
        Ok(Self {
            root: root.to_path_buf(),
            since: select.since.clone(),
            baseline: select.baseline.as_deref().map(Baseline::load).transpose()?,
            blame,
        })
    }

    fn apply(&self, result: &mut ScanResult) -> Result<()> {
        if let Some(since) = &self.since {
            let changed = git::Repo::discover(&self.root)?.changed_lines(since)?;
            result.retain(|path, item| changed.contains(path, item.line));
        }
        if let Some(baseline) = &self.baseline {
            baseline.subtract(result, &self.root);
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
        git::Repo::discover(root)
            .map(|repo| repo.root().to_path_buf())
            .unwrap_or_else(|_| base.to_path_buf())
    } else {
        root.to_path_buf()
    }
}

fn show_progress(quiet: bool) -> bool {
    !quiet && !is_ci() && io::stderr().is_terminal()
}

fn scan_with_progress(scanner: &Scanner, path: &Path, enabled: bool) -> Result<ScanResult> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn tag_typos_suggests_the_closest_known_tag() {
        let typos = tag_typos(&tags(&["fixm", "TODO"]), &tags(&["TODO", "FIXME"]));
        assert_eq!(typos, vec![("FIXM".to_string(), "FIXME".to_string())]);
    }

    #[test]
    fn tag_typos_ignores_new_tags_with_no_close_match() {
        assert!(tag_typos(&tags(&["SECURITY"]), &tags(&["TODO", "FIXME"])).is_empty());
    }
}
