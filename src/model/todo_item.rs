use super::{Blame, Priority, Tag};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TodoItem {
    pub tag: Tag,
    pub message: String,
    pub line: usize,
    pub column: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    pub priority: Priority,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blame: Option<Blame>,
}

#[cfg(test)]
pub fn item(tag: &str, line: usize) -> TodoItem {
    TodoItem {
        tag: Tag::new(tag),
        message: "msg".to_string(),
        line,
        column: 1,
        author: None,
        priority: Priority::from_tag(tag),
        blame: None,
    }
}
