use crate::BotId;
use ahash::AHashMap;

#[derive(Debug, Default)]
pub struct Scores {
    bots: AHashMap<BotId, u16>,
}

impl Scores {
    pub fn inc(&mut self, id: BotId) {
        let score = self.bots.entry(id).or_default();

        *score = score.saturating_add(1);
    }

    pub fn get(&self, id: BotId) -> u16 {
        self.bots.get(&id).copied().unwrap_or(0)
    }
}
