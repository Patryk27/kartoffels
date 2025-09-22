use crate::{UserId, UserPublicKey, UserRole};
use anyhow::{Result, anyhow};
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use kartoffels_database::Database;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;
use tracing::{debug, info, instrument};

#[derive(Debug)]
pub struct Users {
    db: Database,
}

impl Users {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    // TODO handle deleted_at
    #[instrument(skip(self, key))]
    pub async fn get_or_insert(
        &self,
        key: &UserPublicKey,
        create_if_missing: bool,
    ) -> Result<(UserId, UserRole)> {
        debug!("looking for user");

        let mut tx = self.db.begin().await?;

        let user: Option<(UserId, UserRole)> =
            sqlx::query("select id, role from user where key = ?")
                .bind(key)
                .map(|row: SqliteRow| (row.get(0), row.get(1)))
                .fetch_optional(&mut *tx)
                .await?;

        if let Some((id, role)) = user {
            return Ok((id, role));
        }

        if !create_if_missing {
            return Err(anyhow!("user not found"));
        }

        let id = UserId::new();
        let name = format!("user-{id:?}"); // TODO use a dictionary randomizer
        let role = UserRole::default();

        info!(?id, ?name, "creating user");

        sqlx::query(
            "insert into user (id, key, name, role, created_at) \
             values (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(key)
        .bind(name)
        .bind(role)
        .bind(Timestamp::now().to_sqlx())
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok((id, role))
    }

    #[instrument(skip(self))]
    pub async fn touch(&self, id: UserId) -> Result<()> {
        debug!("updating user's visited-at");

        let mut db = self.db.acquire().await?;

        sqlx::query("update user set visited_at = ? where id = ?")
            .bind(Timestamp::now().to_sqlx())
            .bind(id)
            .execute(&mut *db)
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kartoffels_database::Database;

    #[tokio::test]
    async fn get_or_insert() {
        let target = Users::new(Database::test().await);
        let key1 = UserPublicKey::first();
        let key2 = UserPublicKey::second();

        assert_eq!(
            "user not found",
            target
                .get_or_insert(&key1, false)
                .await
                .unwrap_err()
                .to_string()
        );

        let id1a = target.get_or_insert(&key1, true).await.unwrap();
        let id1b = target.get_or_insert(&key1, true).await.unwrap();

        let id2a = target.get_or_insert(&key2, true).await.unwrap();
        let id2b = target.get_or_insert(&key2, true).await.unwrap();

        assert_eq!(id1a, id1b);
        assert_eq!(id2a, id2b);
        assert_ne!(id1a, id2a);
    }
}
