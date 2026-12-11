use super::style::{paint, priority_color};
use crate::domain::{Priority, default_tag_names};
use owo_colors::Style;
use serde::Serialize;
use std::io::{self, Write};

pub fn write_json<W: Write>(writer: &mut W, tags: &[String]) -> io::Result<()> {
    let json = TagsJson {
        default_tags: default_tag_names(),
        tags,
    };
    let text = serde_json::to_string_pretty(&json).map_err(io::Error::other)?;
    writeln!(writer, "{text}")
}

pub fn write_text<W: Write>(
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
