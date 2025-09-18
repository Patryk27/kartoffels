mod r#match;
mod match_mode;
mod match_theme;

pub(crate) use self::r#match::*;
pub(crate) use self::match_mode::*;
pub(crate) use self::match_theme::*;
use anyhow::Result;
use chrono::{DateTime, Utc};
use kartoffels_iface::{Frame, Ui, UiWidget};
use r#match::Match;
use ratatui::layout::Size;
use termwiz::input::KeyCode;
use tracing::debug;

#[derive(Debug)]
pub struct Matches {
    matches: Vec<Match>,
}

pub async fn init(store: &Store) -> Matches {
    let mut matches = Vec::new();

    for mode in MatchMode::all() {
        for theme in MatchTheme::all() {
            matches.push(Match::new(store, mode, theme));
        }
    }

    Matches { matches }
}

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
    async fn new(_store: &Store, _sess: &Session) -> Result<Self> {
        let matches = MatchWidget::all();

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
    fn all() -> Vec<Self> {
        let mut matches = Vec::new();

        for mode in MatchMode::all() {
            for theme in MatchTheme::all() {
                matches.push(MatchWidget {
                    mode,
                    theme,
                    best_bot: None,
                    user_bot: None,
                    next_round: Utc::now(),
                });
            }
        }

        matches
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

                btn.help(format!("next round in ..."))
            });
        });
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MatchBot {
    name: String,
    score: u32,
}
