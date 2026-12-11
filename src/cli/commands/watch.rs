use crate::cli::args::{GlobalOptions, WatchArgs};
use crate::cli::settings::Settings;
use crate::domain::OutputFormat;
use anyhow::{Context, Result, bail};
use notify_debouncer_mini::notify::RecursiveMode;
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, new_debouncer};
use std::io::{self, Write};
use std::sync::mpsc;
use std::time::Duration;

pub fn run(args: WatchArgs, global: &GlobalOptions) -> Result<()> {
    let settings = Settings::resolve(&args.select, &args.output, global)?;
    if settings.printer.format() == OutputFormat::Sarif {
        bail!("watch does not support the sarif format; use scan --format sarif");
    }
    let path = settings.root.clone();

    let report = settings.scan()?;
    settings.report_tag_typos(&report);
    settings.print(&report)?;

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
                        .any(|event| settings.filter().is_relevant(&event.path)),
                    DebouncedEventBatch::Rescan => true,
                    _ => false,
                };
                if should_rescan {
                    settings.print(&settings.scan()?)?;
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
