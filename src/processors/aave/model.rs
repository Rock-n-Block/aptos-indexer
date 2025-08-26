use crate::layout::aave::supply_logic::{Supply, Withdraw};
use crate::schema::{
    liquidity_change, reserve, token_metadata, token_scaled_balance, token_scaled_supply,
};
use crate::utils::wrappers::{Indexed, Versioned};
use aptos_indexer_processor_sdk::utils::convert::{hex_to_raw_bytes, standardize_address};
use bigdecimal::BigDecimal;
use diesel::{Identifiable, Insertable};
use field_count::FieldCount;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(id))]
#[diesel(table_name = token_metadata)]
pub struct TokenMetadata {
    pub id: Vec<u8>,
    pub symbol: String,
    pub name: String,
    pub decimals: i16,
}

impl TokenMetadata {
    pub fn new(id: &str, symbol: &str, name: &str, decimals: u8) -> Self {
        Self {
            id: hex_to_raw_bytes(id).unwrap(),
            symbol: symbol.to_string(),
            name: name.to_string(),
            decimals: decimals as i16,
        }
    }
}

#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(id))]
#[diesel(table_name = reserve)]
pub struct Reserve {
    pub id: Vec<u8>,
    pub token: Vec<u8>,
    pub a_token: Vec<u8>,
    pub v_token: Vec<u8>,
    pub liquidity_index: BigDecimal,
    pub borrow_index: BigDecimal,
    pub virtual_balance: BigDecimal,
    pub last_transaction_timestamp: i64,
    pub last_transaction_version: i64,
}

impl Reserve {
    pub fn new(
        id: &str,
        token: &str,
        a_token: &str,
        v_token: &str,
        liquidity_index: u128,
        borrow_index: u128,
        virtual_balance: u128,
        last_transaction_timestamp: i64,
        last_transaction_version: i64,
    ) -> Self {
        Self {
            id: hex_to_raw_bytes(id).unwrap(),
            token: hex_to_raw_bytes(token).unwrap(),
            a_token: hex_to_raw_bytes(a_token).unwrap(),
            v_token: hex_to_raw_bytes(v_token).unwrap(),
            liquidity_index: BigDecimal::from(liquidity_index),
            borrow_index: BigDecimal::from(borrow_index),
            virtual_balance: BigDecimal::from(virtual_balance),
            last_transaction_timestamp,
            last_transaction_version,
        }
    }
}

#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(token))]
#[diesel(table_name = token_scaled_supply)]
pub struct TokenScaledSupply {
    pub token: Vec<u8>,
    pub supply: BigDecimal,
    pub last_transaction_version: i64,
    pub last_transaction_timestamp: i64,
}

impl TokenScaledSupply {
    pub fn new(
        token: &str,
        supply: &BigDecimal,
        last_transaction_timestamp: i64,
        last_transaction_version: i64,
    ) -> Self {
        Self {
            token: hex_to_raw_bytes(token).unwrap(),
            supply: supply.clone(),
            last_transaction_version,
            last_transaction_timestamp,
        }
    }
}

#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(token, account))]
#[diesel(table_name = token_scaled_balance)]
pub struct TokenScaledBalance {
    pub token: Vec<u8>,
    pub account: Vec<u8>,
    pub balance: BigDecimal,
    pub last_transaction_timestamp: i64,
    pub last_transaction_version: i64,
}

impl TokenScaledBalance {
    pub fn new(
        token: &str,
        account: &str,
        balance: u128,
        last_transaction_timestamp: i64,
        last_transaction_version: i64,
    ) -> Self {
        Self {
            token: hex_to_raw_bytes(token).unwrap(),
            account: hex_to_raw_bytes(account).unwrap(),
            balance: BigDecimal::from(balance),
            last_transaction_timestamp,
            last_transaction_version,
        }
    }
}

#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(transaction_version, event_index))]
#[diesel(table_name = liquidity_change)]
pub struct LiquidityChange {
    pub token: Vec<u8>,
    pub account: Vec<u8>,
    pub delta: BigDecimal,
    pub transaction_timestamp: i64,
    pub transaction_version: i64,
    pub event_index: i64,
}

impl From<Versioned<Indexed<Supply>>> for LiquidityChange {
    fn from(event: Versioned<Indexed<Supply>>) -> Self {
        Self {
            token: hex_to_raw_bytes(&standardize_address(&event.data.data.reserve)).unwrap(),
            account: hex_to_raw_bytes(&standardize_address(&event.data.data.user)).unwrap(),
            delta: event.data.data.amount,
            transaction_timestamp: event.transaction_timestamp,
            transaction_version: event.transaction_version,
            event_index: event.data.index,
        }
    }
}

impl From<Versioned<Indexed<Withdraw>>> for LiquidityChange {
    fn from(event: Versioned<Indexed<Withdraw>>) -> Self {
        Self {
            token: hex_to_raw_bytes(&standardize_address(&event.data.data.reserve)).unwrap(),
            account: hex_to_raw_bytes(&standardize_address(&event.data.data.user)).unwrap(),
            delta: -event.data.data.amount,
            transaction_timestamp: event.transaction_timestamp,
            transaction_version: event.transaction_version,
            event_index: event.data.index,
        }
    }
}
