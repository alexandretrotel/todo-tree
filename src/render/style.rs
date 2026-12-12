use crate::domain::Priority;
use anstyle::{AnsiColor, Style};
use std::fmt::Display;
use std::time::Duration;

pub fn paint<T: Display>(text: T, style: Style, colored: bool) -> String {
    if colored {
        format!("{style}{text}{style:#}")
    } else {
        text.to_string()
    }
}

pub fn tag_style(tag: &str) -> Style {
    priority_color(Priority::from_tag(tag)).on_default()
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

pub fn styled_tag(tag: &str, colored: bool) -> String {
    paint(tag, tag_style(tag).bold(), colored)
}

fn priority_color(priority: Priority) -> AnsiColor {
    match priority {
        Priority::Critical => AnsiColor::Red,
        Priority::High => AnsiColor::Yellow,
        Priority::Medium => AnsiColor::Cyan,
        Priority::Low => AnsiColor::Green,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paint_styles_only_when_colored() {
        let style = Style::new().bold();
        assert_eq!(paint("x", style, false), "x");
        assert_eq!(paint("x", style, true), "\u{1b}[1mx\u{1b}[0m");
    }

    #[test]
    fn priority_color_maps_every_priority() {
        assert_eq!(priority_color(Priority::Critical), AnsiColor::Red);
        assert_eq!(priority_color(Priority::High), AnsiColor::Yellow);
        assert_eq!(priority_color(Priority::Medium), AnsiColor::Cyan);
        assert_eq!(priority_color(Priority::Low), AnsiColor::Green);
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
        assert_eq!(styled_tag("TODO", false), "TODO");
    }

    #[test]
    fn styled_tag_includes_tag_text_when_colored() {
        assert!(styled_tag("TODO", true).contains("TODO"));
    }
}
