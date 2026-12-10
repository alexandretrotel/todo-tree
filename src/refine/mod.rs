mod baseline;
mod blame;
mod since;

use crate::error::Result;
use crate::model::ScanResult;
use baseline::Baseline;
use std::path::{Path, PathBuf};

pub struct Refinements {
    root: PathBuf,
    since: Option<String>,
    baseline: Option<Baseline>,
    blame: bool,
}

impl Refinements {
    pub fn new(
        root: &Path,
        since: Option<String>,
        baseline: Option<&Path>,
        blame: bool,
    ) -> Result<Self> {
        Ok(Self {
            root: root.to_path_buf(),
            since,
            baseline: baseline.map(Baseline::load).transpose()?,
            blame,
        })
    }

    pub fn apply(&self, result: &mut ScanResult) -> Result<()> {
        if let Some(since) = &self.since {
            since::retain_changed(result, &self.root, since)?;
        }
        if let Some(baseline) = &self.baseline {
            baseline.subtract(result, &self.root);
        }
        if self.blame {
            blame::attach(result);
        }
        Ok(())
    }
}
