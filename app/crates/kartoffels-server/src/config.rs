use anyhow::{Context, Result};
use kartoffels_config::Configurable;
use rand::rngs::OsRng;
use russh::keys::{Algorithm, PrivateKey, PublicKey};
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ServerAdminKeys(Vec<PublicKey>);

impl ServerAdminKeys {
    pub fn contains(&self, key: &PublicKey) -> bool {
        self.0.iter().any(|key2| key2.key_data() == key.key_data())
    }
}

impl Configurable for ServerAdminKeys {
    const KEY: &str = "server.admin-keys";
}
