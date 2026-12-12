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
        let merged = Layer::from(self).merge(layer);
        Self {
            tags: merged.tags.unwrap_or_default(),
            include: merged.include.unwrap_or_default(),
            exclude: merged.exclude.unwrap_or_default(),
            format: merged.format,
            group_by: merged.group_by,
            color: merged.color.unwrap_or_default(),
            custom_pattern: merged.custom_pattern,
            ignore_case: merged.ignore_case.unwrap_or_default(),
            optional_colon: merged.optional_colon.unwrap_or_default(),
            hidden: merged.hidden.unwrap_or_default(),
            follow: merged.follow.unwrap_or_default(),
            max_depth: merged.max_depth,
        }
    }
}

impl From<Config> for Layer {
    fn from(config: Config) -> Self {
        Self {
            tags: Some(config.tags),
            include: Some(config.include),
            exclude: Some(config.exclude),
            format: config.format,
            group_by: config.group_by,
            color: Some(config.color),
            custom_pattern: config.custom_pattern,
            ignore_case: Some(config.ignore_case),
            optional_colon: Some(config.optional_colon),
            hidden: Some(config.hidden),
            follow: Some(config.follow),
            max_depth: config.max_depth,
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
