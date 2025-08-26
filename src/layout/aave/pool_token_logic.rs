use aptos_indexer_processor_sdk::aptos_protos::transaction::v1::Event;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReserveInitialized {
    pub a_token: String,
    pub asset: String,
    pub variable_debt_token: String,
}

impl ReserveInitialized {
    pub fn from_event(event: &Event) -> anyhow::Result<Option<Self>> {
        if !event
            .type_str
            .ends_with("::pool_token_logic::ReserveInitialized")
        {
            return Ok(None);
        }

        serde_json::from_str(event.data.as_str()).map_err(anyhow::Error::msg)
    }
}
