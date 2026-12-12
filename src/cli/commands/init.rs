use crate::cli::args::{GlobalOptions, InitArgs};
use crate::cli::exit::Outcome;
use crate::config::{self, Config};
use crate::error::{Error, Result};
use std::io::{self, IsTerminal};
use std::path::PathBuf;

pub fn run(args: &InitArgs, global: &GlobalOptions) -> Result<Outcome> {
    let filename = config::FILE_NAME;
    let path = PathBuf::from(filename);

    if path.exists() && !args.force && !confirm_overwrite(filename)? {
        return Ok(Outcome::Clean);
    }

    config::write_file(&Config::default(), &path)?;
    if !global.quiet {
        println!("Created configuration file: {filename}");
    }
    Ok(Outcome::Clean)
}

fn confirm_overwrite(filename: &str) -> Result<bool> {
    if !io::stdin().is_terminal() {
        return Err(Error::Usage(format!(
            "Config file {filename} already exists. Use --force to overwrite."
        )));
    }

    eprint!("Config file {filename} already exists. Overwrite? [y/N] ");
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).map_err(Error::Prompt)?;
    let overwrite = matches!(answer.trim().to_lowercase().as_str(), "y" | "yes");
    if !overwrite {
        println!("Aborted.");
    }
    Ok(overwrite)
}
