use derivative::Derivative;
use kartoffels_utils::Id;
use serde::Serialize;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Object {
    pub kind: u8,
    pub meta: [u8; 3],
}

impl Object {
    pub fn new(kind: u8) -> Self {
        // `kind = 0xff` would conflict with [`ARM_STAT_ERR`]
        assert!(kind != 0xff);

        Self {
            kind,
            meta: [0x00, 0x00, 0x00],
        }
    }

    pub fn name(&self) -> &'static str {
        match self.kind {
            ObjectKind::FLAG => "flag",
            ObjectKind::GEM => "gem",
            _ => "unknown object",
        }
    }
}

pub struct ObjectKind;

impl ObjectKind {
    pub const FLAG: u8 = b'=';
    pub const GEM: u8 = b'*';
}

#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Derivative,
)]
#[derivative(Debug = "transparent")]
pub struct ObjectId(pub(crate) Id);

impl ObjectId {
    pub const fn new(id: u64) -> Self {
        Self(Id::new(id))
    }

    pub fn get(&self) -> Id {
        self.0
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
