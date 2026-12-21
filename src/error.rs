use thiserror::Error;

#[derive(Error, Debug)]
pub enum DiskLensError {
    #[error("Path not found: {0}")]
    PathNotFound(String),

    #[error("Path is not a directory: {0}")]
    NotADirectory(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Glob pattern error: {0}")]
    Glob(#[from] globset::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
