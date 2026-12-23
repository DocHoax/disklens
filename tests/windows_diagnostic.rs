use std::fs::File;
use std::io::Write;
use tempfile::tempdir;
use walkdir::WalkDir;

use disklens::scanner::{ScanEngine, ScannerConfig};

#[test]
fn test_windows_scanner_diagnostic_pipeline() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let file_path = dir.path().join("diagnostic_probe.txt");
    let mut file = File::create(&file_path)?;
    file.write_all(b"1234567890123456")?; // exactly 16 bytes

    let direct_meta = std::fs::metadata(&file_path)?;
    println!("=== WINDOWS DIAGNOSTIC PROBE ===");
    println!("Configured root path: {:?}", dir.path());
    println!("Canonical root path: {:?}", dir.path().canonicalize());
    println!("Direct file path: {:?}", file_path);
    println!("Direct metadata length: {}", direct_meta.len());

    let root_path = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|_| dir.path().to_path_buf());
    println!("WalkDir iteration trace over root: {:?}", root_path);
    for entry in WalkDir::new(&root_path).min_depth(1) {
        match entry {
            Ok(e) => {
                println!(
                    "  WalkDir entry: {:?} | file_type: {:?} | metadata: {:?}",
                    e.path(),
                    e.file_type(),
                    e.metadata().map(|m| m.len())
                );
            }
            Err(err) => {
                println!("  WalkDir error: {:?}", err);
            }
        }
    }

    let config = ScannerConfig {
        root: dir.path().to_path_buf(),
        max_depth: 0,
        excludes: vec![],
    };

    let engine = ScanEngine::new(config)?;
    let result = engine.scan()?;

    println!("Scan result root: {}", result.root);
    println!("Scan result total_files: {}", result.total_files);
    println!("Scan result total_size_bytes: {}", result.total_size_bytes);
    println!("Scan result skipped_entries: {}", result.skipped_entries);
    println!("Largest files found: {:?}", result.largest_files);
    println!("================================");

    assert_eq!(result.total_files, 1);
    assert_eq!(result.total_size_bytes, 16);

    Ok(())
}
