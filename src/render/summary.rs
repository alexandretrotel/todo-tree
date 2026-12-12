use super::PrintOptions;
use super::style::{format_duration, paint, plural, priority_color, styled_tag};
use crate::domain::{Priority, Summary, Tag};
use owo_colors::Style;
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::{self, Write};

const BAR_WIDTH: usize = 20;

pub fn write_footer<W: Write>(
    writer: &mut W,
    summary: &Summary,
    options: &PrintOptions,
) -> io::Result<()> {
    let summary_line = format!(
        "Found {} in {} ({} scanned in {})",
        plural(summary.total_count, "TODO item"),
        plural(summary.files_with_todos, "file"),
        plural(summary.files_scanned, "file"),
        format_duration(summary.duration)
    );

    writeln!(
        writer,
        "{}",
        paint(summary_line, Style::new().bold(), options.human.colored)
    )?;

    if !summary.tag_counts.is_empty() {
        let breakdown: Vec<String> = summary
            .sorted_tag_counts()
            .into_iter()
            .map(|(tag, count)| format!("{}: {}", styled_tag(tag, options), count))
            .collect();

        writeln!(writer, "  {}", breakdown.join(", "))?;
    }

    Ok(())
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

pub fn write_json<W: Write>(writer: &mut W, summary: &Summary) -> io::Result<()> {
    let text =
        serde_json::to_string_pretty(&SummaryJson::from(summary)).map_err(io::Error::other)?;
    writeln!(writer, "{text}")
}

#[derive(Debug, Serialize)]
pub struct SummaryJson {
    pub total_count: usize,
    pub files_with_todos: usize,
    pub files_scanned: usize,
    pub items_per_file: f64,
    pub tag_counts: BTreeMap<Tag, usize>,
    pub duration_ms: u128,
}

impl From<&Summary> for SummaryJson {
    fn from(summary: &Summary) -> Self {
        Self {
            total_count: summary.total_count,
            files_with_todos: summary.files_with_todos,
            files_scanned: summary.files_scanned,
            items_per_file: summary.avg_items_per_file(),
            tag_counts: summary.tag_counts.clone(),
            duration_ms: summary.duration.as_millis(),
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Item, Report, item as model_item};
    use crate::render::HumanOptions;
    use std::path::PathBuf;

    fn item(tag: &str) -> Item {
        model_item(tag, 1)
    }

    #[test]
    fn write_footer_uncolored_reports_counts() {
        let mut result = Report::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO"), item("FIXME")]);

        let opts = PrintOptions {
            human: HumanOptions {
                colored: false,
                ..HumanOptions::default()
            },
            ..PrintOptions::default()
        };
        let mut buf = Vec::new();
        write_footer(&mut buf, &result.summary(), &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("Found 2 TODO items in 1 file ("));
        assert!(output.contains("TODO: 1"));
        assert!(output.contains("FIXME: 1"));
    }

    #[test]
    fn write_footer_colored_variant() {
        let mut result = Report::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO")]);

        let opts = PrintOptions {
            human: HumanOptions {
                colored: true,
                ..HumanOptions::default()
            },
            ..PrintOptions::default()
        };
        let mut buf = Vec::new();
        write_footer(&mut buf, &result.summary(), &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("Found 1 TODO item in"));
        assert!(output.contains("TODO"));
    }

    #[test]
    fn write_footer_omits_breakdown_line_when_no_tags() {
        let result = Report::default();
        let opts = PrintOptions::default();
        let mut buf = Vec::new();

        write_footer(&mut buf, &result.summary(), &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert_eq!(output.lines().count(), 1);
    }

    #[test]
    fn summary_json_reports_items_per_file() {
        let mut result = Report::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO"), item("FIXME")]);

        let json = SummaryJson::from(&result.summary());

        assert_eq!(json.total_count, 2);
        assert!((json.items_per_file - 2.0).abs() < f64::EPSILON);
    }
}
