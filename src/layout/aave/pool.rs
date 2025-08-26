use aptos_indexer_processor_sdk::{
    aptos_protos::transaction::v1::WriteResource, utils::convert::deserialize_from_string,
};
use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReserveData {
    pub configuration: ReserveConfiguration,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub liquidity_index: u128,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub current_liquidity_rate: u128,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub variable_borrow_index: u128,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub current_variable_borrow_rate: u128,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub deficit: u128,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub last_update_timestamp: u64,
    pub id: u16,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub liquidation_grace_period_until: u64,
    pub a_token_address: String,
    pub variable_debt_token_address: String,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub accrued_to_treasury: BigDecimal,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub isolation_mode_total_debt: u128,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub virtual_underlying_balance: u128,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReserveConfiguration {
    pub data: String,
}

impl ReserveData {
    pub fn from_write_resource(write_resource: &WriteResource) -> anyhow::Result<Option<Self>> {
        if !write_resource.type_str.ends_with("::pool::ReserveData") {
            return Ok(None);
        }

        serde_json::from_str(write_resource.data.as_str()).map_err(anyhow::Error::msg)
    }
}
