use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Tree,
    Flat,
    Json,
    Sarif,
}

impl OutputFormat {
    pub fn is_human(self) -> bool {
        matches!(self, Self::Tree | Self::Flat)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Tree => "tree",
            Self::Flat => "flat",
            Self::Json => "json",
            Self::Sarif => "sarif",
        }
    }
}
