use crate::cli::args::Cli;
use crate::cli::exit::Outcome;
use clap::CommandFactory;
use clap_complete::Shell;

pub fn run(shell: Shell, bin_name: &str) -> Outcome {
    let mut cmd = Cli::command();
    clap_complete::generate(shell, &mut cmd, bin_name, &mut std::io::stdout());
    Outcome::Clean
}
