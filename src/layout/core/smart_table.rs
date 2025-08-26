use aptos_indexer_processor_sdk::utils::convert::deserialize_from_string;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SmartTable {
    pub buckets: TableWithLength,
    pub level: u8,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub num_buckets: u64,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub size: u64,
    pub split_load_threshold: u8,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub target_bucket_size: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TableWithLength {
    pub inner: Table,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub length: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Table {
    pub handle: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Entry<K, V> {
    #[serde(deserialize_with = "deserialize_from_string")]
    pub hash: u64,
    pub key: K,
    pub value: V,
}
