use super::ConfigFormat;
use directories::BaseDirs;
use std::path::{Path, PathBuf};

const LOCAL_CONFIG_NAMES: [&str; 3] = [
    ".todorc",
    ConfigFormat::Json.local_file_name(),
    ConfigFormat::Toml.local_file_name(),
];
const GLOBAL_CONFIG_NAMES: [&str; 2] = ["config.json", "config.toml"];

pub fn local_target(dir: &Path) -> PathBuf {
    dir.ancestors()
        .find_map(local_config)
        .unwrap_or_else(|| dir.join(ConfigFormat::Json.local_file_name()))
}

pub(super) fn files(start: &Path) -> Vec<PathBuf> {
    global_config()
        .into_iter()
        .chain(start.ancestors().find_map(local_config))
        .collect()
}

fn global_config() -> Option<PathBuf> {
    first_existing(&config_home()?.join("todo-tree"), &GLOBAL_CONFIG_NAMES)
}

fn local_config(dir: &Path) -> Option<PathBuf> {
    first_existing(dir, &LOCAL_CONFIG_NAMES)
}

fn config_home() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| BaseDirs::new().map(|d| d.config_dir().to_path_buf()))
}

fn first_existing(dir: &Path, names: &[&str]) -> Option<PathBuf> {
    names
        .iter()
        .map(|name| dir.join(name))
        .find(|path| path.exists())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::config::testing::{temp_path, with_xdg};
    use crate::domain::default_tag_names;
    use crate::error::Result;
    use std::fs;

    fn resolve(xdg: Option<&Path>, start: &Path) -> Result<Config> {
        with_xdg(xdg, || Config::resolve(start, None))
    }

    fn platform_config_dir() -> Option<PathBuf> {
        BaseDirs::new().map(|d| d.config_dir().to_path_buf())
    }

    #[test]
    fn config_home_prefers_xdg_config_home_when_set() {
        let dir = temp_path("xdg");
        assert_eq!(with_xdg(Some(&dir), config_home), Some(dir));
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
    fn resolve_does_not_recognize_yaml_files() {
        let dir = temp_path("yaml_dir");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".todorc.yaml"), "tags:\n  - TODO\n").unwrap();

        let config = resolve(None, &dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_ne!(
            config.tags,
            vec!["TODO".to_string()],
            ".todorc.yaml must no longer be picked up as a config file"
        );
    }

    #[test]
    fn resolve_returns_defaults_when_nothing_found_anywhere() {
        let empty_xdg = temp_path("empty_xdg");
        fs::create_dir_all(&empty_xdg).unwrap();
        let scan_dir = temp_path("no_config_anywhere");
        fs::create_dir_all(&scan_dir).unwrap();

        let result = resolve(Some(&empty_xdg), &scan_dir);
        let _ = fs::remove_dir_all(&empty_xdg);
        let _ = fs::remove_dir_all(&scan_dir);

        assert_eq!(result.unwrap().tags, default_tag_names());
    }

    #[test]
    fn resolve_falls_back_to_global_config_dir() {
        let xdg_dir = temp_path("global_xdg");
        let todo_tree_dir = xdg_dir.join("todo-tree");
        fs::create_dir_all(&todo_tree_dir).unwrap();
        fs::write(todo_tree_dir.join("config.json"), r#"{"tags": ["GLOBAL"]}"#).unwrap();
        let scan_dir = temp_path("global_scan_target");
        fs::create_dir_all(&scan_dir).unwrap();

        let result = resolve(Some(&xdg_dir), &scan_dir);
        let _ = fs::remove_dir_all(&xdg_dir);
        let _ = fs::remove_dir_all(&scan_dir);

        assert_eq!(result.unwrap().tags, vec!["GLOBAL".to_string()]);
    }

    #[test]
    fn resolve_finds_exact_todorc_filename() {
        let dir = temp_path("exact_todorc");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".todorc"), r#"{"tags": ["NOTE"]}"#).unwrap();

        let config = resolve(None, &dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(config.tags, vec!["NOTE".to_string()]);
    }

    #[test]
    fn resolve_recurses_into_parent_directories() {
        let dir = temp_path("parent_recursion");
        let child = dir.join("child");
        fs::create_dir_all(&child).unwrap();
        fs::write(dir.join(".todorc.json"), r#"{"tags": ["PARENT"]}"#).unwrap();

        let config = resolve(None, &child).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(config.tags, vec!["PARENT".to_string()]);
    }

    #[test]
    fn resolve_errors_on_a_broken_parent_config() {
        let dir = temp_path("broken_parent");
        let child = dir.join("child");
        fs::create_dir_all(&child).unwrap();
        fs::write(dir.join(".todorc.json"), "{ not json").unwrap();

        let result = resolve(None, &child);
        let _ = fs::remove_dir_all(&dir);

        assert!(result.is_err());
    }

    #[test]
    fn resolve_merges_global_under_local() {
        let xdg_dir = temp_path("merge_xdg");
        let todo_tree_dir = xdg_dir.join("todo-tree");
        fs::create_dir_all(&todo_tree_dir).unwrap();
        fs::write(
            todo_tree_dir.join("config.json"),
            r#"{"tags": ["GLOBAL"], "ignore_case": true}"#,
        )
        .unwrap();
        let scan_dir = temp_path("merge_scan");
        fs::create_dir_all(&scan_dir).unwrap();
        fs::write(scan_dir.join(".todorc.json"), r#"{"tags": ["LOCAL"]}"#).unwrap();

        let config = resolve(Some(&xdg_dir), &scan_dir).unwrap();
        let _ = fs::remove_dir_all(&xdg_dir);
        let _ = fs::remove_dir_all(&scan_dir);

        assert_eq!(config.tags, vec!["LOCAL".to_string()]);
        assert!(config.ignore_case);
    }
}
