use crate::{Event as ParentEvent, Modal};
use kartoffels_tui::{Button, Ui, UiWidget, theme};
use kartoffels_world::prelude as w;
use ratatui::layout::{Constraint, Layout, Size};
use ratatui::style::Stylize;
use ratatui::widgets::{Cell, Row, Table};
use termwiz::input::KeyCode;

pub struct InspectBotModal {
    id: w::BotId,
    parent: Option<Box<Modal>>,
}

impl InspectBotModal {
    pub fn new(id: w::BotId, parent: Option<Box<Modal>>) -> Self {
        Self { id, parent }
    }

    pub fn render(&mut self, ui: &mut Ui<ParentEvent>, world: &w::Snapshot) {
        let event = ui.catching(|ui| {
            let area = Size {
                width: ui.area.width - 8,
                height: ui.area.height - 4,
            };

            let title = format!("bots › {}", self.id);

            ui.imodal(area, &title, |ui| {
                let [body_area, _, footer_area] = Layout::vertical([
                    Constraint::Fill(1),
                    Constraint::Length(1),
                    Constraint::Length(1),
                ])
                .areas(ui.area);

                ui.at(body_area, |ui| {
                    self.render_body(ui, world);
                });

                ui.at(footer_area, |ui| {
                    self.render_footer(ui);
                });
            });
        });

        if let Some(event) = event {
            self.handle(ui, event);
        }
    }

    fn render_body(&self, ui: &mut Ui<Event>, world: &w::Snapshot) {
        let events = world.bots.get(self.id).map(|bot| match bot {
            w::BotSnapshot::Alive(bot) => &bot.events,
            w::BotSnapshot::Dead(bot) => &bot.events,
            w::BotSnapshot::Queued(bot) => &bot.events,
        });

        let rows =
            events
                .into_iter()
                .flat_map(|event| event.iter())
                .map(|event| {
                    let date = event
                        .at
                        .in_tz("UTC")
                        .unwrap()
                        .strftime(theme::DATETIME_FORMAT)
                        .to_string()
                        .fg(theme::GRAY);

                    Row::new(vec![
                        Cell::new(date),
                        Cell::new(event.msg.to_string()),
                    ])
                });

        let widths = vec![
            Constraint::Length(theme::DATETIME_LENGTH),
            Constraint::Fill(1),
        ];

        let header =
            Row::new(vec![Cell::new("at"), Cell::new("message")]).underlined();

        Table::new(rows, widths).header(header).render(ui);
    }

    fn render_footer(&self, ui: &mut Ui<Event>) {
        ui.row(|ui| {
            let join =
                Button::new("join", KeyCode::Enter).throwing(Event::JoinBot);

            let close =
                Button::new("close", KeyCode::Escape).throwing(Event::GoBack);

            let [_, join_area, _, close_area] = Layout::horizontal([
                Constraint::Fill(1),
                Constraint::Length(join.width()),
                Constraint::Length(2),
                Constraint::Length(close.width()),
            ])
            .areas(ui.area);

            ui.add_at(join_area, join);
            ui.add_at(close_area, close);
        });
    }

    fn handle(&mut self, ui: &mut Ui<ParentEvent>, event: Event) {
        match event {
            Event::JoinBot => {
                ui.throw(ParentEvent::JoinBot { id: self.id });
            }

            Event::GoBack => {
                if let Some(modal) = self.parent.take() {
                    ui.throw(ParentEvent::OpenModal { modal });
                } else {
                    ui.throw(ParentEvent::CloseModal);
                }
            }
        }
    }
}

#[derive(Debug)]
enum Event {
    JoinBot,
    GoBack,
}
