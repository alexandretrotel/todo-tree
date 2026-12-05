use super::file_result::FileResult;
use super::scan_summary::ScanSummary;
use super::sort_order::SortOrder;
use super::todo_item::TodoItem;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<FileResult>>,
    #[serde(skip)]
    pub files_map: HashMap<PathBuf, Vec<TodoItem>>,
    pub summary: ScanSummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<PathBuf>,
}

impl ScanResult {
    pub fn new(root: PathBuf) -> Self {
        Self {
            files: None,
            files_map: HashMap::new(),
            summary: ScanSummary {
                total_count: 0,
                files_with_todos: 0,
                files_scanned: 0,
                tag_counts: HashMap::new(),
                duration_ms: 0,
            },
            root: Some(root),
        }
    }

    pub fn from_json(files: Vec<FileResult>, summary: ScanSummary) -> Self {
        Self {
            files: Some(files),
            files_map: HashMap::new(),
            summary,
            root: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        if let Some(files) = &self.files {
            files.is_empty()
        } else {
            self.files_map.is_empty()
        }
    }

    pub fn add_file(&mut self, path: PathBuf, items: Vec<TodoItem>) {
        self.summary.files_scanned += 1;

        if !items.is_empty() {
            self.summary.files_with_todos += 1;
            self.summary.total_count += items.len();

            for item in &items {
                *self.summary.tag_counts.entry(item.tag.clone()).or_insert(0) += 1;
            }

            self.files_map.insert(path, items);
        }
    }

    pub fn all_items(&self) -> Vec<(PathBuf, TodoItem)> {
        let mut items = Vec::new();
        for (path, file_items) in &self.files_map {
            for item in file_items {
                items.push((path.clone(), item.clone()));
            }
        }
        items
    }

    pub fn sorted_files(&self) -> Vec<(&PathBuf, &Vec<TodoItem>)> {
        let mut files: Vec<_> = self.files_map.iter().collect();
        files.sort_by(|a, b| a.0.cmp(b.0));
        files
    }

    pub fn filter_by_tag(&self, tag: &str) -> ScanResult {
        let mut result = self.clone();
        result.retain(|_, item| item.tag.eq_ignore_ascii_case(tag));
        result
    }

    pub fn to_json_format(&self) -> Self {
        let mut files: Vec<FileResult> = self
            .files_map
            .iter()
            .map(|(path, items)| FileResult {
                path: path.display().to_string(),
                items: items.clone(),
            })
            .collect();

        files.sort_by(|a, b| a.path.cmp(&b.path));

        Self {
            files: Some(files),
            files_map: HashMap::new(),
            summary: self.summary.clone(),
            root: None,
        }
    }

    pub fn sort_by(&mut self, order: SortOrder) {
        match order {
            SortOrder::File => {}
            SortOrder::Line => {
                for items in self.files_map.values_mut() {
                    items.sort_by_key(|item| item.line);
                }
            }
            SortOrder::Priority => {
                for items in self.files_map.values_mut() {
                    items.sort_by_key(|item| std::cmp::Reverse(item.priority));
                }
            }
            SortOrder::Age => {
                for items in self.files_map.values_mut() {
                    items.sort_by_key(|item| {
                        item.blame
                            .as_ref()
                            .and_then(|b| b.timestamp)
                            .unwrap_or(i64::MAX)
                    });
                }
            }
        }
    }

    pub fn retain<F: FnMut(&Path, &TodoItem) -> bool>(&mut self, mut keep: F) {
        let files = std::mem::take(&mut self.files_map);
        let files_scanned = self.summary.files_scanned;
        self.summary.total_count = 0;
        self.summary.files_with_todos = 0;
        self.summary.tag_counts.clear();

        for (path, items) in files {
            let kept: Vec<TodoItem> = items.into_iter().filter(|i| keep(&path, i)).collect();
            self.add_file(path, kept);
        }

        self.summary.files_scanned = files_scanned;
    }

    pub fn get_files(&self) -> Vec<FileResult> {
        if let Some(files) = &self.files {
            files.clone()
        } else {
            self.to_json_format().files.unwrap_or_default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::TodoPriority;

    fn item(tag: &str, line: usize) -> TodoItem {
        TodoItem {
            tag: tag.to_string(),
            message: "msg".to_string(),
            line,
            column: 1,
            line_content: None,
            author: None,
            priority: TodoPriority::from_tag(tag),
            blame: None,
        }
    }

    #[test]
    fn new_is_empty() {
        let result = ScanResult::new(PathBuf::from("/tmp"));
        assert!(result.is_empty());
        assert_eq!(result.root, Some(PathBuf::from("/tmp")));
        assert!(result.files.is_none());
    }

    fn empty_summary() -> ScanSummary {
        ScanSummary {
            total_count: 0,
            files_with_todos: 0,
            files_scanned: 0,
            tag_counts: HashMap::new(),
            duration_ms: 0,
        }
    }

    #[test]
    fn is_empty_checks_files_when_json_form() {
        let empty = ScanResult::from_json(vec![], empty_summary());
        assert!(empty.is_empty());

        let non_empty = ScanResult::from_json(
            vec![FileResult {
                path: "a.rs".to_string(),
                items: vec![item("TODO", 1)],
            }],
            empty_summary(),
        );
        assert!(!non_empty.is_empty());
    }

    #[test]
    fn add_file_updates_summary_and_map() {
        let mut result = ScanResult::new(PathBuf::from("."));
        result.add_file(
            PathBuf::from("a.rs"),
            vec![item("TODO", 1), item("FIXME", 2)],
        );

        assert!(!result.is_empty());
        assert_eq!(result.summary.files_scanned, 1);
        assert_eq!(result.summary.files_with_todos, 1);
        assert_eq!(result.summary.total_count, 2);
        assert_eq!(result.summary.tag_counts.get("TODO"), Some(&1));
        assert_eq!(result.summary.tag_counts.get("FIXME"), Some(&1));
    }

    #[test]
    fn add_file_with_no_items_counts_scanned_but_not_stored() {
        let mut result = ScanResult::new(PathBuf::from("."));
        result.add_file(PathBuf::from("empty.rs"), vec![]);

        assert_eq!(result.summary.files_scanned, 1);
        assert_eq!(result.summary.files_with_todos, 0);
        assert!(result.files_map.is_empty());
    }

    #[test]
    fn all_items_flattens_files_map() {
        let mut result = ScanResult::new(PathBuf::from("."));
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);
        result.add_file(PathBuf::from("b.rs"), vec![item("FIXME", 2)]);

        let items = result.all_items();
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn sorted_files_orders_by_path() {
        let mut result = ScanResult::new(PathBuf::from("."));
        result.add_file(PathBuf::from("z.rs"), vec![item("TODO", 1)]);
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);

        let files = result.sorted_files();
        assert_eq!(files[0].0, &PathBuf::from("a.rs"));
        assert_eq!(files[1].0, &PathBuf::from("z.rs"));
    }

    #[test]
    fn filter_by_tag_keeps_only_matching_items_case_insensitively() {
        let mut result = ScanResult::new(PathBuf::from("."));
        result.add_file(
            PathBuf::from("a.rs"),
            vec![item("TODO", 1), item("FIXME", 2)],
        );

        let filtered = result.filter_by_tag("todo");
        assert_eq!(filtered.summary.total_count, 1);
        assert_eq!(filtered.all_items()[0].1.tag, "TODO");
    }

    #[test]
    fn filter_by_tag_drops_files_with_no_matches() {
        let mut result = ScanResult::new(PathBuf::from("."));
        result.add_file(PathBuf::from("a.rs"), vec![item("FIXME", 1)]);

        let filtered = result.filter_by_tag("todo");
        assert!(filtered.is_empty());
    }

    #[test]
    fn to_json_format_populates_files_and_clears_map() {
        let mut result = ScanResult::new(PathBuf::from("."));
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);

        let json = result.to_json_format();
        assert!(json.files_map.is_empty());
        assert_eq!(json.files.as_ref().unwrap().len(), 1);
        assert_eq!(json.files.as_ref().unwrap()[0].path, "a.rs");
    }

    #[test]
    fn from_json_round_trips_into_files_form() {
        let files = vec![FileResult {
            path: "a.rs".to_string(),
            items: vec![item("TODO", 1)],
        }];
        let summary = ScanSummary {
            total_count: 1,
            files_with_todos: 1,
            files_scanned: 1,
            tag_counts: HashMap::new(),
            duration_ms: 5,
        };

        let result = ScanResult::from_json(files, summary);
        assert!(result.root.is_none());
        assert_eq!(result.get_files().len(), 1);
    }

    #[test]
    fn get_files_uses_live_map_when_files_is_none() {
        let mut result = ScanResult::new(PathBuf::from("."));
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);

        assert_eq!(result.get_files().len(), 1);
    }

    #[test]
    fn get_files_uses_files_directly_when_present() {
        let files = vec![FileResult {
            path: "a.rs".to_string(),
            items: vec![],
        }];
        let summary = ScanSummary {
            total_count: 0,
            files_with_todos: 0,
            files_scanned: 0,
            tag_counts: HashMap::new(),
            duration_ms: 0,
        };
        let result = ScanResult::from_json(files, summary);

        assert_eq!(result.get_files().len(), 1);
    }
}
