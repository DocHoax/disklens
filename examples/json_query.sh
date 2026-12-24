#!/usr/bin/env bash
# ==============================================================================
# DiskLens Practical Example: JSON Automation & jq Query Script
# ==============================================================================
# Description: Demonstrates how to pipe DiskLens JSON output into jq for
#              custom filtering, size formatting, and automated metrics collection.
# Usage: ./examples/json_query.sh [target_path]
# Environment: DISKLENS_CMD can be set to override binary (default: disklens)
# ==============================================================================

set -euo pipefail

DISKLENS_CMD="${DISKLENS_CMD:-disklens}"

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
echo "DiskLens JSON & jq Automation Query"
echo "Target: $(realpath "$TARGET_PATH")"
echo "=============================================================================="

echo ""
echo "-> Querying scan summary JSON..."
$DISKLENS_CMD scan "$TARGET_PATH" --format json | jq '{
    scanned_root: .root,
    total_files: .total_files,
    total_directories: .total_directories,
    skipped_entries: .skipped_entries,
    total_size_bytes: .total_size_bytes,
    total_size_megabytes: (.total_size_bytes / 1048576 * 100 | round / 100)
}'

echo ""
echo "-> Querying duplicate files analysis JSON (min size 1KB)..."
$DISKLENS_CMD duplicates "$TARGET_PATH" --min-size 1024 --format json | jq '{
    total_duplicate_files: .total_duplicate_files,
    reclaimable_bytes: .reclaimable_bytes,
    reclaimable_megabytes: (.reclaimable_bytes / 1048576 * 100 | round / 100),
    duplicate_groups_count: (.groups | length)
}'

echo ""
echo "=============================================================================="
