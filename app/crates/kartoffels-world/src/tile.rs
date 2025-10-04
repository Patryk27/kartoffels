use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Tile {
    pub kind: u8,
    pub meta: [u8; 3],
}

impl Tile {
    pub fn new(kind: u8) -> Self {
        Self {
            kind,
            meta: [0, 0, 0],
        }
    }

    pub fn is_void(&self) -> bool {
        self.kind == TileKind::VOID
    }

    pub fn is_floor(&self) -> bool {
        self.kind == TileKind::FLOOR
    }

    pub fn is_wall(&self) -> bool {
        self.kind == TileKind::WALL
            || self.kind == TileKind::WALL_H
            || self.kind == TileKind::WALL_V
    }

    pub fn is_bot(&self) -> bool {
        self.kind == TileKind::BOT
    }
}

impl From<u8> for Tile {
    fn from(kind: u8) -> Self {
        Self::new(kind)
    }
}

pub struct TileKind;

impl TileKind {
    pub const BOT: u8 = b'@';
    pub const BOT_CHEVRON: u8 = b'~';
    pub const DOOR: u8 = b'+';
    pub const FLOOR: u8 = b'.';
    pub const VOID: u8 = b' ';
    pub const WALL: u8 = b'#';
    pub const WALL_H: u8 = b'-';
    pub const WALL_V: u8 = b'|';
}
