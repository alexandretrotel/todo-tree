use super::OutputFormat;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct PrintOptions {
    pub format: OutputFormat,
    pub colored: bool,
    pub full_paths: bool,
    pub clickable_links: bool,
    pub base_path: Option<PathBuf>,
    pub show_summary: bool,
    pub group_by_tag: bool,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            format: OutputFormat::Tree,
            colored: true,
            full_paths: false,
            clickable_links: true,
            base_path: None,
            show_summary: true,
            group_by_tag: false,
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
        assert!(options.colored);
        assert!(!options.full_paths);
        assert!(options.clickable_links);
        assert!(options.base_path.is_none());
        assert!(options.show_summary);
        assert!(!options.group_by_tag);
    }
}
