use crate::artifacts::ArtifactInfo;
use crate::artifacts::rules::RuleMatcher;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct ArtifactDetector {
    matcher: RuleMatcher,
}

impl ArtifactDetector {
    pub fn new() -> Self {
        Self {
            matcher: RuleMatcher::new(),
        }
    }

    pub fn detect(&self, _root: &Path, dirs: &[PathBuf]) -> Vec<ArtifactInfo> {
        let mut results = Vec::new();
        let mut seen = HashSet::new();

        for dir in dirs {
            let name = match dir.file_name().and_then(|n| n.to_str()) {
                Some(n) => n,
                None => continue,
            };

            if !seen.insert(dir.clone()) {
                continue;
            }

            if let Some(rule) = self.matcher.match_rule(name) {
                let size_bytes = compute_dir_size(dir);
                results.push(ArtifactInfo {
                    path: dir.display().to_string(),
                    name: name.to_string(),
                    category: rule.category,
                    size_bytes,
                    rule: rule.name.clone(),
                    potentially_reclaimable: rule.potentially_reclaimable,
                    caveats: rule.caveats.clone(),
                });
            }
        }

        results.sort_by_key(|a| std::cmp::Reverse(a.size_bytes));
        results
    }
}

impl Default for ArtifactDetector {
    fn default() -> Self {
        Self::new()
    }
}

fn compute_dir_size(path: &Path) -> u64 {
    WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}
