use crate::{UserId, UserName, UserPublicKey};
use anyhow::Result;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use kartoffels_database::Database;
use rand::Rng;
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
    ) -> Result<(UserId, UserName)> {
        debug!("looking for user");

        let mut tx = self.db.begin().await?;

        let user: Option<(UserId, UserName)> =
            sqlx::query_as("select id, name from user where key = ?")
                .bind(key)
                .fetch_optional(tx.as_mut())
                .await?;

        if let Some(user) = user {
            return Ok(user);
        }

        // TODO handle duplicates
        let id: UserId = rand::thread_rng().r#gen();
        let name: UserName = rand::thread_rng().r#gen();

        info!(?id, ?name, "creating user");

        sqlx::query(
            "insert into user (id, key, name, created_at) \
             values (?, ?, ?, ?)",
        )
        .bind(id)
        .bind(key)
        .bind(&name)
        .bind(Timestamp::now().to_sqlx())
        .execute(tx.as_mut())
        .await?;

        tx.commit().await?;

        Ok((id, name))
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
        let key1 = UserPublicKey::random();
        let key2 = UserPublicKey::random();

        let id1a = target.get_or_insert(&key1).await.unwrap();
        let id1b = target.get_or_insert(&key1).await.unwrap();

        let id2a = target.get_or_insert(&key2).await.unwrap();
        let id2b = target.get_or_insert(&key2).await.unwrap();

        assert_eq!(id1a, id1b);
        assert_eq!(id2a, id2b);
        assert_ne!(id1a, id2a);
    }
}
