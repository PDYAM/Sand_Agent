//! PostgreSQL连接管理

use anyhow::Result;
use sqlx::PgPool;

pub struct PostgresManager {
    pool: PgPool,
}

impl PostgresManager {
    pub async fn new(url: &str) -> Result<Self> {
        let pool = PgPool::connect(url).await?;
        Ok(Self { pool })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}
