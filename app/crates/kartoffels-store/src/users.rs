use crate::{UserId, UserPublicKey};
use anyhow::Result;
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension};
use tracing::{debug, info, instrument};

#[derive(Debug)]
pub struct Users;

impl Users {
    pub fn new() -> Self {
        Self
    }

    // TODO handle deleted_at
    #[instrument(skip(self, db))]
    pub fn get_or_insert(
        &self,
        db: &mut Connection,
        key: &UserPublicKey,
    ) -> Result<UserId> {
        debug!("get_or_insert()");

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
            "insert into user (id, key, name, created_at) values (?, ?, ?, ?)",
            (id, key, name, Utc::now()),
        )?;

        Ok(id)
    }

    #[instrument(skip(self, db))]
    pub fn touch(&self, db: &mut Connection, id: UserId) -> Result<()> {
        debug!("touch()");

        db.execute(
            "update user set visited_at = ? where id = ?",
            (Utc::now(), id),
        )?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migrations;

    #[test]
    fn get_or_insert() {
        let target = Users::new();

        let mut db = {
            let mut db = Connection::open_in_memory().unwrap();

            migrations::run(&mut db).unwrap();

            db
        };

        let key1 = UserPublicKey::from_bytes(vec![1, 2, 3]);
        let key2 = UserPublicKey::from_bytes(vec![4, 5, 6]);

        let id1a = target.get_or_insert(&mut db, &key1).unwrap();
        let id1b = target.get_or_insert(&mut db, &key1).unwrap();

        let id2a = target.get_or_insert(&mut db, &key2).unwrap();
        let id2b = target.get_or_insert(&mut db, &key2).unwrap();

        assert_eq!(id1a, id1b);
        assert_eq!(id2a, id2b);
        assert_ne!(id1a, id2a);
    }
}
