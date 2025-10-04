use anyhow::Result;
use glam::uvec2;
use kartoffels_world::prelude::{Arena, Cave, MapBuilder, World};
use rand::RngCore;
use sqlx::prelude::Type;
use termwiz::input::KeyCode;
use tracing::{info, instrument};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Type)]
#[sqlx(rename_all = "kebab-case")]
pub enum MatchTheme {
    Arena,
    Cave,
}

impl MatchTheme {
    pub fn all() -> impl Iterator<Item = Self> {
        [Self::Cave].into_iter()
        // [Self::Arena, Self::Cave].into_iter()
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Arena => "arena",
            Self::Cave => "cave",
        }
    }

    pub fn key(&self) -> KeyCode {
        KeyCode::Char(match self {
            Self::Arena => 'a',
            Self::Cave => 'c',
        })
    }

    #[instrument(skip(rng, world))]
    pub(crate) async fn init(
        &self,
        rng: &mut impl RngCore,
        world: &World,
    ) -> Result<()> {
        info!("initializing world");

        let map = match self {
            MatchTheme::Arena => {
                Arena::new(64).build(rng, MapBuilder::detached()).await
            }

            MatchTheme::Cave => {
                Cave::new(uvec2(128, 64))
                    .build(rng, MapBuilder::detached())
                    .await
            }
        };

        world.reset().await?;
        world.set_map(map).await?;

        Ok(())
    }
}
