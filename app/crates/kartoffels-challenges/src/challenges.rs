mod acyclic_maze;
mod diamond_heist;
mod hello_world;
mod personal_roomba;

use crate::ChallengeDef;
use kartoffels_world_ui::ViewConfig;

pub static DEFS: &[ChallengeDef] = &[
    acyclic_maze::CHALLENGE,
    diamond_heist::CHALLENGE,
    hello_world::CHALLENGE,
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
