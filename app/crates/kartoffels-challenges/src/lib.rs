mod acyclic_maze;
mod diamond_heist;
mod personal_roomba;

use anyhow::Result;
use futures::future::BoxFuture;
use kartoffels_auth::Session;
use kartoffels_board::{ViewConfig, ViewCtrl};
use kartoffels_config::Config;
use kartoffels_tui::{Fade, Frame, Ui, UiWidget};
use kartoffels_worlds::Worlds;
use ratatui::layout::Size;
use ratatui::widgets::{Paragraph, Wrap};
use termwiz::input::KeyCode;
use tracing::debug;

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

const CHALLENGES: &[Challenge] = &[
    acyclic_maze::CHALLENGE,
    diamond_heist::CHALLENGE,
    personal_roomba::CHALLENGE,
];

#[derive(Debug)]
struct Challenge {
    name: &'static str,
    desc: &'static str,
    key: KeyCode,
    run: for<'a> fn(
        &'a Config,
        &'a Worlds,
        ViewCtrl,
    ) -> BoxFuture<'a, Result<()>>,
}

pub async fn run(
    config: &Config,
    worlds: &Worlds,
    session: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    let mut fade_in = false;

    loop {
        debug!("run()");

        match main(config, frame, parent, fade_in).await? {
            Event::Play(challenge) => {
                kartoffels_board::run(config, session, frame, |view| {
                    (challenge.run)(config, worlds, view)
                })
                .await?;

                fade_in = true;
            }

            Event::GoBack => {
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
    let mut view = View::new();

    loop {
        let event = frame
            .render(|ui| {
                ui.catching(|ui| {
                    parent.render(ui);
                });

                view.render(ui);
                fade.render(ui);
            })
            .await?;

        if let Some(event @ Event::Play(_)) = event {
            fade.out(event);
            continue;
        }

        if let Some(event) = fade.poll().or(event) {
            return Ok(event);
        }
    }
}

#[derive(Debug)]
struct View {
    size: Size,
}

impl View {
    fn new() -> Self {
        let width = CHALLENGES.iter().map(|chl| chl.desc.len()).max().unwrap()
            as u16
            + 4;

        let mut height = 2;

        for (idx, chl) in CHALLENGES.iter().enumerate() {
            if idx > 0 {
                height += 1;
            }

            height += Paragraph::new(chl.desc)
                .wrap(Wrap::default())
                .line_count(width - 4) as u16;

            height += 1;
        }

        Self {
            size: Size { width, height },
        }
    }

    fn render(&mut self, ui: &mut Ui<Event>) {
        ui.imodal(self.size, "challenges", |ui| {
            for chl in CHALLENGES {
                ui.btn(chl.name, chl.key, |btn| {
                    btn.help(chl.desc).throwing(Event::Play(chl))
                });

                ui.space(1);
            }

            ui.btn("exit", KeyCode::Escape, |btn| btn.throwing(Event::GoBack));
        });
    }
}

#[derive(Debug)]
enum Event {
    Play(&'static Challenge),
    GoBack,
}
