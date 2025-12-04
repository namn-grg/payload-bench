use std::env;
use std::fs;

use codecs::{BorshCodec, BorshCodecTrait, Codec, JsonCodec, QueryStringCodec};
use schemas::{Generator, PayloadGenerator};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output_dir = env::args().nth(1).unwrap_or_else(|| "examples".to_string());
    fs::create_dir_all(&output_dir)?;

    let small = Generator::generate_small_payload();
    let medium = Generator::generate_medium_payload();
    let large = Generator::generate_large_payload();

    let json_codec = JsonCodec;
    let query_codec = QueryStringCodec;
    let borsh_codec = BorshCodec;

    // JSON payloads
    let small_json = json_codec.encode(&small)?;
    let medium_json = json_codec.encode(&medium)?;
    let large_json = json_codec.encode(&large)?;

    fs::write(format!("{}/small.json", output_dir), &small_json)?;
    fs::write(format!("{}/medium.json", output_dir), &medium_json)?;
    fs::write(format!("{}/large.json", output_dir), &large_json)?;

    // Query string payloads
    let small_qs = query_codec.encode(&small)?;
    let medium_qs = query_codec.encode(&medium)?;
    let large_qs = query_codec.encode(&large)?;

    fs::write(format!("{}/small.query", output_dir), &small_qs)?;
    fs::write(format!("{}/medium.query", output_dir), &medium_qs)?;
    fs::write(format!("{}/large.query", output_dir), &large_qs)?;

    // Borsh payloads (binary)
    let small_borsh = borsh_codec.encode(&small)?;
    let medium_borsh = borsh_codec.encode(&medium)?;
    let large_borsh = borsh_codec.encode(&large)?;

    fs::write(format!("{}/small.borsh", output_dir), &small_borsh)?;
    fs::write(format!("{}/medium.borsh", output_dir), &medium_borsh)?;
    fs::write(format!("{}/large.borsh", output_dir), &large_borsh)?;

    println!("Generated payload files in {}:", output_dir);
    println!(
        "Small:  JSON={} bytes, Query={} bytes, Borsh={} bytes",
        small_json.len(),
        small_qs.len(),
        small_borsh.len()
    );
    println!(
        "Medium: JSON={} bytes, Query={} bytes, Borsh={} bytes",
        medium_json.len(),
        medium_qs.len(),
        medium_borsh.len()
    );
    println!(
        "Large:  JSON={} bytes, Query={} bytes, Borsh={} bytes",
        large_json.len(),
        large_qs.len(),
        large_borsh.len()
    );

    Ok(())
}


