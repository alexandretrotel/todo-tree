mod de;
mod discover;
mod env;
mod file;
mod overrides;
#[cfg(test)]
mod testing;

pub use discover::local_target;
pub use file::ConfigFormat;
pub use overrides::Overrides;

use crate::domain::OutputFormat;
use crate::domain::default_tag_names;
use crate::error::Result;
use de::{flag, list};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    #[serde(deserialize_with = "list")]
    pub tags: Vec<String>,
    #[serde(deserialize_with = "list")]
    pub include: Vec<String>,
    #[serde(deserialize_with = "list")]
    pub exclude: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<OutputFormat>,
    #[serde(deserialize_with = "flag")]
    pub no_color: bool,
    pub custom_pattern: Option<String>,
    #[serde(deserialize_with = "flag")]
    pub ignore_case: bool,
    #[serde(deserialize_with = "flag")]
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
        let path = explicit
            .map(Path::to_path_buf)
            .or_else(|| discover::find(start));
        let mut config = path
            .map(|path| Self::read_file(&path))
            .transpose()?
            .unwrap_or_default();
        config.apply_env()?;
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
