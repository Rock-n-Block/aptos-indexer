use aptos_indexer_processor_sdk::{
    aptos_protos::transaction::v1::Event, utils::convert::deserialize_from_string,
};
use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Supply {
    #[serde(deserialize_with = "deserialize_from_string")]
    pub amount: BigDecimal,
    pub on_behalf_of: String,
    pub referral_code: u16,
    pub reserve: String,
    pub user: String,
}

impl Supply {
    pub fn from_event(event: &Event) -> anyhow::Result<Option<Self>> {
        if !event.type_str.ends_with("::supply_logic::Supply") {
            return Ok(None);
        }

        serde_json::from_str(event.data.as_str()).map_err(anyhow::Error::msg)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Withdraw {
    #[serde(deserialize_with = "deserialize_from_string")]
    pub amount: BigDecimal,
    pub reserve: String,
    pub to: String,
    pub user: String,
}

impl Withdraw {
    pub fn from_event(event: &Event) -> anyhow::Result<Option<Self>> {
        if !event.type_str.ends_with("::supply_logic::Withdraw") {
            return Ok(None);
        }

        serde_json::from_str(event.data.as_str()).map_err(anyhow::Error::msg)
    }
}
