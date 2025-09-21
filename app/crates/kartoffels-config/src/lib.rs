use anyhow::{Context, Result};
use kartoffels_database::Database;
use serde::Serialize;
use serde::de::DeserializeOwned;
use sqlx::{Row, SqliteTransaction};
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
        let mut tx = self.db.begin().await?;

        if let Some(value) = Self::read(&mut tx, T::KEY).await? {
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
        let mut tx = self.db.begin().await?;

        if let Some(value) = Self::read(&mut tx, T::KEY).await? {
            Ok(Self::deserialize(&value)?)
        } else {
            let value = f()?;
            let value_str = Self::serialize(&value);

            Self::write(&mut tx, T::KEY, &value_str).await?;

            tx.commit().await?;

            Ok(value)
        }
    }

    #[instrument(skip(tx))]
    async fn read(
        tx: &mut SqliteTransaction<'_>,
        key: &str,
    ) -> Result<Option<String>> {
        debug!("reading config value");

        let row = sqlx::query("select value from config where key = ?")
            .bind(key)
            .fetch_optional(&mut **tx)
            .await?;

        Ok(row.map(|row| row.get(0)))
    }

    #[instrument(skip(tx, value))]
    async fn write(
        tx: &mut SqliteTransaction<'_>,
        key: &str,
        value: &str,
    ) -> Result<()> {
        debug!("writing config value");

        sqlx::query("insert into config (key, value) values (?, ?)")
            .bind(key)
            .bind(value)
            .execute(&mut **tx)
            .await?;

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

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Foo(String);

    impl Configurable for Foo {
        const KEY: &str = "foo";
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Bar(bool);

    impl Configurable for Bar {
        const KEY: &str = "bar";
    }

    #[tokio::test]
    async fn smoke() {
        let target = Config::new(Database::test().await, false);

        assert!(target.get::<Foo>().await.unwrap().is_none());
        assert!(target.get::<Bar>().await.unwrap().is_none());

        // ---

        let foo = target
            .get_or_insert(|| Ok(Foo("Hello!".into())))
            .await
            .unwrap();

        assert_eq!("Hello!", foo.0);

        // ---

        let foo = target
            .get_or_insert(|| Ok(Foo("World!".into())))
            .await
            .unwrap();

        assert_eq!("Hello!", foo.0);

        // ---

        assert!(target.get::<Bar>().await.unwrap().is_none());
    }
}
