#![allow(dead_code)] // TODO

use anyhow::Result;
use chrono::{DateTime, Utc};
use kartoffels_iface::{Frame, Ui, UiWidget};
use kartoffels_store::{Session, Store};
use ratatui::layout::Size;
use termwiz::input::KeyCode;
use tracing::debug;

pub async fn run(
    store: &Store,
    sess: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    loop {
        debug!("run()");

        match main(store, sess, frame, parent).await? {
            Event::GoBack => {
                return Ok(());
            }

            Event::Join => todo!(),
        }
    }
}

async fn main(
    store: &Store,
    sess: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<Event> {
    let mut view = View::new(store, sess).await?;

    loop {
        let event = frame
            .render(|ui| {
                ui.catching(|ui| {
                    parent.render(ui);
                });

                view.render(ui);
            })
            .await?;

        if let Some(event) = event {
            return Ok(event);
        }
    }
}

#[derive(Clone, Debug)]
enum Event {
    GoBack,
    Join,
}

#[derive(Clone, Debug)]
struct View {
    size: Size,
    matches: Vec<Match>,
}

impl View {
    async fn new(_store: &Store, _sess: &Session) -> Result<Self> {
        Ok(Self {
            size: Size {
                width: 16,
                height: 8,
            },
            matches: Vec::new(),
        })
    }

    fn render(&mut self, ui: &mut Ui<Event>) {
        ui.imodal(self.size, "matches", |ui| {
            ui.btn("back", KeyCode::Escape, |btn| btn.throwing(Event::GoBack));
        });
    }
}

#[derive(Clone, Debug)]
struct Match {
    mode: Mode,
    theme: Theme,
    best: Option<Bot>,
    user: Option<Bot>,
    next_round: DateTime<Utc>,
}

#[derive(Clone, Debug)]
struct Bot {
    name: String,
    score: u32,
}

#[derive(Clone, Copy, Debug)]
enum Mode {
    Deathmatch,
    LastBotStanding,
}

impl Mode {
    fn key(&self) -> KeyCode {
        match self {
            Self::Deathmatch => KeyCode::Char('d'),
            Self::LastBotStanding => KeyCode::Char('l'),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Theme {
    Arena,
    Cave,
}

impl Theme {
    fn key(&self) -> KeyCode {
        match self {
            Self::Arena => KeyCode::Char('a'),
            Self::Cave => KeyCode::Char('c'),
        }
    }
}
