pub mod ui;

use anyhow::{Context, Result};
use jiff::SignedDuration;
use kartoffels_database::Database;
use kartoffels_match::{Match, MatchConfig, MatchMode, MatchTheme};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Matches {
    matches: Arc<Vec<Match>>,
}

impl Matches {
    pub fn new(db: Database) -> Self {
        let mut matches = Vec::new();
        let mut jitter = SignedDuration::ZERO;

        for mode in MatchMode::all() {
            for theme in MatchTheme::all() {
                matches.push(Match::new(
                    db.clone(),
                    MatchConfig::new(mode, theme, jitter),
                ));

                jitter += SignedDuration::new(60, 0);
            }
        }

        Self {
            matches: Arc::new(matches),
        }
    }

    pub async fn ping(&self) -> Result<()> {
        for mat in self.matches.iter() {
            mat.ping().await.with_context(|| {
                format!("couldn't ping match `{:?}`", mat.id())
            })?;
        }

        Ok(())
    }
}
