use super::{Pipeline, print_options, print_result, resolve_format};
use crate::app::cli;
use crate::todo_tree::printer::{OutputFormat, Printer};
use crate::todo_tree::scanner::ScanOptions;
use anyhow::{Context, Result};
use ignore::Match;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use ignore::overrides::{Override, OverrideBuilder};
use notify_debouncer_mini::notify::RecursiveMode;
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, new_debouncer};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

pub fn run(args: cli::WatchArgs, global: &cli::GlobalOptions) -> Result<()> {
    let output = &args.output;
    let pipeline = Pipeline::new(
        &args.select,
        global,
        output.json,
        output.flat,
        output.wants_blame(),
    )?;
    let path = pipeline.path.clone();

    let filter = EventFilter::build(&path, &pipeline.scan_options)?;
    let format = resolve_format(output, &pipeline.config, OutputFormat::Tree);
    let printer = Printer::new(print_options(output, &pipeline, format, global.quiet));
    let session = Session {
        pipeline,
        sort: output.sort,
        printer,
        format,
        quiet: global.quiet,
    };

    session.rescan()?;

    let (tx, rx) = mpsc::channel::<DebounceEventResult>();
    let mut debouncer = new_debouncer(Duration::from_millis(args.debounce_ms), tx)
        .context("Failed to start file watcher")?;
    debouncer
        .watcher()
        .watch(&path, RecursiveMode::Recursive)
        .with_context(|| format!("Failed to watch {}", path.display()))?;

    if !global.quiet {
        eprintln!(
            "Watching {} for changes (Ctrl+C to stop)...",
            path.display()
        );
    }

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
                    session.rescan()?;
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

struct Session {
    pipeline: Pipeline,
    sort: cli::SortOrder,
    printer: Printer,
    format: OutputFormat,
    quiet: bool,
}

impl Session {
    fn rescan(&self) -> Result<()> {
        let mut result = self.pipeline.run(self.quiet)?;
        result.sort_by(self.sort.into());
        print_result(&self.printer, &result, self.format, self.quiet)
    }
}

struct EventFilter {
    root: PathBuf,
    gitignore: Gitignore,
    overrides: Option<Override>,
    hidden: bool,
}

impl EventFilter {
    fn build(root: &Path, options: &ScanOptions) -> Result<Self> {
        let gitignore = if options.respect_gitignore {
            let mut builder = GitignoreBuilder::new(root);
            builder.add(root.join(".gitignore"));
            builder
                .build()
                .context("Failed to build .gitignore matcher")?
        } else {
            Gitignore::empty()
        };

        let overrides = if !options.include.is_empty() || !options.exclude.is_empty() {
            let mut builder = OverrideBuilder::new(root);
            for pattern in &options.include {
                builder
                    .add(pattern)
                    .with_context(|| format!("Invalid include pattern: {}", pattern))?;
            }
            for pattern in &options.exclude {
                let exclude_pattern = format!("!{}", pattern);
                builder
                    .add(&exclude_pattern)
                    .with_context(|| format!("Invalid exclude pattern: {}", pattern))?;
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

    fn is_relevant(&self, path: &Path) -> bool {
        if !path.starts_with(&self.root) {
            return true;
        }

        if !self.hidden && is_hidden(&self.root, path) {
            return false;
        }

        let is_dir = path.is_dir();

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
