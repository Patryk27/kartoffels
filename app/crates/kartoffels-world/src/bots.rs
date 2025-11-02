mod systems;

pub use self::systems::*;
use crate::{
    Bot, BotEvents, BotId, Clock, CreateBot, Event, Events, Map, Objects,
    Policy, Spawn,
};
use ahash::AHashMap;
use anyhow::{Context, Result, anyhow};
use glam::IVec2;
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use std::{array, cmp};
use tracing::{debug, trace};

#[derive(Clone, Debug)]
pub struct Bots {
    entries: Box<[Option<Box<Bot>>; 256]>,
    id_to_idx: AHashMap<BotId, u8>,
    pos_to_id: AHashMap<IVec2, BotId>,
    capacity: usize,

    #[allow(clippy::vec_box)]
    to_respawn: Vec<Box<Bot>>,
}

impl Bots {
    pub fn create(
        &mut self,
        clock: Clock,
        events: &mut Events,
        map: &Map,
        objects: &Objects,
        rng: &mut ChaCha8Rng,
        spawn: Spawn,
        ticks: u64,
        bot: CreateBot,
    ) -> Result<BotId> {
        let CreateBot {
            id,
            fw,
            pos,
            dir,
            oneshot,
        } = bot;

        debug!(?id, ?fw, ?pos, ?dir, ?oneshot, "creating bot");

        let id = match id {
            Some(id) => {
                if self.contains(id) {
                    return Err(anyhow!("bot `{id}` already exists"));
                }

                id
            }

            None => loop {
                let id = rng.r#gen();

                if !self.contains(id) {
                    break id;
                }
            },
        };

        let (pos, dir) = spawn
            .get(self, map, objects, rng, pos, dir)
            .with_context(|| {
                if pos.is_some() {
                    "bot's spawn point is taken"
                } else {
                    "couldn't determine bot's spawn point"
                }
            })?;

        self.add({
            let events = {
                let mut events = BotEvents::default();

                events.add(clock, "deployed");
                events
            };

            Bot::new(rng, dir, events, fw, id, oneshot, pos)
        })?;

        events.add(ticks, Event::BotDeployed { id });

        Ok(id)
    }

    pub fn kill(
        &mut self,
        clock: Clock,
        events: &mut Events,
        policy: &Policy,
        ticks: u64,
        mut bot: Box<Bot>,
        reason: String,
        killer: Option<BotId>,
    ) {
        trace!(id=?bot.id, ?reason, ?killer, "killing bot");

        events.add(
            ticks,
            Event::BotKilled {
                id: bot.id,
                by: killer,
            },
        );

        bot.events.add(clock, &*reason);

        if policy.respawn && !bot.oneshot {
            self.to_respawn.push(bot);
        }
    }

    pub fn add(&mut self, bot: Box<Bot>) -> Result<()> {
        let (idx, slot) = self
            .entries
            .iter_mut()
            .enumerate()
            .find(|(_, slot)| slot.is_none())
            .context("too many bots")?;

        if self.id_to_idx.insert(bot.id, idx as u8).is_some() {
            panic!("id already taken");
        }

        if self.pos_to_id.insert(bot.pos, bot.id).is_some() {
            panic!("pos already taken");
        }

        *slot = Some(bot);

        self.capacity = cmp::max(self.capacity, idx + 1);

        Ok(())
    }

    pub fn get(&self, id: BotId) -> Option<&Bot> {
        let idx = *self.id_to_idx.get(&id)?;
        let bot = self.entries[idx as usize].as_ref().unwrap();

        Some(bot)
    }

    pub fn remove(&mut self, id: BotId) -> Option<Box<Bot>> {
        let idx = self.id_to_idx.remove(&id)?;
        let bot = self.entries[idx as usize].take().unwrap();

        self.pos_to_id.remove(&bot.pos).unwrap();

        Some(bot)
    }

    pub fn remove_at(&mut self, pos: IVec2) -> Option<Box<Bot>> {
        self.remove(self.lookup_at(pos)?)
    }

    pub fn lookup_at(&self, pos: IVec2) -> Option<BotId> {
        self.pos_to_id.get(&pos).copied()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Bot> {
        self.entries.iter_mut().flatten().map(|bot| &mut **bot)
    }

    pub fn contains(&self, id: BotId) -> bool {
        self.id_to_idx.contains_key(&id)
    }

    pub fn len(&self) -> usize {
        self.id_to_idx.len()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Removes bot with the specified index.
    ///
    /// This function is meant to be used in tandem with [`Self::give()`] -
    /// together both functions allow to modify a bot while also retaining
    /// access to `self`.
    ///
    /// i.e. they allow to do something like `self.get_mut()` paired with
    /// `self.iter()`, which comes handy for radar and whatnot.
    pub fn take(&mut self, idx: usize) -> Option<Box<Bot>> {
        self.entries[idx].take()
    }

    /// See [`Self::take()`].
    pub fn give(
        &mut self,
        idx: usize,
        id: BotId,
        pos: IVec2,
        bot: Option<Box<Bot>>,
    ) {
        if let Some(bot) = bot {
            if bot.pos != pos {
                self.pos_to_id.remove(&pos).unwrap();
                self.pos_to_id.insert(bot.pos, bot.id);
            }

            self.entries[idx] = Some(bot);
        } else {
            self.id_to_idx.remove(&id).unwrap();
            self.pos_to_id.remove(&pos).unwrap();
        }
    }
}

impl Default for Bots {
    fn default() -> Self {
        Self {
            entries: Box::new(array::from_fn(|_| Default::default())),
            id_to_idx: Default::default(),
            pos_to_id: Default::default(),
            capacity: Default::default(),
            to_respawn: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BotBody;
    use glam::ivec2;

    fn bot(id: u64, pos: IVec2) -> Box<Bot> {
        Box::new(Bot {
            body: BotBody {
                id: BotId::from(id),
                pos,
                ..Default::default()
            },
            ..Default::default()
        })
    }

    #[test]
    fn smoke() {
        let mut target = Bots::default();

        target.add(bot(1, ivec2(10, 10))).unwrap();
        target.add(bot(2, ivec2(20, 20))).unwrap();
        target.add(bot(3, ivec2(30, 30))).unwrap();
        target.add(bot(4, ivec2(40, 40))).unwrap();
        target.add(bot(5, ivec2(50, 50))).unwrap();

        assert_eq!(5, target.len());
        assert_eq!(5, target.capacity());

        assert_eq!(Some(BotId::from(1)), target.lookup_at(ivec2(10, 10)));
        assert_eq!(Some(BotId::from(2)), target.lookup_at(ivec2(20, 20)));
        assert_eq!(Some(BotId::from(3)), target.lookup_at(ivec2(30, 30)));
        assert_eq!(Some(BotId::from(4)), target.lookup_at(ivec2(40, 40)));
        assert_eq!(Some(BotId::from(5)), target.lookup_at(ivec2(50, 50)));
        assert_eq!(None, target.lookup_at(ivec2(10, 20)));

        assert!(target.contains(BotId::from(1)));
        assert!(target.contains(BotId::from(2)));
        assert!(target.contains(BotId::from(3)));
        assert!(target.contains(BotId::from(4)));
        assert!(target.contains(BotId::from(5)));
        assert!(!target.contains(BotId::from(6)));

        // ---

        assert_eq!(BotId::from(4), target.remove(BotId::from(4)).unwrap().id);
        assert!(target.remove(BotId::from(4)).is_none());

        assert_eq!(4, target.len());
        assert_eq!(5, target.capacity());

        assert_eq!(Some(BotId::from(1)), target.lookup_at(ivec2(10, 10)));
        assert_eq!(Some(BotId::from(2)), target.lookup_at(ivec2(20, 20)));
        assert_eq!(Some(BotId::from(3)), target.lookup_at(ivec2(30, 30)));
        assert_eq!(None, target.lookup_at(ivec2(40, 40)));
        assert_eq!(Some(BotId::from(5)), target.lookup_at(ivec2(50, 50)));

        assert!(target.contains(BotId::from(1)));
        assert!(target.contains(BotId::from(2)));
        assert!(target.contains(BotId::from(3)));
        assert!(!target.contains(BotId::from(4)));
        assert!(target.contains(BotId::from(5)));
    }
}
