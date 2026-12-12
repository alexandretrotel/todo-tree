mod de;
mod discover;
mod env;
mod file;
mod layer;
#[cfg(test)]
mod testing;

pub use discover::local_target;
pub use file::{ConfigFormat, write_file};
pub use layer::Layer;

use crate::domain::{OutputFormat, default_tag_names};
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
    pub no_color: bool,
    pub custom_pattern: Option<String>,
    pub ignore_case: bool,
    pub require_colon: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            tags: default_tag_names(),
            include: Vec::new(),
            exclude: Vec::new(),
            format: None,
            no_color: false,
            custom_pattern: None,
            ignore_case: false,
            require_colon: true,
        }
    }
}

impl Config {
    pub fn resolve(start: &Path, explicit: Option<&Path>) -> Result<Self> {
        let paths = match explicit {
            Some(path) => vec![path.to_path_buf()],
            None => discover::files(start),
        };
        let mut layer = Layer::default();
        for path in paths {
            layer = layer.merge(Layer::read_file(&path)?);
        }
        Ok(Self::default().apply(layer.merge(Layer::from_env()?)))
    }

    pub fn apply(self, layer: Layer) -> Self {
        Self {
            tags: layer.tags.unwrap_or(self.tags),
            include: layer.include.unwrap_or(self.include),
            exclude: [self.exclude, layer.exclude.unwrap_or_default()].concat(),
            format: layer.format.or(self.format),
            no_color: layer.no_color.unwrap_or(self.no_color),
            custom_pattern: layer.custom_pattern.or(self.custom_pattern),
            ignore_case: layer.ignore_case.unwrap_or(self.ignore_case),
            require_colon: layer.require_colon.unwrap_or(self.require_colon),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            require_colon: Some(false),
            ..Layer::default()
        });

        assert_eq!(config.tags, vec!["CUSTOM".to_string()]);
        assert_eq!(
            config.exclude,
            vec!["existing/**".to_string(), "extra/**".to_string()]
        );
        assert!(config.ignore_case);
        assert!(!config.require_colon);
        assert!(!config.no_color);
    }

    #[test]
    fn default_returns_strict_defaults() {
        let config = Config::default();
        assert_eq!(config.tags, default_tag_names());
        assert!(config.include.is_empty());
        assert!(config.exclude.is_empty());
        assert!(config.format.is_none());
        assert!(!config.no_color);
        assert!(config.custom_pattern.is_none());
        assert!(!config.ignore_case);
        assert!(config.require_colon);
    }
}
