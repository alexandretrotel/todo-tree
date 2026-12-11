use directories::BaseDirs;
use std::path::{Path, PathBuf};

const LOCAL_CONFIG_NAMES: [&str; 3] = [".todorc", ".todorc.json", ".todorc.toml"];
const GLOBAL_CONFIG_NAMES: [&str; 2] = ["config.json", "config.toml"];

pub fn local_target(dir: &Path) -> PathBuf {
    dir.ancestors()
        .find_map(local_config)
        .unwrap_or_else(|| dir.join(".todorc.json"))
}

pub(super) fn files(start: &Path) -> Vec<PathBuf> {
    global_config()
        .into_iter()
        .chain(start.ancestors().find_map(local_config))
        .collect()
}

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

fn config_home() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| BaseDirs::new().map(|d| d.config_dir().to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Layer;
    use crate::config::testing::{temp_path, with_xdg};
    use crate::error::Result;
    use std::fs;

    fn load(start: &Path) -> Result<Option<Layer>> {
        let paths = files(start);
        if paths.is_empty() {
            return Ok(None);
        }
        paths
            .iter()
            .try_fold(Layer::default(), |layer, path| {
                Ok(layer.merge(Layer::read_file(path)?))
            })
            .map(Some)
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
    fn load_does_not_recognize_yaml_files() {
        let dir = temp_path("yaml_dir");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".todorc.yaml"), "tags:\n  - TODO\n").unwrap();

        let result = load(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert!(
            result.is_none() || result.unwrap().tags != Some(vec!["TODO".to_string()]),
            ".todorc.yaml must no longer be picked up as a config file"
        );
    }

    #[test]
    fn load_returns_none_when_nothing_found_anywhere() {
        let empty_xdg = temp_path("empty_xdg");
        fs::create_dir_all(&empty_xdg).unwrap();
        let scan_dir = temp_path("no_config_anywhere");
        fs::create_dir_all(&scan_dir).unwrap();

        let result = with_xdg(Some(&empty_xdg), || load(&scan_dir));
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

        let result = with_xdg(Some(&xdg_dir), || load(&scan_dir));
        let _ = fs::remove_dir_all(&xdg_dir);
        let _ = fs::remove_dir_all(&scan_dir);

        let config = result
            .unwrap()
            .expect("expected the global config to be found");
        assert_eq!(config.tags, Some(vec!["GLOBAL".to_string()]));
    }

    #[test]
    fn load_finds_exact_todorc_filename() {
        let dir = temp_path("exact_todorc");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".todorc"), r#"{"tags": ["NOTE"]}"#).unwrap();

        let config = load(&dir).unwrap().expect("expected a config");
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(config.tags, Some(vec!["NOTE".to_string()]));
    }

    #[test]
    fn load_recurses_into_parent_directories() {
        let dir = temp_path("parent_recursion");
        let child = dir.join("child");
        fs::create_dir_all(&child).unwrap();
        fs::write(dir.join(".todorc.json"), r#"{"tags": ["PARENT"]}"#).unwrap();

        let config = load(&child).unwrap().expect("expected a config");
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(config.tags, Some(vec!["PARENT".to_string()]));
    }

    #[test]
    fn load_errors_on_a_broken_parent_config() {
        let dir = temp_path("broken_parent");
        let child = dir.join("child");
        fs::create_dir_all(&child).unwrap();
        fs::write(dir.join(".todorc.json"), "{ not json").unwrap();

        let result = load(&child);
        let _ = fs::remove_dir_all(&dir);

        assert!(result.is_err());
    }

    #[test]
    fn load_merges_global_under_local() {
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

        let result = with_xdg(Some(&xdg_dir), || load(&scan_dir));
        let _ = fs::remove_dir_all(&xdg_dir);
        let _ = fs::remove_dir_all(&scan_dir);

        let layer = result.unwrap().expect("expected merged config");
        assert_eq!(layer.tags, Some(vec!["LOCAL".to_string()]));
        assert_eq!(layer.ignore_case, Some(true));
    }
}
