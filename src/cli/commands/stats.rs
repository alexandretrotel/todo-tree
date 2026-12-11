use crate::cli::args::OutputArgs;
use crate::cli::args::{GlobalOptions, ReportFormat, StatsArgs};
use crate::cli::fail_on::check_fail_on;
use crate::cli::settings::Settings;
use crate::render::stats;
use anyhow::Result;

pub fn run(args: StatsArgs, global: &GlobalOptions) -> Result<()> {
    let settings = Settings::resolve(&args.select, &OutputArgs::default(), global)?;
    let result = settings.scan()?;
    settings.report_tag_typos(&result);
    let summary = result.summary();
    let mut stdout = std::io::stdout().lock();
    if args.format == Some(ReportFormat::Json) {
        stats::write_json(&mut stdout, &summary)?;
    } else {
        stats::write_text(&mut stdout, &summary, settings.colored, global.quiet)?;
    }
    check_fail_on(&result, args.fail_on.tags())
}
