use crate::Event;
use anyhow::anyhow;
use kartoffels_iface::{LineEdit, Ui};
use kartoffels_world::prelude as w;
use ratatui::layout::Size;
use termwiz::input::{InputEvent, KeyCode};

#[derive(Debug, Default)]
pub struct JoinBotModal {
    id: LineEdit,
}

impl JoinBotModal {
    pub fn render(&mut self, ui: &mut Ui<Event>, world: &w::Snapshot) {
        let size = Size {
            width: 26,
            height: 4,
        };

        ui.imodal(size, "join-bot", |ui| {
            ui.line("enter bot id:");
            ui.add(&mut self.id);
            ui.space(1);

            ui.row(|ui| {
                ui.btn("close", KeyCode::Escape, |btn| {
                    btn.throwing(Event::CloseModal)
                });

                if ui
                    .btn("join", KeyCode::Enter, |btn| btn.right_aligned())
                    .pressed
                {
                    self.handle_confirm(ui, world);
                }
            });

            if let Some(InputEvent::Paste(_)) = ui.event
                && self.id.value().len() == w::BotId::LENGTH
            {
                self.handle_confirm(ui, world);
            }
        });
    }

    fn handle_confirm(&self, ui: &mut Ui<Event>, world: &w::Snapshot) {
        let id = self.id.value().trim();

        if id.is_empty() {
            ui.throw(Event::CloseModal);
            return;
        }

        let Ok(id) = id.parse() else {
            ui.throw(Event::OpenErrorModal {
                error: anyhow!("`{id}` is not a valid bot id")
                    .context("couldn't join bot"),
            });

            return;
        };

        if !world.bots.has(id) {
            ui.throw(Event::OpenErrorModal {
                error: anyhow!("bot `{id}` not found")
                    .context("couldn't join bot"),
            });

            return;
        }

        ui.throw(Event::JoinBot { id });
    }
}
