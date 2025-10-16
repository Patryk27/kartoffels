use kartoffels_ui::{Ui, theme};
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::Span;
use std::sync::LazyLock;

static TEXT: LazyLock<String> = LazyLock::new(|| {
    if let Some(rev) = option_env!("KARTOFFELS_REV") {
        format!("#{rev}")
    } else {
        String::default()
    }
});

pub struct Footer;

impl Footer {
    pub fn render<T>(ui: &mut Ui<T>) {
        #[cfg(feature = "testing")]
        let text = {
            _ = TEXT;
            ""
        };

        #[cfg(not(feature = "testing"))]
        let text = &*TEXT;

        let area = Rect {
            x: ui.area.width - text.len() as u16,
            y: ui.area.height - 1,
            width: text.len() as u16,
            height: 1,
        };

        ui.add_at(area, Span::raw(text).fg(theme::GRAY));
    }
}
