mod args;
mod commands;
mod exit_code;
mod fail_on;
mod pipeline;
mod suggest;

use anyhow::{Error, Result};
use args::{Cli, Command};
use clap::Parser;
use exit_code::ExitCode;
use owo_colors::{OwoColorize, Stream, Style};
use std::sync::atomic::{AtomicBool, Ordering};

static VERBOSE: AtomicBool = AtomicBool::new(false);

pub fn main(bin_name: &'static str) -> ! {
    let result = run(bin_name);
    if let Err(report) = &result {
        report_error(report);
    }
    std::process::exit(ExitCode::for_result(&result) as i32);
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

    let global = &cli.global;
    match cli.command.clone().unwrap_or_default() {
        Command::Scan(args) => commands::scan::run(args, global),
        Command::Watch(args) => commands::watch::run(args, global),
        Command::List(args) => commands::list::run(args, global),
        Command::Tags(args) => commands::tags::run(args, global),
        Command::Init(args) => commands::init::run(args, global),
        Command::Stats(args) => commands::stats::run(args, global),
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
