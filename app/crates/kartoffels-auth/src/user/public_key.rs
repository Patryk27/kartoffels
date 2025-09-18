use rusqlite::ToSql;
use rusqlite::types::ToSqlOutput;
use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};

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
    fn hash() {
        let target = UserPublicKey::from_bytes(vec![1, 2, 3]);

        assert_eq!(
            "UserPublicKey(\"0x7038a6268d64a5c1\")",
            format!("{target:?}")
        );
    }
}
