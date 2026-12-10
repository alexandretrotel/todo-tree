use super::{Priority, TagDefinition};

pub const DEFAULT_TAGS: &[TagDefinition] = &[
    TagDefinition {
        name: "TODO",
        priority: Priority::Medium,
    },
    TagDefinition {
        name: "WIP",
        priority: Priority::Medium,
    },
    TagDefinition {
        name: "MAYBE",
        priority: Priority::Medium,
    },
    TagDefinition {
        name: "FIXME",
        priority: Priority::Critical,
    },
    TagDefinition {
        name: "BUG",
        priority: Priority::Critical,
    },
    TagDefinition {
        name: "ERROR",
        priority: Priority::Critical,
    },
    TagDefinition {
        name: "HACK",
        priority: Priority::High,
    },
    TagDefinition {
        name: "WARN",
        priority: Priority::High,
    },
    TagDefinition {
        name: "WARNING",
        priority: Priority::High,
    },
    TagDefinition {
        name: "FIX",
        priority: Priority::High,
    },
    TagDefinition {
        name: "NOTE",
        priority: Priority::Low,
    },
    TagDefinition {
        name: "XXX",
        priority: Priority::Low,
    },
    TagDefinition {
        name: "INFO",
        priority: Priority::Low,
    },
    TagDefinition {
        name: "DOCS",
        priority: Priority::Low,
    },
    TagDefinition {
        name: "PERF",
        priority: Priority::Low,
    },
    TagDefinition {
        name: "TEST",
        priority: Priority::Low,
    },
    TagDefinition {
        name: "IDEA",
        priority: Priority::Low,
    },
];

pub fn default_tag_names() -> Vec<String> {
    DEFAULT_TAGS.iter().map(|t| t.name.to_string()).collect()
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
