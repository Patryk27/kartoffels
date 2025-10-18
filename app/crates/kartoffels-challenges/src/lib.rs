mod challenges;

use self::challenges::*;
use anyhow::Result;
use kartoffels_auth::Session;
use kartoffels_ui::{Fade, Frame, Msg, MsgBtn, UiWidget};
use kartoffels_worlds::Worlds;
use ratatui::layout::Size;
use ratatui::widgets::{Paragraph, Wrap};
use std::sync::LazyLock;
use termwiz::input::KeyCode;
use tracing::debug;

static SIZE: LazyLock<Size> = LazyLock::new(|| {
    let width = Challenge::all().map(|chl| chl.lead.len()).max().unwrap();
    let width = (width as u16) + 4;
    let mut height = 4;

    for (idx, chl) in Challenge::all().enumerate() {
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

pub async fn run(
    worlds: &Worlds,
    session: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    debug!("run()");

    let mut fade = Fade::<()>::new(false);

    loop {
        let event = frame
            .render(|ui| {
                ui.catching(|ui| {
                    parent.render(ui);
                });

                ui.imodal(*SIZE, "play", |ui| {
                    ui.line("select challenge:");
                    ui.space(1);

                    for chl in Challenge::all() {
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
    let msg = Msg::new(format!("play › {}", chl.id))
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

                match ui.catching(|ui| ui.add(&msg)) {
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

        match fade.poll().or(event) {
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
