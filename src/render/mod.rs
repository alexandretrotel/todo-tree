pub mod summary;

mod json;
mod sarif;
mod style;
mod tree;

pub use anstyle::{AnsiColor, Style};
pub use style::{paint, plural, tag_style};

use crate::domain::{OutputFormat, Report};
use serde::Serialize;
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct PrintOptions {
    pub format: OutputFormat,
    pub repo_root: Option<PathBuf>,
    pub human: HumanOptions,
}

#[derive(Debug, Clone)]
pub struct HumanOptions {
    pub colored: bool,
    pub show_summary: bool,
    pub group_by_tag: bool,
}

impl Default for HumanOptions {
    fn default() -> Self {
        Self {
            colored: true,
            show_summary: true,
            group_by_tag: false,
        }
    }
}

impl PrintOptions {
    pub fn print(&self, result: &Report) -> io::Result<()> {
        self.write(&mut io::stdout().lock(), result)
    }

    pub fn write<W: Write>(&self, writer: &mut W, result: &Report) -> io::Result<()> {
        match self.format {
            OutputFormat::Tree => tree::write(writer, result, self)?,
            OutputFormat::Json => json::write(writer, result)?,
            OutputFormat::Sarif => sarif::write(writer, result, self)?,
        }

        if self.human.show_summary && self.format == OutputFormat::Tree {
            writeln!(writer)?;
            summary::write_footer(writer, &result.summary(), self)?;
        }

        Ok(())
    }
}

pub fn write_json<W: Write, T: Serialize>(writer: &mut W, value: &T) -> io::Result<()> {
    let text = serde_json::to_string_pretty(value).map_err(io::Error::other)?;
    writeln!(writer, "{text}")
}

#[cfg(test)]
pub fn test_options(colored: bool, group_by_tag: bool) -> PrintOptions {
    PrintOptions {
        human: HumanOptions {
            colored,
            group_by_tag,
            ..HumanOptions::default()
        },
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
            human: HumanOptions {
                show_summary,
                ..test_options(false, false).human
            },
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

    #[test]
    fn print_writes_to_stdout_without_error() {
        opts(OutputFormat::Json, false)
            .print(&result_with_one_item())
            .unwrap();
    }

    #[test]
    fn default_options_use_tree_format_and_color() {
        let options = PrintOptions::default();
        assert_eq!(options.format, OutputFormat::Tree);
        assert!(options.repo_root.is_none());
        assert!(options.human.colored);
        assert!(options.human.show_summary);
        assert!(!options.human.group_by_tag);
    }
}
