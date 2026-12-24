mod artifacts;
mod cli;
mod duplicates;
mod error;
mod formatter;
mod insights;
mod models;
mod output;
mod scanner;
mod sorter;

use clap::Parser;
use cli::{Cli, CliOutputFormat, CliSortBy, CliSortOrder, Commands};
use models::{OutputFormat, SortBy, SortOrder};
use output::{render_output, run_analyze, run_artifacts, run_duplicates, run_insights};
use scanner::{ScanEngine, ScannerConfig};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scan(args) => {
            let format = match args.format {
                CliOutputFormat::Table => OutputFormat::Table,
                CliOutputFormat::Json => OutputFormat::Json,
            };

            let sort_by = match args.sort {
                CliSortBy::Size => SortBy::Size,
                CliSortBy::Name => SortBy::Name,
                CliSortBy::Path => SortBy::Path,
            };

            let order = match args.order {
                CliSortOrder::Asc => SortOrder::Asc,
                CliSortOrder::Desc => SortOrder::Desc,
            };

            let config = ScannerConfig {
                root: args.path,
                max_depth: args.depth,
                excludes: args.exclude,
            };

            let engine = ScanEngine::new(config)?;
            let result = engine.scan()?;

            render_output(&result, format, args.top, args.top_dirs, sort_by, order)?;
        }
        Commands::Analyze(args) => {
            let format = match args.format {
                CliOutputFormat::Table => OutputFormat::Table,
                CliOutputFormat::Json => OutputFormat::Json,
            };
            run_analyze(args.path, args.exclude, format)?;
        }
        Commands::Artifacts(args) => {
            let format = match args.format {
                CliOutputFormat::Table => OutputFormat::Table,
                CliOutputFormat::Json => OutputFormat::Json,
            };
            run_artifacts(args.path, args.exclude, format)?;
        }
        Commands::Duplicates(args) => {
            let format = match args.format {
                CliOutputFormat::Table => OutputFormat::Table,
                CliOutputFormat::Json => OutputFormat::Json,
            };
            run_duplicates(args.path, args.min_size, args.exclude, format)?;
        }
        Commands::Insights(args) => {
            let format = match args.format {
                CliOutputFormat::Table => OutputFormat::Table,
                CliOutputFormat::Json => OutputFormat::Json,
            };
            run_insights(args.path, args.exclude, format)?;
        }
    }

    Ok(())
}
