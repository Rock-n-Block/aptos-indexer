use crate::config::processor::AaveProcessorConfig;
use crate::layout::{
    aave::{
        pool::ReserveData,
        pool_token_logic::ReserveInitialized,
        supply_logic::{Supply, Withdraw},
        token_base::{TokenBaseState, UserState},
        variable_debt_token_factory::TokenData,
    },
    core::fungible_asset::TokenMetadata,
};
use crate::processors::aave::{model, utils::ReserveResolver};
use crate::utils::node_api::NodeApi;
use crate::utils::wrappers::{Indexed, Versioned};
use anyhow::Result;
use aptos_indexer_processor_sdk::aptos_protos::transaction::v1::write_set_change::Change;
use aptos_indexer_processor_sdk::postgres::utils::database::ArcDbPool;
use aptos_indexer_processor_sdk::{
    aptos_protos::transaction::v1::{transaction::TxnData, Transaction, WriteTableItem},
    traits::{async_step::AsyncRunType, AsyncStep, NamedStep, Processable},
    types::transaction_context::TransactionContext,
    utils::{convert::standardize_address, errors::ProcessorError},
};
use async_trait::async_trait;
use std::collections::HashMap;

pub struct AaveExtractor
where
    Self: Sized + Send + 'static,
{
    pub config: AaveProcessorConfig,
    pub conn_pool: ArcDbPool,
    pub reserve_resolver: ReserveResolver,
    pub node_api: NodeApi,
}

impl AaveExtractor {
    pub fn new(
        processor_config: AaveProcessorConfig,
        conn_pool: ArcDbPool,
        reserve_resolver: ReserveResolver,
        node_api: NodeApi,
    ) -> Self {
        Self {
            config: processor_config,
            conn_pool,
            reserve_resolver,
            node_api,
        }
    }
}

#[async_trait]
impl Processable for AaveExtractor {
    type Input = Vec<Transaction>;
    type Output = (
        Vec<model::TokenMetadata>,
        Vec<model::Reserve>,
        Vec<model::TokenScaledSupply>,
        Vec<model::TokenScaledBalance>,
        Vec<model::LiquidityChange>,
    );
    type RunType = AsyncRunType;

    async fn process(
        &mut self,
        input: TransactionContext<Vec<Transaction>>,
    ) -> Result<
        Option<
            TransactionContext<(
                Vec<model::TokenMetadata>,
                Vec<model::Reserve>,
                Vec<model::TokenScaledSupply>,
                Vec<model::TokenScaledBalance>,
                Vec<model::LiquidityChange>,
            )>,
        >,
        ProcessorError,
    > {
        // Events
        let mut reserve_inits = Vec::new();
        let mut supplies = Vec::new();
        let mut withdraws = Vec::new();
        // Resources
        let mut reserve_datas: HashMap<String, Versioned<ReserveData>> = HashMap::new();
        let mut token_base_states = HashMap::<String, Versioned<TokenBaseState>>::new();
        let mut token_metadatas = HashMap::<String, TokenMetadata>::new();
        let mut v_token_datas = HashMap::<String, TokenData>::new();
        let mut table_writes = HashMap::<String, HashMap<String, Versioned<WriteTableItem>>>::new();

        for txn in input.data {
            let Some(TxnData::User(txn_data)) = txn.txn_data.as_ref() else {
                continue;
            };

            for (index, event) in txn_data.events.iter().enumerate() {
                if !event.type_str.starts_with(self.config.aave_pool.as_str()) {
                    continue;
                }

                if let Some(reserve_init) = ReserveInitialized::from_event(event).map_err(|e| {
                    ProcessorError::ProcessError {
                        message: format!("Failed to parse ReserveInitialized event: {:?}", e),
                    }
                })? {
                    reserve_inits.push(reserve_init);
                }

                if let Some(supply) =
                    Supply::from_event(event).map_err(|e| ProcessorError::ProcessError {
                        message: format!("Failed to parse Supply event: {:?}", e),
                    })?
                {
                    supplies.push(Versioned::new(Indexed::new(supply, index), &txn));
                }

                if let Some(withdraw) =
                    Withdraw::from_event(event).map_err(|e| ProcessorError::ProcessError {
                        message: format!("Failed to parse Withdraw event: {:?}", e),
                    })?
                {
                    withdraws.push(Versioned::new(Indexed::new(withdraw, index), &txn));
                }
            }

            let txn_info = txn.info.as_ref().expect("Missing transaction info");

            // Iterate over write set changes to:
            // - collect 0x...::pool::ReserveData for upserting reserves
            // - collect 0x...::token_base::TokenBaseState to upsert token base states
            // - collect 0x...::variable_debt_token_factory::TokenData to find underlying asset for just initalized reserves
            // - collect 0x1::fungible_asset::Metadata to insert a/v token metadatas for just initialized reserves
            // - collect table writes to upsert a/v token scaled balances
            for wsc in txn_info.changes.iter() {
                match wsc.change.as_ref().unwrap() {
                    Change::WriteResource(wr) => {
                        if wr.type_str.starts_with(self.config.aave_pool.as_str()) {
                            if let Some(reserve_data) = ReserveData::from_write_resource(wr)
                                .map_err(|e| ProcessorError::ProcessError {
                                    message: format!("Failed to parse reserve data: {:?}", e),
                                })?
                            {
                                reserve_datas.insert(
                                    standardize_address(&wr.address),
                                    Versioned::new(reserve_data, &txn),
                                );
                            } else if let Some(token_base_state) =
                                TokenBaseState::from_write_resource(wr).map_err(|e| {
                                    ProcessorError::ProcessError {
                                        message: format!(
                                            "Failed to parse token base state: {:?}",
                                            e
                                        ),
                                    }
                                })?
                            {
                                token_base_states.insert(
                                    standardize_address(&wr.address),
                                    Versioned::new(token_base_state, &txn),
                                );
                            } else if let Some(token_data) = TokenData::from_write_resource(wr)
                                .map_err(|e| ProcessorError::ProcessError {
                                    message: format!("Failed to parse token data: {:?}", e),
                                })?
                            {
                                v_token_datas.insert(standardize_address(&wr.address), token_data);
                            }
                        } else if wr.type_str.starts_with("0x1") {
                            if let Some(token_metadata) = TokenMetadata::from_write_resource(wr)
                                .map_err(|e| ProcessorError::ProcessError {
                                    message: format!("Failed to parse token metadata: {:?}", e),
                                })?
                            {
                                token_metadatas
                                    .insert(standardize_address(&wr.address), token_metadata);
                            }
                        }
                    }
                    Change::WriteTableItem(wti) => {
                        table_writes
                            .entry(wti.handle.clone())
                            .or_insert_with(HashMap::new)
                            .insert(
                                standardize_address(&wti.key),
                                Versioned::new(wti.clone(), &txn),
                            );
                    }
                    _ => {}
                }
            }
        }

        let mut db_token_metadatas: Vec<model::TokenMetadata> = vec![];
        let mut db_reserves: Vec<model::Reserve> = vec![];
        let mut db_token_scaled_supplies: Vec<model::TokenScaledSupply> = vec![];
        let mut db_token_scaled_balances: Vec<model::TokenScaledBalance> = vec![];
        let mut db_liquidity_changes: Vec<model::LiquidityChange> = vec![];

        for supply in supplies {
            db_liquidity_changes.push(supply.into())
        }

        for withdraw in withdraws {
            db_liquidity_changes.push(withdraw.into())
        }

        for reserve_init in reserve_inits {
            let a_token = standardize_address(&reserve_init.a_token);
            let a_token_metadata = token_metadatas.get(&a_token).unwrap();
            db_token_metadatas.push(model::TokenMetadata::new(
                &a_token,
                &a_token_metadata.symbol,
                &a_token_metadata.name,
                a_token_metadata.decimals,
            ));

            let v_token = standardize_address(&reserve_init.variable_debt_token);
            let v_token_metadata = token_metadatas.get(&v_token).unwrap();
            db_token_metadatas.push(model::TokenMetadata::new(
                &v_token,
                &v_token_metadata.symbol,
                &v_token_metadata.name,
                v_token_metadata.decimals,
            ));

            let token = standardize_address(&reserve_init.asset);

            match self
                .node_api
                .get_account_resource::<TokenMetadata>(&token, "0x1::fungible_asset::Metadata")
                .await
            {
                Ok(Some(metadata)) => {
                    db_token_metadatas.push(model::TokenMetadata::new(
                        &token,
                        &metadata.data.symbol,
                        &metadata.data.name,
                        metadata.data.decimals,
                    ));
                }
                Ok(None) => {
                    return Err(ProcessorError::ProcessError {
                        message: format!("Token metadata not found for token: {:?}", token),
                    });
                }
                Err(e) => {
                    return Err(ProcessorError::ProcessError {
                        message: format!("Failed to fetch token metadata: {:?}", e),
                    });
                }
            }
        }

        for (reserve, reserve_data) in reserve_datas {
            let a_token = standardize_address(&reserve_data.data.a_token_address);
            let v_token = standardize_address(&reserve_data.data.variable_debt_token_address);

            if let Some(v_token_data) = v_token_datas.get(&v_token) {
                let token = standardize_address(&v_token_data.underlying_asset);
                self.reserve_resolver.add_reserve(&reserve, &token);
            }

            let token = self
                .reserve_resolver
                .get_token_for_reserve(&reserve)
                .ok_or_else(|| ProcessorError::ProcessError {
                    message: format!("Token not resolved for reserve: {:?}", reserve),
                })?;

            db_reserves.push(model::Reserve::new(
                &reserve,
                &token,
                &a_token,
                &v_token,
                reserve_data.data.liquidity_index,
                reserve_data.data.variable_borrow_index,
                reserve_data.data.virtual_underlying_balance,
                reserve_data.transaction_timestamp,
                reserve_data.transaction_version,
            ));

            let mut process_token_base_state = |token: &str| -> Result<(), ProcessorError> {
                let token_base_state = match token_base_states.get(token) {
                    Some(state) => state,
                    None => return Ok(()),
                };

                db_token_scaled_supplies.push(model::TokenScaledSupply::new(
                    token,
                    &token_base_state.data.scaled_total_supply,
                    token_base_state.transaction_timestamp,
                    token_base_state.transaction_version,
                ));

                let items = match table_writes
                    .get(&token_base_state.data.user_state.buckets.inner.handle)
                {
                    Some(items) => items,
                    None => {
                        return Err(ProcessorError::ProcessError {
                            message: format!(
                                "No write table items found for token base state: {:?}",
                                token_base_state
                            ),
                        })
                    }
                };

                for item in items.values() {
                    let user_states =
                        match UserState::from_data(&item.data.data.as_ref().unwrap().value) {
                            Ok(user_states) => user_states,
                            Err(e) => {
                                return Err(ProcessorError::ProcessError {
                                    message: format!("Failed to parse user states: {:?}", e),
                                });
                            }
                        };

                    db_token_scaled_balances.extend(user_states.into_iter().map(|user_state| {
                        model::TokenScaledBalance::new(
                            token,
                            standardize_address(&user_state.key).as_str(),
                            user_state.value.balance,
                            item.transaction_timestamp,
                            item.transaction_version,
                        )
                    }));
                }
                Ok(())
            };

            process_token_base_state(&reserve_data.data.a_token_address)?;
            process_token_base_state(&reserve_data.data.variable_debt_token_address)?;
        }

        Ok(Some(TransactionContext {
            data: (
                db_token_metadatas,
                db_reserves,
                db_token_scaled_supplies,
                db_token_scaled_balances,
                db_liquidity_changes,
            ),
            metadata: input.metadata,
        }))
    }
}

impl AsyncStep for AaveExtractor {}

impl NamedStep for AaveExtractor {
    fn name(&self) -> String {
        "AaveExtractor".to_string()
    }
}
