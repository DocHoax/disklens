use crate::error::DiskLensError;
use serde::{Deserialize, Serialize};

/// A group of files with identical content.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub files: Vec<String>,
    pub size_bytes: u64,
    pub reclaimable_size: u64,
    pub hash: String,
    pub files_hashed: usize,
    pub files_unhashable: usize,
}

impl DuplicateGroup {
    pub fn new(hash: String, size_bytes: u64) -> Self {
        Self {
            files: Vec::new(),
            size_bytes,
            reclaimable_size: size_bytes,
            hash,
            files_hashed: 0,
            files_unhashable: 0,
        }
    }

    pub fn add_file(
        &mut self,
        path: String,
        size_bytes: u64,
        hash: String,
    ) -> Result<(), DiskLensError> {
        self.files.push(path);
        self.size_bytes += size_bytes;
        self.reclaimable_size = self.size_bytes;
        self.hash = hash;
        self.files_hashed += 1;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn add_unhashable(&mut self, path: String, size_bytes: u64) {
        self.files.push(path);
        self.size_bytes += size_bytes;
        self.reclaimable_size = self.size_bytes;
        self.files_unhashable += 1;
    }
}
