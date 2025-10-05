mod stream;
mod systems;

pub use self::stream::*;
pub use self::systems::*;
use crate::{BotId, EVENT_STREAM_CAPACITY, ObjectId};
use anyhow::{Result, anyhow};
use glam::IVec2;
use serde::Serialize;
use tokio::sync::mpsc;

#[derive(Debug, Default)]
pub struct Events {
    pending: Vec<EventEnvelope>,
    listeners: Vec<mpsc::Sender<EventEnvelope>>,
}

impl Events {
    pub fn add(&mut self, ticks: u64, event: Event) {
        let event = EventEnvelope { event, ticks };

        self.pending.push(event);

        self.listeners
            .extract_if(.., |tx| tx.blocking_send(event).is_err())
            .for_each(drop);
    }

    pub fn listen(&mut self) -> Result<mpsc::Receiver<EventEnvelope>> {
        if self.listeners.len() >= 32 {
            return Err(anyhow!("too many listeners attached"));
        }

        let (tx, rx) = mpsc::channel(EVENT_STREAM_CAPACITY);

        self.listeners.push(tx);

        Ok(rx)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "type", content = "body")]
pub enum Event {
    BotDeployed { id: BotId },
    BotKilled { id: BotId, by: Option<BotId> },
    BotMoved { id: BotId, at: IVec2 },
    BotReachedBreakpoint { id: BotId },
    ObjectDropped { id: ObjectId },
    ObjectPicked { id: ObjectId },
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct EventEnvelope {
    pub ticks: u64,
    pub event: Event,
}
