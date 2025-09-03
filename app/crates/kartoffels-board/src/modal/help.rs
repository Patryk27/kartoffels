use kartoffels_iface::{Msg, MsgBtn, MsgLine};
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

pub trait HelpMsgExt {
    fn help(lines: impl IntoIterator<Item = MsgLine>) -> Self;
}

impl HelpMsgExt for HelpMsg {
    fn help(lines: impl IntoIterator<Item = MsgLine>) -> Self {
        Self::new("help")
            .lines(lines)
            .btn(HelpMsgEvent::close_btn())
            .build()
    }
}
