use super::HumanOptions;
use crate::domain::OutputFormat;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct PrintOptions {
    pub format: OutputFormat,
    pub repo_root: Option<PathBuf>,
    pub human: HumanOptions,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            format: OutputFormat::Tree,
            repo_root: None,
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
        assert!(options.repo_root.is_none());
        assert!(options.human.colored);
        assert!(options.human.show_summary);
        assert!(!options.human.group_by_tag);
    }
}
