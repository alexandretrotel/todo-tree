mod file;
mod layer;

pub use file::{FILE_NAME, local_target, read_file, write_file};
pub use layer::Layer;

use crate::domain::{ColorMode, GroupBy, OutputFormat, default_tag_names};
use crate::error::Result;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct Config {
    pub tags: Vec<String>,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<OutputFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<GroupBy>,
    pub color: ColorMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_pattern: Option<String>,
    pub ignore_case: bool,
    pub optional_colon: bool,
    pub hidden: bool,
    pub follow: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<usize>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            tags: default_tag_names(),
            include: Vec::new(),
            exclude: Vec::new(),
            format: None,
            group_by: None,
            color: ColorMode::Auto,
            custom_pattern: None,
            ignore_case: false,
            optional_colon: false,
            hidden: false,
            follow: false,
            max_depth: None,
        }
    }
}

impl Config {
    pub fn resolve(start: &Path, explicit: Option<&Path>) -> Result<Self> {
        let file = match explicit
            .map(Path::to_path_buf)
            .or_else(|| file::nearest(start))
        {
            Some(path) => read_file(&path)?,
            None => Layer::default(),
        };
        Ok(Self::default().apply(file))
    }

    pub fn apply(self, layer: Layer) -> Self {
        Self {
            tags: layer.tags.unwrap_or(self.tags),
            include: layer.include.unwrap_or(self.include),
            exclude: [self.exclude, layer.exclude.unwrap_or_default()].concat(),
            format: layer.format.or(self.format),
            group_by: layer.group_by.or(self.group_by),
            color: layer.color.unwrap_or(self.color),
            custom_pattern: layer.custom_pattern.or(self.custom_pattern),
            ignore_case: layer.ignore_case.unwrap_or(self.ignore_case),
            optional_colon: layer.optional_colon.unwrap_or(self.optional_colon),
            hidden: layer.hidden.unwrap_or(self.hidden),
            follow: layer.follow.unwrap_or(self.follow),
            max_depth: layer.max_depth.or(self.max_depth),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn apply_replaces_set_fields_and_appends_exclude() {
        let config = Config {
            exclude: vec!["existing/**".to_string()],
            ..Config::default()
        }
        .apply(Layer {
            tags: Some(vec!["CUSTOM".to_string()]),
            exclude: Some(vec!["extra/**".to_string()]),
            ignore_case: Some(true),
            optional_colon: Some(true),
            ..Layer::default()
        });

        assert_eq!(config.tags, vec!["CUSTOM".to_string()]);
        assert_eq!(
            config.exclude,
            vec!["existing/**".to_string(), "extra/**".to_string()]
        );
        assert!(config.ignore_case);
        assert!(config.optional_colon);
        assert_eq!(config.color, ColorMode::Auto);
    }

    #[test]
    fn resolve_errors_on_a_broken_parent_config() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        let child = dir.join("child");
        std::fs::create_dir_all(&child).unwrap();
        std::fs::write(dir.join(".todorc.json"), "{ not json").unwrap();

        let result = Config::resolve(&child, None);

        assert!(matches!(result, Err(crate::error::Error::Config { .. })));
    }

    #[test]
    fn default_returns_strict_defaults() {
        let config = Config::default();
        assert_eq!(config.tags, default_tag_names());
        assert!(config.include.is_empty());
        assert!(config.exclude.is_empty());
        assert!(config.format.is_none());
        assert_eq!(config.color, ColorMode::Auto);
        assert!(config.custom_pattern.is_none());
        assert!(!config.ignore_case);
        assert!(!config.optional_colon);
        assert!(!config.hidden);
        assert!(!config.follow);
        assert!(config.max_depth.is_none());
    }
}
