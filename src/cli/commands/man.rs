use crate::cli::args::Cli;
use anyhow::{Context, Result};
use clap::CommandFactory;

pub fn run(bin_name: &'static str) -> Result<()> {
    let cmd = Cli::command().bin_name(bin_name).name(bin_name);
    clap_mangen::Man::new(cmd)
        .render(&mut std::io::stdout())
        .context("Failed to render man page")
}
