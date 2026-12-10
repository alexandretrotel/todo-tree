use crate::cli::args::{ConfigFormat, GlobalOptions, InitArgs};
use crate::config::Config;
use anyhow::{Result, bail};
use dialoguer::Confirm;
use std::io::IsTerminal;
use std::path::PathBuf;

pub fn run(args: InitArgs, global: &GlobalOptions) -> Result<()> {
    let filename = match args.format {
        ConfigFormat::Json => ".todorc.json",
        ConfigFormat::Toml => ".todorc.toml",
    };

    let path = PathBuf::from(filename);

    if path.exists() && !args.force && !confirm_overwrite(filename, global.no_input)? {
        return Ok(());
    }

    let config = Config::default();
    config.write_file(&path)?;

    if global.quiet {
        return Ok(());
    }
    println!("Created configuration file: {filename}");
    println!("\nYou can customize the following settings:");
    println!("  - tags: List of tags to search for");
    println!("  - include: File patterns to include");
    println!("  - exclude: File patterns to exclude");
    println!("  - format: Default output format (tree, flat, json or sarif)");
    println!("  - no_color: Disable colored output");

    Ok(())
}

fn confirm_overwrite(filename: &str, no_input: bool) -> Result<bool> {
    if no_input || !std::io::stdin().is_terminal() {
        bail!("Config file {filename} already exists. Use --force to overwrite.");
    }

    let overwrite = Confirm::new()
        .with_prompt(format!("Config file {filename} already exists. Overwrite?"))
        .default(false)
        .interact()?;

    if !overwrite {
        println!("Aborted.");
    }
    Ok(overwrite)
}
