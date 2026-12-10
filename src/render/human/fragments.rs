use super::color::{paint, paint_if_colored, priority_color};
use super::osc8::osc8_link;
use super::text::format_blame;
use crate::model::{Priority, TodoItem, UnixTime};
use crate::render::PrintOptions;
use crate::render::display_path::display_path;
use owo_colors::Style;
use std::path::Path;

pub fn styled_path(path: &Path, line: usize, options: &PrintOptions) -> String {
    let label = paint_if_colored(display_path(path, options), Style::new().bold(), options);
    osc8_link(path, line, &label, options).unwrap_or(label)
}

pub fn styled_line_col(item: &TodoItem, options: &PrintOptions) -> String {
    paint_if_colored(
        format!(":{}:{}", item.line, item.column),
        Style::new().cyan(),
        options,
    )
}

pub fn styled_line_number(path: &Path, line: usize, options: &PrintOptions) -> String {
    let label = paint_if_colored(format!("L{line}"), Style::new().cyan(), options);
    osc8_link(path, line, &label, options).unwrap_or(label)
}

pub fn styled_tag(tag: &str, options: &PrintOptions) -> String {
    if !options.human.colored {
        return tag.to_string();
    }

    let color = priority_color(Priority::from_tag(tag));
    paint(tag, Style::new().color(color).bold())
}

pub fn author_prefix(item: &TodoItem, options: &PrintOptions) -> String {
    let Some(author) = &item.author else {
        return String::new();
    };
    let author = paint_if_colored(format!("({author})"), Style::new().yellow(), options);
    format!("{author} ")
}

pub fn blame_suffix(item: &TodoItem, options: &PrintOptions) -> String {
    let Some(blame) = &item.blame else {
        return String::new();
    };
    paint_if_colored(
        format!(" · {}", format_blame(blame, UnixTime::now())),
        Style::new().dimmed(),
        options,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::HumanOptions;
    use crate::render::human::osc8::tests::{ENV_LOCK, ForceHyperlinkGuard};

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

        for colored in [true, false] {
            let opts = PrintOptions {
                human: HumanOptions {
                    colored,
                    ..HumanOptions::default()
                },
                ..options()
            };
            let path = styled_path(Path::new("Cargo.toml"), 1, &opts);
            assert!(path.contains("\x1b]8;;file://"));
            assert!(path.contains("Cargo.toml"));
        }
    }

    #[test]
    fn styled_path_is_plain_label_when_links_disabled() {
        let opts = PrintOptions {
            human: HumanOptions {
                colored: false,
                clickable_links: false,
                ..HumanOptions::default()
            },
            ..options()
        };
        assert_eq!(
            styled_path(Path::new("src/main.rs"), 1, &opts),
            "src/main.rs"
        );
    }

    #[test]
    fn styled_line_number_links_existing_path_on_supported_terminal() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

        for colored in [true, false] {
            let opts = PrintOptions {
                human: HumanOptions {
                    colored,
                    ..HumanOptions::default()
                },
                ..options()
            };
            let line = styled_line_number(Path::new("Cargo.toml"), 42, &opts);
            assert!(line.contains("\x1b]8;;file://"));
            assert!(line.contains("L42"));
        }
    }

    #[test]
    fn styled_line_number_is_plain_label_when_path_does_not_exist() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

        let opts = PrintOptions {
            human: HumanOptions {
                colored: false,
                ..HumanOptions::default()
            },
            ..options()
        };
        let missing = Path::new("/definitely/not/a/real/path/hopefully.rs");
        assert_eq!(styled_line_number(missing, 1, &opts), "L1");
    }
}
