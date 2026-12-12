mod blame;
mod diff;

pub use blame::attach_blame;
pub use diff::ChangedLines;

use crate::error::{Error, Result};
use crate::fs::dir_of;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct Repo {
    root: PathBuf,
}

impl Repo {
    pub fn discover(path: &Path) -> Result<Self> {
        let out =
            run(dir_of(path), &["rev-parse", "--show-toplevel"]).map_err(|error| match error {
                Error::GitCommand { .. } => Error::GitRepoNotFound {
                    path: path.to_path_buf(),
                },
                other => other,
            })?;
        let root = PathBuf::from(out.trim())
            .canonicalize()
            .map_err(Error::read(path))?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn changed_lines(&self, since: &str) -> Result<ChangedLines> {
        diff::changed_lines(&self.root, since)
    }
}

fn run(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "core.quotePath=false"])
        .args(args)
        .output()
        .map_err(Error::GitUnavailable)?;

    if !output.status.success() {
        return Err(Error::GitCommand {
            command: args[0].to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
