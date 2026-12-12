mod args;
mod commands;
mod exit;
mod settings;
mod suggest;

use crate::domain::ColorMode;
use crate::error::{Error, Result};
use crate::render::{AnsiColor, paint};
use anstream::stream::RawStream;
use anstream::{AutoStream, ColorChoice};
use args::{Cli, Command, GlobalOptions, ScanArgs};
use clap::{CommandFactory, Parser};
use exit::{Outcome, exit_code};
use std::error::Error as _;
use std::io::{self, Write};

pub fn main(bin_name: &'static str) -> ! {
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    let cli = Cli::parse();
    let command = cli.command.unwrap_or(Command::Scan(ScanArgs::default()));
    let result = run(command, &cli.global, bin_name);
    let colored = colored(cli.global.color.unwrap_or_default(), &io::stderr());
    match &result {
        Ok(Outcome::Clean) => {}
        Ok(Outcome::FailOn(message)) => eprintln!("{} {message}", error_label(colored)),
        Err(error) => {
            eprintln!("{} {error}", error_label(colored));
            for cause in std::iter::successors(error.source(), |&cause| cause.source()) {
                eprintln!("  caused by: {cause}");
            }
        }
    }
    std::process::exit(exit_code(&result));
}

pub fn stdout_colored(mode: ColorMode) -> bool {
    colored(mode, &io::stdout())
}

fn run(command: Command, global: &GlobalOptions, bin_name: &'static str) -> Result<Outcome> {
    match command {
        Command::Scan(args) => {
            let (scan, print_options) = settings::resolve(&args.select, &args.output, global)?;
            let report = scan.run()?;
            let mut stdout = io::BufWriter::new(io::stdout().lock());
            print_options
                .write(&mut stdout, &report)
                .and_then(|()| stdout.flush())
                .map_err(Error::Output)?;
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

fn error_label(colored: bool) -> String {
    paint("error:", AnsiColor::Red.on_default().bold(), colored)
}

fn colored<S: RawStream>(mode: ColorMode, stream: &S) -> bool {
    match mode {
        ColorMode::Auto => AutoStream::choice(stream) != ColorChoice::Never,
        ColorMode::Always => true,
        ColorMode::Never => false,
    }
}
