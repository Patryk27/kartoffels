mod acc {
    use super::*;

    mod bots;
    mod meta;
}

use anyhow::Result;
use futures_util::FutureExt;
use glam::{ivec2, uvec2};
use kartoffels_prefabs::*;
use kartoffels_utils::*;
use kartoffels_world::prelude::*;
use pretty_assertions as pa;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::path::Path;
use std::sync::mpsc;

#[tokio::test]
async fn smoke() {
    struct SmokeCtrl {
        tx: mpsc::Sender<EventEnvelope>,
    }

    impl Ctrl for SmokeCtrl {
        fn handle(
            &mut self,
            _: &mut WorldMut,
            event: EventEnvelope,
        ) -> Result<()> {
            _ = self.tx.send(event);

            Ok(())
        }
    }

    let (tx, rx) = mpsc::channel();

    let world = World::new(Config {
        ctrl: Some(Box::new(SmokeCtrl { tx })),
        ..config()
    });

    let mut asserter = asserter("smoke");

    // ---

    for _ in 0..16 {
        world.create_bot(CreateBot::new(&*ROBERTO)).await.unwrap();
    }

    world.assert(&mut asserter, "1.md");
    world.assert_json(&mut asserter, "1.json");

    // ---

    world.tick(256_000).await.unwrap();

    world.assert(&mut asserter, "2.md");
    world.assert_json(&mut asserter, "2.json");

    // ---

    world.shutdown().await.unwrap();

    let events: Vec<_> = rx.iter().collect();
    let events = serde_json::to_string_pretty(&events).unwrap();

    asserter.assert("2.events.json", events);
}

fn config() -> Config {
    let mut rng = ChaCha8Rng::from_seed(Default::default());

    let map = Arena::new(12)
        .build(&mut rng, MapBuilder::detached())
        .now_or_never()
        .unwrap();

    Config {
        clock: Clock::manual(),
        ctrl: None,
        map,
        policy: Policy {
            breakpoints: true,
            respawn: true,
        },
        seed: Some(Default::default()),
    }
}

fn asserter(test: &str) -> Asserter {
    Asserter::new(Path::new("tests").join("acc").join(test))
}

trait WorldExt {
    fn assert(&self, asserter: &mut Asserter, file: &str);
    fn assert_json(&self, asserter: &mut Asserter, file: &str);
}

impl WorldExt for World {
    fn assert(&self, asserter: &mut Asserter, file: &str) {
        let actual = self.snapshot();
        let actual = format!("{}\n", actual.to_string().trim_end());

        asserter.assert(file, actual);
    }

    fn assert_json(&self, asserter: &mut Asserter, file: &str) {
        let actual = self.snapshot();
        let actual = serde_json::to_string_pretty(&actual).unwrap();

        asserter.assert(file, actual);
    }
}
