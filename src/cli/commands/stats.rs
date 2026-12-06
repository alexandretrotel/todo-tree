use crate::cli::args::{GlobalOptions, StatsArgs};
use crate::cli::fail_on::check_fail_on;
use crate::cli::pipeline::{OutputFlags, Pipeline, is_ci};
use crate::model::Priority;
use crate::render::style::{paint, priority_to_color};
use crate::render::text::format_duration;
use anyhow::Result;
use owo_colors::Style;
use serde_json::json;

pub fn run(args: StatsArgs, global: &GlobalOptions) -> Result<()> {
    let flags = OutputFlags {
        json: args.json,
        ..OutputFlags::default()
    };
    let pipeline = Pipeline::new(&args.select, global, flags)?;
    let result = pipeline.run(global.quiet)?;
    let summary = &result.summary;
    let tags = summary.sorted_tag_counts();

    let colored = !pipeline.config.no_color && !args.plain;
    if !colored {
        owo_colors::set_override(false);
    }

    if pipeline.config.json || is_ci() {
        let tag_counts: serde_json::Map<String, serde_json::Value> = tags
            .iter()
            .map(|(tag, count)| (tag.to_string(), json!(count)))
            .collect();
        let stats = json!({
            "total_count": summary.total_count,
            "files_with_todos": summary.files_with_todos,
            "files_scanned": summary.files_scanned,
            "tag_counts": tag_counts,
            "duration_ms": summary.duration_ms,
            "items_per_file": summary.avg_items_per_file(),
        });
        println!("{}", serde_json::to_string_pretty(&stats)?);
        return check_fail_on(&result, args.fail_on.as_deref());
    }

    let heading = |text: &str| {
        if !global.quiet {
            println!("{}", paint(text, Style::new().bold()));
        }
    };

    heading("TODO statistics");
    println!("  Total items:        {}", summary.total_count);
    println!("  Files with TODOs:   {}", summary.files_with_todos);
    println!("  Files scanned:      {}", summary.files_scanned);
    println!(
        "  Scan time:          {}",
        format_duration(summary.duration_ms)
    );
    if summary.files_with_todos > 0 {
        println!("  Avg items per file: {:.2}", summary.avg_items_per_file());
    }

    if !tags.is_empty() {
        if !global.quiet {
            println!();
        }
        heading("By tag");
    }

    const BAR_WIDTH: usize = 20;
    for (tag, count) in tags {
        let percentage = summary.tag_percentage(count);
        let filled = ((percentage / 100.0) * BAR_WIDTH as f64) as usize;
        let bar = "█".repeat(filled) + &"░".repeat(BAR_WIDTH - filled);
        let label = format!("{tag:<8}");
        let color = priority_to_color(Priority::from_tag(tag));
        println!(
            "  {} {count:>4} ({percentage:>5.1}%) {}",
            paint(&label, Style::new().color(color)),
            paint(&bar, Style::new().dimmed())
        );
    }

    check_fail_on(&result, args.fail_on.as_deref())
}
