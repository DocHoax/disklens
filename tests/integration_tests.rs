use std::fs::{self, File};
use std::io::Write;
use tempfile::tempdir;

use disklens::models::SortBy::Size;
use disklens::models::SortOrder::Desc;
use disklens::scanner::{ScanEngine, ScannerConfig};
use disklens::sorter::sort_files;

#[test]
fn test_scanner_basic() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let file_path = dir.path().join("test.txt");
    let mut file = File::create(&file_path)?;
    file.write_all(b"Hello, DiskLens!")?;

    let config = ScannerConfig {
        root: dir.path().to_path_buf(),
        max_depth: 0,
        excludes: vec![],
    };

    let engine = ScanEngine::new(config)?;
    let result = engine.scan()?;

    assert_eq!(result.total_files, 1);
    assert_eq!(result.total_size_bytes, 16);
    assert_eq!(result.largest_files.len(), 1);
    assert_eq!(result.largest_files[0].size_bytes, 16);

    Ok(())
}

#[test]
fn test_scanner_excludes() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let sub_dir = dir.path().join("node_modules");
    fs::create_dir(&sub_dir)?;
    let file_path = sub_dir.join("pkg.js");
    let mut file = File::create(&file_path)?;
    file.write_all(b"console.log('test');")?;

    let config = ScannerConfig {
        root: dir.path().to_path_buf(),
        max_depth: 0,
        excludes: vec!["node_modules".to_string()],
    };

    let engine = ScanEngine::new(config)?;
    let result = engine.scan()?;

    assert_eq!(result.total_files, 0);
    assert_eq!(result.total_size_bytes, 0);

    Ok(())
}

#[test]
fn test_nested_aggregation() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let sub = dir.path().join("sub");
    fs::create_dir(&sub)?;
    let f1 = sub.join("a.txt");
    let mut file1 = File::create(&f1)?;
    file1.write_all(b"12345")?; // 5 bytes

    let config = ScannerConfig {
        root: dir.path().to_path_buf(),
        max_depth: 0,
        excludes: vec![],
    };

    let engine = ScanEngine::new(config)?;
    let result = engine.scan()?;

    assert_eq!(result.total_size_bytes, 5);
    assert_eq!(result.total_files, 1);
    assert_eq!(result.total_directories, 1);
    assert!(result.largest_directories.iter().any(|d| d.size_bytes == 5));

    Ok(())
}

#[test]
fn test_depth_boundary() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let sub = dir.path().join("sub");
    fs::create_dir(&sub)?;
    let deep = sub.join("deep");
    fs::create_dir(&deep)?;
    let f1 = deep.join("deep.txt");
    let mut file1 = File::create(&f1)?;
    file1.write_all(b"deep content")?; // 12 bytes

    // Max depth 1 should only scan direct children of root (sub is child, but deep.txt is inside deep)
    let config = ScannerConfig {
        root: dir.path().to_path_buf(),
        max_depth: 1,
        excludes: vec![],
    };

    let engine = ScanEngine::new(config)?;
    let result = engine.scan()?;

    assert_eq!(result.total_files, 0);

    Ok(())
}

#[test]
fn test_unicode_and_spaces() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let f1 = dir.path().join("file with spaces & unicode 🚀.txt");
    let mut file1 = File::create(&f1)?;
    file1.write_all(b"unicode test")?;

    let config = ScannerConfig {
        root: dir.path().to_path_buf(),
        max_depth: 0,
        excludes: vec![],
    };

    let engine = ScanEngine::new(config)?;
    let result = engine.scan()?;

    assert_eq!(result.total_files, 1);
    assert_eq!(result.total_size_bytes, 12);

    Ok(())
}

#[test]
fn test_sorter() {
    let mut files = vec![
        disklens::models::FileInfo {
            path: "a.txt".to_string(),
            size_bytes: 100,
        },
        disklens::models::FileInfo {
            path: "b.txt".to_string(),
            size_bytes: 500,
        },
    ];
    sort_files(&mut files, Size, Desc);
    assert_eq!(files[0].size_bytes, 500);
}
