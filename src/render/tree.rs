use super::style::{paint, styled_tag};
use super::{PrintOptions, summary};
use crate::domain::{Blame, GroupBy, Item, Report, UnixTime};
use anstyle::{AnsiColor, Style};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const TEE: &str = "├──";
const ELBOW: &str = "└──";
const PIPE_INDENT: &str = "│   ";
const BLANK_INDENT: &str = "    ";

pub fn write<W: Write>(writer: &mut W, result: &Report, options: &PrintOptions) -> io::Result<()> {
    if !result.is_empty() {
        write_groups(writer, result, options)?;
    } else if options.show_summary {
        let empty = paint(
            "No TODO items found.",
            Style::new().dimmed(),
            options.colored,
        );
        writeln!(writer, "{empty}")?;
    }
    if options.show_summary {
        writeln!(writer)?;
        summary::write_footer(writer, &result.summary(), options.colored)?;
    }
    Ok(())
}

fn write_groups<W: Write>(
    writer: &mut W,
    result: &Report,
    options: &PrintOptions,
) -> io::Result<()> {
    let colored = options.colored;
    let links = colored && supports_hyperlinks::on(supports_hyperlinks::Stream::Stdout);
    let now = UnixTime::now();
    let root = result.root();
    let by = options.group_by;
    let groups = result.groups(by);
    for (idx, group) in groups.iter().enumerate() {
        let (path, first) = group[0];
        let file_target = (by == GroupBy::File)
            .then(|| link_target(root, path, links))
            .flatten();
        let header = match by {
            GroupBy::File => {
                let label = paint(path.display(), Style::new().bold(), colored);
                let count = paint(format!("({})", group.len()), Style::new().dimmed(), colored);
                format!("{} {count}", linked(file_target.as_deref(), 1, label))
            }
            GroupBy::Tag => format!("{} ({})", styled_tag(&first.tag, colored), group.len()),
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
                    linked(file_target.as_deref(), item.line, label),
                    styled_tag(&item.tag, colored),
                    item_text(item, colored, now)
                )
            }
            GroupBy::Tag => {
                let label = paint(path.display(), Style::new().bold(), colored);
                let line_col = format!(":{}:{}", item.line, item.column);
                let target = link_target(root, path, links);
                format!(
                    "{}{} {}",
                    linked(target.as_deref(), item.line, label),
                    paint(line_col, AnsiColor::Cyan.on_default(), colored),
                    item_text(item, colored, now)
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

fn link_target(root: &Path, path: &Path, links: bool) -> Option<PathBuf> {
    links.then(|| root.join(path).canonicalize().ok()).flatten()
}

fn linked(target: Option<&Path>, line: usize, label: String) -> String {
    match target {
        Some(path) => format!(
            "\x1b]8;;file://{}:{line}\x1b\\{label}\x1b]8;;\x1b\\",
            path.display()
        ),
        None => label,
    }
}

fn item_text(item: &Item, colored: bool, now: UnixTime) -> String {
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
        let text = format!(" · {}", format_blame(blame, now));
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
    use crate::render::test_options;

    fn tree_options(colored: bool, group_by: GroupBy) -> PrintOptions {
        PrintOptions {
            group_by,
            ..test_options(colored)
        }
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

        assert!(
            String::from_utf8(buf)
                .unwrap()
                .starts_with("No TODO items found.\n\nFound 0 TODO items")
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
    fn link_target_resolves_existing_paths_only_when_links_enabled() {
        let root = Path::new("");
        assert!(link_target(root, Path::new("Cargo.toml"), true).is_some());
        assert!(link_target(root, Path::new("Cargo.toml"), false).is_none());
        let missing = Path::new("/definitely/not/a/real/path/hopefully.rs");
        assert!(link_target(root, missing, true).is_none());
    }

    #[test]
    fn linked_wraps_label_only_with_a_target() {
        let link = linked(Some(Path::new("/a.rs")), 42, "L42".to_string());
        assert_eq!(link, "\x1b]8;;file:///a.rs:42\x1b\\L42\x1b]8;;\x1b\\");
        assert_eq!(linked(None, 1, "L1".to_string()), "L1");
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
