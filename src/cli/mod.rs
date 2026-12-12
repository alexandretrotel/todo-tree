mod args;
mod commands;
mod exit;
mod settings;
mod suggest;

use crate::error::{Error, Result};
use crate::render::{AnsiColor, paint};
use anstream::stream::RawStream;
use anstream::{AutoStream, ColorChoice};
use args::{Cli, Command, GlobalOptions, ScanArgs};
use clap::{CommandFactory, Parser};
use exit::{ExitCode, Outcome};
use settings::Settings;
use std::error::Error as _;
use std::io;

pub fn main(bin_name: &'static str) -> ! {
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    let cli = Cli::parse();

    let command = cli.command.unwrap_or(Command::Scan(ScanArgs::default()));
    let result = run(command, &cli.global, bin_name);
    let colored = colored(cli.global.no_color, &io::stderr());
    match &result {
        Ok(outcome) => {
            if let Some(message) = outcome.message() {
                eprintln!("{} {message}", error_label(colored));
            }
        }
        Err(error) => report_error(error, colored),
    }
    std::process::exit(ExitCode::of(&result) as i32);
}

fn run(command: Command, global: &GlobalOptions, bin_name: &'static str) -> Result<Outcome> {
    match command {
        Command::Scan(args) => {
            let settings = Settings::resolve(&args.select, &args.output, global)?;
            let report = settings.scan()?;
            settings.report_tag_typos(&report);
            settings.print(&report)?;
            Ok(Outcome::fail_on(&report, args.fail_on.tags.as_deref()))
        }
        Command::Tags(args) => commands::tags::run(&args, global),
        Command::Init { force } => commands::init::run(force, global),
        Command::Stats(args) => commands::stats::run(&args, global),
        Command::Completions { shell } => {
            clap_complete::generate(shell, &mut Cli::command(), bin_name, &mut io::stdout());
            Ok(Outcome::Clean)
        }
        Command::Man => {
            let cmd = Cli::command().bin_name(bin_name).name(bin_name);
            clap_mangen::Man::new(cmd)
                .render(&mut io::stdout())
                .map_err(Error::Output)?;
            Ok(Outcome::Clean)
        }
    }
}

fn report_error(error: &Error, colored: bool) {
    eprintln!("{} {error}", error_label(colored));
    for cause in std::iter::successors(error.source(), |&cause| cause.source()) {
        eprintln!("  caused by: {cause}");
    }
}

fn error_label(colored: bool) -> String {
    paint("error:", AnsiColor::Red.on_default().bold(), colored)
}

pub fn stdout_colored(no_color: bool) -> bool {
    colored(no_color, &io::stdout())
}

fn colored<S: RawStream>(no_color: bool, stream: &S) -> bool {
    !no_color && AutoStream::choice(stream) != ColorChoice::Never
}
