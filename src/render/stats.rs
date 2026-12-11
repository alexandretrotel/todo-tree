use super::style::{format_duration, paint, priority_color};
use crate::domain::{Priority, Summary};
use owo_colors::Style;
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::{self, Write};

const BAR_WIDTH: usize = 20;

pub fn write_json<W: Write>(writer: &mut W, summary: &Summary) -> io::Result<()> {
    let stats = StatsJson {
        duration_ms: summary.duration.as_millis(),
        files_scanned: summary.files_scanned,
        files_with_todos: summary.files_with_todos,
        items_per_file: summary.avg_items_per_file(),
        tag_counts: summary
            .tag_counts
            .iter()
            .map(|(tag, count)| (tag.as_str(), *count))
            .collect(),
        total_count: summary.total_count,
    };
    let text = serde_json::to_string_pretty(&stats).map_err(io::Error::other)?;
    writeln!(writer, "{text}")
}

pub fn write_text<W: Write>(
    writer: &mut W,
    summary: &Summary,
    colored: bool,
    quiet: bool,
) -> io::Result<()> {
    let tags = summary.sorted_tag_counts();

    write_heading(writer, "TODO statistics", colored, quiet)?;
    writeln!(writer, "  Total items:        {}", summary.total_count)?;
    writeln!(writer, "  Files with TODOs:   {}", summary.files_with_todos)?;
    writeln!(writer, "  Files scanned:      {}", summary.files_scanned)?;
    writeln!(
        writer,
        "  Scan time:          {}",
        format_duration(summary.duration)
    )?;
    if summary.files_with_todos > 0 {
        writeln!(
            writer,
            "  Avg items per file: {:.2}",
            summary.avg_items_per_file()
        )?;
    }

    if !tags.is_empty() {
        if !quiet {
            writeln!(writer)?;
        }
        write_heading(writer, "By tag", colored, quiet)?;
    }

    for (tag, count) in tags {
        let percentage = summary.tag_percentage(count);
        let filled = ((percentage / 100.0) * BAR_WIDTH as f64) as usize;
        let bar = "█".repeat(filled) + &"░".repeat(BAR_WIDTH - filled);
        let label = format!("{tag:<8}");
        let color = priority_color(Priority::from_tag(tag));
        writeln!(
            writer,
            "  {} {count:>4} ({percentage:>5.1}%) {}",
            paint(&label, Style::new().color(color), colored),
            paint(&bar, Style::new().dimmed(), colored)
        )?;
    }

    Ok(())
}

#[derive(Serialize)]
struct StatsJson<'a> {
    duration_ms: u128,
    files_scanned: usize,
    files_with_todos: usize,
    items_per_file: f64,
    tag_counts: BTreeMap<&'a str, usize>,
    total_count: usize,
}

fn write_heading<W: Write>(
    writer: &mut W,
    text: &str,
    colored: bool,
    quiet: bool,
) -> io::Result<()> {
    if quiet {
        return Ok(());
    }
    writeln!(writer, "{}", paint(text, Style::new().bold(), colored))
}
