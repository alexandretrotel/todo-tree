use super::{HumanOptions, OutputFormat};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct PrintOptions {
    pub format: OutputFormat,
    pub base_path: Option<PathBuf>,
    pub full_paths: bool,
    pub human: HumanOptions,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            format: OutputFormat::Tree,
            base_path: None,
            full_paths: false,
            human: HumanOptions::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_options_use_tree_format_and_color() {
        let options = PrintOptions::default();
        assert_eq!(options.format, OutputFormat::Tree);
        assert!(options.base_path.is_none());
        assert!(!options.full_paths);
        assert!(options.human.colored);
        assert!(options.human.clickable_links);
        assert!(options.human.show_summary);
        assert!(!options.human.group_by_tag);
    }
}
