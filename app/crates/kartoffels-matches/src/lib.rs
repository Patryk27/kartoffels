use anyhow::Result;
use chrono::{DateTime, Utc};
use kartoffels_iface::{Frame, UiWidget};
use kartoffels_store::{Session, Store};
use termwiz::input::KeyCode;
use tracing::debug;

pub async fn run(
    store: &Store,
    _sess: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    loop {
        debug!("run()");

        main(store, frame, parent).await?;
    }
}

async fn main(
    _store: &Store,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    loop {
        let _event: Option<()> = frame
            .render(|ui| {
                ui.catching(|ui| {
                    parent.render(ui);
                });

                // view.render(ui);
                // fade.render(ui);
            })
            .await?;

        // if let Some(event @ Event::Play(_)) = event {
        //     fade.out(event);
        //     continue;
        // }

        // if let Some(event) = fade.poll().or(event) {
        //     return Ok(event);
        // }
    }
}

#[derive(Clone, Debug)]
struct View {
    matches: Vec<Match>,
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
