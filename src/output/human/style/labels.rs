use super::color::{paint, priority_color};
use super::humanize::format_blame;
use super::osc8::osc8_link;
use crate::domain::{Item, Priority, UnixTime};
use crate::output::PrintOptions;
use owo_colors::Style;
use std::path::Path;

pub fn styled_path(root: &Path, path: &Path, line: usize, options: &PrintOptions) -> String {
    let label = paint(
        path.display().to_string(),
        Style::new().bold(),
        options.human.colored,
    );
    osc8_link(&root.join(path), line, &label, options).unwrap_or(label)
}

pub fn styled_line_col(item: &Item, options: &PrintOptions) -> String {
    paint(
        format!(":{}:{}", item.line, item.column),
        Style::new().cyan(),
        options.human.colored,
    )
}

pub fn styled_line_number(root: &Path, path: &Path, line: usize, options: &PrintOptions) -> String {
    let label = paint(
        format!("L{line}"),
        Style::new().cyan(),
        options.human.colored,
    );
    osc8_link(&root.join(path), line, &label, options).unwrap_or(label)
}

pub fn styled_tag(tag: &str, options: &PrintOptions) -> String {
    if !options.human.colored {
        return tag.to_string();
    }

    let color = priority_color(Priority::from_tag(tag));
    paint(tag, Style::new().color(color).bold(), true)
}

pub fn author_prefix(item: &Item, options: &PrintOptions) -> String {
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

pub fn blame_suffix(item: &Item, options: &PrintOptions) -> String {
    let Some(blame) = &item.blame else {
        return String::new();
    };
    paint(
        format!(" · {}", format_blame(blame, UnixTime::now())),
        Style::new().dimmed(),
        options.human.colored,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::HumanOptions;
    use crate::output::human::style::osc8::tests::{ENV_LOCK, ForceHyperlinkGuard};

    fn options() -> PrintOptions {
        PrintOptions::default()
    }

    #[test]
    fn styled_tag_returns_plain_text_when_uncolored() {
        let opts = PrintOptions {
            human: HumanOptions {
                colored: false,
                ..HumanOptions::default()
            },
            ..options()
        };
        assert_eq!(styled_tag("TODO", &opts), "TODO");
    }

    #[test]
    fn styled_tag_includes_tag_text_when_colored() {
        let opts = PrintOptions {
            human: HumanOptions {
                colored: true,
                ..HumanOptions::default()
            },
            ..options()
        };
        assert!(styled_tag("TODO", &opts).contains("TODO"));
    }

    #[test]
    fn styled_path_links_existing_path_on_supported_terminal() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

        let path = styled_path(Path::new(""), Path::new("Cargo.toml"), 1, &options());
        assert!(path.contains("\x1b]8;;file://"));
        assert!(path.contains("Cargo.toml"));
    }

    #[test]
    fn styled_path_is_plain_label_when_uncolored() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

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
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

        let line = styled_line_number(Path::new(""), Path::new("Cargo.toml"), 42, &options());
        assert!(line.contains("\x1b]8;;file://"));
        assert!(line.contains("L42"));
    }

    #[test]
    fn styled_line_number_has_no_link_when_path_does_not_exist() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

        let missing = Path::new("/definitely/not/a/real/path/hopefully.rs");
        let line = styled_line_number(Path::new(""), missing, 1, &options());
        assert!(!line.contains("\x1b]8;;"));
        assert!(line.contains("L1"));
    }
}
