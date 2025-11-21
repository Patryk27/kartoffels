use crate::Match;
use anyhow::Result;
use futures::future::BoxFuture;
use kartoffels_auth::Session;
use kartoffels_ui::Frame;
use kartoffels_world_ui::ViewCtrl;
use ratatui::layout::Size;
use std::future::pending;
use termwiz::input::KeyCode;
use tracing::debug;

pub async fn run(
    session: &Session,
    frame: &mut Frame,
    mat: Match,
) -> Result<()> {
    debug!(def=?mat.id(), "run()");

    kartoffels_world_ui::run(session, frame, |view| main(mat, view)).await?;

    Ok(())
}

fn main(mat: Match, view: ViewCtrl) -> BoxFuture<'static, Result<()>> {
    Box::pin(async move {
        view.visit(&mat.world()).await?;

        let event = view
            .open_modal(move |ui| {
                let size = Size {
                    width: 32,
                    height: 8,
                };

                ui.imodal(size, "match", |ui| {
                    ui.row(|ui| {
                        ui.btn("go-back", KeyCode::Escape, |btn| {
                            btn.throwing(Event::GoBack)
                        });

                        ui.rtl(|ui| {
                            ui.btn("visit", KeyCode::Enter, |btn| {
                                btn.throwing(Event::Visit)
                            });
                        });
                    });
                });
            })
            .await?;

        match event {
            Event::GoBack => Ok(()),

            Event::Visit => {
                view.close_modal().await?;

                pending().await
            }
        }
    })
}

enum Event {
    GoBack,
    Visit,
}
