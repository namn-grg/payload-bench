use clap::{Parser, ValueEnum};
use codecs::{BorshCodec, BorshCodecTrait, Codec, JsonCodec, QueryStringCodec, SimdJsonCodec};
use http_body_util::{BodyExt, Full};
use hyper::{
    body::Bytes, server::conn::http1, service::service_fn, Method, Request, Response, StatusCode,
};
use hyper_util::rt::TokioIo;
use schemas::{LargeRequest, MediumRequest, SmallRequest};
use std::{
    convert::Infallible,
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::net::TcpListener;

#[derive(Clone, Debug, ValueEnum)]
pub enum CodecType {
    Json,
    #[value(name = "simd-json")]
    SimdJson,
    Borsh,
    #[value(name = "query-string")]
    QueryString,
}

#[derive(Clone, Debug, ValueEnum)]
pub enum WorkloadType {
    Light,
    Moderate,
}

#[derive(Parser, Debug)]
#[command(name = "executor")]
#[command(about = "Encoding benchmark executor server")]
#[command(version)]
pub struct Config {
    /// Encoding codec to use
    #[arg(short, long, default_value = "json")]
    pub codec: CodecType,

    /// STF workload type
    #[arg(short, long, default_value = "light")]
    pub workload: WorkloadType,

    /// Server port
    #[arg(short, long, default_value = "8080")]
    pub port: u16,
}

async fn handle_request(
    req: Request<hyper::body::Incoming>,
    config: Arc<Config>,
) -> Result<Response<Full<Bytes>>, Infallible> {
    if req.method() != Method::POST {
        return Ok(Response::builder()
            .status(StatusCode::METHOD_NOT_ALLOWED)
            .body(Full::new(Bytes::from("Only POST method is supported")))
            .unwrap());
    }

    let path = req.uri().path();
    let start_time = Instant::now();

    let result = match path {
        "/apply/small" => handle_apply::<SmallRequest>(req, &config).await,
        "/apply/medium" => handle_apply::<MediumRequest>(req, &config).await,
        "/apply/large" => handle_apply::<LargeRequest>(req, &config).await,
        _ => {
            return Ok(Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Full::new(Bytes::from("Not found")))
                .unwrap())
        }
    };

    let elapsed = start_time.elapsed();

    match result {
        Ok(response_data) => {
            let mut response = Response::builder()
                .status(StatusCode::OK)
                .header("content-type", "application/json")
                .header("x-processing-time-ms", elapsed.as_millis().to_string())
                .body(Full::new(Bytes::from(response_data)))
                .unwrap();

            response
                .headers_mut()
                .insert("x-processing-time-us", elapsed.as_micros().to_string().parse().unwrap());

            Ok(response)
        }
        Err(error_msg) => Ok(Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Full::new(Bytes::from(error_msg)))
            .unwrap()),
    }
}

async fn handle_apply<T>(
    req: Request<hyper::body::Incoming>,
    config: &Config,
) -> Result<String, String>
where
    T: serde::de::DeserializeOwned + serde::Serialize + borsh::BorshDeserialize + Send + 'static,
{
    let body = req.collect().await.map_err(|e| format!("Failed to read body: {e}"))?.to_bytes();

    let parse_start = Instant::now();
    let _request: T = decode_request(&body, &config.codec)?;
    let parse_duration = parse_start.elapsed();

    let stf_start = Instant::now();
    let result = run_stf_workload(&config.workload).await;
    let stf_duration = stf_start.elapsed();

    let response = serde_json::json!({
        "success": true,
        "result": result,
        "metrics": {
            "parse_time_us": parse_duration.as_micros(),
            "stf_time_us": stf_duration.as_micros(),
            "total_time_us": (parse_duration + stf_duration).as_micros()
        }
    });

    Ok(response.to_string())
}

fn decode_request<T>(bytes: &[u8], codec_type: &CodecType) -> Result<T, String>
where
    T: serde::de::DeserializeOwned + borsh::BorshDeserialize,
{
    match codec_type {
        CodecType::Json => {
            let codec = JsonCodec;
            codec.decode(bytes).map_err(|e| format!("JSON decode error: {e}"))
        }
        CodecType::SimdJson => {
            let codec = SimdJsonCodec;
            codec.decode(bytes).map_err(|e| format!("SIMD JSON decode error: {e}"))
        }
        CodecType::Borsh => {
            let codec = BorshCodec;
            codec.decode(bytes).map_err(|e| format!("Borsh decode error: {e}"))
        }
        CodecType::QueryString => {
            let codec = QueryStringCodec;
            codec.decode(bytes).map_err(|e| format!("Query string decode error: {e}"))
        }
    }
}

async fn run_stf_workload(workload_type: &WorkloadType) -> String {
    match workload_type {
        WorkloadType::Light => run_light_workload().await,
        WorkloadType::Moderate => run_moderate_workload().await,
    }
}

async fn run_light_workload() -> String {
    let mut sum = 0u64;
    for i in 0..100 {
        sum = sum.wrapping_add(i * 2);
    }

    let mut map = std::collections::HashMap::new();
    for i in 0..50 {
        map.insert(format!("key_{i}"), i * 3);
    }

    let lookup_sum: u64 = (0..25).map(|i| map.get(&format!("key_{i}")).unwrap_or(&0)).sum();

    format!("light_result: sum={sum}, lookup_sum={lookup_sum}")
}

async fn run_moderate_workload() -> String {
    use blake3::Hasher;
    use sha2::{Digest, Sha256};

    let data = (0..1000).map(|i| (i % 256) as u8).collect::<Vec<u8>>();

    let mut blake3_hasher = Hasher::new();
    blake3_hasher.update(&data);
    let blake3_hash = blake3_hasher.finalize();

    let mut sha256_hasher = Sha256::new();
    sha256_hasher.update(&data);
    let sha256_hash = sha256_hasher.finalize();

    let vector_sum: u64 = data.iter().map(|&x| x as u64).sum();

    let dot_product: u64 =
        data.iter().zip(data.iter().rev()).map(|(&a, &b)| (a as u64) * (b as u64)).sum();

    tokio::time::sleep(Duration::from_micros(50)).await;

    format!(
        "moderate_result: blake3={}, sha256={}, vector_sum={}, dot_product={}",
        hex::encode(&blake3_hash.as_bytes()[..8]),
        hex::encode(&sha256_hash[..8]),
        vector_sum,
        dot_product
    )
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = Config::parse();
    let addr = SocketAddr::from(([127, 0, 0, 1], config.port));
    let config = Arc::new(config);

    let listener = TcpListener::bind(addr).await?;
    println!("Encoding benchmark executor listening on http://{addr}");
    println!("Codec: {:?}", config.codec);
    println!("Workload: {:?}", config.workload);
    println!();
    println!("Endpoints:");
    println!("  POST /apply/small   - Process small payload");
    println!("  POST /apply/medium  - Process medium payload");
    println!("  POST /apply/large   - Process large payload");

    loop {
        let (tcp, _) = listener.accept().await?;
        let config_clone = Arc::clone(&config);

        tokio::task::spawn(async move {
            let io = TokioIo::new(tcp);
            let service = service_fn(move |req| {
                let config = Arc::clone(&config_clone);
                handle_request(req, config)
            });

            if let Err(err) = http1::Builder::new().serve_connection(io, service).await {
                eprintln!("Error serving connection: {err:?}");
            }
        });
    }
}
