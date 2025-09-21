use anyhow::{Context, Result};
use russh::keys::PublicKey;
use sqlx::prelude::Type;

#[derive(Clone, PartialEq, Eq, Type)]
#[sqlx(transparent)]
pub struct UserPublicKey(String);

impl UserPublicKey {
    pub fn new(key: &PublicKey) -> Result<Self> {
        Ok(Self(key.to_openssh().context("couldn't serialize key")?))
    }
}
