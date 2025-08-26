use aptos_indexer_processor_sdk::aptos_protos::transaction::v1::WriteResource;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TokenMetadata {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub icon_uri: String,
    pub project_uri: String,
}

impl TokenMetadata {
    pub fn from_write_resource(write_resource: &WriteResource) -> anyhow::Result<Option<Self>> {
        if !write_resource
            .type_str
            .ends_with("::fungible_asset::Metadata")
        {
            return Ok(None);
        }

        serde_json::from_str(write_resource.data.as_str()).map_err(anyhow::Error::msg)
    }
}
