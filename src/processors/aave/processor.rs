use crate::processors::aave::utils::ReserveResolver;
use crate::utils::node_api::NodeApi;
use crate::{
    config::{processor::ProcessorConfig, server::ServerConfig},
    processors::aave::{extractor::AaveExtractor, storer::AaveStorer},
    MIGRATIONS,
};
use anyhow::Result;
use aptos_indexer_processor_sdk::{
    aptos_indexer_transaction_stream::{
        BooleanTransactionFilter, EventFilterBuilder, MoveStructTagFilterBuilder,
        TransactionRootFilterBuilder, TransactionStreamConfig,
    },
    aptos_protos::transaction::v1::transaction::TransactionType,
    builder::ProcessorBuilder,
    common_steps::{
        TransactionStreamStep, VersionTrackerStep, DEFAULT_UPDATE_PROCESSOR_STATUS_SECS,
    },
    postgres::{
        utils::{
            checkpoint::{
                get_starting_version, PostgresChainIdChecker, PostgresProcessorStatusSaver,
            },
            database::{new_db_pool, run_migrations, ArcDbPool},
        },
        SDK_MIGRATIONS,
    },
    traits::{processor_trait::ProcessorTrait, IntoRunnableStep},
    utils::chain_id_check::check_or_update_chain_id,
};
use tracing::{debug, info};

pub struct AaveProcessor {
    pub config: ServerConfig,
    pub db_pool: ArcDbPool,
}

impl AaveProcessor {
    pub async fn new(config: ServerConfig) -> Result<Self> {
        let conn_pool = new_db_pool(
            &config.db.postgres_connection_string,
            Some(config.db.db_pool_size),
        )
        .await
        .map_err(|e| {
            anyhow::anyhow!(
                "Failed to create connection pool for PostgresConfig: {:?}",
                e
            )
        })?;

        Ok(Self {
            config,
            db_pool: conn_pool,
        })
    }
}

#[async_trait::async_trait]
impl ProcessorTrait for AaveProcessor {
    fn name(&self) -> &'static str {
        self.config.processor.name()
    }

    async fn run_processor(&self) -> Result<()> {
        // Run user migrations
        run_migrations(
            self.config.db.postgres_connection_string.clone(),
            self.db_pool.clone(),
            MIGRATIONS,
        )
        .await;

        // Run SDK migrations
        run_migrations(
            self.config.db.postgres_connection_string.clone(),
            self.db_pool.clone(),
            SDK_MIGRATIONS,
        )
        .await;

        // Check and update the ledger chain id to ensure we're indexing the correct chain
        check_or_update_chain_id(
            &self.config.transaction_stream,
            &PostgresChainIdChecker::new(self.db_pool.clone()),
        )
        .await?;

        // Merge the starting version from config and the latest processed version from db
        let starting_version = get_starting_version(
            self.name(),
            self.config.transaction_stream.clone(),
            self.db_pool.clone(),
        )
        .await?;

        let processor_config = match &self.config.processor {
            ProcessorConfig::AaveProcessor(processor_config) => processor_config,
        };
        let channel_size = processor_config.channel_size;

        let tag_filter = MoveStructTagFilterBuilder::default()
            .address(processor_config.aave_pool.clone())
            .build()?;

        let addr_filter = EventFilterBuilder::default()
            .struct_type(tag_filter)
            .build()?;

        let tx_filter = TransactionRootFilterBuilder::default()
            .success(true)
            .txn_type(TransactionType::User)
            .build()?;

        let filter = BooleanTransactionFilter::from(tx_filter).and(addr_filter);

        let transaction_stream = TransactionStreamStep::new(TransactionStreamConfig {
            starting_version: Some(starting_version),
            transaction_filter: Some(filter),
            ..self.config.transaction_stream.clone()
        })
        .await?;

        let reserve_resolver = ReserveResolver::new(self.db_pool.clone()).await?;
        let node_api = NodeApi::new(self.config.node_api.clone());
        let extractor = AaveExtractor::new(
            processor_config.clone(),
            self.db_pool.clone(),
            reserve_resolver,
            node_api,
        );
        let storer = AaveStorer::new(self.db_pool.clone(), self.config.db.clone());
        let version_tracker: VersionTrackerStep<(), PostgresProcessorStatusSaver> =
            VersionTrackerStep::new(
                PostgresProcessorStatusSaver::new(self.name(), self.db_pool.clone()),
                DEFAULT_UPDATE_PROCESSOR_STATUS_SECS,
            );

        // Connect processor steps together
        let (_, buffer_receiver) = ProcessorBuilder::new_with_inputless_first_step(
            transaction_stream.into_runnable_step(),
        )
        .connect_to(extractor.into_runnable_step(), channel_size)
        .connect_to(storer.into_runnable_step(), channel_size)
        .connect_to(version_tracker.into_runnable_step(), channel_size)
        .end_and_return_output_receiver(channel_size);

        loop {
            match buffer_receiver.recv().await {
                Ok(txn_context) => {
                    debug!(
                        "Finished processing events from versions [{:?}, {:?}]",
                        txn_context.metadata.start_version, txn_context.metadata.end_version,
                    );
                }
                Err(e) => {
                    info!("No more transactions in channel: {:?}", e);
                    break Ok(());
                }
            }
        }
    }
}
