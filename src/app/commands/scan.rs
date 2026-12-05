use super::{Pipeline, check_fail_on, print_options, print_result, resolve_format};
use crate::app::cli;
use crate::todo_tree::printer::{OutputFormat, Printer};
use anyhow::Result;

pub fn run(cmd: cli::ScanCommand, global: &cli::GlobalOptions) -> Result<()> {
    let output = &cmd.output;
    let pipeline = Pipeline::new(
        &cmd.select,
        global,
        output.json,
        output.flat,
        output.wants_blame(),
    )?;

    let mut result = pipeline.run(global.quiet)?;
    result.sort_by(output.sort.into());

    let format = resolve_format(output, &pipeline.config, OutputFormat::Tree);
    let printer = Printer::new(print_options(output, &pipeline, format, global.quiet));
    print_result(&printer, &result, format, global.quiet)?;

    check_fail_on(&result, cmd.fail_on.as_deref())
}
