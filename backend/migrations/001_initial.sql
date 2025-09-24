-- Initial database schema for MANI X AI

-- Users table
CREATE TABLE users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    wallet_address TEXT UNIQUE NOT NULL,
    hedera_account_id TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Vaults table
CREATE TABLE vaults (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    address TEXT UNIQUE NOT NULL,
    name TEXT NOT NULL,
    symbol TEXT NOT NULL,
    pool_address TEXT NOT NULL,
    token0_address TEXT NOT NULL,
    token1_address TEXT NOT NULL,
    fee INTEGER NOT NULL,
    lower_tick INTEGER NOT NULL,
    upper_tick INTEGER NOT NULL,
    is_active BOOLEAN DEFAULT TRUE,
    total_supply REAL DEFAULT 0.0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- User positions in vaults
CREATE TABLE user_positions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    vault_id INTEGER NOT NULL,
    shares REAL DEFAULT 0.0,
    amount0_deposited REAL DEFAULT 0.0,
    amount1_deposited REAL DEFAULT 0.0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id),
    FOREIGN KEY (vault_id) REFERENCES vaults(id)
);

-- Price history
CREATE TABLE price_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    token_address TEXT NOT NULL,
    price_usd REAL NOT NULL,
    timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
    source TEXT DEFAULT 'coincap'
);

-- Yield history
CREATE TABLE yield_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    vault_id INTEGER NOT NULL,
    apy REAL NOT NULL,
    tvl0 REAL NOT NULL,
    tvl1 REAL NOT NULL,
    fees_earned0 REAL DEFAULT 0.0,
    fees_earned1 REAL DEFAULT 0.0,
    timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (vault_id) REFERENCES vaults(id)
);

-- Transactions
CREATE TABLE transactions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    vault_id INTEGER NOT NULL,
    transaction_type TEXT NOT NULL, -- 'deposit', 'withdraw', 'compound'
    amount0 REAL DEFAULT 0.0,
    amount1 REAL DEFAULT 0.0,
    shares REAL DEFAULT 0.0,
    transaction_hash TEXT,
    status TEXT DEFAULT 'pending', -- 'pending', 'confirmed', 'failed'
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id),
    FOREIGN KEY (vault_id) REFERENCES vaults(id)
);

-- AI predictions
CREATE TABLE ai_predictions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    vault_id INTEGER NOT NULL,
    predicted_apy REAL NOT NULL,
    confidence_score REAL NOT NULL,
    prediction_horizon INTEGER NOT NULL, -- hours
    model_version TEXT DEFAULT 'v1',
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (vault_id) REFERENCES vaults(id)
);

-- Insert initial data
INSERT INTO vaults (address, name, symbol, pool_address, token0_address, token1_address, fee, lower_tick, upper_tick, total_supply) 
VALUES (
    '0x9f65606cd61b4ea79321eccae8f19d780cf60be2',
    'MANI X AI Vault',
    'MXV',
    '0x123456789abcdef',
    '0x0000000000000000000000000000000000003ad2', -- HBAR
    '0x456789abcdef123',                              -- USDC
    3000,
    -887220,
    887220,
    1000000.0
);