# Encoding Benchmark Suite

A comprehensive benchmarking suite for comparing encoding choices (Borsh vs JSON vs Query-string) and their impact on performance for STF (State Transition Function) execution.

## Overview

This project benchmarks how encoding choice affects parse time, overall request latency, and CPU/memory usage to determine if human-readable formats are acceptable for production use.

## Project Structure

- **schemas/** - Test data schemas and payload generators
- **codecs/** - Encoding/decoding implementations 
- **microbench/** - Criterion microbenchmarks for codec performance
- **executor/** - HTTP server harness for integration testing
- **scripts/** - Load testing and automation scripts
- **examples/** - Sample payloads for testing

## Quick Start

```bash
# Run complete benchmark suite
just benchmark

# Individual components
just microbench           # Criterion microbenchmarks only
just load-test            # Integration load tests (requires bombardier)
just test                 # Run all unit tests
just lint                 # Format and lint code

# Start HTTP executor for testing
just run-executor json light 8080

# Test executor endpoints
just test-endpoint small
```

## Dependencies

**Required:**
- Rust 1.70+ with `cargo` and `rustc`
- `just` task runner

**Optional (for integration tests):**
- `bombardier` - HTTP load testing tool
- `wrk` - Alternative HTTP benchmarking tool

## Hypotheses

- H1: Borsh deserialization is ≥2× faster than JSON; query-string sits between SIMD-JSON and serde_json
- H2: For fast/light STF execution, parsing cost is significant; for heavy STF, encoding choice matters less
- H3: Larger payloads amplify performance differences

## Payload Sizes

- **Small**: ~200-500 bytes (IDs, enums, numbers)
- **Medium**: ~2-4 KB (nested structs, vectors with 10-50 items)
- **Large**: ~20-100 KB (arrays of nested structs, strings/blobs)

## Codecs Tested

- **Borsh**: Binary serialization format
- **JSON**: Standard JSON with serde_json
- **SIMD-JSON**: SIMD-accelerated JSON parsing
- **Query-string**: URL-encoded key-value pairs with stable ordering

## Benchmark Phases

The complete benchmark suite runs in multiple phases:

### Phase 1: Microbenchmarks
- Isolated codec performance testing with Criterion
- Measures serialize/deserialize operations per second
- Compares throughput across payload sizes
- Generates detailed HTML reports

### Phase 2: Integration Testing  
- End-to-end HTTP request processing
- Measures parsing time vs STF execution time
- Tests under concurrent load with bombardier/wrk
- Evaluates real-world performance impact

### Phase 3: Load Testing
- Concurrent request handling evaluation
- Latency distribution analysis (P50/P95/P99)
- Throughput measurement under sustained load
- Resource utilization monitoring

## Results and Analysis

Benchmark results are saved in `results/` with:
- Detailed Criterion HTML reports
- Load test summaries and latencies
- System configuration info
- Automated analysis scripts

## Notes and Caveats

- Query-string codec is for readability/compatibility, not performance. It's orders of magnitude slower than JSON/Borsh for medium/large payloads
- Numeric fields are capped to JSON-safe ranges for cross-codec compatibility
- Benchmark warnings are typically harmless:
  - "Gnuplot not found" - plots still generate with plotters backend
  - "Unable to complete N samples" - slow benchmarks get extended timing automatically