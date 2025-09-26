use anyhow::{Context, Result};
use kartoffels_auth::Auth;
use kartoffels_config::Config;
use kartoffels_database::Database;
use kartoffels_matches::Matches;
use kartoffels_worlds::Worlds;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct System {
    pub auth: Auth,
    pub config: Config,
    pub matches: Matches,
    pub worlds: Worlds,
}

impl System {
    pub async fn new(store: Option<&Path>) -> Result<Self> {
        let db = Database::new(store)
            .await
            .context("couldn't initialize database")?;

        let auth = Auth::new(db.clone());
        let config = Config::new(db.clone());
        let matches = Matches::new(db);
        let worlds = Worlds::new(128);

        Ok(Self {
            auth,
            config,
            matches,
            worlds,
        })
    }

    pub async fn ping(&self) -> Result<()> {
        self.matches.ping().await.context("couldn't ping matches")?;

        Ok(())
    }
}
