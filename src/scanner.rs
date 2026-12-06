use crate::error::{Error, Result};
use crate::model::{ScanResult, TodoItem};
use crate::parser::TodoParser;
use ignore::overrides::{Override, OverrideBuilder};
use ignore::{WalkBuilder, WalkState};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::mpsc;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub max_depth: usize,
    pub follow_links: bool,
    pub hidden: bool,
    pub threads: usize,
    pub respect_gitignore: bool,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            include: Vec::new(),
            exclude: Vec::new(),
            max_depth: 0,
            follow_links: false,
            hidden: false,
            threads: 0,
            respect_gitignore: true,
        }
    }
}

pub struct Scanner {
    parser: TodoParser,
    options: ScanOptions,
    overrides: OnceLock<Override>,
}

impl Scanner {
    pub fn new(parser: TodoParser, options: ScanOptions) -> Self {
        Self {
            parser,
            options,
            overrides: OnceLock::new(),
        }
    }

    pub fn scan(&self, root: &Path) -> Result<ScanResult> {
        let start = Instant::now();
        let root = root.canonicalize().map_err(|source| Error::Read {
            path: root.to_path_buf(),
            source,
        })?;

        let mut result = ScanResult::default();
        let mut builder = WalkBuilder::new(&root);

        builder
            .hidden(!self.options.hidden)
            .filter_entry(|entry| entry.file_name() != ".git")
            .follow_links(self.options.follow_links)
            .git_ignore(self.options.respect_gitignore)
            .git_global(self.options.respect_gitignore)
            .git_exclude(self.options.respect_gitignore);

        if self.options.max_depth > 0 {
            builder.max_depth(Some(self.options.max_depth));
        }

        if self.options.threads > 0 {
            builder.threads(self.options.threads);
        }

        if !self.options.include.is_empty() || !self.options.exclude.is_empty() {
            let overrides = self.build_overrides(&root)?;
            builder.overrides(overrides);
        }

        let (tx, rx) = mpsc::channel::<(PathBuf, Vec<TodoItem>)>();
        let parser = &self.parser;

        builder.build_parallel().run(|| {
            let parser = parser.clone();
            let tx = tx.clone();

            Box::new(move |entry| {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(_) => return WalkState::Continue,
                };

                let path = entry.path();

                if path.is_dir() {
                    return WalkState::Continue;
                }

                if let Some(file_type) = entry.file_type()
                    && !file_type.is_file()
                {
                    return WalkState::Continue;
                }

                let items = parser.parse_file(path).unwrap_or_default();
                let _ = tx.send((path.to_path_buf(), items));

                WalkState::Continue
            })
        });

        drop(tx);
        for (path, items) in rx {
            result.add_file(path, items);
        }

        result.summary.duration_ms = start.elapsed().as_millis();

        Ok(result)
    }

    fn build_overrides(&self, root: &Path) -> Result<Override> {
        if let Some(overrides) = self.overrides.get() {
            return Ok(overrides.clone());
        }

        let overrides = build_overrides(root, &self.options.include, &self.options.exclude)?
            .unwrap_or_else(Override::empty);
        let _ = self.overrides.set(overrides.clone());

        Ok(overrides)
    }
}

pub fn build_overrides(
    root: &Path,
    include: &[String],
    exclude: &[String],
) -> Result<Option<Override>> {
    if include.is_empty() && exclude.is_empty() {
        return Ok(None);
    }

    let mut builder = OverrideBuilder::new(root);
    for pattern in include {
        builder.add(pattern).map_err(|source| Error::Pattern {
            kind: "include",
            pattern: pattern.clone(),
            source,
        })?;
    }
    for pattern in exclude {
        builder
            .add(&format!("!{pattern}"))
            .map_err(|source| Error::Pattern {
                kind: "exclude",
                pattern: pattern.clone(),
                source,
            })?;
    }

    builder.build().map(Some).map_err(Error::Overrides)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{ParserOptions, TodoParser};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("todo_tree_scanner_test_{name}_{unique}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn parser() -> TodoParser {
        TodoParser::new(
            &["TODO".to_string(), "FIXME".to_string()],
            ParserOptions::default(),
        )
        .unwrap()
    }

    fn scanner(options: ScanOptions) -> Scanner {
        Scanner::new(parser(), options)
    }

    #[test]
    fn default_options_respect_gitignore_and_no_limits() {
        let options = ScanOptions::default();
        assert!(options.respect_gitignore);
        assert_eq!(options.max_depth, 0);
        assert_eq!(options.threads, 0);
        assert!(!options.hidden);
        assert!(!options.follow_links);
        assert!(options.include.is_empty());
        assert!(options.exclude.is_empty());
    }

    #[test]
    fn scan_finds_todos_and_counts_all_files() {
        let dir = temp_dir("basic");
        fs::write(dir.join("a.rs"), "// TODO: fix this\nfn main() {}\n").unwrap();
        fs::write(dir.join("b.rs"), "fn main() {}\n").unwrap();

        let result = scanner(ScanOptions::default()).scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.summary.total_count, 1);
        assert_eq!(result.summary.files_with_todos, 1);
        assert_eq!(result.summary.files_scanned, 2);
    }

    #[test]
    fn scan_errors_on_nonexistent_path() {
        let dir =
            std::env::temp_dir().join("todo_tree_scanner_test_missing_dir_definitely_not_here");
        let result = scanner(ScanOptions::default()).scan(&dir);
        assert!(result.is_err());
    }

    #[test]
    #[cfg(unix)]
    fn scan_skips_broken_symlinks() {
        let dir = temp_dir("broken_symlink");
        fs::write(dir.join("real.rs"), "// TODO: real file\n").unwrap();
        std::os::unix::fs::symlink(dir.join("does_not_exist.rs"), dir.join("dangling.rs")).unwrap();

        let result = scanner(ScanOptions::default()).scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.summary.total_count, 1);
    }

    #[test]
    fn scan_respects_include_patterns() {
        let dir = temp_dir("include");
        fs::write(dir.join("a.rs"), "// TODO: rust file\n").unwrap();
        fs::write(dir.join("b.py"), "# TODO: python file\n").unwrap();

        let options = ScanOptions {
            include: vec!["*.rs".to_string()],
            ..Default::default()
        };
        let result = scanner(options).scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.summary.total_count, 1);
    }

    #[test]
    fn scan_respects_exclude_patterns() {
        let dir = temp_dir("exclude");
        fs::write(dir.join("a.rs"), "// TODO: keep\n").unwrap();
        fs::write(dir.join("b.rs"), "// TODO: drop\n").unwrap();

        let options = ScanOptions {
            exclude: vec!["b.rs".to_string()],
            ..Default::default()
        };
        let result = scanner(options).scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.summary.total_count, 1);
    }

    #[test]
    fn scan_errors_on_invalid_include_pattern() {
        let dir = temp_dir("bad_pattern");

        let options = ScanOptions {
            include: vec!["[".to_string()],
            ..Default::default()
        };
        let result = scanner(options).scan(&dir);
        let _ = fs::remove_dir_all(&dir);

        assert!(result.is_err());
    }

    #[test]
    fn scan_skips_hidden_files_by_default() {
        let dir = temp_dir("hidden");
        fs::write(dir.join(".hidden.rs"), "// TODO: hidden\n").unwrap();

        let result = scanner(ScanOptions::default()).scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.summary.total_count, 0);
    }

    #[test]
    fn scan_includes_hidden_files_when_enabled() {
        let dir = temp_dir("hidden_enabled");
        fs::write(dir.join(".hidden.rs"), "// TODO: hidden\n").unwrap();

        let options = ScanOptions {
            hidden: true,
            ..Default::default()
        };
        let result = scanner(options).scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.summary.total_count, 1);
    }

    #[test]
    fn scan_respects_max_depth() {
        let dir = temp_dir("depth");
        let nested = dir.join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::write(dir.join("top.rs"), "// TODO: top\n").unwrap();
        fs::write(nested.join("deep.rs"), "// TODO: deep\n").unwrap();

        let options = ScanOptions {
            max_depth: 1,
            ..Default::default()
        };
        let result = scanner(options).scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.summary.total_count, 1);
    }

    #[test]
    fn scan_counts_unparseable_files_as_scanned() {
        let dir = temp_dir("bad_utf8");
        fs::write(dir.join("bad.rs"), [0xFF, 0xFE, 0xFD]).unwrap();

        let result = scanner(ScanOptions::default()).scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.summary.files_scanned, 1);
        assert_eq!(result.summary.total_count, 0);
    }

    #[test]
    fn scan_uses_custom_thread_count() {
        let dir = temp_dir("threads");
        fs::write(dir.join("a.rs"), "// TODO: threaded\n").unwrap();

        let options = ScanOptions {
            threads: 2,
            ..Default::default()
        };
        let result = scanner(options).scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.summary.total_count, 1);
    }

    #[test]
    fn scan_reuses_cached_overrides_across_repeated_calls() {
        let dir = temp_dir("reused_overrides");
        fs::write(dir.join("a.rs"), "// TODO: rust file\n").unwrap();
        fs::write(dir.join("b.py"), "# TODO: python file\n").unwrap();

        let options = ScanOptions {
            include: vec!["*.rs".to_string()],
            ..Default::default()
        };
        let s = scanner(options);

        let first = s.scan(&dir).unwrap();
        let second = s.scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(first.summary.total_count, 1);
        assert_eq!(second.summary.total_count, 1);
    }

    #[test]
    fn scan_finds_todos_across_many_files_in_parallel() {
        let dir = temp_dir("parallel_many_files");
        for i in 0..50 {
            fs::write(dir.join(format!("f{i}.rs")), format!("// TODO: item {i}\n")).unwrap();
        }

        let options = ScanOptions {
            threads: 4,
            ..Default::default()
        };
        let result = scanner(options).scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.summary.total_count, 50);
        assert_eq!(result.summary.files_with_todos, 50);
        assert_eq!(result.summary.files_scanned, 50);
    }
}
