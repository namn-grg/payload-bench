# Executor

HTTP server harness for integration testing and end-to-end performance evaluation of different encodings.

## Overview

The executor simulates an STF (State Transition Function) pipeline to measure how parsing and small/medium CPU work impact overall request latency across codecs.

Pipeline:
1. Read request body
2. Decode with selected codec
3. Run STF-like workload (light/moderate)
4. Return JSON with per-request metrics

## Build and Run

```bash
# Start with defaults (JSON codec, light workload, port 8080)
cargo run --bin executor

# Select codec/workload/port
cargo run --bin executor -- --codec json --workload light --port 8080
cargo run --bin executor -- --codec borsh --workload moderate --port 8081
cargo run --bin executor -- --codec simd-json
cargo run --bin executor -- --codec query-string

# Help
cargo run --bin executor -- --help
```

## CLI

- --codec, -c: json | simd-json | borsh | query-string (default: json)
- --workload, -w: light | moderate (default: light)
- --port, -p: u16 (default: 8080)

## Endpoints

- POST /apply/small  – expects `SmallRequest`
- POST /apply/medium – expects `MediumRequest`
- POST /apply/large  – expects `LargeRequest`

Response (200 OK):
```json
{
  "success": true,
  "result": "...string summarizing STF result...",
  "metrics": {
    "parse_time_us": 123,
    "stf_time_us": 456,
    "total_time_us": 579
  }
}
```

Headers include `x-processing-time-ms` and `x-processing-time-us` for end-to-end server handling.

Error cases:
- 400 Bad Request on decode errors (invalid body for chosen codec)
- 405 Method Not Allowed for non-POST
- 404 Not Found for unknown paths

## Request formats by codec

The body must match the selected codec.

### JSON / SIMD-JSON
- Content-Type: application/json
- Body: JSON for the target schema

Example (`SmallRequest`):
```json
{
  "id": 1,
  "request_type": "Transfer",
  "sender": "0x0000000000000000000000000000000000000000",
  "receiver": null,
  "amount": 1000,
  "nonce": 42,
  "gas_limit": 21000
}
```

```bash
curl -sS -X POST http://127.0.0.1:8080/apply/small \
  -H 'Content-Type: application/json' \
  -d @small.json
```

### Borsh
- Content-Type: application/octet-stream
- Body: Borsh-encoded bytes for the target schema
- Tip: Use the `codecs` crate or a small helper to serialize structs to Borsh bytes for testing.

### Query-string
- Content-Type: application/x-www-form-urlencoded
- Body: URL-encoded key=value pairs; nested structures use dot notation and array indices like `parent.child`, `items[0]`

Example (`SmallRequest`):
```
id=1&request_type=Transfer&sender=0x0000...&receiver=&amount=1000&nonce=42&gas_limit=21000
```

```bash
curl -sS -X POST 'http://127.0.0.1:8080/apply/small' \
  -H 'Content-Type: application/x-www-form-urlencoded' \
  --data-urlencode 'id=1' \
  --data-urlencode 'request_type=Transfer' \
  --data-urlencode 'sender=0x0000000000000000000000000000000000000000' \
  --data-urlencode 'receiver=' \
  --data-urlencode 'amount=1000' \
  --data-urlencode 'nonce=42' \
  --data-urlencode 'gas_limit=21000'
```

Notes:
- Query-string is for compatibility experiments; it is much slower and larger than JSON/Borsh, especially for medium/large payloads.
- Very large integers cannot be faithfully represented via JSON-based paths used by the Query-string codec; the suite caps certain fields for comparability.

## Load testing examples

Using `bombardier` with a JSON small payload:
```bash
bombardier -c 64 -n 200000 -m POST \
  -H 'Content-Type: application/json' \
  -f small.json \
  http://127.0.0.1:8080/apply/small
```

Using `wrk`:
```bash
wrk -t4 -c128 -d60s -s post.lua http://127.0.0.1:8080/apply/small
```

Where `post.lua` sets method, headers, and reads body from a file:
```lua
wrk.method = 'POST'
wrk.headers['Content-Type'] = 'application/json'
local f = io.open('small.json', 'r')
wrk.body = f:read('*a')
f:close()
```

## Observability

- Logs print server address, selected codec/workload, and available endpoints at startup.
- Each response includes timing headers and a JSON body with parse/STF timings to attribute time spent.

## Compatibility

- Schemas are shared via the `schemas` crate; ensure client payloads match `SmallRequest`, `MediumRequest`, or `LargeRequest` when choosing endpoints.
- Codecs come from the `codecs` crate; JSON and SIMD-JSON accept the same JSON inputs; SIMD-JSON only affects parsing performance.