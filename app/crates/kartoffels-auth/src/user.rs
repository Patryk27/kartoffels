use rusqlite::ToSql;
use rusqlite::types::{FromSql, FromSqlError, ToSqlOutput, ValueRef};
use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::str::FromStr;
pub(crate) use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserId(Uuid);

impl UserId {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl FromSql for UserId {
    fn column_result(value: ValueRef) -> Result<Self, FromSqlError> {
        let value = String::column_result(value)?;
        let value = Uuid::from_str(&value).map_err(FromSqlError::other)?;

        Ok(Self(value))
    }
}

impl ToSql for UserId {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.0.to_string().into())
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct UserPublicKey {
    bytes: Vec<u8>,
    hash: String,
}

impl UserPublicKey {
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        let hash = format!("0x{:016x}", {
            let mut state = DefaultHasher::new();

            bytes.hash(&mut state);
            state.finish()
        });

        Self { bytes, hash }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl fmt::Debug for UserPublicKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_tuple("UserPublicKey").field(&self.hash).finish()
    }
}

impl ToSql for UserPublicKey {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        self.bytes.to_sql()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_public_key_hash() {
        let target = UserPublicKey::from_bytes(vec![1, 2, 3]);

        assert_eq!(
            "UserPublicKey(\"0x7038a6268d64a5c1\")",
            format!("{target:?}")
        );
    }
}
