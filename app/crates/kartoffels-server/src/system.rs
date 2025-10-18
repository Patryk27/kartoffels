use anyhow::{Context, Result};
use kartoffels_auth::Auth;
use kartoffels_challenges::Challenges;
use kartoffels_config::Config;
use kartoffels_database::Database;
use kartoffels_sandbox::Sandbox;
use kartoffels_tutorial::Tutorial;
use kartoffels_worlds::Worlds;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct System {
    pub auth: Auth,
    pub challenges: Challenges,
    pub config: Config,
    pub sandbox: Sandbox,
    pub tutorial: Tutorial,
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
        let challenges = Challenges::new(db.clone(), worlds.clone());
        let sandbox = Sandbox::new(worlds.clone());
        let tutorial = Tutorial::new(worlds.clone());

        Ok(Self {
            auth,
            challenges,
            config,
            sandbox,
            tutorial,
            worlds,
        })
    }
}
