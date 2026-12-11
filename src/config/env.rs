use super::Layer;
use crate::error::{Error, Result};
use figment::Figment;
use figment::providers::Env;

const ENV_PREFIX: &str = "TODO_TREE_";

impl Layer {
    pub(super) fn from_env() -> Result<Self> {
        let set = |key: &str| {
            std::env::var_os(format!("{ENV_PREFIX}{}", key.to_ascii_uppercase()))
                .is_some_and(|value| !value.is_empty())
        };
        Figment::from(Env::prefixed(ENV_PREFIX).filter(move |key| set(key.as_str())))
            .extract()
            .map_err(|source| Error::Env(Box::new(source)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::testing::set_env;
    use crate::domain::OutputFormat;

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

        set_env("TODO_TREE_TAGS", Some("CUSTOM, OTHER".as_ref()));
        set_env("TODO_TREE_INCLUDE", Some("*.rs".as_ref()));
        set_env("TODO_TREE_EXCLUDE", Some("extra/**".as_ref()));
        set_env("TODO_TREE_FORMAT", Some("flat".as_ref()));
        set_env("TODO_TREE_NO_COLOR", Some("true".as_ref()));
        set_env("TODO_TREE_IGNORE_CASE", Some("true".as_ref()));
        set_env("TODO_TREE_REQUIRE_COLON", Some("false".as_ref()));
        let layer = Layer::from_env().unwrap();
        clear_todo_tree_env();

        assert_eq!(
            layer.tags,
            Some(vec!["CUSTOM".to_string(), "OTHER".to_string()])
        );
        assert_eq!(layer.include, Some(vec!["*.rs".to_string()]));
        assert_eq!(layer.exclude, Some(vec!["extra/**".to_string()]));
        assert_eq!(layer.format, Some(OutputFormat::Flat));
        assert_eq!(layer.no_color, Some(true));
        assert_eq!(layer.ignore_case, Some(true));
        assert_eq!(layer.require_colon, Some(false));
    }

    #[test]
    fn apply_env_overrides_rejects_an_unknown_format() {
        let _lock = TODO_TREE_ENV_LOCK.lock().unwrap();
        clear_todo_tree_env();

        set_env("TODO_TREE_FORMAT", Some("yaml".as_ref()));
        let result = Layer::from_env();
        clear_todo_tree_env();

        assert!(matches!(result, Err(Error::Env(_))));
    }

    #[test]
    fn apply_env_overrides_is_a_no_op_when_unset() {
        let _lock = TODO_TREE_ENV_LOCK.lock().unwrap();
        clear_todo_tree_env();

        assert_eq!(Layer::from_env().unwrap(), Layer::default());
    }
}
