//! The ground of a moon that has neither air nor water: old dust, dark plains
//! of lava, and craters of every size.
//!
//! The craters are the same ones that `moons.wgsl` draws on the moon's face as
//! it is seen from the planet. Both work them out from whole numbers, which a
//! processor and a graphics card reckon alike, so a crater seen through the
//! telescope is one that can be walked into.

use crate::field::Field;
use crate::noise::Layers;
use crate::seed::Subsystem;
use glam::{DVec3, IVec3, Vec3};

/// The ground is counted from this far below the average, so that no crater
/// reaches below zero: below zero would be sea.
pub const DEEP: f64 = 9_000.0;

/// Craters come in sizes; a size has one crater, more or less, in every cell
/// of a lattice that has so many cells to the moon's radius. The first three
/// are drawn on its face as well.
pub const SIZES: [f64; 11] = [
    3.0, 8.0, 20.0, 50.0, 125.0, 310.0, 780.0, 1_950.0, 4_900.0, 12_000.0, 30_000.0,
];

/// Broad swells of the ground, and small ones underfoot.
const SWELLS: Layers = Layers {
    subsystem: Subsystem::Hills,
    frequency: 2.6,
    count: 18,
    gain: 0.47,
};

/// Three numbers from 0 to 1 that belong to a cell. The same as `whole3` in
/// `moons.wgsl`, to the last bit.
pub fn whole3(cell: IVec3, salt: u32) -> Vec3 {
    let mut h = (cell.x as u32).wrapping_mul(0x8da6_b343)
        ^ (cell.y as u32).wrapping_mul(0xd816_3841)
        ^ (cell.z as u32).wrapping_mul(0xcb1a_b31f)
        ^ salt.wrapping_mul(0x9e37_79b9);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    let more = (h ^ (h >> 7)).wrapping_mul(0x5bd1_e995) >> 16;
    Vec3::new((h & 0xffff) as f32, (h >> 16) as f32, more as f32) / 65_535.0
}

/// One crater.
#[derive(Clone, Copy, Debug)]
pub struct Crater {
    /// Its middle, as a direction from the moon's centre.
    pub middle: DVec3,
    /// From its middle to its rim, in moon radii.
    pub size: f64,
    /// From 0, all but worn away, to 1, fresh.
    pub fresh: f64,
}

/// The land of one moon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonLand {
    /// The moon's own number, as the drawing code has it, times ten.
    pub salt: u32,
    /// Metres from its centre to its average ground.
    pub radius: f64,
}

fn random3(p: Vec3) -> Vec3 {
    let fract = |v: Vec3| v - v.floor();
    let mut q = fract(p * Vec3::new(0.1031, 0.1030, 0.0973));
    q += Vec3::splat(q.dot(Vec3::new(q.y, q.x, q.z) + 33.33));
    fract((Vec3::new(q.x, q.x, q.y) + Vec3::new(q.y, q.x, q.x)) * Vec3::new(q.z, q.y, q.x))
}

fn blotches(p: Vec3) -> f32 {
    let i = p.floor() + 500.0;
    let f = p - p.floor();
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let mut sum = 0.0;
    for c in 0..8u8 {
        let o = Vec3::new(f32::from(c & 1), f32::from((c >> 1) & 1), f32::from(c >> 2));
        let w = (Vec3::ONE - u) * (Vec3::ONE - o) + u * o;
        sum += random3(i + o).x * w.x * w.y * w.z;
    }
    sum
}

/// As `moon_detail` in `moons.wgsl`, in full.
fn detail(p: Vec3) -> f32 {
    let (mut q, mut sum, mut weight) = (p, 0.0, 0.5);
    for i in 0..6u8 {
        sum += (blotches(q + f32::from(i) * 3.7) - 0.5) * weight;
        weight *= 0.55;
        q = Vec3::new(
            -0.80 * q.y - 0.60 * q.z,
            0.80 * q.x + 0.36 * q.y - 0.48 * q.z,
            0.60 * q.x - 0.48 * q.y + 0.64 * q.z,
        ) * 2.1;
    }
    sum + 0.5
}

impl MoonLand {
    fn seed(&self) -> f32 {
        self.salt as f32 * 0.1
    }

    /// 1 on the dark plains, where lava once filled the low ground; 0 off them.
    pub fn plains(&self, direction: DVec3) -> f64 {
        let p = direction.as_vec3();
        let high = detail(p * 1.7 + self.seed());
        let fine = detail(p * 5.3 + self.seed() + 19.0);
        let t = ((high + (fine - 0.5) * 0.10 - 0.53) / 0.07).clamp(0.0, 1.0);
        f64::from(t * t * (3.0 - 2.0 * t))
    }

    /// The same with its slope, measured from place to place: only the rims of
    /// the plains have one.
    fn plains_field(&self, direction: DVec3) -> Field {
        let value = self.plains(direction);
        if value <= 0.0 || value >= 1.0 {
            return Field::constant(value);
        }
        const STEP: f64 = 4.0e-4;
        let along = |a: DVec3| {
            (self.plains(direction + a * STEP) - self.plains(direction - a * STEP)) / (2.0 * STEP)
        };
        Field {
            value,
            slope: DVec3::new(along(DVec3::X), along(DVec3::Y), along(DVec3::Z)),
        }
    }

    /// Every crater of one size that a place may lie in or beside.
    pub fn craters(&self, direction: DVec3, size: usize) -> impl Iterator<Item = Crater> + use<> {
        let cells = SIZES[size];
        let salt = self.salt + size as u32 * 1009;
        let here = direction * cells;
        let base = here.floor().as_ivec3();
        (0..27).filter_map(move |i| {
            let cell = base + IVec3::new(i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1);
            // Only cells that the ground runs through hold one.
            let middle = cell.as_dvec3() + 0.5;
            // And only near ones reach here: 0.74 for the widest crater with
            // its rubble, and 0.94 for how far it may lie from the middle.
            if middle.distance_squared(here) > 1.68 * 1.68 || (middle.length() - cells).abs() > 0.94
            {
                return None;
            }
            let r = whole3(cell, salt);
            let at = middle + (r.as_dvec3() - 0.5) * 0.5;
            let far = at.length();
            if (far - cells).abs() > 0.5 {
                return None;
            }
            let r = whole3(cell, salt + 77).as_dvec3();
            Some(Crater {
                middle: at / far,
                size: (0.06 + 0.31 * r.x * r.x * r.x) / cells,
                fresh: r.y,
            })
        })
    }

    /// Height above `DEEP` below the average ground, in metres. `spacing` is
    /// in moon radii.
    pub fn height(&self, direction: DVec3, spacing: f64) -> Field {
        let plains = self.plains_field(direction);
        let mut height = SWELLS.sum(u64::from(self.salt), direction, spacing, |f| f)
            * (plains * -0.75 + 1.0)
            * 2_600.0;
        for (size, cells) in SIZES.iter().enumerate() {
            // Sizes too small to show at this spacing are left out.
            if 0.37 / cells < spacing {
                break;
            }
            // The lava drowned the great old ones.
            let kept = if size < 3 {
                plains * -0.7 + 1.0
            } else {
                Field::constant(1.0)
            };
            for c in self.craters(direction, size) {
                let shown = ((c.size / spacing - 1.0) / 1.5).clamp(0.0, 1.0);
                if shown > 0.0 {
                    height = height + self.bowl(direction, &c) * kept * shown;
                }
            }
        }
        (height + plains * -900.0 + DEEP).at_least(40.0)
    }

    /// How deep a crater is from the ground around it, and how high its rim
    /// stands, in metres. Small ones are bowls a fifth as deep as wide; from
    /// about 15 km the walls slump, and they are flat pans.
    pub fn depth(&self, c: &Crater) -> (f64, f64) {
        let wide = 2.0 * c.size * self.radius;
        let deep = (0.20 * wide).min(1_040.0 * (wide / 1_000.0).powf(0.3));
        let worn = 0.22 + 0.78 * c.fresh * c.fresh;
        (deep * worn, (0.04 * wide).min(0.24 * deep) * worn)
    }

    fn bowl(&self, direction: DVec3, c: &Crater) -> Field {
        let off = direction - c.middle;
        // The square of the distance from the middle, in crater sizes.
        let x = off.length_squared() / (c.size * c.size);
        if x >= 4.0 {
            return Field::default();
        }
        let (deep, rim) = self.depth(c);
        let wide = 2.0 * c.size * self.radius;
        let (value, change) = if x < 1.0 {
            // How far out the flat floor reaches.
            let floor = 0.45 * ((wide - 8_000.0) / 20_000.0).clamp(0.0, 1.0);
            let t = ((x - floor) / (1.0 - floor)).max(0.0);
            // A hill in the middle, where the ground sprang back.
            let peak = 0.30 * deep * (floor / 0.45);
            let near = (1.0 - x / 0.05).max(0.0);
            (
                (deep + rim) * t - deep + peak * near * near,
                if t > 0.0 {
                    (deep + rim) / (1.0 - floor)
                } else {
                    0.0
                } - peak * near * 40.0,
            )
        } else {
            // Rubble, thrown out and thinning.
            let t = (4.0 - x) / 3.0;
            (rim * t * t * t, -rim * t * t)
        };
        Field {
            value,
            slope: off * (2.0 / (c.size * c.size) * change),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAND: MoonLand = MoonLand {
        salt: 277,
        radius: 749_000.0,
    };

    fn places(n: u32) -> impl Iterator<Item = DVec3> {
        (0..n).map(move |i| {
            let y = 1.0 - (2.0 * f64::from(i) + 1.0) / f64::from(n);
            let (s, c) = (f64::from(i) * 2.399_963).sin_cos();
            let r = (1.0 - y * y).sqrt();
            DVec3::new(r * c, y, r * s)
        })
    }

    #[test]
    fn slope_matches_measured_change() {
        let mut off = 0;
        for d in places(400) {
            let along = d.any_orthonormal_vector();
            // Steps of twenty metres: shorter ones measure rounding.
            let step = 1.5e-5;
            let h = |d: DVec3| LAND.height(d.normalize(), 4.0e-4).value;
            let measured = (h(d + along * step) - h(d - along * step)) / (2.0 * step);
            let told = LAND.height(d, 4.0e-4).slope.dot(along);
            // Rims are sharp: on one, the two may differ.
            if (measured - told).abs() > 0.02 * LAND.radius {
                off += 1;
            }
        }
        assert!(off < 12, "{off} of 400 differ");
    }

    /// No cliffs where one cell of craters ends and the next begins.
    #[test]
    fn ground_has_no_steps() {
        let mut steepest: f64 = 0.0;
        for d in places(60) {
            let along = d.any_orthonormal_vector();
            let mut last = LAND.height(d, 1.0e-6).value;
            for i in 1..400 {
                let metres = f64::from(i) * 5.0;
                let p = (d + along * (metres / LAND.radius)).normalize();
                let here = LAND.height(p, 1.0e-6).value;
                steepest = steepest.max((here - last).abs() / 5.0);
                last = here;
            }
        }
        println!("steepest: {steepest:.2} metres up for each along");
        assert!(steepest < 2.0, "{steepest}");
    }

    #[test]
    fn heights_are_those_of_a_moon() {
        let heights: Vec<f64> = places(20_000)
            .map(|d| LAND.height(d, 1.0e-4).value)
            .collect();
        let low = heights.iter().copied().fold(f64::MAX, f64::min);
        let high = heights.iter().copied().fold(f64::MIN, f64::max);
        let mean = heights.iter().sum::<f64>() / heights.len() as f64;
        println!("low {low:.0}, high {high:.0}, mean {mean:.0}");
        // Our moon: from 9 km below the average to 11 km above it.
        assert!(low > 40.0 && high < DEEP + 9_000.0);
        assert!((mean - DEEP).abs() < 1_500.0);
        let dark = places(20_000).map(|d| LAND.plains(d)).sum::<f64>() / 20_000.0;
        println!("plains: {:.0}%", dark * 100.0);
        assert!((0.05..0.6).contains(&dark));
    }
}
