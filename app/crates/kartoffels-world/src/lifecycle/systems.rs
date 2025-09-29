use crate::{Clock, World};
use std::time::{Duration, Instant};
use tracing::trace;

struct State {
    ticks: u32,
    next_run_at: Instant,
}

impl Default for State {
    fn default() -> Self {
        Self {
            ticks: 0,
            next_run_at: next_run_at(),
        }
    }
}

pub fn log(world: &mut World) {
    let state = world.states.get_mut::<State>();

    state.ticks += world.clock.ticks();

    if let Clock::Manual { .. } = world.clock {
        return;
    }

    if Instant::now() < state.next_run_at {
        return;
    }

    let bots = world.bots.len();
    let conns = world.snapshots.tx.receiver_count();
    let vcpu = format!("{} khz", state.ticks / 1_000);

    trace!(?bots, ?conns, ?vcpu);

    state.ticks = 0;
    state.next_run_at = next_run_at();
}

fn next_run_at() -> Instant {
    Instant::now() + Duration::from_secs(1)
}
