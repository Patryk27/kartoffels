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

    #[cfg(any(test, feature = "utils"))]
    pub fn first() -> Self {
        let key = "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQCJlEElEeswb/sgv/12HIyH3lxXYKYDHmJgqrTvrfgtQCQjFEQLvz75GI0RCzYkA85e5elQh7Hu/Mi1+mDpP6AW/j7qjLyoxrHPqVlUo6MLndTIulWtjFznFOvp5Vo8/eKhRw2H2frX5oxkABAtarXMfZJk23AoZprg84rnoLC7b22NDW0AodBeY08Zdoh3NxNW2fnM7Um/VAuzHSkdnCren4/gyME4b3aQdzZLCFLkDLrNs3/ToboIBF+7Yu28yfd/aFK1zbDSeO8fd7lzlQH4XrUvOhxr0ib9Gwsd0PzOPjHIaj7x0pNMxaCdrbISlJUwJcAvIrGg/ej7Lkd+vDmD";
        let key = PublicKey::from_openssh(key).unwrap();

        Self::new(&key).unwrap()
    }

    #[cfg(any(test, feature = "utils"))]
    pub fn second() -> Self {
        let key = "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQDQeZQRsoke/JlGMUIAXLwsfq6BOWvsCwCJF5S8BRcgyqTHefdE1TXHskUmF9SWEKpyZYlEoTgtwtFet1eN/FDI31L6BPFoHpXIe8YBQn7U8rFj6AMTvimSLHQy4fJMDOoIO11faAu6eSSq/VDwHpkoU7ijLYbP5GBSDebrhjvTii7xWSgX1ZKxS74uDXY0Ai/kwrwH0KKajsIOKdnizRXMXRUIVyZITYodVlAgnwEOiN5F4penbWoEQjWlJyC/Y/FH3pDhuwR4Vh0QTHck1MG4zmNz+Dg1wwlay9FMvrjllfIL+mlEq1231+K4ixV0AkJcRDpyKVpD8oCc6w0jXtTt";
        let key = PublicKey::from_openssh(key).unwrap();

        Self::new(&key).unwrap()
    }
}
