#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Policy {
    pub allow_breakpoints: bool,
    pub auto_respawn: bool,
    pub max_alive_bots: u8,
    pub max_queued_bots: u16,
}
