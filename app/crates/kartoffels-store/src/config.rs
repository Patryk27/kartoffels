use anyhow::Result;
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tracing::{debug, instrument};

#[derive(Debug)]
pub struct Config;

impl Config {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self
    }

    #[instrument(skip(self, db))]
    pub fn get(
        &self,
        db: &mut Connection,
        key: &'static str,
    ) -> Result<Option<String>> {
        debug!("get()");

        db.query_one("select value from config where key = ?", [key], |row| {
            row.get(0)
        })
        .optional()
        .map_err(Into::into)
    }

    #[instrument(skip(self, db, value))]
    pub fn set(
        &self,
        db: &mut Connection,
        key: &'static str,
        value: &str,
    ) -> Result<()> {
        debug!("set()");

        db.execute(
            "insert into config (key, value) values (?, ?)",
            (key, &value),
        )?;

        Ok(())
    }

    #[instrument(skip(self, db, or_insert))]
    pub fn get_or_insert(
        &self,
        db: &mut Connection,
        key: &'static str,
        or_insert: impl FnOnce() -> Result<String>,
    ) -> Result<String> {
        debug!("get_or_insert()");

        if let Some(value) = self.get(db, key)? {
            Ok(value)
        } else {
            let value = or_insert()?;

            self.set(db, key, &value)?;

            Ok(value)
        }
    }
}

pub trait Configurable
where
    Self: Serialize + DeserializeOwned + Send + Sync,
{
    const KEY: &str;
}
