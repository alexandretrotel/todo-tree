mod flat;
mod json;
mod sarif;
mod style;
mod summary;
mod tree;

pub use style::{format_duration, paint, priority_color};

use crate::domain::{OutputFormat, Report};
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct PrintOptions {
    pub format: OutputFormat,
    pub repo_root: Option<PathBuf>,
    pub human: HumanOptions,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            format: OutputFormat::Tree,
            repo_root: None,
            human: HumanOptions::default(),
        }
    }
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

pub struct Printer {
    options: PrintOptions,
}

impl Printer {
    pub fn new(options: PrintOptions) -> Self {
        Self { options }
    }

    pub fn format(&self) -> OutputFormat {
        self.options.format
    }

    pub fn print(&self, result: &Report) -> io::Result<()> {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        self.write(&mut handle, result)
    }

    pub fn write<W: Write>(&self, writer: &mut W, result: &Report) -> io::Result<()> {
        match self.options.format {
            OutputFormat::Tree => tree::write(writer, result, &self.options)?,
            OutputFormat::Flat => flat::write(writer, result, &self.options)?,
            OutputFormat::Json => json::write(writer, result)?,
            OutputFormat::Sarif => sarif::write(writer, result, &self.options)?,
        }

        if self.options.human.show_summary && self.options.format.is_human() {
            writeln!(writer)?;
            summary::write(writer, result, &self.options)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::item;
    use std::path::PathBuf;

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
                colored: false,
                ..HumanOptions::default()
            },
            ..PrintOptions::default()
        }
    }

    #[test]
    fn write_renders_tree_with_summary() {
        let printer = Printer::new(opts(OutputFormat::Tree, true));
        let mut buf = Vec::new();
        printer.write(&mut buf, &result_with_one_item()).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("a.rs"));
        assert!(output.contains("Found 1 TODO item in"));
    }

    #[test]
    fn write_renders_flat_without_summary() {
        let printer = Printer::new(opts(OutputFormat::Flat, false));
        let mut buf = Vec::new();
        printer.write(&mut buf, &result_with_one_item()).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("a.rs"));
        assert!(!output.contains("Found"));
    }

    #[test]
    fn write_renders_json_and_never_appends_summary() {
        let printer = Printer::new(opts(OutputFormat::Json, true));
        let mut buf = Vec::new();
        printer.write(&mut buf, &result_with_one_item()).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.trim_start().starts_with('{'));
        assert!(!output.contains("Found"));
    }

    #[test]
    fn print_writes_to_stdout_without_error() {
        let printer = Printer::new(opts(OutputFormat::Flat, false));
        printer.print(&result_with_one_item()).unwrap();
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
