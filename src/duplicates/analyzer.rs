use crate::duplicates::hashing::{HashResult, hash_file_safe};
use crate::duplicates::{DuplicateAnalysis, DuplicateGroup};
use crate::error::DiskLensError;
use crate::models::FileInfo;
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileIdentity {
    dev: u64,
    ino: u64,
}

pub struct DuplicateAnalyzer {
    min_size: u64,
}

impl DuplicateAnalyzer {
    pub fn new(min_size: u64) -> Self {
        Self { min_size }
    }

    pub fn analyze(
        &self,
        root: &Path,
        files: &[FileInfo],
    ) -> Result<DuplicateAnalysis, DiskLensError> {
        // Stage 1: Filter files by min_size and group by size
        let mut size_groups: HashMap<u64, Vec<&FileInfo>> = HashMap::new();
        for file in files {
            if file.size_bytes >= self.min_size {
                size_groups.entry(file.size_bytes).or_default().push(file);
            }
        }

        // Track seen filesystem identities (hard links) to prevent duplicate counting
        let mut seen_identities: HashSet<FileIdentity> = HashSet::new();

        // Stage 2 & 3: Hash candidate files whose size has > 1 file
        let mut content_groups: HashMap<String, Vec<String>> = HashMap::new();
        let mut total_dup_files = 0;
        let mut total_reclaimable = 0;

        for (&size, group) in &size_groups {
            if group.len() < 2 {
                continue;
            }

            let mut hash_map: HashMap<String, Vec<String>> = HashMap::new();
            for file in group {
                let path = Path::new(&file.path);

                // Check hard-link identity on Unix
                #[cfg(unix)]
                {
                    if let Ok(meta) = std::fs::metadata(path) {
                        let identity = FileIdentity {
                            dev: meta.dev(),
                            ino: meta.ino(),
                        };
                        // If this exact inode has already been processed, skip as a hard link
                        if !seen_identities.insert(identity) {
                            continue;
                        }
                    }
                }

                match hash_file_safe(path) {
                    HashResult::Success(hash) => {
                        hash_map.entry(hash).or_default().push(file.path.clone());
                    }
                    HashResult::Unstable { .. } | HashResult::IoError(_) => {
                        // Discard unstable or failed hashes
                        continue;
                    }
                }
            }

            for (hash, paths) in hash_map {
                if paths.len() > 1 {
                    let reclaimable = size * (paths.len() as u64 - 1);
                    total_dup_files += paths.len();
                    total_reclaimable += reclaimable;
                    content_groups.insert(hash, paths);
                }
            }
        }

        let mut groups = Vec::new();
        for (hash, paths) in content_groups {
            let sample_size = files
                .iter()
                .find(|f| f.path == paths[0])
                .map(|f| f.size_bytes)
                .unwrap_or(0);
            let mut group = DuplicateGroup::new(hash, sample_size);
            for path in paths {
                group.add_file(path, sample_size, group.hash.clone())?;
            }
            groups.push(group);
        }

        groups.sort_by_key(|a| std::cmp::Reverse(a.reclaimable_size));

        Ok(DuplicateAnalysis {
            root: root.display().to_string(),
            groups,
            total_duplicate_files: total_dup_files,
            reclaimable_bytes: total_reclaimable,
        })
    }
}
