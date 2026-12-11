use crate::cli::args::Cli;
use crate::cli::exit::Outcome;
use crate::error::{Error, Result};
use clap::CommandFactory;

pub fn run(bin_name: &'static str) -> Result<Outcome> {
    let cmd = Cli::command().bin_name(bin_name).name(bin_name);
    clap_mangen::Man::new(cmd)
        .render(&mut std::io::stdout())
        .map_err(Error::Output)?;
    Ok(Outcome::Clean)
}
