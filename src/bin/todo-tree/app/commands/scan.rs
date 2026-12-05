use super::{check_fail_on, is_ci, print_result, scan_with_progress, show_progress};
use crate::app::cli;
use color_eyre::eyre::{Result, WrapErr};
use std::path::PathBuf;
use todo_tree::config::{CliOptions, Config};
use todo_tree::parser::TodoParser;
use todo_tree::printer::{OutputFormat, PrintOptions, Printer};
use todo_tree::scanner::{ScanOptions, Scanner};

pub fn run(cmd: cli::ScanCommand, global: &cli::GlobalOptions) -> Result<()> {
    let cli::ScanCommand {
        scan: args,
        fail_on,
    } = cmd;
    let path = args.path.clone().unwrap_or_else(|| PathBuf::from("."));
    let path = path.canonicalize().wrap_err_with(|| {
        format!(
            "Failed to resolve path: {}. Check that it exists and you have permission to read it.",
            path.display()
        )
    })?;

    let mut config = Config::load_or_default(&path, global.config.as_deref())?;
    config.merge_with_cli(CliOptions {
        tags: args.tags.clone(),
        include: args.include.clone(),
        exclude: args.exclude.clone(),
        json: args.json,
        flat: args.flat,
        no_color: global.no_color,
        ignore_case: args.ignore_case,
        no_require_colon: args.no_require_colon,
    });

    let case_sensitive = !args.ignore_case && !config.ignore_case;
    let require_colon = if args.no_require_colon {
        false
    } else {
        config.require_colon
    };

    let parser = TodoParser::with_options(
        &config.tags,
        case_sensitive,
        require_colon,
        config.custom_pattern.as_deref(),
    );

    let scan_options = ScanOptions {
        include: config.include.clone(),
        exclude: config.exclude.clone(),
        max_depth: args.depth.unwrap_or(0),
        follow_links: args.follow_links,
        hidden: args.hidden,
        threads: 0,
        respect_gitignore: true,
    };

    let scanner = Scanner::new(parser, scan_options);
    let mut result = scan_with_progress(&scanner, &path, show_progress(global.quiet))?;

    result.sort_by(args.sort.into());

    let format = if args.json {
        OutputFormat::Json
    } else if args.flat || args.plain {
        OutputFormat::Flat
    } else if is_ci() {
        OutputFormat::Json
    } else {
        OutputFormat::Tree
    };

    let colored = !global.no_color && !args.plain;
    let print_options = PrintOptions {
        format,
        colored,
        show_line_numbers: true,
        full_paths: false,
        clickable_links: colored,
        base_path: Some(path),
        show_summary: !global.quiet && format != OutputFormat::Json,
        group_by_tag: args.group_by_tag,
    };

    let printer = Printer::new(print_options);
    print_result(&printer, &result, format, global.quiet)?;

    check_fail_on(&result, fail_on.as_deref())
}
