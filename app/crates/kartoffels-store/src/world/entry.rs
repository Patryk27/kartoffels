use kartoffels_world::prelude::Handle as WorldHandle;

#[derive(Debug)]
pub struct WorldEntry {
    pub name: String,
    pub handle: WorldHandle,
}
