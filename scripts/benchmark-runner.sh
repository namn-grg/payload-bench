#!/bin/bash

# Comprehensive benchmark runner for encoding benchmark suite
# Runs both microbenchmarks and integration tests

set -e

TIMESTAMP=$(date +%Y%m%d_%H%M%S)
RESULTS_DIR="results/benchmark_${TIMESTAMP}"

echo "=== Encoding Benchmark Suite Runner ==="
echo "Timestamp: ${TIMESTAMP}"
echo "Results directory: ${RESULTS_DIR}"
echo

# Create results directory
mkdir -p "${RESULTS_DIR}"

# Function to log with timestamp
log() {
    echo "[$(date '+%Y-%m-%d %H:%M:%S')] $1" | tee -a "${RESULTS_DIR}/benchmark.log"
}

log "Starting comprehensive benchmark suite"

# Phase 1: Microbenchmarks
log "Phase 1: Running Criterion microbenchmarks"
echo "Running codec performance microbenchmarks..."

cargo bench --package microbench 2>&1 | tee "${RESULTS_DIR}/microbench.log"

# Copy criterion reports if they exist
if [[ -d "target/criterion" ]]; then
    log "Copying Criterion reports"
    cp -r target/criterion "${RESULTS_DIR}/criterion_reports"
fi

log "Microbenchmarks completed"

# Phase 2: Payload size analysis
log "Phase 2: Analyzing payload sizes"
echo "Generating payload size comparison..."

cat > "${RESULTS_DIR}/payload_analysis.py" << 'EOF'
import json
import subprocess
import sys

def get_payload_sizes():
    """Generate and measure payload sizes for different codecs"""
    
    # Run the microbench to get size output
    try:
        result = subprocess.run(['cargo', 'bench', '--package', 'microbench', 'payload_sizes'], 
                              capture_output=True, text=True, cwd='.')
        
        # Extract size information from output
        lines = result.stdout.split('\n')
        sizes = {}
        
        for line in lines:
            if 'JSON=' in line and 'Borsh=' in line:
                parts = line.split(':')
                if len(parts) >= 2:
                    size_name = parts[0].strip()
                    size_data = parts[1].strip()
                    sizes[size_name] = size_data
        
        return sizes
    except Exception as e:
        print(f"Error getting payload sizes: {e}")
        return {}

if __name__ == "__main__":
    sizes = get_payload_sizes()
    with open('payload_sizes.json', 'w') as f:
        json.dump(sizes, f, indent=2)
    
    print("Payload size analysis:")
    for name, data in sizes.items():
        print(f"{name}: {data}")
EOF

python3 "${RESULTS_DIR}/payload_analysis.py" 2>&1 | tee "${RESULTS_DIR}/payload_sizes.log"

# Phase 3: Integration benchmarks (if bombardier is available)
log "Phase 3: Integration benchmarks"

if command -v bombardier &> /dev/null; then
    log "Running integration load tests with bombardier"
    # Run a subset of load tests
    REQUESTS=1000 CONCURRENCY=32 ./scripts/load-test.sh 2>&1 | tee "${RESULTS_DIR}/integration.log"
else
    log "Bombardier not found, skipping integration tests"
    echo "To run integration tests, install bombardier:"
    echo "  go install github.com/codesenberg/bombardier@latest"
fi

# Phase 4: System information
log "Phase 4: Collecting system information"

OS_NAME=$(uname -s)

if [ "$OS_NAME" = "Darwin" ]; then
	# macOS: gather CPU and Memory info via sysctl/top
	CPU_INFO=$(
		{
			sysctl -n machdep.cpu.brand_string 2>/dev/null || true
			printf "Physical cores: "
			sysctl -n hw.physicalcpu 2>/dev/null || true
			printf "\nLogical cores: "
			sysctl -n hw.logicalcpu 2>/dev/null || true
			CPU_FREQ_HZ=$(sysctl -n hw.cpufrequency_max 2>/dev/null || true)
			if [ -z "$CPU_FREQ_HZ" ] || [ "$CPU_FREQ_HZ" = "0" ]; then
				CPU_FREQ_HZ=$(sysctl -n hw.cpufrequency 2>/dev/null || true)
			fi
			if [ -n "$CPU_FREQ_HZ" ] && [ "$CPU_FREQ_HZ" -gt 0 ] 2>/dev/null; then
				awk -v f="$CPU_FREQ_HZ" 'BEGIN{ printf "Frequency: %.2f GHz\n", f/1000000000 }'
			fi
		} | sed '/^$/d'
	)

	MEM_INFO=$(
		{
			sysctl -n hw.memsize 2>/dev/null | awk '{ printf "Total memory: %.2f GB\n", $1/1073741824 }' || true
			top -l 1 -s 0 | grep PhysMem 2>/dev/null || true
		} | sed '/^$/d'
	)
elif [ "$OS_NAME" = "Linux" ]; then
	# Linux: use procfs and free
	CPU_INFO="$(cat /proc/cpuinfo 2>/dev/null | grep -E "(model name|cpu cores|processor)" | head -10)"
	MEM_INFO="$(free -h 2>/dev/null)"
else
	# Fallbacks for other Unix-like systems
	CPU_INFO="$(lscpu 2>/dev/null || sysctl -a 2>/dev/null | grep -Ei "brand|cpu" | head -5 || echo "")"
	MEM_INFO="$(vm_stat 2>/dev/null || echo "")"
fi

cat > "${RESULTS_DIR}/system_info.txt" << EOF
=== System Information ===
Date: $(date)
Host: $(hostname)
OS: $(uname -a)
Rust: $(rustc --version)
Cargo: $(cargo --version)

=== CPU Information ===
${CPU_INFO:-CPU info not available}

=== Memory Information ===
${MEM_INFO:-Memory info not available}

=== Disk Space ===
$(df -h . 2>/dev/null || echo "Disk info not available")

=== Environment ===
RUSTFLAGS: ${RUSTFLAGS:-"(not set)"}
TARGET_CPU: ${TARGET_CPU:-"(not set)"}
EOF

# Phase 5: Generate summary report
log "Phase 5: Generating summary report"

cat > "${RESULTS_DIR}/README.md" << EOF
# Encoding Benchmark Results

Generated: $(date)
Duration: Started at ${TIMESTAMP}

## Overview

This directory contains comprehensive benchmark results for the encoding benchmark suite, comparing performance of different serialization formats (JSON, SIMD-JSON, Borsh, Query-string) across various payload sizes.

## Files

- \`benchmark.log\` - Complete benchmark execution log
- \`microbench.log\` - Criterion microbenchmark results
- \`payload_sizes.log\` - Payload size analysis
- \`integration.log\` - Integration test results (if bombardier available)
- \`system_info.txt\` - System configuration and environment
- \`criterion_reports/\` - Detailed Criterion HTML reports (if available)

## Quick Analysis

### Microbenchmarks
See \`criterion_reports/\` for detailed performance charts and statistics.

### Payload Sizes
Check \`payload_sizes.log\` for size comparison across codecs.

### Integration Tests
Load test results in \`integration.log\` show end-to-end performance under concurrent load.

## Reproducing Results

To reproduce these benchmarks:

\`\`\`bash
# Run microbenchmarks only
cargo bench --package microbench

# Run full benchmark suite
./scripts/benchmark-runner.sh

# Run integration tests only
./scripts/load-test.sh
\`\`\`

## System Configuration

See \`system_info.txt\` for complete system details.
EOF

log "Benchmark suite completed successfully"
echo
echo "=== Benchmark Results Summary ==="
echo "Results directory: ${RESULTS_DIR}"
echo "Duration: $(date)"
echo
echo "Files generated:"
ls -la "${RESULTS_DIR}/"
echo
echo "View detailed results:"
echo "  cat ${RESULTS_DIR}/README.md"
echo "  cat ${RESULTS_DIR}/benchmark.log"

if [[ -d "${RESULTS_DIR}/criterion_reports" ]]; then
    echo "  open ${RESULTS_DIR}/criterion_reports/report/index.html"
fi