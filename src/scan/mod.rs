mod file_filter;
mod matcher;

pub use file_filter::{FileFilter, ScanOptions};
pub use matcher::{MatchOptions, Matcher};

use crate::domain::{Item, Report};
use crate::fs::dir_of;
use ignore::WalkState;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Instant;

pub struct Scanner {
    matcher: Matcher,
    filter: FileFilter,
}

impl Scanner {
    pub fn new(matcher: Matcher, filter: FileFilter) -> Self {
        Self { matcher, filter }
    }

    pub fn filter(&self) -> &FileFilter {
        &self.filter
    }

    pub fn scan(&self) -> Report {
        let start = Instant::now();
        let base = dir_of(self.filter.root());

        let (tx, rx) = mpsc::channel::<(PathBuf, Vec<Item>)>();
        self.filter.walker().build_parallel().run(|| {
            let matcher = self.matcher.clone();
            let tx = tx.clone();
            Box::new(move |entry| {
                let Ok(entry) = entry else {
                    return WalkState::Continue;
                };
                let path = entry.path();
                if !entry.file_type().is_some_and(|t| t.is_file()) {
                    return WalkState::Continue;
                }
                let items = matcher.parse_file(path).unwrap_or_default();
                let _ = tx.send((path.to_path_buf(), items));
                WalkState::Continue
            })
        });
        drop(tx);

        let mut result = Report::new(base.to_path_buf());
        for (path, items) in rx {
            let path = path
                .strip_prefix(base)
                .map_or(path.clone(), Path::to_path_buf);
            result.add_file(path, items);
        }
        result.duration = start.elapsed();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::TagSet;
    use crate::error::Result;
    use std::fs;
    use tempfile::TempDir;

    fn parser() -> Matcher {
        Matcher::new(&TagSet::new(&["TODO", "FIXME"]), MatchOptions::default()).unwrap()
    }

    fn scanner(dir: &Path, options: ScanOptions) -> Result<Scanner> {
        Ok(Scanner::new(parser(), FileFilter::new(dir, options)?))
    }

    #[test]
    fn default_options_have_no_limits() {
        let options = ScanOptions::default();
        assert_eq!(options.max_depth, 0);
        assert!(!options.hidden);
        assert!(!options.follow_links);
        assert!(options.include.is_empty());
        assert!(options.exclude.is_empty());
    }

    #[test]
    fn scan_finds_todos_and_counts_all_files() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        fs::write(dir.join("a.rs"), "// TODO: fix this\nfn main() {}\n").unwrap();
        fs::write(dir.join("b.rs"), "fn main() {}\n").unwrap();

        let result = scanner(dir, ScanOptions::default())
            .map(|s| s.scan())
            .unwrap();

        assert_eq!(result.summary().total_count, 1);
        assert_eq!(result.summary().files_with_todos, 1);
        assert_eq!(result.summary().files_scanned, 2);
    }

    #[test]
    fn scan_errors_on_nonexistent_path() {
        let dir =
            std::env::temp_dir().join("todo_tree_scanner_test_missing_dir_definitely_not_here");
        let result = scanner(&dir, ScanOptions::default()).map(|s| s.scan());
        assert!(result.is_err());
    }

    #[test]
    #[cfg(unix)]
    fn scan_skips_broken_symlinks() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        fs::write(dir.join("real.rs"), "// TODO: real file\n").unwrap();
        std::os::unix::fs::symlink(dir.join("does_not_exist.rs"), dir.join("dangling.rs")).unwrap();

        let result = scanner(dir, ScanOptions::default())
            .map(|s| s.scan())
            .unwrap();

        assert_eq!(result.summary().total_count, 1);
    }

    #[test]
    fn scan_respects_include_patterns() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        fs::write(dir.join("a.rs"), "// TODO: rust file\n").unwrap();
        fs::write(dir.join("b.py"), "# TODO: python file\n").unwrap();

        let options = ScanOptions {
            include: vec!["*.rs".to_string()],
            ..Default::default()
        };
        let result = scanner(dir, options).map(|s| s.scan()).unwrap();

        assert_eq!(result.summary().total_count, 1);
    }

    #[test]
    fn scan_respects_exclude_patterns() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        fs::write(dir.join("a.rs"), "// TODO: keep\n").unwrap();
        fs::write(dir.join("b.rs"), "// TODO: drop\n").unwrap();

        let options = ScanOptions {
            exclude: vec!["b.rs".to_string()],
            ..Default::default()
        };
        let result = scanner(dir, options).map(|s| s.scan()).unwrap();

        assert_eq!(result.summary().total_count, 1);
    }

    #[test]
    fn scan_errors_on_invalid_include_pattern() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();

        let options = ScanOptions {
            include: vec!["[".to_string()],
            ..Default::default()
        };
        let result = scanner(dir, options).map(|s| s.scan());

        assert!(result.is_err());
    }

    #[test]
    fn scan_skips_hidden_files_by_default() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        fs::write(dir.join(".hidden.rs"), "// TODO: hidden\n").unwrap();

        let result = scanner(dir, ScanOptions::default())
            .map(|s| s.scan())
            .unwrap();

        assert_eq!(result.summary().total_count, 0);
    }

    #[test]
    fn scan_includes_hidden_files_when_enabled() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        fs::write(dir.join(".hidden.rs"), "// TODO: hidden\n").unwrap();

        let options = ScanOptions {
            hidden: true,
            ..Default::default()
        };
        let result = scanner(dir, options).map(|s| s.scan()).unwrap();

        assert_eq!(result.summary().total_count, 1);
    }

    #[test]
    fn scan_respects_max_depth() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        let nested = dir.join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::write(dir.join("top.rs"), "// TODO: top\n").unwrap();
        fs::write(nested.join("deep.rs"), "// TODO: deep\n").unwrap();

        let options = ScanOptions {
            max_depth: 1,
            ..Default::default()
        };
        let result = scanner(dir, options).map(|s| s.scan()).unwrap();

        assert_eq!(result.summary().total_count, 1);
    }

    #[test]
    fn scan_counts_unparseable_files_as_scanned() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        fs::write(dir.join("bad.rs"), [0xFF, 0xFE, 0xFD]).unwrap();

        let result = scanner(dir, ScanOptions::default())
            .map(|s| s.scan())
            .unwrap();

        assert_eq!(result.summary().files_scanned, 1);
        assert_eq!(result.summary().total_count, 0);
    }

    #[test]
    fn repeated_scans_apply_include_patterns_each_time() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        fs::write(dir.join("a.rs"), "// TODO: rust file\n").unwrap();
        fs::write(dir.join("b.py"), "# TODO: python file\n").unwrap();

        let options = ScanOptions {
            include: vec!["*.rs".to_string()],
            ..Default::default()
        };
        let s = scanner(dir, options).unwrap();

        let first = s.scan();
        let second = s.scan();

        assert_eq!(first.summary().total_count, 1);
        assert_eq!(second.summary().total_count, 1);
    }

    #[test]
    fn scan_finds_todos_across_many_files_in_parallel() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path();
        for i in 0..50 {
            fs::write(dir.join(format!("f{i}.rs")), format!("// TODO: item {i}\n")).unwrap();
        }

        let result = scanner(dir, ScanOptions::default())
            .map(|s| s.scan())
            .unwrap();

        assert_eq!(result.summary().total_count, 50);
        assert_eq!(result.summary().files_with_todos, 50);
        assert_eq!(result.summary().files_scanned, 50);
    }
}
