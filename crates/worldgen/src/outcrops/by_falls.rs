//! Blocks where a river falls: what the edge has broken into and dropped at
//! the foot, what still lies on the edge, and now and then one that is stuck
//! in the wall half way down. The water goes round them
//! (`falling_water.rs`), and whoever climbs meets them, as every outcrop.

use super::*;
use crate::rivers::Drop;

impl Planet {
    /// Those of the falls in a square of 420 m.
    pub(super) fn plan_by_falls(&self, id: PatchId, all: &mut Standing) {
        let to = id.direction(1, 1, 2);
        let falls = self.falls_near(to, 330.0);
        for (k, drop) in falls.iter().enumerate().take(24) {
            if drop.tall > 5.0
                && PatchId::containing(drop.at, id.level) == id
                && let Some(o) = self.stones_of(drop, (id, 200 + k as u8))
            {
                all.push(Arc::new(o));
            }
        }
    }

    fn stones_of(&self, drop: &Drop, id: (PatchId, u8)) -> Option<Outcrop> {
        let (on, wide) = self.goes_on(drop)?;
        let up = drop.at;
        let ways = [on, up.cross(on), up];
        let seed = mix(derive(self.seed, Subsystem::Rock, 0xb042) ^ drop.at.x.to_bits());
        let lot = lots(seed);
        let ground = |x: f64, y: f64| {
            let to = crate::cube::unit(up + (ways[0] * x + ways[1] * y) / self.radius);
            self.ground_and_water(to, 1.5)
        };
        let here = self.rocky_at(id.0, up);
        let make = Make::of(&here, None, 8.0, self.pull(), seed);
        let hard = hardness(here.kind);
        // How far up the stream the wall reaches a height over the foot.
        let wall = |y: f64, high: f64| {
            (0..160)
                .map(|k| -0.8 * f64::from(k))
                .find(|x| ground(*x, y).0.value > drop.foot + high)
        };
        let mut fallen: Vec<Fallen> = Vec::new();
        let mut lay = |mid: DVec3, half: DVec3, k: u64| {
            let stone = Fallen {
                mid,
                ways: DMat3::from_rotation_z(6.0 * lot(k + 11))
                    * DMat3::from_rotation_x(0.5 * (lot(k + 12) - 0.5))
                    * DMat3::from_rotation_y(0.5 * (lot(k + 13) - 0.5)),
                half,
                // (Water has rounded them.)
                round: 0.45 * half.min_element(),
                chips: 4,
                seed: mix(seed ^ k),
            };
            let size = half.length();
            if (fallen.iter()).all(|f| f.mid.distance(mid) > 0.8 * (f.half.length() + size)) {
                fallen.push(stone);
            }
        };
        let block = |size: f64, k: u64| {
            DVec3::new(
                size * (0.9 + 0.5 * lot(k + 7)),
                size * (0.8 + 0.4 * lot(k + 8)),
                size * (0.7 + 0.4 * lot(k + 9)),
            )
        };
        // At the foot: as large as what breaks off so high a wall.
        let largest = (0.8 + 0.055 * drop.tall).min(4.2);
        let many = 1 + (lot(1) * libm::sqrt(wide + drop.tall) * 0.9) as u64;
        for i in 0..many.min(12) {
            let k = 100 + 20 * i;
            let y = (lot(k) - 0.5) * 1.25 * wide;
            let x = 1.0 + lot(k + 1) * (3.0 + 0.3 * drop.tall);
            let half = block(of_size(lot(k + 2), 0.55, largest), k);
            let bed = ground(x, y).0.value;
            lay(DVec3::new(x, y, bed + 0.6 * half.z), half, k);
        }
        // On the edge: what is left of a bed that is going.
        for i in 0..(lot(2) * 3.6) as u64 {
            let k = 400 + 20 * i;
            let y = (lot(k) - 0.5) * 0.9 * wide;
            let Some(rim) = wall(y, 0.93 * drop.tall) else {
                continue;
            };
            let x = rim - 0.5 - 2.5 * lot(k + 1);
            let (bed, water) = ground(x, y);
            let deep = water.map_or(0.0, |w| w.deep.max(0.0));
            let size = (0.45 * deep + 0.5 + 0.9 * lot(k + 2)).min(3.5);
            let half = block(size, k);
            lay(DVec3::new(x, y, bed.value + 0.6 * half.z), half, k);
        }
        // Stuck in the wall: seldom. More than half of it is held by the
        // rock, and it reaches out no further than such a block bears.
        let stuck = match lot(3) {
            l if l < 0.08 => 2,
            l if l < 0.34 => 1,
            _ => 0,
        };
        for i in 0..stuck {
            let k = 600 + 20 * i;
            let y = (lot(k) - 0.5) * 0.7 * wide;
            let high = (0.35 + 0.45 * lot(k + 1)) * drop.tall;
            let Some(face) = wall(y, high) else { continue };
            let half = block(1.0 + 1.8 * lot(k + 2) * (drop.tall / 40.0).min(1.0), k);
            let juts = (0.8 * half.x).min(crate::steady::reaches(2.0 * half.z, hard, make.pull));
            let mid = DVec3::new(face + juts - half.x, y, drop.foot + high);
            lay(mid, half, k);
        }
        if fallen.is_empty() {
            return None;
        }
        let (low, high) = boxed_in(&[], &fallen);
        let rim = DVec3::new(1.2, 1.2, 0.0);
        Some(Outcrop {
            id,
            tall: None,
            middle: up,
            ways,
            radius: self.radius,
            make,
            masses: Vec::new(),
            fallen,
            low: low - rim - DVec3::Z * ROOT,
            high: high + rim + DVec3::Z * 0.8,
            rain: here.rain,
            warmth: here.warmth,
            frost: here.frost,
        })
    }
}
