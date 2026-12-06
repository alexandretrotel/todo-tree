use crate::error::{Error, Result};
use crate::model::default_tag_names;
use crate::render::OutputFormat;
use directories::BaseDirs;
use figment::Figment;
use figment::providers::{Env, Format, Json, Serialized, Toml};
use serde::de::{self, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};

const ENV_PREFIX: &str = "TODO_TREE_";

fn config_home() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| BaseDirs::new().map(|d| d.config_dir().to_path_buf()))
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

fn list<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    struct ListVisitor;

    impl<'de> Visitor<'de> for ListVisitor {
        type Value = Vec<String>;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a list of strings or a comma-separated string")
        }

        fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
            Ok(split_list(value))
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut items = Vec::new();
            while let Some(item) = seq.next_element::<String>()? {
                items.push(item);
            }
            Ok(items)
        }
    }

    deserializer.deserialize_any(ListVisitor)
}

fn flag<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    struct FlagVisitor;

    impl Visitor<'_> for FlagVisitor {
        type Value = bool;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("true or false")
        }

        fn visit_bool<E: de::Error>(self, value: bool) -> Result<bool, E> {
            Ok(value)
        }

        fn visit_i64<E: de::Error>(self, value: i64) -> Result<bool, E> {
            Ok(value != 0)
        }

        fn visit_u64<E: de::Error>(self, value: u64) -> Result<bool, E> {
            Ok(value != 0)
        }

        fn visit_str<E: de::Error>(self, value: &str) -> Result<bool, E> {
            Ok(!value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false"))
        }
    }

    deserializer.deserialize_any(FlagVisitor)
}

#[derive(Debug, Clone, Default)]
pub struct CliOptions {
    pub tags: Option<Vec<String>>,
    pub include: Option<Vec<String>>,
    pub exclude: Option<Vec<String>>,
    pub no_color: bool,
    pub ignore_case: bool,
    pub no_require_colon: bool,
}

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

const LOCAL_CONFIG_NAMES: [&str; 3] = [".todorc", ".todorc.json", ".todorc.toml"];
const GLOBAL_CONFIG_NAMES: [&str; 2] = ["config.json", "config.toml"];

fn local_config(dir: &Path) -> Option<PathBuf> {
    LOCAL_CONFIG_NAMES
        .iter()
        .map(|name| dir.join(name))
        .find(|path| path.exists())
}

fn global_config() -> Option<PathBuf> {
    let dir = config_home()?.join("todo-tree");
    GLOBAL_CONFIG_NAMES
        .iter()
        .map(|name| dir.join(name))
        .find(|path| path.exists())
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
    pub fn load(start_path: &Path) -> Result<Option<Self>> {
        if let Some(path) = local_config(start_path) {
            return Self::load_from_file(&path).map(Some);
        }

        if let Some(path) = start_path.ancestors().skip(1).find_map(local_config)
            && let Ok(config) = Self::load_from_file(&path)
        {
            return Ok(Some(config));
        }

        global_config()
            .map(|path| Self::load_from_file(&path))
            .transpose()
    }

    pub fn load_from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })?;

        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let is_json = extension == "json"
            || (extension != "toml" && serde_json::from_str::<serde_json::Value>(&content).is_ok());

        let figment = Figment::from(Serialized::defaults(Self::default()));
        let figment = if is_json {
            figment.merge(Json::string(&content))
        } else {
            figment.merge(Toml::string(&content))
        };

        figment.extract().map_err(|source| Error::Config {
            path: path.to_path_buf(),
            source: Box::new(source),
        })
    }

    pub fn merge_with_cli(&mut self, cli: CliOptions) {
        if let Some(tags) = cli.tags.filter(|tags| !tags.is_empty()) {
            self.tags = tags;
        }
        if let Some(include) = cli.include.filter(|include| !include.is_empty()) {
            self.include = include;
        }
        if let Some(exclude) = cli.exclude {
            self.exclude.extend(exclude);
        }
        self.no_color |= cli.no_color;
        self.ignore_case |= cli.ignore_case;
        self.require_colon &= !cli.no_require_colon;
    }

    pub fn load_or_default(path: &Path, config_path: Option<&Path>) -> Result<Self> {
        let mut config = match config_path {
            Some(config_path) => Self::load_from_file(config_path)?,
            None => Self::load(path)?.unwrap_or_default(),
        };
        config.apply_env_overrides()?;
        Ok(config)
    }

    fn apply_env_overrides(&mut self) -> Result<()> {
        let set = |key: &str| {
            std::env::var_os(format!("{ENV_PREFIX}{}", key.to_ascii_uppercase()))
                .is_some_and(|value| !value.is_empty())
        };
        let env = Env::prefixed(ENV_PREFIX)
            .ignore(&["exclude"])
            .filter(move |key| set(key.as_str()));

        let mut config: Self = Figment::from(Serialized::defaults(&*self))
            .merge(env)
            .extract()
            .map_err(|source| Error::Env(Box::new(source)))?;

        if let Ok(extra) = std::env::var(format!("{ENV_PREFIX}EXCLUDE")) {
            config.exclude.extend(split_list(&extra));
        }

        *self = config;
        Ok(())
    }

    pub fn save_in_cwd(&self) -> Result<()> {
        let current_dir = std::env::current_dir().map_err(|source| Error::Read {
            path: PathBuf::from("."),
            source,
        })?;
        let path = local_config(&current_dir).unwrap_or_else(|| current_dir.join(".todorc.json"));
        self.save(&path)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let content = if extension == "toml" {
            toml::to_string_pretty(self).map_err(|e| Error::SerializeConfig(e.to_string()))?
        } else {
            serde_json::to_string_pretty(self).map_err(|e| Error::SerializeConfig(e.to_string()))?
        };

        std::fs::write(path, content).map_err(|source| Error::Write {
            path: path.to_path_buf(),
            source,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    static XDG_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn set_env(key: &str, value: Option<&std::ffi::OsStr>) {
        unsafe {
            match value {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
    }

    fn with_xdg<T>(value: Option<&Path>, f: impl FnOnce() -> T) -> T {
        let _lock = XDG_ENV_LOCK.lock().unwrap();
        let previous = std::env::var_os("XDG_CONFIG_HOME");
        set_env("XDG_CONFIG_HOME", value.map(Path::as_os_str));
        let result = f();
        set_env("XDG_CONFIG_HOME", previous.as_deref());
        result
    }

    fn platform_config_dir() -> Option<PathBuf> {
        BaseDirs::new().map(|d| d.config_dir().to_path_buf())
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("todo_tree_config_test_{name}_{unique}"))
    }

    #[test]
    fn load_from_file_parses_json() {
        let path = temp_path("json").with_extension("json");
        fs::write(&path, r#"{"tags": ["TODO", "FIXME"], "ignore_case": true}"#).unwrap();

        let config = Config::load_from_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(config.tags, vec!["TODO".to_string(), "FIXME".to_string()]);
        assert!(config.ignore_case);
    }

    #[test]
    fn load_from_file_parses_format() {
        let path = temp_path("format").with_extension("toml");
        fs::write(&path, "format = \"sarif\"\n").unwrap();

        let config = Config::load_from_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(config.format, Some(OutputFormat::Sarif));
    }

    #[test]
    fn load_from_file_rejects_unknown_keys() {
        let path = temp_path("legacy_json").with_extension("json");
        fs::write(&path, r#"{"json": true}"#).unwrap();

        let result = Config::load_from_file(&path);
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

        let result = Config::load_from_file(&path);
        let _ = fs::remove_file(&path);

        assert!(result.is_err());
    }

    #[test]
    fn save_omits_an_unset_format() {
        let path = temp_path("no_format").with_extension("toml");
        Config::default().save(&path).unwrap();
        let content = fs::read_to_string(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert!(!content.contains("format"), "{content}");
    }

    #[test]
    fn config_home_prefers_xdg_config_home_when_set() {
        let dir = temp_path("xdg");
        assert_eq!(with_xdg(Some(&dir), config_home), Some(dir));
    }

    #[test]
    fn load_from_file_parses_toml() {
        let path = temp_path("toml").with_extension("toml");
        fs::write(&path, "tags = [\"TODO\", \"FIXME\"]\nignore_case = true\n").unwrap();

        let config = Config::load_from_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(config.tags, vec!["TODO".to_string(), "FIXME".to_string()]);
        assert!(config.ignore_case);
    }

    #[test]
    fn save_then_load_round_trips_toml() {
        let path = temp_path("roundtrip").with_extension("toml");
        let config = Config {
            tags: vec!["NOTE".to_string()],
            ..Config::default()
        };

        config.save(&path).unwrap();
        let loaded = Config::load_from_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(loaded.tags, vec!["NOTE".to_string()]);
    }

    #[test]
    fn load_does_not_recognize_yaml_files() {
        let dir = temp_path("yaml_dir");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".todorc.yaml"), "tags:\n  - TODO\n").unwrap();

        let result = Config::load(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert!(
            result.is_none() || result.unwrap().tags != vec!["TODO".to_string()],
            ".todorc.yaml must no longer be picked up as a config file"
        );
    }

    #[test]
    fn config_home_falls_back_to_platform_dir_when_xdg_unset() {
        assert_eq!(with_xdg(None, config_home), platform_config_dir());
    }

    #[test]
    fn config_home_falls_back_when_xdg_is_empty() {
        assert_eq!(
            with_xdg(Some(Path::new("")), config_home),
            platform_config_dir()
        );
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

    #[test]
    fn load_returns_none_when_nothing_found_anywhere() {
        let empty_xdg = temp_path("empty_xdg");
        fs::create_dir_all(&empty_xdg).unwrap();
        let scan_dir = temp_path("no_config_anywhere");
        fs::create_dir_all(&scan_dir).unwrap();

        let result = with_xdg(Some(&empty_xdg), || Config::load(&scan_dir));
        let _ = fs::remove_dir_all(&empty_xdg);
        let _ = fs::remove_dir_all(&scan_dir);

        assert!(result.unwrap().is_none());
    }

    #[test]
    fn load_falls_back_to_global_config_dir() {
        let xdg_dir = temp_path("global_xdg");
        let todo_tree_dir = xdg_dir.join("todo-tree");
        fs::create_dir_all(&todo_tree_dir).unwrap();
        fs::write(todo_tree_dir.join("config.json"), r#"{"tags": ["GLOBAL"]}"#).unwrap();
        let scan_dir = temp_path("global_scan_target");
        fs::create_dir_all(&scan_dir).unwrap();

        let result = with_xdg(Some(&xdg_dir), || Config::load(&scan_dir));
        let _ = fs::remove_dir_all(&xdg_dir);
        let _ = fs::remove_dir_all(&scan_dir);

        let config = result
            .unwrap()
            .expect("expected the global config to be found");
        assert_eq!(config.tags, vec!["GLOBAL".to_string()]);
    }

    #[test]
    fn load_finds_exact_todorc_filename() {
        let dir = temp_path("exact_todorc");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".todorc"), r#"{"tags": ["NOTE"]}"#).unwrap();

        let config = Config::load(&dir).unwrap().expect("expected a config");
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(config.tags, vec!["NOTE".to_string()]);
    }

    #[test]
    fn load_recurses_into_parent_directories() {
        let dir = temp_path("parent_recursion");
        let child = dir.join("child");
        fs::create_dir_all(&child).unwrap();
        fs::write(dir.join(".todorc.json"), r#"{"tags": ["PARENT"]}"#).unwrap();

        let config = Config::load(&child).unwrap().expect("expected a config");
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(config.tags, vec!["PARENT".to_string()]);
    }

    #[test]
    fn load_from_file_errors_on_missing_file() {
        let path = temp_path("missing").with_extension("json");
        assert!(Config::load_from_file(&path).is_err());
    }

    #[test]
    fn load_from_file_errors_on_unparseable_content() {
        let path = temp_path("garbage").with_extension("toml");
        fs::write(&path, "not: valid { toml or json").unwrap();

        let result = Config::load_from_file(&path);
        let _ = fs::remove_file(&path);

        assert!(result.is_err());
    }

    #[test]
    fn save_writes_json_for_non_toml_extension() {
        let path = temp_path("save_json").with_extension("json");
        let config = Config::default();

        config.save(&path).unwrap();
        let content = fs::read_to_string(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert!(content.trim_start().starts_with('{'));
    }

    #[test]
    fn merge_with_cli_applies_every_override() {
        let mut config = Config {
            exclude: vec!["existing/**".to_string()],
            ..Config::default()
        };

        config.merge_with_cli(CliOptions {
            tags: Some(vec!["CUSTOM".to_string()]),
            include: Some(vec!["*.rs".to_string()]),
            exclude: Some(vec!["extra/**".to_string()]),
            no_color: true,
            ignore_case: true,
            no_require_colon: true,
        });

        assert_eq!(config.tags, vec!["CUSTOM".to_string()]);
        assert_eq!(config.include, vec!["*.rs".to_string()]);
        assert_eq!(
            config.exclude,
            vec!["existing/**".to_string(), "extra/**".to_string()]
        );
        assert!(config.no_color);
        assert!(config.ignore_case);
        assert!(!config.require_colon);
    }

    #[test]
    fn merge_with_cli_is_a_no_op_with_default_options() {
        let config_before = Config::default();
        let mut config = Config::default();

        config.merge_with_cli(CliOptions::default());

        assert_eq!(config.tags, config_before.tags);
        assert_eq!(config.include, config_before.include);
        assert_eq!(config.exclude, config_before.exclude);
        assert_eq!(config.format, config_before.format);
        assert_eq!(config.no_color, config_before.no_color);
        assert_eq!(config.ignore_case, config_before.ignore_case);
        assert_eq!(config.require_colon, config_before.require_colon);
    }

    static TODO_TREE_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn clear_todo_tree_env() {
        for var in [
            "TODO_TREE_TAGS",
            "TODO_TREE_INCLUDE",
            "TODO_TREE_EXCLUDE",
            "TODO_TREE_FORMAT",
            "TODO_TREE_NO_COLOR",
            "TODO_TREE_IGNORE_CASE",
            "TODO_TREE_REQUIRE_COLON",
        ] {
            set_env(var, None);
        }
    }

    #[test]
    fn apply_env_overrides_applies_every_recognized_var() {
        let _lock = TODO_TREE_ENV_LOCK.lock().unwrap();
        clear_todo_tree_env();

        let mut config = Config {
            exclude: vec!["existing/**".to_string()],
            ..Config::default()
        };

        set_env("TODO_TREE_TAGS", Some("CUSTOM, OTHER".as_ref()));
        set_env("TODO_TREE_INCLUDE", Some("*.rs".as_ref()));
        set_env("TODO_TREE_EXCLUDE", Some("extra/**".as_ref()));
        set_env("TODO_TREE_FORMAT", Some("flat".as_ref()));
        set_env("TODO_TREE_NO_COLOR", Some("true".as_ref()));
        set_env("TODO_TREE_IGNORE_CASE", Some("true".as_ref()));
        set_env("TODO_TREE_REQUIRE_COLON", Some("false".as_ref()));
        config.apply_env_overrides().unwrap();
        clear_todo_tree_env();

        assert_eq!(config.tags, vec!["CUSTOM".to_string(), "OTHER".to_string()]);
        assert_eq!(config.include, vec!["*.rs".to_string()]);
        assert_eq!(
            config.exclude,
            vec!["existing/**".to_string(), "extra/**".to_string()]
        );
        assert_eq!(config.format, Some(OutputFormat::Flat));
        assert!(config.no_color);
        assert!(config.ignore_case);
        assert!(!config.require_colon);
    }

    #[test]
    fn apply_env_overrides_rejects_an_unknown_format() {
        let _lock = TODO_TREE_ENV_LOCK.lock().unwrap();
        clear_todo_tree_env();

        set_env("TODO_TREE_FORMAT", Some("yaml".as_ref()));
        let result = Config::default().apply_env_overrides();
        clear_todo_tree_env();

        assert!(matches!(result, Err(Error::Env(_))));
    }

    #[test]
    fn apply_env_overrides_is_a_no_op_when_unset() {
        let _lock = TODO_TREE_ENV_LOCK.lock().unwrap();
        clear_todo_tree_env();

        let before = Config::default();
        let mut config = Config::default();
        config.apply_env_overrides().unwrap();

        assert_eq!(config.tags, before.tags);
        assert_eq!(config.include, before.include);
        assert_eq!(config.exclude, before.exclude);
        assert_eq!(config.format, before.format);
        assert_eq!(config.no_color, before.no_color);
        assert_eq!(config.ignore_case, before.ignore_case);
        assert_eq!(config.require_colon, before.require_colon);
    }

    #[test]
    fn merge_with_cli_ignores_empty_tag_and_include_overrides() {
        let mut config = Config::default();
        let original_tags = config.tags.clone();

        config.merge_with_cli(CliOptions {
            tags: Some(vec![]),
            include: Some(vec![]),
            exclude: Some(vec![]),
            ..Default::default()
        });

        assert_eq!(config.tags, original_tags);
        assert!(config.include.is_empty());
        assert!(config.exclude.is_empty());
    }
}
