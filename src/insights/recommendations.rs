use crate::insights::models::{Confidence, Insight, InsightCategory, Severity, StorageSummary};
use crate::models::ScanResult;

pub fn generate_recommendations(
    scan_result: &ScanResult,
    artifacts: &[crate::artifacts::ArtifactInfo],
    duplicates: &[crate::duplicates::DuplicateGroup],
    summary: &StorageSummary,
) -> Vec<Insight> {
    let mut insights = Vec::new();

    // 1. Artifact finding
    if summary.artifact_logical_bytes > 0 {
        let percentage = if summary.total_logical_bytes > 0 {
            (summary.artifact_logical_bytes as f64 / summary.total_logical_bytes as f64) * 100.0
        } else {
            0.0
        };

        let severity = if percentage > 40.0 {
            Severity::High
        } else if percentage > 15.0 {
            Severity::Medium
        } else {
            Severity::Low
        };

        let paths: Vec<String> = artifacts.iter().take(3).map(|a| a.path.clone()).collect();
        insights.push(Insight {
            id: "ART-01".to_string(),
            category: InsightCategory::Artifacts,
            title: "Development artifacts consume significant storage".to_string(),
            description: format!(
                "Recognized development artifacts (node_modules, target, caches) account for {} bytes ({:.1}% of total storage).",
                summary.artifact_logical_bytes, percentage
            ),
            severity,
            confidence: Confidence::High,
            relevant_paths: paths,
            supporting_measurements: vec![
                format!("Artifact bytes: {}", summary.artifact_logical_bytes),
                format!("Potentially reclaimable bytes: {}", summary.potentially_reclaimable_artifact_bytes),
            ],
            evidence_explanation: "Matched directory names against known artifact categories (JavaScript, Rust, Python, Java, General).".to_string(),
            suggested_investigation: "Review listed artifact directories and remove stale build outputs or package caches if no longer needed.".to_string(),
        });
    }

    // 2. Duplicates finding
    if summary.estimated_reclaimable_duplicate_bytes > 0 {
        let dup_count: usize = duplicates.iter().map(|g| g.files.len()).sum();
        insights.push(Insight {
            id: "DUP-01".to_string(),
            category: InsightCategory::Duplicates,
            title: "Exact duplicate files detected".to_string(),
            description: format!(
                "Found {} duplicate files across {} content groups representing {} bytes of potentially reclaimable space.",
                dup_count, duplicates.len(), summary.estimated_reclaimable_duplicate_bytes
            ),
            severity: if summary.estimated_reclaimable_duplicate_bytes > 50_000_000 {
                Severity::High
            } else {
                Severity::Medium
            },
            confidence: Confidence::High,
            relevant_paths: duplicates
                .iter()
                .take(3)
                .flat_map(|g| g.files.clone())
                .collect(),
            supporting_measurements: vec![
                format!("Reclaimable duplicate bytes: {}", summary.estimated_reclaimable_duplicate_bytes),
                format!("Duplicate groups: {}", duplicates.len()),
            ],
            evidence_explanation: "Files grouped by exact byte size and verified via streaming BLAKE3 cryptographic hashing.".to_string(),
            suggested_investigation: "Inspect duplicate groups and consolidate redundant copies or utilize hard links where appropriate.".to_string(),
        });
    }

    // 3. Storage concentration (Dominant directories)
    if !scan_result.largest_directories.is_empty() {
        let top_dir = &scan_result.largest_directories[0];
        insights.push(Insight {
            id: "CON-01".to_string(),
            category: InsightCategory::StorageConcentration,
            title: "Storage concentration detected in top directory".to_string(),
            description: format!(
                "Directory {} accounts for {} bytes.",
                top_dir.path, top_dir.size_bytes
            ),
            severity: Severity::Info,
            confidence: Confidence::High,
            relevant_paths: vec![top_dir.path.clone()],
            supporting_measurements: vec![format!("Directory size: {} bytes", top_dir.size_bytes)],
            evidence_explanation:
                "Aggregated parent directory sizes recursively from file metadata.".to_string(),
            suggested_investigation:
                "Explore the contents of this directory to identify specific sub-consumers."
                    .to_string(),
        });
    }

    insights
}
