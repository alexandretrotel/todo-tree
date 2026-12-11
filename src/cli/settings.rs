use super::args::{GlobalOptions, OutputArgs, SelectArgs};
use super::suggest::closest_match;
use crate::baseline::Baseline;
use crate::config::{Config, Layer};
use crate::domain::{OutputFormat, Report, SortOrder, TagSet, default_tag_names};
use crate::git::{self, Repo};
use crate::render::{HumanOptions, PrintOptions, Printer};
use crate::scan::{FileFilter, MatchOptions, Matcher, ScanOptions, Scanner};
use anyhow::{Context, Result, bail};
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub struct Settings {
    pub root: PathBuf,
    pub printer: Printer,
    pub colored: bool,
    scanner: Scanner,
    repo: Option<Repo>,
    since: Option<String>,
    baseline: Option<Baseline>,
    blame: bool,
    sort: SortOrder,
    quiet: bool,
    tag_typos: Vec<(String, String)>,
}

impl Settings {
    pub fn resolve(
        select: &SelectArgs,
        output: &OutputArgs,
        global: &GlobalOptions,
    ) -> Result<Self> {
        let root = select.path.clone().unwrap_or_else(|| PathBuf::from("."));
        let root = root.canonicalize().with_context(|| {
            format!(
                "Failed to resolve path: {}. Check that it exists and you have permission to read it.",
                root.display()
            )
        })?;

        let config = Config::resolve(&root, global.config.as_deref())?;
        let known_tags = TagSet::new(&config.tags).with(&TagSet::new(&default_tag_names()));
        let config = config.apply(Layer {
            tags: select.tags.clone().filter(|tags| !tags.is_empty()),
            include: select.include.clone().filter(|include| !include.is_empty()),
            exclude: select.exclude.clone(),
            format: output.format,
            no_color: global.no_color.then_some(true),
            ignore_case: select.ignore_case.then_some(true),
            require_colon: select.no_require_colon.then_some(false),
            ..Layer::default()
        });
        let tag_typos = tag_typos(
            &TagSet::new(select.tags.as_deref().unwrap_or_default()),
            &known_tags,
        );

        let format = config.format.unwrap_or(OutputFormat::Tree);
        if output.group_by_tag && format != OutputFormat::Tree {
            bail!(
                "--group-by-tag only applies to the tree format, but the output format is {}",
                format.name()
            );
        }

        let matcher = Matcher::new(
            &TagSet::new(&config.tags),
            MatchOptions {
                ignore_case: config.ignore_case,
                require_colon: config.require_colon,
                custom_pattern: config.custom_pattern.as_deref(),
            },
        )?;
        let filter = FileFilter::new(
            &root,
            ScanOptions {
                include: config.include.clone(),
                exclude: config.exclude.clone(),
                max_depth: select.depth.unwrap_or(0),
                follow_links: select.follow_links,
                hidden: select.hidden,
            },
        )?;
        let repo = match (&select.since, format) {
            (Some(_), _) => Some(Repo::discover(&root)?),
            (None, OutputFormat::Sarif) => Repo::discover(&root).ok(),
            (None, _) => None,
        };
        let baseline = select.baseline.as_deref().map(Baseline::load).transpose()?;
        let colored = !config.no_color && super::supports_color(supports_color::Stream::Stdout);
        let printer = Printer::new(PrintOptions {
            format,
            repo_root: repo.as_ref().map(|repo| repo.root().to_path_buf()),
            human: HumanOptions {
                colored,
                show_summary: !global.quiet && format.is_human(),
                group_by_tag: output.group_by_tag,
            },
        });

        Ok(Self {
            scanner: Scanner::new(matcher, filter),
            root,
            printer,
            colored,
            repo,
            since: select.since.clone(),
            baseline,
            blame: output.wants_blame(),
            sort: output.sort,
            quiet: global.quiet,
            tag_typos,
        })
    }

    pub fn filter(&self) -> &FileFilter {
        self.scanner.filter()
    }

    pub fn scan(&self) -> Result<Report> {
        let mut report = scan_with_progress(&self.scanner, &self.root, show_progress(self.quiet))?;
        if let (Some(since), Some(repo)) = (&self.since, &self.repo) {
            let changed = repo.changed_lines(since)?;
            let root = report.root().to_path_buf();
            report.retain(|path, item| changed.contains(&root.join(path), item.line));
        }
        if let Some(baseline) = &self.baseline {
            baseline.subtract(&mut report);
        }
        if self.blame {
            git::attach_blame(&mut report);
        }
        report.sort_by(self.sort);
        Ok(report)
    }

    pub fn print(&self, report: &Report) -> Result<()> {
        if self.quiet && report.is_empty() && self.printer.format().is_human() {
            return Ok(());
        }
        self.printer.print(report)?;
        Ok(())
    }

    pub fn report_tag_typos(&self, report: &Report) {
        if self.quiet {
            return;
        }
        let summary = report.summary();
        for (tag, suggestion) in &self.tag_typos {
            if !summary.tag_counts.contains_key(tag.as_str()) {
                eprintln!("No matches for tag '{tag}' (did you mean '{suggestion}'?)");
            }
        }
    }
}

fn tag_typos(requested: &TagSet, known: &TagSet) -> Vec<(String, String)> {
    requested
        .iter()
        .filter(|tag| !known.contains(tag))
        .filter_map(|tag| {
            let suggestion = closest_match(tag, known.iter().map(|known| known.as_str()))?;
            Some((tag.to_string(), suggestion.to_string()))
        })
        .collect()
}

fn scan_with_progress(scanner: &Scanner, path: &Path, enabled: bool) -> Result<Report> {
    if !enabled {
        return Ok(scanner.scan()?);
    }

    std::thread::scope(|scope| {
        let handle = scope.spawn(|| scanner.scan());
        let start = Instant::now();
        let spinner = ProgressBar::hidden();

        while !handle.is_finished() {
            std::thread::sleep(Duration::from_millis(50));
            if spinner.is_hidden() && start.elapsed() >= Duration::from_secs(1) {
                spinner.set_draw_target(ProgressDrawTarget::stderr());
                spinner.set_style(
                    ProgressStyle::with_template("{spinner} Scanning {msg}... {elapsed}")
                        .expect("valid progress template"),
                );
                spinner.set_message(path.display().to_string());
                spinner.enable_steady_tick(Duration::from_millis(100));
            }
        }

        spinner.finish_and_clear();
        Ok(handle.join().expect("scan thread panicked")?)
    })
}

fn show_progress(quiet: bool) -> bool {
    !quiet && !is_ci() && io::stderr().is_terminal()
}

fn is_ci() -> bool {
    match std::env::var("CI") {
        Ok(value) => !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false"),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(names: &[&str]) -> TagSet {
        TagSet::new(names)
    }

    #[test]
    fn tag_typos_suggests_the_closest_known_tag() {
        let typos = tag_typos(&tags(&["fixm", "TODO"]), &tags(&["TODO", "FIXME"]));
        assert_eq!(typos, vec![("FIXM".to_string(), "FIXME".to_string())]);
    }

    #[test]
    fn tag_typos_ignores_new_tags_with_no_close_match() {
        assert!(tag_typos(&tags(&["SECURITY"]), &tags(&["TODO", "FIXME"])).is_empty());
    }
}
