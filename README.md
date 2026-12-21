# DiskLens

DiskLens is a lightweight, fast, developer-friendly command-line disk usage analyzer written in Rust.

## Problem Being Solved
Quickly understanding where disk space is being consumed across nested directories without wading through verbose or slow traditional tools. DiskLens provides instant visibility into storage hogs with customizable depth, exclusions, and structured output.

## Features
- **Recursive Directory Traversal**: Scans directories efficiently using `walkdir`.
- **Exclusion Patterns**: Glob-based filtering to ignore `node_modules`, `.git`, or build artifacts.
- **Depth Limiting**: Restrict scan depth for high-level summaries.
- **Top Files & Directories Ranking**: Identifies largest files and directories accurately.
- **Flexible Formats**: Polished terminal tables (`comfy-table`) and structured JSON output.
- **Robust Error Handling**: Skips inaccessible files gracefully without crashing the scan.

## Installation
Ensure you have Rust (stable) installed, then build from source:
```bash
cargo build --release
```

## Usage Examples
```bash
# Scan a directory with default settings
disklens scan ~/Downloads

# Show top 20 files and 15 directories
disklens scan ~/Projects --top 20 --top-dirs 15

# Exclude node_modules and target directories
disklens scan ~/Projects --exclude node_modules --exclude target

# Output JSON for automation or scripting
disklens scan ~/Downloads --format json
```

## JSON Output Schema
```json
{
  "root": "/home/user/Downloads",
  "total_size_bytes": 104857600,
  "total_files": 150,
  "total_directories": 25,
  "skipped_entries": 0,
  "largest_files": [
    {
      "path": "/home/user/Downloads/file.iso",
      "size_bytes": 104857600
    }
  ],
  "largest_directories": [
    {
      "path": "/home/user/Downloads",
      "size_bytes": 104857600
    }
  ]
}
```

## Architecture Overview
See [Architecture Documentation](docs/architecture.md) for details on modular separation of concerns.

## Testing Instructions
```bash
cargo test
```

## License
MIT License. See [LICENSE](LICENSE).
