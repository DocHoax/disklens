use clap::{Args, Parser, Subcommand, ValueEnum};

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
}

#[derive(Args, Debug)]
pub struct ScanArgs {
    /// Path to scan
    pub path: std::path::PathBuf,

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
