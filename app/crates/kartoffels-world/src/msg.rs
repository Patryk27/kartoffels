mod systems;

pub use self::systems::*;
use crate::{AbsDir, BotId, Clock, Ctrl, EventStream, Map, Object, ObjectId};
use anyhow::Result;
use derivative::Derivative;
use glam::IVec2;
use kartoffels_cpu::Firmware;
use tokio::sync::oneshot;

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

    Reset {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    Shutdown {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<()>,
    },

    Listen {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<EventStream>>,
    },

    SetCtrl {
        #[derivative(Debug = "ignore")]
        ctrl: Box<dyn Ctrl>,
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

    SetClock {
        clock: Clock,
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
