use super::{Item, Priority, Tag, UnixTime};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum SortOrder {
    #[default]
    #[value(help = "Sort by file path")]
    File,
    #[value(help = "Sort by tag priority")]
    Priority,
    #[value(help = "Sort by age from git blame, oldest first (implies --blame)")]
    Age,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    #[default]
    #[value(help = "Tree grouped by file or tag")]
    Tree,
    #[value(help = "JSON")]
    Json,
    #[value(help = "SARIF 2.1.0, for GitHub code scanning")]
    Sarif,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum GroupBy {
    #[default]
    #[value(help = "One branch per file")]
    File,
    #[value(help = "One branch per tag")]
    Tag,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    #[default]
    #[value(help = "Color when writing to a terminal (honors NO_COLOR and CLICOLOR_FORCE)")]
    Auto,
    #[value(help = "Always color")]
    Always,
    #[value(help = "Never color")]
    Never,
}

#[derive(Debug, Default)]
pub struct Report {
    pub files_scanned: usize,
    root: PathBuf,
    pub duration: Duration,
    files: BTreeMap<PathBuf, Vec<Item>>,
    order: SortOrder,
}

impl Report {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            ..Self::default()
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn add_file(&mut self, path: PathBuf, items: Vec<Item>) {
        self.files_scanned += 1;
        if !items.is_empty() {
            self.files.insert(path, items);
        }
    }

    pub fn files(&self) -> impl ExactSizeIterator<Item = (&Path, &[Item])> {
        self.files
            .iter()
            .map(|(path, items)| (path.as_path(), items.as_slice()))
    }

    pub fn items(&self) -> impl Iterator<Item = (&Path, &Item)> {
        self.files
            .iter()
            .flat_map(|(path, items)| items.iter().map(move |item| (path.as_path(), item)))
    }

    pub fn items_mut(&mut self) -> impl Iterator<Item = (&Path, &mut Item)> {
        self.files
            .iter_mut()
            .flat_map(|(path, items)| items.iter_mut().map(move |item| (path.as_path(), item)))
    }

    pub fn groups(&self, by: GroupBy) -> Vec<Vec<(&Path, &Item)>> {
        match by {
            GroupBy::File => self
                .files()
                .map(|(path, items)| items.iter().map(|item| (path, item)).collect())
                .collect(),
            GroupBy::Tag => {
                let mut by_tag: BTreeMap<&str, Vec<(&Path, &Item)>> = BTreeMap::new();
                for (path, item) in self.items() {
                    by_tag
                        .entry(item.tag.as_str())
                        .or_default()
                        .push((path, item));
                }
                by_tag
                    .into_values()
                    .map(|mut items| {
                        sort_items(&mut items, self.order, |(_, item)| item);
                        items
                    })
                    .collect()
            }
        }
    }

    pub fn summary(&self) -> Summary {
        let mut counts: BTreeMap<&Tag, usize> = BTreeMap::new();
        for (_, item) in self.items() {
            *counts.entry(&item.tag).or_insert(0) += 1;
        }
        let tag_counts: BTreeMap<Tag, usize> = counts
            .into_iter()
            .map(|(tag, count)| (tag.clone(), count))
            .collect();
        Summary {
            total_count: tag_counts.values().sum(),
            files_with_todos: self.files.len(),
            files_scanned: self.files_scanned,
            tag_counts,
            duration: self.duration,
        }
    }

    pub fn sort_by(&mut self, order: SortOrder) {
        self.order = order;
        for items in self.files.values_mut() {
            sort_items(items, order, |item| item);
        }
    }

    pub fn retain<F: FnMut(&Path, &Item) -> bool>(&mut self, mut keep: F) {
        for (path, items) in &mut self.files {
            items.retain(|item| keep(path, item));
        }
        self.files.retain(|_, items| !items.is_empty());
    }
}

#[derive(Debug, Default)]
pub struct Summary {
    pub total_count: usize,
    pub files_with_todos: usize,
    pub files_scanned: usize,
    pub tag_counts: BTreeMap<Tag, usize>,
    pub duration: Duration,
}

impl Summary {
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
        tags.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        tags
    }
}

fn sort_items<T>(items: &mut [T], order: SortOrder, item: impl Fn(&T) -> &Item) {
    match order {
        SortOrder::File => {}
        SortOrder::Priority => {
            items.sort_by_key(|entry| std::cmp::Reverse(Priority::from_tag(&item(entry).tag)))
        }
        SortOrder::Age => items.sort_by_key(|entry| {
            item(entry)
                .blame
                .as_ref()
                .and_then(|blame| blame.timestamp)
                .unwrap_or(UnixTime(i64::MAX))
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::item;

    fn summary(total_count: usize, files_with_todos: usize) -> Summary {
        Summary {
            total_count,
            files_with_todos,
            files_scanned: files_with_todos + 1,
            ..Summary::default()
        }
    }

    #[test]
    fn new_is_empty() {
        assert!(Report::default().is_empty());
    }

    #[test]
    fn add_file_updates_summary() {
        let mut report = Report::default();
        report.add_file(
            PathBuf::from("a.rs"),
            vec![item("TODO", 1), item("FIXME", 2)],
        );
        let summary = report.summary();
        assert!(!report.is_empty());
        assert_eq!(summary.files_scanned, 1);
        assert_eq!(summary.files_with_todos, 1);
        assert_eq!(summary.total_count, 2);
        assert_eq!(summary.tag_counts.get("TODO"), Some(&1));
        assert_eq!(summary.tag_counts.get("FIXME"), Some(&1));
    }

    #[test]
    fn add_file_with_no_items_counts_scanned_but_not_stored() {
        let mut report = Report::default();
        report.add_file(PathBuf::from("empty.rs"), vec![]);
        assert_eq!(report.summary().files_scanned, 1);
        assert_eq!(report.summary().files_with_todos, 0);
        assert!(report.is_empty());
    }

    #[test]
    fn items_flattens_files() {
        let mut report = Report::default();
        report.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);
        report.add_file(PathBuf::from("b.rs"), vec![item("FIXME", 2)]);
        assert_eq!(report.items().count(), 2);
    }

    fn lines(group: &[(&Path, &Item)]) -> Vec<(String, usize)> {
        group
            .iter()
            .map(|(path, item)| (path.display().to_string(), item.line))
            .collect()
    }

    #[test]
    fn groups_by_tag_orders_tags_then_path_and_line() {
        let mut report = Report::default();
        report.add_file(PathBuf::from("b.rs"), vec![item("TODO", 3)]);
        report.add_file(
            PathBuf::from("a.rs"),
            vec![item("TODO", 2), item("FIXME", 1), item("TODO", 9)],
        );
        let groups = report.groups(GroupBy::Tag);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0][0].1.tag, "FIXME");
        assert_eq!(
            lines(&groups[1]),
            [("a.rs".into(), 2), ("a.rs".into(), 9), ("b.rs".into(), 3)]
        );
    }

    #[test]
    fn groups_by_file_follow_file_order() {
        let mut report = Report::default();
        report.add_file(PathBuf::from("b.rs"), vec![item("TODO", 1)]);
        report.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1), item("BUG", 2)]);
        let groups = report.groups(GroupBy::File);
        assert_eq!(lines(&groups[0]), [("a.rs".into(), 1), ("a.rs".into(), 2)]);
        assert_eq!(lines(&groups[1]), [("b.rs".into(), 1)]);
    }

    #[test]
    fn groups_by_tag_keep_age_order_across_files() {
        let aged = |line, timestamp| Item {
            blame: Some(crate::domain::Blame {
                timestamp: Some(UnixTime(timestamp)),
                ..Default::default()
            }),
            ..item("TODO", line)
        };
        let mut report = Report::default();
        report.add_file(PathBuf::from("a.rs"), vec![aged(1, 300)]);
        report.add_file(PathBuf::from("b.rs"), vec![aged(1, 100)]);
        report.sort_by(SortOrder::Age);
        let groups = report.groups(GroupBy::Tag);
        assert_eq!(lines(&groups[0]), [("b.rs".into(), 1), ("a.rs".into(), 1)]);
    }

    #[test]
    fn files_orders_by_path() {
        let mut report = Report::default();
        report.add_file(PathBuf::from("z.rs"), vec![item("TODO", 1)]);
        report.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);
        let paths: Vec<_> = report.files().map(|(path, _)| path).collect();
        assert_eq!(paths, [Path::new("a.rs"), Path::new("z.rs")]);
    }

    #[test]
    fn retain_drops_emptied_files_and_keeps_scanned_count() {
        let mut report = Report::default();
        report.add_file(
            PathBuf::from("a.rs"),
            vec![item("TODO", 1), item("FIXME", 2)],
        );
        report.add_file(PathBuf::from("b.rs"), vec![item("TODO", 1)]);
        report.retain(|path, item| path == Path::new("a.rs") && item.tag == "FIXME");
        let summary = report.summary();
        assert_eq!(summary.total_count, 1);
        assert_eq!(summary.files_with_todos, 1);
        assert_eq!(summary.files_scanned, 2);
    }

    #[test]
    fn sorted_tag_counts_orders_by_count_then_name() {
        let mut report = Report::default();
        report.add_file(
            PathBuf::from("a.rs"),
            vec![
                item("TODO", 1),
                item("BUG", 2),
                item("TODO", 3),
                item("FIXME", 4),
            ],
        );
        assert_eq!(
            report.summary().sorted_tag_counts(),
            vec![("TODO", 2), ("BUG", 1), ("FIXME", 1)]
        );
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
}
