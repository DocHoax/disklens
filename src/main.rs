use clap::Parser;
use disklens::cli::{Cli, CliOutputFormat, CliSortBy, CliSortOrder, Commands};
use disklens::models::{OutputFormat, SortBy, SortOrder};
use disklens::output::render_output;
use disklens::scanner::{ScanEngine, ScannerConfig};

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
    }

    Ok(())
}
