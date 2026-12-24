#!/usr/bin/env bash
# ==============================================================================
# DiskLens Practical Example: Automated Storage Audit Script
# ==============================================================================
# Description: Scans a target directory, generates summary metrics, detects
#              development artifacts, and outputs a structured report.
# Usage: ./examples/storage_audit.sh [target_path]
# Environment: DISKLENS_CMD can be set to override binary (default: disklens)
# ==============================================================================

set -euo pipefail

DISKLENS_CMD="${DISKLENS_CMD:-disklens}"

# Check for required commands
for cmd in jq; do
    if ! command -v "$cmd" &> /dev/null; then
        echo "Error: Required command '$cmd' is not installed or not in PATH." >&2
        exit 1
    fi
done

TARGET_PATH="${1:-.}"

if [ ! -d "$TARGET_PATH" ]; then
    echo "Error: Path '$TARGET_PATH' is not a valid directory." >&2
    exit 1
fi

echo "=============================================================================="
echo "DiskLens Storage Audit Report for: $(realpath "$TARGET_PATH")"
echo "Generated at: $(date -u +"%Y-%m-%d %H:%M:%S UTC")"
echo "=============================================================================="

echo ""
echo "[1/3] Running Comprehensive Storage Analysis..."
$DISKLENS_CMD analyze "$TARGET_PATH" --format table

echo ""
echo "[2/3] Detecting Development Artifacts..."
$DISKLENS_CMD artifacts "$TARGET_PATH" --format table

echo ""
echo "[3/3] Extracting Top 5 Largest Files (JSON summary via jq)..."
$DISKLENS_CMD scan "$TARGET_PATH" --top 5 --format json | jq -r '
  "Root: \(.root)",
  "Total Files: \(.total_files)",
  "Total Size: \((.total_size_bytes / 1048576 * 100 | round / 100)) MB",
  "",
  "Top 5 Largest Files:",
  (.largest_files[0:5][] | "  - \(.path) (\((.size_bytes / 1048576 * 100 | round / 100)) MB)")
'

echo ""
echo "=============================================================================="
echo "Audit complete. No files were modified (DiskLens is strictly non-destructive)."
echo "=============================================================================="
