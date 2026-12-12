use crate::domain::{Item, Report};
use serde::Serialize;
use std::io::{self, Write};

pub fn write<W: Write>(writer: &mut W, result: &Report) -> io::Result<()> {
    let mut files: Vec<_> = result
        .files()
        .map(|(path, items)| JsonFile {
            path: path.display().to_string(),
            items,
        })
        .collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    super::write_json(writer, &JsonOutput { files })
}

#[derive(Serialize)]
struct JsonOutput<'a> {
    files: Vec<JsonFile<'a>>,
}

#[derive(Serialize)]
struct JsonFile<'a> {
    path: String,
    items: &'a [Item],
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn write_writes_valid_pretty_json() {
        let mut result = Report::default();
        result.add_file(PathBuf::from("a.rs"), vec![crate::domain::item("TODO", 1)]);
        let mut buf = Vec::new();

        write(&mut buf, &result).unwrap();
        let output = String::from_utf8(buf).unwrap();

        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert!(parsed.get("summary").is_none());
        assert_eq!(parsed["files"][0]["path"], "a.rs");
    }
}
