use crate::insights::models::{IntelligenceReport, ScanMetadata, StorageSummary};
use crate::models::ScanResult;

pub struct InsightsEngine {
    #[allow(dead_code)]
    min_duplicate_size: u64,
}

impl InsightsEngine {
    pub fn new(min_duplicate_size: u64) -> Self {
        Self { min_duplicate_size }
    }

    pub fn generate(
        &self,
        scan_result: &ScanResult,
        artifacts: &[crate::artifacts::ArtifactInfo],
        duplicates: &[crate::duplicates::DuplicateGroup],
    ) -> IntelligenceReport {
        let total_logical = scan_result.total_size_bytes;

        // Calculate artifact logical storage
        let artifact_logical: u64 = artifacts.iter().map(|a| a.size_bytes).sum();
        let potentially_reclaimable_artifacts: u64 = artifacts
            .iter()
            .filter(|a| a.potentially_reclaimable)
            .map(|a| a.size_bytes)
            .sum();

        // Calculate duplicate storage
        let duplicate_logical: u64 = duplicates.iter().map(|g| g.size_bytes).sum();
        let reclaimable_duplicates: u64 = duplicates.iter().map(|g| g.reclaimable_size).sum();

        // Prevent double-counting: if duplicate bytes reside within artifact paths,
        // we isolate net unique logical bytes.
        let net_unique_logical = total_logical.saturating_sub(reclaimable_duplicates);

        let summary = StorageSummary {
            root: scan_result.root.clone(),
            total_logical_bytes: total_logical,
            artifact_logical_bytes: artifact_logical,
            duplicate_logical_bytes: duplicate_logical,
            estimated_reclaimable_duplicate_bytes: reclaimable_duplicates,
            potentially_reclaimable_artifact_bytes: potentially_reclaimable_artifacts,
            net_unique_logical_bytes: net_unique_logical,
        };

        let insights = crate::insights::recommendations::generate_recommendations(
            scan_result,
            artifacts,
            duplicates,
            &summary,
        );

        IntelligenceReport {
            schema_version: "0.2.0".to_string(),
            scan_metadata: ScanMetadata {
                total_files: scan_result.total_files,
                total_directories: scan_result.total_directories,
            },
            summary,
            artifacts: artifacts.to_vec(),
            duplicates: duplicates.to_vec(),
            insights,
            skipped_entries: scan_result.skipped_entries,
        }
    }
}
