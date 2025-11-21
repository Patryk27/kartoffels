use anyhow::{Context, Result};
use kartoffels_auth::Auth;
use kartoffels_challenges::Challenges;
use kartoffels_config::Config;
use kartoffels_db::Database;
use kartoffels_matches::Matches;
use kartoffels_worlds::Worlds;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct System {
    pub auth: Auth,
    pub chls: Challenges,
    pub config: Config,
    pub matches: Matches,
    pub worlds: Worlds,
}

impl System {
    pub async fn new(store: Option<&Path>) -> Result<Self> {
        let db = Database::new(store)
            .await
            .context("couldn't initialize database")?;

        let worlds = Worlds::new(128);
        let auth = Auth::new(db.clone());
        let config = Config::new(db.clone());

        let chls = Challenges::new(db.clone(), worlds.clone())
            .await
            .context("couldn't create challenges")?;

        let matches = Matches::new(db.clone());

        Ok(Self {
            auth,
            chls,
            config,
            matches,
            worlds,
        })
    }
}
