use kartoffels_world::prelude as w;
use rand::RngCore;
use tokio::task;

pub async fn draw_holes(
    rng: &mut impl RngCore,
    map: &mut w::MapBuilder,
    mut len: u32,
) {
    while len > 0 {
        let pos = map.with(|map| map.sample_pos(rng));

        if map.get(pos).is_wall() {
            map.set(pos, w::TileKind::FLOOR).await;
            len -= 1;
        }

        task::yield_now().await;
    }
}
