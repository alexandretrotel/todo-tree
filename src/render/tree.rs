use super::style::{osc8_link, paint, styled_tag};
use crate::domain::{Blame, Item, Report, UnixTime};
use crate::render::PrintOptions;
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

    if !options.human.group_by_tag {
        write_by_file(writer, result, options)
    } else {
        write_by_tag(writer, result, options)
    }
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

fn styled_path(root: &Path, path: &Path, line: usize, options: &PrintOptions) -> String {
    let label = paint(
        path.display().to_string(),
        Style::new().bold(),
        options.human.colored,
    );
    osc8_link(&root.join(path), line, &label, options).unwrap_or(label)
}

fn styled_line_number(root: &Path, path: &Path, line: usize, options: &PrintOptions) -> String {
    let label = paint(
        format!("L{line}"),
        Style::new().cyan(),
        options.human.colored,
    );
    osc8_link(&root.join(path), line, &label, options).unwrap_or(label)
}

fn author_prefix(item: &Item, options: &PrintOptions) -> String {
    let Some(author) = &item.author else {
        return String::new();
    };
    let author = paint(
        format!("({author})"),
        Style::new().yellow(),
        options.human.colored,
    );
    format!("{author} ")
}

fn blame_suffix(item: &Item, options: &PrintOptions) -> String {
    let Some(blame) = &item.blame else {
        return String::new();
    };
    paint(
        format!(" · {}", format_blame(blame, UnixTime::now())),
        Style::new().dimmed(),
        options.human.colored,
    )
}

fn format_blame(blame: &Blame, now: UnixTime) -> String {
    if blame.commit.is_none() {
        return "uncommitted".to_string();
    }
    let author = blame.author.as_deref().unwrap_or("unknown");
    match blame.timestamp {
        Some(ts) => format!("{author}, {}", format_age(ts, now)),
        None => author.to_string(),
    }
}

fn format_age(timestamp: UnixTime, now: UnixTime) -> String {
    let days = now.days_since(timestamp);
    match days {
        0 => "today".to_string(),
        1..=59 => format!("{days}d ago"),
        60..=729 => format!("{}mo ago", days / 30),
        _ => format!("{}y ago", days / 365),
    }
}

fn styled_line_col(item: &Item, options: &PrintOptions) -> String {
    paint(
        format!(":{}:{}", item.line, item.column),
        Style::new().cyan(),
        options.human.colored,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::HumanOptions;
    use crate::render::style::ForceHyperlinks;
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

    #[test]
    fn styled_path_links_existing_path_on_supported_terminal() {
        let _hyperlinks = ForceHyperlinks::set("1");

        let path = styled_path(
            Path::new(""),
            Path::new("Cargo.toml"),
            1,
            &PrintOptions::default(),
        );
        assert!(path.contains("\x1b]8;;file://"));
        assert!(path.contains("Cargo.toml"));
    }

    #[test]
    fn styled_path_is_plain_label_when_uncolored() {
        let _hyperlinks = ForceHyperlinks::set("1");

        let opts = PrintOptions {
            human: HumanOptions {
                colored: false,
                ..HumanOptions::default()
            },
            ..options()
        };
        assert_eq!(
            styled_path(Path::new(""), Path::new("Cargo.toml"), 1, &opts),
            "Cargo.toml"
        );
    }

    #[test]
    fn styled_line_number_links_existing_path_on_supported_terminal() {
        let _hyperlinks = ForceHyperlinks::set("1");

        let line = styled_line_number(
            Path::new(""),
            Path::new("Cargo.toml"),
            42,
            &PrintOptions::default(),
        );
        assert!(line.contains("\x1b]8;;file://"));
        assert!(line.contains("L42"));
    }

    #[test]
    fn styled_line_number_has_no_link_when_path_does_not_exist() {
        let _hyperlinks = ForceHyperlinks::set("1");

        let missing = Path::new("/definitely/not/a/real/path/hopefully.rs");
        let line = styled_line_number(Path::new(""), missing, 1, &PrintOptions::default());
        assert!(!line.contains("\x1b]8;;"));
        assert!(line.contains("L1"));
    }

    #[test]
    fn format_age_picks_a_readable_unit() {
        let day = UnixTime::SECONDS_PER_DAY;
        assert_eq!(format_age(UnixTime(0), UnixTime(day / 2)), "today");
        assert_eq!(format_age(UnixTime(0), UnixTime(3 * day)), "3d ago");
        assert_eq!(format_age(UnixTime(0), UnixTime(90 * day)), "3mo ago");
        assert_eq!(format_age(UnixTime(0), UnixTime(800 * day)), "2y ago");
    }

    #[test]
    fn format_blame_describes_uncommitted_lines() {
        assert_eq!(format_blame(&Blame::default(), UnixTime(0)), "uncommitted");
        let blame = Blame {
            commit: Some("abc".into()),
            author: Some("alice".into()),
            timestamp: Some(UnixTime(0)),
        };
        assert_eq!(
            format_blame(&blame, UnixTime(3 * UnixTime::SECONDS_PER_DAY)),
            "alice, 3d ago"
        );
    }
}
