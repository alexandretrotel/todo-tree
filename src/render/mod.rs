mod flat;
mod json;
mod sarif;
mod style;
mod summary;
mod text;
mod tree;

pub use style::{paint, priority_to_color};
pub use text::format_duration;

use crate::model::ScanResult;
use serde::{Deserialize, Serialize};
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Tree,
    Flat,
    Json,
    Sarif,
}

impl OutputFormat {
    pub fn is_human(self) -> bool {
        matches!(self, Self::Tree | Self::Flat)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Tree => "tree",
            Self::Flat => "flat",
            Self::Json => "json",
            Self::Sarif => "sarif",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PrintOptions {
    pub format: OutputFormat,
    pub colored: bool,
    pub full_paths: bool,
    pub clickable_links: bool,
    pub base_path: Option<PathBuf>,
    pub show_summary: bool,
    pub group_by_tag: bool,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            format: OutputFormat::Tree,
            colored: true,
            full_paths: false,
            clickable_links: true,
            base_path: None,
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
        if !options.colored {
            owo_colors::set_override(false);
        }
        Self { options }
    }

    pub fn format(&self) -> OutputFormat {
        self.options.format
    }

    pub fn print(&self, result: &ScanResult) -> io::Result<()> {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        self.print_to(&mut handle, result)
    }

    pub fn print_to<W: Write>(&self, writer: &mut W, result: &ScanResult) -> io::Result<()> {
        match self.options.format {
            OutputFormat::Tree => tree::print_tree(writer, result, &self.options)?,
            OutputFormat::Flat => flat::print_flat(writer, result, &self.options)?,
            OutputFormat::Json => json::print_json(writer, result, &self.options)?,
            OutputFormat::Sarif => sarif::print_sarif(writer, result, &self.options)?,
        }

        if self.options.show_summary && self.options.format.is_human() {
            writeln!(writer)?;
            summary::print_summary(writer, result, &self.options)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::item;

    fn result_with_one_item() -> ScanResult {
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);
        result
    }

    fn opts(format: OutputFormat, show_summary: bool) -> PrintOptions {
        PrintOptions {
            format,
            colored: false,
            clickable_links: false,
            show_summary,
            ..PrintOptions::default()
        }
    }

    #[test]
    fn default_options_use_tree_format_and_color() {
        let options = PrintOptions::default();
        assert_eq!(options.format, OutputFormat::Tree);
        assert!(options.colored);
        assert!(!options.full_paths);
        assert!(options.clickable_links);
        assert!(options.base_path.is_none());
        assert!(options.show_summary);
        assert!(!options.group_by_tag);
    }

    #[test]
    fn print_to_renders_tree_with_summary() {
        let printer = Printer::new(opts(OutputFormat::Tree, true));
        let mut buf = Vec::new();
        printer.print_to(&mut buf, &result_with_one_item()).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("a.rs"));
        assert!(output.contains("Found 1 TODO item in"));
    }

    #[test]
    fn print_to_renders_flat_without_summary() {
        let printer = Printer::new(opts(OutputFormat::Flat, false));
        let mut buf = Vec::new();
        printer.print_to(&mut buf, &result_with_one_item()).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.contains("a.rs"));
        assert!(!output.contains("Found"));
    }

    #[test]
    fn print_to_renders_json_and_never_appends_summary() {
        let printer = Printer::new(opts(OutputFormat::Json, true));
        let mut buf = Vec::new();
        printer.print_to(&mut buf, &result_with_one_item()).unwrap();
        let output = String::from_utf8(buf).unwrap();

        assert!(output.trim_start().starts_with('{'));
        assert!(!output.contains("Found"));
    }

    #[test]
    fn new_disables_global_color_override_when_uncolored() {
        let _printer = Printer::new(opts(OutputFormat::Tree, false));
        assert_eq!(style::paint("x", owo_colors::Style::new().bold()), "x");
        owo_colors::unset_override();
    }

    #[test]
    fn print_writes_to_stdout_without_error() {
        let printer = Printer::new(opts(OutputFormat::Flat, false));
        printer.print(&result_with_one_item()).unwrap();
    }
}
