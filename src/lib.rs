use diesel_migrations::{embed_migrations, EmbeddedMigrations};

#[path = "db/schema.rs"]
pub mod schema;

pub mod config;
pub mod db;
pub mod layout;
pub mod processors;
pub mod utils;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("./src/db/migrations");
