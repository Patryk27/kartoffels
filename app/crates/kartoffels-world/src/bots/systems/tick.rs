use crate::{BotBody, Event, World};
use kartoffels_cpu::TickError;

pub fn tick(world: &mut World) {
    let mut idx = 0;
    let cap = world.bots.capacity();

    while idx < cap {
        let Some(mut bot) = world.bots.begin(idx) else {
            idx += 1;
            continue;
        };

        let id = bot.id;
        let pos = bot.pos;
        let mut ticks = world.clock.ticks();

        let bot = loop {
            if ticks == 0 {
                break Some(bot);
            }

            match bot.tick(world) {
                Ok(()) => {
                    if bot.pos == BotBody::FELL_INTO_VOID {
                        world.kill_bot(bot, "fell into the void".into(), None);
                        break None;
                    } else {
                        ticks -= 1;
                        continue;
                    }
                }

                Err(TickError::GotEbreak) => {
                    if world.policy.allow_breakpoints {
                        bot.events.add(&world.clock, "reached a breakpoint");
                        world.events.add(Event::BotReachedBreakpoint { id });
                        world.paused = true;
                    }
                }

                Err(err) => {
                    world.kill_bot(
                        bot,
                        format!("firmware crashed: {err}"),
                        None,
                    );

                    break None;
                }
            };
        };

        world.bots.commit(idx, id, pos, bot);
        idx += 1;
    }
}
