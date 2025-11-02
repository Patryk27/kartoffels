use kartoffels_cpu::Firmware;
use sqlx::Type;

#[derive(Clone, Debug, PartialEq, Eq, Type)]
#[sqlx(transparent)]
pub struct BotHash(String);

impl BotHash {
    pub fn new(fw: &Firmware) -> Self {
        Self(fw.hash().into())
    }

    pub fn empty() -> Self {
        Self(String::new())
    }

    pub fn get(&self) -> &str {
        &self.0
    }
}
