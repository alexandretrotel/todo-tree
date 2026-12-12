use super::style::{osc8_link, paint, styled_tag};
use crate::domain::{Blame, GroupBy, Item, Report, UnixTime};
use crate::render::PrintOptions;
use anstyle::{AnsiColor, Style};
use std::io::{self, Write};
use std::path::Path;

const TEE: &str = "├──";
const ELBOW: &str = "└──";
const PIPE_INDENT: &str = "│   ";
const BLANK_INDENT: &str = "    ";

pub fn write<W: Write>(writer: &mut W, result: &Report, options: &PrintOptions) -> io::Result<()> {
    let colored = options.human.colored;
    if result.is_empty() {
        if !options.human.show_summary {
            return Ok(());
        }
        let empty = paint("No TODO items found.", Style::new().dimmed(), colored);
        return writeln!(writer, "{empty}");
    }

    let root = result.root();
    let by = options.human.group_by;
    let groups = result.groups(by);
    for (idx, group) in groups.iter().enumerate() {
        let (path, first) = group[0];
        let header = match by {
            GroupBy::File => {
                let label = paint(path.display(), Style::new().bold(), colored);
                let count = paint(format!("({})", group.len()), Style::new().dimmed(), colored);
                format!("{} {count}", linked(root, path, 1, label, options))
            }
            GroupBy::Tag => format!("{} ({})", styled_tag(&first.tag, options), group.len()),
        };
        let lines = group.iter().map(|&(path, item)| match by {
            GroupBy::File => {
                let label = paint(
                    format!("L{}", item.line),
                    AnsiColor::Cyan.on_default(),
                    colored,
                );
                format!(
                    "[{}] {}: {}",
                    linked(root, path, item.line, label, options),
                    styled_tag(&item.tag, options),
                    item_text(item, options)
                )
            }
            GroupBy::Tag => {
                let label = paint(path.display(), Style::new().bold(), colored);
                let line_col = format!(":{}:{}", item.line, item.column);
                format!(
                    "{}{} {}",
                    linked(root, path, item.line, label, options),
                    paint(line_col, AnsiColor::Cyan.on_default(), colored),
                    item_text(item, options)
                )
            }
        });
        write_group(writer, idx + 1 == groups.len(), &header, lines)?;
    }
    Ok(())
}

fn write_group<W: Write>(
    writer: &mut W,
    is_last: bool,
    header: &str,
    lines: impl ExactSizeIterator<Item = String>,
) -> io::Result<()> {
    writeln!(writer, "{} {header}", connector(is_last))?;
    let indent = if is_last { BLANK_INDENT } else { PIPE_INDENT };
    let count = lines.len();
    for (idx, line) in lines.enumerate() {
        writeln!(writer, "{indent}{} {line}", connector(idx + 1 == count))?;
    }
    Ok(())
}

fn connector(is_last: bool) -> &'static str {
    if is_last { ELBOW } else { TEE }
}

fn linked(root: &Path, path: &Path, line: usize, label: String, options: &PrintOptions) -> String {
    osc8_link(&root.join(path), line, &label, options).unwrap_or(label)
}

fn item_text(item: &Item, options: &PrintOptions) -> String {
    let colored = options.human.colored;
    let author = item.author.as_ref().map_or_else(String::new, |author| {
        format!(
            "{} ",
            paint(
                format!("({author})"),
                AnsiColor::Yellow.on_default(),
                colored
            )
        )
    });
    let blame = item.blame.as_ref().map_or_else(String::new, |blame| {
        let text = format!(" · {}", format_blame(blame, UnixTime::now()));
        paint(text, Style::new().dimmed(), colored)
    });
    format!("{author}{}{blame}", item.message)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::style::ForceHyperlinks;
    use crate::render::test_options;
    use std::path::PathBuf;

    fn tree_options(colored: bool, group_by: GroupBy) -> PrintOptions {
        let mut options = test_options(colored);
        options.human.group_by = group_by;
        options
    }

    fn item(tag: &str, line: usize, author: Option<&str>) -> Item {
        Item {
            author: author.map(str::to_string),
            ..crate::domain::item(tag, line)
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

        write(&mut buf, &result, &tree_options(false, GroupBy::File)).unwrap();

        assert_eq!(
            String::from_utf8(buf).unwrap().trim(),
            "No TODO items found."
        );
    }

    #[test]
    fn write_by_file_groups_and_orders_by_path() {
        let result = two_file_result();
        let mut buf = Vec::new();

        write(&mut buf, &result, &tree_options(false, GroupBy::File)).unwrap();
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
        let mut buf = Vec::new();

        write(&mut buf, &result, &tree_options(true, GroupBy::File)).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("msg"));
    }

    #[test]
    fn write_by_tag_groups_items_under_tag_headers() {
        let result = two_file_result();
        let mut buf = Vec::new();

        write(&mut buf, &result, &tree_options(false, GroupBy::Tag)).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("FIXME (1)"));
        assert!(output.contains("NOTE (1)"));
        assert!(output.contains("TODO (1)"));
    }

    #[test]
    fn write_by_tag_colored_variant() {
        let result = two_file_result();
        let mut buf = Vec::new();

        write(&mut buf, &result, &tree_options(true, GroupBy::Tag)).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("msg"));
    }

    #[test]
    fn write_by_tag_marks_non_last_items_within_a_tag() {
        let result = tag_with_multiple_items_result();
        let mut buf = Vec::new();

        write(&mut buf, &result, &tree_options(false, GroupBy::Tag)).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert_eq!(output.matches("├──").count(), 1);
        assert_eq!(output.matches("└──").count(), 2);
    }

    #[test]
    fn linked_wraps_existing_path_on_supported_terminal() {
        let _hyperlinks = ForceHyperlinks::set("1");

        let link = linked(
            Path::new(""),
            Path::new("Cargo.toml"),
            42,
            "L42".to_string(),
            &PrintOptions::default(),
        );
        assert!(link.contains("\x1b]8;;file://"));
        assert!(link.contains("L42"));
    }

    #[test]
    fn linked_is_plain_label_when_uncolored() {
        let _hyperlinks = ForceHyperlinks::set("1");

        let link = linked(
            Path::new(""),
            Path::new("Cargo.toml"),
            1,
            "Cargo.toml".to_string(),
            &test_options(false),
        );
        assert_eq!(link, "Cargo.toml");
    }

    #[test]
    fn linked_is_plain_label_when_path_does_not_exist() {
        let _hyperlinks = ForceHyperlinks::set("1");

        let missing = Path::new("/definitely/not/a/real/path/hopefully.rs");
        let link = linked(
            Path::new(""),
            missing,
            1,
            "L1".to_string(),
            &PrintOptions::default(),
        );
        assert_eq!(link, "L1");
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
