//! Ponds: small standing water that no river runs through.
//!
//! Rivers and their lakes are laid on a coarse net, and much land lies
//! between. In wet country that land is not dry: where it is level or a
//! little hollow, water stands in it. Each square of some five hundred metres
//! has one pond at the most, by its own lot, more often the wetter the
//! country and the more of a hollow the place is; small ones are many and
//! large ones few, from a pool of ten paces to a mere a stone's throw wide.
//!
//! Its water stands level a little under the ground about it, its bed falls
//! from a flat shore as an oasis's does, and no shore is an oval. It only
//! digs: the land about it stays as it was, but for a low bank where that
//! would have let the water out. What grows by water and in it finds it by itself,
//! for it is water like any other (`fresh.rs`, `biome::Climate::beside_water`).
//!
//! Left out so far: creeks that feed and leave them, and ponds that dry in
//! summer. Weak: some way from the shore the ground may lie a little lower
//! than the water, and is dry all the same.

use crate::cube::PatchId;
use crate::plates::smooth;
use crate::sands::Oasis;
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::DVec3;
use std::f64::consts::TAU;

/// Metres to the side of the squares that have one pond at the most.
const SIDE: f64 = 520.0;

/// One pond.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pond {
    /// Its middle; and metres over the sea at which its water stands.
    pub at: DVec3,
    pub level: f64,
    /// Metres from its middle to its shore, the long way and the short.
    pub long: f64,
    pub wide: f64,
    /// Metres of water at its deepest.
    pub deep: f64,
    turn: f64,
    seed: u64,
    key: (u8, u32, u32),
}

fn unit(x: u64) -> f64 {
    (mix(x) >> 11) as f64 / (1u64 << 53) as f64
}

fn ways(up: DVec3) -> (DVec3, DVec3) {
    let mut east = up.cross(DVec3::Y);
    if east.length_squared() < 1.0e-4 {
        east = up.cross(DVec3::X);
    }
    let east = east.normalize();
    (east, up.cross(east))
}

impl Planet {
    fn pond_level(&self) -> u8 {
        (std::f64::consts::FRAC_PI_2 * self.radius / SIDE)
            .log2()
            .ceil() as u8
    }

    /// The pond of a square, if it has one.
    fn pond_in(&self, square: PatchId) -> Option<Pond> {
        let key = (square.face as u8, square.x, square.y);
        let seed = derive(self.seed, Subsystem::Ponds, 0)
            ^ mix((key.0 as u64) << 60 | u64::from(key.1) << 30 | u64::from(key.2));
        // (No country is so wet that more than four squares in five have one:
        // the others are done with here.)
        if unit(seed) > 0.8 {
            return None;
        }
        *self.ponds.get_or(key, || self.lay_pond(square, seed, key))
    }

    fn lay_pond(&self, square: PatchId, seed: u64, key: (u8, u32, u32)) -> Option<Pond> {
        // (Ground is asked for here to find the pond's place, not to make it:
        // what wore that ground is not to be noted again.)
        let _asked = (crate::erosion::making(), crate::erosion::making());
        let lot = |k: u64| unit(seed ^ k << 8);
        let part = |k: u64| (16.0 + 32.0 * lot(k)) as u32;
        let at = square.direction(part(1), part(2), 64);
        let (ground, water, sand) = self.before_ponds(at, 30.0);
        let slope = ground.slope.length() / self.radius;
        if ground.value < 3.0
            || slope > 0.12
            || sand.abs() > 0.2
            || water.is_some_and(|w| w.deep > -6.0)
        {
            return None;
        }
        let c = self.climate(at, ground.value as f32);
        let (rain, warmth) = (f64::from(c.rain), f64::from(c.warmth));
        if rain < 0.34 || warmth < -14.0 {
            return None;
        }
        // How the land lies about it: the lowest of six places round it tells
        // whether it would run out, their mean whether it is a hollow.
        let (east, north) = ways(at);
        let round: Vec<f64> = (0..6)
            .map(|k| {
                let turn = TAU * f64::from(k) / 6.0;
                let to = at + (east * turn.cos() + north * turn.sin()) * (45.0 / self.radius);
                self.before_ponds(to.normalize(), 30.0).0.value
            })
            .collect();
        let hollow = round.iter().sum::<f64>() / 6.0 - ground.value;
        let lowest = round.iter().copied().fold(f64::MAX, f64::min);
        // Wet country has many; so has cold, where the ground lets none through.
        let wet = (0.15 + 0.80 * smooth(0.36, 0.85, rain)) * if warmth < 0.0 { 1.4 } else { 1.0 };
        let lies = (0.45 + 0.55 * smooth(-0.5, 2.5, hollow)) * (1.0 - slope / 0.12);
        // (Of the four in five that came this far.)
        if lot(3) * 0.8 > wet * lies {
            return None;
        }
        let down = 0.3 + 0.9 * lot(4);
        let level = ground.value - down;
        if lowest < level - 0.3 {
            return None;
        }
        // Many small, few large.
        let long = 9.0 + 70.0 * lot(5) * lot(5);
        let wide = long * (0.35 + 0.45 * lot(6));
        Some(Pond {
            at,
            level,
            long,
            wide,
            deep: 0.4 + 2.2 * lot(7) * (wide / 40.0).min(1.0),
            turn: TAU * lot(8),
            seed,
            key,
        })
    }

    /// The pond that a place lies in or by, as an oasis is told, and the
    /// height of its water.
    pub(crate) fn pond(&self, direction: DVec3) -> Option<(Oasis, f64)> {
        let pond = self.pond_in(PatchId::containing(direction, self.pond_level()))?;
        let (east, north) = ways(pond.at);
        let off = (direction - pond.at) * self.radius;
        let (x, y) = (off.dot(east), off.dot(north));
        if x.hypot(y) > pond.long + 130.0 {
            return None;
        }
        let (s, c) = pond.turn.sin_cos();
        let (u, v) = (x * c + y * s, y * c - x * s);
        // No shore is an oval.
        let noise = |wide: f64, k: u64| {
            crate::noise::value(DVec3::new(x / wide, y / wide, 0.5), pond.seed ^ k)
        };
        let shore = 1.0 + 0.40 * noise(0.55 * pond.long, 71) + 0.18 * noise(0.18 * pond.long, 72);
        let out = (u / pond.long).hypot(v / pond.wide) / shore.max(0.45);
        let away = u.hypot(v);
        let beyond = if out > 1.0e-3 {
            away * (1.0 - 1.0 / out)
        } else {
            -pond.wide
        };
        // (Uphill lies away from the nearest shore.)
        let grows = (u / (pond.long * pond.long), v / (pond.wide * pond.wide));
        let length = grows.0.hypot(grows.1).max(1.0e-12);
        let (gu, gv) = (grows.0 / length, grows.1 / length);
        Some((
            Oasis {
                at: pond.at,
                key: (
                    u64::from(pond.key.0),
                    i64::from(pond.key.1),
                    i64::from(pond.key.2),
                ),
                down: 0.0,
                deep: pond.deep,
                out,
                beyond,
                way: east * (gu * c - gv * s) + north * (gu * s + gv * c),
            },
            pond.level,
        ))
    }

    /// The ground with a pond in it, and the pond's water, where one is.
    pub(crate) fn ponded(
        &self,
        direction: DVec3,
        ground: crate::field::Field,
        water: Option<crate::rivers::Water>,
    ) -> (crate::field::Field, Option<crate::rivers::Water>) {
        let Some((pond, level)) = self.pond(direction) else {
            return (ground, water);
        };
        let beyond = pond.beyond;
        if beyond > 60.0 {
            return (ground, water);
        }
        // The bed: deepest in the middle; a flat shore, then up.
        let (rises, steep) = if beyond < 0.0 {
            let t = (1.0 - pond.out * pond.out).clamp(0.0, 1.0);
            (-pond.deep * t, 0.04)
        } else {
            (
                0.035 * beyond + 0.0022 * beyond * beyond,
                0.035 + 0.0044 * beyond,
            )
        };
        let bed = level + rises;
        // Where the land would have let the water out, a low bank holds it.
        let fades = 1.0 - smooth(25.0, 60.0, beyond);
        let banked = ground.value + (level + 0.3 - ground.value).max(0.0) * fades;
        let own = if bed < banked {
            crate::field::Field {
                value: bed,
                slope: pond.way * (steep * self.radius),
            }
        } else {
            crate::field::Field {
                value: banked,
                slope: ground.slope,
            }
        };
        let over = own.value - level;
        // (Beyond its shore none of its water stands, whatever the ground.)
        let over = if beyond > 0.0 { over.max(0.0) } else { over };
        let lake = crate::rivers::Water {
            deep: -over,
            runs: DVec3::ZERO,
            slope: 0.0,
            mud: 0.10,
            wide: 0.0,
            falls: 0.0,
            lake: Some(level),
        };
        (own, if over < 14.0 { Some(lake) } else { water })
    }

    /// The ponds whose middles lie within so many metres of a place.
    pub fn ponds_near(&self, direction: DVec3, reach: f64) -> Vec<Pond> {
        if !self.has_plates() {
            return Vec::new();
        }
        let level = self.pond_level();
        let (east, north) = ways(direction);
        let steps = (reach / (0.9 * SIDE)).ceil() as i32;
        let mut seen = std::collections::HashSet::new();
        let mut all = Vec::new();
        for i in -steps..=steps {
            for j in -steps..=steps {
                let off = (east * f64::from(i) + north * f64::from(j)) * (0.9 * SIDE);
                let square =
                    PatchId::containing((direction + off / self.radius).normalize(), level);
                if seen.insert(square)
                    && let Some(pond) = self.pond_in(square)
                    && pond.at.distance(direction) * self.radius < reach
                {
                    all.push(pond);
                }
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wet land between rivers has standing water, dry land has none; small
    /// ponds are many and large ones few; the water lies level, under the
    /// ground about it, and is deepest in the middle.
    #[test]
    fn wet_land_has_ponds_and_their_water_lies_level() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let (mut wet, mut dry) = ((0usize, 0.0f64), (0usize, 0.0f64));
        let mut all: Vec<Pond> = Vec::new();
        for k in 0..3000u32 {
            let y = 0.9 - 1.8 * (f64::from(k) + 0.5) / 3000.0;
            let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
            let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
            let high = planet.unwatered(to, 400.0).value;
            if high < 20.0 {
                continue;
            }
            let rain = planet.climate(to, high as f32).rain;
            let found = planet.ponds_near(to, 1500.0);
            let land = if rain > 0.55 {
                &mut wet
            } else if rain < 0.25 {
                &mut dry
            } else {
                continue;
            };
            land.0 += found.len();
            land.1 += std::f64::consts::PI * 1.5 * 1.5;
            if all.len() < 400 {
                all.extend(found);
            }
        }
        println!(
            "ponds to the square kilometre: {:.2} in wet country, {:.2} in dry",
            wet.0 as f64 / wet.1,
            dry.0 as f64 / dry.1
        );
        assert!(wet.0 as f64 / wet.1 > 0.2 && wet.0 as f64 / wet.1 < 2.5);
        assert_eq!(dry.0, 0);
        let small = all.iter().filter(|p| p.long < 25.0).count();
        let large = all.iter().filter(|p| p.long > 55.0).count();
        println!(
            "{} ponds: {small} under 25 m to the shore, {large} over 55 m",
            all.len()
        );
        assert!(small > 2 * large && large > 0);
        let mut seen = 0;
        for pond in all.iter().step_by(all.len() / 25) {
            let (middle, water) = planet.ground_and_water(pond.at, 2.0);
            let water = water.expect("water in its middle");
            assert_eq!(water.lake, Some(pond.level));
            // Deepest in the middle, and so deep as it says.
            assert!(
                (water.deep - pond.deep).abs() < 0.05,
                "{} {}",
                water.deep,
                pond.deep
            );
            assert!((middle.value + water.deep - pond.level).abs() < 1.0e-6);
            let (east, north) = ways(pond.at);
            for k in 0..24 {
                let turn = TAU * f64::from(k) / 24.0;
                let way = east * turn.cos() + north * turn.sin();
                let mut last = water.deep;
                let mut shore = None;
                for step in 1..=120 {
                    let far = f64::from(step) * (pond.long + 60.0) / 120.0;
                    let to = (pond.at + way * (far / planet.radius)).normalize();
                    let (ground, water) = planet.ground_and_water(to, 2.0);
                    let deep = water.filter(|w| w.lake.is_some()).map_or(-99.0, |w| w.deep);
                    if deep > 0.0 {
                        // Under water: the top of it at one height.
                        assert!((ground.value + deep - pond.level).abs() < 1.0e-6);
                    } else if shore.is_none() {
                        shore = Some(far);
                        // The bank begins at the water's height: no step.
                        assert!(
                            (ground.value - pond.level) < 0.6,
                            "{}",
                            ground.value - pond.level
                        );
                    }
                    last = deep;
                }
                // (A shore has bays: water may come again further out, but not
                // beyond all of the pond.)
                assert!(last <= 0.0, "water {last} m deep beyond the pond");
                // Every way out comes to land.
                let shore = shore.expect("a shore");
                assert!(
                    shore > 0.2 * pond.wide && shore < 1.8 * pond.long + 5.0,
                    "{shore}"
                );
                seen += 1;
            }
        }
        assert!(seen > 400);
    }
}
