use super::tags::DEFAULT_TAGS;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TodoItem {
    pub tag: String,
    pub message: String,
    pub line: usize,
    pub column: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    pub priority: Priority,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blame: Option<Blame>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Medium,
    High,
    Critical,
}

impl Priority {
    pub fn from_tag(tag: &str) -> Self {
        let tag = tag.to_uppercase();
        DEFAULT_TAGS
            .iter()
            .find(|definition| definition.name == tag)
            .map_or(Priority::Medium, |definition| definition.priority)
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Priority::Critical => "Critical",
            Priority::High => "High",
            Priority::Medium => "Medium",
            Priority::Low => "Low",
        }
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Blame {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

impl Blame {
    pub fn uncommitted() -> Self {
        Self::default()
    }

    pub fn is_uncommitted(&self) -> bool {
        self.commit.is_none()
    }
}

#[cfg(test)]
pub fn item(tag: &str, line: usize) -> TodoItem {
    TodoItem {
        tag: tag.to_string(),
        message: "msg".to_string(),
        line,
        column: 1,
        author: None,
        priority: Priority::from_tag(tag),
        blame: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_tag_maps_critical_tags() {
        for tag in ["BUG", "FIXME", "ERROR"] {
            assert_eq!(Priority::from_tag(tag), Priority::Critical);
        }
    }

    #[test]
    fn from_tag_maps_high_tags() {
        for tag in ["HACK", "WARN", "WARNING", "FIX"] {
            assert_eq!(Priority::from_tag(tag), Priority::High);
        }
    }

    #[test]
    fn from_tag_maps_medium_tags() {
        for tag in ["TODO", "WIP", "MAYBE"] {
            assert_eq!(Priority::from_tag(tag), Priority::Medium);
        }
    }

    #[test]
    fn from_tag_maps_low_tags() {
        for tag in ["NOTE", "XXX", "INFO", "DOCS", "PERF", "TEST", "IDEA"] {
            assert_eq!(Priority::from_tag(tag), Priority::Low);
        }
    }

    #[test]
    fn from_tag_is_case_insensitive() {
        assert_eq!(Priority::from_tag("bug"), Priority::Critical);
        assert_eq!(Priority::from_tag("Fixme"), Priority::Critical);
    }

    #[test]
    fn from_tag_defaults_unknown_to_medium() {
        assert_eq!(Priority::from_tag("CUSTOM"), Priority::Medium);
    }

    #[test]
    fn display_name_matches_variant() {
        assert_eq!(Priority::Critical.display_name(), "Critical");
        assert_eq!(Priority::High.display_name(), "High");
        assert_eq!(Priority::Medium.display_name(), "Medium");
        assert_eq!(Priority::Low.display_name(), "Low");
    }

    #[test]
    fn display_uses_display_name() {
        assert_eq!(Priority::Critical.to_string(), "Critical");
        assert_eq!(format!("{}", Priority::Low), "Low");
    }

    #[test]
    fn ordering_ranks_by_severity() {
        assert!(Priority::Low < Priority::Medium);
        assert!(Priority::Medium < Priority::High);
        assert!(Priority::High < Priority::Critical);
    }
}
