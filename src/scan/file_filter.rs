use crate::error::{Error, GlobList, Result};
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use ignore::overrides::{Override, OverrideBuilder};
use ignore::{Match, WalkBuilder};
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
    gitignore: Gitignore,
}

impl FileFilter {
    pub fn new(root: &Path, options: ScanOptions) -> Result<Self> {
        let root = root.canonicalize().map_err(|source| Error::Read {
            path: root.to_path_buf(),
            source,
        })?;
        let overrides = build_overrides(&root, &options.include, &options.exclude)?;
        let gitignore = root_gitignore(&root);
        Ok(Self {
            root,
            options,
            overrides,
            gitignore,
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

    pub fn is_relevant(&self, path: &Path) -> bool {
        if !path.starts_with(&self.root) {
            return true;
        }
        if !self.options.hidden && is_hidden(&self.root, path) {
            return false;
        }
        let is_dir = path.is_dir();
        if self
            .gitignore
            .matched_path_or_any_parents(path, is_dir)
            .is_ignore()
        {
            return false;
        }
        !matches!(
            self.overrides
                .as_ref()
                .map(|overrides| overrides.matched(path, is_dir)),
            Some(Match::Ignore(_))
        )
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
    for glob in include {
        builder.add(glob).map_err(|source| Error::Glob {
            list: GlobList::Include,
            glob: glob.clone(),
            source,
        })?;
    }
    for glob in exclude {
        builder
            .add(&format!("!{glob}"))
            .map_err(|source| Error::Glob {
                list: GlobList::Exclude,
                glob: glob.clone(),
                source,
            })?;
    }
    builder.build().map(Some).map_err(Error::GlobMatcher)
}

fn root_gitignore(root: &Path) -> Gitignore {
    let mut builder = GitignoreBuilder::new(root);
    builder.add(root.join(".gitignore"));
    builder.build().unwrap_or_else(|_| Gitignore::empty())
}

fn is_hidden(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .any(|component| {
            component
                .as_os_str()
                .to_str()
                .is_some_and(|name| name.starts_with('.'))
        })
}
