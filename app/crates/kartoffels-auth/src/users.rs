use crate::{UserId, UserPublicKey, UserRole};
use anyhow::{Result, anyhow};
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
    pub async fn get_or_insert(
        &self,
        key: &UserPublicKey,
        create_if_missing: bool,
    ) -> Result<(UserId, UserRole)> {
        debug!("looking for user");

        let db = self.db.lock().await;

        let user: Option<(UserId, UserRole)> = db
            .query_one(
                "select id, role from user where key = ?",
                (key,),
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;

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

        db.execute(
            "insert into user (id, key, name, role, created_at) \
             values (?, ?, ?, ?, ?)",
            (id, key, name, role, Utc::now()),
        )?;

        Ok((id, role))
    }

    #[instrument(skip(self))]
    pub async fn touch(&self, id: UserId) -> Result<()> {
        debug!("updating user's visited-at");

        self.db.lock().await.execute(
            "update user set visited_at = ? where id = ?",
            (Utc::now(), id),
        )?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kartoffels_database::Database;
    use russh::keys::PublicKey;

    #[tokio::test]
    async fn get_or_insert() {
        let target = Users::new(Database::test());

        let key1 = {
            let key = "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQCJlEElEeswb/sgv/12HIyH3lxXYKYDHmJgqrTvrfgtQCQjFEQLvz75GI0RCzYkA85e5elQh7Hu/Mi1+mDpP6AW/j7qjLyoxrHPqVlUo6MLndTIulWtjFznFOvp5Vo8/eKhRw2H2frX5oxkABAtarXMfZJk23AoZprg84rnoLC7b22NDW0AodBeY08Zdoh3NxNW2fnM7Um/VAuzHSkdnCren4/gyME4b3aQdzZLCFLkDLrNs3/ToboIBF+7Yu28yfd/aFK1zbDSeO8fd7lzlQH4XrUvOhxr0ib9Gwsd0PzOPjHIaj7x0pNMxaCdrbISlJUwJcAvIrGg/ej7Lkd+vDmD";
            let key = PublicKey::from_openssh(key).unwrap();

            UserPublicKey::new(&key).unwrap()
        };

        let key2 = {
            let key = "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQDQeZQRsoke/JlGMUIAXLwsfq6BOWvsCwCJF5S8BRcgyqTHefdE1TXHskUmF9SWEKpyZYlEoTgtwtFet1eN/FDI31L6BPFoHpXIe8YBQn7U8rFj6AMTvimSLHQy4fJMDOoIO11faAu6eSSq/VDwHpkoU7ijLYbP5GBSDebrhjvTii7xWSgX1ZKxS74uDXY0Ai/kwrwH0KKajsIOKdnizRXMXRUIVyZITYodVlAgnwEOiN5F4penbWoEQjWlJyC/Y/FH3pDhuwR4Vh0QTHck1MG4zmNz+Dg1wwlay9FMvrjllfIL+mlEq1231+K4ixV0AkJcRDpyKVpD8oCc6w0jXtTt";
            let key = PublicKey::from_openssh(key).unwrap();

            UserPublicKey::new(&key).unwrap()
        };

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
