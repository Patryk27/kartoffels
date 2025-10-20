use super::ChallengeDef;
use anyhow::Result;
use futures::future::BoxFuture;
use glam::uvec2;
use kartoffels_cpu::Firmware;
use kartoffels_ui::{Msg, MsgBtn, MsgLine};
use kartoffels_world::prelude::{Map, Ticks, TileKind};
use kartoffels_world_ui::ViewCtrl;
use kartoffels_worlds::World;
use ratatui::style::Stylize;
use std::sync::LazyLock;
use termwiz::input::KeyCode;
use tracing::debug;

pub const CHALLENGE: ChallengeDef = ChallengeDef {
    id: "hello-world",
    lead: "hello? world??",
    desc: &DESC,
    key: KeyCode::Char('h'),
    play,
    eval,
};

static DESC: LazyLock<Vec<MsgLine>> = LazyLock::new(|| {
    vec![
        MsgLine::new("hello, world!"),
        MsgLine::new(""),
        MsgLine::new("--- *hello world* ---").centered(),
        MsgLine::new(""),
        MsgLine::new("do this and then do that"),
        MsgLine::new(""),
        MsgLine::new("sounds tricky, does it not?"),
        MsgLine::new("xoxo").italic().right_aligned(),
        MsgLine::new("the architects").italic().right_aligned(),
    ]
});

static CONGRATS_MSG: LazyLock<Msg> = LazyLock::new(|| {
    Msg::new(CHALLENGE.id)
        .line("congrats!")
        .line("")
        .line("you won")
        .btn(MsgBtn::enter("exit", ()))
        .build()
});

fn play<'a>(world: &'a World, view: &'a ViewCtrl) -> BoxFuture<'a, Result<()>> {
    debug!("play()");

    Box::pin(async move {
        init(world, &view).await?;
        watch(&world).await?;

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

async fn init(world: &World, view: &ViewCtrl) -> Result<()> {
    world
        .set_map(Map::new(uvec2(16, 16)).filled_with(TileKind::FLOOR))
        .await?;

    view.visit(&world).await?;

    Ok(())
}

async fn watch(world: &World) -> Result<()> {
    world.listen().await?.next_deployed_bot().await?;

    Ok(())
}
