use super::PrintOptions;
use crate::domain::{Blame, Item, Priority, UnixTime};
use owo_colors::{AnsiColors, Style};
use std::fmt::Display;
use std::path::Path;
use std::time::Duration;

pub fn paint<T: Display>(text: T, style: Style, colored: bool) -> String {
    if colored {
        style.style(text).to_string()
    } else {
        text.to_string()
    }
}

pub fn priority_color(priority: Priority) -> AnsiColors {
    match priority {
        Priority::Critical => AnsiColors::Red,
        Priority::High => AnsiColors::Yellow,
        Priority::Medium => AnsiColors::Cyan,
        Priority::Low => AnsiColors::Green,
    }
}

pub fn format_duration(duration: Duration) -> String {
    let ms = duration.as_millis();
    if ms < 1000 {
        format!("{}ms", ms)
    } else {
        format!("{:.2}s", ms as f64 / 1000.0)
    }
}

pub fn format_age(timestamp: UnixTime, now: UnixTime) -> String {
    let days = now.days_since(timestamp);
    match days {
        0 => "today".to_string(),
        1..=59 => format!("{days}d ago"),
        60..=729 => format!("{}mo ago", days / 30),
        _ => format!("{}y ago", days / 365),
    }
}

pub fn format_blame(blame: &Blame, now: UnixTime) -> String {
    if blame.commit.is_none() {
        return "uncommitted".to_string();
    }
    let author = blame.author.as_deref().unwrap_or("unknown");
    match blame.timestamp {
        Some(ts) => format!("{author}, {}", format_age(ts, now)),
        None => author.to_string(),
    }
}

pub fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("{count} {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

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

pub fn osc8_link(path: &Path, line: usize, label: &str, options: &PrintOptions) -> Option<String> {
    if !options.human.colored || !stdout_supports_osc8() {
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

fn stdout_supports_osc8() -> bool {
    supports_hyperlinks::on(supports_hyperlinks::Stream::Stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::HumanOptions;

    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    struct ForceHyperlinkGuard(Option<std::ffi::OsString>);

    impl ForceHyperlinkGuard {
        fn set(value: &str) -> Self {
            let saved = std::env::var_os("FORCE_HYPERLINK");
            unsafe {
                std::env::set_var("FORCE_HYPERLINK", value);
            }
            Self(saved)
        }
    }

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

    fn options() -> PrintOptions {
        PrintOptions::default()
    }

    #[test]
    fn osc8_link_none_when_uncolored() {
        let opts = PrintOptions {
            human: HumanOptions {
                colored: false,
                ..HumanOptions::default()
            },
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
    fn paint_styles_only_when_colored() {
        let style = Style::new().bold();
        assert_eq!(paint("x", style, false), "x");
        assert_eq!(paint("x", style, true), "\u{1b}[1mx\u{1b}[0m");
    }

    #[test]
    fn priority_color_maps_every_priority() {
        assert_eq!(priority_color(Priority::Critical), AnsiColors::Red);
        assert_eq!(priority_color(Priority::High), AnsiColors::Yellow);
        assert_eq!(priority_color(Priority::Medium), AnsiColors::Cyan);
        assert_eq!(priority_color(Priority::Low), AnsiColors::Green);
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

    #[test]
    fn format_duration_under_a_second_uses_ms() {
        assert_eq!(format_duration(Duration::from_millis(250)), "250ms");
    }

    #[test]
    fn format_duration_over_a_second_uses_seconds() {
        assert_eq!(format_duration(Duration::from_millis(1500)), "1.50s");
    }

    #[test]
    fn plural_uses_singular_only_for_one() {
        assert_eq!(plural(0, "file"), "0 files");
        assert_eq!(plural(1, "file"), "1 file");
        assert_eq!(plural(2, "TODO item"), "2 TODO items");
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
