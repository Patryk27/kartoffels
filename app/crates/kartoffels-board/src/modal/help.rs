use kartoffels_iface::{Msg, MsgBtn};
use termwiz::input::KeyCode;

pub type HelpMsg = Msg<HelpMsgEvent>;
pub type HelpMsgRef = &'static HelpMsg;

#[derive(Clone, Debug)]
pub enum HelpMsgEvent {
    Close,
}

impl HelpMsgEvent {
    pub fn close_btn() -> MsgBtn<Self> {
        MsgBtn::new("close", KeyCode::Escape, Self::Close).right_aligned()
    }
}
