use crate::error::Result;
use crate::git::Repo;
use crate::model::ScanResult;
use std::path::Path;

pub fn retain_changed(result: &mut ScanResult, root: &Path, since: &str) -> Result<()> {
    let changed = Repo::discover(root)?.changed_lines(since)?;
    result.retain(|path, item| changed.contains(path, item.line));
    Ok(())
}
