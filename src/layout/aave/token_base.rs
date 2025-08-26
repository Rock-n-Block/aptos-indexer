use crate::layout::core::smart_table::{Entry, SmartTable};
use aptos_indexer_processor_sdk::{
    aptos_protos::transaction::v1::WriteResource, utils::convert::deserialize_from_string,
};
use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TokenBaseState {
    pub scaled_total_supply: BigDecimal,
    pub user_state: SmartTable,
    pub incentives_controller: IncentivesController,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IncentivesController {
    pub vec: Vec<String>,
}

impl TokenBaseState {
    pub fn from_write_resource(write_resource: &WriteResource) -> anyhow::Result<Option<Self>> {
        if !write_resource
            .type_str
            .ends_with("::token_base::TokenBaseState")
        {
            return Ok(None);
        }

        serde_json::from_str(write_resource.data.as_str()).map_err(anyhow::Error::msg)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserState {
    #[serde(deserialize_with = "deserialize_from_string")]
    pub balance: u128,
    #[serde(deserialize_with = "deserialize_from_string")]
    pub additional_data: u128,
}

impl UserState {
    pub fn from_data(data: &str) -> anyhow::Result<Vec<Entry<String, Self>>> {
        serde_json::from_str::<Vec<Entry<String, Self>>>(data).map_err(anyhow::Error::msg)
    }
}
