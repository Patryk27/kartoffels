use super::{CONFIG, ChallengeDef};
use anyhow::Result;
use futures::future::BoxFuture;
use glam::{IVec2, UVec2, ivec2, uvec2};
use kartoffels_cpu::Firmware;
use kartoffels_prefabs::DUMMY;
use kartoffels_ui::{Msg, MsgBtn, MsgLine};
use kartoffels_world::prelude::{self as w, Ticks};
use kartoffels_world_ui::{HelpMsg, HelpMsgExt, ViewCtrl, utils};
use kartoffels_worlds::World;
use ratatui::style::Stylize;
use std::sync::LazyLock;
use termwiz::input::KeyCode;
use tracing::debug;

pub const CHALLENGE: ChallengeDef = ChallengeDef {
    id: "acyclic-maze",
    lead: "will you help a friend in need?",
    desc: &DESC,
    key: KeyCode::Char('a'),
    play,
    eval,
};

static DESC: LazyLock<Vec<MsgLine>> = LazyLock::new(|| {
    vec![
        MsgLine::new(
            "timmy-bot went for a walk and got mugged by a perpetrator who \
             took timmy-bot's wheels and ran away",
        ),
        MsgLine::new(""),
        MsgLine::new("--- *show mercy* ---").centered(),
        MsgLine::new(""),
        MsgLine::new(
            "starting from the bottom-right corner, traverse the maze, find \
             timmy, and kill it; sweet release",
        ),
        MsgLine::new(""),
        MsgLine::new("sounds easy, does it not?"),
        MsgLine::new("xoxo").italic().right_aligned(),
        MsgLine::new("the architects").italic().right_aligned(),
    ]
});

static HELP_MSG: LazyLock<HelpMsg> = LazyLock::new(|| Msg::help(DESC.clone()));

static CONGRATS_MSG: LazyLock<Msg> = LazyLock::new(|| {
    Msg::new(CHALLENGE.id)
        .line("congrats!")
        .line("")
        .line("poor timmy is in a better place now, all thanks to you")
        .btn(MsgBtn::enter("exit", ()))
        .build()
});

const AREA: UVec2 = uvec2(37, 19);
const ENTRANCE_LEN: u32 = 5;
const SIZE: UVec2 = uvec2(AREA.x + ENTRANCE_LEN, AREA.y);

const TIMMY_POS: IVec2 = ivec2(1, 1);
const SPAWN_POS: IVec2 = ivec2(35 + (ENTRANCE_LEN as i32), 17);

fn play<'a>(world: &'a World, view: &'a ViewCtrl) -> BoxFuture<'a, Result<()>> {
    debug!("play()");

    Box::pin(async move {
        let timmy = init(world, &view).await?;

        watch(world, timmy).await?;

        view.sync(world.ticks()).await?;
        view.msg_ex(&CONGRATS_MSG).await?;

        Ok(())
    })
}

fn eval<'a>(
    _world: &'a World,
    _fw: &'a Firmware,
) -> BoxFuture<'a, Result<Ticks>> {
    debug!("eval()");

    Box::pin(async move {
        // TODO
        Ok(Ticks::new(123456))
    })
}

async fn init(world: &World, view: &ViewCtrl) -> Result<w::BotId> {
    view.set_help(Some(&*HELP_MSG)).await?;
    view.set_config(CONFIG.disabled()).await?;
    view.set_label(Some("building".into())).await?;

    world
        .set_map({
            let mut map = w::Map::new(SIZE);

            map.set(TIMMY_POS, w::TileKind::FLOOR);
            map
        })
        .await?;

    world.set_spawn(SPAWN_POS, w::AbsDir::W).await?;

    let timmy = world
        .create_bot(
            w::CreateBot::new(&*DUMMY)
                .with_pos(TIMMY_POS)
                .with_dir(w::AbsDir::S),
        )
        .await?;

    view.visit(&world).await?;

    // ---

    utils::draw(view, &world, async |mut rng, mut map| {
        map.begin(SIZE);

        utils::draw_borders(&mut map, AREA).await;
        utils::draw_maze(&mut rng, &mut map, AREA, TIMMY_POS).await;
        draw_entrance(&mut map).await;

        Ok(map.commit())
    })
    .await?;

    // ---

    view.sync(world.ticks()).await?;
    view.set_config(CONFIG).await?;
    view.set_label(None).await?;

    Ok(timmy)
}

async fn draw_entrance(map: &mut w::MapBuilder) {
    map.line(
        ivec2(AREA.x as i32 - 1, AREA.y as i32 - 2),
        ivec2(AREA.x as i32 - 1 + ENTRANCE_LEN as i32, AREA.y as i32 - 2),
        w::TileKind::FLOOR,
    )
    .await;

    map.line(
        ivec2(AREA.x as i32 - 1, AREA.y as i32 - 3),
        ivec2(AREA.x as i32 - 1 + ENTRANCE_LEN as i32, AREA.y as i32 - 3),
        w::TileKind::WALL_H,
    )
    .await;

    map.line(
        ivec2(AREA.x as i32 - 1, AREA.y as i32 - 1),
        ivec2(AREA.x as i32 - 1 + ENTRANCE_LEN as i32, AREA.y as i32 - 1),
        w::TileKind::WALL_H,
    )
    .await;

    map.line(
        ivec2(AREA.x as i32 - 1 + ENTRANCE_LEN as i32, AREA.y as i32 - 3),
        ivec2(AREA.x as i32 - 1 + ENTRANCE_LEN as i32, AREA.y as i32 - 1),
        w::TileKind::WALL_V,
    )
    .await;
}

async fn watch(world: &w::World, timmy: w::BotId) -> Result<()> {
    let mut events = world.listen().await?;

    loop {
        if events.next_killed_bot().await? == timmy {
            return Ok(());
        }
    }
}
