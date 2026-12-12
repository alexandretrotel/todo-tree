use crate::cli::args::{GlobalOptions, ReportFormat, TagsArgs};
use crate::cli::exit::Outcome;
use crate::cli::suggest::closest_match;
use crate::config::{self, Config, Layer};
use crate::domain::{Priority, default_tag_names};
use crate::error::{Error, Result};
use crate::render::{paint, priority_color};
use owo_colors::Style;
use serde::Serialize;
use std::io::{self, Write};
use std::path::Path;

pub fn run(args: &TagsArgs, global: &GlobalOptions) -> Result<Outcome> {
    let current_dir = std::env::current_dir().map_err(Error::CurrentDir)?;
    let mut config = Config::resolve(&current_dir, global.config.as_deref())?;
    let target = global
        .config
        .clone()
        .unwrap_or_else(|| config::local_target(&current_dir));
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
            write_tags(&target, &config.tags)?;
            status(format!("Added tag: {new_tag}"));
        }
        return Ok(Outcome::Clean);
    }

    if let Some(remove_tag) = &args.remove {
        let remove_tag = remove_tag.to_uppercase();
        let original_len = config.tags.len();
        config.tags.retain(|t| !t.eq_ignore_ascii_case(&remove_tag));
        if config.tags.len() == original_len {
            match closest_match(&remove_tag, config.tags.iter().map(String::as_str)) {
                Some(suggestion) => {
                    return Err(Error::Usage(format!(
                        "Tag not found: '{remove_tag}' (did you mean '{suggestion}'?)"
                    )));
                }
                None => return Err(Error::Usage(format!("Tag not found: '{remove_tag}'"))),
            }
        }
        write_tags(&target, &config.tags)?;
        status(format!("Removed tag: {remove_tag}"));
        return Ok(Outcome::Clean);
    }

    if args.reset {
        config.tags = default_tag_names();
        write_tags(&target, &config.tags)?;
        status("Tags reset to defaults".to_string());
        return Ok(Outcome::Clean);
    }

    let mut stdout = io::stdout().lock();
    if args.format == Some(ReportFormat::Json) {
        write_json(&mut stdout, &config.tags).map_err(Error::Output)?;
    } else {
        let colored =
            !config.no_color && crate::cli::supports_color(supports_color::Stream::Stdout);
        write_text(&mut stdout, &config.tags, colored, global.quiet).map_err(Error::Output)?;
    }
    Ok(Outcome::Clean)
}

fn write_tags(target: &Path, tags: &[String]) -> Result<()> {
    let mut layer = if target.exists() {
        config::read_file(target)?
    } else {
        Layer::default()
    };
    layer.tags = Some(tags.to_vec());
    config::write_file(&layer, target)
}

fn write_json<W: Write>(writer: &mut W, tags: &[String]) -> io::Result<()> {
    let json = TagsJson {
        default_tags: default_tag_names(),
        tags,
    };
    let text = serde_json::to_string_pretty(&json).map_err(io::Error::other)?;
    writeln!(writer, "{text}")
}

fn write_text<W: Write>(
    writer: &mut W,
    tags: &[String],
    colored: bool,
    quiet: bool,
) -> io::Result<()> {
    if !quiet {
        writeln!(
            writer,
            "{}",
            paint("Configured tags", Style::new().bold(), colored)
        )?;
    }
    for tag in tags {
        let color = priority_color(Priority::from_tag(tag));
        writeln!(
            writer,
            "  - {}",
            paint(tag, Style::new().color(color), colored)
        )?;
    }
    Ok(())
}

#[derive(Serialize)]
struct TagsJson<'a> {
    default_tags: Vec<String>,
    tags: &'a [String],
}
