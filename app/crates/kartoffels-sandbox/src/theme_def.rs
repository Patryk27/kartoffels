use kartoffels_world::prelude::{Arena, Cave};

#[derive(Clone, Debug)]
pub enum ThemeDef {
    Arena(Arena),
    Cave(Cave),
}
