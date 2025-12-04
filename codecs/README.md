# Codecs Package

Encoding and decoding implementations for the benchmark suite.

## Overview

This package provides a unified trait interface for different serialization formats, enabling consistent benchmarking across encoding choices.

## Supported Codecs

### BorshCodec
- Binary serialization using the Borsh format
- Optimized for speed and deterministic output
- Requires types to implement `BorshSerialize` and `BorshDeserialize`

### JsonCodec  
- Standard JSON serialization using `serde_json`
- Human-readable format with broad ecosystem support
- Good balance of performance and debuggability

### SimdJsonCodec
- SIMD-accelerated JSON parsing for deserialization
- Uses `serde_json` for encoding, `simd-json` for decoding
- Improved performance on large JSON payloads

### QueryStringCodec
- URL-encoded key-value pairs with stable ordering
- Flattens nested structures using dot notation and array indices
- Human-readable and cacheable format

#### Limitations and performance

- Best suited for simple key-value forms; nested data is flattened, which inflates size and cost.
- Significantly slower than JSON/Borsh for medium/large payloads; intended for compatibility experiments, not high-performance paths.
- Uses a JSON Value flattening step; very large integers (e.g., full-range `u128`) cannot be faithfully represented as JSON numbers. Upstream generators cap certain fields to a JSON-safe range for comparability.

## Usage

```rust
use codecs::{Codec, BorshCodec, JsonCodec, QueryStringCodec};

let codec = JsonCodec;
let data = MyStruct { id: 123, name: "test".to_string() };

// Encode
let bytes = codec.encode(&data)?;

// Decode  
let decoded: MyStruct = codec.decode(&bytes)?;
```

## Error Handling

All codecs return `Result<T, CodecError>` with detailed error information for serialization, deserialization, and format validation failures.