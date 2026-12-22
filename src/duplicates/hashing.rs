use std::fs::File;
use std::io::Read;

/// Buffered incremental BLAKE3 hasher.
/// Never loads entire files into memory.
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
/// Returns the hash hex string. On IO error, returns an error.
pub fn hash_file(path: &std::path::Path, buffer_size: usize) -> Result<String, std::io::Error> {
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

/// Compute BLAKE3 hash of a file with explicit Result return for error handling.
#[allow(dead_code)]
pub fn hash_file_result(path: &std::path::Path) -> Result<String, std::io::Error> {
    hash_file(path, 64 * 1024)
}

/// Compute BLAKE3 hash of a file, returning an empty string if hashing fails.
/// Retained for backward compatibility.
pub fn hash_file_graceful(path: &std::path::Path) -> String {
    hash_file(path, 64 * 1024).unwrap_or_default()
}
