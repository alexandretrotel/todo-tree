use super::PrintOptions;
use crate::domain::Priority;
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
        format!("{ms}ms")
    } else {
        format!("{:.2}s", ms as f64 / 1000.0)
    }
}

pub fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("{count} {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

pub fn styled_tag(tag: &str, options: &PrintOptions) -> String {
    if !options.human.colored {
        return tag.to_string();
    }

    let color = priority_color(Priority::from_tag(tag));
    paint(tag, Style::new().color(color).bold(), true)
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
pub struct ForceHyperlinks {
    saved: Option<std::ffi::OsString>,
    _lock: std::sync::MutexGuard<'static, ()>,
}

#[cfg(test)]
impl ForceHyperlinks {
    pub fn set(value: &str) -> Self {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let lock = LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let saved = std::env::var_os("FORCE_HYPERLINK");
        unsafe {
            std::env::set_var("FORCE_HYPERLINK", value);
        }
        Self { saved, _lock: lock }
    }
}

#[cfg(test)]
impl Drop for ForceHyperlinks {
    fn drop(&mut self) {
        unsafe {
            match &self.saved {
                Some(value) => std::env::set_var("FORCE_HYPERLINK", value),
                None => std::env::remove_var("FORCE_HYPERLINK"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::HumanOptions;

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
        let _hyperlinks = ForceHyperlinks::set("0");

        assert!(!stdout_supports_osc8());
    }

    #[test]
    fn stdout_supports_osc8_true_when_forced_on() {
        let _hyperlinks = ForceHyperlinks::set("1");

        assert!(stdout_supports_osc8());
    }

    #[test]
    fn osc8_link_none_when_terminal_unsupported() {
        let _hyperlinks = ForceHyperlinks::set("0");

        assert!(osc8_link(Path::new("Cargo.toml"), 1, "x", &options()).is_none());
    }

    #[test]
    fn osc8_link_none_when_path_does_not_exist() {
        let _hyperlinks = ForceHyperlinks::set("1");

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
}
