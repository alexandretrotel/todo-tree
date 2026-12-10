use super::style::color::paint_if_colored;
use super::style::fragments::styled_tag;
use super::style::humanize::{format_duration, plural};
use crate::model::ScanResult;
use crate::output::PrintOptions;
use owo_colors::Style;
use std::io::{self, Write};

pub fn write<W: Write>(
    writer: &mut W,
    result: &ScanResult,
    options: &PrintOptions,
) -> io::Result<()> {
    let summary_line = format!(
        "Found {} in {} ({} scanned in {})",
        plural(result.summary.total_count, "TODO item"),
        plural(result.summary.files_with_todos, "file"),
        plural(result.summary.files_scanned, "file"),
        format_duration(result.summary.duration)
    );

    writeln!(
        writer,
        "{}",
        paint_if_colored(summary_line, Style::new().bold(), options)
    )?;

    if !result.summary.tag_counts.is_empty() {
        let breakdown: Vec<String> = result
            .summary
            .sorted_tag_counts()
            .into_iter()
            .map(|(tag, count)| format!("{}: {}", styled_tag(tag, options), count))
            .collect();

        writeln!(writer, "  {}", breakdown.join(", "))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{TodoItem, item as model_item};
    use crate::output::HumanOptions;
    use std::path::PathBuf;

    fn item(tag: &str) -> TodoItem {
        model_item(tag, 1)
    }

    #[test]
    fn write_uncolored_reports_counts() {
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO"), item("FIXME")]);

        let opts = PrintOptions {
            human: HumanOptions {
                colored: false,
                ..HumanOptions::default()
            },
            ..PrintOptions::default()
        };
        let mut buf = Vec::new();
        write(&mut buf, &result, &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("Found 2 TODO items in 1 file ("));
        assert!(output.contains("TODO: 1"));
        assert!(output.contains("FIXME: 1"));
    }

    #[test]
    fn write_colored_variant() {
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO")]);

        let opts = PrintOptions {
            human: HumanOptions {
                colored: true,
                ..HumanOptions::default()
            },
            ..PrintOptions::default()
        };
        let mut buf = Vec::new();
        write(&mut buf, &result, &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("Found 1 TODO item in"));
        assert!(output.contains("TODO"));
    }

    #[test]
    fn write_omits_breakdown_line_when_no_tags() {
        let result = ScanResult::default();
        let opts = PrintOptions::default();
        let mut buf = Vec::new();

        write(&mut buf, &result, &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert_eq!(output.lines().count(), 1);
    }
}
