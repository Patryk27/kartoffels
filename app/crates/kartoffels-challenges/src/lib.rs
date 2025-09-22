mod acyclic_maze;
mod diamond_heist;
mod personal_roomba;
mod ui;

pub use self::ui::*;
use anyhow::Result;
use futures::future::BoxFuture;
use kartoffels_board::{ViewConfig, ViewCtrl};
use kartoffels_config::Config;
use kartoffels_worlds::Worlds;
use termwiz::input::KeyCode;

const CHALLENGES: &[Challenge] = &[
    acyclic_maze::CHALLENGE,
    diamond_heist::CHALLENGE,
    personal_roomba::CHALLENGE,
];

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
struct Challenge {
    name: &'static str,
    desc: &'static str,
    key: KeyCode,
    run: for<'a> fn(
        &'a Config,
        &'a Worlds,
        ViewCtrl,
    ) -> BoxFuture<'a, Result<()>>,
}
