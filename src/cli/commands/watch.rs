use crate::cli::args::{GlobalOptions, WatchArgs};
use crate::cli::exit::Outcome;
use crate::cli::settings::Settings;
use crate::domain::OutputFormat;
use crate::error::{Error, Result};
use notify_debouncer_mini::notify::RecursiveMode;
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, new_debouncer};
use std::io::{self, Write};
use std::sync::mpsc;
use std::time::Duration;

pub fn run(args: &WatchArgs, global: &GlobalOptions) -> Result<Outcome> {
    let settings = Settings::resolve(&args.select, &args.output, global)?;
    if settings.print_options.format == OutputFormat::Sarif {
        return Err(Error::Usage(
            "watch does not support the sarif format; use scan --format sarif".to_string(),
        ));
    }
    let path = &settings.root;

    let report = settings.scan()?;
    settings.report_tag_typos(&report);
    settings.print(&report)?;

    let (tx, rx) = mpsc::channel::<DebounceEventResult>();
    let mut debouncer =
        new_debouncer(Duration::from_millis(args.debounce_ms), tx).map_err(Error::WatchStart)?;
    debouncer
        .watcher()
        .watch(path, RecursiveMode::Recursive)
        .map_err(|source| Error::Watch {
            path: path.clone(),
            source,
        })?;

    if !global.quiet {
        eprintln!(
            "Watching {} for changes (Ctrl+C to stop)...",
            path.display()
        );
    }

    let mut last_error: Option<(String, u32)> = None;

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
                match &mut last_error {
                    Some((last, count)) if *last == message => {
                        *count += 1;
                        eprint!("\rWatch error: {message} (x{count})");
                        io::stderr().flush().ok();
                    }
                    _ => {
                        if last_error.as_ref().is_some_and(|(_, count)| *count > 1) {
                            eprintln!();
                        }
                        eprintln!("Watch error: {message}");
                        last_error = Some((message, 1));
                    }
                }
            }
        }
    }

    Ok(Outcome::Clean)
}
