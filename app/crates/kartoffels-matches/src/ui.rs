mod r#match;

use crate::{Match as MatchHandle, MatchMode, MatchTheme, Matches};
use anyhow::Result;
use kartoffels_auth::Session;
use kartoffels_ui::{Fade, Frame, Ui, UiWidget};
use ratatui::layout::Size;
use std::time::Instant;
use termwiz::input::KeyCode;
use tracing::debug;

pub async fn run(
    matches: &Matches,
    session: &Session,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    let mut fade_in = false;

    loop {
        debug!("run()");

        match main(matches, frame, parent, fade_in).await? {
            Event::GoBack => {
                return Ok(());
            }

            Event::Visit(mat) => {
                r#match::run(session, frame, mat).await?;

                fade_in = true;
            }
        }
    }
}

async fn main(
    matches: &Matches,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
    fade_in: bool,
) -> Result<Event> {
    let mut view = View::new(matches).await?;
    let mut fade = Fade::new(fade_in);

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

        match event {
            Some(InnerEvent::GoBack) => {
                if view.focus.is_some() {
                    view.focus = None;
                } else {
                    return Ok(Event::GoBack);
                }
            }

            Some(InnerEvent::FocusOn(focus)) => {
                view.focus = Some(focus);
            }

            Some(InnerEvent::Visit(mat)) => {
                fade.out(Event::Visit(mat));
            }

            None => {
                //
            }
        }

        if let Some(event) = fade.poll() {
            return Ok(event);
        }
    }
}

#[derive(Clone, Debug)]
enum Event {
    GoBack,
    Visit(MatchHandle),
}

#[derive(Clone, Debug)]
struct View {
    size: Size,
    matches: Vec<Match>,
    focus: Option<Focus>,
}

impl View {
    async fn new(matches: &Matches) -> Result<Self> {
        let matches = Match::new(matches);

        let mut size = matches
            .iter()
            .map(|mat| mat.size())
            .reduce(|lhs, rhs| Size {
                width: lhs.width.max(rhs.width),
                height: lhs.height + rhs.height + 1,
            })
            .unwrap_or_default();

        size.height += 2;

        Ok(Self {
            size,
            matches,
            focus: None,
        })
    }

    fn render(&mut self, ui: &mut Ui<InnerEvent>) {
        ui.imodal(self.size, "matches", |ui| {
            for mat in &self.matches {
                mat.render(ui, self.focus);
                ui.space(1);
            }

            ui.btn("back", KeyCode::Escape, |btn| {
                btn.throwing(InnerEvent::GoBack)
            });
        });
    }
}

#[derive(Clone, Debug)]
enum InnerEvent {
    GoBack,
    FocusOn(Focus),
    Visit(MatchHandle),
}

#[derive(Clone, Copy, Debug)]
enum Focus {
    Mode(MatchMode),
}

#[derive(Clone, Debug)]
struct Match {
    handle: MatchHandle,
    mode: MatchMode,
    theme: MatchTheme,
    best_bot: Option<MatchBot>,
    user_bot: Option<MatchBot>,
    next_round_at: Instant,
}

impl Match {
    fn new(matches: &Matches) -> Vec<Self> {
        matches
            .iter()
            .map(|mat| Self {
                handle: mat.clone(),
                mode: mat.mode(),
                theme: mat.theme(),
                best_bot: None,
                user_bot: None,
                next_round_at: mat.next_round_at().into(),
            })
            .collect()
    }

    fn size(&self) -> Size {
        Size {
            width: 4
                + self.mode.label().len() as u16
                + 3
                + self.theme.label().len() as u16
                + 8, // TODO "in xxx seconds"

            height: 2
                + self.best_bot.is_some() as u16
                + self.user_bot.is_some() as u16,
        }
    }

    fn render(&self, ui: &mut Ui<InnerEvent>, focus: Option<Focus>) {
        let label = format!("{} @ {}", self.mode.label(), self.theme.label());

        let key = match focus {
            None => self.mode.key(),

            Some(Focus::Mode(mode)) => {
                if self.mode == mode {
                    self.theme.key()
                } else {
                    KeyCode::Meta
                }
            }
        };

        let enabled = match focus {
            None => true,
            Some(Focus::Mode(mode)) => self.mode == mode,
        };

        ui.enabled(enabled, |ui| {
            ui.btn(label, key, |btn| {
                let btn = match focus {
                    None => {
                        // TODO if mouse-pressed, always throw Event::Join
                        btn.throwing(InnerEvent::FocusOn(Focus::Mode(
                            self.mode,
                        )))
                    }

                    Some(Focus::Mode(mode)) => {
                        if self.mode == mode {
                            btn.throwing(InnerEvent::Visit(self.handle.clone()))
                        } else {
                            btn
                        }
                    }
                };

                let next_round_in = self
                    .next_round_at
                    .checked_duration_since(Instant::now())
                    .map(|dur| dur.as_secs())
                    .unwrap_or_default();

                btn.help(format!("next round in {next_round_in}s"))
            });
        });
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MatchBot {
    name: String,
    score: u32,
}
