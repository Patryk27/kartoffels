mod systems;

pub use self::systems::*;
use crate::{
    AbsDir, BotId, Clock, EventEnvelope, EventStream, Map, Object, ObjectId,
    Policy, Snapshot, SnapshotStream,
};
use anyhow::{Context, Result, anyhow};
use derivative::Derivative;
use glam::IVec2;
use kartoffels_cpu::Firmware;
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tracing::Span;

#[derive(Clone, Derivative)]
#[derivative(Debug)]
pub struct Handle {
    shared: Arc<SharedHandle>,
}

impl Handle {
    pub(crate) const ERR: &str = "world has crashed";

    pub(crate) fn new(shared: SharedHandle) -> Self {
        Self {
            shared: Arc::new(shared),
        }
    }

    pub fn events(&self) -> Result<EventStream> {
        let events = self
            .shared
            .events
            .as_ref()
            .context("world doesn't have events enabled")?;

        Ok(EventStream::new(events))
    }

    pub fn snapshots(&self) -> SnapshotStream {
        SnapshotStream::new(&self.shared.snapshots)
    }

    pub fn version(&self) -> u64 {
        self.shared.snapshots.borrow().version
    }

    pub async fn ping(&self) -> Result<()> {
        self.send(|tx| Msg::Ping { tx }).await
    }

    pub async fn tick(&self, fuel: u32) -> Result<()> {
        self.send(|tx| Msg::Tick { fuel, tx }).await
    }

    pub async fn pause(&self) -> Result<()> {
        self.send(|tx| Msg::Pause { tx }).await
    }

    pub async fn resume(&self) -> Result<()> {
        self.send(|tx| Msg::Resume { tx }).await
    }

    pub async fn shutdown(&self) -> Result<()> {
        self.send(|tx| Msg::Shutdown { tx }).await
    }

    pub async fn policy(&self) -> Result<Policy> {
        self.send(|tx| Msg::GetPolicy { tx }).await
    }

    pub async fn set_policy(&self, policy: Policy) -> Result<()> {
        self.send(|tx| Msg::SetPolicy { policy, tx }).await
    }

    pub async fn create_bot(&self, req: CreateBot) -> Result<BotId> {
        self.send(|tx| Msg::CreateBot { req, tx }).await?
    }

    pub async fn kill_bot(
        &self,
        id: BotId,
        reason: impl ToString,
    ) -> Result<()> {
        self.send(|tx| Msg::KillBot {
            id,
            reason: reason.to_string(),
            tx,
        })
        .await
    }

    pub async fn delete_bot(&self, id: BotId) -> Result<()> {
        self.send(|tx| Msg::DeleteBot { id, tx }).await
    }

    pub async fn set_map(&self, map: Map) -> Result<()> {
        self.send(|tx| Msg::SetMap { map, tx }).await
    }

    pub async fn set_spawn(
        &self,
        pos: impl Into<Option<IVec2>>,
        dir: impl Into<Option<AbsDir>>,
    ) -> Result<()> {
        self.send(|tx| Msg::SetSpawn {
            pos: pos.into(),
            dir: dir.into(),
            tx,
        })
        .await
    }

    pub async fn create_object(
        &self,
        obj: Object,
        pos: impl Into<Option<IVec2>>,
    ) -> Result<ObjectId> {
        self.send(|tx| Msg::CreateObject {
            obj,
            pos: pos.into(),
            tx,
        })
        .await
    }

    pub async fn delete_object(&self, id: ObjectId) -> Result<Option<Object>> {
        self.send(|tx| Msg::DeleteObject { id, tx }).await
    }

    pub async fn overclock(&self, clock: Clock) -> Result<()> {
        self.send(|tx| Msg::Overclock { clock, tx }).await
    }

    pub async fn reset(&self) -> Result<()> {
        self.send(|tx| Msg::Reset { tx }).await
    }

    async fn send<T>(
        &self,
        req: impl FnOnce(oneshot::Sender<T>) -> Msg,
    ) -> Result<T> {
        let (tx, rx) = oneshot::channel();

        self.send_ex(req(tx)).await?;

        rx.await.context(Self::ERR)
    }

    async fn send_ex(&self, req: Msg) -> Result<()> {
        self.shared
            .tx
            .send((Span::current(), req))
            .await
            .map_err(|_| anyhow!("{}", Self::ERR))?;

        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct SharedHandle {
    pub tx: mpsc::Sender<(Span, Msg)>,
    pub events: Option<broadcast::Sender<EventEnvelope>>,
    pub snapshots: watch::Sender<Arc<Snapshot>>,
}

#[derive(Derivative)]
#[derivative(Debug)]
pub enum Msg {
    Ping {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    Tick {
        fuel: u32,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    Pause {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    Resume {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    Shutdown {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    GetPolicy {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Policy>,
    },

    SetPolicy {
        policy: Policy,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    CreateBot {
        req: CreateBot,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<BotId>>,
    },

    KillBot {
        id: BotId,
        reason: String,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    DeleteBot {
        id: BotId,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    SetMap {
        map: Map,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    SetSpawn {
        pos: Option<IVec2>,
        dir: Option<AbsDir>,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    CreateObject {
        obj: Object,
        pos: Option<IVec2>,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<ObjectId>,
    },

    DeleteObject {
        id: ObjectId,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Option<Object>>,
    },

    Overclock {
        clock: Clock,
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    Reset {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },
}

#[derive(Debug)]
pub struct CreateBot {
    pub fw: Firmware,
    pub id: Option<BotId>,
    pub pos: Option<IVec2>,
    pub dir: Option<AbsDir>,
    pub oneshot: bool,
}

impl CreateBot {
    pub fn new(fw: impl Into<Firmware>) -> Self {
        Self {
            fw: fw.into(),
            id: None,
            pos: None,
            dir: None,
            oneshot: false,
        }
    }

    pub fn with_id(mut self, id: impl Into<Option<BotId>>) -> Self {
        self.id = id.into();
        self
    }

    pub fn with_pos(mut self, pos: impl Into<Option<IVec2>>) -> Self {
        self.pos = pos.into();
        self
    }

    pub fn with_dir(mut self, dir: impl Into<Option<AbsDir>>) -> Self {
        self.dir = dir.into();
        self
    }

    pub fn with_oneshot(mut self) -> Self {
        self.oneshot = true;
        self
    }
}
