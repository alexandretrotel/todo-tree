pub mod completions;
pub mod init;
pub mod list;
pub mod man;
pub mod scan;
pub mod stats;
pub mod tags;
pub mod watch;

use crate::app::cli::{ScanArgs, SortOrder};
use anyhow::Result;
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};
use std::fmt;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use todo_tree::baseline::Baseline;
use todo_tree::config::Config;
use todo_tree::core::ScanResult;
use todo_tree::git;
use todo_tree::printer::{OutputFormat, PrintOptions, Printer};
use todo_tree::scanner::Scanner;

/// Returned when `--fail-on` matched at least one item; maps to exit code 5.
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

/// Fails with [`FailOnMatched`] if `result` contains any item whose tag is
/// in `fail_on` (case-insensitive).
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

/// Output format for a scan: an explicit `--format` wins, then JSON, then
/// flat (from flags, `.todorc`, or `TODO_TREE_*`, already merged into
/// `config`), then JSON under CI, else a tree.
pub(crate) fn resolve_format(args: &ScanArgs, config: &Config) -> OutputFormat {
    match args.format {
        Some(format) => format.into(),
        None if config.json => OutputFormat::Json,
        None if config.flat || args.plain => OutputFormat::Flat,
        None if is_ci() => OutputFormat::Json,
        None => OutputFormat::Tree,
    }
}

/// Post-scan steps driven by `--since`, `--baseline`, and `--blame`.
pub(crate) struct Refinements {
    root: PathBuf,
    since: Option<String>,
    baseline: Option<Baseline>,
    blame: bool,
}

impl Refinements {
    /// Validates and loads what `args` asks for (e.g. reads the baseline).
    pub(crate) fn new(args: &ScanArgs, root: &Path) -> Result<Self> {
        let baseline = args.baseline.as_deref().map(Baseline::load).transpose()?;
        let refinements = Self {
            root: root.to_path_buf(),
            since: args.since.clone(),
            baseline,
            blame: args.blame || args.sort == SortOrder::Age,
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

    /// Applies the refinements to a fresh scan result. Lines added since
    /// the ref are recomputed each time, so `watch` sees new edits.
    pub(crate) fn apply(&self, result: &mut ScanResult) -> Result<()> {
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

/// The base path printed paths are relative to: the git repository root
/// for SARIF (so code scanning can place results), else the scanned path.
pub(crate) fn output_base(format: OutputFormat, root: &Path) -> PathBuf {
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

/// Prints `result`, except that `--quiet` suppresses the "No TODO items
/// found." line for non-JSON output.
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

/// Detects a CI environment via the conventional `CI` env var, set by
/// GitHub Actions, GitLab CI, CircleCI, Travis CI, and most other
/// providers. An explicit `--json`/`--flat` flag always takes precedence
/// over this; it only decides the *default* output format when the user
/// hasn't picked one, so CI logs come out machine-readable by default.
pub(crate) fn is_ci() -> bool {
    match std::env::var("CI") {
        Ok(value) => !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false"),
        Err(_) => false,
    }
}

/// Whether a progress indicator should be shown for the current invocation:
/// stderr must be a TTY (so it doesn't land in redirected/piped output) and
/// this must not be a CI run (which wants quiet, log-friendly output).
pub(crate) fn show_progress(quiet: bool) -> bool {
    !quiet && !is_ci() && io::stderr().is_terminal()
}

/// Runs `scanner.scan(path)`, showing a spinner on stderr (cleared before
/// returning) if the scan is still running after a second.
/// A silent multi-second scan on a large tree is otherwise indistinguishable
/// from a hang, which the guide calls out directly: print within 100ms or
/// show progress for anything that can take over a second.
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
