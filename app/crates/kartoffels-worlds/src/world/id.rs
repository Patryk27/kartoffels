use kartoffels_utils::Id;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorldId(Id);

impl WorldId {
    pub fn new(id: Id) -> Self {
        Self(id)
    }

    pub fn get(&self) -> Id {
        self.0
    }
}

impl fmt::Display for WorldId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
