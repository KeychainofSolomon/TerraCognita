//! Fields of small volcanoes.
//!
//! A great volcano has one throat that stays open. Where melt comes up slowly
//! and here and there, each bit of it finds a way of its own, bursts out once,
//! heaps up a cone of cinders within months and is done. After a million years
//! such a country holds dozens to hundreds of them.
//!
//! They stand where the plates say that melt comes up under land: along rifts,
//! round hot spots, behind the coasts under which sea floor dives, and here and
//! there on sheets of old lava. A fresh cone is 0.18 of its width high, with a
//! crater 0.4 of its width across; with age it falls to less than half of that
//! and its crater fills (Wood 1980; `docs/research/volcanism.md`). How far one
//! is worn is told by the one law of `erosion.rs`.

use crate::erosion::{Stands, outlasts};
use crate::field::Field;
use crate::noise::gradient;
use crate::plates::{Plates, smooth};
use crate::seed::{Subsystem, derive, mix};
use glam::DVec3;
use std::collections::HashMap;
use std::f64::consts::PI;

/// Kilometres between the places that are asked for a field.
const SPACING: f64 = 105.0;
/// Million years for which such a country is fed.
const FED: f64 = 2.5;
/// Metres that the widest cone is across, and its throw of cinders beyond.
const WIDEST: f64 = 1900.0;
const LITTER: f64 = 1.7;
/// Metres that a square of the index is wide.
const SQUARE: f64 = 4000.0;

/// One that burst out once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cone {
    pub at: DVec3,
    /// Million years since.
    pub age: f64,
    /// Metres from side to side.
    pub wide: f64,
    /// Metres from its foot to its rim today.
    pub high: f64,
    seed: u64,
}

/// All of a world.
#[derive(Default)]
pub struct Cones {
    pub all: Vec<Cone>,
    /// How many fields they stand in.
    pub fields: usize,
    squares: HashMap<[i32; 3], Vec<u32>>,
    radius: f64,
}

fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

impl Cones {
    pub fn new(plates: &Plates) -> Self {
        let radius = plates.settings.radius;
        let seed = derive(plates.settings.seed, Subsystem::Cones, 0);
        let kilometres = radius / 1000.0;
        let count = (4.0 * PI * kilometres * kilometres / (SPACING * SPACING)) as u64;
        let golden = PI * (3.0 - 5.0_f64.sqrt());
        let (mut all, mut fields) = (Vec::new(), 0);
        // Where less pulls, cinders fly farther, and lie as steep: wider, not
        // higher for its width.
        let throws = (crate::gravity::EARTH / plates.settings.gravity).clamp(0.6, 2.0);
        for i in 0..count.clamp(200, 200_000) {
            let h = mix(seed ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let lot = |k: u64| unit(mix(h ^ k));
            let y = 1.0 - 2.0 * (i as f64 + lot(1)) / count as f64;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let turn = golden * (i as f64 + 0.6 * lot(2));
            let middle = DVec3::new(r * libm::cos(turn), y, r * libm::sin(turn));
            let here = plates.at(middle);
            if here.continent < 0.6 || here.height < 60.0 {
                continue;
            }
            let fed = here.volcanic.max(0.25 * here.traps);
            if lot(3) >= 0.25 * smooth(0.06, 0.6, fed) {
                continue;
            }
            fields += 1;
            let far = 9_000.0 + 26_000.0 * lot(4);
            let many = 14 + (150.0 * lot(5) * lot(5)) as u64;
            // Melt comes up along cracks: longer one way than across it.
            let (e, n) = middle.any_orthonormal_pair();
            let way = 2.0 * PI * lot(6);
            let long = e * libm::cos(way) + n * libm::sin(way);
            let side = middle.cross(long);
            for k in 0..many {
                let own = |j: u64| unit(mix(h ^ mix(k * 16 + j + 100)));
                let out = libm::sqrt(-2.0 * libm::log(own(0).max(1.0e-6))).min(2.6);
                let turn = 2.0 * PI * own(1);
                let at = middle
                    + (long * libm::cos(turn) + side * (0.55 * libm::sin(turn)))
                        * (out * 0.5 * far / radius);
                let at = crate::cube::unit(at);
                if plates.at(at).height < 15.0 {
                    continue;
                }
                let age = FED * libm::pow(own(2), 1.4);
                let wide = (330.0 + 1500.0 * libm::pow(own(3), 2.2)) * throws;
                all.push(Cone {
                    at,
                    age,
                    wide: wide.min(WIDEST),
                    high: 0.18 * wide.min(WIDEST) * outlasts(2.0 * age, Stands::Cone),
                    seed: mix(h ^ mix(k + 7)),
                });
            }
        }
        Self::of(all, fields, radius)
    }

    fn of(all: Vec<Cone>, fields: usize, radius: f64) -> Self {
        let mut squares: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (which, cone) in all.iter().enumerate() {
            // Every square that it reaches into.
            let reach = 0.5 * LITTER * WIDEST;
            let (low, high) = (
                (cone.at * radius - reach) / SQUARE,
                (cone.at * radius + reach) / SQUARE,
            );
            for x in low.x.floor() as i32..=high.x.floor() as i32 {
                for y in low.y.floor() as i32..=high.y.floor() as i32 {
                    for z in low.z.floor() as i32..=high.z.floor() as i32 {
                        squares.entry([x, y, z]).or_default().push(which as u32);
                    }
                }
            }
        }
        Self {
            all,
            fields,
            squares,
            radius,
        }
    }

    fn near(&self, direction: DVec3) -> impl Iterator<Item = &Cone> {
        let square = (direction * self.radius / SQUARE).floor();
        (self
            .squares
            .get(&[square.x as i32, square.y as i32, square.z as i32]))
        .into_iter()
        .flatten()
        .map(|i| &self.all[*i as usize])
    }

    /// Metres that they add to the ground in a direction, where one asks for
    /// points so many metres apart.
    pub fn relief(&self, direction: DVec3, metres: f64) -> Field {
        let mut out = Field::constant(0.0);
        if metres > 0.5 * WIDEST {
            return out;
        }
        for cone in self.near(direction) {
            let to = direction - cone.at;
            let straight = to.length() * self.radius;
            let shows = 1.0 - smooth(0.18 * cone.wide, 0.5 * cone.wide, metres);
            if straight >= 0.62 * cone.wide || shows <= 0.0 {
                continue;
            }
            let own = self.one(cone, direction, to, straight) * shows;
            // Where two have grown together the lesser is buried in the other.
            if own.value > out.value {
                out = own;
            }
        }
        out
    }

    fn one(&self, cone: &Cone, direction: DVec3, to: DVec3, straight: f64) -> Field {
        let half = 0.5 * cone.wide;
        // None is round: the wind blew while it grew.
        let often = self.radius / half;
        let mut lobes = gradient(direction * often, cone.seed);
        lobes.slope *= often;
        let away = Field {
            value: straight.max(0.5),
            slope: to / to.length().max(1.0e-12) * self.radius,
        } * (lobes * 0.08 + 1.0);
        // Straight flanks, from the foot up to the rim.
        let rim = 0.4 * half;
        let flank = (away * (-1.0 / (half - rim)) + half / (half - rim)).at_least(0.0);
        // Within the rim it falls away again, to a floor that fills with age.
        let left = outlasts(3.0 * cone.age, Stands::Cone);
        // (No deeper than its walls can stand: cinders lie at 33 degrees.)
        let deep = 0.37 * left;
        let pit = (away * (1.0 / rim)).smoothstep(0.15, 1.0) * deep + (1.0 - deep);
        // Some lost a side to the lava that ran out under it.
        let pit = if unit(mix(cone.seed ^ 3)) < 0.35 {
            let turn = 2.0 * PI * unit(mix(cone.seed ^ 4));
            let (e, n) = cone.at.any_orthonormal_pair();
            let way = e * libm::cos(turn) + n * libm::sin(turn);
            let along = |way: DVec3| Field {
                value: to.dot(way) * self.radius,
                slope: way * self.radius,
            };
            let beside = along(cone.at.cross(way)) * (1.0 / (1.6 * rim));
            let gap = (beside * beside * -1.0 + 1.0).at_least(0.0)
                * along(way).smoothstep(0.0, 1.6 * rim);
            (pit, gap * (0.35 * left))
        } else {
            (pit, Field::constant(0.0))
        };
        let (pit, gap) = pit;
        let body = if away.value < rim { pit } else { flank };
        body * (gap * -1.0 + 1.0) * cone.high
    }

    /// How much of the ground is their rock, how fresh it is and what melt it
    /// was, as `Volcanoes::rock` tells it.
    pub fn rock(&self, direction: DVec3) -> [f32; 3] {
        let mut out = [0.0f32; 3];
        for cone in self.near(direction) {
            let part = direction.distance(cone.at) * self.radius / (0.5 * cone.wide);
            let share = (1.0 - smooth(1.0, LITTER, part)) as f32;
            if share > out[0] {
                // Bare for some ten thousand years.
                let fresh = 0.85 * libm::exp(-cone.age / 0.03);
                out = [share, fresh as f32, 0.17];
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fields stand on land that is fed from below, hold dozens each, no cone
    /// is much steeper than cinders lie (33 degrees; a little more at the edge
    /// of a breach), and its slope is told truly.
    #[test]
    fn small_volcanoes_stand_in_fields() {
        for seed in [1, 7] {
            let plates = Plates::new(crate::plates::Settings {
                seed,
                radius: 6_371_000.0,
                count: None,
                gravity: crate::gravity::EARTH,
                ocean: 0.6,
                hot_spots: 8,
            });
            let cones = Cones::new(&plates);
            println!(
                "world {seed}: {} in {} fields",
                cones.all.len(),
                cones.fields
            );
            assert!((8..400).contains(&cones.fields));
            assert!(cones.all.len() > 20 * cones.fields);
            let (mut asked, mut off, mut over, mut steepest) = (0, 0, 0, 0.0f64);
            for cone in cones.all.iter().step_by(37) {
                let (e, n) = cone.at.any_orthonormal_pair();
                for k in 0..24 {
                    let turn = f64::from(k) * 0.7;
                    let far = 0.6 * cone.wide * f64::from(k + 1) / 25.0;
                    let way = e * libm::cos(turn) + n * libm::sin(turn);
                    let d = (cone.at + way * (far / cones.radius)).normalize();
                    let h = cones.relief(d, 5.0);
                    let step = 0.02 / cones.radius;
                    let there = |s: f64| cones.relief(d + way * (s * step), 5.0).value;
                    let measured = (there(1.0) - there(-1.0)) / 0.04;
                    let told = h.slope.dot(way) / cones.radius;
                    asked += 1;
                    off += usize::from((told - measured).abs() > 0.03);
                    let steep = h.slope.length() / cones.radius;
                    steepest = steepest.max(steep);
                    over += usize::from(steep > 0.70);
                }
            }
            // (On a crease, as at a rim, there is no one slope.)
            assert!(off * 200 < asked, "{off} of {asked}");
            println!(
                "the steepest {:.0} degrees; {over} of {asked} over 35",
                steepest.atan().to_degrees()
            );
            assert!(steepest < 0.90 && over * 50 < asked);
        }
    }
}
