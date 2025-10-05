use crate::BotId;

pub trait Controller
where
    Self: Send,
{
    fn on_bot_killed(&mut self, _bot: BotId, _killed_by: Option<BotId>) {
        //
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NoopController;

impl Controller for NoopController {
    //
}
