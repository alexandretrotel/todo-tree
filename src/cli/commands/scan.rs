use crate::cli::args::{GlobalOptions, ScanArgs};
use crate::cli::fail_on::check_fail_on;
use crate::cli::pipeline::{Pipeline, print_result};
use crate::render::OutputFormat;
use anyhow::Result;

pub fn run(args: ScanArgs, global: &GlobalOptions) -> Result<()> {
    let output = &args.output;
    let pipeline = Pipeline::new(&args.select, global, output.wants_blame())?;

    let mut result = pipeline.run(global.quiet)?;
    result.sort_by(output.sort.into());

    let printer = pipeline.printer(output, OutputFormat::Tree, global.quiet)?;
    print_result(&printer, &result, global.quiet)?;

    check_fail_on(&result, args.fail_on.tags())
}
