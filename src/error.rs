//! Errors returned by the library.

use std::path::PathBuf;

/// Everything that can go wrong in the library.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A file or directory couldn't be read or resolved.
    #[error("Failed to read {}. Check that it exists and you have permission to read it.", path.display())]
    Read {
        /// The path that failed.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// A file couldn't be written.
    #[error("Failed to write {}", path.display())]
    Write {
        /// The path that failed.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// A config file exists but is invalid.
    #[error("Invalid config in {}. Check its syntax and that its keys match the documented .todorc options.", path.display())]
    Config {
        /// The config file.
        path: PathBuf,
        /// What was wrong with it.
        #[source]
        source: Box<figment::Error>,
    },
    /// Configuration from environment variables is invalid.
    #[error("Invalid TODO_TREE_* environment variable")]
    Env(#[source] Box<figment::Error>),
    /// A config couldn't be serialized for saving.
    #[error("Failed to serialize config: {0}")]
    SerializeConfig(String),
    /// A baseline file isn't valid `scan --json` output.
    #[error("Invalid baseline {}. It should be the output of `todo-tree scan --json`.", path.display())]
    Baseline {
        /// The baseline file.
        path: PathBuf,
        /// The parse error.
        #[source]
        source: serde_json::Error,
    },
    /// An include or exclude glob is invalid.
    #[error("Invalid pattern: {pattern}")]
    Pattern {
        /// The pattern as given.
        pattern: String,
        /// The parse error.
        #[source]
        source: ignore::Error,
    },
    /// The include/exclude matcher couldn't be built.
    #[error("Failed to build include/exclude matcher")]
    Overrides(#[source] ignore::Error),
    /// The `git` binary couldn't be run.
    #[error("Failed to run git. Is it installed and on PATH?")]
    GitUnavailable(#[source] std::io::Error),
    /// A git command failed.
    #[error("git {command} failed: {stderr}")]
    Git {
        /// The git arguments.
        command: String,
        /// What git printed to stderr.
        stderr: String,
    },
    /// `--since` was used outside a git repository.
    #[error("--since requires a git repository, but {} is not inside one", path.display())]
    NotARepository {
        /// The scanned path.
        path: PathBuf,
    },
    /// The `--since` ref has no common ancestor with `HEAD`.
    #[error(
        "Could not find a common ancestor of '{reference}' and HEAD. Check that the ref exists (in CI, fetch it with enough history)."
    )]
    NoMergeBase {
        /// The ref passed to `--since`.
        reference: String,
        /// The git error.
        #[source]
        source: Box<Error>,
    },
}

/// A `Result` with the library's [`Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;
