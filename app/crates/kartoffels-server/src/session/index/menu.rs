use super::Event;
use kartoffels_iface::{Ui, theme};
use ratatui::layout::Size;
use ratatui::style::Style;
use ratatui::widgets::{Block, Padding};
use termwiz::input::KeyCode;

#[derive(Debug)]
pub struct Menu {
    variant: Variant,
}

impl Menu {
    pub fn new<T>(ui: &Ui<T>) -> (Self, Size) {
        let variant = if ui.area.height >= 35 {
            Variant::Tall
        } else {
            Variant::Short
        };

        let size = {
            let mut height = 10;

            // `[q] quit`
            if ui.ty.is_ssh() {
                height += 2;
            }

            // Extra spacers for buttons
            if variant.is_tall() {
                height += 3;
            }

            Size { width: 50, height }
        };

        let this = Self { variant };

        (this, size)
    }

    pub fn render(self, ui: &mut Ui<Event>) {
        let block = Block::bordered()
            .border_style(Style::new().fg(theme::GREEN).bg(theme::BG))
            .padding(Padding::horizontal(1));

        ui.block(block, |ui| {
            ui.btn("matches", KeyCode::Char('m'), |btn| {
                btn.help("fight against other players (multi-player)")
                    .throwing(Event::Matches)
            });

            if self.variant.is_tall() {
                ui.space(1);
            }

            ui.btn("challenges", KeyCode::Char('c'), |btn| {
                btn.help("solve individual exercises (single-player)")
                    .throwing(Event::Challenges)
            });

            if self.variant.is_tall() {
                ui.space(1);
            }

            ui.btn("tutorial", KeyCode::Char('t'), |btn| {
                btn.help("learn how to play the game, quick & cheap")
                    .throwing(Event::Tutorial)
            });

            if self.variant.is_tall() {
                ui.space(1);
            }

            ui.btn("sandbox", KeyCode::Char('s'), |btn| {
                btn.help("experiment on a private world")
                    .throwing(Event::Sandbox)
            });

            if ui.ty.is_ssh() {
                if self.variant.is_tall() {
                    ui.space(1);
                }

                ui.btn("quit", KeyCode::Escape, |btn| {
                    btn.throwing(Event::Quit).centered()
                });
            }
        });
    }
}

#[derive(Clone, Copy, Debug)]
enum Variant {
    Short,
    Tall,
}

impl Variant {
    fn is_tall(&self) -> bool {
        matches!(self, Self::Tall)
    }
}
