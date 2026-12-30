//! Upright cracks in the ground itself: what makes a mountainside of
//! buttresses, square corners and gullies, where it would else be a smooth
//! dome.
//!
//! Rock is cracked through and through in sets of even planes, the same for
//! a whole country (`outcrops.rs` cuts its blocks along such planes too).
//! Between two cracks stands a block of the wall, and it has fallen back as
//! one: further than its neighbour or less far. Water and frost come in by the
//! cracks and widen them, so a gully lies along each.
//!
//! Nothing here is laid over a finished mountain. How far the cracks have
//! opened is asked of the erosion (`erosion::opens`): rain, frost, and how
//! hard the rock is. How steep a front stands follows from the rock and the
//! world's pull. And it comes before the beds are worn (`rock::worn`), so
//! that a ledge runs level round every buttress.
//!
//! Read off pictures: `docs/research/walls-read.md`.

use crate::field::Field;
use crate::gravity::Pull;
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::DVec3;

/// Metres between the greatest cracks, which part whole shoulders of a
/// mountain and are seen from kilometres up, those that part towers, those
/// that part buttresses, and those that make flutes.
const APART: [f64; 4] = [460.0, 150.0, 48.0, 16.0];
/// How much of that a block may have fallen back behind its neighbour, for
/// each: flutes are shallow.
const BACK: [f64; 4] = [0.16, 0.28, 0.30, 0.17];

fn ease(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn unit(bits: u64) -> f64 {
    (bits >> 11) as f64 / (1u64 << 53) as f64
}

/// How far a wall has fallen back at a place along a line across one set of
/// cracks, as a share of what a block may, from -0.5 to 0.5; how deep in a
/// gully it lies, from 0 to 1; and how both change along the line. `x` counts
/// cracks; `steps`: how much of the way from crack to crack one block takes to
/// go over into the next, where they differ by a whole share; `least`: at the
/// least; `gully`: how much of it a gully takes on each side.
fn across(x: f64, steps: f64, least: f64, gully: f64, seed: u64) -> [f64; 4] {
    let lot = |k: i64, salt: u64| unit(mix(seed ^ mix(k as u64 ^ salt)));
    // (Never evenly apart.)
    let line = |k: i64| k as f64 + 0.75 * (lot(k, 1) - 0.5);
    let mut k = x.floor() as i64;
    if x < line(k) {
        k -= 1;
    } else if x >= line(k + 1) {
        k += 1;
    }
    let (a, b) = (line(k), line(k + 1));
    // The nearer crack, and which way from it.
    let (near, other, way) = if x - a < b - x {
        (a, k - 1, 1.0)
    } else {
        (b, k + 1, -1.0)
    };
    let off = (x - near).abs();
    let (own, next) = (lot(k, 2) - 0.5, lot(other, 2) - 0.5);
    let wide = (steps * (own - next).abs()).max(least).min(0.45);
    let (mut back, mut turns) = (own, 0.0);
    if off < 0.5 * wide {
        let t = 0.5 + off / wide;
        back = next + (own - next) * (t * t * (3.0 - 2.0 * t));
        turns = (own - next) * 6.0 * t * (1.0 - t) / wide * way;
    }
    let (mut deep, mut falls) = (0.0, 0.0);
    // (Not every crack has opened.)
    let open = lot(if way > 0.0 { k } else { k + 1 }, 3);
    if off < gully {
        let t = 1.0 - off / gully;
        deep = open * t * t * (3.0 - 2.0 * t);
        falls = -open * 6.0 * t * (1.0 - t) / gully * way;
    }
    [back, turns, deep, falls]
}

impl Planet {
    /// Metres that the ground lies higher or lower for the cracks in its
    /// rock, where it climbs so many metres in each. `spacing`: metres
    /// between the points of ground that will show it. `opens`: see
    /// `erosion::opens`; `stands`: how steep a front of this rock stands, as
    /// rise over run, under an Earth's pull.
    pub(crate) fn cracked(
        &self,
        direction: DVec3,
        spacing: f64,
        climbs: f64,
        opens: f64,
        stands: f64,
    ) -> Field {
        self.cracked_from(0, direction, spacing, climbs, opens, stands)
    }

    /// The same with only the cracks from the so-manieth size on: for a wall
    /// that is no larger than what the greater ones part.
    pub(crate) fn cracked_from(
        &self,
        least: usize,
        direction: DVec3,
        spacing: f64,
        climbs: f64,
        opens: f64,
        stands: f64,
    ) -> Field {
        let mut out = Field::constant(0.0);
        let steep = ease(0.36, 0.80, climbs);
        if steep <= 0.0 || APART[0] < 3.0 * spacing {
            return out;
        }
        let pull: Pull = self.pull();
        // A block that has fallen back by a metre lies lower by as much as
        // the ground climbs in one. Past what a front can stand to there is
        // no more to it.
        let stands = stands / pull.against_earth().clamp(0.4, 2.5);
        let climbs = climbs.min(0.62 * stands);
        // The planes are even, but the country bends them.
        let seed = derive(self.seed, Subsystem::Rock, 0x101_7000);
        let often = self.radius / 2600.0;
        let mut bends = crate::noise::gradient(direction * often, seed) * 420.0;
        bends.slope *= often;
        // Three sets of planes, the same for a whole country. Where the land was
        // folded most cracks run along the folds: rock that is bent breaks over
        // its back.
        let mut sets = [DVec3::X, DVec3::Y, DVec3::Z].map(|way| {
            // Seen from above its cracks lie the further apart the flatter the
            // planes lie there; quite flat ones are no upright cracks.
            let lies = way.reject_from(direction).length();
            let turned = if way == DVec3::Y { -1.0 } else { 1.0 };
            let along = Field {
                value: direction.dot(way) * self.radius,
                slope: way * self.radius,
            };
            (along + bends * turned, ease(0.42, 0.66, lies))
        });
        let mut folds = None;
        if let Some((_, much, over)) = self.push(direction)
            && much > 0.0
        {
            sets.iter_mut().for_each(|s| s.1 *= 1.0 - 0.7 * much);
            folds = Some((over * 1000.0 + bends * 0.3, much));
        }
        for (i, apart) in APART.into_iter().enumerate().skip(least) {
            let keep = ((apart / spacing - 3.0) / 3.0).clamp(0.0, 1.0);
            if keep <= 0.0 {
                break;
            }
            for (d, (along, holds)) in sets.into_iter().chain(folds).enumerate() {
                if holds <= 0.0 {
                    continue;
                }
                let at = along.value / apart;
                let changes = along.slope / apart;
                let [back, turns, deep, falls] = across(
                    at,
                    1.5 * BACK[i] * climbs / (stands - climbs).max(0.4),
                    (0.05f64).max(2.6 * spacing / apart),
                    (0.05 + 0.20 * opens).max(2.6 * spacing / apart),
                    mix(seed ^ if d < 3 { i * 3 + d } else { 100 + i } as u64),
                );
                let high = apart * climbs * steep * keep * holds;
                let gully = [0.15, 0.26, 0.30, 0.18][i] * opens;
                out = out
                    + Field {
                        value: high * (BACK[i] * back - gully * deep),
                        slope: changes * (high * (BACK[i] * turns - gully * falls)),
                    };
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Along the ground nothing jumps, blocks keep their own level between
    /// cracks, and the slope told is the slope there.
    #[test]
    fn blocks_stand_between_their_cracks() {
        let at = |x: f64| across(x, 0.3, 0.05, 0.15, 7);
        let (mut level, mut last) = (0, at(0.0));
        const STEP: f64 = 1.0e-4;
        for k in 1..400_000 {
            let x = f64::from(k) * STEP;
            let here = at(x);
            assert!((here[0] - last[0]).abs() < 0.01 && (here[2] - last[2]).abs() < 0.01);
            level += usize::from(here[1] == 0.0);
            let slope = (at(x + 1.0e-6)[0] - at(x - 1.0e-6)[0]) / 2.0e-6;
            assert!(
                (slope - here[1]).abs() < 0.2,
                "{x}: {slope} told as {}",
                here[1]
            );
            last = here;
        }
        assert!(level > 250_000, "{level}");
    }

    /// A steep hillside is cut by them and a gentle one is not; on a lighter
    /// world the fronts stand taller.
    #[test]
    fn steep_ground_is_cut_into_blocks() {
        let tall = |pull: f64, climbs: f64| {
            let planet = Planet::new(1, 6_371_000.0, 0.0, pull);
            let d = DVec3::new(0.5, 0.4, 0.7).normalize();
            let east = d.any_orthonormal_vector();
            (0..3000)
                .map(|k| (d + east * (f64::from(k) / planet.radius)).normalize())
                .map(|p| planet.cracked(p, 1.0, climbs, 0.6, 2.75).value.abs())
                .fold(0.0, f64::max)
        };
        let earth = crate::gravity::EARTH;
        assert_eq!(tall(earth, 0.2), 0.0);
        let own = tall(earth, 1.8);
        println!("up to {own:.0} m");
        assert!((15.0..190.0).contains(&own));
        assert!(tall(0.3 * earth, 2.6) > tall(earth, 2.6));
    }

    /// What the cracks add to the time that a point of steep ground takes.
    #[test]
    fn steep_ground_costs_little_more() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let _ = planet.rivers();
        let mut steep = Vec::new();
        for k in 0..60_000u32 {
            let y = 0.7 - 1.4 * f64::from(k) / 60_000.0;
            let a = 2.399_963 * f64::from(k);
            let r = (1.0 - y * y).sqrt();
            let d = DVec3::new(r * a.sin(), y, r * a.cos());
            if planet.height(d, 200.0).slope.length() / planet.radius > 0.6 {
                steep.push(d);
            }
        }
        let time = |f: &dyn Fn(DVec3) -> f64| {
            let began = std::time::Instant::now();
            let mut sum = 0.0;
            for d in &steep {
                let east = d.any_orthonormal_vector();
                for k in 0..200 {
                    sum += f((*d + east * (f64::from(k) / planet.radius)).normalize());
                }
            }
            assert!(sum.is_finite());
            1.0e6 * began.elapsed().as_secs_f64() / (200 * steep.len()) as f64
        };
        let all = time(&|d| planet.height(d, 1.0).value);
        let own = time(&|d| {
            let here = planet.erosion_here(d, 900.0);
            let frost = crate::frost::splits(here.warmth, crate::frost::seasons(d), here.rain);
            let opens = crate::erosion::opens(here.rain, frost, here.hard);
            planet.cracked(d, 1.0, 1.2, opens, 2.0).value
        });
        println!(
            "{} places: {all:.1} us a point, of it the cracks {own:.1}",
            steep.len()
        );
        assert!(own < 0.35 * all);
    }
}
