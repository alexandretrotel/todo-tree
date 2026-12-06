use crate::model::ScanResult;
use anyhow::Result;
use std::fmt;

#[derive(Debug)]
pub struct FailOnMatched {
    pub count: usize,
    pub tags: Vec<String>,
}

impl fmt::Display for FailOnMatched {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "found {} {} matching --fail-on {}",
            self.count,
            if self.count == 1 { "item" } else { "items" },
            self.tags.join(",")
        )
    }
}

impl std::error::Error for FailOnMatched {}

pub fn check_fail_on(result: &ScanResult, fail_on: Option<&[String]>) -> Result<()> {
    let Some(tags) = fail_on else {
        return Ok(());
    };

    let count = result
        .items()
        .filter(|(_, item)| tags.iter().any(|t| t.eq_ignore_ascii_case(&item.tag)))
        .count();

    if count > 0 {
        return Err(FailOnMatched {
            count,
            tags: tags.to_vec(),
        }
        .into());
    }

    Ok(())
}
