use sqlx::prelude::Type;
use termwiz::input::KeyCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Type)]
#[sqlx(rename_all = "kebab-case")]
pub enum MatchMode {
    Deathmatch,
    LastBotStanding,
}

impl MatchMode {
    pub fn all() -> impl Iterator<Item = Self> {
        [Self::Deathmatch].into_iter()
        // [Self::Deathmatch, Self::LastBotStanding].into_iter()
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Deathmatch => "deathmatch",
            Self::LastBotStanding => "last-bot-standing",
        }
    }

    pub fn key(&self) -> KeyCode {
        KeyCode::Char(match self {
            Self::Deathmatch => 'd',
            Self::LastBotStanding => 'l',
        })
    }
}
