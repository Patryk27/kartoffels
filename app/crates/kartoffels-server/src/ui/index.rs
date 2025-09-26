mod footer;
mod header;
mod menu;

use self::footer::*;
use self::header::*;
use self::menu::*;
use anyhow::Result;
use kartoffels_auth::Session;
use kartoffels_matches::Matches;
use kartoffels_ui::{Fade, Frame, UiWidget};
use kartoffels_worlds::Worlds;
use ratatui::layout::{Constraint, Layout};
use tracing::debug;

pub async fn run(
    matches: &Matches,
    worlds: &Worlds,
    session: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    let mut fade_in = true;

    loop {
        debug!("run()");

        match main(frame, parent, fade_in).await? {
            Event::Matches => {
                kartoffels_matches::ui::run(matches, session, frame, parent)
                    .await?;

                fade_in = false;
            }

            Event::Challenges => {
                kartoffels_challenges::ui::run(worlds, session, frame, parent)
                    .await?;

                fade_in = false;
            }

            Event::Sandbox => {
                kartoffels_sandbox::run(worlds, session, frame, parent).await?;

                fade_in = false;
            }

            Event::Tutorial => {
                kartoffels_tutorial::run(worlds, session, frame).await?;

                fade_in = true;
            }

            Event::Quit => {
                return Ok(());
            }
        }
    }
}

async fn main(
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
    fade_in: bool,
) -> Result<Event> {
    let mut fade = Fade::new(fade_in);

    loop {
        let event = frame
            .render(|ui| {
                let (menu, menu_size) = Menu::new(ui);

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
                    menu.render(ui);
                });

                Footer::render(ui);

                fade.render(ui);
            })
            .await?;

        if let Some(event @ Event::Tutorial) = event {
            fade.out(event);
            continue;
        }

        if let Some(event) = fade.poll().or(event) {
            return Ok(event);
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
