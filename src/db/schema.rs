// @generated automatically by Diesel CLI.

diesel::table! {
    liquidity_change (transaction_version, event_index) {
        token -> Bytea,
        account -> Bytea,
        delta -> Numeric,
        transaction_timestamp -> Int8,
        transaction_version -> Int8,
        event_index -> Int8,
    }
}

diesel::table! {
    reserve (id) {
        id -> Bytea,
        token -> Bytea,
        a_token -> Bytea,
        v_token -> Bytea,
        liquidity_index -> Numeric,
        borrow_index -> Numeric,
        virtual_balance -> Numeric,
        last_transaction_timestamp -> Int8,
        last_transaction_version -> Int8,
    }
}

diesel::table! {
    token_metadata (id) {
        id -> Bytea,
        symbol -> Text,
        name -> Text,
        decimals -> Int2,
    }
}

diesel::table! {
    token_scaled_balance (token, account) {
        token -> Bytea,
        account -> Bytea,
        balance -> Numeric,
        last_transaction_timestamp -> Int8,
        last_transaction_version -> Int8,
    }
}

diesel::table! {
    token_scaled_supply (token) {
        token -> Bytea,
        supply -> Numeric,
        last_transaction_timestamp -> Int8,
        last_transaction_version -> Int8,
    }
}

diesel::allow_tables_to_appear_in_same_query!(
    liquidity_change,
    reserve,
    token_metadata,
    token_scaled_balance,
    token_scaled_supply,
);
