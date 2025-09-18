use crate::ThemeDef;
use anyhow::Result;
use kartoffels_board::{Board, BoardConfig, HelpMsg, HelpMsgEvent, utils};
use kartoffels_config::Config;
use kartoffels_iface::Msg;
use kartoffels_world::prelude as w;
use kartoffels_worlds::Worlds;
use std::future;
use std::sync::LazyLock;

const MAX_BOTS: u8 = 16;

static HELP: LazyLock<HelpMsg> = LazyLock::new(|| {
    Msg::new("help")
        .line("welcome to the *sandbox*!")
        .line("")
        .line(
            "in here you're playing on your own, private world - it's a safe \
             place for you to play with, develop and debug bots",
        )
        .line("")
        .line(
            "i assume you already went through the tutorial - if not, feel \
             free to go back to the main menu and press [`u`]",
        )
        .line("")
        .line("# rules")
        .line("")
        .line(format!("- there's a limit of {MAX_BOTS} bots"))
        .line("- you're allowed to delete bots and restart them")
        .line("- you've got some extra commands at hand, like `spawn-bot`")
        .line("- a new world is generated every time you open the sandbox")
        .btn(HelpMsgEvent::close_btn())
        .build()
});

const CONFIG: BoardConfig = BoardConfig {
    enabled: true,
    hero_mode: false,
    sync_pause: true,

    can_delete_bots: true,
    can_join_bots: true,
    can_kill_bots: true,
    can_overclock: false,
    can_pause: true,
    can_spawn_bots: true,
    can_upload_bots: true,
};

pub async fn run(
    config: &Config,
    worlds: &Worlds,
    theme: ThemeDef,
    board: Board,
) -> Result<()> {
    init(config, worlds, theme, &board).await?;

    board.set_config(CONFIG).await?;
    board.set_label(None).await?;

    future::pending().await
}

async fn init(
    config: &Config,
    worlds: &Worlds,
    theme: ThemeDef,
    board: &Board,
) -> Result<()> {
    board.set_help(Some(&*HELP)).await?;
    board.set_config(CONFIG.disabled()).await?;
    board.set_label(Some("building".into())).await?;

    let world = worlds
        .create(w::Config {
            policy: w::Policy {
                allow_breakpoints: true,
                auto_respawn: true,
                max_alive_bots: MAX_BOTS,
                max_queued_bots: MAX_BOTS as u16,
            },
            ..worlds.config()
        })
        .await?;

    board.visit(&world).await?;

    utils::draw(config, board, &world, |mut rng, map| async move {
        Ok(match theme {
            ThemeDef::Arena(arena) => arena.build(&mut rng, map).await,
            ThemeDef::Cave(cave) => cave.build(&mut rng, map).await,
        })
    })
    .await?;

    Ok(())
}
