use crate::cli::args::{GlobalOptions, InitArgs};
use crate::cli::exit::Outcome;
use crate::config::{self, Config};
use crate::error::{Error, Result};
use std::io::{self, IsTerminal};
use std::path::PathBuf;

const SETTINGS_HELP: &str = "
You can customize the following settings:
  - tags: List of tags to search for
  - include: File patterns to include
  - exclude: File patterns to exclude
  - format: Default output format (tree, json or sarif)
  - no_color: Disable colored output";

pub fn run(args: &InitArgs, global: &GlobalOptions) -> Result<Outcome> {
    let filename = config::FILE_NAME;
    let path = PathBuf::from(filename);

    if path.exists() && !args.force && !confirm_overwrite(filename, global.no_input)? {
        return Ok(Outcome::Clean);
    }

    config::write_file(&Config::default(), &path)?;
    if !global.quiet {
        println!("Created configuration file: {filename}\n{SETTINGS_HELP}");
    }
    Ok(Outcome::Clean)
}

fn confirm_overwrite(filename: &str, no_input: bool) -> Result<bool> {
    if no_input || !io::stdin().is_terminal() {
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
