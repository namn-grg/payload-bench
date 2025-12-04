# Microbench Package

Criterion-based microbenchmarks for codec performance evaluation.

## Overview

This package provides comprehensive microbenchmarks measuring serialization and deserialization performance across different codecs and payload sizes.

## Benchmarks

### Serialization Benchmarks
- `serialize_small` - Small payload encoding performance
- `serialize_medium` - Medium payload encoding performance  
- `serialize_large` - Large payload encoding performance

### Deserialization Benchmarks
- `deserialize_small` - Small payload decoding performance
- `deserialize_medium` - Medium payload decoding performance
- `deserialize_large` - Large payload decoding performance

### Payload Size Analysis
- `payload_sizes` - Compares encoded byte sizes across codecs

## Running Benchmarks

```bash
# Run all microbenchmarks
just microbench
# or
cargo bench --package microbench

# Run specific benchmark group
cargo bench serialize_small

# Run from workspace root
cargo bench

# View detailed HTML reports (generated automatically)
open target/criterion/report/index.html
```

### Common warnings

- "Gnuplot not found, using plotters backend": benign; plots still render.
- "Unable to complete N samples in 5.0s": slow benchmarks (e.g., query-string on medium/large) exceed default measurement time. Criterion extends timing automatically. To speed up runs you can:
  - Reduce sample size for those groups (e.g., `group.sample_size(10)`), or
  - Increase measurement time/window in code.

## Metrics

Each benchmark measures:
- **Throughput**: Operations per second
- **Latency**: Time per operation (ns/op)
- **Memory**: Allocation patterns (with appropriate profiling)
- **Size**: Encoded payload sizes in bytes

## Configuration

- **Small/Medium**: 1000 operations per benchmark
- **Large**: 100 operations per benchmark (reduced due to payload size)
- **Sample size**: 10 for large payloads to reduce measurement time
- **Batch processing**: Operations batched to minimize measurement overhead

## Codec Coverage

All benchmarks test these codecs:
- **JSON** (serde_json) - Standard JSON serialization
- **SIMD-JSON** - SIMD-accelerated JSON parsing 
- **Borsh** - Binary serialization format
- **Query-string** - URL-encoded key-value pairs

## Results Interpretation

- **Throughput**: Higher is better (more operations/second)
- **Latency**: Lower is better (nanoseconds per operation)  
- **Payload size**: Smaller is better (fewer bytes on wire)
- **Query-string typically shows**: Lowest throughput, highest latency, largest payload size

## Best Practices

- Run benchmarks on a quiet system with stable CPU frequency
- Use `RUSTFLAGS="-C target-cpu=native"` for optimized builds
- Multiple runs recommended for consistent results
- Consider thermal throttling on sustained benchmark runs