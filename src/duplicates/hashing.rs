use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HashResult {
    Success(String),
    Unstable { pre_size: u64, post_size: u64 },
    IoError(String),
}

/// Buffered incremental BLAKE3 hasher.
pub struct BLAKE3Hasher {
    hasher: blake3::Hasher,
}

impl BLAKE3Hasher {
    pub fn new() -> Self {
        Self {
            hasher: blake3::Hasher::new(),
        }
    }

    pub fn update_chunk(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    pub fn finish(&mut self) -> String {
        self.hasher.finalize().to_string()
    }
}

impl Default for BLAKE3Hasher {
    fn default() -> Self {
        Self::new()
    }
}

/// Compute BLAKE3 hash of a file in streaming fashion with a fixed buffer size.
pub fn hash_file(path: &Path, buffer_size: usize) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;
    let mut hasher = BLAKE3Hasher::new();
    let mut buffer = vec![0u8; buffer_size];

    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update_chunk(&buffer[..bytes_read]);
    }

    Ok(hasher.finish())
}

/// Compute BLAKE3 hash of a file with pre/post metadata verification to detect mutation during hashing.
pub fn hash_file_safe(path: &Path) -> HashResult {
    let pre_meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) => return HashResult::IoError(e.to_string()),
    };

    let pre_size = pre_meta.len();

    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) => return HashResult::IoError(e.to_string()),
    };

    let mut hasher = BLAKE3Hasher::new();
    let mut buffer = vec![0u8; 64 * 1024];

    loop {
        match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                hasher.update_chunk(&buffer[..n]);
            }
            Err(e) => return HashResult::IoError(e.to_string()),
        }
    }

    let post_meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) => return HashResult::IoError(e.to_string()),
    };

    let post_size = post_meta.len();

    // Verify file did not change size during hashing
    if pre_size != post_size {
        return HashResult::Unstable {
            pre_size,
            post_size,
        };
    }

    if let (Ok(pre_modified), Ok(post_modified)) = (pre_meta.modified(), post_meta.modified())
        && pre_modified != post_modified
    {
        return HashResult::Unstable {
            pre_size,
            post_size,
        };
    }

    HashResult::Success(hasher.finish())
}

#[allow(dead_code)]
pub fn hash_file_result(path: &Path) -> Result<String, std::io::Error> {
    hash_file(path, 64 * 1024)
}

#[allow(dead_code)]
pub fn hash_file_graceful(path: &Path) -> String {
    hash_file(path, 64 * 1024).unwrap_or_default()
}
