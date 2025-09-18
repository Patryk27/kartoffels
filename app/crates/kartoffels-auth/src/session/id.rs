use derivative::Derivative;
use kartoffels_utils::Id;
use serde::Deserialize;
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Derivative, Deserialize)]
#[derivative(Debug = "transparent")]
pub struct SessionId(Id);

impl SessionId {
    pub fn new(id: Id) -> Self {
        Self(id)
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
