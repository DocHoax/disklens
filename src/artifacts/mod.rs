pub mod categories;
pub mod detector;
pub mod rules;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactCategory {
    JavaScript,
    Rust,
    Python,
    Java,
    General,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactInfo {
    pub path: String,
    pub name: String,
    pub category: ArtifactCategory,
    pub size_bytes: u64,
    pub rule: String,
    pub potentially_reclaimable: bool,
    pub caveats: Vec<String>,
}
