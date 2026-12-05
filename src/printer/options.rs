use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Tree,
    Flat,
    Json,
    Sarif,
}

impl OutputFormat {
    pub fn is_human(self) -> bool {
        matches!(self, Self::Tree | Self::Flat)
    }
}

#[derive(Debug, Clone)]
pub struct PrintOptions {
    pub format: OutputFormat,
    pub colored: bool,
    pub show_line_numbers: bool,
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
            show_line_numbers: true,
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
        assert!(options.show_line_numbers);
        assert!(!options.full_paths);
        assert!(options.clickable_links);
        assert!(options.base_path.is_none());
        assert!(options.show_summary);
        assert!(!options.group_by_tag);
    }

    #[test]
    fn output_format_equality() {
        assert_eq!(OutputFormat::Tree, OutputFormat::Tree);
        assert_ne!(OutputFormat::Tree, OutputFormat::Json);
    }
}
