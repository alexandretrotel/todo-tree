mod blame;
mod diff;

pub use blame::blame;

use crate::error::{Error, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Repo {
    root: PathBuf,
}

impl Repo {
    pub fn discover(path: &Path) -> Result<Self> {
        let out =
            run(work_dir(path), &["rev-parse", "--show-toplevel"]).map_err(
                |error| match error {
                    Error::GitCommand { .. } => Error::GitRepoNotFound {
                        path: path.to_path_buf(),
                    },
                    other => other,
                },
            )?;
        let root = PathBuf::from(out.trim())
            .canonicalize()
            .map_err(|source| Error::Read {
                path: path.to_path_buf(),
                source,
            })?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn run(&self, args: &[&str]) -> Result<String> {
        run(&self.root, args)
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

fn work_dir(path: &Path) -> &Path {
    if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    }
}
