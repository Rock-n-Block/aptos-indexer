# Aptos Indexer

This project is an Aptos indexer, powered by [Indexer SDK](https://aptos.dev/build/indexer/indexer-sdk).

## Prerequisites

- **Rust**
- **PostgreSQL**
- **Diesel CLI**


## Aave Processor

### Config

Create `config.aave.yaml` according to `config.aave.example.yaml`

### Run

```bash
cargo run --release -- -c config.aave.yaml
```

### Data 

For table definitions, see [`src/db/migrations/..._aave_processor.sql`](src/db/migrations/2025-08-13-134329_aave_processor/up.sql).

For table and column descriptions, see [`src/processors/aave/model.rs`](src/processors/aave/model.rs).


### Queries

To calculate a user's liquidity within a reserve:
1. Fetch the user's A token scaled balance from the `token_scaled_balance` table, `balance` column.
2. Fetch the reserve liquidity index from the `reserve` table, `liquidity_index` column. For greater accuracy, you can alternatively fetch the `0x...::pool::ReserveData` resource from the network.
3. Calculate user liquidity: (user's A token scaled balance) * (reserve liquidity index) / 1e27

To calculate a user's debt within a reserve:
1. Fetch the user's V token scaled balance from the `token_scaled_balance` table, `balance` column.
2. Fetch the current reserve borrow index from the `reserve` table, `borrow_index` column. For greater accuracy, you can alternatively fetch the `0x...::pool::ReserveData` resource from the network.
3. Calculate user debt: (user's V token scaled balance) * (reserve borrow index) / 1e27

To calculate the total debt within a reserve:
1. Fetch the reserve's V token total supply from the `token_scaled_supply` table, `supply` column.
2. Fetch the reserve borrow index from the `reserve` table, `borrow_index` column. For greater accuracy, you can alternatively fetch the `0x39ddcd9e1a39fa14f25e3f9ec8a86074d05cc0881cbf667df8a6ee70942016fb::pool::ReserveData` resource from the network.
3. Calculate reserve debt: (reserve's V token total supply) * (reserve borrow index) / 1e27



