use sqlx::{SqlitePool, Row};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    pub id: Option<i64>,
    pub wallet_address: String,
    pub hedera_account_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Vault {
    pub id: Option<i64>,
    pub address: String,
    pub name: String,
    pub symbol: String,
    pub pool_address: String,
    pub token0_address: String,
    pub token1_address: String,
    pub fee: i32,
    pub lower_tick: i32,
    pub upper_tick: i32,
    pub is_active: bool,
    pub total_supply: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserPosition {
    pub id: Option<i64>,
    pub user_id: i64,
    pub vault_id: i64,
    pub shares: f64,
    pub amount0_deposited: f64,
    pub amount1_deposited: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PriceHistory {
    pub id: Option<i64>,
    pub token_address: String,
    pub price_usd: f64,
    pub timestamp: DateTime<Utc>,
    pub source: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct YieldHistory {
    pub id: Option<i64>,
    pub vault_id: i64,
    pub apy: f64,
    pub tvl0: f64,
    pub tvl1: f64,
    pub fees_earned0: f64,
    pub fees_earned1: f64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Transaction {
    pub id: Option<i64>,
    pub user_id: i64,
    pub vault_id: i64,
    pub transaction_type: String,
    pub amount0: f64,
    pub amount1: f64,
    pub shares: f64,
    pub transaction_hash: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        let pool = SqlitePool::connect(database_url).await?;
        
        // Run migrations
        sqlx::migrate!("./migrations").run(&pool).await?;
        
        Ok(Database { pool })
    }

    // User operations
    pub async fn create_user(&self, wallet_address: &str, hedera_account_id: Option<&str>) -> Result<User, sqlx::Error> {
        let row = sqlx::query!(
            "INSERT INTO users (wallet_address, hedera_account_id) VALUES (?, ?) RETURNING *",
            wallet_address,
            hedera_account_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(User {
            id: Some(row.id),
            wallet_address: row.wallet_address,
            hedera_account_id: row.hedera_account_id,
            created_at: DateTime::parse_from_rfc3339(&row.created_at.unwrap_or_default())
                .unwrap_or_default()
                .with_timezone(&Utc),
            updated_at: DateTime::parse_from_rfc3339(&row.updated_at.unwrap_or_default())
                .unwrap_or_default()
                .with_timezone(&Utc),
        })
    }

    pub async fn get_user_by_wallet(&self, wallet_address: &str) -> Result<Option<User>, sqlx::Error> {
        let row = sqlx::query!(
            "SELECT * FROM users WHERE wallet_address = ?",
            wallet_address
        )
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(User {
                id: Some(row.id),
                wallet_address: row.wallet_address,
                hedera_account_id: row.hedera_account_id,
                created_at: DateTime::parse_from_rfc3339(&row.created_at.unwrap_or_default())
                    .unwrap_or_default()
                    .with_timezone(&Utc),
                updated_at: DateTime::parse_from_rfc3339(&row.updated_at.unwrap_or_default())
                    .unwrap_or_default()
                    .with_timezone(&Utc),
            })),
            None => Ok(None),
        }
    }

    // Vault operations
    pub async fn get_all_vaults(&self) -> Result<Vec<Vault>, sqlx::Error> {
        let rows = sqlx::query!("SELECT * FROM vaults WHERE is_active = TRUE")
            .fetch_all(&self.pool)
            .await?;

        let mut vaults = Vec::new();
        for row in rows {
            vaults.push(Vault {
                id: Some(row.id),
                address: row.address,
                name: row.name,
                symbol: row.symbol,
                pool_address: row.pool_address,
                token0_address: row.token0_address,
                token1_address: row.token1_address,
                fee: row.fee,
                lower_tick: row.lower_tick,
                upper_tick: row.upper_tick,
                is_active: row.is_active,
                total_supply: row.total_supply,
                created_at: DateTime::parse_from_rfc3339(&row.created_at.unwrap_or_default())
                    .unwrap_or_default()
                    .with_timezone(&Utc),
                updated_at: DateTime::parse_from_rfc3339(&row.updated_at.unwrap_or_default())
                    .unwrap_or_default()
                    .with_timezone(&Utc),
            });
        }

        Ok(vaults)
    }

    // Price operations
    pub async fn save_price(&self, token_address: &str, price_usd: f64, source: &str) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO price_history (token_address, price_usd, source) VALUES (?, ?, ?)",
            token_address,
            price_usd,
            source
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_latest_price(&self, token_address: &str) -> Result<Option<f64>, sqlx::Error> {
        let row = sqlx::query!(
            "SELECT price_usd FROM price_history WHERE token_address = ? ORDER BY timestamp DESC LIMIT 1",
            token_address
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.price_usd))
    }

    // Yield operations
    pub async fn save_yield_data(&self, vault_id: i64, apy: f64, tvl0: f64, tvl1: f64, fees0: f64, fees1: f64) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO yield_history (vault_id, apy, tvl0, tvl1, fees_earned0, fees_earned1) VALUES (?, ?, ?, ?, ?, ?)",
            vault_id,
            apy,
            tvl0,
            tvl1,
            fees0,
            fees1
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}