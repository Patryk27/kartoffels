use crate::{CONFIG, Challenge};
use anyhow::Result;
use futures::future::BoxFuture;
use glam::{UVec2, ivec2, uvec2};
use kartoffels_board::{Board, HelpMsg, HelpMsgExt, utils};
use kartoffels_config::Config;
use kartoffels_iface::{Msg, MsgBtn, MsgLine, theme};
use kartoffels_world::prelude as w;
use kartoffels_worlds::{World, Worlds};
use ratatui::style::Stylize;
use std::ops::ControlFlow;
use std::sync::LazyLock;
use termwiz::input::KeyCode;
use tokio::time;
use tracing::debug;

pub const CHALLENGE: Challenge = Challenge {
    name: "personal-roomba",
    desc: "who let the flags out?",
    key: KeyCode::Char('p'),
    run,
};

static DOCS: LazyLock<Vec<MsgLine>> = LazyLock::new(|| {
    vec![
        MsgLine::new("our flags - our precious, precious flags"),
        MsgLine::new("misplaced"),
        MsgLine::new("misaligned").centered(),
        MsgLine::new("not where they").right_aligned(),
        MsgLine::new("should be").right_aligned(),
        MsgLine::new(""),
        MsgLine::new("--- *tidy up* ---").centered(),
        MsgLine::new(""),
        MsgLine::new(
            "you'll be put inside a maze - a dirty maze, lots of alleys and \
             cycles in it; within the corners of that maze are four flags \
             - find them and pick 'em using the `arm_pick()` function",
        ),
        MsgLine::new(""),
        MsgLine::new("sounds challenging, does it not?"),
        MsgLine::new("xoxo").italic().right_aligned(),
        MsgLine::new("the architects").italic().right_aligned(),
    ]
});

static START_MSG: LazyLock<Msg<bool>> =
    LazyLock::new(|| Msg::start(CHALLENGE.name, &DOCS));

static HELP_MSG: LazyLock<HelpMsg> = LazyLock::new(|| Msg::help(DOCS.clone()));

static CONGRATS_MSG: LazyLock<Msg> = LazyLock::new(|| {
    Msg::new(CHALLENGE.name)
        .line("congrats!")
        .line("")
        .line(
            "flags back at their place, peace in our brainmuscle - we are \
             grateful",
        )
        .btn(MsgBtn::enter("exit", ()))
        .build()
});

const SIZE: UVec2 = uvec2(41, 21);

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
    let (world, mut flags) = init(config, worlds, &board).await?;

    while let ControlFlow::Continue(_) = watch(&board, &world).await? {
        flags = reset(config, &board, &world, Some(flags)).await?;
    }

    board.sync(world.version()).await?;
    board.msg_ex(&CONGRATS_MSG).await?;

    Ok(())
}

async fn init(
    config: &Config,
    worlds: &Worlds,
    board: &Board,
) -> Result<(World, Vec<w::ObjectId>)> {
    board.set_help(Some(&*HELP_MSG)).await?;
    board.set_config(CONFIG.disabled()).await?;
    board.set_label(Some("building".into())).await?;

    let world = worlds
        .create(w::Config {
            policy: w::Policy {
                allow_breakpoints: true,
                auto_respawn: false,
                max_alive_bots: 1,
                max_queued_bots: 1,
            },
            ..worlds.config()
        })
        .await?;

    board.visit(&world).await?;

    // ---

    utils::draw(config, board, &world, async |mut rng, mut map| {
        map.begin(SIZE);

        utils::draw_maze(&mut rng, &mut map, SIZE, SIZE.as_ivec2() / 2).await;
        utils::draw_holes(&mut rng, &mut map, 128).await;

        Ok(map.commit())
    })
    .await?;

    let flags = reset(config, board, &world, None).await?;

    // ---

    board.sync(world.version()).await?;
    board.set_config(CONFIG).await?;
    board.set_label(None).await?;

    Ok((world, flags))
}

async fn reset(
    config: &Config,
    board: &Board,
    world: &w::World,
    flags: Option<Vec<w::ObjectId>>,
) -> Result<Vec<w::ObjectId>> {
    if let Some(flags) = flags {
        board.set_label(Some("building".into())).await?;

        for flag in flags {
            world.delete_object(flag).await?;
        }
    }

    let mut flags = Vec::new();

    for x in [0, SIZE.x as i32 - 1] {
        for y in [0, SIZE.y as i32 - 1] {
            if !config.testing() {
                time::sleep(theme::FRAME_TIME * 15).await;
            }

            let id = world
                .create_object(w::Object::new(w::ObjectKind::FLAG), ivec2(x, y))
                .await?;

            flags.push(id);
        }
    }

    Ok(flags)
}

async fn watch(board: &Board, world: &w::World) -> Result<ControlFlow<(), ()>> {
    let mut events = world.events()?;
    let mut flags = 4;

    board.sync(world.version()).await?;
    board.set_label(None).await?;

    loop {
        match events.next().await?.event {
            w::Event::BotDied { .. } => {
                return Ok(ControlFlow::Continue(()));
            }

            w::Event::ObjectPicked { .. } => {
                // TODO what if the bot drops the flag it has and picks it up
                //      again?
                //
                //      this shouldn't trigger the decrement
                flags -= 1;

                if flags == 0 {
                    return Ok(ControlFlow::Break(()));
                }
            }

            _ => (),
        }
    }
}
