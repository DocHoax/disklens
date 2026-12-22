use std::fs::{self, File};
use std::io::Write;
use tempfile::tempdir;
use assert_cmd::Command;

use disklens::artifacts::detector::ArtifactDetector;
use disklens::duplicates::analyzer::DuplicateAnalyzer;
use disklens::duplicates::hashing::{hash_file, hash_file_graceful};
use disklens::insights::InsightsEngine;
use disklens::models::{FileInfo, SortBy, SortOrder};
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
        FileInfo {
            path: "a.txt".to_string(),
            size_bytes: 100,
        },
        FileInfo {
            path: "b.txt".to_string(),
            size_bytes: 500,
        },
    ];
    sort_files(&mut files, SortBy::Size, SortOrder::Desc);
    assert_eq!(files[0].size_bytes, 500);
}

#[test]
fn test_artifact_detection() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let nm = dir.path().join("node_modules");
    fs::create_dir(&nm)?;
    let pkg = nm.join("index.js");
    File::create(&pkg)?.write_all(b"module.exports = {};")?;

    let target = dir.path().join("target");
    fs::create_dir(&target)?;
    let bin = target.join("disklens");
    File::create(&bin)?.write_all(b"binary data")?;

    let unknown = dir.path().join("unknown_dir");
    fs::create_dir(&unknown)?;

    let detector = ArtifactDetector::new();
    let detected = detector.detect(dir.path(), &[nm, target, unknown]);

    assert_eq!(detected.len(), 2);
    assert!(detected.iter().any(|a| a.name == "node_modules"));
    assert!(detected.iter().any(|a| a.name == "target"));

    Ok(())
}

#[test]
fn test_duplicate_detection() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let f1_path = dir.path().join("file1.txt");
    let f2_path = dir.path().join("file2_copy.txt");
    let f3_path = dir.path().join("unique.txt");

    File::create(&f1_path)?.write_all(b"identical content across files")?;
    File::create(&f2_path)?.write_all(b"identical content across files")?;
    File::create(&f3_path)?.write_all(b"unique content here")?;

    let files = vec![
        FileInfo {
            path: f1_path.display().to_string(),
            size_bytes: 30,
        },
        FileInfo {
            path: f2_path.display().to_string(),
            size_bytes: 30,
        },
        FileInfo {
            path: f3_path.display().to_string(),
            size_bytes: 19,
        },
    ];

    let analyzer = DuplicateAnalyzer::new(1);
    let analysis = analyzer.analyze(dir.path(), &files)?;

    assert_eq!(analysis.groups.len(), 1);
    assert_eq!(analysis.total_duplicate_files, 2);
    assert_eq!(analysis.reclaimable_bytes, 30);

    Ok(())
}

#[test]
fn test_blake3_hashing_and_edge_cases() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let f_path = dir.path().join("hash_test.txt");
    File::create(&f_path)?.write_all(b"BLAKE3 test vector content")?;

    let hash = hash_file(&f_path, 1024)?;
    assert!(!hash.is_empty());

    let missing_path = dir.path().join("non_existent.txt");
    let fallback = hash_file_graceful(&missing_path);
    assert!(fallback.is_empty());

    Ok(())
}

#[test]
fn test_insights_engine() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let nm = dir.path().join("node_modules");
    fs::create_dir(&nm)?;
    let pkg = nm.join("index.js");
    File::create(&pkg)?.write_all(b"package code")?;

    let config = ScannerConfig {
        root: dir.path().to_path_buf(),
        max_depth: 0,
        excludes: vec![],
    };

    let scanner = ScanEngine::new(config)?;
    let scan_result = scanner.scan()?;

    let detector = ArtifactDetector::new();
    let artifacts = detector.detect(dir.path(), &[nm]);

    let analyzer = DuplicateAnalyzer::new(1);
    let duplicates = analyzer.analyze(dir.path(), &scan_result.largest_files)?;

    let engine = InsightsEngine::new(1);
    let report = engine.generate(&scan_result, &artifacts, &duplicates.groups);

    assert_eq!(report.schema_version, "0.2.0");
    assert!(!report.insights.is_empty());
    assert_eq!(
        report.summary.total_logical_bytes,
        scan_result.total_size_bytes
    );

    // Verify JSON serialization
    let json = serde_json::to_string_pretty(&report)?;
    assert!(!json.is_empty());

    Ok(())
}

#[test]
fn test_disappearing_and_empty_artifacts() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let empty_art = dir.path().join("target");
    fs::create_dir(&empty_art)?;

    let detector = ArtifactDetector::new();
    let detected = detector.detect(dir.path(), std::slice::from_ref(&empty_art));
    assert_eq!(detected.len(), 1);
    assert_eq!(detected[0].size_bytes, 0);

    let analyzer = DuplicateAnalyzer::new(1);
    let files = vec![FileInfo {
        path: dir.path().join("missing.txt").display().to_string(),
        size_bytes: 10,
    }];
    let analysis = analyzer.analyze(dir.path(), &files)?;
    assert_eq!(analysis.groups.len(), 0);

    Ok(())
}

#[test]
fn test_hard_links_and_mutations() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let f1 = dir.path().join("original.txt");
    File::create(&f1)?.write_all(b"hard link test content")?;

    let f2 = dir.path().join("hardlink.txt");
    // Attempt hard link; if unsupported on OS, fallback to copy for test portability
    if let Err(_) = fs::hard_link(&f1, &f2) {
        fs::copy(&f1, &f2)?;
    }

    let files = vec![
        FileInfo {
            path: f1.display().to_string(),
            size_bytes: 22,
        },
        FileInfo {
            path: f2.display().to_string(),
            size_bytes: 22,
        },
    ];

    let analyzer = DuplicateAnalyzer::new(1);
    let analysis = analyzer.analyze(dir.path(), &files)?;
    // Even if hard-linked or copied, content hash is identical
    assert_eq!(analysis.groups.len(), 1);

    Ok(())
}

#[test]
fn test_cli_integration_commands() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let nm = dir.path().join("node_modules");
    fs::create_dir(&nm)?;
    File::create(nm.join("pkg.js"))?.write_all(b"console.log('hi');")?;

    let f1 = dir.path().join("dup1.txt");
    let f2 = dir.path().join("dup2.txt");
    File::create(&f1)?.write_all(b"identical duplicate content here")?;
    File::create(&f2)?.write_all(b"identical duplicate content here")?;

    let mut cmd = Command::cargo_bin("disklens")?;
    cmd.arg("analyze")
        .arg(dir.path())
        .arg("--format")
        .arg("json");
    let assert = cmd.assert();
    assert.success();

    let mut cmd_art = Command::cargo_bin("disklens")?;
    cmd_art.arg("artifacts").arg(dir.path());
    cmd_art.assert().success();

    let mut cmd_dup = Command::cargo_bin("disklens")?;
    cmd_dup.arg("duplicates").arg(dir.path());
    cmd_dup.assert().success();

    let mut cmd_ins = Command::cargo_bin("disklens")?;
    cmd_ins.arg("insights").arg(dir.path());
    cmd_ins.assert().success();

    Ok(())
}
