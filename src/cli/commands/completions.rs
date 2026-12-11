use crate::cli::args::{Cli, CompletionsArgs};
use crate::cli::exit::Outcome;
use clap::CommandFactory;

pub fn run(args: &CompletionsArgs, bin_name: &str) -> Outcome {
    let mut cmd = Cli::command();
    clap_complete::generate(args.shell, &mut cmd, bin_name, &mut std::io::stdout());
    Outcome::Clean
}
