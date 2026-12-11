mod args;
mod commands;
mod exit_code;
mod fail_on;
mod settings;
mod suggest;

use crate::render::paint;
use anyhow::{Error, Result};
use args::{Cli, Command};
use clap::Parser;
use exit_code::ExitCode;
use owo_colors::Style;
use supports_color::Stream;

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
    if let Err(report) = &result {
        let colored = !cli.global.no_color && supports_color(Stream::Stderr);
        report_error(report, cli.global.verbose, colored);
    }
    std::process::exit(ExitCode::for_result(&result) as i32);
}

fn run(cli: &Cli, bin_name: &'static str) -> Result<()> {
    let global = &cli.global;
    match cli.command.clone().unwrap_or_default() {
        Command::Scan(args) => commands::scan::run(args, global),
        Command::Watch(args) => commands::watch::run(args, global),
        Command::Tags(args) => commands::tags::run(args, global),
        Command::Init(args) => commands::init::run(args, global),
        Command::Stats(args) => commands::stats::run(args, global),
        Command::Completions(args) => commands::completions::run(args, bin_name),
        Command::Man => commands::man::run(bin_name),
    }
}

fn report_error(report: &Error, verbose: bool, colored: bool) {
    let backtrace = std::env::var_os("RUST_BACKTRACE").is_some_and(|v| v != "0");
    let label = paint("error:", Style::new().red().bold(), colored);
    if verbose || backtrace {
        eprintln!("{label} {report:?}");
        return;
    }

    eprintln!("{label} {report}");
    for cause in report.chain().skip(1) {
        eprintln!("  caused by: {cause}");
    }
}

fn supports_color(stream: Stream) -> bool {
    supports_color::on_cached(stream).is_some()
}
