use crate::error::{Error, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn repo_root(path: &Path) -> Result<PathBuf> {
    let out =
        run(work_dir(path), &["rev-parse", "--show-toplevel"]).map_err(|error| match error {
            Error::GitCommand { .. } => Error::GitRepoNotFound {
                path: path.to_path_buf(),
            },
            other => other,
        })?;
    PathBuf::from(out.trim())
        .canonicalize()
        .map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })
}

pub fn run(dir: &Path, args: &[&str]) -> Result<String> {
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

pub fn work_dir(path: &Path) -> &Path {
    if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    }
}
