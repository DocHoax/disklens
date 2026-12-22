use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "disklens")]
#[command(author, version, about = "A lightweight, fast, developer-friendly command-line disk usage analyzer in Rust", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Scan a directory for disk usage
    Scan(ScanArgs),
    /// Perform comprehensive storage analysis (scan + artifacts + duplicates + insights)
    Analyze(CommonArgs),
    /// Detect and list recognized development artifact directories
    Artifacts(CommonArgs),
    /// Find exact duplicate files using streaming BLAKE3 hashing
    Duplicates(DuplicatesArgs),
    /// Generate prioritized storage intelligence findings and recommendations
    Insights(CommonArgs),
}

#[derive(Args, Debug)]
pub struct ScanArgs {
    /// Path to scan
    pub path: PathBuf,

    /// Number of top files to display
    #[arg(short, long, default_value_t = 10)]
    pub top: usize,

    /// Number of top directories to display
    #[arg(short = 'd', long, default_value_t = 10)]
    pub top_dirs: usize,

    /// Maximum depth for directory traversal (0 for unlimited)
    #[arg(long, default_value_t = 0)]
    pub depth: usize,

    /// Exclude files/directories matching glob patterns
    #[arg(short, long)]
    pub exclude: Vec<String>,

    /// Output format (table or json)
    #[arg(short, long, value_enum, default_value_t = CliOutputFormat::Table)]
    pub format: CliOutputFormat,

    /// Sort by field
    #[arg(short, long, value_enum, default_value_t = CliSortBy::Size)]
    pub sort: CliSortBy,

    /// Sort order
    #[arg(short = 'o', long, value_enum, default_value_t = CliSortOrder::Desc)]
    pub order: CliSortOrder,
}

#[derive(Args, Debug)]
pub struct CommonArgs {
    /// Path to analyze
    pub path: PathBuf,

    /// Exclude files/directories matching glob patterns
    #[arg(short, long)]
    pub exclude: Vec<String>,

    /// Output format (table or json)
    #[arg(short, long, value_enum, default_value_t = CliOutputFormat::Table)]
    pub format: CliOutputFormat,
}

#[derive(Args, Debug)]
pub struct DuplicatesArgs {
    /// Path to analyze
    pub path: PathBuf,

    /// Minimum file size in bytes to consider for duplication
    #[arg(short, long, default_value_t = 1)]
    pub min_size: u64,

    /// Exclude files/directories matching glob patterns
    #[arg(short, long)]
    pub exclude: Vec<String>,

    /// Output format (table or json)
    #[arg(short, long, value_enum, default_value_t = CliOutputFormat::Table)]
    pub format: CliOutputFormat,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
pub enum CliOutputFormat {
    Table,
    Json,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
pub enum CliSortBy {
    Size,
    Name,
    Path,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
pub enum CliSortOrder {
    Asc,
    Desc,
}
