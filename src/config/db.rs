use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DbConfig {
    pub postgres_connection_string: String,
    // Size of the pool for writes/reads to the DB. Limits maximum number of queries in flight
    #[serde(default = "DbConfig::default_db_pool_size")]
    pub db_pool_size: u32,
    // Number of rows to insert into the database per chunk
    #[serde(default = "DbConfig::default_db_insert_chunk_size")]
    pub db_insert_chunk_size: usize,
}

impl DbConfig {
    pub const fn default_db_pool_size() -> u32 {
        150
    }

    pub const fn default_db_insert_chunk_size() -> usize {
        1000
    }
}
