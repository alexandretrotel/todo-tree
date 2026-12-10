use super::item::{Tag, TodoItem, UnixTime};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SortOrder {
    #[default]
    File,
    Line,
    Priority,
    Age,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanSummary {
    pub total_count: usize,
    pub files_with_todos: usize,
    pub files_scanned: usize,
    pub tag_counts: HashMap<Tag, usize>,
    pub duration: Duration,
}

impl ScanSummary {
    pub fn avg_items_per_file(&self) -> f64 {
        if self.files_with_todos > 0 {
            self.total_count as f64 / self.files_with_todos as f64
        } else {
            0.0
        }
    }

    pub fn tag_percentage(&self, count: usize) -> f64 {
        if self.total_count > 0 {
            (count as f64 / self.total_count as f64) * 100.0
        } else {
            0.0
        }
    }

    pub fn sorted_tag_counts(&self) -> Vec<(&str, usize)> {
        let mut tags: Vec<(&str, usize)> = self
            .tag_counts
            .iter()
            .map(|(tag, count)| (tag.as_str(), *count))
            .collect();
        tags.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        tags
    }
}

#[derive(Debug, Clone, Default)]
pub struct ScanResult {
    files: HashMap<PathBuf, Vec<TodoItem>>,
    pub summary: ScanSummary,
}

impl ScanResult {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn add_file(&mut self, path: PathBuf, items: Vec<TodoItem>) {
        self.summary.files_scanned += 1;

        if !items.is_empty() {
            self.summary.files_with_todos += 1;
            self.summary.total_count += items.len();

            for item in &items {
                *self.summary.tag_counts.entry(item.tag.clone()).or_insert(0) += 1;
            }

            self.files.insert(path, items);
        }
    }

    pub fn files(&self) -> Vec<(&Path, &[TodoItem])> {
        let mut files: Vec<_> = self
            .files
            .iter()
            .map(|(path, items)| (path.as_path(), items.as_slice()))
            .collect();
        files.sort_by(|a, b| a.0.cmp(b.0));
        files
    }

    pub fn items(&self) -> impl Iterator<Item = (&Path, &TodoItem)> {
        self.files
            .iter()
            .flat_map(|(path, items)| items.iter().map(move |item| (path.as_path(), item)))
    }

    pub fn items_by_tag(&self) -> BTreeMap<&str, Vec<(&Path, &TodoItem)>> {
        let mut by_tag: BTreeMap<&str, Vec<(&Path, &TodoItem)>> = BTreeMap::new();
        for (path, item) in self.items() {
            by_tag
                .entry(item.tag.as_str())
                .or_default()
                .push((path, item));
        }
        for items in by_tag.values_mut() {
            items.sort_by(|a, b| a.0.cmp(b.0).then_with(|| a.1.line.cmp(&b.1.line)));
        }
        by_tag
    }

    pub fn items_mut(&mut self) -> impl Iterator<Item = (&Path, &mut TodoItem)> {
        self.files
            .iter_mut()
            .flat_map(|(path, items)| items.iter_mut().map(move |item| (path.as_path(), item)))
    }

    pub fn sort_by(&mut self, order: SortOrder) {
        for items in self.files.values_mut() {
            match order {
                SortOrder::File => {}
                SortOrder::Line => items.sort_by_key(|item| item.line),
                SortOrder::Priority => items.sort_by_key(|item| std::cmp::Reverse(item.priority)),
                SortOrder::Age => items.sort_by_key(|item| {
                    item.blame
                        .as_ref()
                        .and_then(|b| b.timestamp)
                        .unwrap_or(UnixTime(i64::MAX))
                }),
            }
        }
    }

    pub fn retain<F: FnMut(&Path, &TodoItem) -> bool>(&mut self, mut keep: F) {
        let files = std::mem::take(&mut self.files);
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::item::item;

    fn summary(total_count: usize, files_with_todos: usize) -> ScanSummary {
        ScanSummary {
            total_count,
            files_with_todos,
            files_scanned: files_with_todos + 1,
            ..ScanSummary::default()
        }
    }

    #[test]
    fn new_is_empty() {
        assert!(ScanResult::default().is_empty());
    }

    #[test]
    fn add_file_updates_summary_and_map() {
        let mut result = ScanResult::default();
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
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("empty.rs"), vec![]);

        assert_eq!(result.summary.files_scanned, 1);
        assert_eq!(result.summary.files_with_todos, 0);
        assert!(result.is_empty());
    }

    #[test]
    fn items_flattens_files() {
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);
        result.add_file(PathBuf::from("b.rs"), vec![item("FIXME", 2)]);

        assert_eq!(result.items().count(), 2);
    }

    #[test]
    fn items_by_tag_groups_and_orders_by_path_then_line() {
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("b.rs"), vec![item("TODO", 3)]);
        result.add_file(
            PathBuf::from("a.rs"),
            vec![item("TODO", 9), item("FIXME", 1), item("TODO", 2)],
        );

        let by_tag = result.items_by_tag();
        let todo: Vec<_> = by_tag["TODO"]
            .iter()
            .map(|(path, item)| (path.to_str().unwrap(), item.line))
            .collect();

        assert_eq!(
            by_tag.keys().copied().collect::<Vec<_>>(),
            ["FIXME", "TODO"]
        );
        assert_eq!(todo, [("a.rs", 2), ("a.rs", 9), ("b.rs", 3)]);
    }

    #[test]
    fn files_orders_by_path() {
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("z.rs"), vec![item("TODO", 1)]);
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);

        let files = result.files();
        assert_eq!(files[0].0, Path::new("a.rs"));
        assert_eq!(files[1].0, Path::new("z.rs"));
    }

    #[test]
    fn avg_items_per_file_divides_when_files_present() {
        assert_eq!(summary(10, 4).avg_items_per_file(), 2.5);
    }

    #[test]
    fn avg_items_per_file_is_zero_when_no_files_with_todos() {
        assert_eq!(summary(0, 0).avg_items_per_file(), 0.0);
    }

    #[test]
    fn tag_percentage_divides_when_total_present() {
        assert_eq!(summary(4, 1).tag_percentage(1), 25.0);
    }

    #[test]
    fn tag_percentage_is_zero_when_total_is_zero() {
        assert_eq!(summary(0, 0).tag_percentage(0), 0.0);
    }

    #[test]
    fn sorted_tag_counts_orders_by_count_then_name() {
        let mut result = ScanResult::default();
        result.add_file(
            PathBuf::from("a.rs"),
            vec![
                item("TODO", 1),
                item("BUG", 2),
                item("TODO", 3),
                item("FIXME", 4),
            ],
        );

        assert_eq!(
            result.summary.sorted_tag_counts(),
            vec![("TODO", 2), ("BUG", 1), ("FIXME", 1)]
        );
    }
}
