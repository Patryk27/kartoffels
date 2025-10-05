use crate::{Actor, WorldMut};
use anyhow::Context;

pub fn handle(world: &mut Actor) {
    let ctrl = &mut world.ctrl;
    let events = &mut world.events;

    let mut world = WorldMut {
        scores: &mut world.scores,
    };

    for event in events.pending.drain(..) {
        ctrl.handle(&mut world, event)
            .with_context(|| format!("couldn't handle event `{event:?}`"))
            .unwrap();
    }
}
