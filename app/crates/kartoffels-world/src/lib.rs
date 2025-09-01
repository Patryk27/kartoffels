#![feature(cmp_minmax)]
#![feature(debug_closure_helpers)]
#![feature(duration_constructors)]
#![feature(if_let_guard)]
#![feature(type_alias_impl_trait)]
#![allow(clippy::result_unit_err)]
#![allow(clippy::too_many_arguments)]

mod bot;
mod bots;
mod clock;
mod config;
mod events;
mod handle;
mod lifecycle;
mod map;
mod object;
mod objects;
mod policy;
mod snapshots;
mod theme;
mod utils;

pub mod prelude {
    pub use crate::bot::{BotEvent, BotId};
    pub use crate::clock::Clock;
    pub use crate::config::{
        Config, EVENT_STREAM_CAPACITY, REQUEST_STREAM_CAPACITY,
    };
    pub use crate::events::{Event, EventEnvelope, EventStream};
    pub use crate::handle::{CreateBotRequest, Handle, Request};
    pub use crate::map::{Map, MapBuilder, Tile, TileKind};
    pub use crate::object::{Object, ObjectId, ObjectKind};
    pub use crate::policy::Policy;
    pub use crate::snapshots::{
        AliveBotSnapshot, AliveBotsSnapshot, BotSnapshot, BotsSnapshot,
        DeadBotSnapshot, DeadBotsSnapshot, ObjectsSnapshot, QueuedBotSnapshot,
        QueuedBotsSnapshot, Snapshot, SnapshotStream,
    };
    pub use crate::theme::{ArenaTheme, CaveTheme, Theme};
    pub use crate::utils::AbsDir;
}

pub(crate) use self::bot::*;
pub(crate) use self::bots::*;
pub(crate) use self::clock::*;
pub(crate) use self::config::*;
pub(crate) use self::events::*;
pub(crate) use self::handle::*;
pub(crate) use self::lifecycle::*;
pub(crate) use self::map::*;
pub(crate) use self::object::*;
pub(crate) use self::objects::*;
pub(crate) use self::policy::*;
pub(crate) use self::snapshots::*;
pub(crate) use self::theme::*;
pub(crate) use self::utils::*;
use ahash::AHashMap;
use futures_util::FutureExt;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::any::{Any, TypeId};
use std::ops::ControlFlow;
use std::thread;
use tokio::sync::{broadcast, mpsc, watch};
use tracing::{Span, info};

pub fn create(config: Config) -> Handle {
    let mut rng = config
        .seed
        .map(ChaCha8Rng::from_seed)
        .unwrap_or_else(ChaCha8Rng::from_entropy);

    let map = config
        .theme
        .as_ref()
        .map(|theme| {
            theme
                .build(&mut rng, MapBuilder::detached())
                .now_or_never()
                .unwrap()
                .unwrap()
        })
        .unwrap_or_default();

    let (tx, requests) = mpsc::channel(REQUEST_STREAM_CAPACITY);

    let events = config
        .events
        .then(|| broadcast::Sender::new(EVENT_STREAM_CAPACITY));

    let snapshots = watch::Sender::default();

    let mut world = {
        let events = Events {
            tx: events.clone(),
            pending: Default::default(),
        };

        let snapshots = Snapshots {
            tx: snapshots.clone(),
        };

        World::new(
            config.clock,
            events,
            map,
            config.policy,
            requests,
            rng,
            snapshots,
        )
    };

    let handle = Handle::new(SharedHandle {
        tx,
        events,
        snapshots,
    });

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

struct World {
    bots: Bots,
    clock: Clock,
    events: Events,
    fuel: Fuel,
    map: Map,
    metronome: Metronome,
    objects: Objects,
    paused: bool,
    policy: Policy,
    requests: mpsc::Receiver<(Span, Request)>,
    rng: ChaCha8Rng,
    shutdown: Option<Shutdown>,
    snapshots: Snapshots,
    spawn: Spawn,
    states: States,
}

impl World {
    fn new(
        clock: Clock,
        events: Events,
        map: Map,
        policy: Policy,
        requests: mpsc::Receiver<(Span, Request)>,
        rng: ChaCha8Rng,
        snapshots: Snapshots,
    ) -> Self {
        let metronome = clock.metronome();

        Self {
            bots: Default::default(),
            clock,
            events,
            fuel: Default::default(),
            map,
            metronome,
            objects: Default::default(),
            paused: Default::default(),
            policy,
            requests,
            rng,
            shutdown: Default::default(),
            snapshots,
            spawn: Default::default(),
            states: Default::default(),
        }
    }

    fn tick(&mut self) -> ControlFlow<(), ()> {
        handle::communicate(self);

        if !self.paused {
            bots::spawn(self);
            bots::tick(self);
        }

        snapshots::send(self);
        lifecycle::log(self);

        if let Some(shutdown) = self.shutdown.take() {
            if let Some(tx) = shutdown.tx {
                _ = tx.send(());
            }

            ControlFlow::Break(())
        } else {
            self.metronome.sleep(&self.clock);

            ControlFlow::Continue(())
        }
    }

    fn kill_bot(
        &mut self,
        killed: Box<AliveBot>,
        reason: String,
        killer: Option<BotId>,
    ) {
        self.bots.kill(
            &self.clock,
            &mut self.events,
            &self.policy,
            killed,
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
impl Default for World {
    fn default() -> Self {
        let (_, requests) = mpsc::channel(1);

        Self::new(
            Clock::default(),
            Events::default(),
            Map::default(),
            Policy::default(),
            requests,
            ChaCha8Rng::from_seed(Default::default()),
            Snapshots::default(),
        )
    }
}
