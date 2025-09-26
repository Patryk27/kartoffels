mod ui;

pub use self::ui::*;
use jiff::SignedDuration;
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
        let mut jitter = SignedDuration::ZERO;

        for mode in MatchMode::all() {
            for theme in MatchTheme::all() {
                entries.push(Match::new(db.clone(), mode, theme, jitter));
                jitter += SignedDuration::new(60, 0);
            }
        }

        Self {
            entries: Arc::new(entries),
        }
    }
}
