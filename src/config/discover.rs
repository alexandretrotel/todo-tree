use super::ConfigFormat;
use std::path::{Path, PathBuf};

const FORMATS: [ConfigFormat; 2] = [ConfigFormat::Json, ConfigFormat::Toml];

pub fn local_target(dir: &Path) -> PathBuf {
    nearest(dir).unwrap_or_else(|| dir.join(ConfigFormat::Json.local_file_name()))
}

pub(super) fn nearest(start: &Path) -> Option<PathBuf> {
    start.ancestors().find_map(|dir| {
        FORMATS
            .iter()
            .map(|format| dir.join(format.local_file_name()))
            .find(|path| path.exists())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::testing::temp_path;
    use std::fs;

    #[test]
    fn nearest_ignores_unsupported_file_names() {
        let dir = temp_path("unsupported_names");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".todorc"), r#"{"tags": ["NOTE"]}"#).unwrap();
        fs::write(dir.join(".todorc.yaml"), "tags:\n  - TODO\n").unwrap();

        let found = nearest(&dir);
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(found, None);
    }

    #[test]
    fn nearest_prefers_json_over_toml() {
        let dir = temp_path("json_over_toml");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".todorc.json"), "{}").unwrap();
        fs::write(dir.join(".todorc.toml"), "").unwrap();

        let found = nearest(&dir);
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(found, Some(dir.join(".todorc.json")));
    }

    #[test]
    fn nearest_recurses_into_parent_directories() {
        let dir = temp_path("parent_recursion");
        let child = dir.join("child");
        fs::create_dir_all(&child).unwrap();
        fs::write(dir.join(".todorc.toml"), "").unwrap();

        let found = nearest(&child);
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(found, Some(dir.join(".todorc.toml")));
    }

    #[test]
    fn nearest_stops_at_the_closest_config() {
        let dir = temp_path("closest");
        let child = dir.join("child");
        fs::create_dir_all(&child).unwrap();
        fs::write(dir.join(".todorc.json"), "{}").unwrap();
        fs::write(child.join(".todorc.json"), "{}").unwrap();

        let found = nearest(&child);
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(found, Some(child.join(".todorc.json")));
    }

    #[test]
    fn local_target_defaults_to_json_in_the_given_dir() {
        let dir = temp_path("no_config_target");
        fs::create_dir_all(&dir).unwrap();

        let target = local_target(&dir);
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(target, dir.join(".todorc.json"));
    }
}
