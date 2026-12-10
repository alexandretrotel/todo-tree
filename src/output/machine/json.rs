use crate::domain::{Blame, Report, Tag};
use crate::output::PrintOptions;
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::{self, Write};

#[derive(Debug, Serialize)]
pub struct JsonOutput {
    pub files: Vec<JsonFileEntry>,
    pub summary: JsonSummary,
}

impl JsonOutput {
    pub fn from_scan_result(result: &Report, options: &PrintOptions) -> Self {
        let mut files: Vec<JsonFileEntry> = result
            .files()
            .map(|(path, items)| JsonFileEntry {
                path: options.display_path(path),
                items: items
                    .iter()
                    .map(|item| JsonItem {
                        tag: item.tag.clone(),
                        message: item.message.clone(),
                        line: item.line,
                        column: item.column,
                        author: item.author.clone(),
                        priority: format!("{:?}", item.priority),
                        blame: item.blame.clone(),
                    })
                    .collect(),
            })
            .collect();

        files.sort_by(|a, b| a.path.cmp(&b.path));

        let report_summary = result.summary();
        let summary = JsonSummary {
            total_count: report_summary.total_count,
            files_with_todos: report_summary.files_with_todos,
            files_scanned: report_summary.files_scanned,
            tag_counts: report_summary.tag_counts,
            duration_ms: report_summary.duration.as_millis(),
        };

        Self { files, summary }
    }
}

#[derive(Debug, Serialize)]
pub struct JsonFileEntry {
    pub path: String,
    pub items: Vec<JsonItem>,
}

#[derive(Debug, Serialize)]
pub struct JsonItem {
    pub tag: Tag,
    pub message: String,
    pub line: usize,
    pub column: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    pub priority: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blame: Option<Blame>,
}

#[derive(Debug, Serialize)]
pub struct JsonSummary {
    pub total_count: usize,
    pub files_with_todos: usize,
    pub files_scanned: usize,
    pub tag_counts: BTreeMap<Tag, usize>,
    pub duration_ms: u128,
}

pub fn write<W: Write>(writer: &mut W, result: &Report, options: &PrintOptions) -> io::Result<()> {
    let json_result = JsonOutput::from_scan_result(result, options);
    let json_str = serde_json::to_string_pretty(&json_result).map_err(io::Error::other)?;
    writeln!(writer, "{}", json_str)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Item;
    use std::path::PathBuf;

    fn item(tag: &str, author: Option<&str>) -> Item {
        Item {
            author: author.map(str::to_string),
            ..crate::domain::item(tag, 1)
        }
    }

    #[test]
    fn from_scan_result_maps_items_and_summary() {
        let mut result = Report::default();
        result.add_file(
            PathBuf::from("a.rs"),
            vec![item("TODO", Some("alice")), item("FIXME", None)],
        );

        let output = JsonOutput::from_scan_result(&result, &PrintOptions::default());

        assert_eq!(output.files.len(), 1);
        assert_eq!(output.files[0].items.len(), 2);
        assert_eq!(output.summary.total_count, 2);
        let with_author = output.files[0]
            .items
            .iter()
            .find(|i| i.tag == "TODO")
            .unwrap();
        assert_eq!(with_author.author.as_deref(), Some("alice"));
        assert_eq!(with_author.priority, "Medium");
    }

    #[test]
    fn from_scan_result_strips_base_path_when_set() {
        let mut result = Report::default();
        result.add_file(PathBuf::from("/repo/src/a.rs"), vec![item("TODO", None)]);

        let opts = PrintOptions {
            base_path: Some(PathBuf::from("/repo")),
            ..PrintOptions::default()
        };
        let output = JsonOutput::from_scan_result(&result, &opts);

        assert_eq!(output.files[0].path, "src/a.rs");
    }

    #[test]
    fn from_scan_result_falls_back_when_strip_prefix_fails() {
        let mut result = Report::default();
        result.add_file(PathBuf::from("/repo/src/a.rs"), vec![item("TODO", None)]);

        let opts = PrintOptions {
            base_path: Some(PathBuf::from("/other")),
            ..PrintOptions::default()
        };
        let output = JsonOutput::from_scan_result(&result, &opts);

        assert_eq!(
            output.files[0].path,
            PathBuf::from("/repo/src/a.rs").display().to_string()
        );
    }

    #[test]
    fn write_writes_valid_pretty_json() {
        let mut result = Report::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", None)]);
        let mut buf = Vec::new();

        write(&mut buf, &result, &PrintOptions::default()).unwrap();
        let output = String::from_utf8(buf).unwrap();

        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["summary"]["total_count"], 1);
        assert_eq!(parsed["files"][0]["path"], "a.rs");
    }
}
