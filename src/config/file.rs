use crate::domain::{ColorMode, GroupBy, OutputFormat};
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = ".todorc.json";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Layer {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<OutputFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<GroupBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<ColorMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_case: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional_colon: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<usize>,
}

pub fn local_target(dir: &Path) -> PathBuf {
    nearest(dir).unwrap_or_else(|| dir.join(FILE_NAME))
}

pub fn read_file(path: &Path) -> Result<Layer> {
    let content = std::fs::read_to_string(path).map_err(Error::read(path))?;
    serde_json::from_str(&content).map_err(|source| Error::Config {
        path: path.to_path_buf(),
        source,
    })
}

pub fn write_file<T: Serialize>(value: &T, path: &Path) -> Result<()> {
    let content = serde_json::to_string_pretty(value).map_err(Error::SerializeConfig)?;
    std::fs::write(path, content).map_err(Error::write(path))
}

pub(super) fn nearest(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|dir| dir.join(FILE_NAME))
        .find(|path| path.exists())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::domain::OutputFormat;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn read_file_parses_json() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, r#"{"tags": ["TODO", "FIXME"], "ignore_case": true}"#).unwrap();

        let layer = read_file(&path).unwrap();

        assert_eq!(
            layer.tags,
            Some(vec!["TODO".to_string(), "FIXME".to_string()])
        );
        assert_eq!(layer.ignore_case, Some(true));
    }

    #[test]
    fn read_file_parses_format() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, r#"{"format": "sarif"}"#).unwrap();

        let layer = read_file(&path).unwrap();

        assert_eq!(layer.format, Some(OutputFormat::Sarif));
    }

    #[test]
    fn read_file_rejects_unknown_keys() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, r#"{"json": true}"#).unwrap();

        let result = read_file(&path);

        let Err(Error::Config { source, .. }) = result else {
            panic!("expected a config error");
        };
        let message = source.to_string();
        assert!(message.contains("unknown field `json`"), "{message}");
        assert!(message.contains("format"), "{message}");
    }

    #[test]
    fn read_file_rejects_an_unknown_format() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, r#"{"format": "yaml"}"#).unwrap();

        let result = read_file(&path);

        assert!(result.is_err());
    }

    #[test]
    fn read_file_errors_on_missing_file() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        assert!(read_file(&path).is_err());
    }

    #[test]
    fn read_file_errors_on_unparseable_content() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, "{ not json").unwrap();

        let result = read_file(&path);

        assert!(result.is_err());
    }

    #[test]
    fn write_file_omits_an_unset_format() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        write_file(&Config::default(), &path).unwrap();
        let content = fs::read_to_string(&path).unwrap();

        assert!(!content.contains("format"), "{content}");
    }

    #[test]
    fn write_file_then_read_file_round_trips() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        let config = Config {
            tags: vec!["NOTE".to_string()],
            ..Config::default()
        };

        write_file(&config, &path).unwrap();
        let loaded = read_file(&path).unwrap();

        assert_eq!(loaded.tags, Some(vec!["NOTE".to_string()]));
    }

    #[test]
    fn nearest_ignores_unsupported_file_names() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        fs::write(dir.join(".todorc"), "{}").unwrap();
        fs::write(dir.join(".todorc.toml"), "").unwrap();
        fs::write(dir.join(".todorc.yaml"), "").unwrap();

        let found = nearest(dir);

        assert_eq!(found, None);
    }

    #[test]
    fn nearest_recurses_into_parent_directories() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        let child = dir.join("child");
        fs::create_dir_all(&child).unwrap();
        fs::write(dir.join(".todorc.json"), "{}").unwrap();

        let found = nearest(&child);

        assert_eq!(found, Some(dir.join(".todorc.json")));
    }

    #[test]
    fn nearest_stops_at_the_closest_config() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        let child = dir.join("child");
        fs::create_dir_all(&child).unwrap();
        fs::write(dir.join(".todorc.json"), "{}").unwrap();
        fs::write(child.join(".todorc.json"), "{}").unwrap();

        let found = nearest(&child);

        assert_eq!(found, Some(child.join(".todorc.json")));
    }

    #[test]
    fn local_target_defaults_to_json_in_the_given_dir() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();

        let target = local_target(dir);

        assert_eq!(target, dir.join(".todorc.json"));
    }
}
