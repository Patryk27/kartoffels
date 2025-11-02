use super::{Event, EventEnvelope};
use crate::{BotId, ObjectId, World};
use anyhow::{Context, Result};
use tokio::sync::mpsc;

#[derive(Debug)]
pub struct EventStream {
    rx: mpsc::Receiver<EventEnvelope>,
    pending: Option<EventEnvelope>,
}

impl EventStream {
    pub(crate) fn new(rx: mpsc::Receiver<EventEnvelope>) -> Self {
        Self { rx, pending: None }
    }

    pub async fn next(&mut self) -> Result<EventEnvelope> {
        if let Some(event) = self.pending.take() {
            return Ok(event);
        }

        self.rx.recv().await.context(World::CRASHED)
    }

    pub async fn next_deployed_bot(&mut self) -> Result<BotId> {
        loop {
            if let Event::BotDeployed { id } = self.next().await?.event {
                return Ok(id);
            }
        }
    }

    pub async fn next_killed_bot(&mut self) -> Result<BotId> {
        loop {
            if let Event::BotKilled { id, .. } = self.next().await?.event {
                return Ok(id);
            }
        }
    }

    pub async fn next_dropped_object(&mut self) -> Result<ObjectId> {
        loop {
            if let Event::ObjectDropped { id } = self.next().await?.event {
                return Ok(id);
            }
        }
    }

    pub async fn sync(&mut self, ticks: u64) -> Result<()> {
        loop {
            let event = self.next().await?;

            if event.ticks > ticks {
                self.pending = Some(event);

                return Ok(());
            }
        }
    }
}
