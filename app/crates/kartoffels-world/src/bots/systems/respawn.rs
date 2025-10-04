use crate::{Actor, Event};
use std::mem;
use tracing::debug;

pub fn respawn(world: &mut Actor) {
    if world.bots.to_respawn.is_empty() {
        return;
    }

    for mut bot in mem::take(&mut world.bots.to_respawn) {
        let spawnpoint = world.spawn.get(
            &world.bots,
            &world.map,
            &world.objects,
            &mut world.rng,
            None,
            None,
        );

        match spawnpoint {
            Some((pos, dir)) => {
                bot.pos = pos;
                bot.dir = dir;

                world.events.add(Event::BotDeployed { id: bot.id });
                bot.events.add(world.clock, "redeployed");
                world.bots.add(bot).unwrap();
            }

            None => {
                debug!(
                    id=?bot.id,
                    "couldn't respawn bot: couldn't determine bot's spawn point"
                );
            }
        }
    }
}
