use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobList {
    Include,
    Exclude,
}

impl fmt::Display for GlobList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Include => "include",
            Self::Exclude => "exclude",
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Usage(String),
    #[error("Failed to resolve path: {}. Check that it exists and you have permission to read it.", path.display())]
    ResolvePath {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read the current directory")]
    CurrentDir(#[source] std::io::Error),
    #[error("Failed to write output")]
    Output(#[source] std::io::Error),
    #[error("Failed to read confirmation")]
    Prompt(#[source] dialoguer::Error),
    #[error("Failed to start file watcher")]
    WatchStart(#[source] notify_debouncer_mini::notify::Error),
    #[error("Failed to watch {}", path.display())]
    Watch {
        path: PathBuf,
        #[source]
        source: notify_debouncer_mini::notify::Error,
    },
    #[error("Failed to read {}. Check that it exists and you have permission to read it.", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to write {}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Invalid config in {}. Check its syntax and that its keys match the documented .todorc options.", path.display())]
    Config {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("Failed to serialize config")]
    SerializeConfig(#[source] serde_json::Error),
    #[error("Invalid baseline {}. It should be the output of `todo-tree scan --format json`.", path.display())]
    Baseline {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("Invalid {list} pattern: {glob}")]
    Glob {
        list: GlobList,
        glob: String,
        #[source]
        source: ignore::Error,
    },
    #[error("Invalid custom_pattern: {regex}. Check custom_pattern in your .todorc.json.")]
    CustomRegex {
        regex: String,
        #[source]
        source: Box<regex::Error>,
    },
    #[error("Failed to build include/exclude matcher")]
    GlobMatcher(#[source] ignore::Error),
    #[error("Failed to run git. Is it installed and on PATH?")]
    GitUnavailable(#[source] std::io::Error),
    #[error("git {command} failed: {stderr}")]
    GitCommand { command: String, stderr: String },
    #[error("--since requires a git repository, but {} is not inside one", path.display())]
    GitRepoNotFound { path: PathBuf },
    #[error(
        "Could not find a common ancestor of '{reference}' and HEAD. Check that the ref exists (in CI, fetch it with enough history)."
    )]
    GitMergeBaseNotFound {
        reference: String,
        #[source]
        source: Box<Error>,
    },
}

impl Error {
    pub fn read(path: &Path) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Read { path, source }
    }

    pub fn write(path: &Path) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Write { path, source }
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
