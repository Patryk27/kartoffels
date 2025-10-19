mod challenge;
mod challenges;
mod ui;

pub(crate) use self::challenge::*;
pub(crate) use self::challenges::*;
pub use self::ui::run;
use kartoffels_database::Database;
use kartoffels_worlds::Worlds;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Challenges {
    items: Arc<Vec<Challenge>>,
    worlds: Worlds,
}

impl Challenges {
    pub fn new(db: Database, worlds: Worlds) -> Self {
        let items = {
            let mut items = Vec::new();

            for def in DEFS {
                items.push(Challenge::new(db.clone(), def));
            }

            Arc::new(items)
        };

        Self { items, worlds }
    }
}
