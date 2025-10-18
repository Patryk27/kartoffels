mod acyclic_maze;
mod diamond_heist;
mod personal_roomba;

use anyhow::Result;
use futures::future::BoxFuture;
use kartoffels_ui::MsgLine;
use kartoffels_world_ui::{ViewConfig, ViewCtrl};
use kartoffels_worlds::Worlds;
use std::sync::LazyLock;
use termwiz::input::KeyCode;

const CONFIG: ViewConfig = ViewConfig {
    enabled: true,
    hero_mode: true,
    sync_pause: true,

    can_delete_bots: true,
    can_join_bots: false,
    can_kill_bots: false,
    can_overclock: true,
    can_pause: true,
    can_spawn_bots: false,
    can_upload_bots: true,
};

#[derive(Debug)]
pub struct Challenge {
    pub id: &'static str,
    pub lead: &'static str,
    pub desc: &'static LazyLock<Vec<MsgLine>>,
    pub key: KeyCode,
    pub run: fn(&Worlds, ViewCtrl) -> BoxFuture<Result<()>>,
}

impl Challenge {
    pub fn all() -> impl Iterator<Item = &'static Self> {
        [
            acyclic_maze::CHALLENGE,
            diamond_heist::CHALLENGE,
            personal_roomba::CHALLENGE,
        ]
        .iter()
    }
}
