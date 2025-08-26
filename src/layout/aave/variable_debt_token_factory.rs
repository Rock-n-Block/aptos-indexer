use aptos_indexer_processor_sdk::aptos_protos::transaction::v1::WriteResource;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenData {
    pub underlying_asset: String,
}

impl TokenData {
    pub fn from_write_resource(write_resource: &WriteResource) -> anyhow::Result<Option<Self>> {
        if !write_resource
            .type_str
            .ends_with("::variable_debt_token_factory::TokenData")
        {
            return Ok(None);
        }

        serde_json::from_str(write_resource.data.as_str()).map_err(anyhow::Error::msg)
    }
}
