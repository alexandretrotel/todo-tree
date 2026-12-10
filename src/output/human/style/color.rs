use crate::domain::Priority;
use crate::output::PrintOptions;
use owo_colors::{AnsiColors, OwoColorize, Stream, Style};
use std::fmt::Display;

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
    if options.human.colored {
        paint(&text, style)
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_color_maps_every_priority() {
        assert_eq!(priority_color(Priority::Critical), AnsiColors::Red);
        assert_eq!(priority_color(Priority::High), AnsiColors::Yellow);
        assert_eq!(priority_color(Priority::Medium), AnsiColors::Cyan);
        assert_eq!(priority_color(Priority::Low), AnsiColors::Green);
    }
}
