mod footer;
mod header;
mod menu;

use self::footer::*;
use self::header::*;
use self::menu::*;
use anyhow::Result;
use kartoffels_auth::Session;
use kartoffels_challenges::Challenges;
use kartoffels_matches::Matches;
use kartoffels_ui::{Fade, Frame, UiWidget};
use kartoffels_worlds::Worlds;
use ratatui::layout::{Constraint, Layout};
use tracing::debug;

pub async fn run(
    chls: &Challenges,
    matches: &Matches,
    worlds: &Worlds,
    session: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    debug!("run()");

    let mut fade = Fade::new(true);

    loop {
        let event = frame
            .render(|ui| {
                let menu_size = Menu::size(ui);

                let [_, area, _] = Layout::horizontal([
                    Constraint::Fill(1),
                    Constraint::Length(Header::width()),
                    Constraint::Fill(1),
                ])
                .areas(ui.area);

                let [_, header_area, _, menu_area, _] = Layout::vertical([
                    Constraint::Fill(1),
                    Constraint::Length(Header::height()),
                    Constraint::Fill(1),
                    Constraint::Length(menu_size.height),
                    Constraint::Fill(1),
                ])
                .areas(area);

                let [_, menu_area, _] = Layout::horizontal([
                    Constraint::Fill(1),
                    Constraint::Length(menu_size.width),
                    Constraint::Fill(1),
                ])
                .areas(menu_area);

                ui.catching(|ui| {
                    ui.add(parent);
                });

                ui.at(header_area, |ui| {
                    Header::render(ui);
                });

                ui.at(menu_area, |ui| {
                    Menu::render(ui);
                });

                Footer::render(ui);

                fade.render(ui);
            })
            .await?;

        if let Some(event @ Event::Tutorial) = event {
            fade.out(event);
            continue;
        }

        match fade.poll().or(event) {
            Some(Event::Matches) => {
                kartoffels_matches::run(matches, session, frame, parent)
                    .await?;
            }

            Some(Event::Challenges) => {
                kartoffels_challenges::run(chls, session, frame, parent)
                    .await?;
            }

            Some(Event::Tutorial) => {
                kartoffels_tutorial::run(worlds, session, frame).await?;

                fade = Fade::new(true);
            }

            Some(Event::Sandbox) => {
                kartoffels_sandbox::run(worlds, session, frame, parent).await?;
            }

            Some(Event::Quit) => {
                return Ok(());
            }

            None => {
                //
            }
        }
    }
}

#[derive(Debug)]
enum Event {
    Matches,
    Challenges,
    Tutorial,
    Sandbox,
    Quit,
}
