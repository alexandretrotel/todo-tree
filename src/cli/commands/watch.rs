use crate::cli::args::{GlobalOptions, WatchArgs};
use crate::cli::pipeline::{Pipeline, print_result};
use crate::domain::OutputFormat;
use crate::domain::SortOrder;
use crate::output::Printer;
use anyhow::{Context, Result, bail};
use notify_debouncer_mini::notify::RecursiveMode;
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, new_debouncer};
use std::io::{self, Write};
use std::sync::mpsc;
use std::time::Duration;

pub fn run(args: WatchArgs, global: &GlobalOptions) -> Result<()> {
    let output = &args.output;
    let pipeline = Pipeline::new(&args.select, global, output.wants_blame())?;
    let path = pipeline.path.clone();

    let printer = pipeline.printer(output, OutputFormat::Tree, global.quiet)?;
    if printer.format() == OutputFormat::Sarif {
        bail!("watch does not support the sarif format; use scan --format sarif");
    }
    let session = Session {
        pipeline,
        sort: output.sort,
        printer,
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
                    DebouncedEventBatch::Events(events) => events
                        .iter()
                        .any(|event| session.pipeline.filter().is_relevant(&event.path)),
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
    sort: SortOrder,
    printer: Printer,
    quiet: bool,
}

impl Session {
    fn rescan(&self) -> Result<()> {
        let mut result = self.pipeline.run(self.quiet)?;
        result.sort_by(self.sort);
        print_result(&self.printer, &result, self.quiet)
    }
}
