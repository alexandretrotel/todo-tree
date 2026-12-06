use crate::app::cli::{self, Cli};
use anyhow::Result;
use clap::CommandFactory;

pub fn run(args: cli::CompletionsArgs, bin_name: &str) -> Result<()> {
    let mut cmd = Cli::command();
    clap_complete::generate(args.shell, &mut cmd, bin_name, &mut std::io::stdout());
    Ok(())
}
