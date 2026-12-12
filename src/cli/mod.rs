mod args;
mod commands;
mod exit;
mod settings;
mod suggest;

use crate::error::{Error, Result};
use crate::render::{AnsiColor, paint};
use anstream::stream::RawStream;
use anstream::{AutoStream, ColorChoice};
use args::{Cli, Command};
use clap::Parser;
use exit::{ExitCode, Outcome};
use std::error::Error as _;
use std::io;

pub fn main(bin_name: &'static str) -> ! {
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    let mut cli = Cli::parse();
    if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        cli.global.no_color = true;
    }

    let result = run(&cli, bin_name);
    let colored = colored(cli.global.no_color, &io::stderr());
    match &result {
        Ok(outcome) => {
            if let Some(message) = outcome.message() {
                eprintln!("{} {message}", error_label(colored));
            }
        }
        Err(error) => report_error(error, cli.global.verbose, colored),
    }
    std::process::exit(ExitCode::of(&result) as i32);
}

fn run(cli: &Cli, bin_name: &'static str) -> Result<Outcome> {
    let global = &cli.global;
    match cli.command.clone().unwrap_or_default() {
        Command::Scan(args) => commands::scan::run(&args, global),
        Command::Watch(args) => commands::watch::run(&args, global),
        Command::Tags(args) => commands::tags::run(&args, global),
        Command::Init(args) => commands::init::run(&args, global),
        Command::Stats(args) => commands::stats::run(&args, global),
        Command::Completions(args) => Ok(commands::completions::run(&args, bin_name)),
        Command::Man => commands::man::run(bin_name),
    }
}

fn report_error(error: &Error, verbose: bool, colored: bool) {
    eprintln!("{} {error}", error_label(colored));
    let mut cause = error.source();
    while let Some(current) = cause {
        eprintln!("  caused by: {current}");
        cause = current.source();
    }
    let backtrace = std::env::var_os("RUST_BACKTRACE").is_some_and(|v| v != "0");
    if verbose || backtrace {
        eprintln!("\n{error:#?}");
    }
}

fn error_label(colored: bool) -> String {
    paint("error:", AnsiColor::Red.on_default().bold(), colored)
}

pub fn stdout_colored(no_color: bool) -> bool {
    colored(no_color, &io::stdout())
}

fn colored<S: RawStream>(no_color: bool, stream: &S) -> bool {
    let forced = std::env::var_os("FORCE_COLOR").is_some_and(|v| !v.is_empty() && v != "0");
    !no_color && (forced || AutoStream::choice(stream) != ColorChoice::Never)
}
