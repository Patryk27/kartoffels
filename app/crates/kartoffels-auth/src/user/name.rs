use rand::Rng;
use rand::distributions::Standard;
use rand::prelude::Distribution;
use sqlx::prelude::Type;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Type)]
#[sqlx(transparent)]
pub struct UserName(String);

impl Distribution<UserName> for Standard {
    fn sample<R>(&self, rng: &mut R) -> UserName
    where
        R: Rng + ?Sized,
    {
        UserName(names_generator::get_random(rng))
    }
}

impl fmt::Display for UserName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
