use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension};
use tracing::{info, instrument};

#[rustfmt::skip]
const MIGRATIONS: &[&str] = &[
    include_str!("./migrations/v01-init.sql"),
];

#[instrument(skip(db))]
pub fn run(db: &mut Connection) -> Result<()> {
    let has: Option<usize> = db
        .query_one(
            "select 1
               from sqlite_master
              where type = 'table' and name = 'migration'",
            (),
            |row| row.get(0),
        )
        .optional()?;

    if has.is_none() {
        info!(
            "this seems to be a fresh database, creating the migrations table"
        );

        db.execute("create table migration (version int primary key)", ())?;
    }

    for (idx, src) in MIGRATIONS.iter().enumerate() {
        let idx = idx + 1;

        let has: Option<usize> = db
            .query_one(
                "select 1 from migration where version = ?",
                [idx],
                |row| row.get(0),
            )
            .optional()?;

        if has.is_some() {
            continue;
        }

        info!(?idx, "running migration");

        let result: Result<()> = try {
            let tx = db.transaction()?;

            tx.execute_batch(src)?;
            tx.execute("insert into migration (version) values (?)", (idx,))?;
            tx.commit()?;
        };

        result.with_context(|| format!("couldn't run migration #{idx}"))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke() {
        let mut db = Connection::open_in_memory().unwrap();

        run(&mut db).unwrap();

        db.execute(
            "insert into config (key, value) values ('hello', 'world')",
            (),
        )
        .unwrap();

        run(&mut db).unwrap();

        let actual: String = db
            .query_one("select value from config", (), |row| row.get(0))
            .unwrap();

        assert_eq!("world", actual);
    }
}
