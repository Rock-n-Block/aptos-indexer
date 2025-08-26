use crate::db::schema;
use aptos_indexer_processor_sdk::postgres::utils::database::ArcDbPool;
use aptos_indexer_processor_sdk::utils::{
    convert::standardize_address_from_bytes, errors::ProcessorError,
};
use diesel::query_dsl::methods::SelectDsl;
use diesel_async::RunQueryDsl;
use std::collections::HashMap;

pub struct ReserveResolver {
    token_to_reserve: HashMap<String, String>,
    reserve_to_token: HashMap<String, String>,
}

impl ReserveResolver {
    pub async fn new(conn_pool: ArcDbPool) -> Result<Self, ProcessorError> {
        let mut resolver = Self {
            token_to_reserve: HashMap::new(),
            reserve_to_token: HashMap::new(),
        };

        let mut conn = conn_pool
            .get()
            .await
            .map_err(|e| ProcessorError::StepInitError {
                message: format!("Error getting connection from pool: {e:?}"),
            })?;

        let reserves = schema::reserve::table
            .select((schema::reserve::id, schema::reserve::token))
            .load::<(Vec<u8>, Vec<u8>)>(&mut conn)
            .await
            .map_err(|e| ProcessorError::StepInitError {
                message: format!("Error loading reserves from db: {e:?}"),
            })?;

        for (reserve, token) in reserves {
            let reserve = standardize_address_from_bytes(&reserve);
            let token = standardize_address_from_bytes(&token);
            resolver.add_reserve(&reserve, &token);
        }

        Ok(resolver)
    }

    pub fn get_reserve_for_token(&self, token: &str) -> Option<&String> {
        self.token_to_reserve.get(token)
    }

    pub fn get_token_for_reserve(&self, reserve: &str) -> Option<&String> {
        self.reserve_to_token.get(reserve)
    }

    pub fn add_reserve(&mut self, reserve: &str, token: &str) {
        self.token_to_reserve
            .insert(token.to_string(), reserve.to_string());
        self.reserve_to_token
            .insert(reserve.to_string(), token.to_string());
    }
}
