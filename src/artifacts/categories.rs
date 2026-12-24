use crate::artifacts::ArtifactCategory;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[allow(dead_code)]
pub struct ArtifactConfig {
    pub custom_dirs: Vec<String>,
    pub custom_categories: Vec<(String, ArtifactCategory)>,
}
