use crate::artifacts::detector::ArtifactDetector;
use crate::duplicates::analyzer::DuplicateAnalyzer;
use crate::error::DiskLensError;
use crate::formatter::format_bytes;
use crate::insights::InsightsEngine;
use crate::models::{OutputFormat, ScanResult, SortBy, SortOrder};
use crate::scanner::{ScanEngine, ScannerConfig};
use crate::sorter::{sort_dirs, sort_files};
use comfy_table::{ContentArrangement, Table};
use std::path::PathBuf;

pub fn render_output(
    result: &ScanResult,
    format: OutputFormat,
    top_files_limit: usize,
    top_dirs_limit: usize,
    sort_by: SortBy,
    order: SortOrder,
) -> Result<(), crate::error::DiskLensError> {
    match format {
        OutputFormat::Json => {
            let mut res = result.clone();
            sort_files(&mut res.largest_files, sort_by, order);
            sort_dirs(&mut res.largest_directories, sort_by, order);
            if res.largest_files.len() > top_files_limit {
                res.largest_files.truncate(top_files_limit);
            }
            if res.largest_directories.len() > top_dirs_limit {
                res.largest_directories.truncate(top_dirs_limit);
            }
            let json_str = serde_json::to_string_pretty(&res)?;
            println!("{}", json_str);
        }
        OutputFormat::Table => {
            let mut files = result.largest_files.clone();
            let mut dirs = result.largest_directories.clone();

            sort_files(&mut files, sort_by, order);
            sort_dirs(&mut dirs, sort_by, order);

            if files.len() > top_files_limit {
                files.truncate(top_files_limit);
            }
            if dirs.len() > top_dirs_limit {
                dirs.truncate(top_dirs_limit);
            }

            println!("\n=== DiskLens Scan Summary ===");
            println!("Root Path:         {}", result.root);
            println!(
                "Total Size:        {} ({} bytes)",
                format_bytes(result.total_size_bytes),
                result.total_size_bytes
            );
            println!("Total Files:       {}", result.total_files);
            println!("Total Directories: {}", result.total_directories);
            println!("Skipped Entries:   {}\n", result.skipped_entries);

            if !dirs.is_empty() {
                let mut table = Table::new();
                table.set_content_arrangement(ContentArrangement::Dynamic);
                table.set_header(vec!["Top Directories", "Size"]);
                for d in &dirs {
                    table.add_row(vec![d.path.clone(), format_bytes(d.size_bytes)]);
                }
                println!("Largest Directories:");
                println!("{table}\n");
            }

            if !files.is_empty() {
                let mut table = Table::new();
                table.set_content_arrangement(ContentArrangement::Dynamic);
                table.set_header(vec!["Top Files", "Size"]);
                for f in &files {
                    table.add_row(vec![f.path.clone(), format_bytes(f.size_bytes)]);
                }
                println!("Largest Files:");
                println!("{table}\n");
            }
        }
    }
    Ok(())
}

pub fn run_analyze(
    path: PathBuf,
    excludes: Vec<String>,
    format: OutputFormat,
) -> Result<(), DiskLensError> {
    let config = ScannerConfig {
        root: path,
        max_depth: 0,
        excludes,
    };
    let engine = ScanEngine::new(config)?;
    let scan_result = engine.scan()?;

    let detector = ArtifactDetector::new();
    let dirs: Vec<PathBuf> = scan_result
        .largest_directories
        .iter()
        .map(|d| PathBuf::from(&d.path))
        .collect();
    let artifacts = detector.detect(PathBuf::from(&scan_result.root).as_path(), &dirs);

    let analyzer = DuplicateAnalyzer::new(1);
    let duplicates = analyzer.analyze(
        PathBuf::from(&scan_result.root).as_path(),
        &scan_result.largest_files,
    )?;

    let insights_engine = InsightsEngine::new(1);
    let report = insights_engine.generate(&scan_result, &artifacts, &duplicates.groups);

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        OutputFormat::Table => {
            println!("\n=== DiskLens Storage Intelligence Analysis ===");
            println!("Root Path:                   {}", report.summary.root);
            println!(
                "Total Logical Size:          {} ({} bytes)",
                format_bytes(report.summary.total_logical_bytes),
                report.summary.total_logical_bytes
            );
            println!(
                "Artifact Logical Size:       {} ({} bytes)",
                format_bytes(report.summary.artifact_logical_bytes),
                report.summary.artifact_logical_bytes
            );
            println!(
                "Duplicate Logical Size:      {} ({} bytes)",
                format_bytes(report.summary.duplicate_logical_bytes),
                report.summary.duplicate_logical_bytes
            );
            println!(
                "Estimated Reclaimable Dups:  {} ({} bytes)",
                format_bytes(report.summary.estimated_reclaimable_duplicate_bytes),
                report.summary.estimated_reclaimable_duplicate_bytes
            );
            println!(
                "Net Unique Logical Size:     {} ({} bytes)\n",
                format_bytes(report.summary.net_unique_logical_bytes),
                report.summary.net_unique_logical_bytes
            );

            println!("Detected Artifact Directories: {}", report.artifacts.len());
            println!("Duplicate Content Groups:      {}", report.duplicates.len());
            println!("Generated Insights:            {}\n", report.insights.len());

            if !report.insights.is_empty() {
                let mut table = Table::new();
                table.set_content_arrangement(ContentArrangement::Dynamic);
                table.set_header(vec!["ID", "Severity", "Confidence", "Title"]);
                for ins in &report.insights {
                    table.add_row(vec![
                        ins.id.clone(),
                        format!("{:?}", ins.severity),
                        format!("{:?}", ins.confidence),
                        ins.title.clone(),
                    ]);
                }
                println!("Prioritized Findings:");
                println!("{table}\n");
            }
        }
    }
    Ok(())
}

pub fn run_artifacts(
    path: PathBuf,
    excludes: Vec<String>,
    format: OutputFormat,
) -> Result<(), DiskLensError> {
    let config = ScannerConfig {
        root: path,
        max_depth: 0,
        excludes,
    };
    let engine = ScanEngine::new(config)?;
    let scan_result = engine.scan()?;

    let detector = ArtifactDetector::new();
    let dirs: Vec<PathBuf> = scan_result
        .largest_directories
        .iter()
        .map(|d| PathBuf::from(&d.path))
        .collect();
    let artifacts = detector.detect(PathBuf::from(&scan_result.root).as_path(), &dirs);

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&artifacts)?);
        }
        OutputFormat::Table => {
            println!("\n=== DiskLens Artifact Analysis ===");
            if artifacts.is_empty() {
                println!("No recognized development artifacts detected.\n");
            } else {
                let mut table = Table::new();
                table.set_content_arrangement(ContentArrangement::Dynamic);
                table.set_header(vec!["Name", "Category", "Size", "Path"]);
                for art in &artifacts {
                    table.add_row(vec![
                        art.name.clone(),
                        format!("{:?}", art.category),
                        format_bytes(art.size_bytes),
                        art.path.clone(),
                    ]);
                }
                println!("{table}\n");
            }
        }
    }
    Ok(())
}

pub fn run_duplicates(
    path: PathBuf,
    min_size: u64,
    excludes: Vec<String>,
    format: OutputFormat,
) -> Result<(), DiskLensError> {
    let config = ScannerConfig {
        root: path,
        max_depth: 0,
        excludes,
    };
    let engine = ScanEngine::new(config)?;
    let scan_result = engine.scan()?;

    let analyzer = DuplicateAnalyzer::new(min_size);
    let analysis = analyzer.analyze(
        PathBuf::from(&scan_result.root).as_path(),
        &scan_result.largest_files,
    )?;

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&analysis)?);
        }
        OutputFormat::Table => {
            println!("\n=== DiskLens Duplicate Analysis ===");
            println!(
                "Total Duplicate Files:     {}",
                analysis.total_duplicate_files
            );
            println!(
                "Estimated Reclaimable:     {} ({} bytes)\n",
                format_bytes(analysis.reclaimable_bytes),
                analysis.reclaimable_bytes
            );

            if analysis.groups.is_empty() {
                println!("No duplicate files found matching criteria.\n");
            } else {
                let mut table = Table::new();
                table.set_content_arrangement(ContentArrangement::Dynamic);
                table.set_header(vec!["File Size", "Reclaimable", "Copies", "Sample Path"]);
                for g in &analysis.groups {
                    let file_size = if !g.files.is_empty() {
                        g.size_bytes / (g.files.len() as u64)
                    } else {
                        0
                    };
                    table.add_row(vec![
                        format_bytes(file_size),
                        format_bytes(g.reclaimable_size),
                        g.files.len().to_string(),
                        g.files.first().cloned().unwrap_or_default(),
                    ]);
                }
                println!("{table}\n");
            }
        }
    }
    Ok(())
}

pub fn run_insights(
    path: PathBuf,
    excludes: Vec<String>,
    format: OutputFormat,
) -> Result<(), DiskLensError> {
    let config = ScannerConfig {
        root: path,
        max_depth: 0,
        excludes,
    };
    let engine = ScanEngine::new(config)?;
    let scan_result = engine.scan()?;

    let detector = ArtifactDetector::new();
    let dirs: Vec<PathBuf> = scan_result
        .largest_directories
        .iter()
        .map(|d| PathBuf::from(&d.path))
        .collect();
    let artifacts = detector.detect(PathBuf::from(&scan_result.root).as_path(), &dirs);

    let analyzer = DuplicateAnalyzer::new(1);
    let duplicates = analyzer.analyze(
        PathBuf::from(&scan_result.root).as_path(),
        &scan_result.largest_files,
    )?;

    let insights_engine = InsightsEngine::new(1);
    let report = insights_engine.generate(&scan_result, &artifacts, &duplicates.groups);

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&report.insights)?);
        }
        OutputFormat::Table => {
            println!("\n=== DiskLens Storage Insights ===");
            if report.insights.is_empty() {
                println!("No storage insights generated.\n");
            } else {
                let mut table = Table::new();
                table.set_content_arrangement(ContentArrangement::Dynamic);
                table.set_header(vec!["ID", "Severity", "Confidence", "Title", "Suggestion"]);
                for ins in &report.insights {
                    table.add_row(vec![
                        ins.id.clone(),
                        format!("{:?}", ins.severity),
                        format!("{:?}", ins.confidence),
                        ins.title.clone(),
                        ins.suggested_investigation.clone(),
                    ]);
                }
                println!("{table}\n");
            }
        }
    }
    Ok(())
}
