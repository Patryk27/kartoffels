mod summary;

use crate::{Challenge, ChallengeScoreQuery, ChallengeScores};
use anyhow::{Context, Result};
use kartoffels_auth::Session;
use kartoffels_ui::{Button, Fade, Frame, MsgBody, MsgBuilder, Ui, UiWidget};
use kartoffels_world::prelude as w;
use kartoffels_worlds::Worlds;
use ratatui::layout::{Constraint, Layout, Size};
use ratatui::style::Stylize;
use termwiz::input::KeyCode;
use tracing::debug;

pub async fn run(
    worlds: &Worlds,
    session: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
    challenge: &Challenge,
) -> Result<bool> {
    debug!(id=?challenge.id, "run()");

    let mut view = View::new(session, challenge).await?;

    loop {
        let event = frame
            .render(|ui| {
                ui.catching(|ui| {
                    parent.render(ui);
                });

                view.render(ui);
            })
            .await?;

        match view.handle(event) {
            Some(OutEvent::Start) => {
                let world = worlds
                    .create(w::Config {
                        policy: w::Policy {
                            breakpoints: true,
                            respawn: false,
                        },
                        ..worlds.config()
                    })
                    .await
                    .context("couldn't create world")?;

                loop {
                    let event = kartoffels_world_ui::run(
                        session,
                        frame,
                        async |view| {
                            (challenge.play)(&world, &view).await?;
                            world.pause().await?;

                            summary::run(challenge, &world, &view).await
                        },
                    )
                    .await?;

                    match event {
                        Some(summary::Event::Retry) => {
                            world.reset().await?;
                            continue;
                        }
                        Some(summary::Event::Exit) | None => {
                            return Ok(true);
                        }
                    }
                }
            }

            Some(OutEvent::Exit) => {
                return Ok(false);
            }

            None => {
                //
            }
        }
    }
}

#[derive(Debug)]
struct View {
    tab: Tab,
    fade: Fade<OutEvent>,
    title: String,
    description: MsgBody,
    leaderboard: Leaderboard,
}

impl View {
    async fn new(session: &Session, challenge: &Challenge) -> Result<Self> {
        let title = format!("play › {}", challenge.id);

        let description = MsgBuilder::default()
            .lines(challenge.desc.to_vec())
            .build_body();

        let leaderboard = Leaderboard::new(session, challenge)
            .await
            .context("couldn't build leaderboard")?;

        Ok(Self {
            tab: Default::default(),
            fade: Fade::new(false),
            title,
            description,
            leaderboard,
        })
    }

    fn size<T>(&self, ui: &Ui<T>) -> Size {
        let mut size = match self.tab {
            Tab::Description => self.description.size(ui),

            Tab::Leaderboard => {
                self.leaderboard.size(self.description.size(ui).width)
            }
        };

        size.height += 3;
        size
    }

    fn render(&mut self, ui: &mut Ui<Event>) {
        let size = self.size(ui);

        ui.imodal(size, &self.title, |ui| {
            match self.tab {
                Tab::Description => {
                    ui.add(&self.description);
                }
                Tab::Leaderboard => {
                    ui.add(&self.leaderboard);
                }
            }

            ui.space(1);
            ui.add(&Footer { tab: self.tab });
        });

        self.fade.render(ui);
    }

    fn handle(&mut self, event: Option<Event>) -> Option<OutEvent> {
        self.fade.poll().or_else(|| match event? {
            Event::ChangeTab(tab) => {
                self.tab = tab;
                None
            }

            Event::Start => {
                self.fade.out(OutEvent::Start);
                None
            }

            Event::Exit => Some(OutEvent::Exit),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Tab {
    #[default]
    Description,
    Leaderboard,
}

impl Tab {
    fn all() -> impl Iterator<Item = Self> {
        [Self::Description, Self::Leaderboard].into_iter()
    }

    fn btn(&self) -> Button<'static, Event> {
        match self {
            Self::Description => Button::new("description", KeyCode::Char('d')),
            Self::Leaderboard => Button::new("leaderboard", KeyCode::Char('l')),
        }
        .throwing(Event::ChangeTab(*self))
    }
}

#[derive(Clone, Debug)]
struct Leaderboard {
    best: ChallengeScores,
    user: Option<ChallengeScores>,
}

impl Leaderboard {
    async fn new(session: &Session, challenge: &Challenge) -> Result<Self> {
        let best = challenge
            .scores(ChallengeScoreQuery::Best { count: 5 })
            .await
            .context("couldn't get best scores")?;

        let user = if let Some(user_id) = session.user_id() {
            Some(
                challenge
                    .scores(ChallengeScoreQuery::BestOf { user_id, count: 5 })
                    .await
                    .context("couldn't get user scores")?,
            )
        } else {
            None
        };

        Ok(Self { best, user })
    }

    fn size(&self, width: u16) -> Size {
        let mut height = 2 + self.best.by_size.len() + self.best.by_time.len();

        if let Some(user) = &self.user {
            height += 3 + user.by_size.len() + user.by_time.len();
        }

        Size {
            width,
            height: height as u16,
        }
    }
}

impl<T> UiWidget<T> for &Leaderboard {
    type Response = ();

    fn render(self, ui: &mut Ui<T>) -> Self::Response {
        ui.line("TODO");
    }
}

#[derive(Debug)]
struct Footer {
    tab: Tab,
}

impl UiWidget<Event> for &Footer {
    type Response = ();

    fn render(self, ui: &mut Ui<Event>) -> Self::Response {
        ui.row(|ui| {
            for (idx, tab) in Tab::all().enumerate() {
                if idx > 0 {
                    ui.span(" • ");
                }

                ui.add(if self.tab == tab {
                    tab.btn().bold()
                } else {
                    tab.btn()
                });
            }
        });

        ui.row(|ui| {
            let exit =
                Button::new("exit", KeyCode::Escape).throwing(Event::Exit);

            let start =
                Button::new("start", KeyCode::Enter).throwing(Event::Start);

            let [exit_area, _, start_area] = Layout::horizontal([
                Constraint::Length(exit.width()),
                Constraint::Fill(1),
                Constraint::Length(start.width()),
            ])
            .areas(ui.area);

            ui.add_at(exit_area, exit);
            ui.add_at(start_area, start);
        });
    }
}

#[derive(Debug)]
enum Event {
    ChangeTab(Tab),
    Start,
    Exit,
}

#[derive(Debug)]
enum OutEvent {
    Start,
    Exit,
}
