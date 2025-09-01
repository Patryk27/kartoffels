mod arena;
mod cave;

pub use self::arena::*;
pub use self::cave::*;
use crate::{Map, MapBuilder};
use anyhow::Result;
use rand::RngCore;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Theme {
    Arena(ArenaTheme),
    Cave(CaveTheme),
}

impl Theme {
    pub async fn build(
        &self,
        rng: &mut impl RngCore,
        map: MapBuilder,
    ) -> Result<Map> {
        match self {
            Self::Arena(this) => this.build(rng, map).await,
            Self::Cave(this) => this.build(rng, map).await,
        }
    }
}
