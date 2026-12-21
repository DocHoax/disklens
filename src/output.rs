use crate::formatter::format_bytes;
use crate::models::{OutputFormat, ScanResult, SortBy, SortOrder};
use crate::sorter::{sort_dirs, sort_files};
use comfy_table::{ContentArrangement, Table};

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
