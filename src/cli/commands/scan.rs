use crate::cli::args::{GlobalOptions, ScanArgs};
use crate::cli::fail_on::check_fail_on;
use crate::cli::settings::Settings;
use anyhow::Result;

pub fn run(args: ScanArgs, global: &GlobalOptions) -> Result<()> {
    let settings = Settings::resolve(&args.select, &args.output, global)?;
    let report = settings.scan()?;
    settings.report_tag_typos(&report);
    settings.print(&report)?;
    check_fail_on(&report, args.fail_on.tags())
}
