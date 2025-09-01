use crate::{World, WorldEntry, WorldId};
use anyhow::{Result, anyhow};
use kartoffels_utils::Id;
use kartoffels_world::prelude::Config as WorldConfig;
use std::collections::{HashMap, hash_map};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::task;
use tracing::{Span, debug, info, info_span};

#[derive(Debug)]
pub(crate) struct Worlds {
    entries: HashMap<WorldId, Arc<WorldEntry>>,
    abandoned: (mpsc::Sender<WorldId>, mpsc::Receiver<WorldId>),
    test_id: u64,
}

impl Worlds {
    pub const MAX_WORLDS: usize = 128;

    pub fn new() -> Self {
        Self {
            entries: Default::default(),
            abandoned: mpsc::channel(32),
            test_id: 0,
        }
    }

    pub async fn create(
        &mut self,
        testing: bool,
        config: WorldConfig,
    ) -> Result<World> {
        debug!(?config, "creating world");

        if self.entries.len() >= Self::MAX_WORLDS {
            return Err(anyhow!("ouch, the server is currently overloaded"));
        }

        let (id, entry) = loop {
            let id = WorldId::new(if testing {
                Id::new({
                    self.test_id += 1;
                    self.test_id
                })
            } else {
                rand::random()
            });

            if let hash_map::Entry::Vacant(entry) = self.entries.entry(id) {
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

        let entry = entry.insert(Arc::new(WorldEntry {
            handle: handle.clone(),
        }));

        info!(?id, "world created");

        let mut world = World::new(id, entry.clone());

        world = world.on_abandoned(self.abandoned.0.clone());

        Ok(world)
    }

    pub async fn find(&self) -> Vec<World> {
        self.entries
            .iter()
            .map(|(id, entry)| World::new(*id, entry.clone()))
            .collect()
    }

    pub async fn gc(&mut self) {
        if let Some(id) = self.abandoned.1.recv().await
            && let Some(entry) = self.entries.remove(&id)
        {
            task::spawn(async move {
                _ = entry.handle.shutdown().await;

                info!(?id, "world collected");
            });
        }
    }
}
