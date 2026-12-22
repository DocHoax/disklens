pub mod analyzer;
pub mod grouping;
pub mod hashing;

pub use grouping::DuplicateGroup;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateAnalysis {
    pub root: String,
    pub groups: Vec<DuplicateGroup>,
    pub total_duplicate_files: usize,
    pub reclaimable_bytes: u64,
}
