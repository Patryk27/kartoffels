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
pub struct Worlds {
    entries: HashMap<WorldId, Arc<WorldEntry>>,
    abandoned: (mpsc::Sender<WorldId>, mpsc::Receiver<WorldId>),
    next_id: Option<u64>,
}

impl Worlds {
    pub const MAX_WORLDS: usize = 128;

    pub fn new(testing: bool) -> Self {
        Self {
            entries: Default::default(),
            abandoned: mpsc::channel(32),
            next_id: testing.then_some(0),
        }
    }

    pub async fn create(
        &mut self,
        name: String,
        config: WorldConfig,
    ) -> Result<World> {
        debug!(?config, "creating world");

        if self.entries.len() >= Self::MAX_WORLDS {
            return Err(anyhow!("ouch, the server is currently overloaded"));
        }

        let (id, entry) = loop {
            let id = WorldId::new(
                self.next_id
                    .as_mut()
                    .map(|id| {
                        *id += 1;
                        Id::new(*id)
                    })
                    .unwrap_or_else(rand::random),
            );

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
            name,
            handle: handle.clone(),
        }));

        info!(?id, "world created");

        let mut world = World::new(id, entry.clone());

        world = world.on_abandoned(self.abandoned.0.clone());

        Ok(world)
    }

    pub async fn find(&self, name: Option<String>) -> Vec<World> {
        self.entries
            .iter()
            .filter(|(_, entry)| {
                name.as_ref().is_none_or(|name| *name == entry.name)
            })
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
