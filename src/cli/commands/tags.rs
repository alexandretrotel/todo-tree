use crate::cli::args::{GlobalOptions, ReportFormat, TagsArgs};
use crate::cli::suggest::closest_match;
use crate::config::{self, Config};
use crate::model::{Priority, default_tag_names};
use crate::render::{paint, priority_to_color};
use anyhow::{Result, bail};
use owo_colors::Style;

pub fn run(args: TagsArgs, global: &GlobalOptions) -> Result<()> {
    let current_dir = std::env::current_dir()?;
    let mut config = Config::resolve(&current_dir, global.config.as_deref())?;
    let status = |message: String| {
        if !global.quiet {
            println!("{message}");
        }
    };

    if let Some(new_tag) = &args.add {
        let new_tag = new_tag.to_uppercase();
        if config.tags.iter().any(|t| t.eq_ignore_ascii_case(&new_tag)) {
            status(format!("Tag already exists: {new_tag}"));
        } else {
            config.tags.push(new_tag.clone());
            config.write_file(&config::local_target(&current_dir))?;
            status(format!("Added tag: {new_tag}"));
        }
        return Ok(());
    }

    if let Some(remove_tag) = &args.remove {
        let remove_tag = remove_tag.to_uppercase();
        let original_len = config.tags.len();
        config.tags.retain(|t| !t.eq_ignore_ascii_case(&remove_tag));
        if config.tags.len() == original_len {
            match closest_match(&remove_tag, config.tags.iter().map(String::as_str)) {
                Some(suggestion) => {
                    bail!("Tag not found: '{remove_tag}' (did you mean '{suggestion}'?)")
                }
                None => bail!("Tag not found: '{remove_tag}'"),
            }
        }
        config.write_file(&config::local_target(&current_dir))?;
        status(format!("Removed tag: {remove_tag}"));
        return Ok(());
    }

    if args.reset {
        config.tags = default_tag_names();
        config.write_file(&config::local_target(&current_dir))?;
        status("Tags reset to defaults".to_string());
        return Ok(());
    }

    if args.format == Some(ReportFormat::Json) {
        let json = serde_json::json!({
            "tags": config.tags,
            "default_tags": default_tag_names(),
        });
        println!("{}", serde_json::to_string_pretty(&json)?);
        return Ok(());
    }

    if config.no_color {
        owo_colors::set_override(false);
    }
    if !global.quiet {
        println!("{}", paint("Configured tags", Style::new().bold()));
    }
    for tag in &config.tags {
        let color = priority_to_color(Priority::from_tag(tag));
        println!("  - {}", paint(tag, Style::new().color(color)));
    }

    Ok(())
}
