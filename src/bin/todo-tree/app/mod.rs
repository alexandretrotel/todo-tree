//! CLI entry point: parses arguments and dispatches to command handlers.

pub(crate) mod cli;
pub(crate) mod commands;
pub(crate) mod exit_code;

use clap::Parser;
use cli::{Cli, Command};
use color_eyre::config::{HookBuilder, Theme};
use color_eyre::eyre::{Report, Result};
pub use exit_code::exit_code_for;
use owo_colors::{OwoColorize, Stream, Style};
use std::io::{self, IsTerminal};
use std::sync::atomic::{AtomicBool, Ordering};

static VERBOSE: AtomicBool = AtomicBool::new(false);

/// Parse CLI args, install error reporting, and dispatch to the matching
/// command handler.
pub fn run() -> Result<()> {
    // Exit quietly instead of panicking when stdout is closed early (e.g. `| head`).
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    let mut cli = Cli::parse();

    // NO_COLOR disables color when set to any non-empty value (no-color.org).
    if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        cli.global.no_color = true;
    }
    if cli.global.no_color {
        owo_colors::set_override(false);
    }
    VERBOSE.store(cli.global.verbose, Ordering::Relaxed);

    let stderr_color = !cli.global.no_color && io::stderr().is_terminal();
    HookBuilder::default()
        .theme(if stderr_color {
            Theme::dark()
        } else {
            Theme::new()
        })
        .install()?;

    match cli.get_command() {
        Command::Scan(cmd) => commands::scan::run(cmd, &cli.global),
        Command::Watch(args) => commands::watch::run(args, &cli.global),
        Command::List(args) => commands::list::run(args, &cli.global),
        Command::Tags(args) => commands::tags::run(args, &cli.global),
        Command::Init(args) => commands::init::run(args, &cli.global),
        Command::Stats(args) => commands::stats::run(args, &cli.global),
        Command::Completions(args) => commands::completions::run(args),
        Command::Man => commands::man::run(),
    }
}

/// Prints `report` to stderr: a short `error:` line plus its causes by
/// default, or the full report (locations, backtrace hints) with
/// `--verbose` or `RUST_BACKTRACE` set.
pub fn report_error(report: &Report) {
    let backtrace = std::env::var_os("RUST_BACKTRACE").is_some_and(|v| v != "0");
    if VERBOSE.load(Ordering::Relaxed) || backtrace {
        eprintln!("{report:?}");
        return;
    }

    let label = "error:";
    eprintln!(
        "{} {report}",
        label.if_supports_color(Stream::Stderr, |t| t.style(Style::new().red().bold()))
    );
    for cause in report.chain().skip(1) {
        eprintln!("  caused by: {cause}");
    }
}
