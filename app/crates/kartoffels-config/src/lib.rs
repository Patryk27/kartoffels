use anyhow::{Context, Result};
use kartoffels_database::Database;
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tracing::{debug, instrument};

#[derive(Clone, Debug)]
pub struct Config {
    db: Database,
    testing: bool,
}

impl Config {
    pub fn new(db: Database, testing: bool) -> Self {
        Self { db, testing }
    }

    pub fn testing(&self) -> bool {
        self.testing
    }

    #[instrument(skip(self))]
    pub async fn get<T>(&self) -> Result<Option<T>>
    where
        T: Configurable,
    {
        let mut db = self.db.lock().await;

        if let Some(value) = Self::read(&mut db, T::KEY)? {
            Ok(Some(Self::deserialize(&value)?))
        } else {
            Ok(None)
        }
    }

    #[instrument(skip(self, f))]
    pub async fn get_or_insert<T>(
        &self,
        f: impl FnOnce() -> Result<T> + 'static,
    ) -> Result<T>
    where
        T: Configurable,
    {
        let mut db = self.db.lock().await;

        if let Some(value) = Self::read(&mut db, T::KEY)? {
            Ok(Self::deserialize(&value)?)
        } else {
            let value = f()?;
            let value_str = Self::serialize(&value);

            Self::write(&mut db, T::KEY, &value_str)?;

            Ok(value)
        }
    }

    #[instrument(skip(db))]
    fn read(db: &mut Connection, key: &str) -> Result<Option<String>> {
        debug!("reading config value");

        db.query_one("select value from config where key = ?", [key], |row| {
            row.get(0)
        })
        .optional()
        .map_err(Into::into)
    }

    #[instrument(skip(db, value))]
    fn write(db: &mut Connection, key: &str, value: &str) -> Result<()> {
        debug!("writing config value");

        db.execute(
            "insert into config (key, value) values (?, ?)",
            (key, value),
        )?;

        Ok(())
    }

    fn deserialize<T>(value: &str) -> Result<T>
    where
        T: Configurable,
    {
        serde_json::from_str(value).with_context(|| {
            format!("couldn't deserialize value for config key `{}`", T::KEY)
        })
    }

    fn serialize<T>(value: &T) -> String
    where
        T: Configurable,
    {
        serde_json::to_string(value).unwrap()
    }
}

pub trait Configurable
where
    Self: Serialize + DeserializeOwned + Send + Sync,
{
    const KEY: &str;
}
