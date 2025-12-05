use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt};

type Result<T> = std::result::Result<T, CodecError>;

pub trait Codec: Send + Sync {
    fn encode<T: Serialize>(&self, value: &T) -> Result<Vec<u8>>;
    fn decode<T: for<'de> Deserialize<'de>>(&self, bytes: &[u8]) -> Result<T>;
    fn name(&self) -> &'static str;
}

pub trait BorshCodecTrait: Send + Sync {
    fn encode<T: Serialize + borsh::BorshSerialize>(&self, value: &T) -> Result<Vec<u8>>;
    fn decode<T: for<'de> Deserialize<'de> + borsh::BorshDeserialize>(
        &self,
        bytes: &[u8],
    ) -> Result<T>;
    fn name(&self) -> &'static str;
}

#[derive(Debug)]
pub enum CodecError {
    SerializationError(String),
    DeserializationError(String),
    InvalidFormat(String),
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodecError::SerializationError(msg) => write!(f, "Serialization error: {msg}"),
            CodecError::DeserializationError(msg) => write!(f, "Deserialization error: {msg}"),
            CodecError::InvalidFormat(msg) => write!(f, "Invalid format: {msg}"),
        }
    }
}

impl std::error::Error for CodecError {}

pub struct BorshCodec;

impl BorshCodecTrait for BorshCodec {
    fn encode<T: Serialize + borsh::BorshSerialize>(&self, value: &T) -> Result<Vec<u8>> {
        borsh::to_vec(value).map_err(to_serialize_err)
    }

    fn decode<T: for<'de> Deserialize<'de> + borsh::BorshDeserialize>(
        &self,
        bytes: &[u8],
    ) -> Result<T> {
        borsh::from_slice(bytes).map_err(to_deserialize_err)
    }

    fn name(&self) -> &'static str {
        "borsh"
    }
}

pub struct JsonCodec;

impl Codec for JsonCodec {
    fn encode<T: Serialize>(&self, value: &T) -> Result<Vec<u8>> {
        serde_json::to_vec(value).map_err(to_serialize_err)
    }

    fn decode<T: for<'de> Deserialize<'de>>(&self, bytes: &[u8]) -> Result<T> {
        serde_json::from_slice(bytes).map_err(to_deserialize_err)
    }

    fn name(&self) -> &'static str {
        "json"
    }
}

pub struct SimdJsonCodec;

impl Codec for SimdJsonCodec {
    fn encode<T: Serialize>(&self, value: &T) -> Result<Vec<u8>> {
        serde_json::to_vec(value).map_err(to_serialize_err)
    }

    fn decode<T: for<'de> Deserialize<'de>>(&self, bytes: &[u8]) -> Result<T> {
        let mut bytes = bytes.to_vec();
        simd_json::from_slice(&mut bytes).map_err(to_deserialize_err)
    }

    fn name(&self) -> &'static str {
        "simd_json"
    }
}

pub struct QueryStringCodec;

impl Codec for QueryStringCodec {
    fn encode<T: Serialize>(&self, value: &T) -> Result<Vec<u8>> {
        query_string::encode(value)
    }

    fn decode<T: for<'de> Deserialize<'de>>(&self, bytes: &[u8]) -> Result<T> {
        query_string::decode(bytes)
    }

    fn name(&self) -> &'static str {
        "query_string"
    }
}

fn to_serialize_err<E: ToString>(err: E) -> CodecError {
    CodecError::SerializationError(err.to_string())
}

fn to_deserialize_err<E: ToString>(err: E) -> CodecError {
    CodecError::DeserializationError(err.to_string())
}

mod query_string {
    use super::*;

    pub(super) fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>> {
        let json_value =
            serde_json::to_value(value).map_err(|e| to_serialize_err(format!("{e}")))?;

        let mut params: Vec<(String, String)> =
            flatten_json_value(&json_value, "").into_iter().collect();
        params.sort_by(|a, b| a.0.cmp(&b.0));

        let query_string = params
            .into_iter()
            .map(|(key, value)| {
                format!(
                    "{}={}",
                    percent_encoding::utf8_percent_encode(&key, percent_encoding::NON_ALPHANUMERIC),
                    percent_encoding::utf8_percent_encode(
                        &value,
                        percent_encoding::NON_ALPHANUMERIC
                    )
                )
            })
            .collect::<Vec<_>>()
            .join("&");

        Ok(query_string.into_bytes())
    }

    pub(super) fn decode<T: for<'de> Deserialize<'de>>(bytes: &[u8]) -> Result<T> {
        let query_string = std::str::from_utf8(bytes)
            .map_err(|e| CodecError::InvalidFormat(format!("Invalid UTF-8: {e}")))?;

        let mut params = BTreeMap::new();

        for pair in query_string.split('&') {
            if pair.is_empty() {
                continue;
            }

            let mut split = pair.splitn(2, '=');
            let key = split.next().unwrap_or("");
            let value = split.next().unwrap_or("");

            let decoded_key = percent_encoding::percent_decode_str(key)
                .decode_utf8()
                .map_err(|e| CodecError::InvalidFormat(format!("Invalid key encoding: {e}")))?;
            let decoded_value = percent_encoding::percent_decode_str(value)
                .decode_utf8()
                .map_err(|e| CodecError::InvalidFormat(format!("Invalid value encoding: {e}")))?;

            params.insert(decoded_key.to_string(), decoded_value.to_string());
        }

        let json_value = unflatten_to_json_value(params)?;
        serde_json::from_value(json_value).map_err(to_deserialize_err)
    }

    fn flatten_json_value(value: &serde_json::Value, prefix: &str) -> BTreeMap<String, String> {
        let mut result = BTreeMap::new();

        match value {
            serde_json::Value::Null => {
                result.insert(prefix.to_string(), "null".to_string());
            }
            serde_json::Value::Bool(b) => {
                result.insert(prefix.to_string(), b.to_string());
            }
            serde_json::Value::Number(n) => {
                result.insert(prefix.to_string(), n.to_string());
            }
            serde_json::Value::String(s) => {
                result.insert(prefix.to_string(), s.clone());
            }
            serde_json::Value::Array(arr) => {
                for (i, item) in arr.iter().enumerate() {
                    let key =
                        if prefix.is_empty() { format!("[{i}]") } else { format!("{prefix}[{i}]") };
                    result.extend(flatten_json_value(item, &key));
                }
            }
            serde_json::Value::Object(obj) => {
                for (key, val) in obj {
                    let full_key =
                        if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
                    result.extend(flatten_json_value(val, &full_key));
                }
            }
        }

        result
    }

    fn unflatten_to_json_value(params: BTreeMap<String, String>) -> Result<serde_json::Value> {
        use serde_json::{Map, Value};

        let mut root = Value::Object(Map::new());

        for (key, value) in params {
            let parsed_value = parse_value(&value);
            set_nested_value(&mut root, &key, parsed_value)?;
        }

        Ok(root)
    }

    fn parse_value(value: &str) -> serde_json::Value {
        if value == "null" {
            serde_json::Value::Null
        } else if value == "true" {
            serde_json::Value::Bool(true)
        } else if value == "false" {
            serde_json::Value::Bool(false)
        } else if let Ok(num) = value.parse::<i64>() {
            serde_json::Value::Number(serde_json::Number::from(num))
        } else if let Ok(num) = value.parse::<u64>() {
            serde_json::Value::Number(serde_json::Number::from(num))
        } else if let Ok(num) = value.parse::<f64>() {
            if let Some(num) = serde_json::Number::from_f64(num) {
                serde_json::Value::Number(num)
            } else {
                serde_json::Value::String(value.to_string())
            }
        } else {
            serde_json::Value::String(value.to_string())
        }
    }

    fn set_nested_value(
        root: &mut serde_json::Value,
        path: &str,
        value: serde_json::Value,
    ) -> Result<()> {
        let parts = parse_path(path);
        let mut current = root;

        for (i, part) in parts.iter().enumerate() {
            if i == parts.len() - 1 {
                match part {
                    PathPart::Key(key) => {
                        if let serde_json::Value::Object(obj) = current {
                            obj.insert(key.clone(), value);
                        } else {
                            return Err(CodecError::InvalidFormat(format!(
                                "Expected object at path segment: {key}"
                            )));
                        }
                    }
                    PathPart::Index(idx) => {
                        if let serde_json::Value::Array(arr) = current {
                            while arr.len() <= *idx {
                                arr.push(serde_json::Value::Null);
                            }
                            arr[*idx] = value;
                        } else {
                            return Err(CodecError::InvalidFormat(format!(
                                "Expected array at index: {idx}"
                            )));
                        }
                    }
                }
                break;
            }

            match part {
                PathPart::Key(key) => {
                    if let serde_json::Value::Object(obj) = current {
                        if !obj.contains_key(key) {
                            let next_part = &parts[i + 1];
                            let new_value = match next_part {
                                PathPart::Key(_) => {
                                    serde_json::Value::Object(serde_json::Map::new())
                                }
                                PathPart::Index(_) => serde_json::Value::Array(vec![]),
                            };
                            obj.insert(key.clone(), new_value);
                        }
                        current = obj.get_mut(key).unwrap();
                    } else {
                        return Err(CodecError::InvalidFormat(format!(
                            "Expected object for key: {key}"
                        )));
                    }
                }
                PathPart::Index(idx) => {
                    if let serde_json::Value::Array(arr) = current {
                        while arr.len() <= *idx {
                            arr.push(serde_json::Value::Null);
                        }
                        if arr[*idx].is_null() {
                            let next_part = &parts[i + 1];
                            let new_value = match next_part {
                                PathPart::Key(_) => {
                                    serde_json::Value::Object(serde_json::Map::new())
                                }
                                PathPart::Index(_) => serde_json::Value::Array(vec![]),
                            };
                            arr[*idx] = new_value;
                        }
                        current = &mut arr[*idx];
                    } else {
                        return Err(CodecError::InvalidFormat(format!(
                            "Expected array for index: {idx}"
                        )));
                    }
                }
            }
        }

        Ok(())
    }

    #[derive(Debug)]
    pub(super) enum PathPart {
        Key(String),
        Index(usize),
    }

    pub(super) fn parse_path(path: &str) -> Vec<PathPart> {
        let mut parts = Vec::new();
        let mut current = String::new();
        let mut chars = path.chars().peekable();

        while let Some(ch) = chars.next() {
            match ch {
                '.' => {
                    if !current.is_empty() {
                        parts.push(PathPart::Key(current.clone()));
                        current.clear();
                    }
                }
                '[' => {
                    if !current.is_empty() {
                        parts.push(PathPart::Key(current.clone()));
                        current.clear();
                    }

                    let mut index_str = String::new();
                    while let Some(&next_ch) = chars.peek() {
                        if next_ch == ']' {
                            chars.next();
                            break;
                        }
                        index_str.push(chars.next().unwrap());
                    }

                    if let Ok(index) = index_str.parse::<usize>() {
                        parts.push(PathPart::Index(index));
                    }
                }
                _ => {
                    current.push(ch);
                }
            }
        }

        if !current.is_empty() {
            parts.push(PathPart::Key(current));
        }

        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct TestStruct {
        id: u64,
        name: String,
        active: bool,
    }

    #[derive(
        Debug, Serialize, Deserialize, PartialEq, borsh::BorshSerialize, borsh::BorshDeserialize,
    )]
    struct TestStructBorsh {
        id: u64,
        name: String,
        active: bool,
    }

    #[test]
    fn test_borsh_codec() {
        let codec = BorshCodec;
        let original = TestStructBorsh { id: 123, name: "test".to_string(), active: true };

        let encoded = codec.encode(&original).unwrap();
        let decoded: TestStructBorsh = codec.decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn test_json_codec() {
        let codec = JsonCodec;
        let original = TestStruct { id: 123, name: "test".to_string(), active: true };

        let encoded = codec.encode(&original).unwrap();
        let decoded: TestStruct = codec.decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn test_simd_json_codec() {
        let codec = SimdJsonCodec;
        let original = TestStruct { id: 123, name: "test".to_string(), active: true };

        let encoded = codec.encode(&original).unwrap();
        let decoded: TestStruct = codec.decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn test_query_string_codec() {
        let codec = QueryStringCodec;
        let original = TestStruct { id: 123, name: "test".to_string(), active: true };

        let encoded = codec.encode(&original).unwrap();
        let decoded: TestStruct = codec.decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn test_path_parsing() {
        use crate::query_string::{parse_path, PathPart};

        let parts = parse_path("data[0].name");
        assert_eq!(parts.len(), 3);
        matches!(parts[0], PathPart::Key(ref k) if k == "data");
        matches!(parts[1], PathPart::Index(0));
        matches!(parts[2], PathPart::Key(ref k) if k == "name");
    }
}
