use super::Event;
use kartoffels_ui::{Ui, theme};
use ratatui::layout::Size;
use ratatui::style::Style;
use ratatui::widgets::{Block, Padding};
use termwiz::input::KeyCode;

#[derive(Debug)]
pub struct Menu;

impl Menu {
    pub fn size<T>(ui: &Ui<T>) -> Size {
        let mut height = 13;

        // `[q] quit`
        if ui.ty.is_ssh() {
            height += 2;
        }

        Size { width: 50, height }
    }

    pub fn render(ui: &mut Ui<Event>) {
        let block = Block::bordered()
            .border_style(Style::new().fg(theme::GREEN).bg(theme::BG))
            .padding(Padding::horizontal(1));

        ui.block(block, |ui| {
            ui.btn("matches", KeyCode::Char('m'), |btn| {
                btn.help("fight against other players")
                    .throwing(Event::Matches)
            });

            ui.space(1);

            ui.btn("challenges", KeyCode::Char('c'), |btn| {
                btn.help("solve puzzles, good for brain")
                    .throwing(Event::Challenges)
            });

            ui.space(1);

            ui.btn("sandbox", KeyCode::Char('s'), |btn| {
                btn.help("carry out experiments in private")
                    .throwing(Event::Sandbox)
            });

            ui.space(1);

            ui.btn("tutorial", KeyCode::Char('t'), |btn| {
                btn.help("learn how to play the game, quick & cheap")
                    .throwing(Event::Tutorial)
            });

            if ui.ty.is_ssh() {
                ui.space(1);

                ui.btn("quit", KeyCode::Escape, |btn| {
                    btn.throwing(Event::Quit).centered()
                });
            }
        });
    }
}
