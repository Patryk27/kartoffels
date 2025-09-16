use anyhow::Result;
use glam::ivec2;
use kartoffels_board::{Board, Config};
use kartoffels_store::{Store, World};
use kartoffels_world::prelude::{self as w, MapBuilder};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

pub struct TutorialCtxt {
    pub game: Board,
    pub world: World,
    pub events: w::EventStream,
    pub snapshots: w::SnapshotStream,
}

impl TutorialCtxt {
    pub async fn new(store: &Store, game: Board) -> Result<Self> {
        game.set_config(Config {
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

        let world = store
            .create_world(
                "tutorial",
                w::Config {
                    clock: w::Clock::Normal,
                    map,
                    policy: w::Policy {
                        allow_breakpoints: false,
                        auto_respawn: false,
                        max_alive_bots: 16,
                        max_queued_bots: 16,
                    },
                    ..store.world_config()
                },
            )
            .await?;

        world.set_spawn(ivec2(12, 12), None).await?;
        game.visit(&world).await?;

        Ok(Self {
            events: world.events()?,
            snapshots: world.snapshots(),
            game,
            world,
        })
    }

    pub async fn sync(&mut self) -> Result<()> {
        self.game.sync(self.world.version()).await?;

        Ok(())
    }

    pub async fn delete_bots(&mut self) -> Result<()> {
        let snapshot = self.snapshots.next().await?;

        let alive_ids: Vec<_> =
            snapshot.bots.alive.iter().map(|bot| bot.id).collect();

        let dead_ids: Vec<_> = snapshot.bots.dead.ids().collect();

        for id in alive_ids.iter().chain(&dead_ids) {
            self.world.delete_bot(*id).await?;
        }

        loop {
            let snapshot = self.snapshots.next().await?;

            if !snapshot.bots.alive.has_any_of(&alive_ids)
                && !snapshot.bots.dead.has_any_of(&dead_ids)
            {
                return Ok(());
            }
        }
    }
}
