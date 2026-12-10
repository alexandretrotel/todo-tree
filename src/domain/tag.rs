use serde::{Deserialize, Serialize};
use std::borrow::Borrow;
use std::fmt;
use std::ops::Deref;

const DEFAULT_TAGS: &[(&str, Priority)] = &[
    ("TODO", Priority::Medium),
    ("WIP", Priority::Medium),
    ("MAYBE", Priority::Medium),
    ("FIXME", Priority::Critical),
    ("BUG", Priority::Critical),
    ("ERROR", Priority::Critical),
    ("HACK", Priority::High),
    ("WARN", Priority::High),
    ("WARNING", Priority::High),
    ("FIX", Priority::High),
    ("NOTE", Priority::Low),
    ("XXX", Priority::Low),
    ("INFO", Priority::Low),
    ("DOCS", Priority::Low),
    ("PERF", Priority::Low),
    ("TEST", Priority::Low),
    ("IDEA", Priority::Low),
];

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tag(String);

impl Tag {
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Deref for Tag {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Borrow<str> for Tag {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl From<Tag> for String {
    fn from(tag: Tag) -> Self {
        tag.0
    }
}

impl PartialEq<str> for Tag {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for Tag {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TagSet(Vec<Tag>);

impl TagSet {
    pub fn new<S: AsRef<str>>(names: &[S]) -> Self {
        let mut tags: Vec<Tag> = Vec::new();
        for name in names {
            let name = name.as_ref().trim().to_uppercase();
            if !name.is_empty() && !tags.iter().any(|tag| tag.as_str() == name) {
                tags.push(Tag::new(name));
            }
        }
        Self(tags)
    }

    pub fn with(&self, other: &TagSet) -> Self {
        Self::new(&[self.names(), other.names()].concat())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Tag> {
        self.0.iter()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.0.iter().any(|tag| tag.as_str() == name)
    }

    pub fn canonical(&self, matched: &str) -> Option<&Tag> {
        self.0.iter().find(|tag| tag.eq_ignore_ascii_case(matched))
    }

    fn names(&self) -> Vec<&str> {
        self.0.iter().map(Tag::as_str).collect()
    }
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
            .find(|(name, _)| *name == tag)
            .map_or(Priority::Medium, |(_, priority)| *priority)
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Priority::Critical => "Critical",
            Priority::High => "High",
            Priority::Medium => "Medium",
            Priority::Low => "Low",
        })
    }
}

pub fn default_tag_names() -> Vec<String> {
    DEFAULT_TAGS
        .iter()
        .map(|(name, _)| name.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_set_normalizes_and_dedupes() {
        let set = TagSet::new(&[" todo ", "TODO", "", "Fixme"]);
        let names: Vec<&str> = set.iter().map(Tag::as_str).collect();
        assert_eq!(names, ["TODO", "FIXME"]);
    }

    #[test]
    fn tag_set_canonical_ignores_case() {
        let set = TagSet::new(&["TODO"]);
        assert_eq!(set.canonical("todo").map(Tag::as_str), Some("TODO"));
        assert!(set.canonical("note").is_none());
    }

    #[test]
    fn tag_set_with_keeps_order_and_dedupes() {
        let set = TagSet::new(&["NOTE", "TODO"]).with(&TagSet::new(&["todo", "BUG"]));
        let names: Vec<&str> = set.iter().map(Tag::as_str).collect();
        assert_eq!(names, ["NOTE", "TODO", "BUG"]);
    }

    #[test]
    fn default_tag_names_matches_default_tags() {
        let names = default_tag_names();
        assert_eq!(names.len(), DEFAULT_TAGS.len());
        assert_eq!(names[0], "TODO");
        assert!(names.contains(&"FIXME".to_string()));
    }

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
    fn display_matches_variant() {
        assert_eq!(Priority::Critical.to_string(), "Critical");
        assert_eq!(Priority::High.to_string(), "High");
        assert_eq!(Priority::Medium.to_string(), "Medium");
        assert_eq!(Priority::Low.to_string(), "Low");
    }

    #[test]
    fn ordering_ranks_by_severity() {
        assert!(Priority::Low < Priority::Medium);
        assert!(Priority::Medium < Priority::High);
        assert!(Priority::High < Priority::Critical);
    }
}
