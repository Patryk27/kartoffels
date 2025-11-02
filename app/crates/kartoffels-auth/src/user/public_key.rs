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

#[cfg(any(test, feature = "utils"))]
mod utils {
    use super::*;
    use internal_russh_forked_ssh_key::private::Ed25519Keypair;

    impl UserPublicKey {
        pub fn random() -> Self {
            let keypair = Ed25519Keypair::random(&mut rand::thread_rng());
            let key = PublicKey::from(keypair.public);

            UserPublicKey::new(&key).unwrap()
        }
    }
}
