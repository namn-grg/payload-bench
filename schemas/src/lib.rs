use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub enum RequestType {
    Transfer,
    Deploy,
    Call,
    Stake,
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
        SmallRequest {
            id: rng.gen(),
            request_type: match rng.gen_range(0..4) {
                0 => RequestType::Transfer,
                1 => RequestType::Deploy,
                2 => RequestType::Call,
                _ => RequestType::Stake,
            },
            sender: format!("0x{:040x}", rng.gen::<u128>()),
            receiver: if rng.gen_bool(0.8) {
                Some(format!("0x{:040x}", rng.gen::<u128>()))
            } else {
                None
            },
            amount: rng.gen::<u64>() as u128,
            nonce: rng.gen(),
            gas_limit: rng.gen_range(21000..1000000),
        }
    }

    fn generate_medium_payload() -> MediumRequest {
        let mut rng = rand::thread_rng();
        let small = Self::generate_small_payload();

        let nested_data: Vec<NestedData> = (0..rng.gen_range(10..50))
            .map(|_| NestedData {
                key: format!("key_{}", rng.gen::<u32>()),
                value: rng.gen(),
                metadata: (0..rng.gen_range(2..8))
                    .map(|_| {
                        (
                            format!("meta_{}", rng.gen::<u16>()),
                            format!("value_{}", rng.gen::<u32>()),
                        )
                    })
                    .collect(),
            })
            .collect();

        let parameters: HashMap<String, String> = (0..rng.gen_range(5..20))
            .map(|_| (format!("param_{}", rng.gen::<u16>()), format!("value_{}", rng.gen::<u32>())))
            .collect();

        MediumRequest {
            id: small.id,
            request_type: small.request_type,
            sender: small.sender,
            receiver: small.receiver,
            amount: small.amount,
            nonce: small.nonce,
            gas_limit: small.gas_limit,
            data: (0..rng.gen_range(500..2000)).map(|_| rng.gen()).collect(),
            nested_data,
            parameters,
            signature: (0..64).map(|_| rng.gen()).collect(),
        }
    }

    fn generate_large_payload() -> LargeRequest {
        let mut rng = rand::thread_rng();
        let medium = Self::generate_medium_payload();

        let complex_data: Vec<ComplexNestedData> = (0..rng.gen_range(20..100))
            .map(|_| ComplexNestedData {
                id: rng.gen(),
                name: format!("complex_item_{}", rng.gen::<u32>()),
                data: (0..rng.gen_range(100..500)).map(|_| rng.gen()).collect(),
                children: (0..rng.gen_range(5..15))
                    .map(|_| NestedData {
                        key: format!("child_key_{}", rng.gen::<u32>()),
                        value: rng.gen(),
                        metadata: (0..rng.gen_range(1..5))
                            .map(|_| {
                                (
                                    format!("child_meta_{}", rng.gen::<u16>()),
                                    format!("child_value_{}", rng.gen::<u32>()),
                                )
                            })
                            .collect(),
                    })
                    .collect(),
                properties: (0..rng.gen_range(5..15))
                    .map(|_| {
                        (
                            format!("prop_{}", rng.gen::<u16>()),
                            format!("prop_value_{}", rng.gen::<u32>()),
                        )
                    })
                    .collect(),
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
            .collect();

        let transaction_history: Vec<SmallRequest> =
            (0..rng.gen_range(10..50)).map(|_| Self::generate_small_payload()).collect();

        let state_updates: HashMap<String, Vec<u8>> = (0..rng.gen_range(20..100))
            .map(|_| {
                (
                    format!("state_key_{}", rng.gen::<u32>()),
                    (0..rng.gen_range(50..200)).map(|_| rng.gen()).collect(),
                )
            })
            .collect();

        LargeRequest {
            id: medium.id,
            request_type: medium.request_type,
            sender: medium.sender,
            receiver: medium.receiver,
            amount: medium.amount,
            nonce: medium.nonce,
            gas_limit: medium.gas_limit,
            data: medium.data,
            complex_data,
            parameters: medium.parameters,
            signature: medium.signature,
            large_blob: (0..rng.gen_range(10000..50000)).map(|_| rng.gen()).collect(),
            transaction_history,
            state_updates,
        }
    }

    fn generate_batch<T, F>(count: usize, generator: F) -> Vec<T>
    where
        F: Fn() -> T,
    {
        (0..count).map(|_| generator()).collect()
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
