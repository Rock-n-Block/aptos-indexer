use super::db::DbConfig;
use super::node_api::NodeApiConfig;
use super::processor::ProcessorConfig;
use crate::processors::aave::processor::AaveProcessor;
use anyhow::Result;
use aptos_indexer_processor_sdk::aptos_indexer_transaction_stream::TransactionStreamConfig;
use aptos_indexer_processor_sdk::server_framework::RunnableConfig;
use aptos_indexer_processor_sdk::traits::processor_trait::ProcessorTrait;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
    pub processor: ProcessorConfig,
    pub transaction_stream: TransactionStreamConfig,
    pub node_api: NodeApiConfig,
    pub db: DbConfig,
}

#[async_trait::async_trait]
impl RunnableConfig for ServerConfig {
    async fn run(&self) -> Result<()> {
        match self.processor {
            ProcessorConfig::AaveProcessor(_) => {
                let processor = AaveProcessor::new(self.clone()).await?;
                processor.run_processor().await
            }
        }
    }

    fn get_server_name(&self) -> String {
        // Get the part before the first _ and trim to 12 characters.
        let before_underscore = self.processor.name().split('_').next().unwrap_or("unknown");
        before_underscore[..before_underscore.len().min(12)].to_string()
    }
}
