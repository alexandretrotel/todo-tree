use super::style::color::paint;
use super::style::labels::{
    author_prefix, blame_suffix, styled_line_col, styled_line_number, styled_path, styled_tag,
};
use crate::domain::{Item, Report};
use crate::output::PrintOptions;
use owo_colors::Style;
use std::io::{self, Write};
use std::path::Path;

const TEE: &str = "├──";
const ELBOW: &str = "└──";
const PIPE_INDENT: &str = "│   ";
const BLANK_INDENT: &str = "    ";

pub fn write<W: Write>(writer: &mut W, result: &Report, options: &PrintOptions) -> io::Result<()> {
    if result.is_empty() {
        writeln!(
            writer,
            "{}",
            paint(
                "No TODO items found.",
                Style::new().dimmed(),
                options.human.colored
            )
        )?;
        return Ok(());
    }

    if options.human.group_by_tag {
        write_by_tag(writer, result, options)
    } else {
        write_by_file(writer, result, options)
    }
}

fn write_by_tag<W: Write>(
    writer: &mut W,
    result: &Report,
    options: &PrintOptions,
) -> io::Result<()> {
    let by_tag = result.items_by_tag();
    let total_tags = by_tag.len();
    for (idx, (tag, items)) in by_tag.iter().enumerate() {
        let is_last_tag = idx == total_tags - 1;
        write_tag_header(writer, tag, items.len(), is_last_tag, options)?;

        for (item_idx, (path, item)) in items.iter().enumerate() {
            let is_last_item = item_idx == items.len() - 1;
            write_tag_item(
                writer,
                result.root(),
                path,
                item,
                is_last_tag,
                is_last_item,
                options,
            )?;
        }
    }

    Ok(())
}

fn write_tag_header<W: Write>(
    writer: &mut W,
    tag: &str,
    item_count: usize,
    is_last: bool,
    options: &PrintOptions,
) -> io::Result<()> {
    writeln!(
        writer,
        "{} {} ({})",
        connector(is_last),
        styled_tag(tag, options),
        item_count
    )
}

fn write_tag_item<W: Write>(
    writer: &mut W,
    root: &Path,
    path: &Path,
    item: &Item,
    is_last_tag: bool,
    is_last_item: bool,
    options: &PrintOptions,
) -> io::Result<()> {
    writeln!(
        writer,
        "{}{} {}{} {}{}{}",
        child_indent(is_last_tag),
        connector(is_last_item),
        styled_path(root, path, item.line, options),
        styled_line_col(item, options),
        author_prefix(item, options),
        item.message,
        blame_suffix(item, options)
    )
}

fn write_by_file<W: Write>(
    writer: &mut W,
    result: &Report,
    options: &PrintOptions,
) -> io::Result<()> {
    let files = result.files();
    let total_files = files.len();

    for (idx, (path, items)) in files.enumerate() {
        let is_last_file = idx == total_files - 1;
        write_file_header(
            writer,
            result.root(),
            path,
            items.len(),
            is_last_file,
            options,
        )?;

        for (item_idx, item) in items.iter().enumerate() {
            let is_last_item = item_idx == items.len() - 1;
            write_file_item(
                writer,
                result.root(),
                path,
                item,
                is_last_file,
                is_last_item,
                options,
            )?;
        }
    }

    Ok(())
}

fn write_file_header<W: Write>(
    writer: &mut W,
    root: &Path,
    path: &Path,
    item_count: usize,
    is_last: bool,
    options: &PrintOptions,
) -> io::Result<()> {
    let count = paint(
        format!("({item_count})"),
        Style::new().dimmed(),
        options.human.colored,
    );
    writeln!(
        writer,
        "{} {} {}",
        connector(is_last),
        styled_path(root, path, 1, options),
        count
    )
}

fn write_file_item<W: Write>(
    writer: &mut W,
    root: &Path,
    path: &Path,
    item: &Item,
    is_last_file: bool,
    is_last_item: bool,
    options: &PrintOptions,
) -> io::Result<()> {
    writeln!(
        writer,
        "{}{} [{}] {}: {}{}{}",
        child_indent(is_last_file),
        connector(is_last_item),
        styled_line_number(root, path, item.line, options),
        styled_tag(&item.tag, options),
        author_prefix(item, options),
        item.message,
        blame_suffix(item, options)
    )
}

fn connector(is_last: bool) -> &'static str {
    if is_last { ELBOW } else { TEE }
}

fn child_indent(parent_is_last: bool) -> &'static str {
    if parent_is_last {
        BLANK_INDENT
    } else {
        PIPE_INDENT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::HumanOptions;
    use std::path::PathBuf;

    fn item(tag: &str, line: usize, author: Option<&str>) -> Item {
        Item {
            author: author.map(str::to_string),
            ..crate::domain::item(tag, line)
        }
    }

    fn options() -> PrintOptions {
        PrintOptions {
            human: HumanOptions {
                colored: false,
                ..HumanOptions::default()
            },
            ..PrintOptions::default()
        }
    }

    fn two_file_result() -> Report {
        let mut result = Report::default();
        result.add_file(
            PathBuf::from("a.rs"),
            vec![item("TODO", 1, None), item("FIXME", 2, Some("bob"))],
        );
        result.add_file(PathBuf::from("b.rs"), vec![item("NOTE", 1, None)]);
        result
    }

    fn tag_with_multiple_items_result() -> Report {
        let mut result = Report::default();
        result.add_file(
            PathBuf::from("a.rs"),
            vec![item("TODO", 1, None), item("TODO", 2, None)],
        );
        result
    }

    #[test]
    fn write_reports_empty_result() {
        let result = Report::default();
        let mut buf = Vec::new();

        write(&mut buf, &result, &options()).unwrap();

        assert_eq!(
            String::from_utf8(buf).unwrap().trim(),
            "No TODO items found."
        );
    }

    #[test]
    fn write_by_file_groups_and_orders_by_path() {
        let result = two_file_result();
        let mut buf = Vec::new();

        write(&mut buf, &result, &options()).unwrap();
        let output = String::from_utf8(buf).unwrap();

        let a_pos = output.find("a.rs").unwrap();
        let b_pos = output.find("b.rs").unwrap();
        assert!(a_pos < b_pos);
        assert!(output.contains("TODO"));
        assert!(output.contains("FIXME"));
        assert!(output.contains("(bob)"));
    }

    #[test]
    fn write_by_file_colored_variant_with_author() {
        let result = two_file_result();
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

        assert!(output.contains("msg"));
    }

    #[test]
    fn write_by_tag_groups_items_under_tag_headers() {
        let result = two_file_result();
        let opts = PrintOptions {
            human: HumanOptions {
                group_by_tag: true,
                colored: false,
                ..HumanOptions::default()
            },
            ..options()
        };
        let mut buf = Vec::new();

        write(&mut buf, &result, &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("FIXME (1)"));
        assert!(output.contains("NOTE (1)"));
        assert!(output.contains("TODO (1)"));
    }

    #[test]
    fn write_by_tag_colored_variant() {
        let result = two_file_result();
        let opts = PrintOptions {
            human: HumanOptions {
                group_by_tag: true,
                colored: true,
                ..HumanOptions::default()
            },
            ..PrintOptions::default()
        };
        let mut buf = Vec::new();

        write(&mut buf, &result, &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("msg"));
    }

    #[test]
    fn write_by_tag_marks_non_last_items_within_a_tag() {
        let result = tag_with_multiple_items_result();
        let opts = PrintOptions {
            human: HumanOptions {
                group_by_tag: true,
                ..HumanOptions::default()
            },
            ..options()
        };
        let mut buf = Vec::new();

        write(&mut buf, &result, &opts).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert_eq!(output.matches("├──").count(), 1);
        assert_eq!(output.matches("└──").count(), 2);
    }
}
