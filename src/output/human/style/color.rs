use crate::domain::Priority;
use owo_colors::{AnsiColors, Style};
use std::fmt::Display;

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
        assert_eq!(priority_color(Priority::Critical), AnsiColors::Red);
        assert_eq!(priority_color(Priority::High), AnsiColors::Yellow);
        assert_eq!(priority_color(Priority::Medium), AnsiColors::Cyan);
        assert_eq!(priority_color(Priority::Low), AnsiColors::Green);
    }
}
