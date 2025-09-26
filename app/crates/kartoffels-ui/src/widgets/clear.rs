use crate::{Ui, UiWidget, theme};

#[derive(Debug)]
pub struct Clear;

impl<T> UiWidget<T> for Clear {
    type Response = ();

    fn render(self, ui: &mut Ui<T>) -> Self::Response {
        for y in ui.area.top()..ui.area.bottom() {
            for x in ui.area.left()..ui.area.right() {
                ui.buf[(x, y)].reset();
                ui.buf[(x, y)].set_fg(theme::FG).set_bg(theme::BG);
            }
        }
    }
}
