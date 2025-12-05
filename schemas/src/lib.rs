use rand::{rngs::ThreadRng, Rng};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, ops::Range};

#[derive(Debug, Clone, Serialize, Deserialize, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub enum RequestType {
    Transfer,
    Deploy,
    Call,
    Stake,
}

impl RequestType {
    fn random(rng: &mut impl Rng) -> Self {
        match rng.gen_range(0..4) {
            0 => RequestType::Transfer,
            1 => RequestType::Deploy,
            2 => RequestType::Call,
            _ => RequestType::Stake,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub struct SmallRequest {
    pub id: u64,
    pub request_type: RequestType,
    pub sender: String,
    pub receiver: Option<String>,
    pub amount: u128,
    pub nonce: u64,
    pub gas_limit: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub struct NestedData {
    pub key: String,
    pub value: u64,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub struct MediumRequest {
    pub id: u64,
    pub request_type: RequestType,
    pub sender: String,
    pub receiver: Option<String>,
    pub amount: u128,
    pub nonce: u64,
    pub gas_limit: u64,
    pub data: Vec<u8>,
    pub nested_data: Vec<NestedData>,
    pub parameters: HashMap<String, String>,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub struct ComplexNestedData {
    pub id: u64,
    pub name: String,
    pub data: Vec<u8>,
    pub children: Vec<NestedData>,
    pub properties: HashMap<String, String>,
    pub metadata: HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub struct LargeRequest {
    pub id: u64,
    pub request_type: RequestType,
    pub sender: String,
    pub receiver: Option<String>,
    pub amount: u128,
    pub nonce: u64,
    pub gas_limit: u64,
    pub data: Vec<u8>,
    pub complex_data: Vec<ComplexNestedData>,
    pub parameters: HashMap<String, String>,
    pub signature: Vec<u8>,
    pub large_blob: Vec<u8>,
    pub transaction_history: Vec<SmallRequest>,
    pub state_updates: HashMap<String, Vec<u8>>,
}

pub trait PayloadGenerator {
    fn generate_small_payload() -> SmallRequest;
    fn generate_medium_payload() -> MediumRequest;
    fn generate_large_payload() -> LargeRequest;
    fn generate_batch<T, F>(count: usize, generator: F) -> Vec<T>
    where
        F: Fn() -> T;
}

pub struct Generator;

impl PayloadGenerator for Generator {
    fn generate_small_payload() -> SmallRequest {
        let mut rng = rand::thread_rng();
        Self::small_payload(&mut rng)
    }

    fn generate_medium_payload() -> MediumRequest {
        let mut rng = rand::thread_rng();
        Self::medium_payload(&mut rng)
    }

    fn generate_large_payload() -> LargeRequest {
        let mut rng = rand::thread_rng();
        Self::large_payload(&mut rng)
    }

    fn generate_batch<T, F>(count: usize, generator: F) -> Vec<T>
    where
        F: Fn() -> T,
    {
        (0..count).map(|_| generator()).collect()
    }
}

impl Generator {
    fn small_payload(rng: &mut ThreadRng) -> SmallRequest {
        SmallRequest {
            id: rng.gen(),
            request_type: RequestType::random(rng),
            sender: Self::random_address(rng),
            receiver: Self::random_receiver(rng),
            amount: rng.gen::<u64>() as u128,
            nonce: rng.gen(),
            gas_limit: rng.gen_range(21_000..1_000_000),
        }
    }

    fn medium_payload(rng: &mut ThreadRng) -> MediumRequest {
        let SmallRequest { id, request_type, sender, receiver, amount, nonce, gas_limit } =
            Self::small_payload(rng);

        MediumRequest {
            id,
            request_type,
            sender,
            receiver,
            amount,
            nonce,
            gas_limit,
            data: Self::random_bytes(rng, 500..2000),
            nested_data: Self::nested_data(rng, 10..50, "key_", "meta_"),
            parameters: Self::random_kv_map(rng, 5..20, "param_", "value_"),
            signature: Self::random_bytes(rng, 64..65),
        }
    }

    fn large_payload(rng: &mut ThreadRng) -> LargeRequest {
        let MediumRequest {
            id,
            request_type,
            sender,
            receiver,
            amount,
            nonce,
            gas_limit,
            data,
            nested_data: _,
            parameters,
            signature,
        } = Self::medium_payload(rng);

        LargeRequest {
            id,
            request_type,
            sender,
            receiver,
            amount,
            nonce,
            gas_limit,
            data,
            complex_data: Self::complex_nested_data(rng),
            parameters,
            signature,
            large_blob: Self::random_bytes(rng, 10_000..50_000),
            transaction_history: (0..rng.gen_range(10..50))
                .map(|_| Self::small_payload(rng))
                .collect(),
            state_updates: Self::random_state_updates(rng),
        }
    }

    fn random_address(rng: &mut impl Rng) -> String {
        format!("0x{:040x}", rng.gen::<u128>())
    }

    fn random_receiver(rng: &mut impl Rng) -> Option<String> {
        rng.gen_bool(0.8).then(|| Self::random_address(rng))
    }

    fn random_bytes(rng: &mut impl Rng, len_range: Range<usize>) -> Vec<u8> {
        (0..rng.gen_range(len_range)).map(|_| rng.gen()).collect()
    }

    fn random_kv_map(
        rng: &mut impl Rng,
        len_range: Range<usize>,
        key_prefix: &str,
        value_prefix: &str,
    ) -> HashMap<String, String> {
        (0..rng.gen_range(len_range))
            .map(|_| {
                (
                    format!("{key_prefix}{}", rng.gen::<u16>()),
                    format!("{value_prefix}{}", rng.gen::<u32>()),
                )
            })
            .collect()
    }

    fn nested_data(
        rng: &mut ThreadRng,
        len_range: Range<usize>,
        key_prefix: &str,
        meta_prefix: &str,
    ) -> Vec<NestedData> {
        (0..rng.gen_range(len_range))
            .map(|_| NestedData {
                key: format!("{key_prefix}{}", rng.gen::<u32>()),
                value: rng.gen(),
                metadata: Self::random_kv_map(rng, 2..8, meta_prefix, "value_"),
            })
            .collect()
    }

    fn complex_nested_data(rng: &mut ThreadRng) -> Vec<ComplexNestedData> {
        (0..rng.gen_range(20..100))
            .map(|_| ComplexNestedData {
                id: rng.gen(),
                name: format!("complex_item_{}", rng.gen::<u32>()),
                data: Self::random_bytes(rng, 100..500),
                children: Self::nested_data(rng, 5..15, "child_key_", "child_meta_"),
                properties: Self::random_kv_map(rng, 5..15, "prop_", "prop_value_"),
                metadata: (0..rng.gen_range(3..10))
                    .map(|_| {
                        (
                            format!("meta_key_{}", rng.gen::<u16>()),
                            (0..rng.gen_range(1..5))
                                .map(|_| format!("meta_val_{}", rng.gen::<u32>()))
                                .collect(),
                        )
                    })
                    .collect(),
            })
            .collect()
    }

    fn random_state_updates(rng: &mut ThreadRng) -> HashMap<String, Vec<u8>> {
        (0..rng.gen_range(20..100))
            .map(|_| (format!("state_key_{}", rng.gen::<u32>()), Self::random_bytes(rng, 50..200)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_payload_generation() {
        let payload = Generator::generate_small_payload();
        assert!(!payload.sender.is_empty());
        assert!(payload.gas_limit >= 21000);
    }

    #[test]
    fn test_medium_payload_generation() {
        let payload = Generator::generate_medium_payload();
        assert!(!payload.nested_data.is_empty());
        assert!(!payload.parameters.is_empty());
        assert!(!payload.data.is_empty());
    }

    #[test]
    fn test_large_payload_generation() {
        let payload = Generator::generate_large_payload();
        assert!(!payload.complex_data.is_empty());
        assert!(!payload.large_blob.is_empty());
        assert!(!payload.transaction_history.is_empty());
        assert!(!payload.state_updates.is_empty());
    }

    #[test]
    fn test_batch_generation() {
        let batch = Generator::generate_batch(10, Generator::generate_small_payload);
        assert_eq!(batch.len(), 10);
    }
}
