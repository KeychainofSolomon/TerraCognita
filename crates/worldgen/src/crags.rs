//! What grows on cliffs: hardly anything, and what does has its own way of
//! holding on.
//!
//! Trees, bushes and grass let go of ground that is too steep to keep earth
//! ([`holds_on`]). A few small things stay, in cracks and on ledges. Where it
//! is damp, climbers root at the rim and in cracks and hang down the face.
//! (Moss is painted: `moss` in `planet.wgsl`, by the same rule as on logs.)

use crate::cube::PatchId;
use crate::flora::{KINDS, OPEN_GROUND, Plant, Stand, VARIANTS, share};
use crate::patch::{PATCH_CELLS, SurfacePoint};
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::{DVec3, Vec3};

/// Takes from a patch's plants what cannot stand where it is steep, and
/// hangs there what can.
pub(crate) fn clear(
    planet: &Planet,
    id: PatchId,
    spacing: f64,
    center: DVec3,
    points: &[SurfacePoint],
    plants: &mut Vec<Plant>,
) {
    let steep = Steep::of(points);
    // Little takes root in sand that moves, or among stones swept bare.
    if points.iter().any(|p| p.blown > 0.3 || p.blown < -0.2) {
        plants.retain(|plant| {
            let sand = points[steep.nearest(plant.offset)].blown;
            let lot = (plant.offset[2].to_bits() ^ plant.offset[0].to_bits().rotate_left(5))
                .wrapping_mul(0x85eb_ca6b)
                >> 8;
            let bare = ((sand - 0.3) * 1.6).max((-sand - 0.2) * 1.7).min(0.95);
            (lot as f32) / ((1u32 << 24) as f32) > bare
        });
    }
    if !steep.any {
        return;
    }
    plants.retain(|plant| {
        let lot = (plant.offset[1].to_bits() ^ plant.offset[0].to_bits().rotate_left(11))
            .wrapping_mul(0x9e37_79b9)
            >> 8;
        (lot as f32) / ((1u32 << 24) as f32)
            < holds_on(steep.under(plant.offset, plant.height), plant.height)
    });
    // Only where the ground is fine enough to tell a cliff from a slope.
    if spacing < 6.0 && crate::flora::cells_across(planet.radius, id).is_some() {
        steep.hang(planet, id, center, points, plants);
        // (Drawn shape by shape, so they lie in that order.)
        plants.sort_by_key(|p| p.shape);
    }
}

/// What share of the plants of a height keep their hold on ground that rises
/// so many metres in each metre. Loose earth lies up to some 37 degrees; on
/// steeper ground there is little of it, and what is tall has no room for
/// its roots and falls. Past that only small things in cracks and on ledges.
pub fn holds_on(rise: f32, tall: f32) -> f32 {
    let falls = |from: f32, to: f32| {
        let t = ((rise - from) / (to - from)).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    };
    let low = 0.96 * falls(0.85, 1.35) + 0.04 * falls(2.2, 3.5);
    let high = falls(0.65, 1.0);
    // From knee high to twice a man's height it goes from one to the other.
    let share = ((tall - 0.5) / 3.0).clamp(0.0, 1.0);
    low + (high - low) * share
}

/// How steep a patch is, square by square.
pub(crate) struct Steep {
    /// Metres of rise in each metre.
    rise: Vec<f32>,
    any: bool,
    corner: Vec3,
    /// From one point to the next along both sides, over its own length
    /// squared.
    ways: [Vec3; 2],
    /// Metres that one square measures.
    cell: f32,
    up: Vec3,
}

impl Steep {
    fn of(points: &[SurfacePoint]) -> Self {
        let n = PATCH_CELLS as usize;
        let at = |i: usize, j: usize| &points[j * (n + 1) + i];
        let place = |i: usize, j: usize| Vec3::from(at(i, j).offset);
        let corner = place(0, 0);
        let sides = [place(n, 0) - corner, place(0, n) - corner].map(|s| s / n as f32);
        let up = sides[0].cross(sides[1]).normalize_or_zero();
        // Along the ground, not up it.
        let flat = sides.map(|s| s - up * s.dot(up));
        let cell = flat[0].length().min(flat[1].length()).max(1.0e-3);
        let rise: Vec<f32> = (0..n * n)
            .map(|k| {
                let (i, j) = (k % n, k / n);
                let of = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
                let high = of.map(|p| p.height + p.river[0].max(0.0));
                let across = |a: usize, b: usize| (high[a] - high[b]) / cell;
                let one = across(1, 0).abs().max(across(3, 2).abs());
                let two = across(2, 0).abs().max(across(3, 1).abs());
                one.hypot(two)
            })
            .collect();
        Self {
            any: rise.iter().any(|r| *r > 0.65),
            rise,
            corner,
            cell,
            up,
            ways: flat.map(|f| f / f.length_squared().max(1.0e-6)),
        }
    }

    /// The number of the point next to a place.
    fn nearest(&self, offset: [f32; 3]) -> usize {
        let n = PATCH_CELLS as usize;
        let from = Vec3::from(offset) - self.corner;
        let [i, j] = self
            .ways
            .map(|w| (from.dot(w).max(0.0).round() as usize).min(n));
        j * (n + 1) + i
    }

    fn at(&self, offset: [f32; 3]) -> f32 {
        let n = PATCH_CELLS as usize;
        let from = Vec3::from(offset) - self.corner;
        let [i, j] = self
            .ways
            .map(|w| (from.dot(w).max(0.0) as usize).min(n - 1));
        self.rise[j * n + i]
    }

    /// How steep the ground is on which something so tall stands: a tree asks
    /// for more room than a ledge has.
    fn under(&self, offset: [f32; 3], tall: f32) -> f32 {
        let own = self.at(offset);
        if tall < 2.0 {
            return own;
        }
        let mut sum = 0.0;
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let aside = self.ways.map(|w| w.normalize_or_zero() * 1.6);
            sum += self.at((Vec3::from(offset) + aside[0] * x + aside[1] * z).to_array());
        }
        own.max(0.30 * sum)
    }

    /// Hangs climbers down the steep squares.
    fn hang(
        &self,
        planet: &Planet,
        id: PatchId,
        center: DVec3,
        points: &[SurfacePoint],
        out: &mut Vec<Plant>,
    ) {
        let n = PATCH_CELLS as usize;
        let seed = derive(planet.seed, Subsystem::Flora, 0xc11f);
        let square = seed
            ^ (u64::from(id.face as u8) << 60)
            ^ (u64::from(id.level) << 54)
            ^ (u64::from(id.x) << 27)
            ^ u64::from(id.y);
        for k in 0..n * n {
            if self.rise[k] < 1.5 {
                continue;
            }
            let (i, j) = (k % n, k / n);
            let mut dice = mix(mix(square) ^ k as u64);
            let mut roll = || {
                dice = mix(dice);
                (dice >> 40) as f32 / (1u64 << 24) as f32
            };
            let of =
                [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| &points[(j + b) * (n + 1) + i + a]);
            // Not in falling water, nor under it.
            if of.iter().any(|p| p.river[0] > -0.6) {
                continue;
            }
            let high = of
                .iter()
                .max_by(|a, b| a.height.total_cmp(&b.height))
                .expect("four");
            let low = of
                .iter()
                .min_by(|a, b| a.height.total_cmp(&b.height))
                .expect("four");
            if low.height < 1.0 {
                continue;
            }
            let warmth = high.climate[0] - high.height.max(0.0) * planet.pull().cools() as f32;
            let rain = high.climate[1];
            // Denser at the rim, where there is earth above to root in.
            let foot = Vec3::from(high.offset);
            let away = |p: &SurfacePoint| {
                let v = Vec3::from(p.offset) - Vec3::from(high.offset);
                v - self.up * v.dot(self.up)
            };
            let down = away(low).normalize_or_zero();
            let behind = self.at((foot - down * self.cell * 0.8).to_array());
            let rim = if behind < 0.9 { 1.0 } else { 0.3 };
            for (row, kind) in KINDS
                .iter()
                .enumerate()
                .filter(|(_, k)| k.on == Stand::Cliff)
            {
                let suits = share(kind.warmth, warmth) * share(kind.rain, rain) * kind.common;
                // They come in curtains, with bare rock between.
                let spot = (center + foot.as_dvec3()) / 38.0;
                let grove = crate::noise::gradient(spot, seed ^ row as u64).value as f32;
                let thick = ((grove + 0.12) / 0.3).clamp(0.0, 1.0);
                let many = suits * rim * thick * (self.cell / 1.6).min(3.0);
                let count = many as usize + usize::from(roll() < many.fract());
                for _ in 0..count.min(3) {
                    // No longer than the face below it, as far as is known.
                    let face = (high.height - low.height) * (0.8 + 1.4 * roll());
                    let long = (kind.tallest * (0.35 + 0.65 * roll())).min(face.max(0.9));
                    let along = down.cross(self.up);
                    let root =
                        foot + along * (roll() - 0.5) * self.cell + down * (0.12 + 0.05 * long);
                    // Turned so that its flat side lies along the wall. (The
                    // directions are those by which a plant is drawn.)
                    let up = self.up;
                    let east = up.cross(Vec3::Y).normalize_or(Vec3::X);
                    let north = up.cross(east);
                    let across = up.cross(down);
                    let turn = across.dot(north).atan2(across.dot(east));
                    out.push(Plant {
                        offset: root.to_array(),
                        height: long,
                        turn: turn + 0.35 * (roll() - 0.5),
                        shape: (row * VARIANTS + (roll() * VARIANTS as f32) as usize % VARIANTS)
                            as u16,
                        row: OPEN_GROUND,
                        warmth,
                        rain,
                        tint: roll(),
                        clad: false,
                        far: false,
                        stone: [0; 4],
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch::PatchData;

    #[test]
    fn trees_let_go_of_cliffs_and_keep_to_slopes() {
        assert_eq!(holds_on(0.4, 12.0), 1.0, "a hillside keeps its forest");
        assert_eq!(holds_on(1.1, 12.0), 0.0);
        assert!(holds_on(1.6, 0.2) < 0.05 && holds_on(1.6, 0.2) > 0.0);
        assert_eq!(holds_on(4.0, 0.2), 0.0);
    }

    #[test]
    fn hardly_anything_grows_on_a_cliff() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        // Fine patches at steep places where it is mild and wet.
        let (mut trees, mut on_cliffs, mut small, mut patches, mut vines) = (0, 0, 0, 0, 0);
        for k in 0..60_000u32 {
            let y = 1.0 - (2.0 * f64::from(k) + 1.0) / 60_000.0;
            let a = 2.399_963 * f64::from(k);
            let r = (1.0 - y * y).sqrt();
            let d = DVec3::new(r * a.sin(), y, r * a.cos());
            let here = planet.height(d, 8.0);
            let c = crate::biome::climate(d.as_vec3(), here.value as f32, planet.pull());
            if here.value < 20.0
                || c.rain < 0.45
                || c.warmth < 8.0
                || here.slope.length() / planet.radius < 1.0
            {
                continue;
            }
            let patch = PatchData::generate(&planet, PatchId::containing(d, 17));
            patches += 1;
            for p in &patch.plants {
                if p.kind().on == Stand::Cliff {
                    vines += 1;
                    assert!(p.kind().climbs);
                    continue;
                }
                let at = (patch.center + Vec3::from(p.offset).as_dvec3()).normalize();
                let steep = {
                    let a = at.any_orthonormal_vector();
                    let b = at.cross(a);
                    let high = |v: DVec3| {
                        let d = (at + v * (1.5 / planet.radius)).normalize();
                        planet.height(d, 1.2).value
                    };
                    (high(a) - high(-a)).hypot(high(b) - high(-b)) / 3.0
                };
                trees += usize::from(p.height > 3.0);
                on_cliffs += usize::from(p.height > 3.0 && steep > 1.4);
                small += usize::from(p.height < 1.0 && steep > 1.8);
            }
            if patches == 40 {
                break;
            }
        }
        println!(
            "{patches} patches, {trees} trees, {on_cliffs} on cliffs; {small} small ones, {vines} hanging"
        );
        assert!(patches > 5 && trees > 100 && vines > 20);
        assert!(on_cliffs * 30 < trees, "{on_cliffs} of {trees}");
    }
}
