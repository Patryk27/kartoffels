use sqlx::prelude::Type;
use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Type)]
#[sqlx(rename_all = "kebab-case")]
pub enum UserRole {
    Admin,
    #[default]
    Player,
}

impl UserRole {
    pub fn is_admin(&self) -> bool {
        matches!(self, Self::Admin)
    }

    pub fn is_player(&self) -> bool {
        matches!(self, Self::Player)
    }
}

impl fmt::Display for UserRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Admin => "admin",
                Self::Player => "player",
            }
        )
    }
}
