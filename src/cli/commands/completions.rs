use crate::cli::args::{Cli, CompletionsArgs};
use crate::cli::exit::Outcome;
use crate::error::Result;
use clap::CommandFactory;

pub fn run(args: CompletionsArgs, bin_name: &str) -> Result<Outcome> {
    let mut cmd = Cli::command();
    clap_complete::generate(args.shell, &mut cmd, bin_name, &mut std::io::stdout());
    Ok(Outcome::Clean)
}
