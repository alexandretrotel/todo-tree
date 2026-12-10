mod style;

pub mod flat;
pub mod summary;
pub mod tree;

pub use style::color::{paint, priority_color};
pub use style::humanize::format_duration;

#[derive(Debug, Clone)]
pub struct HumanOptions {
    pub colored: bool,
    pub clickable_links: bool,
    pub show_summary: bool,
    pub group_by_tag: bool,
}

impl Default for HumanOptions {
    fn default() -> Self {
        Self {
            colored: true,
            clickable_links: true,
            show_summary: true,
            group_by_tag: false,
        }
    }
}
