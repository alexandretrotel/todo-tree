use crate::error::{Error, Result};
use ignore::WalkBuilder;
use ignore::overrides::{Override, OverrideBuilder};
use std::path::Path;

#[derive(Debug, Default)]
pub struct ScanOptions {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub max_depth: Option<usize>,
    pub follow: bool,
    pub hidden: bool,
}

pub fn walker(root: &Path, options: &ScanOptions) -> Result<WalkBuilder> {
    let mut builder = WalkBuilder::new(root);
    builder
        .hidden(!options.hidden)
        .filter_entry(|entry| entry.file_name() != ".git")
        .follow_links(options.follow)
        .max_depth(options.max_depth);
    if let Some(overrides) = build_overrides(root, &options.include, &options.exclude)? {
        builder.overrides(overrides);
    }
    Ok(builder)
}

fn build_overrides(
    root: &Path,
    include: &[String],
    exclude: &[String],
) -> Result<Option<Override>> {
    if include.is_empty() && exclude.is_empty() {
        return Ok(None);
    }

    let mut builder = OverrideBuilder::new(root);
    let globs = include.iter().map(|glob| ("include", glob.clone(), glob));
    let negated = exclude
        .iter()
        .map(|glob| ("exclude", format!("!{glob}"), glob));
    for (list, pattern, glob) in globs.chain(negated) {
        builder.add(&pattern).map_err(|source| Error::Glob {
            list,
            glob: glob.clone(),
            source,
        })?;
    }
    builder.build().map(Some).map_err(Error::GlobMatcher)
}
