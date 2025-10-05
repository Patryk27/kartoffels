use crate::{BotId, EventEnvelope, Scores};
use anyhow::Result;

pub trait Ctrl
where
    Self: Send,
{
    fn handle(
        &mut self,
        world: &mut WorldMut,
        event: EventEnvelope,
    ) -> Result<()>;
}

pub struct WorldMut<'a> {
    pub(crate) scores: &'a mut Scores,
}

impl WorldMut<'_> {
    pub fn inc_score(&mut self, bot: BotId) {
        self.scores.inc(bot);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NoopCtrl;

impl Ctrl for NoopCtrl {
    fn handle(&mut self, _: &mut WorldMut, _: EventEnvelope) -> Result<()> {
        Ok(())
    }
}
