use anyhow::Result;
use sqlx::SqlitePool;
use sqlx::sqlite::{
    SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions,
};
use std::ops::Deref;
use std::path::Path;
use tracing::{info, instrument};

#[derive(Clone, Debug)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    #[instrument]
    pub async fn new(file: Option<&Path>) -> Result<Self> {
        info!("initializing");

        let opts = if let Some(file) = file {
            SqliteConnectOptions::new()
                .filename(file)
                .create_if_missing(true)
                .journal_mode(SqliteJournalMode::Wal)
                .foreign_keys(true)
        } else {
            SqliteConnectOptions::new()
                .in_memory(true)
                .foreign_keys(true)
        };

        let pool = if file.is_some() {
            SqlitePoolOptions::new()
                .max_connections(32)
                .connect_with(opts)
                .await?
        } else {
            // https://github.com/launchbadge/sqlx/issues/2510
            SqlitePoolOptions::new()
                .max_connections(1)
                .connect_with(opts)
                .await?
        };

        sqlx::migrate!().run(&pool).await?;

        Ok(Self { pool })
    }

    pub async fn test() -> Self {
        Self::new(None).await.unwrap()
    }
}

impl Deref for Database {
    type Target = SqlitePool;

    fn deref(&self) -> &Self::Target {
        &self.pool
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn smoke() {
        Database::test().await;
    }
}
