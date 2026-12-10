use super::Priority;

pub const DEFAULT_TAGS: &[(&str, Priority)] = &[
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
    fn default_tag_names_matches_default_tags() {
        let names = default_tag_names();
        assert_eq!(names.len(), DEFAULT_TAGS.len());
        assert_eq!(names[0], "TODO");
        assert!(names.contains(&"FIXME".to_string()));
    }
}
