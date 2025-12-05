# Encoding Benchmark Suite

A benchmarking suite to compare encoding choices (Borsh, JSON, SIMD-JSON, Query-string) and their impact on parse time and end-to-end request handling for STF-style workloads.

## What's Included

- **Schemas**: Structured payload definitions plus randomized generators for small/medium/large requests
- **Codecs**: Encoding/decoding implementations for JSON, SIMD-JSON, Borsh, and query-string
- **Microbench**: Criterion benchmarks for serialize/deserialize throughput and payload size stats
- **Executor**: Hyper-based HTTP server to measure parsing vs. STF cost under different codecs
- **Scripts**: Helpers to run the full benchmark suite, load tests, and payload generation

## Prerequisites

- Rust 1.70+ with `cargo`
- `just` task runner
- Optional for load tests: `bombardier` (default in scripts) or `wrk`

## Quick Start

```bash
# Install just if needed (macOS): brew install just

# Run the full suite (microbench + reports)
just benchmark

# Common tasks
just microbench            # Criterion microbenchmarks
just test                  # All unit tests
just lint                  # fmt + clippy
just generate-payloads     # Writes examples/*.json|query|borsh

# Run the executor locally
just run-executor json light 8080
# Then hit an endpoint
just test-endpoint small
```

## Repository Layout

- `schemas/` – request types and payload generators
- `codecs/` – codec traits and implementations
- `microbench/` – Criterion benches (see `cargo bench --package microbench`)
- `executor/` – HTTP server for integration-style latency testing
- `examples/` – generated sample payloads
- `scripts/` – `benchmark-runner.sh`, `generate-payloads.sh`, `load-test.sh` (bombardier-based)

## Benchmark Phases

1) **Microbenchmarks**: Serialize/deserialize throughput across payload sizes (Criterion HTML in `target/criterion` or copied to `results/`).  
2) **Integration**: Run the executor and measure parsing vs. STF work under different codecs.  
3) **Load Tests**: Optional bombardier runs via `scripts/load-test.sh` (default matrix: json, simd-json, borsh; query-string omitted by default due to slowness).

## Payload Sizes

- **Small**: ~200–500 bytes
- **Medium**: ~2–4 KB
- **Large**: ~20–100 KB

## Notes

- Query-string is for readability/compatibility, not speed; expect it to be far slower on medium/large payloads.
- Numeric fields stay within JSON-safe ranges to keep codecs comparable.
- Typical Criterion warnings are safe to ignore (e.g., missing gnuplot; extended timing on slow benches).
