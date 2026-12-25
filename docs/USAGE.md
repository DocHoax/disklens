# DiskLens Usage Guide

DiskLens is a fast, developer-friendly command-line storage intelligence tool designed to help developers audit disk space, identify bulky development artifacts, locate exact file duplicates, and prioritize storage cleanup safely.

---

## Command Overview

DiskLens provides five primary subcommands:

1. **`scan`**: Recursively scan a directory, compute file and directory sizes, and list top-consuming files and directories.
2. **`analyze`**: Perform a comprehensive storage intelligence analysis combining scan totals, development artifacts, duplicate files, and prioritized findings.
3. **`artifacts`**: Detect and list recognized development artifact directories (e.g., `node_modules`, `target`, `.venv`, `dist`, `build`).
4. **`duplicates`**: Find exact duplicate files using streaming BLAKE3 hashing grouped by file size, estimating reclaimable storage.
5. **`insights`**: Generate prioritized, evidence-based storage intelligence findings and recommendations.

Global options:
- `-h`, `--help`: Print help information.
- `-V`, `--version`: Print version information.

---

## 1. Scan (`scan`)

The `scan` command recursively traverses a directory tree, computes logical file sizes, aggregates directory totals, and lists the largest files and directories.

### Usage
```bash
disklens scan [OPTIONS] <PATH>
```

### Options
- `-t`, `--top <TOP>`: Number of top files to display (default: `10`).
- `-d`, `--top-dirs <TOP_DIRS>`: Number of top directories to display (default: `10`).
- `--depth <DEPTH>`: Maximum depth for directory traversal (`0` for unlimited depth) (default: `0`).
- `-e`, `--exclude <EXCLUDE>`: Exclude files or directories matching glob patterns (can be specified multiple times).
- `-f`, `--format <FORMAT>`: Output format (`table` or `json`) (default: `table`).
- `-s`, `--sort <SORT>`: Sort files by field (`size`, `name`, `path`) (default: `size`).
- `-o`, `--order <ORDER>`: Sort order (`asc` or `desc`) (default: `desc`).

### Examples
- **Basic scan with custom top limits**:
  ```bash
  disklens scan ~/Projects --top 15 --top-dirs 10
  ```
- **Limit traversal depth to 2 levels**:
  ```bash
  disklens scan ~/Projects --depth 2
  ```
- **Exclude build directories and tests**:
  ```bash
  disklens scan ~/Projects --exclude node_modules --exclude target --exclude .git
  ```
- **Output scan results as machine-readable JSON**:
  ```bash
  disklens scan ~/Downloads --format json
  ```

---

## 2. Analyze (`analyze`)

The `analyze` command runs a comprehensive storage inspection across a target path, integrating filesystem scanning, development artifact detection, exact duplicate analysis, and intelligent insights into a unified report.

### Usage
```bash
disklens analyze [OPTIONS] <PATH>
```

### Options
- `-e`, `--exclude <EXCLUDE>`: Exclude files or directories matching glob patterns.
- `-f`, `--format <FORMAT>`: Output format (`table` or `json`) (default: `table`).

### Examples
- **Run full storage analysis in formatted table view**:
  ```bash
  disklens analyze ~/Projects
  ```
- **Export comprehensive analysis as JSON for automation**:
  ```bash
  disklens analyze ~/Projects --format json
  ```

---

## 3. Artifacts (`artifacts`)

The `artifacts` command scans a directory tree for recognized build outputs, package caches, and virtual environments (such as `node_modules`, `target`, `.venv`, `dist`, `build`, `__pycache__`) and calculates their logical storage footprint.

### Usage
```bash
disklens artifacts [OPTIONS] <PATH>
```

### Options
- `-e`, `--exclude <EXCLUDE>`: Exclude paths matching glob patterns.
- `-f`, `--format <FORMAT>`: Output format (`table` or `json`) (default: `table`).

### Example
```bash
disklens artifacts ~/Projects --format table
```

---

## 4. Duplicates (`duplicates`)

The `duplicates` command identifies exact duplicate files across a directory using high-performance streaming BLAKE3 hashing. Files are first grouped by size to avoid unnecessary hashing of unique file sizes, then verified via content hashes.

### Usage
```bash
disklens duplicates [OPTIONS] <PATH>
```

### Options
- `-m`, `--min-size <MIN_SIZE>`: Minimum file size in **bytes** to consider for duplication (default: `1`).
  > **Important**: `--min-size` expects exact bytes (e.g., `1048576` for 1 MB). Do not use human-readable size suffixes like `1MB`.
- `-e`, `--exclude <EXCLUDE>`: Exclude paths matching glob patterns.
- `-f`, `--format <FORMAT>`: Output format (`table` or `json`) (default: `table`).

### Example
Find duplicates larger than 100 KB (102,400 bytes):
```bash
disklens duplicates ~/Downloads --min-size 102400
```

---

## 5. Insights (`insights`)

The `insights` command analyzes scan results, artifacts, and duplicates to generate prioritized, evidence-based recommendations with severity levels, confidence scores, and non-destructive investigation suggestions.

### Usage
```bash
disklens insights [OPTIONS] <PATH>
```

### Options
- `-e`, `--exclude <EXCLUDE>`: Exclude paths matching glob patterns.
- `-f`, `--format <FORMAT>`: Output format (`table` or `json`) (default: `table`).

### Example
```bash
disklens insights ~/Projects
```

---

## Developer Workflows & Scripting

### 1. Auditing Large Projects Directory
```bash
disklens scan ~/Projects --top 20 --top-dirs 20 --exclude node_modules --exclude target
```

### 2. Finding Oversized Build Artifacts
```bash
disklens artifacts ~/Projects --format table
```

### 3. Locating Duplicate Archives / Installers
```bash
disklens duplicates ~/Downloads --min-size 5242880 --format table
```

### 4. Machine-Readable JSON Output & `jq` Integration
All DiskLens commands support `--format json`, producing structured JSON suitable for CI scripts, logging, or automation.

**Example: Extracting total files and logical size using `jq`**:
```bash
disklens scan ~/Projects --format json | jq '{root: .root, total_files: .total_files, total_size_mb: (.total_size_bytes / 1048576 | round)}'
```

**Example: Listing the top 5 largest files with paths and sizes**:
```bash
disklens scan ~/Projects --format json | jq '.largest_files[0:5] | .[] | {path: .path, size_mb: (.size_bytes / 1048576 * 100 | round / 100)}'
```

---

## Important Storage Limitations & Safety Model

1. **Logical vs Physical Storage**:
   DiskLens reports logical file sizes (`metadata.len()`) rather than physical disk block allocation (cluster/block size utilization). Logical size represents the actual byte length of the file data.
2. **Duplicate Reclaimable Space Estimates**:
   Reclaimable duplicate space represents theoretical maximum savings (retaining one copy per duplicate group). These figures are estimates, not guaranteed physical savings.
3. **Hard-Link Handling**:
   - **Unix (Linux/macOS)**: Uses device ID and inode identity to recognize hard links, preventing multiple paths referencing the same physical inode from inflating reclaimable storage estimates.
   - **Windows**: Relies on content-based BLAKE3 grouping without native Windows file identity tracking. Hard-linked paths on Windows may be treated as independent files, potentially overestimating duplicate savings.
4. **Overlapping Metrics**:
   Artifact sizes and duplicate savings figures may overlap (e.g., duplicate files residing inside a `node_modules` build artifact). They must not be added together as independent net savings.
5. **Non-Destructive Philosophy**:
   DiskLens is strictly analytical. **It never deletes files or directories automatically.** All findings, artifacts, and duplicate reports are provided for human review and decision-making.
