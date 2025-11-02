use crate::Challenge;
use anyhow::{Context, Result};
use kartoffels_ui::Button;
use kartoffels_world_ui::ViewCtrl;
use kartoffels_worlds::World;
use ratatui::layout::{Constraint, Layout, Size};
use termwiz::input::KeyCode;
use tracing::debug;

pub async fn run(
    challenge: &Challenge,
    world: &World,
    view: &ViewCtrl,
) -> Result<Event> {
    debug!("run()");

    let fw = view
        .firmware()
        .await
        .context("couldn't get firmware")?
        .context("couldn't get firmware")?;

    let _ticks = (challenge.eval)(world, &fw).await?;

    // ---

    let size = Size {
        width: 32,
        height: 16,
    };

    let title = format!("{} › summary", challenge.id);

    view.open_modal(move |ui| {
        ui.imodal(size, &title, |ui| {
            ui.line("best by time*:");
            ui.line("best by size:");

            ui.row(|ui| {
                let retry = Button::new("retry", KeyCode::Char('r'))
                    .throwing(Event::Retry);

                let exit =
                    Button::new("exit", KeyCode::Enter).throwing(Event::Exit);

                let [retry_area, _, exit_area] = Layout::horizontal([
                    Constraint::Length(retry.width()),
                    Constraint::Fill(1),
                    Constraint::Length(exit.width()),
                ])
                .areas(ui.area);

                ui.add_at(retry_area, retry);
                ui.add_at(exit_area, exit);
            });
        });
    })
    .await
}

#[derive(Debug)]
pub enum Event {
    Retry,
    Exit,
}
