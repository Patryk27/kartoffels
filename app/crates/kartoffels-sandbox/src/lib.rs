mod ctrl;
mod size;
mod theme;
mod theme_def;

pub(crate) use self::size::*;
pub(crate) use self::theme::*;
pub(crate) use self::theme_def::*;
use anyhow::Result;
use glam::uvec2;
use kartoffels_auth::Session;
use kartoffels_ui::{Fade, Frame, Ui, UiWidget};
use kartoffels_world::prelude as w;
use kartoffels_worlds::Worlds;
use ratatui::layout::Size as RSize;
use termwiz::input::KeyCode;
use tracing::debug;

#[derive(Clone, Debug)]
pub struct Sandbox {
    worlds: Worlds,
}

impl Sandbox {
    pub fn new(worlds: Worlds) -> Self {
        Self { worlds }
    }

    pub async fn run(
        &self,
        session: &Session,
        frame: &mut Frame,
        parent: impl UiWidget<()> + Copy,
    ) -> Result<()> {
        let mut fade_in = false;

        // We keep those outside `main()`, because we want to preserve settings
        // when user goes back to the view, for convenience
        let mut size = Size::Medium;
        let mut theme = Theme::Cave;

        loop {
            debug!("run()");

            if let Some(theme) =
                main(frame, parent, fade_in, &mut size, &mut theme).await?
            {
                kartoffels_world_ui::run(session, frame, |view| {
                    ctrl::run(&self.worlds, theme, view)
                })
                .await?;

                fade_in = true;
            } else {
                return Ok(());
            }
        }
    }
}

async fn main(
    frame: &mut Frame,
    parent: impl UiWidget<()> + Copy,
    fade_in: bool,
    size: &mut Size,
    theme: &mut Theme,
) -> Result<Option<ThemeDef>> {
    let mut view = View {
        size,
        theme,
        focus: None,
    };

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

        if let Some(event) = event {
            match event {
                Event::GoBack => {
                    if view.focus.is_some() {
                        view.focus = None;
                    } else {
                        return Ok(None);
                    }
                }

                Event::Confirm => {
                    fade.out(view.confirm());
                }

                Event::FocusOn(val) => {
                    view.focus = val;
                }

                Event::SetSize(val) => {
                    *view.size = val;
                    view.focus = None;
                }

                Event::SetTheme(val) => {
                    *view.theme = val;
                    view.focus = None;
                }
            }
        }

        if let Some(event) = fade.poll() {
            return Ok(Some(event));
        }
    }
}

#[derive(Debug)]
struct View<'a> {
    size: &'a mut Size,
    theme: &'a mut Theme,
    focus: Option<Focus>,
}

impl View<'_> {
    fn render(&mut self, ui: &mut Ui<Event>) {
        ui.imodal(self.size(), self.title(), |ui| {
            self.render_body(ui);
            self.render_footer(ui);
        });
    }

    fn size(&self) -> RSize {
        RSize {
            width: 44,

            height: match &self.focus {
                None => 4,
                Some(Focus::Size) => Size::height() + 2,
                Some(Focus::Theme) => Theme::height() + 2,
            },
        }
    }

    fn title(&self) -> &'static str {
        match &self.focus {
            None => "sandbox",
            Some(Focus::Size) => "sandbox › choose-size",
            Some(Focus::Theme) => "sandbox › choose-theme",
        }
    }

    fn render_body(&self, ui: &mut Ui<Event>) {
        match &self.focus {
            None => {
                Size::render_btn(ui, self.size);
                Theme::render_btn(ui, self.theme);
            }
            Some(Focus::Size) => {
                Size::render_form(ui);
            }
            Some(Focus::Theme) => {
                Theme::render_form(ui);
            }
        }
    }

    fn render_footer(&self, ui: &mut Ui<Event>) {
        ui.space(1);

        ui.row(|ui| {
            ui.btn("exit", KeyCode::Escape, |btn| btn.throwing(Event::GoBack));

            if self.focus.is_none() {
                ui.btn("create", KeyCode::Enter, |btn| {
                    btn.right_aligned().throwing(Event::Confirm)
                });
            }
        });
    }

    fn confirm(&self) -> ThemeDef {
        match self.theme {
            Theme::Arena => {
                let radius = match self.size {
                    Size::Tiny => 4,
                    Size::Small => 8,
                    Size::Medium => 16,
                    Size::Large => 24,
                };

                ThemeDef::Arena(w::Arena::new(radius))
            }

            Theme::Cave => {
                let size = match self.size {
                    Size::Tiny => uvec2(16, 8),
                    Size::Small => uvec2(24, 16),
                    Size::Medium => uvec2(64, 32),
                    Size::Large => uvec2(128, 64),
                };

                ThemeDef::Cave(w::Cave::new(size))
            }
        }
    }
}

#[derive(Debug)]
enum Event {
    GoBack,
    Confirm,
    FocusOn(Option<Focus>),
    SetSize(Size),
    SetTheme(Theme),
}

#[derive(Debug, PartialEq, Eq)]
enum Focus {
    Size,
    Theme,
}
