use codecs::{BorshCodec, BorshCodecTrait, Codec, JsonCodec, QueryStringCodec, SimdJsonCodec};
use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput};
use schemas::{Generator, LargeRequest, MediumRequest, PayloadGenerator, SmallRequest};

const BATCH_SIZE: usize = 1000;

fn bench_serialize_small(c: &mut Criterion) {
    let data = Generator::generate_batch(BATCH_SIZE, Generator::generate_small_payload);

    let mut group = c.benchmark_group("serialize_small");
    group.throughput(Throughput::Elements(BATCH_SIZE as u64));

    group.bench_function("json", |b| {
        let codec = JsonCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.bench_function("simd_json", |b| {
        let codec = SimdJsonCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.bench_function("borsh", |b| {
        let codec = BorshCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.bench_function("query_string", |b| {
        let codec = QueryStringCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.finish();
}

fn bench_deserialize_small(c: &mut Criterion) {
    let data = Generator::generate_batch(BATCH_SIZE, Generator::generate_small_payload);

    let json_codec = JsonCodec;
    let simd_json_codec = SimdJsonCodec;
    let borsh_codec = BorshCodec;
    let query_string_codec = QueryStringCodec;

    let json_encoded =
        data.iter().map(|item| json_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();
    let simd_json_encoded =
        data.iter().map(|item| simd_json_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();
    let borsh_encoded =
        data.iter().map(|item| borsh_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();
    let query_string_encoded =
        data.iter().map(|item| query_string_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();

    let mut group = c.benchmark_group("deserialize_small");
    group.throughput(Throughput::Elements(BATCH_SIZE as u64));

    group.bench_function("json", |b| {
        b.iter(|| {
            for bytes in &json_encoded {
                let _: SmallRequest = black_box(json_codec.decode(bytes).unwrap());
            }
        })
    });

    group.bench_function("simd_json", |b| {
        b.iter(|| {
            for bytes in &simd_json_encoded {
                let _: SmallRequest = black_box(simd_json_codec.decode(bytes).unwrap());
            }
        })
    });

    group.bench_function("borsh", |b| {
        b.iter(|| {
            for bytes in &borsh_encoded {
                let _: SmallRequest = black_box(borsh_codec.decode(bytes).unwrap());
            }
        })
    });

    group.bench_function("query_string", |b| {
        b.iter(|| {
            for bytes in &query_string_encoded {
                let _: SmallRequest = black_box(query_string_codec.decode(bytes).unwrap());
            }
        })
    });

    group.finish();
}

fn bench_serialize_medium(c: &mut Criterion) {
    let data = Generator::generate_batch(BATCH_SIZE, Generator::generate_medium_payload);

    let mut group = c.benchmark_group("serialize_medium");
    group.throughput(Throughput::Elements(BATCH_SIZE as u64));

    group.bench_function("json", |b| {
        let codec = JsonCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.bench_function("simd_json", |b| {
        let codec = SimdJsonCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.bench_function("borsh", |b| {
        let codec = BorshCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.bench_function("query_string", |b| {
        let codec = QueryStringCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.finish();
}

fn bench_deserialize_medium(c: &mut Criterion) {
    let data = Generator::generate_batch(BATCH_SIZE, Generator::generate_medium_payload);

    let json_codec = JsonCodec;
    let simd_json_codec = SimdJsonCodec;
    let borsh_codec = BorshCodec;
    let query_string_codec = QueryStringCodec;

    let json_encoded =
        data.iter().map(|item| json_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();
    let simd_json_encoded =
        data.iter().map(|item| simd_json_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();
    let borsh_encoded =
        data.iter().map(|item| borsh_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();
    let query_string_encoded =
        data.iter().map(|item| query_string_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();

    let mut group = c.benchmark_group("deserialize_medium");
    group.throughput(Throughput::Elements(BATCH_SIZE as u64));

    group.bench_function("json", |b| {
        b.iter(|| {
            for bytes in &json_encoded {
                let _: MediumRequest = black_box(json_codec.decode(bytes).unwrap());
            }
        })
    });

    group.bench_function("simd_json", |b| {
        b.iter(|| {
            for bytes in &simd_json_encoded {
                let _: MediumRequest = black_box(simd_json_codec.decode(bytes).unwrap());
            }
        })
    });

    group.bench_function("borsh", |b| {
        b.iter(|| {
            for bytes in &borsh_encoded {
                let _: MediumRequest = black_box(borsh_codec.decode(bytes).unwrap());
            }
        })
    });

    group.bench_function("query_string", |b| {
        b.iter(|| {
            for bytes in &query_string_encoded {
                let _: MediumRequest = black_box(query_string_codec.decode(bytes).unwrap());
            }
        })
    });

    group.finish();
}

fn bench_serialize_large(c: &mut Criterion) {
    let data = Generator::generate_batch(100, Generator::generate_large_payload);

    let mut group = c.benchmark_group("serialize_large");
    group.throughput(Throughput::Elements(100u64));
    group.sample_size(10);

    group.bench_function("json", |b| {
        let codec = JsonCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.bench_function("simd_json", |b| {
        let codec = SimdJsonCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.bench_function("borsh", |b| {
        let codec = BorshCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.bench_function("query_string", |b| {
        let codec = QueryStringCodec;
        b.iter(|| {
            for item in &data {
                let _ = black_box(codec.encode(item).unwrap());
            }
        })
    });

    group.finish();
}

fn bench_deserialize_large(c: &mut Criterion) {
    let data = Generator::generate_batch(100, Generator::generate_large_payload);

    let json_codec = JsonCodec;
    let simd_json_codec = SimdJsonCodec;
    let borsh_codec = BorshCodec;
    let query_string_codec = QueryStringCodec;

    let json_encoded =
        data.iter().map(|item| json_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();
    let simd_json_encoded =
        data.iter().map(|item| simd_json_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();
    let borsh_encoded =
        data.iter().map(|item| borsh_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();
    let query_string_encoded =
        data.iter().map(|item| query_string_codec.encode(item).unwrap()).collect::<Vec<Vec<u8>>>();

    let mut group = c.benchmark_group("deserialize_large");
    group.throughput(Throughput::Elements(100u64));
    group.sample_size(10);

    group.bench_function("json", |b| {
        b.iter(|| {
            for bytes in &json_encoded {
                let _: LargeRequest = black_box(json_codec.decode(bytes).unwrap());
            }
        })
    });

    group.bench_function("simd_json", |b| {
        b.iter(|| {
            for bytes in &simd_json_encoded {
                let _: LargeRequest = black_box(simd_json_codec.decode(bytes).unwrap());
            }
        })
    });

    group.bench_function("borsh", |b| {
        b.iter(|| {
            for bytes in &borsh_encoded {
                let _: LargeRequest = black_box(borsh_codec.decode(bytes).unwrap());
            }
        })
    });

    group.bench_function("query_string", |b| {
        b.iter(|| {
            for bytes in &query_string_encoded {
                let _: LargeRequest = black_box(query_string_codec.decode(bytes).unwrap());
            }
        })
    });

    group.finish();
}

fn bench_payload_sizes(c: &mut Criterion) {
    let small_data = Generator::generate_small_payload();
    let medium_data = Generator::generate_medium_payload();
    let large_data = Generator::generate_large_payload();

    let json_codec = JsonCodec;
    let borsh_codec = BorshCodec;
    let query_string_codec = QueryStringCodec;

    let group = c.benchmark_group("payload_sizes");

    // Small payload sizes
    let json_size = json_codec.encode(&small_data).unwrap().len();
    let borsh_size = borsh_codec.encode(&small_data).unwrap().len();
    let query_string_size = query_string_codec.encode(&small_data).unwrap().len();
    println!(
        "small: JSON={json_size} bytes, Borsh={borsh_size} bytes, QueryString={query_string_size} bytes"
    );

    // Medium payload sizes
    let json_size = json_codec.encode(&medium_data).unwrap().len();
    let borsh_size = borsh_codec.encode(&medium_data).unwrap().len();
    let query_string_size = query_string_codec.encode(&medium_data).unwrap().len();
    println!(
        "medium: JSON={json_size} bytes, Borsh={borsh_size} bytes, QueryString={query_string_size} bytes"
    );

    // Large payload sizes
    let json_size = json_codec.encode(&large_data).unwrap().len();
    let borsh_size = borsh_codec.encode(&large_data).unwrap().len();
    let query_string_size = query_string_codec.encode(&large_data).unwrap().len();
    println!(
        "large: JSON={json_size} bytes, Borsh={borsh_size} bytes, QueryString={query_string_size} bytes"
    );

    group.finish();
}

criterion_group!(
    benches,
    bench_serialize_small,
    bench_deserialize_small,
    bench_serialize_medium,
    bench_deserialize_medium,
    bench_serialize_large,
    bench_deserialize_large,
    bench_payload_sizes
);
criterion_main!(benches);
