#!/bin/bash

# Load testing script for encoding benchmark executor
# Tests different codecs and payload sizes with bombardier

set -e

EXECUTOR_PORT=${EXECUTOR_PORT:-8080}
EXECUTOR_HOST=${EXECUTOR_HOST:-127.0.0.1}
REQUESTS=${REQUESTS:-10000}
CONCURRENCY=${CONCURRENCY:-64}
DURATION=${DURATION:-30s}

echo "=== Encoding Benchmark Load Test ==="
echo "Target: http://${EXECUTOR_HOST}:${EXECUTOR_PORT}"
echo "Requests: ${REQUESTS}"
echo "Concurrency: ${CONCURRENCY}"
echo "Duration: ${DURATION}"
echo

# Check if bombardier is available
if ! command -v bombardier &> /dev/null; then
    echo "Error: bombardier not found. Install with:"
    echo "  go install github.com/codesenberg/bombardier@latest"
    echo "  # or"
    echo "  brew install bombardier"
    exit 1
fi

# Function to run bombardier test
run_test() {
    local codec=$1
    local payload_size=$2

    echo "--- Testing ${codec} codec with ${payload_size} payload ---"

    # Determine payload file and content type per codec
    local ext
    local content_type
    case "${codec}" in
        json)
            ext="json"; content_type="application/json";;
        simd-json)
            ext="json"; content_type="application/json";;
        borsh)
            ext="borsh"; content_type="application/octet-stream";;
        query-string)
            ext="query"; content_type="application/x-www-form-urlencoded";;
        *)
            echo "Unknown codec: ${codec}"; return 1;;
    esac

    local payload_file="examples/${payload_size}.${ext}"

    if [[ ! -f "${payload_file}" ]]; then
        echo "Payload ${payload_file} not found. Generate with: ./scripts/generate-payloads.sh"
        return 1
    fi

    # Start executor with specified codec
    echo "Starting executor with ${codec} codec..."
    cargo run --bin executor -- --codec "${codec}" --port "${EXECUTOR_PORT}" &
    EXECUTOR_PID=$!

    # Wait for server to start
    sleep 2

    # Health check
    if ! curl -s "http://${EXECUTOR_HOST}:${EXECUTOR_PORT}/apply/small" -X POST -d '{}' > /dev/null 2>&1; then
        echo "Warning: Server might not be ready, continuing anyway..."
    fi

    # Run load test
    bombardier \
        -c "${CONCURRENCY}" \
        -n "${REQUESTS}" \
        -m POST \
        -H "Content-Type: ${content_type}" \
        -f "${payload_file}" \
        "http://${EXECUTOR_HOST}:${EXECUTOR_PORT}/apply/${payload_size}" \
        --print=result

    # Stop executor
    kill $EXECUTOR_PID 2>/dev/null || true
    wait $EXECUTOR_PID 2>/dev/null || true

    echo
    sleep 1
}

# Create test results directory
mkdir -p results
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
RESULTS_DIR="results/load_test_${TIMESTAMP}"
mkdir -p "${RESULTS_DIR}"

echo "Results will be saved to: ${RESULTS_DIR}"
echo

# Test matrix: codec x payload_size
CODECS=("json" "simd-json" "borsh")
PAYLOAD_SIZES=("small" "medium" "large")

for codec in "${CODECS[@]}"; do
    for size in "${PAYLOAD_SIZES[@]}"; do
        result_file="${RESULTS_DIR}/${codec}_${size}.txt"

        echo "Running test: ${codec} + ${size}"
        run_test "$codec" "$size" | tee "$result_file"

        # Brief pause between tests
        sleep 2
    done
done

echo "=== Load Test Complete ==="
echo "Results saved in: ${RESULTS_DIR}"
echo
echo "Summary files:"
ls -la "${RESULTS_DIR}/"

# Generate summary report
echo "=== Quick Summary ===" > "${RESULTS_DIR}/summary.txt"
for file in "${RESULTS_DIR}"/*.txt; do
    if [[ -f "$file" && "$(basename "$file")" != "summary.txt" ]]; then
        echo "$(basename "$file" .txt):" >> "${RESULTS_DIR}/summary.txt"
        grep -E "(Reqs/sec|Latency|Statistics)" "$file" >> "${RESULTS_DIR}/summary.txt" || true
        echo >> "${RESULTS_DIR}/summary.txt"
    fi
done

echo "Summary report: ${RESULTS_DIR}/summary.txt"