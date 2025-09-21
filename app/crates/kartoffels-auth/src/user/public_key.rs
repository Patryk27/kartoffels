use anyhow::{Context, Result};
use rusqlite::types::ToSqlOutput;
use rusqlite::{Error as SqlError, ToSql};
use russh::keys::{HashAlg, PublicKey};
use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct UserPublicKey {
    key: String,
    fingerprint: String,
}

impl UserPublicKey {
    pub fn new(key: &PublicKey) -> Result<Self> {
        let fingerprint = key.fingerprint(HashAlg::Sha256).to_string();
        let key = key.to_openssh().context("couldn't serialize key")?;

        Ok(Self { key, fingerprint })
    }
}

impl fmt::Debug for UserPublicKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_tuple("UserPublicKey")
            .field(&self.fingerprint)
            .finish()
    }
}

impl ToSql for UserPublicKey {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>, SqlError> {
        self.key.to_sql()
    }
}
