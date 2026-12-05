//! Filtering a scan against a previously saved `todo-tree scan --json`
//! output, so only TODO items that weren't there before are reported.

use crate::core::ScanResult;
use crate::error::{Error, Result};
use crate::printer::PrintOptions;
use crate::printer::utils::format_path;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Deserialize)]
struct BaselineFile {
    #[serde(default)]
    files: Vec<BaselineEntry>,
}

#[derive(Debug, Deserialize)]
struct BaselineEntry {
    path: String,
    #[serde(default)]
    items: Vec<BaselineItem>,
}

#[derive(Debug, Deserialize)]
struct BaselineItem {
    tag: String,
    message: String,
}

/// TODO items recorded in a baseline, counted by (path, tag, message).
/// Line numbers are ignored so items that only moved still match.
#[derive(Debug, Default)]
pub struct Baseline {
    counts: HashMap<(String, String, String), usize>,
}

impl Baseline {
    /// Loads a baseline from a JSON file written by `todo-tree scan --json`.
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&content).map_err(|source| Error::Baseline {
            path: path.to_path_buf(),
            source,
        })
    }

    /// Parses baseline JSON (the `todo-tree scan --json` format).
    pub fn parse(content: &str) -> serde_json::Result<Self> {
        let file: BaselineFile = serde_json::from_str(content)?;
        let mut counts = HashMap::new();
        for entry in file.files {
            for item in entry.items {
                *counts
                    .entry((entry.path.clone(), item.tag, item.message))
                    .or_insert(0) += 1;
            }
        }
        Ok(Self { counts })
    }

    /// Removes items present in the baseline from `result`. Paths are
    /// compared after formatting with `options` (as the JSON output does),
    /// so the baseline must have been written from the same scan root.
    pub fn subtract(&self, result: &mut ScanResult, options: &PrintOptions) {
        let mut remaining = self.counts.clone();
        let mut files: Vec<_> = result.files_map.keys().cloned().collect();
        files.sort();
        let mut drop: HashMap<std::path::PathBuf, Vec<usize>> = HashMap::new();

        for path in files {
            let display = format_path(&path, options);
            for (idx, item) in result.files_map[&path].iter().enumerate() {
                let key = (display.clone(), item.tag.clone(), item.message.clone());
                if let Some(count) = remaining.get_mut(&key)
                    && *count > 0
                {
                    *count -= 1;
                    drop.entry(path.clone()).or_default().push(idx);
                }
            }
        }

        let mut positions: HashMap<std::path::PathBuf, usize> = HashMap::new();
        result.retain(|path, _| {
            let idx = positions.entry(path.to_path_buf()).or_insert(0);
            let keep = !drop.get(path).is_some_and(|d| d.contains(idx));
            *idx += 1;
            keep
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{TodoItem, TodoPriority};
    use std::path::PathBuf;

    fn item(tag: &str, message: &str, line: usize) -> TodoItem {
        TodoItem {
            tag: tag.to_string(),
            message: message.to_string(),
            line,
            column: 1,
            line_content: None,
            author: None,
            priority: TodoPriority::from_tag(tag),
            blame: None,
        }
    }

    #[test]
    fn subtract_removes_known_items_even_if_moved() {
        let baseline = Baseline::parse(
            r#"{"files":[{"path":"a.rs","items":[{"tag":"TODO","message":"old","line":1}]}]}"#,
        )
        .unwrap();

        let mut result = ScanResult::new(PathBuf::from("/repo"));
        result.add_file(
            PathBuf::from("/repo/a.rs"),
            vec![item("TODO", "old", 40), item("TODO", "new", 41)],
        );

        let options = PrintOptions {
            base_path: Some(PathBuf::from("/repo")),
            ..PrintOptions::default()
        };
        baseline.subtract(&mut result, &options);

        let items = result.all_items();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].1.message, "new");
        assert_eq!(result.summary.total_count, 1);
    }

    #[test]
    fn subtract_only_removes_as_many_duplicates_as_recorded() {
        let baseline = Baseline::parse(
            r#"{"files":[{"path":"a.rs","items":[{"tag":"TODO","message":"dup"}]}]}"#,
        )
        .unwrap();

        let mut result = ScanResult::new(PathBuf::from("/repo"));
        result.add_file(
            PathBuf::from("/repo/a.rs"),
            vec![item("TODO", "dup", 1), item("TODO", "dup", 2)],
        );

        let options = PrintOptions {
            base_path: Some(PathBuf::from("/repo")),
            ..PrintOptions::default()
        };
        baseline.subtract(&mut result, &options);

        assert_eq!(result.summary.total_count, 1);
    }
}
