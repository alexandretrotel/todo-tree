use super::PrintOptions;
use crate::utils::path::path_relative_to;
use std::path::Path;

pub fn display_path(path: &Path, options: &PrintOptions) -> String {
    if options.full_paths {
        path.display().to_string()
    } else {
        path_relative_to(path, options.base_path.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn options() -> PrintOptions {
        PrintOptions::default()
    }

    #[test]
    fn display_path_uses_full_path_when_requested() {
        let opts = PrintOptions {
            full_paths: true,
            ..options()
        };
        let path = PathBuf::from("src/main.rs");
        assert_eq!(display_path(&path, &opts), path.display().to_string());
    }

    #[test]
    fn display_path_strips_base_path_when_set() {
        let opts = PrintOptions {
            base_path: Some(PathBuf::from("/repo")),
            ..options()
        };
        let path = PathBuf::from("/repo/src/main.rs");
        assert_eq!(display_path(&path, &opts), "src/main.rs");
    }

    #[test]
    fn display_path_uses_file_name_when_base_is_the_file() {
        let path = PathBuf::from("/repo/src/main.rs");
        let opts = PrintOptions {
            base_path: Some(path.clone()),
            ..options()
        };
        assert_eq!(display_path(&path, &opts), "main.rs");
    }

    #[test]
    fn display_path_falls_back_when_strip_prefix_fails() {
        let opts = PrintOptions {
            base_path: Some(PathBuf::from("/other")),
            ..options()
        };
        let path = PathBuf::from("/repo/src/main.rs");
        assert_eq!(display_path(&path, &opts), path.display().to_string());
    }

    #[test]
    fn display_path_uses_display_when_no_base_path() {
        let path = PathBuf::from("src/main.rs");
        assert_eq!(display_path(&path, &options()), path.display().to_string());
    }
}
