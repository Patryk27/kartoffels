#![feature(cmp_minmax)]
#![feature(debug_closure_helpers)]
#![feature(if_let_guard)]
#![allow(clippy::result_unit_err)]
#![allow(clippy::too_many_arguments)]

mod bot;
mod bots;
mod clock;
mod config;
mod ctrl;
mod events;
mod lifecycle;
mod map;
mod msg;
mod object;
mod objects;
mod policy;
mod scores;
mod snapshots;
mod spawn;
mod themes;
mod tile;
mod utils;

pub mod prelude {
    pub use crate::World;
    pub use crate::bot::{BotEvent, BotHash, BotId, BotName};
    pub use crate::clock::Clock;
    pub use crate::config::Config;
    pub use crate::ctrl::*;
    pub use crate::events::{Event, EventEnvelope, EventStream};
    pub use crate::map::{Map, MapBuilder};
    pub use crate::msg::CreateBot;
    pub use crate::object::{Object, ObjectId, ObjectKind};
    pub use crate::policy::Policy;
    pub use crate::snapshots::{
        BotSnapshot, BotsSnapshot, ObjectsSnapshot, Snapshot, SnapshotStream,
    };
    pub use crate::themes::{Arena, Cave};
    pub use crate::tile::{Tile, TileKind};
    pub use crate::utils::{AbsDir, Ticks};
}

pub(crate) use self::bot::*;
pub(crate) use self::bots::*;
pub(crate) use self::clock::*;
pub(crate) use self::config::*;
pub(crate) use self::ctrl::*;
pub(crate) use self::events::*;
pub(crate) use self::lifecycle::*;
pub(crate) use self::map::*;
pub(crate) use self::msg::*;
pub(crate) use self::object::*;
pub(crate) use self::objects::*;
pub(crate) use self::policy::*;
pub(crate) use self::scores::*;
pub(crate) use self::snapshots::*;
pub(crate) use self::spawn::*;
pub(crate) use self::tile::*;
pub(crate) use self::utils::*;
use ahash::AHashMap;
use anyhow::{Context, Result, anyhow};
use glam::IVec2;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::any::{Any, TypeId};
use std::ops::ControlFlow;
use std::sync::Arc;
use std::thread;
use tokio::sync::{mpsc, oneshot, watch};
use tracing::{Span, info};

#[derive(Clone, Debug)]
pub struct World {
    msgs: mpsc::Sender<(Span, Msg)>,
    snapshots: watch::Sender<Arc<Snapshot>>,
}

impl World {
    const CRASHED: &str = "world has crashed";

    pub fn new(config: Config) -> Self {
        let rng = config
            .seed
            .map(ChaCha8Rng::from_seed)
            .unwrap_or_else(ChaCha8Rng::from_entropy);

        let (tx, rx) = mpsc::channel(MSG_STREAM_CAPACITY);
        let snapshots = watch::Sender::default();

        let mut world = {
            let ctrl = config.ctrl.unwrap_or_else(|| Box::new(NoopCtrl));

            let snapshots = Snapshots {
                tx: snapshots.clone(),
            };

            Actor::new(
                config.clock,
                ctrl,
                config.map,
                rx,
                config.policy,
                rng,
                snapshots,
            )
        };

        let handle = Self {
            msgs: tx,
            snapshots,
        };
        let span = Span::current();

        thread::spawn(move || {
            let _span = span.entered();

            info!("ready");

            loop {
                if world.tick().is_break() {
                    break;
                }
            }

            info!("shut down");
        });

        handle
    }

    pub fn snapshot(&self) -> Arc<Snapshot> {
        self.snapshots.borrow().clone()
    }

    pub fn snapshots(&self) -> SnapshotStream {
        SnapshotStream::new(&self.snapshots)
    }

    pub fn ticks(&self) -> u64 {
        self.snapshots.borrow().ticks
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

    pub async fn reset(&self) -> Result<()> {
        self.send(|tx| Msg::Reset { tx }).await
    }

    pub async fn shutdown(&self) -> Result<()> {
        self.send(|tx| Msg::Shutdown { tx }).await
    }

    pub async fn listen(&self) -> Result<EventStream> {
        self.send(|tx| Msg::Listen { tx }).await?
    }

    pub async fn set_ctrl(&self, ctrl: impl Ctrl + 'static) -> Result<()> {
        self.send(|tx| Msg::SetCtrl {
            ctrl: Box::new(ctrl),
            tx,
        })
        .await
    }

    pub async fn set_clock(&self, clock: Clock) -> Result<()> {
        self.send(|tx| Msg::SetClock { clock, tx }).await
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

    async fn send<T>(
        &self,
        req: impl FnOnce(oneshot::Sender<T>) -> Msg,
    ) -> Result<T> {
        let (tx, rx) = oneshot::channel();

        self.send_ex(req(tx)).await?;

        rx.await.context(Self::CRASHED)
    }

    async fn send_ex(&self, req: Msg) -> Result<()> {
        self.msgs
            .send((Span::current(), req))
            .await
            .map_err(|_| anyhow!("{}", Self::CRASHED))?;

        Ok(())
    }
}

#[derive(Default)]
struct States {
    map: AHashMap<TypeId, Box<dyn Any + Send>>,
}

impl States {
    fn get_mut<T>(&mut self) -> &mut T
    where
        T: Any + Send + Default,
    {
        self.map
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(T::default()))
            .downcast_mut()
            .unwrap()
    }
}

struct Actor {
    bots: Bots,
    clock: Clock,
    ctrl: Box<dyn Ctrl>,
    events: Events,
    fuel: Fuel,
    map: Map,
    metronome: Metronome,
    msgs: mpsc::Receiver<(Span, Msg)>,
    objects: Objects,
    paused: bool,
    policy: Policy,
    rng: ChaCha8Rng,
    scores: Scores,
    shutdown: Option<Shutdown>,
    snapshots: Snapshots,
    spawn: Spawn,
    states: States,
    ticks: u64,
}

impl Actor {
    fn new(
        clock: Clock,
        ctrl: Box<dyn Ctrl>,
        map: Map,
        msgs: mpsc::Receiver<(Span, Msg)>,
        policy: Policy,
        rng: ChaCha8Rng,
        snapshots: Snapshots,
    ) -> Self {
        let metronome = clock.metronome();

        Self {
            bots: Default::default(),
            clock,
            ctrl,
            events: Default::default(),
            fuel: Default::default(),
            map,
            metronome,
            msgs,
            objects: Default::default(),
            paused: Default::default(),
            policy,
            rng,
            scores: Default::default(),
            shutdown: Default::default(),
            snapshots,
            spawn: Default::default(),
            states: Default::default(),
            ticks: Default::default(),
        }
    }

    fn tick(&mut self) -> ControlFlow<(), ()> {
        self.ticks += self.clock.ticks() as u64;

        msg::process(self);

        if !self.paused {
            bots::respawn(self);
            bots::tick(self);
        }

        snapshots::send(self);
        events::handle(self);
        lifecycle::log(self);
        lifecycle::sleep(self)
    }

    fn emit(&mut self, event: Event) {
        self.events.add(self.ticks, event);
    }

    fn kill_bot(
        &mut self,
        bot: Box<Bot>,
        reason: String,
        killer: Option<BotId>,
    ) {
        self.bots.kill(
            self.clock,
            &mut self.events,
            &self.policy,
            self.ticks,
            bot,
            reason,
            killer,
        );
    }

    fn cooldown(&mut self, base: u32) -> u32 {
        #[cfg(test)]
        let off = 0;

        #[cfg(not(test))]
        let off = base / 10;

        let min = base - off;
        let max = base + off;

        self.rng.gen_range(min..=max)
    }
}

#[cfg(test)]
impl Default for Actor {
    fn default() -> Self {
        let (_, rx) = mpsc::channel(1);

        Self::new(
            Clock::default(),
            Box::new(NoopCtrl),
            Map::default(),
            rx,
            Policy::default(),
            ChaCha8Rng::from_seed(Default::default()),
            Snapshots::default(),
        )
    }
}
