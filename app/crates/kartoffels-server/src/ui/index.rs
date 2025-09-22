mod footer;
mod header;
mod menu;

use self::footer::*;
use self::header::*;
use self::menu::*;
use anyhow::Result;
use kartoffels_auth::Session;
use kartoffels_config::Config;
use kartoffels_matches::Matches;
use kartoffels_tui::{Fade, Frame, UiWidget};
use kartoffels_worlds::Worlds;
use ratatui::layout::{Constraint, Layout};
use tracing::debug;

pub async fn run(
    config: &Config,
    matches: &Matches,
    worlds: &Worlds,
    session: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    let mut fade_in = true;

    loop {
        debug!("run()");

        match main(config, frame, parent, fade_in).await? {
            Event::Matches => {
                kartoffels_matches::run(
                    config, matches, session, frame, parent,
                )
                .await?;

                fade_in = false;
            }

            Event::Challenges => {
                kartoffels_challenges::run(
                    config, worlds, session, frame, parent,
                )
                .await?;

                fade_in = false;
            }

            Event::Sandbox => {
                kartoffels_sandbox::run(config, worlds, session, frame, parent)
                    .await?;

                fade_in = false;
            }

            Event::Tutorial => {
                kartoffels_tutorial::run(config, worlds, session, frame)
                    .await?;

                fade_in = true;
            }

            Event::Quit => {
                return Ok(());
            }
        }
    }
}

async fn main(
    config: &Config,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
    fade_in: bool,
) -> Result<Event> {
    let mut fade = Fade::new(config, fade_in);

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

                Footer::render(config, ui);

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
