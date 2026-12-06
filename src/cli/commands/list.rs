use crate::cli::args::{GlobalOptions, ListArgs};
use crate::cli::fail_on::check_fail_on;
use crate::cli::pipeline::{Pipeline, print_result};
use crate::cli::suggest::closest_match;
use crate::render::OutputFormat;
use anyhow::Result;

pub fn run(args: ListArgs, global: &GlobalOptions) -> Result<()> {
    let output = &args.output;
    let pipeline = Pipeline::new(&args.select, global, output.wants_blame())?;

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

    let printer = pipeline.printer(output, OutputFormat::Flat, global.quiet)?;
    print_result(&printer, &result, global.quiet)?;

    check_fail_on(&result, args.fail_on.tags())
}
