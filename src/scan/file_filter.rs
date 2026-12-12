use crate::error::{Error, Result};
use ignore::WalkBuilder;
use ignore::overrides::{Override, OverrideBuilder};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct ScanOptions {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub max_depth: usize,
    pub follow_links: bool,
    pub hidden: bool,
}

#[derive(Debug, Clone)]
pub struct FileFilter {
    root: PathBuf,
    options: ScanOptions,
    overrides: Option<Override>,
}

impl FileFilter {
    pub fn new(root: &Path, options: ScanOptions) -> Result<Self> {
        let root = root.canonicalize().map_err(Error::read(root))?;
        let overrides = build_overrides(&root, &options.include, &options.exclude)?;
        Ok(Self {
            root,
            options,
            overrides,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn walker(&self) -> WalkBuilder {
        let mut builder = WalkBuilder::new(&self.root);
        builder
            .hidden(!self.options.hidden)
            .filter_entry(|entry| entry.file_name() != ".git")
            .follow_links(self.options.follow_links)
            .max_depth((self.options.max_depth > 0).then_some(self.options.max_depth));
        if let Some(overrides) = &self.overrides {
            builder.overrides(overrides.clone());
        }
        builder
    }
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
