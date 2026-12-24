use std::fs::File;
use std::io::Write;
use tempfile::tempdir;

use disklens::scanner::{ScanEngine, ScannerConfig};

#[test]
fn test_scanner_direct_metadata_verification() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let file_path = dir.path().join("direct_test.txt");
    let mut file = File::create(&file_path)?;
    file.write_all(b"1234567890123456")?; // exactly 16 bytes

    let direct_meta = std::fs::metadata(&file_path)?;
    println!("Direct file path: {:?}", file_path);
    println!("Direct metadata length: {}", direct_meta.len());
    assert_eq!(direct_meta.len(), 16);

    let config = ScannerConfig {
        root: dir.path().to_path_buf(),
        max_depth: 0,
        excludes: vec![],
    };

    let engine = ScanEngine::new(config)?;
    let result = engine.scan()?;

    println!("Scan result total_files: {}", result.total_files);
    println!("Scan result total_size_bytes: {}", result.total_size_bytes);
    println!("Scan result skipped_entries: {}", result.skipped_entries);

    assert_eq!(result.total_files, 1);
    assert_eq!(result.total_size_bytes, 16);

    Ok(())
}
