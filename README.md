# DiskLens

**Understand your storage. Find what matters.**

[![CI](https://github.com/DocHoax/disklens/actions/workflows/ci.yml/badge.svg)](https://github.com/DocHoax/disklens/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/DocHoax/disklens?style=flat-square)](https://github.com/DocHoax/disklens/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://github.com/DocHoax/disklens/blob/main/LICENSE)
[![Rust](https://img.shields.io/badge/rust-2024--edition-orange.svg)](https://www.rust-lang.org/)

DiskLens is a lightning-fast, developer-focused storage intelligence and disk usage analyzer written in Rust.

---

## The Problem

Modern development environments accumulate massive hidden storage overheads: forgotten `node_modules` directories, heavy build artifact folders (`target`, `dist`, `build`), virtual environments (`.venv`, `__pycache__`), and redundant file copies across projects.

Traditional disk usage utilities (like `du` or GUI storage visualizers) show *where* space is consumed, but lack semantic understanding of development workspaces, exact content deduplication, and actionable prioritization.

**DiskLens** bridges this gap by combining high-performance directory traversal, smart development artifact detection, exact file deduplication via streaming BLAKE3 hashing, and prioritized storage intelligence into a single blazingly fast CLI tool.

---

## Core Capabilities

### 1. Recursive Disk Usage Analysis
High-speed filesystem traversal that aggregates directory sizes, identifies largest files and directories, and supports flexible sorting (`size`, `name`, `path`), depth bounding, and custom glob-pattern exclusions.

### 2. Development Artifact Detection
Automatically recognizes and measures common development-generated directories and package caches, including:
- `node_modules`
- `target`
- `.next`
- `.nuxt`
- `.turbo`
- `.cache`
- `coverage`
- `dist`
- `build`
- `.venv`
- `__pycache__`
- `.pytest_cache`

### 3. Exact Duplicate Detection (BLAKE3)
Identifies identical files using high-speed streaming BLAKE3 hashing grouped by file size, safely estimating potential reclaimable storage without false positives.

### 4. Prioritized Storage Insights
Generates evidence-based storage intelligence findings with severity levels, confidence scores, and suggested investigation steps to help prioritize cleanup efforts.

### 5. Structured Table & JSON Output
Provides beautifully formatted terminal tables (via `comfy-table`) as well as rich structured JSON output for CI pipelines, logging, and automation scripts (`jq`).

---

## Installation

DiskLens can be installed either by compiling from source via Cargo or by downloading prebuilt binary releases.

### Method A: Install via Cargo
```bash
cargo install --git https://github.com/DocHoax/disklens.git --tag v0.2.0
```

### Method B: Prebuilt Binaries
Download prebuilt binaries and SHA-256 checksums for Linux, macOS, and Windows from the [GitHub Releases Page](https://github.com/DocHoax/disklens/releases).

For detailed platform instructions, verification steps, and troubleshooting, see [docs/INSTALLATION.md](docs/INSTALLATION.md).

---

## Quick Start

1. **Scan a directory for largest files and directories**:
   ```bash
   disklens scan ~/Projects --top 10 --top-dirs 10
   ```

2. **Run a comprehensive storage intelligence analysis**:
   ```bash
   disklens analyze ~/Projects
   ```

3. **Detect bulky build artifacts and package directories**:
   ```bash
   disklens artifacts ~/Projects
   ```

4. **Find exact duplicate files (min size 1 MB / 1,048,576 bytes)**:
   ```bash
   disklens duplicates ~/Downloads --min-size 1048576
   ```

5. **Generate prioritized storage insights**:
   ```bash
   disklens insights ~/Projects
   ```

For complete command options, advanced flags, and `jq` integration examples, see [docs/USAGE.md](docs/USAGE.md).

---

## Safety Guarantees & Technical Limitations

- **Strictly Non-Destructive**: DiskLens is purely analytical. It never automatically deletes files, modifies system state, or alters disk contents.
- **Logical vs Physical Storage**: DiskLens reports logical file sizes (`metadata.len()`) rather than physical disk block allocation.
- **Hard-Link Handling**:
  - *Unix (Linux/macOS)*: Uses device ID and inode identity to correctly identify hard-linked files and prevent inflating reclaimable space estimates.
  - *Windows*: Relies on content-based BLAKE3 grouping without native Windows inode tracking (hard links on Windows may be treated as independent files).
- **Overlapping Metrics**: Artifact storage and duplicate savings figures may overlap and must not be added together as independent net savings.
- **Duplicate Savings Estimates**: Reclaimable duplicate space figures represent theoretical maximum savings (retaining one copy per duplicate group) and are estimates rather than guaranteed physical recovery figures.

---

## Documentation & Resources

- [Installation Guide](docs/INSTALLATION.md)
- [Usage Guide](docs/USAGE.md)
- [Practical Examples](examples/)
- [Contributing Guide](CONTRIBUTING.md)

---

## Contributing & License

- **Contributing**: Contributions, bug reports, and documentation improvements are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines on local building, testing, and CI validation.
- **License**: Distributed under the [MIT License](LICENSE).

---
© Muhammad Olawale Adam
