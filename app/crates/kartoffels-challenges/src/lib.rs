mod challenge;
mod challenges;

pub(crate) use self::challenge::*;
pub(crate) use self::challenges::*;
use anyhow::Result;
use kartoffels_auth::Session;
use kartoffels_database::Database;
use kartoffels_ui::{Fade, Frame, UiWidget};
use kartoffels_worlds::Worlds;
use ratatui::layout::Size;
use ratatui::widgets::{Paragraph, Wrap};
use termwiz::input::KeyCode;
use tracing::debug;

#[derive(Clone, Debug)]
pub struct Challenges {
    chls: Vec<Challenge>,
    size: Size,
    worlds: Worlds,
}

impl Challenges {
    pub fn new(db: Database, worlds: Worlds) -> Self {
        let mut chls = Vec::new();

        for def in DEFS {
            chls.push(Challenge::new(db.clone(), def));
        }

        let size = {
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
        };

        Self { chls, size, worlds }
    }

    pub async fn run(
        &self,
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

                    ui.imodal(self.size, "play", |ui| {
                        ui.line("what are you up to?");
                        ui.space(1);

                        for chl in &self.chls {
                            ui.btn(chl.id, chl.key, |btn| {
                                btn.help(chl.lead).throwing(Some(chl))
                            });

                            ui.space(1);
                        }

                        ui.btn("exit", KeyCode::Escape, |btn| {
                            btn.throwing(None)
                        });
                    });

                    fade.render(ui);
                })
                .await?;

            match event {
                Some(Some(chl)) => {
                    if chl.run(&self.worlds, session, frame, parent).await? {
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
}
