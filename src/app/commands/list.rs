use super::{Pipeline, check_fail_on, print_options, print_result, resolve_format};
use crate::app::cli;
use crate::todo_tree::display::closest_match;
use crate::todo_tree::printer::{OutputFormat, Printer};
use anyhow::Result;

pub fn run(args: cli::ListArgs, global: &cli::GlobalOptions) -> Result<()> {
    let output = &args.output;
    let pipeline = Pipeline::new(
        &args.select,
        global,
        output.json,
        output.flat,
        output.wants_blame(),
    )?;

    let mut result = pipeline.run(global.quiet)?;
    result.sort_by(output.sort.into());

    if let Some(filter_tag) = &args.filter {
        result = result.filter_by_tag(filter_tag);

        let tags = &pipeline.config.tags;
        if result.is_empty()
            && !tags.iter().any(|t| t.eq_ignore_ascii_case(filter_tag))
            && let Some(suggestion) = closest_match(filter_tag, tags.iter().map(String::as_str))
        {
            eprintln!("No matches for tag '{filter_tag}' (did you mean '{suggestion}'?)");
        }
    }

    let format = resolve_format(output, &pipeline.config, OutputFormat::Flat);
    let printer = Printer::new(print_options(output, &pipeline, format, global.quiet));
    print_result(&printer, &result, format, global.quiet)?;

    check_fail_on(&result, args.fail_on.as_deref())
}
