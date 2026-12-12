use crate::cli::args::{GlobalOptions, OutputArgs, ReportFormat, StatsArgs};
use crate::cli::exit::Outcome;
use crate::cli::settings::Settings;
use crate::error::{Error, Result};
use crate::render::summary;

pub fn run(args: &StatsArgs, global: &GlobalOptions) -> Result<Outcome> {
    let settings = Settings::resolve(&args.select, &OutputArgs::default(), global)?;
    let result = settings.scan()?;
    settings.report_tag_typos(&result);
    let summary = result.summary();
    let mut stdout = std::io::stdout().lock();
    if args.format == Some(ReportFormat::Json) {
        summary::write_json(&mut stdout, &summary).map_err(Error::Output)?;
    } else {
        summary::write_text(
            &mut stdout,
            &summary,
            settings.print_options.human.colored,
            global.quiet,
        )
        .map_err(Error::Output)?;
    }
    Ok(Outcome::fail_on(&result, args.fail_on.tags.as_deref()))
}
