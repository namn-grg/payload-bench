#!/bin/bash

# Generate sample payloads for different codecs and sizes
# Useful for testing and load generation

set -e

OUTPUT_DIR="examples"
mkdir -p "${OUTPUT_DIR}"

echo "=== Generating sample payloads ==="

echo "Building and running payload generator (Cargo example)..."
cargo run -p schemas --example generate --quiet -- "${OUTPUT_DIR}"

echo "Sample payloads generated in ${OUTPUT_DIR}/"
ls -la "${OUTPUT_DIR}/"

echo
echo "File sizes:"
for file in "${OUTPUT_DIR}"/*; do
    if [[ -f "$file" ]]; then
        size=$(wc -c < "$file")
        echo "$(basename "$file"): ${size} bytes"
    fi
done