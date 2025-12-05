# Schemas Package

Test data schemas and payload generators for the encoding benchmark suite.

## Overview

This package provides structured test data representing realistic STF (State Transition Function) requests at different payload sizes to evaluate encoding performance across various scenarios.

## Payload Types

### SmallRequest (~200-500 bytes)
- Basic transaction data: ID, type, sender, receiver, amount, nonce, gas limit
- Represents simple transfers and calls

### MediumRequest (~2-4 KB)  
- Extends SmallRequest with nested data structures
- Contains vectors of metadata, parameters, and signature data
- Simulates complex contract interactions

### LargeRequest (~20-100 KB)
- Comprehensive transaction with extensive nested structures
- Includes transaction history, state updates, and large data blobs
- Models complex multi-step operations

## Usage

```rust
use schemas::{Generator, PayloadGenerator};

// Generate single payloads
let small = Generator::generate_small_payload();
let medium = Generator::generate_medium_payload(); 
let large = Generator::generate_large_payload();

// Generate batches for benchmarking
let batch = Generator::generate_batch(1000, Generator::generate_small_payload);
```

## Features

- Randomized payload generation built from shared helper routines for consistent structure
- Varied field distributions to exercise nested and flat data shapes
- Support for Serde and Borsh serialization traits
- Unit tests covering the generators and batch creation

### Numeric ranges

- Some fields (e.g., monetary `amount`) are generated within ranges that remain compatible with JSON-based codecs used in the suite (notably the query-string codec which flattens via JSON). This avoids lossy conversions of very large integers during comparison benchmarks.
