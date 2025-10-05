use crate::{Actor, Clock, EventStream, Msg, Shutdown};
use tokio::sync::mpsc::error::TryRecvError;
use tracing::{debug, warn};

pub fn process(world: &mut Actor) {
    world.fuel.tick(world.clock);

    loop {
        let msg = match world.clock {
            Clock::Manual { .. } => {
                if !world.fuel.is_empty() {
                    return;
                }

                world.msgs.blocking_recv().ok_or(TryRecvError::Disconnected)
            }

            _ => world.msgs.try_recv(),
        };

        let (span, msg) = match msg {
            Ok(msg) => msg,

            Err(TryRecvError::Empty) => {
                break;
            }

            Err(TryRecvError::Disconnected) => {
                warn!("world abandoned");
                world.shutdown = Some(Shutdown { tx: None });
                return;
            }
        };

        let _span = span.entered();

        debug!(?msg, "handling");

        match msg {
            Msg::Ping { tx } => {
                _ = tx.send(());
            }

            Msg::Tick { fuel, tx } => {
                world.fuel.set(fuel, tx);
            }

            Msg::Pause { tx } => {
                world.paused = true;

                _ = tx.send(());
            }

            Msg::Resume { tx } => {
                world.paused = false;

                _ = tx.send(());
            }

            Msg::Reset { tx } => {
                world.bots = Default::default();
                world.map = Default::default();
                world.objects = Default::default();
                world.scores = Default::default();

                _ = tx.send(());
            }

            Msg::Shutdown { tx } => {
                world.shutdown = Some(Shutdown { tx: Some(tx) });
                return;
            }

            Msg::Listen { tx } => {
                _ = tx.send(world.events.listen().map(EventStream::new));
            }

            Msg::SetCtrl { ctrl, tx } => {
                world.ctrl = ctrl;

                _ = tx.send(());
            }

            Msg::SetMap { map, tx } => {
                world.map = map;

                _ = tx.send(());
            }

            Msg::SetSpawn { pos, dir, tx } => {
                world.spawn.pos = pos;
                world.spawn.dir = dir;

                _ = tx.send(());
            }

            Msg::SetClock { clock, tx } => {
                world.clock = clock;

                _ = tx.send(());
            }

            Msg::CreateBot { req, tx } => {
                _ = tx.send(world.bots.create(
                    world.clock,
                    &mut world.events,
                    &world.map,
                    &world.objects,
                    &mut world.rng,
                    world.spawn,
                    world.ticks,
                    req,
                ));
            }

            Msg::KillBot { id, reason, tx } => {
                if let Some(bot) = world.bots.remove(id) {
                    world.kill_bot(bot, reason, None);
                }

                _ = tx.send(());
            }

            Msg::DeleteBot { id, tx } => {
                world.bots.remove(id);

                _ = tx.send(());
            }

            Msg::CreateObject { obj, pos, tx } => {
                _ = tx.send(world.objects.create(&mut world.rng, obj, pos));
            }

            Msg::DeleteObject { id, tx } => {
                _ = tx.send(world.objects.remove(id));
            }
        }

        if let Clock::Manual { .. } = world.clock {
            break;
        }
    }
}
