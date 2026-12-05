use super::todo_priority::TodoPriority;

#[derive(Debug, Clone, PartialEq)]
pub struct TagDefinition {
    pub name: &'static str,
    pub description: &'static str,
    pub priority: TodoPriority,
}

pub const DEFAULT_TAGS: &[TagDefinition] = &[
    TagDefinition {
        name: "TODO",
        description: "General TODO items",
        priority: TodoPriority::Medium,
    },
    TagDefinition {
        name: "WIP",
        description: "Work in progress",
        priority: TodoPriority::Medium,
    },
    TagDefinition {
        name: "MAYBE",
        description: "Potential future work",
        priority: TodoPriority::Medium,
    },
    TagDefinition {
        name: "FIXME",
        description: "Items that need fixing",
        priority: TodoPriority::Critical,
    },
    TagDefinition {
        name: "BUG",
        description: "Known bugs",
        priority: TodoPriority::Critical,
    },
    TagDefinition {
        name: "ERROR",
        description: "Error handling needed",
        priority: TodoPriority::Critical,
    },
    TagDefinition {
        name: "HACK",
        description: "Hacky solutions",
        priority: TodoPriority::High,
    },
    TagDefinition {
        name: "WARN",
        description: "Warnings",
        priority: TodoPriority::High,
    },
    TagDefinition {
        name: "WARNING",
        description: "Warning about potential issues",
        priority: TodoPriority::High,
    },
    TagDefinition {
        name: "FIX",
        description: "Quick fix needed",
        priority: TodoPriority::High,
    },
    TagDefinition {
        name: "NOTE",
        description: "Notes and documentation",
        priority: TodoPriority::Low,
    },
    TagDefinition {
        name: "XXX",
        description: "Items requiring attention",
        priority: TodoPriority::Low,
    },
    TagDefinition {
        name: "INFO",
        description: "Informational notes",
        priority: TodoPriority::Low,
    },
    TagDefinition {
        name: "DOCS",
        description: "Documentation needed",
        priority: TodoPriority::Low,
    },
    TagDefinition {
        name: "PERF",
        description: "Performance issues",
        priority: TodoPriority::Low,
    },
    TagDefinition {
        name: "TEST",
        description: "Test-related items",
        priority: TodoPriority::Low,
    },
    TagDefinition {
        name: "IDEA",
        description: "Ideas for future consideration",
        priority: TodoPriority::Low,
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
