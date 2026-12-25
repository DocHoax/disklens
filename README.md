# DiskLens v0.2.1

A lightweight, fast, developer-focused storage intelligence and disk usage analyzer written in Rust.

---

## The Problem

Modern development environments accumulate massive hidden storage overheads: forgotten `node_modules`, compiled target directories, virtual environments, large build outputs, and duplicate downloads across projects. Standard disk usage utilities (like `du` or GUI storage visualizers) show *where* space is used, but lack semantic understanding of development workspaces, exact content deduplication, and actionable prioritization.

**DiskLens** bridges this gap by combining high-performance traversal, smart development artifact detection, exact file deduplication via streaming BLAKE3 hashing, and prioritized storage intelligence into a single blazingly fast CLI tool.

---

## Core Capabilities

- **Recursive Disk Usage Analysis**: Fast directory traversal with flexible sorting (`size`, `name`, `path`), top-file/top-directory limits, and depth bounds.
- **Development Artifact Detection**: Automatically recognizes and measures build artifacts and package caches (`node_modules`, `target`, `.venv`, `dist`, `build`, etc.).
- **Exact Duplicate Detection (BLAKE3)**: Identifies identical files using high-speed streaming BLAKE3 hashing grouped by file size, estimating reclaimable storage safely.
- **Prioritized Storage Insights**: Generates evidence-based recommendations, confidence scores, and investigation suggestions.
- **Table & Machine-Readable JSON Output**: Supports rich formatted terminal tables as well as structured JSON output for CI pipelines and automation scripts (`jq`).
- **Strictly Non-Destructive**: DiskLens is purely analytical. It never deletes files or modifies disk state automatically.

---

## Supported Platforms

- **Linux** (x86_64, ARM64)
- **macOS** (Intel, Apple Silicon M1/M2/M3/M4)
- **Windows** (x86_64)

---

## Installation Quick Start

### Method A: Install via Cargo
```bash
cargo install --git https://github.com/DocHoax/disklens.git --tag v0.2.0
```

### Method B: Prebuilt Binaries
Download prebuilt binaries and SHA-256 checksums for your operating system and CPU architecture from the [Releases Page](https://github.com/DocHoax/disklens/releases).

For detailed installation instructions, verification steps, and troubleshooting, see [docs/INSTALLATION.md](docs/INSTALLATION.md).

---

## Quick-Start Examples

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

4. **Find exact duplicate files (min size 1 MB)**:
   ```bash
   disklens duplicates ~/Downloads --min-size 1048576
   ```

5. **Generate prioritized storage insights**:
   ```bash
   disklens insights ~/Projects
   ```

For comprehensive usage documentation, command options, workflows, and `jq` scripting examples, see [docs/USAGE.md](docs/USAGE.md).

---

## Safety Guarantees & Accounting Limitations

- **Non-Destructive**: DiskLens never deletes files or modifies system state. All reports are for informational review.
- **Logical vs Physical Storage**: DiskLens reports logical file sizes (`metadata.len()`) rather than physical disk block allocation.
- **Duplicate & Hard-Link Handling**:
  - *Unix*: Uses device ID and inode identity to correctly identify hard-linked files and avoid inflating reclaimable space estimates.
  - *Windows*: Relies on content-based BLAKE3 grouping without native Windows inode tracking (hard links on Windows may be treated as independent files).
- **Overlapping Metrics**: Artifact storage and duplicate savings figures may overlap and must not be added together as independent net savings.

---

## Documentation & Resources

- [Installation Guide](docs/INSTALLATION.md)
- [Usage Guide](docs/USAGE.md)
- [Practical Examples](examples/)

---

## Contributing & License

- **Contributing**: Please read [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines on local building, testing, code formatting, and CI verification.
- **License**: Distributed under the [MIT License](LICENSE).
