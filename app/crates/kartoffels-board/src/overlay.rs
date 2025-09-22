use crate::{Event, Mode, View};
use kartoffels_tui::{FromMarkdown, Ui, theme};
use ratatui::style::Stylize;
use ratatui::text::Line;

#[cfg(feature = "testing")]
use kartoffels_tui::UiWidget;

#[cfg(feature = "testing")]
use kartoffels_world::prelude as w;

#[cfg(feature = "testing")]
use ratatui::text::Span;

#[derive(Debug)]
pub struct Overlay;

impl Overlay {
    pub fn render(ui: &mut Ui<Event>, view: &View) {
        // When testing, print the snapshot version - this makes assertions
        // more reliable because the test can simply say "wait until we see
        // v123" on the screen
        #[cfg(feature = "testing")]
        if let w::Clock::Manual { .. } = view.snapshot.clock {
            Span::raw(format!("v{}", view.snapshot.version)).render(ui);
        }

        match &view.mode {
            Mode::Default => {
                //
            }

            Mode::SpawningBot { .. } => {
                ui.with(|ui| {
                    ui.line(
                        Line::md("*left mouse button*: spawn bot")
                            .fg(theme::FG)
                            .bg(theme::BG),
                    );

                    ui.line(
                        Line::md("*esc*: stop spawning")
                            .fg(theme::FG)
                            .bg(theme::BG),
                    );
                });
            }
        }
    }
}
