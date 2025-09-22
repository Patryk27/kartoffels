use crate::{Ui, theme};

#[derive(Debug)]
pub struct Backdrop;

impl Backdrop {
    pub fn render<T>(ui: &mut Ui<T>) {
        for y in ui.area.top()..ui.area.bottom() {
            for x in ui.area.left()..ui.area.right() {
                ui.buf[(x, y)].set_fg(theme::DARK_GRAY).set_bg(theme::BG);
            }
        }
    }
}
