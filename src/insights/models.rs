use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InsightCategory {
    Artifacts,
    Duplicates,
    StorageConcentration,
    LargeFiles,
    Caches,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    High,
    Medium,
    Low,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Confidence {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Insight {
    pub id: String,
    pub category: InsightCategory,
    pub title: String,
    pub description: String,
    pub severity: Severity,
    pub confidence: Confidence,
    pub relevant_paths: Vec<String>,
    pub supporting_measurements: Vec<String>,
    pub evidence_explanation: String,
    pub suggested_investigation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageSummary {
    pub root: String,
    pub total_logical_bytes: u64,
    pub artifact_logical_bytes: u64,
    pub duplicate_logical_bytes: u64,
    pub estimated_reclaimable_duplicate_bytes: u64,
    pub potentially_reclaimable_artifact_bytes: u64,
    pub net_unique_logical_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntelligenceReport {
    pub schema_version: String,
    pub scan_metadata: ScanMetadata,
    pub summary: StorageSummary,
    pub artifacts: Vec<crate::artifacts::ArtifactInfo>,
    pub duplicates: Vec<crate::duplicates::DuplicateGroup>,
    pub insights: Vec<Insight>,
    pub skipped_entries: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanMetadata {
    pub total_files: u64,
    pub total_directories: u64,
}
