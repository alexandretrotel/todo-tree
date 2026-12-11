mod baseline;
mod blame;

use crate::domain::Report;
use crate::error::Result;
use crate::git;
use baseline::Baseline;
use std::path::Path;

pub struct PostScan {
    since: Option<String>,
    baseline: Option<Baseline>,
    blame: bool,
}

impl PostScan {
    pub fn new(since: Option<String>, baseline: Option<&Path>, blame: bool) -> Result<Self> {
        Ok(Self {
            since,
            baseline: baseline.map(Baseline::load).transpose()?,
            blame,
        })
    }

    pub fn apply(&self, result: &mut Report) -> Result<()> {
        if let Some(since) = &self.since {
            let root = result.root().to_path_buf();
            let changed = git::Repo::discover(&root)?.changed_lines(since)?;
            result.retain(|path, item| changed.contains(&root.join(path), item.line));
        }
        if let Some(baseline) = &self.baseline {
            baseline.subtract(result);
        }
        if self.blame {
            blame::attach(result);
        }
        Ok(())
    }
}
