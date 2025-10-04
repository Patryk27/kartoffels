use crate::Actor;
use std::ops::ControlFlow;

pub fn sleep(world: &mut Actor) -> ControlFlow<(), ()> {
    if let Some(shutdown) = world.shutdown.take() {
        if let Some(tx) = shutdown.tx {
            _ = tx.send(());
        }

        ControlFlow::Break(())
    } else {
        world.metronome.sleep(world.clock);

        ControlFlow::Continue(())
    }
}
