use super::summary::SummaryJson;
use crate::domain::{Item, Report};
use serde::Serialize;
use std::io::{self, Write};

#[derive(Debug, Serialize)]
pub struct JsonOutput<'a> {
    pub files: Vec<JsonFileEntry<'a>>,
    pub summary: SummaryJson,
}

impl<'a> JsonOutput<'a> {
    pub fn from_scan_result(result: &'a Report) -> Self {
        let mut files: Vec<_> = result
            .files()
            .map(|(path, items)| JsonFileEntry {
                path: path.display().to_string(),
                items,
            })
            .collect();
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Self {
            files,
            summary: SummaryJson::from(&result.summary()),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct JsonFileEntry<'a> {
    pub path: String,
    pub items: &'a [Item],
}

pub fn write<W: Write>(writer: &mut W, result: &Report) -> io::Result<()> {
    super::write_json(writer, &JsonOutput::from_scan_result(result))
}

#[cfg(test)]
mod tests {
    use super::*;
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

        let output = JsonOutput::from_scan_result(&result);

        assert_eq!(output.files.len(), 1);
        assert_eq!(output.files[0].items.len(), 2);
        assert_eq!(output.summary.total_count, 2);
        let with_author = output.files[0]
            .items
            .iter()
            .find(|i| i.tag == "TODO")
            .unwrap();
        assert_eq!(with_author.author.as_deref(), Some("alice"));
        assert_eq!(with_author.priority, crate::domain::Priority::Medium);
    }

    #[test]
    fn write_writes_valid_pretty_json() {
        let mut result = Report::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", None)]);
        let mut buf = Vec::new();

        write(&mut buf, &result).unwrap();
        let output = String::from_utf8(buf).unwrap();

        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["summary"]["total_count"], 1);
        assert_eq!(parsed["files"][0]["path"], "a.rs");
    }
}
