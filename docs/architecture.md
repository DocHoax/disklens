# Architecture Overview

DiskLens is built with a modular, clean, and decoupled Rust architecture to ensure high performance, testability, and maintainability.

## Module Responsibilities

- **`main.rs`**: Application entry point, CLI parsing via `clap`, error handling, and orchestration.
- **`cli.rs`**: Defines command-line arguments, options, subcommands, and enums (`Scan`, `OutputFormat`, `SortBy`, `SortOrder`).
- **`lib.rs`**: Library crate root exposing public modules.
- **`error.rs`**: Centralized application errors using `thiserror`.
- **`models.rs`**: Shared data structures (`ScanResult`, `FileInfo`, `DirInfo`, etc.).
- **`scanner.rs`**: High-performance recursive directory traversal using `walkdir` and `globset` for exclusions and depth limits.
- **`aggregator.rs` / `sorter.rs`**: Sorter and ranking logic for files and directories.
- **`formatter.rs`**: Human-readable size formatting via `humansize`.
- **`output.rs`**: Terminal table rendering (`comfy-table`) and structured JSON export (`serde_json`).
