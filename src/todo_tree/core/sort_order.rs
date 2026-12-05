#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SortOrder {
    #[default]
    File,
    Line,
    Priority,
    Age,
}
