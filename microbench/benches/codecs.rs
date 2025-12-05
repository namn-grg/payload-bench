use borsh::{BorshDeserialize, BorshSerialize};
use codecs::{BorshCodec, BorshCodecTrait, Codec, JsonCodec, QueryStringCodec, SimdJsonCodec};
use criterion::{
    black_box, criterion_group, criterion_main, measurement::WallTime, BenchmarkGroup, Criterion,
    Throughput,
};
use schemas::{Generator, LargeRequest, MediumRequest, PayloadGenerator, SmallRequest};
use serde::{de::DeserializeOwned, Serialize};

const SMALL_BATCH: usize = 1000;
const LARGE_BATCH: usize = 100;
const LARGE_SAMPLE_SIZE: usize = 10;

struct EncodedPayloads {
    json: Vec<Vec<u8>>,
    simd_json: Vec<Vec<u8>>,
    borsh: Vec<Vec<u8>>,
    query_string: Vec<Vec<u8>>,
}

impl EncodedPayloads {
    fn new<T>(data: &[T]) -> Self
    where
        T: Serialize + BorshSerialize,
    {
        let json_codec = JsonCodec;
        let simd_json_codec = SimdJsonCodec;
        let borsh_codec = BorshCodec;
        let query_string_codec = QueryStringCodec;

        Self {
            json: data.iter().map(|item| json_codec.encode(item).unwrap()).collect(),
            simd_json: data.iter().map(|item| simd_json_codec.encode(item).unwrap()).collect(),
            borsh: data.iter().map(|item| borsh_codec.encode(item).unwrap()).collect(),
            query_string: data
                .iter()
                .map(|item| query_string_codec.encode(item).unwrap())
                .collect(),
        }
    }
}

fn bench_serialize<T, G>(
    c: &mut Criterion,
    label: &str,
    batch_size: usize,
    generator: G,
    sample_size: Option<usize>,
) where
    T: Serialize + BorshSerialize,
    G: Fn() -> T,
{
    let data = Generator::generate_batch(batch_size, generator);
    let mut group = c.benchmark_group(format!("serialize_{label}"));
    configure_group(&mut group, batch_size, sample_size);

    bench_encode(&mut group, "json", &data, |item| JsonCodec.encode(item).unwrap());
    bench_encode(&mut group, "simd_json", &data, |item| SimdJsonCodec.encode(item).unwrap());
    bench_encode(&mut group, "borsh", &data, |item| BorshCodec.encode(item).unwrap());
    bench_encode(&mut group, "query_string", &data, |item| QueryStringCodec.encode(item).unwrap());

    group.finish();
}

fn bench_deserialize<T, G>(
    c: &mut Criterion,
    label: &str,
    batch_size: usize,
    generator: G,
    sample_size: Option<usize>,
) where
    T: DeserializeOwned + BorshDeserialize + Serialize + BorshSerialize,
    G: Fn() -> T,
{
    let data = Generator::generate_batch(batch_size, generator);
    let encoded = EncodedPayloads::new(&data);
    let mut group = c.benchmark_group(format!("deserialize_{label}"));
    configure_group(&mut group, batch_size, sample_size);

    bench_decode::<T, _>(&mut group, "json", &encoded.json, |bytes| {
        JsonCodec.decode(bytes).unwrap()
    });
    bench_decode::<T, _>(&mut group, "simd_json", &encoded.simd_json, |bytes| {
        SimdJsonCodec.decode(bytes).unwrap()
    });
    bench_decode::<T, _>(&mut group, "borsh", &encoded.borsh, |bytes| {
        BorshCodec.decode(bytes).unwrap()
    });
    bench_decode::<T, _>(&mut group, "query_string", &encoded.query_string, |bytes| {
        QueryStringCodec.decode(bytes).unwrap()
    });

    group.finish();
}

fn bench_serialize_small(c: &mut Criterion) {
    bench_serialize::<SmallRequest, _>(
        c,
        "small",
        SMALL_BATCH,
        Generator::generate_small_payload,
        None,
    );
}

fn bench_deserialize_small(c: &mut Criterion) {
    bench_deserialize::<SmallRequest, _>(
        c,
        "small",
        SMALL_BATCH,
        Generator::generate_small_payload,
        None,
    );
}

fn bench_serialize_medium(c: &mut Criterion) {
    bench_serialize::<MediumRequest, _>(
        c,
        "medium",
        SMALL_BATCH,
        Generator::generate_medium_payload,
        None,
    );
}

fn bench_deserialize_medium(c: &mut Criterion) {
    bench_deserialize::<MediumRequest, _>(
        c,
        "medium",
        SMALL_BATCH,
        Generator::generate_medium_payload,
        None,
    );
}

fn bench_serialize_large(c: &mut Criterion) {
    bench_serialize::<LargeRequest, _>(
        c,
        "large",
        LARGE_BATCH,
        Generator::generate_large_payload,
        Some(LARGE_SAMPLE_SIZE),
    );
}

fn bench_deserialize_large(c: &mut Criterion) {
    bench_deserialize::<LargeRequest, _>(
        c,
        "large",
        LARGE_BATCH,
        Generator::generate_large_payload,
        Some(LARGE_SAMPLE_SIZE),
    );
}

fn bench_payload_sizes(c: &mut Criterion) {
    let group = c.benchmark_group("payload_sizes");
    print_sizes("small", &Generator::generate_small_payload());
    print_sizes("medium", &Generator::generate_medium_payload());
    print_sizes("large", &Generator::generate_large_payload());
    group.finish();
}

fn configure_group(
    group: &mut BenchmarkGroup<WallTime>,
    batch_size: usize,
    sample_size: Option<usize>,
) {
    group.throughput(Throughput::Elements(batch_size as u64));
    if let Some(size) = sample_size {
        group.sample_size(size);
    }
}

fn bench_encode<'a, T, F>(
    group: &mut BenchmarkGroup<'a, WallTime>,
    name: &str,
    data: &'a [T],
    mut encode: F,
) where
    T: Serialize + BorshSerialize,
    F: FnMut(&T) -> Vec<u8>,
{
    group.bench_function(name, |b| {
        b.iter(|| {
            for item in data {
                let _ = black_box(encode(item));
            }
        })
    });
}

fn bench_decode<'a, T, F>(
    group: &mut BenchmarkGroup<'a, WallTime>,
    name: &str,
    data: &'a [Vec<u8>],
    mut decode: F,
) where
    T: DeserializeOwned + BorshDeserialize,
    F: FnMut(&[u8]) -> T,
{
    group.bench_function(name, |b| {
        b.iter(|| {
            for bytes in data {
                let _: T = black_box(decode(bytes));
            }
        })
    });
}

fn print_sizes<T>(label: &str, value: &T)
where
    T: Serialize + BorshSerialize,
{
    let json_size = JsonCodec.encode(value).unwrap().len();
    let borsh_size = BorshCodec.encode(value).unwrap().len();
    let query_string_size = QueryStringCodec.encode(value).unwrap().len();

    println!(
        "{label}: JSON={json_size} bytes, Borsh={borsh_size} bytes, QueryString={query_string_size} bytes"
    );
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
