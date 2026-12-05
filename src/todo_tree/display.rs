use crate::todo_tree::core::{Blame, TodoPriority};
use owo_colors::{AnsiColors, OwoColorize, Stream, Style};
use std::collections::HashMap;
use std::fmt::Display;

pub fn sorted_tag_counts(counts: &HashMap<String, usize>) -> Vec<(&str, usize)> {
    let mut tags: Vec<(&str, usize)> = counts.iter().map(|(t, c)| (t.as_str(), *c)).collect();
    tags.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    tags
}

pub fn format_duration(ms: u128) -> String {
    if ms < 1000 {
        format!("{}ms", ms)
    } else {
        format!("{:.2}s", ms as f64 / 1000.0)
    }
}

pub fn format_age(timestamp: i64, now: i64) -> String {
    let days = (now - timestamp).max(0) / 86_400;
    match days {
        0 => "today".to_string(),
        1..=59 => format!("{days}d ago"),
        60..=729 => format!("{}mo ago", days / 30),
        _ => format!("{}y ago", days / 365),
    }
}

pub fn format_blame(blame: &Blame, now: i64) -> String {
    if blame.is_uncommitted() {
        return "uncommitted".to_string();
    }
    let author = blame.author.as_deref().unwrap_or("unknown");
    match blame.timestamp {
        Some(ts) => format!("{author}, {}", format_age(ts, now)),
        None => author.to_string(),
    }
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn priority_to_color(priority: TodoPriority) -> AnsiColors {
    match priority {
        TodoPriority::Critical => AnsiColors::Red,
        TodoPriority::High => AnsiColors::Yellow,
        TodoPriority::Medium => AnsiColors::Cyan,
        TodoPriority::Low => AnsiColors::Green,
    }
}

pub fn paint<T: Display>(text: T, style: Style) -> String {
    text.if_supports_color(Stream::Stdout, |t| t.style(style))
        .to_string()
}

pub fn closest_match<'a, I>(input: &str, candidates: I) -> Option<&'a str>
where
    I: IntoIterator<Item = &'a str>,
{
    let max_distance = (input.chars().count() / 2).max(1);

    candidates
        .into_iter()
        .map(|candidate| {
            let distance = strsim::levenshtein(&input.to_lowercase(), &candidate.to_lowercase());
            (candidate, distance)
        })
        .filter(|(_, distance)| *distance <= max_distance)
        .min_by_key(|(_, distance)| *distance)
        .map(|(candidate, _)| candidate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_age_picks_a_readable_unit() {
        let day = 86_400;
        assert_eq!(format_age(0, day / 2), "today");
        assert_eq!(format_age(0, 3 * day), "3d ago");
        assert_eq!(format_age(0, 90 * day), "3mo ago");
        assert_eq!(format_age(0, 800 * day), "2y ago");
    }

    #[test]
    fn format_blame_describes_uncommitted_lines() {
        assert_eq!(format_blame(&Blame::uncommitted(), 0), "uncommitted");
        let blame = Blame {
            commit: Some("abc".into()),
            author: Some("alice".into()),
            timestamp: Some(0),
        };
        assert_eq!(format_blame(&blame, 3 * 86_400), "alice, 3d ago");
    }

    #[test]
    fn format_duration_under_a_second_uses_ms() {
        assert_eq!(format_duration(250), "250ms");
    }

    #[test]
    fn format_duration_over_a_second_uses_seconds() {
        assert_eq!(format_duration(1500), "1.50s");
    }

    #[test]
    fn priority_to_color_maps_every_priority() {
        assert_eq!(priority_to_color(TodoPriority::Critical), AnsiColors::Red);
        assert_eq!(priority_to_color(TodoPriority::High), AnsiColors::Yellow);
        assert_eq!(priority_to_color(TodoPriority::Medium), AnsiColors::Cyan);
        assert_eq!(priority_to_color(TodoPriority::Low), AnsiColors::Green);
    }

    #[test]
    fn closest_match_finds_a_single_typo() {
        let candidates = ["TODO", "FIXME", "BUG", "NOTE"];
        assert_eq!(closest_match("TOOD", candidates), Some("TODO"));
        assert_eq!(closest_match("FIXM", candidates), Some("FIXME"));
    }

    #[test]
    fn closest_match_is_case_insensitive() {
        assert_eq!(closest_match("todo", ["TODO", "BUG"]), Some("TODO"));
    }

    #[test]
    fn closest_match_returns_none_when_nothing_close() {
        assert_eq!(closest_match("XYZ", ["TODO", "FIXME", "BUG"]), None);
    }

    #[test]
    fn closest_match_returns_none_for_empty_candidates() {
        assert_eq!(closest_match("TODO", []), None);
    }
}
