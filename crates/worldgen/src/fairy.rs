//! Fairy rings: a sort of fungus of their own, and rare.
//!
//! In nature one spore's threads grow outward through the soil at the same
//! pace on all sides, a hand's breadth to a foot a year. Behind their edge
//! the food is spent and they die; so the living part is a ring, and the
//! fruit stands on it. The older, the wider. Here the same: a ring has a
//! middle and an age, and what stands on it follows from where it is.
//!
//! **Each has a number of its own that never changes** ([`Ring::id`]), and is
//! found again from it ([`Planet::fairy_ring`]): they are to serve as doors
//! from one to another later. Whoever builds that needs [`Planet::fairy_rings`]
//! (those near a place), [`Ring::holds`] (whether one stands within), and the
//! number to remember.
//!
//! None is ever of great fungi, by the owner's word.

use crate::cube::PatchId;
use crate::flora::{KINDS, OPEN_GROUND, Plant, Stand, VARIANTS};
use crate::patch::SurfacePoint;
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::{DVec3, Vec3};

/// Metres to the side of the squares that have one ring at the most.
const SIDE: f64 = 900.0;
/// Of so many squares where one could be, one has it.
const ONE_IN: f64 = 40.0;
/// Metres high: none stands taller.
pub const TALLEST: f32 = 0.34;

/// What a ring is of. It follows from its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sort {
    /// Pale caps in grassland: the common one.
    Meadow,
    /// Red caps, under trees.
    Red,
    /// Black caps, where it is cold.
    Black,
    /// Golden trumpets, where it is warm and wet.
    Golden,
    /// On odd soil: they shine when there is little light.
    Pale,
}

impl Sort {
    pub const ALL: [Self; 5] = [
        Self::Meadow,
        Self::Red,
        Self::Black,
        Self::Golden,
        Self::Pale,
    ];

    /// The kind of `flora::KINDS` that stands on it.
    pub fn kind(self) -> &'static str {
        match self {
            Self::Meadow => "fairy ring, meadow",
            Self::Red => "fairy ring, redcap",
            Self::Black => "fairy ring, blackcap",
            Self::Golden => "fairy ring, golden",
            Self::Pale => "fairy ring, foxfire",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    /// Its own for ever: which square of the world it lies in.
    pub id: u64,
    pub sort: Sort,
    /// Its middle, from the planet's.
    pub middle: DVec3,
    /// Metres from there to where the caps stand.
    pub radius: f64,
    /// Years since the spore fell.
    pub age: f64,
    /// Metres high, the usual cap of it.
    pub tall: f32,
}

impl Ring {
    /// Whether a place on the ground lies within the ring.
    pub fn holds(&self, at: DVec3) -> bool {
        at.distance(self.middle) < self.radius
    }
}

fn unit(x: u64) -> f64 {
    (mix(x) >> 11) as f64 / (1u64 << 53) as f64
}

fn number(id: PatchId) -> u64 {
    (id.face as u64) << 60 | u64::from(id.x) << 30 | u64::from(id.y)
}

impl Planet {
    fn ring_level(&self) -> u8 {
        (std::f64::consts::FRAC_PI_2 * self.radius / SIDE)
            .log2()
            .ceil() as u8
    }

    /// The ring of a square, if it has one.
    fn ring_in(&self, id: PatchId) -> Option<Ring> {
        let seed = derive(self.seed, Subsystem::Flora, 0xfa1) ^ number(id);
        // (Most squares are done with here: that costs nothing.)
        if unit(seed) > 1.0 / ONE_IN {
            return None;
        }
        *self
            .rings
            .get_or((id.face as u8, id.x, id.y), || self.lay_ring(id, seed))
    }

    fn lay_ring(&self, id: PatchId, seed: u64) -> Option<Ring> {
        // Some places of the square are tried: a ring needs level, dry,
        // green ground.
        (0..4u64).find_map(|n| {
            let lot = |k: u64| unit(seed ^ (n + 1) << 8 ^ k);
            let part = |k: u64| (2.0 + 12.0 * lot(k)) as u32;
            let up = id.direction(part(1), part(2), 16);
            let ground = self.height(up, 6.0);
            let slope = ground.slope.length() / self.radius;
            if ground.value < 3.0 || slope > 0.16 {
                return None;
            }
            let c = crate::biome::climate(up.as_vec3(), ground.value as f32, self.pull());
            if c.rain < 0.34 || !(-4.0..29.0).contains(&c.warmth) || c.crystal > 0.6 {
                return None;
            }
            let (_, water, sand) = self.ground_water_and_sand(up, 6.0);
            if sand > 0.2 || water.is_some_and(|w| w.deep > -1.0) {
                return None;
            }
            let amounts = crate::ground::amounts(c, ground.value as f32, 0.0);
            let wooded: f32 = crate::ground::LAYERS
                .iter()
                .zip(&amounts)
                .filter(|(l, _)| l.stand == Stand::Trees)
                .map(|(_, a)| *a)
                .sum();
            let sort = match () {
                () if c.strange > 0.56 => Sort::Pale,
                () if c.warmth < 4.0 => Sort::Black,
                () if c.warmth > 19.0 && c.rain > 0.45 => Sort::Golden,
                () if wooded > 0.35 => Sort::Red,
                () => Sort::Meadow,
            };
            // How fast the threads run: soft wet ground lets them, cold and
            // roots do not. Metres a year.
            let pace = match sort {
                Sort::Meadow => 0.20,
                Sort::Golden => 0.16,
                Sort::Pale => 0.12,
                Sort::Red => 0.10,
                Sort::Black => 0.07,
            };
            // Few grow old.
            let age = 14.0 + 60.0 * lot(5).powi(3) + 6.0 * lot(6);
            let tall = match sort {
                Sort::Meadow => 0.13,
                Sort::Golden => 0.16,
                Sort::Pale => 0.22,
                Sort::Red => 0.24,
                Sort::Black => 0.18,
            } * (0.8 + 0.4 * lot(7));
            Some(Ring {
                id: number(id),
                sort,
                middle: up * (self.radius + ground.value),
                radius: (age * pace).clamp(1.1, 11.0),
                age,
                tall: (tall as f32).min(TALLEST),
            })
        })
    }

    /// The fairy rings whose middles lie within so many metres of a place.
    pub fn fairy_rings(&self, direction: DVec3, reach: f64) -> Vec<Ring> {
        if self.moon_land().is_some() {
            return Vec::new();
        }
        let level = self.ring_level();
        let east = direction.any_orthonormal_vector();
        let north = direction.cross(east);
        let steps = (reach / (0.45 * SIDE)).ceil().max(1.0) as i32;
        let mut seen = std::collections::HashSet::new();
        let mut all = Vec::new();
        for i in -steps..=steps {
            for j in -steps..=steps {
                let off = (east * f64::from(i) + north * f64::from(j)) * (reach / f64::from(steps));
                let at = crate::cube::unit(direction + off / self.radius);
                let id = PatchId::containing(at, level);
                if seen.insert(id)
                    && let Some(ring) = self.ring_in(id)
                    && ring.middle.normalize().distance(direction) * self.radius < reach
                {
                    all.push(ring);
                }
            }
        }
        all
    }

    /// A ring by its number.
    pub fn fairy_ring(&self, id: u64) -> Option<Ring> {
        let level = self.ring_level();
        let side = 1u32 << level;
        let (x, y) = ((id >> 30 & 0x3fff_ffff) as u32, (id & 0x3fff_ffff) as u32);
        let face = *crate::cube::Face::ALL.get((id >> 60) as usize)?;
        (x < side && y < side)
            .then_some(PatchId { face, level, x, y })
            .and_then(|id| self.ring_in(id))
    }
}

/// The caps of a ring: where each stands from its middle (metres east and
/// north), how tall, and lots for the rest.
fn caps(ring: &Ring) -> Vec<([f64; 2], f32, [f32; 3])> {
    let count = (std::f64::consts::TAU * ring.radius / 0.42).max(9.0) as u64;
    let lot = |k: u64, n: u64| unit(ring.id.rotate_left(17) ^ k << 8 ^ n);
    (0..count)
        // Here and there one is missing; never many together.
        .filter(|k| lot(*k, 0) > 0.12)
        .map(|k| {
            let turn = std::f64::consts::TAU * (k as f64 + 0.55 * (lot(k, 1) - 0.5)) / count as f64;
            // The ground does not let the threads run alike on all sides.
            let bent = 1.0
                + 0.035 * (2.0 * turn + lot(0, 7) * 6.0).sin()
                + 0.025 * (3.0 * turn + lot(0, 8) * 6.0).sin();
            let out = ring.radius * bent + 0.16 * (lot(k, 2) - 0.5);
            (
                [turn.cos() * out, turn.sin() * out],
                ring.tall * (0.55 + 0.6 * lot(k, 3) as f32),
                [lot(k, 4) as f32, lot(k, 5) as f32, lot(k, 6) as f32],
            )
        })
        .collect()
}

/// Puts on a patch the caps that stand on it, and clears the ring's inside
/// of what is tall.
pub(crate) fn lay(
    planet: &Planet,
    id: PatchId,
    center: DVec3,
    points: &[SurfacePoint],
    plants: &mut Vec<Plant>,
) {
    if crate::flora::cells_across(planet.radius, id).is_none_or(|c| c > crate::flora::HERBS_WITHIN)
        || points.iter().all(|p| p.height < 1.0)
    {
        return;
    }
    let up = center.normalize();
    let across = std::f64::consts::FRAC_PI_2 * planet.radius / f64::from(1u32 << id.level);
    for ring in planet.fairy_rings(up, 0.8 * across + 14.0) {
        let Some(kind) = KINDS.iter().position(|k| k.name == ring.sort.kind()) else {
            continue;
        };
        let foot = ring.middle.normalize();
        let east = foot.any_orthonormal_vector();
        let north = foot.cross(east);
        // Inside the grass is starved, and nothing grows where the caps are.
        plants.retain(|p| {
            let at = center + Vec3::from(p.offset).as_dvec3();
            let away = at.distance(ring.middle);
            let on = (away - ring.radius).abs() < 0.30;
            !(on && p.height < 3.0) && !(away < ring.radius && p.height > 0.35 && p.height < 3.0)
        });
        for ([x, y], tall, lots) in caps(&ring) {
            let to = (foot + (east * x + north * y) / planet.radius).normalize();
            if PatchId::containing(to, id.level) != id {
                continue;
            }
            let high = planet.height(to, 1.0).value;
            let near = &points[points.len() / 3];
            plants.push(Plant {
                offset: (to * (planet.radius + high) - center).as_vec3().to_array(),
                height: tall,
                turn: lots[0] * std::f32::consts::TAU,
                shape: (kind * VARIANTS + (lots[1] * 2.999) as usize) as u16,
                row: OPEN_GROUND,
                warmth: near.climate[0],
                rain: near.climate[1].clamp(0.0, 0.98),
                tint: lots[2] * 0.99,
                clad: false,
                far: false,
                stone: if KINDS[kind].paint.is_some() {
                    crate::fruit::plain(lots[2])
                } else {
                    crate::fruit::dressed(KINDS[kind].hues, to * planet.radius, kind as u64, 0.3)
                },
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_are_rare_small_and_found_by_their_number() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let level = planet.ring_level();
        let (mut land, mut found) = (0, Vec::new());
        for k in 0..40_000u32 {
            let y = 0.9 - 1.8 * f64::from(k) / 40_000.0;
            let (a, r) = (2.399_963 * f64::from(k), (1.0 - y * y).sqrt());
            let d = DVec3::new(r * a.sin(), y, r * a.cos());
            if planet.height(d, 400.0).value < 5.0 {
                continue;
            }
            land += 1;
            found.extend(planet.ring_in(PatchId::containing(d, level)));
        }
        println!("{} rings in {land} squares of land", found.len());
        assert!(found.len() * 400 > land && found.len() * 40 < land);
        let mut sorts = std::collections::HashMap::new();
        for ring in &found {
            *sorts.entry(ring.sort).or_insert(0) += 1;
            assert_eq!(planet.fairy_ring(ring.id), Some(*ring));
            assert!(
                planet
                    .fairy_rings(ring.middle.normalize(), 30.0)
                    .contains(ring)
            );
            assert!(ring.tall <= TALLEST && ring.radius <= 11.0);
            assert!(ring.holds(ring.middle));
            assert!(caps(ring).iter().all(|c| c.1 < 1.2 * TALLEST));
        }
        println!("{sorts:?}");
        assert!(sorts.len() >= 4);
        for sort in Sort::ALL {
            let kind = KINDS
                .iter()
                .find(|k| k.name == sort.kind())
                .expect("its kind");
            assert_eq!(kind.on, Stand::Ring);
            assert!(kind.tallest <= TALLEST);
        }
    }
}
