use crate::{
    BotSnapshot, Bots, BotsSnapshot, Clock, Map, ObjectSnapshot, Objects,
    ObjectsSnapshot, Snapshot, Tile, TileKind, World,
};
use ahash::AHashMap;
use std::cmp::Reverse;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct State {
    next_run_at: Instant,
    version: u64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            next_run_at: Instant::now(),
            version: 0,
        }
    }
}

pub fn send(world: &mut World) {
    let state = world.states.get_mut::<State>();

    if Instant::now() < state.next_run_at {
        return;
    }

    state.version += 1;

    let snapshot = {
        let bots = prepare_bots(&mut world.bots);
        let map = prepare_map(&bots, &world.map, &world.objects);
        let objects = prepare_objects(&world.objects);
        let tiles = map.clone();

        Arc::new(Snapshot {
            bots,
            clock: world.clock.clone(),
            map,
            objects,
            tiles,
            version: state.version,
        })
    };

    world.snapshots.tx.send_replace(snapshot);
    world.events.send(state.version);

    state.next_run_at = match world.clock {
        Clock::Manual { .. } => Instant::now(),
        _ => Instant::now() + Duration::from_millis(33),
    };
}

fn prepare_bots(bots: &mut Bots) -> BotsSnapshot {
    let entries: Vec<_> = bots
        .iter_mut()
        .map(|bot| BotSnapshot {
            age: bot.age(),
            dir: bot.dir,
            events: bot.events.snapshot(),
            id: bot.id,
            pos: bot.pos,
            score: 0, // TODO
            serial: bot.serial.snapshot(),
        })
        .collect();

    let id_to_idx: AHashMap<_, _> = entries
        .iter()
        .enumerate()
        .map(|(idx, bot)| (bot.id, idx as u8))
        .collect();

    let idx_by_scores = {
        let mut idx: Vec<_> = (0..(entries.len() as u8)).collect();

        idx.sort_unstable_by_key(|idx| {
            let bot = &entries[*idx as usize];

            (Reverse(bot.score), Reverse(bot.age), bot.id)
        });

        idx
    };

    BotsSnapshot {
        entries,
        id_to_idx,
        idx_by_scores,
    }
}

fn prepare_map(bots: &BotsSnapshot, map: &Map, objects: &Objects) -> Map {
    let mut map = map.clone();

    for (idx, bot) in bots.iter().enumerate() {
        let tile = Tile {
            kind: TileKind::BOT,
            meta: [idx as u8, 0, 0],
        };

        let chevron_pos = bot.pos + bot.dir;

        let chevron_tile = Tile {
            kind: TileKind::BOT_CHEVRON,
            meta: [idx as u8, u8::from(bot.dir), 0],
        };

        map.set(bot.pos, tile);

        if !map.get(chevron_pos).is_bot() {
            map.set(chevron_pos, chevron_tile);
        }
    }

    for obj in objects.iter() {
        if let Some(pos) = obj.pos {
            map.set(pos, obj.obj.kind);
        }
    }

    map
}

fn prepare_objects(objects: &Objects) -> ObjectsSnapshot {
    let objects = objects
        .iter()
        .map(|obj| ObjectSnapshot {
            id: obj.id,
            pos: obj.pos,
            obj: obj.obj,
        })
        .collect();

    ObjectsSnapshot { objects }
}
