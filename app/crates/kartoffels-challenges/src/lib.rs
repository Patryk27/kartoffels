mod challenge;
mod challenges;
mod ui;

pub(crate) use self::challenge::*;
pub(crate) use self::challenges::*;
pub use self::ui::run;
use anyhow::{Context, Result};
use kartoffels_database::Database;
use kartoffels_worlds::Worlds;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Challenges {
    items: Arc<Vec<Challenge>>,
    worlds: Worlds,
}

impl Challenges {
    pub async fn new(db: Database, worlds: Worlds) -> Result<Self> {
        let items = {
            let mut items = Vec::new();

            for def in DEFS {
                items.push(
                    Challenge::new(db.clone(), def).await.with_context(
                        || format!("couldn't create challenge `{}`", def.id),
                    )?,
                );
            }

            Arc::new(items)
        };

        Ok(Self { items, worlds })
    }
}
