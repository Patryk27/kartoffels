use crate::{AbsDir, Bots, Map, Objects};
use glam::{IVec2, UVec2};
use rand::{Rng, RngCore};

#[derive(Clone, Copy, Debug, Default)]
pub struct Spawn {
    pub pos: Option<IVec2>,
    pub dir: Option<AbsDir>,
}

impl Spawn {
    pub fn get(
        &self,
        bots: &Bots,
        map: &Map,
        objects: &Objects,
        rng: &mut impl RngCore,
        pos: Option<IVec2>,
        dir: Option<AbsDir>,
    ) -> Option<(IVec2, AbsDir)> {
        if let Some(pos) = pos {
            let dir = dir.unwrap_or_else(|| rng.r#gen());

            return if self.check_pos(bots, map, objects, pos, false) {
                Some((pos, dir))
            } else {
                None
            };
        }

        if let Some(pos) = self.pos {
            let dir = self.dir.unwrap_or_else(|| rng.r#gen());

            return if self.check_pos(bots, map, objects, pos, false) {
                Some((pos, dir))
            } else {
                None
            };
        }

        self.sample_map(bots, map, objects, rng, dir)
    }

    fn check_pos(
        &self,
        bots: &Bots,
        map: &Map,
        objects: &Objects,
        pos: IVec2,
        check_neighborhood: bool,
    ) -> bool {
        if !map.get(pos).is_floor() || objects.lookup_at(pos).is_some() {
            return false;
        }

        if !check_neighborhood {
            return bots.lookup_at(pos).is_none();
        }

        for x in -1..=1 {
            for y in -1..=1 {
                if bots.lookup_at(pos + IVec2::new(x, y)).is_some() {
                    return false;
                }
            }
        }

        true
    }

    fn sample_map(
        &self,
        bots: &Bots,
        map: &Map,
        objects: &Objects,
        rng: &mut impl RngCore,
        dir: Option<AbsDir>,
    ) -> Option<(IVec2, AbsDir)> {
        if map.size() == UVec2::ZERO {
            return None;
        }

        let mut idx = 0;

        loop {
            let pos = map.sample_pos(rng);

            if self.check_pos(bots, map, objects, pos, true) {
                let dir = dir.unwrap_or_else(|| rng.r#gen());

                return Some((pos, dir));
            }

            idx += 1;

            if idx >= 1024 {
                return None;
            }
        }
    }
}
