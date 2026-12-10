use super::style::color::paint;
use super::style::fragments::{
    author_prefix, blame_suffix, styled_line_col, styled_path, styled_tag,
};
use crate::model::{ScanResult, TodoItem};
use crate::render::PrintOptions;
use owo_colors::Style;
use std::io::{self, Write};
use std::path::Path;

pub fn write<W: Write>(
    writer: &mut W,
    result: &ScanResult,
    options: &PrintOptions,
) -> io::Result<()> {
    if result.is_empty() {
        writeln!(
            writer,
            "{}",
            paint("No TODO items found.", Style::new().dimmed())
        )?;
        return Ok(());
    }

    for (path, items) in result.files() {
        for item in items {
            write_item(writer, path, item, options)?;
        }
    }

    Ok(())
}

fn write_item<W: Write>(
    writer: &mut W,
    path: &Path,
    item: &TodoItem,
    options: &PrintOptions,
) -> io::Result<()> {
    writeln!(
        writer,
        "{}{} [{}] {}{}{}",
        styled_path(path, item.line, options),
        styled_line_col(item, options),
        styled_tag(&item.tag, options),
        author_prefix(item, options),
        item.message,
        blame_suffix(item, options)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::HumanOptions;
    use std::path::PathBuf;

    fn item(tag: &str, line: usize, message: &str) -> TodoItem {
        TodoItem {
            message: message.to_string(),
            ..crate::model::item(tag, line)
        }
    }

    fn options() -> PrintOptions {
        PrintOptions {
            human: HumanOptions {
                clickable_links: false,
                colored: false,
                ..HumanOptions::default()
            },
            ..PrintOptions::default()
        }
    }

    #[test]
    fn write_reports_empty_result() {
        let result = ScanResult::default();
        let mut buf = Vec::new();

        write(&mut buf, &result, &options()).unwrap();

        assert_eq!(
            String::from_utf8(buf).unwrap().trim(),
            "No TODO items found."
        );
    }

    #[test]
    fn write_sorts_files_and_keeps_item_order() {
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("b.rs"), vec![item("TODO", 5, "second file")]);
        result.add_file(
            PathBuf::from("a.rs"),
            vec![
                item("FIXME", 2, "later line"),
                item("TODO", 1, "first line"),
            ],
        );
        let mut buf = Vec::new();

        write(&mut buf, &result, &options()).unwrap();
        let output = String::from_utf8(buf).unwrap();
        let lines: Vec<&str> = output.lines().collect();

        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains("a.rs") && lines[0].contains("later line"));
        assert!(lines[1].contains("a.rs") && lines[1].contains("first line"));
        assert!(lines[2].contains("b.rs") && lines[2].contains("second file"));
    }

    #[test]
    fn write_colored_variant_includes_tag_and_message() {
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1, "hello")]);
        let opts = PrintOptions {
            human: HumanOptions {
                colored: true,
                clickable_links: false,
                ..HumanOptions::default()
            },
            ..PrintOptions::default()
        };
        let mut buf = Vec::new();

        write(&mut buf, &result, &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("TODO"));
        assert!(output.contains("hello"));
    }
}
