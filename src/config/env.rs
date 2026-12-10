use super::Config;
use super::de::split_list;
use crate::error::{Error, Result};
use figment::Figment;
use figment::providers::{Env, Serialized};

const ENV_PREFIX: &str = "TODO_TREE_";

impl Config {
    pub(super) fn apply_env_overrides(&mut self) -> Result<()> {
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::testing::set_env;
    use crate::render::OutputFormat;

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
}
