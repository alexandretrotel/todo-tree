pub mod summary;

mod json;
mod sarif;
mod style;
mod tree;

pub use anstyle::{AnsiColor, Style};
pub use style::{paint, plural, tag_style};

use crate::domain::{GroupBy, OutputFormat, Report};
use serde::Serialize;
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Debug, Default)]
pub struct PrintOptions {
    pub format: OutputFormat,
    pub repo_root: Option<PathBuf>,
    pub colored: bool,
    pub show_summary: bool,
    pub group_by: GroupBy,
}

impl PrintOptions {
    pub fn write<W: Write>(&self, writer: &mut W, result: &Report) -> io::Result<()> {
        match self.format {
            OutputFormat::Tree => tree::write(writer, result, self),
            OutputFormat::Json => json::write(writer, result),
            OutputFormat::Sarif => sarif::write(writer, result, self),
        }
    }
}

pub fn write_json<W: Write, T: Serialize>(writer: &mut W, value: &T) -> io::Result<()> {
    serde_json::to_writer_pretty(&mut *writer, value)?;
    writeln!(writer)
}

#[cfg(test)]
pub fn test_options(colored: bool) -> PrintOptions {
    PrintOptions {
        colored,
        show_summary: true,
        ..PrintOptions::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::item;

    fn result_with_one_item() -> Report {
        let mut result = Report::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);
        result
    }

    fn opts(format: OutputFormat, show_summary: bool) -> PrintOptions {
        PrintOptions {
            format,
            show_summary,
            ..PrintOptions::default()
        }
    }

    #[test]
    fn write_renders_tree_with_summary() {
        let mut buf = Vec::new();
        opts(OutputFormat::Tree, true)
            .write(&mut buf, &result_with_one_item())
            .unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("a.rs"));
        assert!(output.contains("Found 1 TODO item in"));
    }

    #[test]
    fn write_renders_json_and_never_appends_summary() {
        let mut buf = Vec::new();
        opts(OutputFormat::Json, true)
            .write(&mut buf, &result_with_one_item())
            .unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.trim_start().starts_with('{'));
        assert!(!output.contains("Found"));
    }
}
