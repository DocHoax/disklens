use globset::{Glob, GlobSet, GlobSetBuilder};
use std::collections::HashMap;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::error::DiskLensError;
use crate::models::{DirInfo, FileInfo, ScanResult};

pub struct ScannerConfig {
    pub root: PathBuf,
    pub max_depth: usize,
    pub excludes: Vec<String>,
}

pub struct ScanEngine {
    config: ScannerConfig,
    glob_set: GlobSet,
}

impl ScanEngine {
    pub fn new(config: ScannerConfig) -> Result<Self, DiskLensError> {
        let mut builder = GlobSetBuilder::new();
        for pattern in &config.excludes {
            builder.add(Glob::new(pattern)?);
        }
        let glob_set = builder.build()?;
        Ok(Self { config, glob_set })
    }

    pub fn scan(&self) -> Result<ScanResult, DiskLensError> {
        if !self.config.root.exists() {
            return Err(DiskLensError::PathNotFound(
                self.config.root.display().to_string(),
            ));
        }
        if !self.config.root.is_dir() {
            return Err(DiskLensError::NotADirectory(
                self.config.root.display().to_string(),
            ));
        }

        let mut total_size_bytes: u64 = 0;
        let mut total_files: u64 = 0;
        let mut total_directories: u64 = 0;
        let mut skipped_entries: u64 = 0;

        let root_path_str = self
            .config
            .root
            .canonicalize()
            .unwrap_or_else(|_| self.config.root.clone())
            .display()
            .to_string();

        let mut file_list: Vec<FileInfo> = Vec::new();
        let mut dir_sizes: HashMap<PathBuf, u64> = HashMap::new();

        // Use absolute path or canonicalize without breaking platform-specific representations
        let root_path = match self.config.root.canonicalize() {
            Ok(p) => normalize_windows_path(p),
            Err(_) => self
                .config
                .root
                .canonicalize()
                .unwrap_or_else(|_| self.config.root.clone()),
        };

        let mut walker = WalkDir::new(&root_path).min_depth(1);
        if self.config.max_depth > 0 {
            walker = walker.max_depth(self.config.max_depth);
        }

        for entry in walker.into_iter() {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => {
                    skipped_entries += 1;
                    continue;
                }
            };

            let path = entry.path();
            let normalized_path = normalize_windows_path(path.to_path_buf());

            // Check if any component of the path matches any exclude pattern
            let mut excluded = false;
            for component in normalized_path
                .strip_prefix(&root_path)
                .unwrap_or(&normalized_path)
                .components()
            {
                if let Some(comp_str) = component.as_os_str().to_str()
                    && self.glob_set.is_match(comp_str)
                {
                    excluded = true;
                    break;
                }
            }

            if excluded {
                skipped_entries += 1;
                continue;
            }

            if entry.file_type().is_dir() {
                total_directories += 1;
                dir_sizes.entry(path.to_path_buf()).or_insert(0);
            } else if entry.file_type().is_file() {
                let metadata = match std::fs::metadata(path) {
                    Ok(m) => m,
                    Err(_) => {
                        skipped_entries += 1;
                        continue;
                    }
                };

                let size = metadata.len();
                total_files += 1;
                total_size_bytes += size;

                file_list.push(FileInfo {
                    path: path.display().to_string(),
                    size_bytes: size,
                });

                // Aggregate parent directories
                let mut curr = path.parent();
                while let Some(p) = curr {
                    let norm_p = normalize_windows_path(p.to_path_buf());
                    if norm_p.starts_with(&root_path) {
                        *dir_sizes.entry(p.to_path_buf()).or_insert(0) += size;
                    }
                    if norm_p == root_path || p == self.config.root {
                        break;
                    }
                    curr = p.parent();
                }
            }
        }

        let mut largest_directories: Vec<DirInfo> = dir_sizes
            .into_iter()
            .map(|(p, s)| DirInfo {
                path: p.display().to_string(),
                size_bytes: s,
            })
            .collect();

        // Sort initially by size desc for extraction
        file_list.sort_by_key(|a| std::cmp::Reverse(a.size_bytes));
        largest_directories.sort_by_key(|a| std::cmp::Reverse(a.size_bytes));

        Ok(ScanResult {
            root: root_path_str,
            total_size_bytes,
            total_files,
            total_directories,
            skipped_entries,
            largest_files: file_list,
            largest_directories,
        })
    }
}

/// Helper function to strip Windows extended path prefix (`\\?\` or `\\?\UNC\`)
/// while fully preserving normal paths, UNC paths, and Unix absolute paths.
pub fn normalize_windows_path(path: PathBuf) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(stripped) = s.strip_prefix(r"\\?\UNC\") {
        // Convert \\?\UNC\server\share\... to \\server\share\...
        PathBuf::from(format!(r"\\{}", stripped))
    } else if let Some(stripped) = s.strip_prefix(r"\\?\") {
        // Convert \\?\C:\... to C:\...
        PathBuf::from(stripped)
    } else {
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_windows_path_variants() {
        let extended_drive = PathBuf::from(r"\\?\C:\Users\Test\file.txt");
        assert_eq!(
            normalize_windows_path(extended_drive),
            PathBuf::from(r"C:\Users\Test\file.txt")
        );

        let extended_unc = PathBuf::from(r"\\?\UNC\Server\Share\file.txt");
        assert_eq!(
            normalize_windows_path(extended_unc),
            PathBuf::from(r"\\Server\Share\file.txt")
        );

        let normal_path = PathBuf::from(r"C:\Users\Test\file.txt");
        assert_eq!(normalize_windows_path(normal_path.clone()), normal_path);

        let unix_path = PathBuf::from("/home/user/file.txt");
        assert_eq!(normalize_windows_path(unix_path.clone()), unix_path);
    }
}
