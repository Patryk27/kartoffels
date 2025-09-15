use crate::{Map, MapBuilder, TileKind};
use glam::uvec2;
use rand::RngCore;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arena {
    radius: u32,
}

impl Arena {
    pub fn new(radius: u32) -> Self {
        Self { radius }
    }

    pub async fn build(
        &self,
        rng: &mut impl RngCore,
        mut map: MapBuilder,
    ) -> Map {
        map.reveal(rng, {
            let map = Map::new(uvec2(self.radius, self.radius) * 2 + 1);
            let center = map.center();
            let radius = self.radius as f32;

            map.map(|pos, tile| {
                if center.as_vec2().distance(pos.as_vec2()) < radius {
                    TileKind::FLOOR.into()
                } else {
                    tile
                }
            })
        })
        .await;

        map.commit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::FutureExt;
    use kartoffels_utils::Asserter;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn build() {
        let mut rng = ChaCha8Rng::from_seed(Default::default());

        let map = Arena::new(16)
            .build(&mut rng, MapBuilder::detached())
            .now_or_never()
            .unwrap();

        Asserter::new("src/themes/arena/tests")
            .assert("build.txt", map.to_string());
    }
}
