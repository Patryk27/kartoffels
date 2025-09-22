mod ui;

pub use self::ui::*;
use kartoffels_database::Database;
use kartoffels_match::{Match, MatchMode, MatchTheme};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Matches {
    entries: Arc<Vec<Match>>,
}

impl Matches {
    pub fn new(db: Database) -> Self {
        let mut entries = Vec::new();

        for mode in MatchMode::all() {
            for theme in MatchTheme::all() {
                entries.push(Match::new(db.clone(), mode, theme));
            }
        }

        Self {
            entries: Arc::new(entries),
        }
    }
}
