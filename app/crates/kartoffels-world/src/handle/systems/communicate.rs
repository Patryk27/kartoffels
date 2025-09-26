use crate::{Clock, Msg, Shutdown, World};
use tokio::sync::mpsc::error::TryRecvError;
use tracing::{debug, warn};

pub fn communicate(world: &mut World) {
    world.fuel.tick(&world.clock);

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

            Msg::Shutdown { tx } => {
                world.shutdown = Some(Shutdown { tx: Some(tx) });
                return;
            }

            Msg::GetPolicy { tx } => {
                _ = tx.send(world.policy.clone());
            }

            Msg::SetPolicy { policy, tx } => {
                world.policy = policy;

                _ = tx.send(());
            }

            Msg::CreateBot { req, tx } => {
                _ = tx.send(world.bots.create(
                    &world.clock,
                    &mut world.events,
                    &world.map,
                    &world.objects,
                    &world.policy,
                    &mut world.rng,
                    &world.spawn,
                    req,
                ));
            }

            Msg::KillBot { id, reason, tx } => {
                if let Some(bot) = world.bots.alive.remove(id) {
                    world.kill_bot(bot, reason, None);
                }

                _ = tx.send(());
            }

            Msg::DeleteBot { id, tx } => {
                world.bots.remove(id);

                _ = tx.send(());
            }

            Msg::SetMap { map: new, tx } => {
                world.map = new;

                _ = tx.send(());
            }

            Msg::SetSpawn { pos, dir, tx } => {
                world.spawn.pos = pos;
                world.spawn.dir = dir;

                _ = tx.send(());
            }

            Msg::CreateObject { obj, pos, tx } => {
                _ = tx.send(world.objects.create(&mut world.rng, obj, pos));
            }

            Msg::DeleteObject { id, tx } => {
                _ = tx.send(world.objects.remove(id));
            }

            Msg::Reset { tx } => {
                world.bots = Default::default();
                world.clock = Default::default();
                world.map = Default::default();
                world.objects = Default::default();

                _ = tx.send(());
            }

            Msg::Overclock { clock, tx } => {
                world.clock = clock;

                _ = tx.send(());
            }
        }

        if let Clock::Manual { .. } = world.clock {
            break;
        }
    }
}
