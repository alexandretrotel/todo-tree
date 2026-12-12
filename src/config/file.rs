use super::Layer;
use crate::error::{Error, Result};
use figment::Figment;
use figment::providers::{Format, Json};
use serde::Serialize;
use std::path::Path;

impl Layer {
    pub fn read_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Figment::from(Json::string(&content))
            .extract()
            .map_err(|source| Error::Config {
                path: path.to_path_buf(),
                source: Box::new(source),
            })
    }
}

pub fn write_file<T: Serialize>(value: &T, path: &Path) -> Result<()> {
    let content =
        serde_json::to_string_pretty(value).map_err(|e| Error::SerializeConfig(e.to_string()))?;
    std::fs::write(path, content).map_err(|source| Error::Write {
        path: path.to_path_buf(),
        source,
    })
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

        let layer = Layer::read_file(&path).unwrap();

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

        let layer = Layer::read_file(&path).unwrap();

        assert_eq!(layer.format, Some(OutputFormat::Sarif));
    }

    #[test]
    fn read_file_rejects_unknown_keys() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, r#"{"json": true}"#).unwrap();

        let result = Layer::read_file(&path);

        let Err(Error::Config { source, .. }) = result else {
            panic!("expected a config error");
        };
        let message = source.to_string();
        assert!(message.contains("found `json`"), "{message}");
        assert!(message.contains("format"), "{message}");
    }

    #[test]
    fn read_file_rejects_an_unknown_format() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, r#"{"format": "yaml"}"#).unwrap();

        let result = Layer::read_file(&path);

        assert!(result.is_err());
    }

    #[test]
    fn read_file_errors_on_missing_file() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        assert!(Layer::read_file(&path).is_err());
    }

    #[test]
    fn read_file_errors_on_unparseable_content() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, "{ not json").unwrap();

        let result = Layer::read_file(&path);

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
        let loaded = Layer::read_file(&path).unwrap();

        assert_eq!(loaded.tags, Some(vec!["NOTE".to_string()]));
    }
}
