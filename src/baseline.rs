use crate::domain::Report;
use crate::error::{Error, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Default)]
pub struct Baseline {
    counts: HashMap<BaselineKey, usize>,
}

impl Baseline {
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path).map_err(Error::read(path))?;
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

    pub fn subtract(&self, result: &mut Report) {
        let mut remaining = self.counts.clone();
        result.retain(|path, item| {
            let key = BaselineKey {
                path: path.display().to_string(),
                tag: item.tag.to_string(),
                message: item.message.clone(),
            };
            match remaining.get_mut(&key) {
                Some(count) if *count > 0 => {
                    *count -= 1;
                    false
                }
                _ => true,
            }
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
    use crate::domain::item;
    use std::path::PathBuf;

    fn todo(message: &str, line: usize) -> crate::domain::Item {
        crate::domain::Item {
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

        let mut result = Report::default();
        result.add_file(
            PathBuf::from("a.rs"),
            vec![todo("old", 40), todo("new", 41)],
        );

        baseline.subtract(&mut result);

        let items: Vec<_> = result.items().collect();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].1.message, "new");
        assert_eq!(result.summary().total_count, 1);
    }

    #[test]
    fn subtract_only_removes_as_many_duplicates_as_recorded() {
        let baseline = Baseline::parse(
            r#"{"files":[{"path":"a.rs","items":[{"tag":"TODO","message":"dup"}]}]}"#,
        )
        .unwrap();

        let mut result = Report::default();
        result.add_file(PathBuf::from("a.rs"), vec![todo("dup", 1), todo("dup", 2)]);

        baseline.subtract(&mut result);

        assert_eq!(result.summary().total_count, 1);
    }
}
