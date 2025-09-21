use anyhow::{Context, Result};
use kartoffels_config::Configurable;
use rand::rngs::OsRng;
use russh::keys::{Algorithm, PrivateKey};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ServerPrivateKey(#[serde(with = "serde_bytes")] Vec<u8>);

impl ServerPrivateKey {
    pub fn new() -> Result<Self> {
        let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519)
            .context("couldn't generate server key")?
            .to_bytes()
            .context("couldn't generate server key")?;

        Ok(Self(key.to_vec()))
    }

    pub fn parse(self) -> Result<PrivateKey> {
        PrivateKey::from_bytes(&self.0).context("couldn't parse server key")
    }
}

impl Configurable for ServerPrivateKey {
    const KEY: &str = "server.key";
}
