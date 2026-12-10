use super::{HumanOptions, OutputFormat};
use crate::utils::path::path_relative_to;
use std::path::{Path, PathBuf};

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

impl PrintOptions {
    pub fn display_path(&self, path: &Path) -> String {
        if self.full_paths {
            path.display().to_string()
        } else {
            path_relative_to(path, self.base_path.as_deref())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> PrintOptions {
        PrintOptions::default()
    }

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

    #[test]
    fn display_path_uses_full_path_when_requested() {
        let opts = PrintOptions {
            full_paths: true,
            ..options()
        };
        let path = PathBuf::from("src/main.rs");
        assert_eq!(opts.display_path(&path), path.display().to_string());
    }

    #[test]
    fn display_path_strips_base_path_when_set() {
        let opts = PrintOptions {
            base_path: Some(PathBuf::from("/repo")),
            ..options()
        };
        let path = PathBuf::from("/repo/src/main.rs");
        assert_eq!(opts.display_path(&path), "src/main.rs");
    }

    #[test]
    fn display_path_uses_file_name_when_base_is_the_file() {
        let path = PathBuf::from("/repo/src/main.rs");
        let opts = PrintOptions {
            base_path: Some(path.clone()),
            ..options()
        };
        assert_eq!(opts.display_path(&path), "main.rs");
    }

    #[test]
    fn display_path_falls_back_when_strip_prefix_fails() {
        let opts = PrintOptions {
            base_path: Some(PathBuf::from("/other")),
            ..options()
        };
        let path = PathBuf::from("/repo/src/main.rs");
        assert_eq!(opts.display_path(&path), path.display().to_string());
    }

    #[test]
    fn display_path_uses_display_when_no_base_path() {
        let path = PathBuf::from("src/main.rs");
        assert_eq!(options().display_path(&path), path.display().to_string());
    }
}
