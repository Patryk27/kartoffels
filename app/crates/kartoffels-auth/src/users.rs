use crate::{UserId, UserPublicKey};
use anyhow::Result;
use chrono::Utc;
use kartoffels_database::Database;
use rusqlite::OptionalExtension;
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
    #[instrument(skip(self))]
    pub fn get_or_insert(&self, key: &UserPublicKey) -> Result<UserId> {
        debug!("get_or_insert()");

        self.db.with(|db| {
            let id: Option<UserId> = db
                .query_one("select id from user where key = ?", (key,), |row| {
                    row.get(0)
                })
                .optional()?;

            if let Some(id) = id {
                return Ok(id);
            }

            let id = UserId::new();
            let name = format!("user-{id:?}"); // TODO use a dictionary randomizer

            info!(?id, ?name, "creating user");

            db.execute(
                "insert into user (id, key, name, created_at) \
                 values (?, ?, ?, ?)",
                (id, key, name, Utc::now()),
            )?;

            Ok(id)
        })
    }

    #[instrument(skip(self))]
    pub fn touch(&self, id: UserId) -> Result<()> {
        debug!("touch()");

        self.db.with(|db| {
            db.execute(
                "update user set visited_at = ? where id = ?",
                (Utc::now(), id),
            )?;

            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kartoffels_database::Database;

    #[test]
    fn get_or_insert() {
        let target = Users::new(Database::test());

        let key1 = UserPublicKey::from_bytes(vec![1, 2, 3]);
        let key2 = UserPublicKey::from_bytes(vec![4, 5, 6]);

        let id1a = target.get_or_insert(&key1).unwrap();
        let id1b = target.get_or_insert(&key1).unwrap();

        let id2a = target.get_or_insert(&key2).unwrap();
        let id2b = target.get_or_insert(&key2).unwrap();

        assert_eq!(id1a, id1b);
        assert_eq!(id2a, id2b);
        assert_ne!(id1a, id2a);
    }
}
