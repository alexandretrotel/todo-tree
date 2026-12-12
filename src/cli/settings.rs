use super::args::{GlobalOptions, OutputArgs, SelectArgs};
use super::suggest::closest_match;
use crate::baseline::Baseline;
use crate::config::{Config, Layer};
use crate::domain::{GroupBy, OutputFormat, Report, SortOrder, Tag, TagSet, default_tag_names};
use crate::error::{Error, Result};
use crate::git::{self, Repo};
use crate::render::{HumanOptions, PrintOptions};
use crate::scan::{FileFilter, MatchOptions, Matcher, ScanOptions, Scanner};
use std::path::PathBuf;

pub struct Settings {
    pub print_options: PrintOptions,
    scanner: Scanner,
    since: Option<(String, Repo)>,
    baseline: Option<Baseline>,
    blame: bool,
    sort: SortOrder,
}

impl Settings {
    pub fn resolve(
        select: &SelectArgs,
        output: &OutputArgs,
        global: &GlobalOptions,
    ) -> Result<Self> {
        let root = select.path.clone().unwrap_or_else(|| PathBuf::from("."));
        let root = root
            .canonicalize()
            .map_err(|source| Error::ResolvePath { path: root, source })?;

        let config = Config::resolve(&root, global.config.as_deref())?;
        let known_tags = TagSet::new(&[config.tags.clone(), default_tag_names()].concat());
        let config = config.apply(Layer {
            tags: select.tags.clone(),
            include: select.include.clone(),
            exclude: select.exclude.clone(),
            format: output.format,
            color: global.color,
            ignore_case: select.ignore_case.then_some(true),
            optional_colon: select.optional_colon.then_some(true),
            hidden: select.hidden.then_some(true),
            follow: select.follow.then_some(true),
            max_depth: select.max_depth,
            ..Layer::default()
        });
        if !global.quiet {
            let requested = TagSet::new(select.tags.as_deref().unwrap_or_default());
            for (tag, suggestion) in tag_typos(&requested, &known_tags) {
                eprintln!("Unknown tag '{tag}' (did you mean '{suggestion}'?)");
            }
        }

        let format = config.format.unwrap_or(OutputFormat::Tree);
        if output.group_by_tag && format != OutputFormat::Tree {
            let name = format!("{format:?}").to_lowercase();
            return Err(Error::Usage(format!(
                "--group-by-tag only applies to the tree format, but the output format is {name}"
            )));
        }

        let matcher = Matcher::new(
            &TagSet::new(&config.tags),
            MatchOptions {
                ignore_case: config.ignore_case,
                optional_colon: config.optional_colon,
                custom_pattern: config.custom_pattern.as_deref(),
            },
        )?;
        let filter = FileFilter::new(
            root.clone(),
            ScanOptions {
                include: config.include,
                exclude: config.exclude,
                max_depth: config.max_depth,
                follow: config.follow,
                hidden: config.hidden,
            },
        )?;
        let repo = match (&select.since, format) {
            (Some(_), _) => Some(Repo::discover(&root)?),
            (None, OutputFormat::Sarif) => Repo::discover(&root).ok(),
            (None, _) => None,
        };
        let baseline = select.baseline.as_deref().map(Baseline::load).transpose()?;
        let print_options = PrintOptions {
            format,
            repo_root: repo.as_ref().map(|repo| repo.root().to_path_buf()),
            human: HumanOptions {
                colored: super::stdout_colored(config.color),
                show_summary: !global.quiet,
                group_by: if output.group_by_tag {
                    GroupBy::Tag
                } else {
                    GroupBy::File
                },
            },
        };

        Ok(Self {
            scanner: Scanner::new(matcher, filter),
            print_options,
            since: select.since.clone().zip(repo),
            baseline,
            blame: output.blame || output.sort == SortOrder::Age,
            sort: output.sort,
        })
    }

    pub fn scan(&self) -> Result<Report> {
        let mut report = self.scanner.scan();
        if let Some((since, repo)) = &self.since {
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
}

fn tag_typos(requested: &TagSet, known: &TagSet) -> Vec<(String, String)> {
    requested
        .iter()
        .filter(|tag| !known.contains(tag))
        .filter_map(|tag| {
            let suggestion = closest_match(tag, known.iter().map(Tag::as_str))?;
            Some((tag.to_string(), suggestion.to_string()))
        })
        .collect()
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
