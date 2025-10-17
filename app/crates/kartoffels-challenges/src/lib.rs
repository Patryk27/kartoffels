mod acyclic_maze;
mod diamond_heist;
mod personal_roomba;

use anyhow::Result;
use futures::future::BoxFuture;
use kartoffels_auth::Session;
use kartoffels_ui::{Fade, Frame, Msg, MsgBtn, MsgLine, UiWidget};
use kartoffels_world_ui::{ViewConfig, ViewCtrl};
use kartoffels_worlds::Worlds;
use ratatui::layout::Size;
use ratatui::widgets::{Paragraph, Wrap};
use std::sync::LazyLock;
use termwiz::input::KeyCode;
use tracing::debug;

static CHALLENGES: &[Challenge] = &[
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
    id: &'static str,
    lead: &'static str,
    desc: &'static LazyLock<Vec<MsgLine>>,
    key: KeyCode,
    run: fn(&Worlds, ViewCtrl) -> BoxFuture<Result<()>>,
}

pub async fn run(
    worlds: &Worlds,
    session: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    static SIZE: LazyLock<Size> = LazyLock::new(|| {
        let width = CHALLENGES.iter().map(|chl| chl.lead.len()).max().unwrap();
        let width = (width as u16) + 4;

        let mut height = 2;

        for (idx, chl) in CHALLENGES.iter().enumerate() {
            if idx > 0 {
                height += 1;
            }

            height += Paragraph::new(chl.lead)
                .wrap(Wrap::default())
                .line_count(width - 4) as u16;

            height += 1;
        }

        Size { width, height }
    });

    let mut fade = Fade::<()>::new(false);

    loop {
        debug!("run()");

        let event = frame
            .render(|ui| {
                ui.catching(|ui| {
                    parent.render(ui);
                });

                ui.imodal(*SIZE, "challenges", |ui| {
                    for chl in CHALLENGES {
                        ui.btn(chl.id, chl.key, |btn| {
                            btn.help(chl.lead).throwing(Some(chl))
                        });

                        ui.space(1);
                    }

                    ui.btn("exit", KeyCode::Escape, |btn| btn.throwing(None));
                });

                fade.render(ui);
            })
            .await?;

        match event {
            Some(Some(chl)) => {
                if open(worlds, session, frame, parent, chl).await? {
                    fade = Fade::new(true);
                }
            }
            Some(None) => {
                return Ok(());
            }
            None => {
                //
            }
        }
    }
}

async fn open(
    worlds: &Worlds,
    session: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
    chl: &'static Challenge,
) -> Result<bool> {
    let msg = Msg::new(format!("challenges › {}", chl.id))
        .lines(chl.desc.to_vec())
        .btn(MsgBtn::escape("exit", false))
        .btn(MsgBtn::enter("start", true))
        .build();

    let mut fade = Fade::new(false);

    loop {
        debug!(id=?chl.id, "open()");

        let event = frame
            .render(|ui| {
                ui.catching(|ui| {
                    parent.render(ui);
                });

                let event = ui.catching(|ui| {
                    ui.add(&msg);
                });

                match event {
                    Some(true) => {
                        fade.out(true);
                    }
                    Some(false) => {
                        ui.throw(false);
                    }
                    None => {
                        //
                    }
                }

                fade.render(ui);
            })
            .await?;

        match event.or(fade.poll()) {
            Some(true) => {
                kartoffels_world_ui::run(session, frame, |view| {
                    (chl.run)(worlds, view)
                })
                .await?;

                return Ok(true);
            }

            Some(false) => {
                return Ok(false);
            }

            None => {
                continue;
            }
        }
    }
}
