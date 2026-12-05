//! Who last changed a line, from `git blame`.

use serde::{Deserialize, Serialize};

/// Who last changed the line a TODO item is on. All fields are `None` when
/// the line isn't committed yet.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Blame {
    /// The commit that last changed the line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    /// The author of that commit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// The commit's author time, in seconds since the Unix epoch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

impl Blame {
    /// Blame for a line that isn't committed yet.
    pub fn uncommitted() -> Self {
        Self::default()
    }

    /// Whether the line isn't committed yet.
    pub fn is_uncommitted(&self) -> bool {
        self.commit.is_none()
    }
}
