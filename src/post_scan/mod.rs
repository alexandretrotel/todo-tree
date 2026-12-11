mod baseline;
mod blame;
mod since;

use crate::domain::Report;
use crate::error::Result;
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
            since::retain_changed(result, since)?;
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
