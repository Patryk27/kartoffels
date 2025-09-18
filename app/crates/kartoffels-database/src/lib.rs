#![feature(try_blocks)]

mod migrations;

use anyhow::{Context, Result};
use parking_lot::Mutex;
use rusqlite::Connection;
use std::path::Path;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Database {
    db: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn new(file: Option<&Path>) -> Result<Self> {
        let mut db = if let Some(file) = file {
            Connection::open(file)?
        } else {
            Connection::open_in_memory()?
        };

        migrations::run(&mut db).context("Couldn't migrate database")?;

        Ok(Self {
            db: Arc::new(Mutex::new(db)),
        })
    }

    pub fn test() -> Self {
        Self::new(None).unwrap()
    }

    pub fn with<T>(&self, f: impl FnOnce(&mut Connection) -> T) -> T {
        f(&mut *self.db.lock())
    }
}
