use sqlx::prelude::Type;
use termwiz::input::KeyCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Type)]
#[sqlx(rename_all = "kebab-case")]
pub enum MatchTheme {
    Arena,
    Cave,
}

impl MatchTheme {
    pub fn all() -> impl Iterator<Item = Self> {
        [Self::Arena, Self::Cave].into_iter()
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Arena => "arena",
            Self::Cave => "cave",
        }
    }

    pub fn key(&self) -> KeyCode {
        KeyCode::Char(match self {
            Self::Arena => 'a',
            Self::Cave => 'c',
        })
    }
}
