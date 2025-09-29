#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Policy {
    pub allow_breakpoints: bool,
    pub auto_respawn: bool,
}
