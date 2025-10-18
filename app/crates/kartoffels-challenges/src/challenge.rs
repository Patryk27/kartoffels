use anyhow::Result;
use futures::future::BoxFuture;
use kartoffels_auth::Session;
use kartoffels_database::Database;
use kartoffels_ui::{Fade, Frame, Msg, MsgBtn, MsgLine, UiWidget};
use kartoffels_world_ui::ViewCtrl;
use kartoffels_worlds::Worlds;
use std::ops::Deref;
use std::sync::LazyLock;
use termwiz::input::KeyCode;
use tracing::debug;

#[derive(Clone, Debug)]
pub struct Challenge {
    def: &'static ChallengeDef,
}

impl Challenge {
    pub fn new(_db: Database, def: &'static ChallengeDef) -> Self {
        Self { def }
    }

    pub async fn run(
        &self,
        worlds: &Worlds,
        session: &Session,
        frame: &mut Frame,
        parent: impl UiWidget<()> + Copy,
    ) -> Result<bool> {
        debug!(id=?self.id, "run()");

        let msg = Msg::new(format!("play › {}", self.id))
            .lines(self.desc.to_vec())
            .btn(MsgBtn::escape("exit", false))
            .btn(MsgBtn::enter("start", true))
            .build();

        let mut fade = Fade::new(false);

        loop {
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
                        (self.run)(worlds, view)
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
}

impl Deref for Challenge {
    type Target = ChallengeDef;

    fn deref(&self) -> &Self::Target {
        self.def
    }
}

#[derive(Debug)]
pub struct ChallengeDef {
    pub id: &'static str,
    pub lead: &'static str,
    pub desc: &'static LazyLock<Vec<MsgLine>>,
    pub key: KeyCode,
    pub run: fn(&Worlds, ViewCtrl) -> BoxFuture<Result<()>>,
}
