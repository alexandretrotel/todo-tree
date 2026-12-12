use crate::cli::args::{GlobalOptions, ScanArgs};
use crate::cli::exit::Outcome;
use crate::cli::settings::Settings;
use crate::error::Result;

pub fn run(args: &ScanArgs, global: &GlobalOptions) -> Result<Outcome> {
    let settings = Settings::resolve(&args.select, &args.output, global)?;
    let report = settings.scan()?;
    settings.report_tag_typos(&report);
    settings.print(&report)?;
    Ok(Outcome::fail_on(&report, args.fail_on.tags.as_deref()))
}
