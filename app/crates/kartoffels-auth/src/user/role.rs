use rusqlite::types::{FromSql, FromSqlError, ToSqlOutput, ValueRef};
use rusqlite::{Error as SqlError, ToSql};
use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

impl FromSql for UserRole {
    fn column_result(value: ValueRef) -> Result<Self, FromSqlError> {
        match value.as_str()? {
            "admin" => Ok(Self::Admin),
            "player" => Ok(Self::Player),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

impl ToSql for UserRole {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>, SqlError> {
        Ok(self.to_string().into())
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
