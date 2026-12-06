use crate::model::{Blame, UnixTime};
use std::time::Duration;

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
    if blame.is_uncommitted() {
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

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(
            format_blame(&Blame::uncommitted(), UnixTime(0)),
            "uncommitted"
        );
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
}
