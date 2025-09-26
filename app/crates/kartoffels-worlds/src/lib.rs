mod world;

pub use self::world::*;
use anyhow::{Result, anyhow};
use kartoffels_world::prelude as w;
use std::collections::{HashMap, hash_map};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task;
use tracing::{Span, debug, info, info_span, instrument};

#[cfg(feature = "testing")]
use kartoffels_utils::Id;

#[derive(Clone, Debug)]
pub struct Worlds {
    state: Arc<Mutex<State>>,
}

impl Worlds {
    pub fn new(max_worlds: usize) -> Self {
        let state = Arc::new(Mutex::new(State {
            max_worlds,
            worlds: Default::default(),

            #[cfg(feature = "testing")]
            next_id: Id::new(1),
        }));

        Self { state }
    }

    pub fn config(&self) -> w::Config {
        #[cfg(feature = "testing")]
        return w::Config {
            clock: w::Clock::manual(),
            events: true,
            seed: Some(Default::default()),
            ..Default::default()
        };

        #[cfg(not(feature = "testing"))]
        w::Config {
            events: true,
            ..Default::default()
        }
    }

    // #[instrument(..)] <- skipping instrummentation here for more readable logs
    pub async fn create(&self, config: w::Config) -> Result<World> {
        let mut state = self.state.lock().await;

        debug!(?config, "creating world");

        if state.worlds.len() >= state.max_worlds {
            return Err(anyhow!("ouch, the server is currently overloaded"));
        }

        let (id, entry) = loop {
            #[cfg(feature = "testing")]
            let id = WorldId::new(state.next_id.fetch_inc());

            #[cfg(not(feature = "testing"))]
            let id = WorldId::new(rand::random());

            if let hash_map::Entry::Vacant(entry) = state.worlds.entry(id) {
                break (id, entry);
            }
        };

        let handle = {
            let span = Span::current();

            task::spawn_blocking(move || {
                let span = info_span!(parent: &span, "world", %id);
                let _span = span.entered();

                kartoffels_world::create(config)
            })
            .await?
        };

        let entry = entry.insert(handle.clone());

        info!(?id, "world created");

        let world = World::new(Some(id), entry.clone()).on_drop({
            let state = Arc::downgrade(&self.state);

            move |id| {
                if let Some(state) = state.upgrade() {
                    task::spawn(async move {
                        let _ = state
                            .lock()
                            .await
                            .worlds
                            .remove(&id)
                            .unwrap()
                            .shutdown()
                            .await;

                        info!(?id, "world destroyed");
                    });
                }
            }
        });

        Ok(world)
    }

    #[instrument(skip(self))]
    pub async fn list(&self) -> Vec<World> {
        self.state
            .lock()
            .await
            .worlds
            .iter()
            .map(|(id, entry)| World::new(Some(*id), entry.clone()))
            .collect()
    }
}

#[derive(Debug)]
struct State {
    max_worlds: usize,
    worlds: HashMap<WorldId, w::World>,

    #[cfg(feature = "testing")]
    next_id: Id,
}
