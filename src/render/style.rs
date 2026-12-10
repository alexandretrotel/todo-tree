use super::PrintOptions;
use super::text::format_blame;
use crate::model::report_path;
use crate::model::{Priority, TodoItem, UnixTime};
use owo_colors::{AnsiColors, OwoColorize, Stream, Style};
use std::fmt::Display;
use std::path::Path;

pub fn paint<T: Display>(text: T, style: Style) -> String {
    text.if_supports_color(Stream::Stdout, |t| t.style(style))
        .to_string()
}

pub fn priority_color(priority: Priority) -> AnsiColors {
    match priority {
        Priority::Critical => AnsiColors::Red,
        Priority::High => AnsiColors::Yellow,
        Priority::Medium => AnsiColors::Cyan,
        Priority::Low => AnsiColors::Green,
    }
}

pub fn paint_if_colored(text: String, style: Style, options: &PrintOptions) -> String {
    if options.colored {
        paint(&text, style)
    } else {
        text
    }
}

pub fn display_path(path: &Path, options: &PrintOptions) -> String {
    if options.full_paths {
        path.display().to_string()
    } else {
        report_path(path, options.base_path.as_deref())
    }
}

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

fn osc8_link(path: &Path, line: usize, label: &str, options: &PrintOptions) -> Option<String> {
    if !options.clickable_links || !stdout_supports_osc8() {
        return None;
    }
    let abs_path = path.canonicalize().ok()?;
    Some(format!(
        "\x1b]8;;file://{}:{}\x1b\\{}\x1b]8;;\x1b\\",
        abs_path.display(),
        line,
        label
    ))
}

pub fn styled_tag(tag: &str, options: &PrintOptions) -> String {
    if !options.colored {
        return tag.to_string();
    }

    let color = priority_color(Priority::from_tag(tag));
    paint(tag, Style::new().color(color).bold())
}

pub fn styled_author(item: &TodoItem, options: &PrintOptions) -> Option<String> {
    let author = item.author.as_ref()?;
    Some(paint_if_colored(
        format!("({author})"),
        Style::new().yellow(),
        options,
    ))
}

pub fn author_prefix(item: &TodoItem, options: &PrintOptions) -> String {
    styled_author(item, options)
        .map(|author| format!("{author} "))
        .unwrap_or_default()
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

fn stdout_supports_osc8() -> bool {
    supports_hyperlinks::on(supports_hyperlinks::Stream::Stdout)
}

#[cfg(test)]
static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
struct ForceHyperlinkGuard(Option<std::ffi::OsString>);

#[cfg(test)]
impl ForceHyperlinkGuard {
    fn set(value: &str) -> Self {
        let saved = std::env::var_os("FORCE_HYPERLINK");
        unsafe {
            std::env::set_var("FORCE_HYPERLINK", value);
        }
        Self(saved)
    }
}

#[cfg(test)]
impl Drop for ForceHyperlinkGuard {
    fn drop(&mut self) {
        unsafe {
            match &self.0 {
                Some(v) => std::env::set_var("FORCE_HYPERLINK", v),
                None => std::env::remove_var("FORCE_HYPERLINK"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn options() -> PrintOptions {
        PrintOptions::default()
    }

    #[test]
    fn priority_to_color_maps_every_priority() {
        assert_eq!(priority_color(Priority::Critical), AnsiColors::Red);
        assert_eq!(priority_color(Priority::High), AnsiColors::Yellow);
        assert_eq!(priority_color(Priority::Medium), AnsiColors::Cyan);
        assert_eq!(priority_color(Priority::Low), AnsiColors::Green);
    }

    #[test]
    fn format_path_uses_full_path_when_requested() {
        let opts = PrintOptions {
            full_paths: true,
            ..options()
        };
        let path = PathBuf::from("src/main.rs");
        assert_eq!(display_path(&path, &opts), path.display().to_string());
    }

    #[test]
    fn format_path_strips_base_path_when_set() {
        let opts = PrintOptions {
            base_path: Some(PathBuf::from("/repo")),
            ..options()
        };
        let path = PathBuf::from("/repo/src/main.rs");
        assert_eq!(display_path(&path, &opts), "src/main.rs");
    }

    #[test]
    fn format_path_uses_file_name_when_base_is_the_file() {
        let path = PathBuf::from("/repo/src/main.rs");
        let opts = PrintOptions {
            base_path: Some(path.clone()),
            ..options()
        };
        assert_eq!(display_path(&path, &opts), "main.rs");
    }

    #[test]
    fn format_path_falls_back_when_strip_prefix_fails() {
        let opts = PrintOptions {
            base_path: Some(PathBuf::from("/other")),
            ..options()
        };
        let path = PathBuf::from("/repo/src/main.rs");
        assert_eq!(display_path(&path, &opts), path.display().to_string());
    }

    #[test]
    fn format_path_uses_display_when_no_base_path() {
        let path = PathBuf::from("src/main.rs");
        assert_eq!(display_path(&path, &options()), path.display().to_string());
    }

    #[test]
    fn colorize_tag_returns_plain_text_when_uncolored() {
        let opts = PrintOptions {
            colored: false,
            ..options()
        };
        assert_eq!(styled_tag("TODO", &opts), "TODO");
    }

    #[test]
    fn colorize_tag_includes_tag_text_when_colored() {
        let opts = PrintOptions {
            colored: true,
            ..options()
        };
        assert!(styled_tag("TODO", &opts).contains("TODO"));
    }

    #[test]
    fn osc8_link_none_when_disabled() {
        let opts = PrintOptions {
            clickable_links: false,
            ..options()
        };
        assert!(osc8_link(Path::new("Cargo.toml"), 1, "x", &opts).is_none());
    }

    #[test]
    fn stdout_supports_osc8_false_when_forced_off() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("0");

        assert!(!stdout_supports_osc8());
    }

    #[test]
    fn stdout_supports_osc8_true_when_forced_on() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

        assert!(stdout_supports_osc8());
    }

    #[test]
    fn osc8_link_none_when_terminal_unsupported() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("0");

        assert!(osc8_link(Path::new("Cargo.toml"), 1, "x", &options()).is_none());
    }

    #[test]
    fn osc8_link_none_when_path_does_not_exist() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

        let missing = Path::new("/definitely/not/a/real/path/hopefully.rs");
        assert!(osc8_link(missing, 1, "x", &options()).is_none());
    }

    #[test]
    fn styled_path_links_existing_path_on_supported_terminal() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

        for colored in [true, false] {
            let opts = PrintOptions {
                colored,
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
            colored: false,
            clickable_links: false,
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
                colored,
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
            colored: false,
            ..options()
        };
        let missing = Path::new("/definitely/not/a/real/path/hopefully.rs");
        assert_eq!(styled_line_number(missing, 1, &opts), "L1");
    }
}
