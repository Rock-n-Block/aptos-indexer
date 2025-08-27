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

/// Tracks underlying asset and a/v tokens metadata.
#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(id))]
#[diesel(table_name = token_metadata)]
pub struct TokenMetadata {
    /// Standartized, hex-encoded token address, converted to bytes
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

/// Tracks pool reserve current state.
///
/// Binds [ReserveData](https://github.com/aave/aptos-aave-v3/blob/79085d9/aave-core/sources/aave-pool/pool.move#L49-L80) resource.
#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(id))]
#[diesel(table_name = reserve)]
pub struct Reserve {
    /// Standartized, hex-encoded reserve (object) address, converted to bytes
    pub id: Vec<u8>,
    /// Standartized, hex-encoded underlying asset address, converted to bytes
    pub token: Vec<u8>,
    /// Standartized, hex-encoded aToken address, converted to bytes
    pub a_token: Vec<u8>,
    /// Standartized, hex-encoded vToken address, converted to bytes
    pub v_token: Vec<u8>,
    /// Liquidity index, expressed in ray
    pub liquidity_index: BigDecimal,
    /// Borrow index, expressed in ray
    pub borrow_index: BigDecimal,
    /// The amount of underlying asset available
    pub virtual_balance: BigDecimal,
    /// Timestamp of the last transaction that caused the reserve update
    pub last_transaction_timestamp: i64,
    /// Version of the last transaction that caused the reserve update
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

/// Tracks the scaled total supply of a/v tokens.
///
/// Used to calculate the total liquidity or debt within the reserve.
///
/// Binds `scaled_total_supply` field of the [TokenBaseState](https://github.com/aave/aptos-aave-v3/blob/79085d9/aave-core/sources/aave-tokens/token_base.move#L106-L115) resource.
#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(token))]
#[diesel(table_name = token_scaled_supply)]
pub struct TokenScaledSupply {
    /// Standartized hex-encoded a/v token address, converted to bytes
    pub token: Vec<u8>,
    /// Total supply, expressed in scaled units
    pub supply: BigDecimal,
    /// Version of the last transaction that caused the supply update
    pub last_transaction_version: i64,
    /// Timestamp of the last transaction that caused the supply update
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

/// Tracks the scaled balance of a/v tokens for each user.
///
/// Used to calculate current user's liquidity or debt within the reserve.
///
/// Binds `user_state` field of the [TokenBaseState](https://github.com/aave/aptos-aave-v3/blob/79085d9/aave-core/sources/aave-tokens/token_base.move#L113) resource.
#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(token, account))]
#[diesel(table_name = token_scaled_balance)]
pub struct TokenScaledBalance {
    /// Standartized, hex-encoded a/v token address, converted to bytes
    pub token: Vec<u8>,
    /// Standartized, hex-encoded user address, converted to bytes
    pub account: Vec<u8>,
    /// User balance, expressed in scaled units
    pub balance: BigDecimal,
    /// Timestamp of the last transaction that caused the balance update
    pub last_transaction_timestamp: i64,
    /// Version of the last transaction that caused the balance update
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

/// Binds [Supply](https://github.com/aave/aptos-aave-v3/blob/79085d9/aave-core/sources/aave-logic/supply_logic.move#L33-L39) and
/// [Withdraw](https://github.com/aave/aptos-aave-v3/blob/79085d9/aave-core/sources/aave-logic/supply_logic.move#L41-L52) events.
#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(transaction_version, event_index))]
#[diesel(table_name = liquidity_change)]
pub struct LiquidityChange {
    /// Standartized, hex-encoded underylying asset address, converted to bytes
    pub token: Vec<u8>,
    /// Standartized, hex-encoded user address, converted to bytes
    pub account: Vec<u8>,
    /// Underlying asset amount change
    pub delta: BigDecimal,
    /// Timestamp of the transaction that caused the event
    pub transaction_timestamp: i64,
    /// Version of the transaction that caused the event
    pub transaction_version: i64,
    /// Index of the event in the transaction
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
