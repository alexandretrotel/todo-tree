//! `tt watch`: scans once, then re-scans and reprints on relevant file
//! changes until interrupted.

use super::{is_ci, print_result, scan_with_progress, show_progress};
use crate::app::cli;
use color_eyre::eyre::{Result, WrapErr};
use ignore::Match;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use ignore::overrides::{Override, OverrideBuilder};
use notify_debouncer_mini::notify::RecursiveMode;
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, new_debouncer};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;
use todo_tree::config::{CliOptions, Config};
use todo_tree::parser::TodoParser;
use todo_tree::printer::{OutputFormat, PrintOptions, Printer};
use todo_tree::scanner::{ScanOptions, Scanner};

/// Runs `tt watch`: resolves config and scan options, performs an initial
/// scan, then blocks watching `path` for file-system changes, re-scanning
/// and reprinting whenever a change survives [`EventFilter`].
pub fn run(args: cli::WatchArgs, global: &cli::GlobalOptions) -> Result<()> {
    let scan_args = args.scan;
    let path = scan_args.path.clone().unwrap_or_else(|| PathBuf::from("."));
    let path = path.canonicalize().wrap_err_with(|| {
        format!(
            "Failed to resolve path: {}. Check that it exists and you have permission to read it.",
            path.display()
        )
    })?;

    let mut config = Config::load_or_default(&path, global.config.as_deref())?;
    config.merge_with_cli(CliOptions {
        tags: scan_args.tags.clone(),
        include: scan_args.include.clone(),
        exclude: scan_args.exclude.clone(),
        json: scan_args.json,
        flat: scan_args.flat,
        no_color: global.no_color,
        ignore_case: scan_args.ignore_case,
        no_require_colon: scan_args.no_require_colon,
    });

    let case_sensitive = !scan_args.ignore_case && !config.ignore_case;
    let require_colon = if scan_args.no_require_colon {
        false
    } else {
        config.require_colon
    };

    let parser = TodoParser::with_options(
        &config.tags,
        case_sensitive,
        require_colon,
        config.custom_pattern.as_deref(),
    );

    let scan_options = ScanOptions {
        include: config.include.clone(),
        exclude: config.exclude.clone(),
        max_depth: scan_args.depth.unwrap_or(0),
        follow_links: scan_args.follow_links,
        hidden: scan_args.hidden,
        threads: 0,
        respect_gitignore: true,
    };

    // Built once and reused across every re-scan for this `tt watch`
    // session: rebuilding the parser/overrides/matcher per file-change
    // event would undo the point of caching them.
    let filter = EventFilter::build(&path, &scan_options)?;
    let scanner = Scanner::new(parser, scan_options);

    let format = if scan_args.json {
        OutputFormat::Json
    } else if scan_args.flat || scan_args.plain {
        OutputFormat::Flat
    } else if is_ci() {
        OutputFormat::Json
    } else {
        OutputFormat::Tree
    };

    let colored = !global.no_color && !scan_args.plain;
    let print_options = PrintOptions {
        format,
        colored,
        show_line_numbers: true,
        full_paths: false,
        clickable_links: colored,
        base_path: Some(path.clone()),
        show_summary: !global.quiet && format != OutputFormat::Json,
        group_by_tag: scan_args.group_by_tag,
    };
    let printer = Printer::new(print_options);

    rescan(
        &scanner,
        &path,
        scan_args.sort,
        &printer,
        format,
        global.quiet,
    )?;

    let (tx, rx) = mpsc::channel::<DebounceEventResult>();
    let mut debouncer = new_debouncer(Duration::from_millis(args.debounce_ms), tx)
        .wrap_err("Failed to start file watcher")?;
    debouncer
        .watcher()
        .watch(&path, RecursiveMode::Recursive)
        .wrap_err_with(|| format!("Failed to watch {}", path.display()))?;

    if !global.quiet {
        eprintln!(
            "Watching {} for changes (Ctrl+C to stop)...",
            path.display()
        );
    }

    // Consecutive identical watch errors (e.g. a permission error firing on
    // every debounced event from the same directory) are collapsed into one
    // line with a repeat count instead of spamming the same message.
    let mut last_watch_error: Option<String> = None;
    let mut repeat_count = 0u32;

    for result in rx {
        match result {
            Ok(batch) => {
                let should_rescan = match batch {
                    DebouncedEventBatch::Events(events) => {
                        events.iter().any(|event| filter.is_relevant(&event.path))
                    }
                    DebouncedEventBatch::Rescan => true,
                    _ => false,
                };
                if should_rescan {
                    rescan(
                        &scanner,
                        &path,
                        scan_args.sort,
                        &printer,
                        format,
                        global.quiet,
                    )?;
                }
            }
            Err(err) => {
                let message = err.to_string();
                if last_watch_error.as_deref() == Some(message.as_str()) {
                    repeat_count += 1;
                    eprint!("\rWatch error: {message} (x{})", repeat_count + 1);
                    io::stderr().flush().ok();
                } else {
                    if repeat_count > 0 {
                        eprintln!();
                    }
                    eprintln!("Watch error: {message}");
                    last_watch_error = Some(message);
                    repeat_count = 0;
                }
            }
        }
    }

    Ok(())
}

/// Scans `path` with `scanner`, sorts the result by `sort`, and prints it
/// with `printer`. Called once up front (with `progress` typically enabled,
/// since the first scan of a large tree has nothing else to show for it
/// yet) and again after every relevant file-change event (with `progress`
/// off, since those re-scans reuse cached overrides and are expected to be
/// fast).
fn rescan(
    scanner: &Scanner,
    path: &Path,
    sort: cli::SortOrder,
    printer: &Printer,
    format: OutputFormat,
    quiet: bool,
) -> Result<()> {
    let mut result = scan_with_progress(scanner, path, show_progress(quiet))?;
    result.sort_by(sort.into());
    print_result(printer, &result, format, quiet)
}

/// Filters raw filesystem-change paths through the same `.gitignore` and
/// `--include`/`--exclude` rules [`Scanner`] uses, so a re-scan is only
/// triggered for paths that could actually change scan output (`notify`
/// itself has no concept of `.gitignore`).
struct EventFilter {
    /// The directory being watched; paths outside it are treated as
    /// relevant unconditionally (see [`EventFilter::is_relevant`]).
    root: PathBuf,
    /// `.gitignore` rules rooted at `root`, or an empty matcher if
    /// `ScanOptions::respect_gitignore` was `false`.
    gitignore: Gitignore,
    /// `--include`/`--exclude` matcher, or `None` if neither was set.
    overrides: Option<Override>,
    /// Mirrors `ScanOptions::hidden`: whether dotfiles/dot-directories
    /// should be treated as relevant despite being hidden.
    hidden: bool,
}

impl EventFilter {
    /// Builds a filter from the same `.gitignore`/include/exclude/hidden
    /// rules as `options`, so filesystem events are judged relevant by the
    /// same criteria a scan would use to include or skip a path.
    fn build(root: &Path, options: &ScanOptions) -> Result<Self> {
        let gitignore = if options.respect_gitignore {
            let mut builder = GitignoreBuilder::new(root);
            builder.add(root.join(".gitignore"));
            builder
                .build()
                .wrap_err("Failed to build .gitignore matcher")?
        } else {
            Gitignore::empty()
        };

        let overrides = if !options.include.is_empty() || !options.exclude.is_empty() {
            let mut builder = OverrideBuilder::new(root);
            for pattern in &options.include {
                builder
                    .add(pattern)
                    .wrap_err_with(|| format!("Invalid include pattern: {}", pattern))?;
            }
            for pattern in &options.exclude {
                let exclude_pattern = format!("!{}", pattern);
                builder
                    .add(&exclude_pattern)
                    .wrap_err_with(|| format!("Invalid exclude pattern: {}", pattern))?;
            }
            Some(builder.build()?)
        } else {
            None
        };

        Ok(Self {
            root: root.to_path_buf(),
            gitignore,
            overrides,
            hidden: options.hidden,
        })
    }

    /// Whether a change at `path` could affect scan output, and so should
    /// trigger a re-scan.
    fn is_relevant(&self, path: &Path) -> bool {
        // `matched_path_or_any_parents` panics on a path outside the
        // matcher's root; fail open (treat as relevant) rather than crash
        // the watch loop over one stray event.
        if !path.starts_with(&self.root) {
            return true;
        }

        if !self.hidden && is_hidden(&self.root, path) {
            return false;
        }

        let is_dir = path.is_dir();

        // `matched_path_or_any_parents` (not `matched`) so a change inside
        // an ignored directory (e.g. `target/`) is caught even though the
        // `.gitignore` rule ("target/") only names the directory itself,
        // not the file changed within it.
        if self
            .gitignore
            .matched_path_or_any_parents(path, is_dir)
            .is_ignore()
        {
            return false;
        }

        if let Some(overrides) = &self.overrides
            && matches!(overrides.matched(path, is_dir), Match::Ignore(_))
        {
            return false;
        }

        true
    }
}

/// Whether any path component between `root` and `path` starts with `.`.
fn is_hidden(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .any(|component| {
            component
                .as_os_str()
                .to_str()
                .is_some_and(|name| name.starts_with('.'))
        })
}
