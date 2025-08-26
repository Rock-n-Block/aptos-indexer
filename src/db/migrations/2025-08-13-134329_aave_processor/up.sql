CREATE TABLE token_metadata (
    id BYTEA PRIMARY KEY,
    symbol TEXT NOT NULL,
    name TEXT NOT NULL,
    decimals SMALLINT NOT NULL
);

CREATE TABLE reserve (
    id BYTEA PRIMARY KEY,
    token BYTEA NOT NULL,
    a_token BYTEA NOT NULL,
    v_token BYTEA NOT NULL,
    liquidity_index NUMERIC(78,0) NOT NULL,
    borrow_index NUMERIC(78,0) NOT NULL,
    virtual_balance NUMERIC(78,0) NOT NULL,
    last_transaction_timestamp BIGINT NOT NULL,
    last_transaction_version BIGINT NOT NULL
);

CREATE TABLE token_scaled_supply (
    token BYTEA PRIMARY KEY,
    supply NUMERIC(78,0) NOT NULL,
    last_transaction_timestamp BIGINT NOT NULL,
    last_transaction_version BIGINT NOT NULL
);

CREATE TABLE token_scaled_balance (
    token BYTEA NOT NULL,
    account BYTEA NOT NULL,
    balance NUMERIC(78,0) NOT NULL,
    last_transaction_timestamp BIGINT NOT NULL,
    last_transaction_version BIGINT NOT NULL,
    PRIMARY KEY (token, account)
);

CREATE TABLE liquidity_change (
    token BYTEA NOT NULL,
    account BYTEA NOT NULL,
    delta NUMERIC(78,0) NOT NULL,
    transaction_timestamp BIGINT NOT NULL,
    transaction_version BIGINT NOT NULL,
    event_index BIGINT NOT NULL,
    PRIMARY KEY (transaction_version, event_index)
);
