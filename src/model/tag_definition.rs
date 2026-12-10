use super::Priority;

#[derive(Debug, Clone, PartialEq)]
pub struct TagDefinition {
    pub name: &'static str,
    pub description: &'static str,
    pub priority: Priority,
}
