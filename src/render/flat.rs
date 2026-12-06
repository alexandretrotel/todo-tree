use super::PrintOptions;
use super::style::{
    author_prefix, blame_suffix, colorize_tag, paint, styled_location, styled_path,
};
use crate::model::{ScanResult, TodoItem};
use owo_colors::Style;
use std::io::{self, Write};
use std::path::Path;

pub fn print_flat<W: Write>(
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
            print_flat_item(writer, path, item, options)?;
        }
    }

    Ok(())
}

fn print_flat_item<W: Write>(
    writer: &mut W,
    path: &Path,
    item: &TodoItem,
    options: &PrintOptions,
) -> io::Result<()> {
    writeln!(
        writer,
        "{}{} [{}] {}{}{}",
        styled_path(path, item.line, options),
        styled_location(item, options),
        colorize_tag(&item.tag, options),
        author_prefix(item, options),
        item.message,
        blame_suffix(item, options)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn item(tag: &str, line: usize, message: &str) -> TodoItem {
        TodoItem {
            message: message.to_string(),
            ..crate::model::item(tag, line)
        }
    }

    fn options() -> PrintOptions {
        PrintOptions {
            clickable_links: false,
            colored: false,
            ..PrintOptions::default()
        }
    }

    #[test]
    fn print_flat_reports_empty_result() {
        let result = ScanResult::default();
        let mut buf = Vec::new();

        print_flat(&mut buf, &result, &options()).unwrap();

        assert_eq!(
            String::from_utf8(buf).unwrap().trim(),
            "No TODO items found."
        );
    }

    #[test]
    fn print_flat_sorts_files_and_keeps_item_order() {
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

        print_flat(&mut buf, &result, &options()).unwrap();
        let output = String::from_utf8(buf).unwrap();
        let lines: Vec<&str> = output.lines().collect();

        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains("a.rs") && lines[0].contains("later line"));
        assert!(lines[1].contains("a.rs") && lines[1].contains("first line"));
        assert!(lines[2].contains("b.rs") && lines[2].contains("second file"));
    }

    #[test]
    fn print_flat_colored_variant_includes_tag_and_message() {
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1, "hello")]);
        let opts = PrintOptions {
            colored: true,
            clickable_links: false,
            ..PrintOptions::default()
        };
        let mut buf = Vec::new();

        print_flat(&mut buf, &result, &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("TODO"));
        assert!(output.contains("hello"));
    }
}
