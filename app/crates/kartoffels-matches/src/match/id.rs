use kartoffels_utils::Id;
use rand::Rng;
use rand::distributions::Standard;
use rand::prelude::Distribution;
use sqlx::prelude::Type;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Type)]
#[sqlx(transparent)]
pub struct MatchId(Id);

impl MatchId {
    pub fn get(&self) -> Id {
        self.0
    }
}

impl Distribution<MatchId> for Standard {
    fn sample<R>(&self, rng: &mut R) -> MatchId
    where
        R: Rng + ?Sized,
    {
        MatchId(rng.r#gen())
    }
}

impl fmt::Display for MatchId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<u64> for MatchId {
    fn from(value: u64) -> Self {
        Self(value.into())
    }
}
