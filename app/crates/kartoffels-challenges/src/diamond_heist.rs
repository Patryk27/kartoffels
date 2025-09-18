use crate::{CONFIG, Challenge};
use anyhow::Result;
use futures::future::BoxFuture;
use glam::IVec2;
use indoc::indoc;
use kartoffels_board::{Board, HelpMsg, HelpMsgExt, utils};
use kartoffels_config::Config;
use kartoffels_iface::{Msg, MsgBtn, MsgLine};
use kartoffels_prefabs::CHL_DIAMOND_HEIST_GUARD;
use kartoffels_world::prelude as w;
use kartoffels_worlds::{World, Worlds};
use ratatui::style::Stylize;
use std::ops::ControlFlow;
use std::sync::LazyLock;
use termwiz::input::KeyCode;
use tracing::debug;

pub const CHALLENGE: Challenge = Challenge {
    name: "diamond-heist",
    desc: "are you brave enough to steal a diamond, mr james bot?",
    key: KeyCode::Char('d'),
    run,
};

static DOCS: LazyLock<Vec<MsgLine>> = LazyLock::new(|| {
    vec![
        MsgLine::new(
            "a precious, rare diamond has been stolen from us and put under a \
             guard watch in the nearby museum",
        ),
        MsgLine::new(""),
        MsgLine::new("--- *steal it back* ---").centered(),
        MsgLine::new(""),
        MsgLine::new(
            "go inside the room, take the diamond (using `arm_pick()`) and \
             then drive away - you'll be starting in the bottom-left corner, \
             the exit is on the right side",
        ),
        MsgLine::new(""),
        MsgLine::new(
            "do not kill any guards, we don't want no spilled oil - our intel \
             says the guards scan only see the 3x3 area around them, use it to \
             your advantage",
        ),
        MsgLine::new(""),
        MsgLine::new("sounds tricky, does it not?"),
        MsgLine::new("xoxo").italic().right_aligned(),
        MsgLine::new("the architects").italic().right_aligned(),
    ]
});

static START_MSG: LazyLock<Msg<bool>> =
    LazyLock::new(|| Msg::start(CHALLENGE.name, &DOCS));

static HELP_MSG: LazyLock<HelpMsg> = LazyLock::new(|| Msg::help(DOCS.clone()));

static GUARD_KILLED_MSG: LazyLock<Msg> = LazyLock::new(|| {
    Msg::new(CHALLENGE.name)
        .line(
            "ayy, you killed a guard, alarming the entire facility - i told \
             you: *spill no oil!*",
        )
        .btn(MsgBtn::enter("restart", ()))
        .build()
});

static PLAYER_DIED_MSG: LazyLock<Msg> = LazyLock::new(|| {
    Msg::new(CHALLENGE.name)
        .line("ayy, you died!")
        .btn(MsgBtn::enter("restart", ()))
        .build()
});

static CONGRATS_MSG: LazyLock<Msg> = LazyLock::new(|| {
    Msg::new(CHALLENGE.name)
        .line("congrats!")
        .line("")
        .line("now give me *my* diamond back and go away")
        .btn(MsgBtn::enter("exit", ()))
        .build()
});

fn run<'a>(
    config: &'a Config,
    worlds: &'a Worlds,
    board: Board,
) -> BoxFuture<'a, Result<()>> {
    debug!("run()");

    Box::pin(async move {
        let msg = board.msg_ex(&START_MSG).await?;

        if *msg.answer() {
            msg.close().await?;
            main(config, worlds, board).await
        } else {
            Ok(())
        }
    })
}

async fn main(config: &Config, worlds: &Worlds, board: Board) -> Result<()> {
    let mut world;
    let mut finish;

    loop {
        (world, finish) = init(config, worlds, &board).await?;

        match watch(&board, &world, finish).await? {
            ControlFlow::Continue(_) => {
                board.wait_for_restart().await?;
            }

            ControlFlow::Break(_) => break,
        }
    }

    board.sync(world.version()).await?;
    board.msg_ex(&CONGRATS_MSG).await?;

    Ok(())
}

async fn init(
    config: &Config,
    worlds: &Worlds,
    board: &Board,
) -> Result<(World, IVec2)> {
    board.set_help(Some(&*HELP_MSG)).await?;
    board.set_config(CONFIG).await?;
    board.set_label(Some("building".into())).await?;

    let world = worlds
        .create(w::Config {
            policy: w::Policy {
                allow_breakpoints: true,
                auto_respawn: false,
                max_alive_bots: 16,
                max_queued_bots: 16,
            },
            ..worlds.config()
        })
        .await?;

    board.visit(&world).await?;

    // ---

    let (mut map, anchors) = w::Map::parse(indoc! {r#"
                  -----------
                  |.........|-----------
                  |...................g+
                  |.........|-----------
                  |....d....|
                  |...cbe...|
                  |....f....|
       |----------|.........|
       +a...................|
       |----------|.........|
                  -----------
    "#});

    anchors.fill(&mut map, w::TileKind::FLOOR);

    world.set_spawn(anchors.get('a'), w::AbsDir::E).await?;

    world
        .create_object(w::Object::new(w::ObjectKind::GEM), anchors.get('b'))
        .await?;

    utils::draw(config, board, &world, async |mut rng, mut mapb| {
        mapb.reveal(&mut rng, map).await;

        Ok(mapb.commit())
    })
    .await?;

    // ---

    let guards = [
        (anchors.get('c'), w::AbsDir::N),
        (anchors.get('d'), w::AbsDir::E),
        (anchors.get('e'), w::AbsDir::S),
        (anchors.get('f'), w::AbsDir::W),
    ];

    for (pos, dir) in guards {
        world
            .create_bot(
                w::CreateBotRequest::new(CHL_DIAMOND_HEIST_GUARD)
                    .at(pos)
                    .facing(dir)
                    .instant(),
            )
            .await?;
    }

    // ---

    let finish = anchors.get('g');

    Ok((world, finish))
}

async fn watch(
    board: &Board,
    world: &w::World,
    finish: IVec2,
) -> Result<ControlFlow<()>> {
    let mut events = world.events()?;

    board.sync(world.version()).await?;
    board.set_label(None).await?;
    events.sync(world.version()).await?;

    let player = events.next_born_bot().await?;

    loop {
        match events.next().await?.event {
            w::Event::BotDied { id } => {
                if id == player {
                    board.msg(&PLAYER_DIED_MSG).await?;
                } else {
                    board.msg(&GUARD_KILLED_MSG).await?;
                }

                return Ok(ControlFlow::Continue(()));
            }

            w::Event::BotMoved { id, at } => {
                if id == player && at == finish {
                    return Ok(ControlFlow::Break(()));
                }
            }

            _ => (),
        }
    }
}
