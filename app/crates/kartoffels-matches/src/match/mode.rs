use sqlx::prelude::Type;
use termwiz::input::KeyCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Type)]
#[sqlx(rename_all = "kebab-case")]
pub enum MatchMode {
    Deathmatch,
    Survival,
}

impl MatchMode {
    pub fn all() -> impl Iterator<Item = Self> {
        [Self::Deathmatch, Self::Survival].into_iter()
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Deathmatch => "deathmatch",
            Self::Survival => "survival",
        }
    }

    pub fn key(&self) -> KeyCode {
        KeyCode::Char(match self {
            Self::Deathmatch => 'd',
            Self::Survival => 's',
        })
    }
}
