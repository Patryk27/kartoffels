#![allow(dead_code)] // TODO

mod r#match;
mod match_mode;
mod match_theme;

pub(crate) use self::r#match::*;
pub(crate) use self::match_mode::*;
pub(crate) use self::match_theme::*;
use anyhow::Result;
use chrono::{DateTime, Utc};
use kartoffels_iface::{Frame, Ui, UiWidget};
use ratatui::layout::Size;
use std::sync::Arc;
use termwiz::input::KeyCode;
use tracing::debug;

#[derive(Clone, Debug)]
pub struct Matches {
    entries: Arc<Vec<Match>>,
}

impl Matches {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut entries = Vec::new();

        for mode in MatchMode::all() {
            for theme in MatchTheme::all() {
                entries.push(Match::new(mode, theme));
            }
        }

        Self {
            entries: Arc::new(entries),
        }
    }
}

pub async fn run(
    matches: &Matches,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<()> {
    loop {
        debug!("run()");

        match main(matches, frame, parent).await? {
            Event::GoBack => {
                return Ok(());
            }

            Event::Join(_, _) => {
                todo!();
            }

            Event::FocusOn(_) => {
                unreachable!();
            }
        }
    }
}

async fn main(
    matches: &Matches,
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
) -> Result<Event> {
    let mut view = View::new(matches).await?;

    loop {
        let event = frame
            .render(|ui| {
                ui.catching(|ui| {
                    parent.render(ui);
                });

                view.render(ui);
            })
            .await?;

        match event {
            Some(Event::GoBack) => {
                if view.focus.is_some() {
                    view.focus = None;
                } else {
                    return Ok(Event::GoBack);
                }
            }

            Some(Event::FocusOn(focus)) => {
                view.focus = Some(focus);
            }

            Some(event @ Event::Join(_, _)) => {
                return Ok(event);
            }

            None => {
                //
            }
        }
    }
}

#[derive(Clone, Debug)]
enum Event {
    GoBack,
    FocusOn(Focus),
    Join(MatchMode, MatchTheme),
}

#[derive(Clone, Debug)]
struct View {
    size: Size,
    matches: Vec<MatchWidget>,
    focus: Option<Focus>,
}

impl View {
    async fn new(matches: &Matches) -> Result<Self> {
        let matches = MatchWidget::new(matches);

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

    fn render(&mut self, ui: &mut Ui<Event>) {
        ui.imodal(self.size, "matches", |ui| {
            for mat in &self.matches {
                mat.render(ui, self.focus);
                ui.space(1);
            }

            ui.btn("back", KeyCode::Escape, |btn| btn.throwing(Event::GoBack));
        });
    }
}

#[derive(Clone, Copy, Debug)]
enum Focus {
    Mode(MatchMode),
}

#[derive(Clone, Debug)]
struct MatchWidget {
    mode: MatchMode,
    theme: MatchTheme,
    best_bot: Option<MatchBot>,
    user_bot: Option<MatchBot>,
    next_round: DateTime<Utc>,
}

impl MatchWidget {
    fn new(matches: &Matches) -> Vec<Self> {
        matches
            .entries
            .iter()
            .map(|mat| Self {
                mode: mat.mode(),
                theme: mat.theme(),
                best_bot: None,
                user_bot: None,
                next_round: Utc::now(),
            })
            .collect()
    }

    fn size(&self) -> Size {
        Size {
            width: 4
                + self.mode.label().len() as u16
                + 3
                + self.theme.label().len() as u16,

            height: 2
                + self.best_bot.is_some() as u16
                + self.user_bot.is_some() as u16,
        }
    }

    fn render(&self, ui: &mut Ui<Event>, focus: Option<Focus>) {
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
                        btn.throwing(Event::FocusOn(Focus::Mode(self.mode)))
                    }

                    Some(Focus::Mode(mode)) => {
                        if self.mode == mode {
                            btn.throwing(Event::Join(self.mode, self.theme))
                        } else {
                            btn
                        }
                    }
                };

                btn.help("next round in ...")
            });
        });
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MatchBot {
    name: String,
    score: u32,
}
