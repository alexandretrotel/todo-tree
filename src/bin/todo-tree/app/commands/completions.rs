use crate::app::cli::{self, Cli};
use anyhow::Result;
use clap::CommandFactory;

pub fn run(args: cli::CompletionsArgs) -> Result<()> {
    let mut cmd = Cli::command();
    clap_complete::generate(
        args.shell,
        &mut cmd,
        env!("CARGO_BIN_NAME"),
        &mut std::io::stdout(),
    );
    Ok(())
}
