use crate::processors::aave::queries::{
    insert_liquidity_changes_query, insert_reserves_query, insert_token_metadatas_query,
    insert_token_scaled_balances_query, insert_token_scaled_supplies_query,
};
use crate::{
    config::processor::AaveProcessorConfig,
    processors::aave::model::{
        LiquidityChange, Reserve, TokenMetadata, TokenScaledBalance, TokenScaledSupply,
    },
};
use anyhow::Result;
use aptos_indexer_processor_sdk::{
    postgres::utils::database::{execute_in_chunks, ArcDbPool},
    traits::{async_step::AsyncRunType, AsyncStep, NamedStep, Processable},
    types::transaction_context::TransactionContext,
    utils::errors::ProcessorError,
};
use async_trait::async_trait;

pub struct AaveStorer
where
    Self: Sized + Send + 'static,
{
    conn_pool: ArcDbPool,
    processor_config: AaveProcessorConfig,
}

impl AaveStorer {
    pub fn new(conn_pool: ArcDbPool, processor_config: AaveProcessorConfig) -> Self {
        Self {
            conn_pool,
            processor_config,
        }
    }
}

#[async_trait]
impl Processable for AaveStorer {
    type Input = (
        Vec<TokenMetadata>,
        Vec<Reserve>,
        Vec<TokenScaledSupply>,
        Vec<TokenScaledBalance>,
        Vec<LiquidityChange>,
    );
    type Output = ();
    type RunType = AsyncRunType;

    async fn process(
        &mut self,
        input: TransactionContext<(
            Vec<TokenMetadata>,
            Vec<Reserve>,
            Vec<TokenScaledSupply>,
            Vec<TokenScaledBalance>,
            Vec<LiquidityChange>,
        )>,
    ) -> Result<Option<TransactionContext<()>>, ProcessorError> {
        let (
            token_metadatas,
            reserves,
            token_scaled_supplies,
            token_scaled_balances,
            liquidity_changes,
        ) = input.data;

        let token_metadatas_insert = execute_in_chunks(
            self.conn_pool.clone(),
            insert_token_metadatas_query,
            &token_metadatas,
            self.processor_config.chunk_size,
        );

        let reserves_insert = execute_in_chunks(
            self.conn_pool.clone(),
            insert_reserves_query,
            &reserves,
            self.processor_config.chunk_size,
        );

        let token_scaled_supplies_insert = execute_in_chunks(
            self.conn_pool.clone(),
            insert_token_scaled_supplies_query,
            &token_scaled_supplies,
            self.processor_config.chunk_size,
        );

        let token_scaled_balances_insert = execute_in_chunks(
            self.conn_pool.clone(),
            insert_token_scaled_balances_query,
            &token_scaled_balances,
            self.processor_config.chunk_size,
        );

        let liquidity_changes_insert = execute_in_chunks(
            self.conn_pool.clone(),
            insert_liquidity_changes_query,
            &liquidity_changes,
            self.processor_config.chunk_size,
        );

        let (
            reserves_insert_res,
            token_metadatas_insert_res,
            token_scaled_supplies_insert_res,
            token_scaled_balances_insert_res,
            liquidity_changes_insert_res,
        ) = tokio::join!(
            reserves_insert,
            token_metadatas_insert,
            token_scaled_supplies_insert,
            token_scaled_balances_insert,
            liquidity_changes_insert
        );

        for res in [
            reserves_insert_res,
            token_metadatas_insert_res,
            token_scaled_supplies_insert_res,
            token_scaled_balances_insert_res,
            liquidity_changes_insert_res,
        ] {
            match res {
                Ok(_) => {}
                Err(e) => {
                    return Err(ProcessorError::DBStoreError {
                        message: format!(
                            "Failed to store versions {} to {}: {:?}",
                            input.metadata.start_version, input.metadata.end_version, e,
                        ),
                        query: None,
                    })
                }
            }
        }

        Ok(Some(TransactionContext {
            data: (),
            metadata: input.metadata,
        }))
    }
}

impl AsyncStep for AaveStorer {}

impl NamedStep for AaveStorer {
    fn name(&self) -> String {
        "AaveStorer".to_string()
    }
}
