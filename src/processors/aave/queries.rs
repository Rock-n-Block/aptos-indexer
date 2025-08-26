use crate::processors::aave::model::{
    LiquidityChange, Reserve, TokenMetadata, TokenScaledBalance, TokenScaledSupply,
};
use crate::schema;
use diesel::{
    pg::{upsert::excluded, Pg},
    query_builder::QueryFragment,
    query_dsl::methods::FilterDsl,
    ExpressionMethods,
};

pub fn insert_reserves_query(
    items_to_insert: Vec<Reserve>,
) -> impl QueryFragment<Pg> + diesel::query_builder::QueryId + Send {
    use schema::reserve::dsl::*;

    diesel::insert_into(schema::reserve::table)
        .values(items_to_insert)
        .on_conflict(id)
        .do_update()
        .set((
            token.eq(excluded(token)),
            a_token.eq(excluded(a_token)),
            v_token.eq(excluded(v_token)),
            liquidity_index.eq(excluded(liquidity_index)),
            borrow_index.eq(excluded(borrow_index)),
            virtual_balance.eq(excluded(virtual_balance)),
            last_transaction_timestamp.eq(excluded(last_transaction_timestamp)),
            last_transaction_version.eq(excluded(last_transaction_version)),
        ))
        .filter(schema::reserve::last_transaction_version.le(excluded(last_transaction_version)))
}

pub fn insert_token_metadatas_query(
    items_to_insert: Vec<TokenMetadata>,
) -> impl QueryFragment<Pg> + diesel::query_builder::QueryId + Send {
    use schema::token_metadata::dsl::*;

    diesel::insert_into(schema::token_metadata::table)
        .values(items_to_insert)
        .on_conflict(id)
        .do_nothing()
}

pub fn insert_token_scaled_supplies_query(
    items_to_insert: Vec<TokenScaledSupply>,
) -> impl QueryFragment<Pg> + diesel::query_builder::QueryId + Send {
    use schema::token_scaled_supply::dsl::*;

    diesel::insert_into(schema::token_scaled_supply::table)
        .values(items_to_insert)
        .on_conflict(token)
        .do_update()
        .set((
            supply.eq(excluded(supply)),
            last_transaction_timestamp.eq(excluded(last_transaction_timestamp)),
            last_transaction_version.eq(excluded(last_transaction_version)),
        ))
        .filter(
            schema::token_scaled_supply::last_transaction_version
                .le(excluded(last_transaction_version)),
        )
}

pub fn insert_token_scaled_balances_query(
    items_to_insert: Vec<TokenScaledBalance>,
) -> impl QueryFragment<Pg> + diesel::query_builder::QueryId + Send {
    use schema::token_scaled_balance::dsl::*;

    diesel::insert_into(schema::token_scaled_balance::table)
        .values(items_to_insert)
        .on_conflict((token, account))
        .do_update()
        .set((
            balance.eq(excluded(balance)),
            last_transaction_timestamp.eq(excluded(last_transaction_timestamp)),
            last_transaction_version.eq(excluded(last_transaction_version)),
        ))
        .filter(
            schema::token_scaled_balance::last_transaction_version
                .le(excluded(last_transaction_version)),
        )
}

pub fn insert_liquidity_changes_query(
    items_to_insert: Vec<LiquidityChange>,
) -> impl QueryFragment<Pg> + diesel::query_builder::QueryId + Send {
    use schema::liquidity_change::dsl::*;

    diesel::insert_into(schema::liquidity_change::table)
        .values(items_to_insert)
        .on_conflict((transaction_version, event_index))
        .do_nothing()
}
