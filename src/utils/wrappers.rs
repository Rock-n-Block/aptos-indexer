use aptos_indexer_processor_sdk::aptos_protos::transaction::v1::Transaction;

#[derive(Debug, Clone)]
pub struct Versioned<T> {
    pub data: T,
    pub transaction_version: i64,
    pub transaction_timestamp: i64,
}

impl<T> Versioned<T> {
    pub fn new(data: T, transaction: &Transaction) -> Self {
        Self {
            data,
            transaction_version: transaction.version as i64,
            transaction_timestamp: transaction.timestamp.unwrap().seconds,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Indexed<T> {
    pub data: T,
    pub index: i64,
}

impl<T> Indexed<T> {
    pub fn new(data: T, index: usize) -> Self {
        Self {
            data,
            index: index as i64,
        }
    }
}
