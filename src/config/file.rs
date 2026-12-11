use super::{Config, Layer};
use crate::error::{Error, Result};
use figment::Figment;
use figment::providers::{Format, Json, Toml};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigFormat {
    Json,
    Toml,
}

impl ConfigFormat {
    pub fn local_file_name(self) -> &'static str {
        match self {
            Self::Json => ".todorc.json",
            Self::Toml => ".todorc.toml",
        }
    }

    fn from_extension(path: &Path) -> Option<Self> {
        match path.extension().and_then(|e| e.to_str()) {
            Some("json") => Some(Self::Json),
            Some("toml") => Some(Self::Toml),
            _ => None,
        }
    }

    fn sniff(content: &str) -> Self {
        if serde_json::from_str::<serde_json::Value>(content).is_ok() {
            Self::Json
        } else {
            Self::Toml
        }
    }
}

impl Layer {
    pub fn read_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })?;

        let format =
            ConfigFormat::from_extension(path).unwrap_or_else(|| ConfigFormat::sniff(&content));

        let figment = match format {
            ConfigFormat::Json => Figment::from(Json::string(&content)),
            ConfigFormat::Toml => Figment::from(Toml::string(&content)),
        };

        figment.extract().map_err(|source| Error::Config {
            path: path.to_path_buf(),
            source: Box::new(source),
        })
    }

    pub fn write_file(&self, path: &Path) -> Result<()> {
        write_file(self, path)
    }
}

impl Config {
    pub fn write_file(&self, path: &Path) -> Result<()> {
        write_file(self, path)
    }
}

fn write_file<T: Serialize>(value: &T, path: &Path) -> Result<()> {
    let content = match ConfigFormat::from_extension(path) {
        Some(ConfigFormat::Toml) => toml::to_string_pretty(value).map_err(|e| e.to_string()),
        _ => serde_json::to_string_pretty(value).map_err(|e| e.to_string()),
    }
    .map_err(Error::SerializeConfig)?;
    std::fs::write(path, content).map_err(|source| Error::Write {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::testing::temp_path;
    use crate::domain::OutputFormat;
    use std::fs;

    #[test]
    fn load_from_file_parses_json() {
        let path = temp_path("json").with_extension("json");
        fs::write(&path, r#"{"tags": ["TODO", "FIXME"], "ignore_case": true}"#).unwrap();

        let layer = Layer::read_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(
            layer.tags,
            Some(vec!["TODO".to_string(), "FIXME".to_string()])
        );
        assert_eq!(layer.ignore_case, Some(true));
    }

    #[test]
    fn load_from_file_parses_format() {
        let path = temp_path("format").with_extension("toml");
        fs::write(&path, "format = \"sarif\"\n").unwrap();

        let layer = Layer::read_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(layer.format, Some(OutputFormat::Sarif));
    }

    #[test]
    fn load_from_file_rejects_unknown_keys() {
        let path = temp_path("legacy_json").with_extension("json");
        fs::write(&path, r#"{"json": true}"#).unwrap();

        let result = Layer::read_file(&path);
        let _ = fs::remove_file(&path);

        let Err(Error::Config { source, .. }) = result else {
            panic!("expected a config error");
        };
        let message = source.to_string();
        assert!(message.contains("found `json`"), "{message}");
        assert!(message.contains("format"), "{message}");
    }

    #[test]
    fn load_from_file_rejects_an_unknown_format() {
        let path = temp_path("bad_format").with_extension("json");
        fs::write(&path, r#"{"format": "yaml"}"#).unwrap();

        let result = Layer::read_file(&path);
        let _ = fs::remove_file(&path);

        assert!(result.is_err());
    }

    #[test]
    fn load_from_file_parses_toml() {
        let path = temp_path("toml").with_extension("toml");
        fs::write(&path, "tags = [\"TODO\", \"FIXME\"]\nignore_case = true\n").unwrap();

        let layer = Layer::read_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(
            layer.tags,
            Some(vec!["TODO".to_string(), "FIXME".to_string()])
        );
        assert_eq!(layer.ignore_case, Some(true));
    }

    #[test]
    fn load_from_file_errors_on_missing_file() {
        let path = temp_path("missing").with_extension("json");
        assert!(Layer::read_file(&path).is_err());
    }

    #[test]
    fn load_from_file_errors_on_unparseable_content() {
        let path = temp_path("garbage").with_extension("toml");
        fs::write(&path, "not: valid { toml or json").unwrap();

        let result = Layer::read_file(&path);
        let _ = fs::remove_file(&path);

        assert!(result.is_err());
    }

    #[test]
    fn write_file_omits_an_unset_format() {
        let path = temp_path("no_format").with_extension("toml");
        Config::default().write_file(&path).unwrap();
        let content = fs::read_to_string(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert!(!content.contains("format"), "{content}");
    }

    #[test]
    fn write_file_then_load_round_trips_toml() {
        let path = temp_path("roundtrip").with_extension("toml");
        let config = Config {
            tags: vec!["NOTE".to_string()],
            ..Config::default()
        };

        config.write_file(&path).unwrap();
        let loaded = Layer::read_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(loaded.tags, Some(vec!["NOTE".to_string()]));
    }

    #[test]
    fn write_file_writes_json_for_non_toml_extension() {
        let path = temp_path("save_json").with_extension("json");
        let config = Config::default();

        config.write_file(&path).unwrap();
        let content = fs::read_to_string(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert!(content.trim_start().starts_with('{'));
    }
}
