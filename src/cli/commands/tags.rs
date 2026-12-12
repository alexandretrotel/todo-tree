use crate::cli::args::{GlobalOptions, ReportFormat, TagsArgs};
use crate::cli::exit::Outcome;
use crate::cli::stdout_colored;
use crate::cli::suggest::closest_match;
use crate::config::{self, Config, Layer};
use crate::domain::default_tag_names;
use crate::error::{Error, Result};
use crate::render::{self, Style, paint, tag_style};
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

    let message = if let Some(tag) = &args.add {
        let tag = tag.to_uppercase();
        if config.tags.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
            format!("Tag already exists: {tag}")
        } else {
            config.tags.push(tag.clone());
            write_tags(&target, &config.tags)?;
            format!("Added tag: {tag}")
        }
    } else if let Some(tag) = &args.remove {
        let tag = tag.to_uppercase();
        let before = config.tags.len();
        config.tags.retain(|t| !t.eq_ignore_ascii_case(&tag));
        if config.tags.len() == before {
            let hint = closest_match(&tag, config.tags.iter().map(String::as_str))
                .map_or_else(String::new, |s| format!(" (did you mean '{s}'?)"));
            return Err(Error::Usage(format!("Tag not found: '{tag}'{hint}")));
        }
        write_tags(&target, &config.tags)?;
        format!("Removed tag: {tag}")
    } else if args.reset {
        config.tags = default_tag_names();
        write_tags(&target, &config.tags)?;
        "Tags reset to defaults".to_string()
    } else {
        let colored = stdout_colored(global.color.unwrap_or(config.color));
        print_tags(&config, args.format, colored, global.quiet).map_err(Error::Output)?;
        return Ok(Outcome::Clean);
    };

    if !global.quiet {
        println!("{message}");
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

fn print_tags(
    config: &Config,
    format: Option<ReportFormat>,
    colored: bool,
    quiet: bool,
) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    if format == Some(ReportFormat::Json) {
        let json = TagsJson {
            default_tags: default_tag_names(),
            tags: &config.tags,
        };
        return render::write_json(&mut stdout, &json);
    }
    if !quiet {
        let heading = paint("Configured tags", Style::new().bold(), colored);
        writeln!(stdout, "{heading}")?;
    }
    for tag in &config.tags {
        writeln!(stdout, "  - {}", paint(tag, tag_style(tag), colored))?;
    }
    Ok(())
}

#[derive(Serialize)]
struct TagsJson<'a> {
    default_tags: Vec<String>,
    tags: &'a [String],
}
