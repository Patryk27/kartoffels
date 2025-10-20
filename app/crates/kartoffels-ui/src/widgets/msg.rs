use crate::{Button, FrameType, FromMarkdown, Ui, UiWidget};
use ratatui::layout::{Alignment, Size};
use ratatui::style::{Style, Styled};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::Paragraph;
use std::cmp;
use termwiz::input::KeyCode;

#[derive(Clone, Debug)]
pub struct Msg<T = ()> {
    title: Option<&'static str>,
    body: MsgBody,
    btns: Option<MsgBtns<T>>,
}

impl<T> Msg<T> {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(title: &'static str) -> MsgBuilder<T> {
        MsgBuilder::default().title(title)
    }

    pub fn size(&self, ui: &Ui<T>) -> Size {
        let mut size = self.body.size(ui);

        if self.btns.is_some() {
            size.height += 2;
        }

        size
    }
}

impl<T> UiWidget<T> for &Msg<T>
where
    T: Clone,
{
    type Response = ();

    fn render(self, ui: &mut Ui<T>) -> Self::Response {
        let size = self.size(ui);
        let title = self.title.unwrap_or_default();

        ui.imodal(size, title, |ui| {
            ui.add(&self.body);

            if let Some(btns) = &self.btns {
                ui.space(1);
                ui.add(btns);
            }
        });
    }
}

#[derive(Clone, Debug)]
pub struct MsgBuilder<T> {
    title: Option<&'static str>,
    lines: Vec<MsgLine>,
    btns: Vec<MsgBtn<T>>,
}

impl<T> MsgBuilder<T> {
    pub fn title(mut self, title: &'static str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn line(mut self, line: impl Into<MsgLine>) -> Self {
        self.lines.push(line.into());
        self
    }

    pub fn lines(mut self, lines: impl IntoIterator<Item = MsgLine>) -> Self {
        self.lines.extend(lines);
        self
    }

    pub fn btn(mut self, btn: MsgBtn<T>) -> Self {
        self.btns.push(btn);
        self
    }

    pub fn build(self) -> Msg<T> {
        let body = {
            let ssh: Text = self
                .lines
                .iter()
                .filter(|line| line.matches(FrameType::Ssh))
                .map(|line| line.materialize())
                .collect();

            let web: Text = self
                .lines
                .iter()
                .filter(|line| line.matches(FrameType::Web))
                .map(|line| line.materialize())
                .collect();

            let ssh = Paragraph::new(ssh).wrap(Default::default());
            let web = Paragraph::new(web).wrap(Default::default());

            MsgBody { ssh, web }
        };

        let btns = if self.btns.is_empty() {
            None
        } else {
            Some(MsgBtns { btns: self.btns })
        };

        Msg {
            title: self.title,
            body,
            btns,
        }
    }
}

impl MsgBuilder<()> {
    pub fn build_body(self) -> MsgBody {
        self.build().body
    }
}

impl<T> Default for MsgBuilder<T> {
    fn default() -> Self {
        Self {
            title: None,
            lines: Vec::new(),
            btns: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct MsgLine {
    inner: Line<'static>,
    guard: Option<MsgLineGuard>,
}

impl MsgLine {
    pub fn new(body: impl AsRef<str>) -> Self {
        Self {
            inner: Line::md(body.as_ref()),
            guard: Default::default(),
        }
    }

    /// Creates a line that's visible only for players connected through SSH.
    pub fn ssh(content: impl AsRef<str>) -> Self {
        Self {
            guard: Some(MsgLineGuard::ShowOnlyOnSsh),
            ..Self::new(content)
        }
    }

    /// Creates a line that's visible only for players connected through web.
    pub fn web(content: impl AsRef<str>) -> Self {
        Self {
            guard: Some(MsgLineGuard::ShowOnlyOnWeb),
            ..Self::new(content)
        }
    }

    pub fn centered(mut self) -> Self {
        self.inner = self.inner.centered();
        self
    }

    pub fn right_aligned(mut self) -> Self {
        self.inner = self.inner.right_aligned();
        self
    }

    fn matches(&self, ty: FrameType) -> bool {
        match self.guard {
            Some(MsgLineGuard::ShowOnlyOnSsh) => ty.is_ssh(),
            Some(MsgLineGuard::ShowOnlyOnWeb) => ty.is_web(),
            None => true,
        }
    }

    fn materialize(&self) -> Line<'static> {
        self.inner.clone()
    }
}

impl From<&'static str> for MsgLine {
    fn from(value: &'static str) -> Self {
        Self::new(value)
    }
}

impl From<String> for MsgLine {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl<'a> FromIterator<Span<'a>> for MsgLine {
    fn from_iter<T>(iter: T) -> Self
    where
        T: IntoIterator<Item = Span<'a>>,
    {
        let inner = iter
            .into_iter()
            .map(|span| Span {
                content: span.content.into_owned().into(),
                style: span.style,
            })
            .collect();

        Self {
            inner,
            guard: Default::default(),
        }
    }
}

impl Styled for MsgLine {
    type Item = Self;

    fn style(&self) -> Style {
        self.inner.style
    }

    fn set_style<S>(mut self, style: S) -> Self::Item
    where
        S: Into<Style>,
    {
        self.inner = self.inner.set_style(style);
        self
    }
}

#[derive(Clone, Copy, Debug)]
enum MsgLineGuard {
    ShowOnlyOnSsh,
    ShowOnlyOnWeb,
}

#[derive(Clone, Debug)]
pub struct MsgBody {
    ssh: Paragraph<'static>,
    web: Paragraph<'static>,
}

impl MsgBody {
    pub fn body<'a, T>(&'a self, ui: &Ui<T>) -> &'a Paragraph<'static> {
        if ui.ty.is_ssh() { &self.ssh } else { &self.web }
    }

    pub fn size<T>(&self, ui: &Ui<T>) -> Size {
        let width = cmp::min(60, ui.area.width - 4);
        let height = self.body(ui).line_count(width) as u16;

        Size { width, height }
    }
}

impl<T> UiWidget<T> for &MsgBody {
    type Response = ();

    fn render(self, ui: &mut Ui<T>) -> Self::Response {
        let body = self.body(ui);
        let height = body.line_count(ui.area.width) as u16;

        ui.add(body);
        ui.space(height);
    }
}

#[derive(Clone, Debug)]
pub struct MsgBtn<T> {
    inner: Button<'static, T>,
    align: Alignment,
}

impl<T> MsgBtn<T> {
    pub fn new(label: impl AsRef<str>, key: KeyCode, resp: T) -> Self {
        Self {
            inner: Button::new(label.as_ref().to_owned(), key).throwing(resp),
            align: Alignment::Left,
        }
    }

    pub fn escape(label: impl AsRef<str>, resp: T) -> Self {
        Self::new(label, KeyCode::Escape, resp)
    }

    pub fn enter(label: impl AsRef<str>, resp: T) -> Self {
        Self::new(label, KeyCode::Enter, resp).right_aligned()
    }

    pub fn right_aligned(mut self) -> Self {
        self.align = Alignment::Right;
        self
    }
}

#[derive(Clone, Debug)]
pub struct MsgBtns<T> {
    btns: Vec<MsgBtn<T>>,
}

impl<T> UiWidget<T> for &MsgBtns<T>
where
    T: Clone,
{
    type Response = ();

    fn render(self, ui: &mut Ui<T>) -> Self::Response {
        ui.row(|ui| {
            let left_btns =
                self.btns.iter().filter(|btn| btn.align == Alignment::Left);

            let right_btns = self
                .btns
                .iter()
                .filter(|btn| btn.align == Alignment::Right)
                .rev();

            for btn in left_btns {
                ui.add(btn.inner.clone());
                ui.space(1);
            }

            ui.rtl(|ui| {
                for button in right_btns {
                    ui.add(button.inner.clone());
                    ui.space(1);
                }
            });
        });
    }
}
