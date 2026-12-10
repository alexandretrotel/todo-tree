use crate::error::{Error, Result};
use crate::model::ScanResult;
use crate::utils::path::path_relative_to;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub struct Baseline {
    counts: HashMap<BaselineKey, usize>,
}

impl Baseline {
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

    pub fn parse(content: &str) -> serde_json::Result<Self> {
        let file: BaselineFile = serde_json::from_str(content)?;
        let mut counts = HashMap::new();
        for entry in file.files {
            for item in entry.items {
                let key = BaselineKey {
                    path: entry.path.clone(),
                    tag: item.tag,
                    message: item.message,
                };
                *counts.entry(key).or_insert(0) += 1;
            }
        }
        Ok(Self { counts })
    }

    pub fn subtract(&self, result: &mut ScanResult, root: &Path) {
        let mut remaining = self.counts.clone();
        let mut drop: HashSet<(PathBuf, usize)> = HashSet::new();

        for (path, items) in result.files() {
            let display = path_relative_to(path, Some(root));
            for (idx, item) in items.iter().enumerate() {
                let key = BaselineKey {
                    path: display.clone(),
                    tag: item.tag.to_string(),
                    message: item.message.clone(),
                };
                if let Some(count) = remaining.get_mut(&key)
                    && *count > 0
                {
                    *count -= 1;
                    drop.insert((path.to_path_buf(), idx));
                }
            }
        }

        let mut positions: HashMap<PathBuf, usize> = HashMap::new();
        result.retain(|path, _| {
            let idx = positions.entry(path.to_path_buf()).or_insert(0);
            let keep = !drop.contains(&(path.to_path_buf(), *idx));
            *idx += 1;
            keep
        });
    }
}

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

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct BaselineKey {
    path: String,
    tag: String,
    message: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::item;

    fn todo(message: &str, line: usize) -> crate::model::TodoItem {
        crate::model::TodoItem {
            message: message.to_string(),
            ..item("TODO", line)
        }
    }

    #[test]
    fn subtract_removes_known_items_even_if_moved() {
        let baseline = Baseline::parse(
            r#"{"files":[{"path":"a.rs","items":[{"tag":"TODO","message":"old","line":1}]}]}"#,
        )
        .unwrap();

        let mut result = ScanResult::default();
        result.add_file(
            PathBuf::from("/repo/a.rs"),
            vec![todo("old", 40), todo("new", 41)],
        );

        baseline.subtract(&mut result, Path::new("/repo"));

        let items: Vec<_> = result.items().collect();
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

        let mut result = ScanResult::default();
        result.add_file(
            PathBuf::from("/repo/a.rs"),
            vec![todo("dup", 1), todo("dup", 2)],
        );

        baseline.subtract(&mut result, Path::new("/repo"));

        assert_eq!(result.summary.total_count, 1);
    }
}
