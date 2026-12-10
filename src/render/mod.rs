mod display_path;
mod human;
mod machine;
mod output_format;
mod print_options;

pub use human::{HumanOptions, format_duration, paint, priority_color};
pub use output_format::OutputFormat;
pub use print_options::PrintOptions;

use crate::model::ScanResult;
use std::io::{self, Write};

pub struct Printer {
    options: PrintOptions,
}

impl Printer {
    pub fn new(options: PrintOptions) -> Self {
        if !options.human.colored {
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
        self.write(&mut handle, result)
    }

    pub fn write<W: Write>(&self, writer: &mut W, result: &ScanResult) -> io::Result<()> {
        match self.options.format {
            OutputFormat::Tree => human::tree::write(writer, result, &self.options)?,
            OutputFormat::Flat => human::flat::write(writer, result, &self.options)?,
            OutputFormat::Json => machine::json::write(writer, result, &self.options)?,
            OutputFormat::Sarif => machine::sarif::write(writer, result, &self.options)?,
        }

        if self.options.human.show_summary && self.options.format.is_human() {
            writeln!(writer)?;
            human::summary::write(writer, result, &self.options)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::item;
    use std::path::PathBuf;

    fn result_with_one_item() -> ScanResult {
        let mut result = ScanResult::default();
        result.add_file(PathBuf::from("a.rs"), vec![item("TODO", 1)]);
        result
    }

    fn opts(format: OutputFormat, show_summary: bool) -> PrintOptions {
        PrintOptions {
            format,
            human: HumanOptions {
                show_summary,
                colored: false,
                clickable_links: false,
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
    fn new_disables_global_color_override_when_uncolored() {
        let _printer = Printer::new(opts(OutputFormat::Tree, false));
        assert_eq!(human::paint("x", owo_colors::Style::new().bold()), "x");
        owo_colors::unset_override();
    }

    #[test]
    fn print_writes_to_stdout_without_error() {
        let printer = Printer::new(opts(OutputFormat::Flat, false));
        printer.print(&result_with_one_item()).unwrap();
    }
}
