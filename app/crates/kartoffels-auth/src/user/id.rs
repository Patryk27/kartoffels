use kartoffels_utils::Id;
use rand::Rng;
use rand::distributions::Standard;
use rand::prelude::Distribution;
use sqlx::prelude::Type;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Type)]
#[sqlx(transparent)]
pub struct UserId(Id);

impl Distribution<UserId> for Standard {
    fn sample<R>(&self, rng: &mut R) -> UserId
    where
        R: Rng + ?Sized,
    {
        UserId(rng.r#gen())
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
