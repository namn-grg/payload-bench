#!/usr/bin/env just --justfile

# Show available commands
default:
    just --list

# Run formatter and linter
lint:
    @just fmt clippy-fix

clippy:
    cargo clippy --workspace --lib --examples --tests --benches --all-features --locked

clippy-fix:
    cargo clippy --workspace --lib --examples --tests --benches --all-features --locked --fix --allow-dirty --allow-staged

fmt:
    cargo +nightly fmt --all

# Run all tests
test:
    cargo test --workspace

# Run microbenchmarks only
microbench:
    cargo bench --package microbench

# Run comprehensive benchmark suite
benchmark:
    ./scripts/benchmark-runner.sh

# Generate sample payloads
generate-payloads:
    ./scripts/generate-payloads.sh

# Run load tests (requires bombardier)
load-test:
    ./scripts/load-test.sh

# Start executor with configurable settings
run-executor codec="json" workload="light" port="8080":
    cargo run --bin executor -- --codec {{codec}} --workload {{workload}} --port {{port}}

# Quick test with curl (requires executor running)
test-endpoint endpoint="small":
    curl -v -X POST http://127.0.0.1:8080/apply/{{endpoint}} \
        -H 'Content-Type: application/json' \
        -d @examples/{{endpoint}}.json

# Build all packages
build:
    cargo build --workspace

# Clean all build artifacts
clean:
    cargo clean
    rm -rf results/
    rm -rf target/criterion/

# Show help with examples
help:
    @echo "Encoding Benchmark Suite"
    @echo ""
    @echo "Available commands:"
    @echo "  lint              - Format and lint code"
    @echo "  test              - Run all tests"
    @echo "  microbench        - Run Criterion microbenchmarks"
    @echo "  benchmark         - Run comprehensive benchmark suite"
    @echo "  load-test         - Run integration load tests"
    @echo "  generate-payloads - Generate sample payload files"
    @echo "  run-executor      - Start HTTP executor server"
    @echo "  test-endpoint     - Test executor endpoint with curl"
    @echo "  build             - Build all packages"
    @echo "  clean             - Clean build artifacts and results"
    @echo "  help              - Show this help"
    @echo ""
    @echo "Examples:"
    @echo "  just microbench"
    @echo "  just run-executor borsh moderate 8081"
    @echo "  just test-endpoint medium"