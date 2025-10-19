mod challenge;

use crate::{Challenges, DEFS};
use anyhow::Result;
use kartoffels_auth::Session;
use kartoffels_ui::{Fade, Frame, UiWidget};
use ratatui::layout::Size;
use ratatui::widgets::{Paragraph, Wrap};
use std::sync::LazyLock;
use termwiz::input::KeyCode;
use tracing::debug;

static SIZE: LazyLock<Size> = LazyLock::new(|| {
    let width = DEFS.iter().map(|chl| chl.lead.len()).max().unwrap();
    let width = (width as u16) + 4;
    let mut height = 4;

    for (idx, chl) in DEFS.iter().enumerate() {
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
    challenges: &Challenges,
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
                    ui.line("what are you up to today?");
                    ui.space(1);

                    for chl in challenges.items.iter() {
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
            Some(Some(challenge)) => {
                if challenge::run(
                    &challenges.worlds,
                    session,
                    frame,
                    parent,
                    challenge,
                )
                .await?
                {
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
