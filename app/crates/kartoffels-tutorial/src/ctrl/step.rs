use anyhow::Result;
use glam::ivec2;
use kartoffels_world::prelude::{self as w, MapBuilder};
use kartoffels_world_ui::{ViewConfig, ViewCtrl};
use kartoffels_worlds::{World, Worlds};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

pub struct TutorialCtxt {
    pub view: ViewCtrl,
    pub world: World,
    pub events: w::EventStream,
    pub snapshots: w::SnapshotStream,
}

impl TutorialCtxt {
    pub async fn new(worlds: &Worlds, view: ViewCtrl) -> Result<Self> {
        view.set_config(ViewConfig {
            enabled: true,
            hero_mode: true,
            sync_pause: true,

            can_delete_bots: true,
            can_join_bots: false,
            can_kill_bots: false,
            can_overclock: false,
            can_pause: false,
            can_spawn_bots: false,
            can_upload_bots: true,
        })
        .await?;

        let map = {
            let mut rng = ChaCha8Rng::from_seed(Default::default());

            w::Arena::new(12)
                .build(&mut rng, MapBuilder::detached())
                .await
        };

        let world = worlds
            .create(w::Config {
                clock: w::Clock::Normal,
                map,
                policy: w::Policy {
                    allow_breakpoints: false,
                    auto_respawn: false,
                },
                ..worlds.config()
            })
            .await?;

        world.set_spawn(ivec2(12, 12), None).await?;
        view.visit(&world).await?;

        Ok(Self {
            events: world.events()?,
            snapshots: world.snapshots(),
            view,
            world,
        })
    }

    pub async fn sync(&mut self) -> Result<()> {
        self.view.sync(self.world.version()).await?;

        Ok(())
    }

    pub async fn delete_bots(&mut self) -> Result<()> {
        let snapshot = self.snapshots.next().await?;
        let ids: Vec<_> = snapshot.bots.iter().map(|bot| bot.id).collect();

        for id in &ids {
            self.world.delete_bot(*id).await?;
        }

        loop {
            let snapshot = self.snapshots.next().await?;

            if !snapshot.bots.has_any_of(&ids) {
                return Ok(());
            }
        }
    }
}
