use std::path::Path;

pub fn relative_display(path: &Path, base: Option<&Path>) -> String {
    let Some(base) = base else {
        return path.display().to_string();
    };
    match path.strip_prefix(base) {
        Ok(rel) if !rel.as_os_str().is_empty() => rel.display().to_string(),
        Ok(_) => path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string()),
        Err(_) => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_base() {
        assert_eq!(
            relative_display(Path::new("/repo/src/main.rs"), Some(Path::new("/repo"))),
            "src/main.rs"
        );
    }

    #[test]
    fn uses_file_name_when_base_is_the_file() {
        let path = Path::new("/repo/src/main.rs");
        assert_eq!(relative_display(path, Some(path)), "main.rs");
    }

    #[test]
    fn falls_back_to_full_path_outside_base() {
        let path = Path::new("/repo/src/main.rs");
        assert_eq!(
            relative_display(path, Some(Path::new("/other"))),
            path.display().to_string()
        );
    }

    #[test]
    fn uses_full_path_without_base() {
        let path = Path::new("src/main.rs");
        assert_eq!(relative_display(path, None), path.display().to_string());
    }
}
