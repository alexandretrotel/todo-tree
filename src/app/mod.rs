pub(crate) mod cli;
pub(crate) mod commands;
pub(crate) mod exit_code;

use anyhow::{Error, Result};
use clap::Parser;
use cli::{Cli, Command};
use owo_colors::{OwoColorize, Stream, Style};
use std::sync::atomic::{AtomicBool, Ordering};

static VERBOSE: AtomicBool = AtomicBool::new(false);

pub fn main(bin_name: &'static str) -> ! {
    let result = run(bin_name);
    if let Err(report) = &result {
        report_error(report);
    }
    std::process::exit(exit_code::exit_code_for(&result));
}

fn run(bin_name: &'static str) -> Result<()> {
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    let mut cli = Cli::parse();

    if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        cli.global.no_color = true;
    }
    if cli.global.no_color {
        owo_colors::set_override(false);
    }
    VERBOSE.store(cli.global.verbose, Ordering::Relaxed);

    match cli.get_command() {
        Command::Scan(cmd) => commands::scan::run(cmd, &cli.global),
        Command::Watch(args) => commands::watch::run(args, &cli.global),
        Command::List(args) => commands::list::run(args, &cli.global),
        Command::Tags(args) => commands::tags::run(args, &cli.global),
        Command::Init(args) => commands::init::run(args, &cli.global),
        Command::Stats(args) => commands::stats::run(args, &cli.global),
        Command::Completions(args) => commands::completions::run(args, bin_name),
        Command::Man => commands::man::run(bin_name),
    }
}

fn report_error(report: &Error) {
    let backtrace = std::env::var_os("RUST_BACKTRACE").is_some_and(|v| v != "0");
    let label = "error:".if_supports_color(Stream::Stderr, |t| t.style(Style::new().red().bold()));
    if VERBOSE.load(Ordering::Relaxed) || backtrace {
        eprintln!("{label} {report:?}");
        return;
    }

    eprintln!("{label} {report}");
    for cause in report.chain().skip(1) {
        eprintln!("  caused by: {cause}");
    }
}
