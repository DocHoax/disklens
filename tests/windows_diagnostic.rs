use std::fs::File;
use std::io::Write;
use tempfile::tempdir;
use walkdir::WalkDir;

use disklens::scanner::{ScanEngine, ScannerConfig};

#[test]
fn test_windows_scanner_diagnostic_pipeline() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;

    // 1. Basic file with open handle
    let file_path = dir.path().join("diagnostic_probe.txt");
    let mut file = File::create(&file_path)?;
    file.write_all(b"1234567890123456")?; // exactly 16 bytes

    // 2. Nested directory scenario with open handle
    let sub_dir = dir.path().join("nested");
    std::fs::create_dir(&sub_dir)?;
    let nested_file_path = sub_dir.join("nested_probe.txt");
    let mut nested_file = File::create(&nested_file_path)?;
    nested_file.write_all(b"12345")?; // 5 bytes

    // 3. Unicode and spaces filename scenario with open handle
    let unicode_file_path = dir.path().join("file with spaces & unicode 🚀.txt");
    let mut unicode_file = File::create(&unicode_file_path)?;
    unicode_file.write_all(b"unicode test")?; // 12 bytes

    println!("=== WINDOWS DIAGNOSTIC PROBE (OPEN HANDLES) ===");
    println!("Configured root path: {:?}", dir.path());

    for e in WalkDir::new(dir.path()).min_depth(1).into_iter().flatten() {
        let p = e.path();
        if p.is_file() {
            let entry_meta = e.metadata().map(|m| m.len());
            let direct_meta = std::fs::metadata(p).map(|m| m.len());
            println!(
                "  Path: {:?} | WalkDir entry.metadata(): {:?} | std::fs::metadata(): {:?}",
                p, entry_meta, direct_meta
            );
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
    println!("================================================");

    assert_eq!(result.total_files, 3);
    // 16 + 5 + 12 = 33 bytes total
    assert_eq!(result.total_size_bytes, 33);

    Ok(())
}
