use anyhow::Result;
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
    pub fn new(store: Option<&Path>) -> Result<Self> {
        let db = Database::new(store)?;
        let auth = Auth::new(db.clone());
        let config = Config::new(db.clone(), false);
        let matches = Matches::new(db);
        let worlds = Worlds::new(&config, 128);

        Ok(Self {
            auth,
            config,
            matches,
            worlds,
        })
    }
}
