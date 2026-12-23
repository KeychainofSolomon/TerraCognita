//! Plates: why the land has the shape it has.
//!
//! The planet's shell is broken into plates that turn slowly about axes of
//! their own. Nearly everything large in a landscape follows from how two
//! of them meet:
//!
//! - **They collide.** If both carry a continent, the crust piles up into
//!   a wide, high mountain land. If one is ocean floor, it dives under the
//!   other: a deep trench where it bends down, and behind it, on the plate
//!   that stays up, a belt of mountains or a chain of islands, with
//!   volcanoes fed by the melting of what went down.
//! - **They part.** In the sea, a ridge where new floor is made; the floor
//!   sinks as it ages and cools on its way from there. On land, a rift
//!   valley between raised shoulders, with volcanoes.
//! - **They slide past.** A fault, and little relief.
//!
//! Far from every boundary lie the old, stable middles of continents.
//!
//! Besides these, a few fixed hot spots deep below burn through whatever
//! plate lies above, and leave a trail of dead volcanoes as it slides over.
//!
//! This is the world as it is today. Nothing here is stepped through time
//! yet; that is the next part, and it starts from these plates.

use crate::noise::gradient;
use crate::seed::{Subsystem, derive, mix};
use glam::DVec3;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub seed: u64,
    /// Metres.
    pub radius: f64,
    /// How many plates. Earth has about a dozen that matter.
    pub count: usize,
    /// Share of the surface that is ocean floor, from 0 to 1. Earth: about 0.6
    /// (more of it is under water, because the edges of continents are flooded).
    pub ocean: f64,
    /// How many hot spots.
    pub hot_spots: usize,
}

/// What two plates do where they meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meeting {
    /// Far from any boundary.
    None,
    /// Both carry continent: a wide mountain land.
    Collision,
    /// This side dives under the other.
    Diving,
    /// The other side dives under this one: mountains or islands, volcanoes.
    Overriding,
    /// Parting: a ridge in the sea, a rift on land.
    Parting,
    /// Sliding past.
    Sliding,
}

pub struct Plate {
    /// Its middle, as a direction from the planet's centre.
    pub middle: DVec3,
    /// It turns about this axis; the length is the turning in radians per year.
    pub turning: DVec3,
    /// How much larger or smaller than its neighbours it is.
    weight: f64,
    /// Whether it leans towards carrying continent, from -1 to 1.
    lean: f64,
}

/// What the plates say about one place.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub plate: usize,
    /// The plate across the nearest boundary.
    pub other: usize,
    /// Metres to that boundary.
    pub to_boundary: f64,
    pub meeting: Meeting,
    /// How fast the two close in on each other here, in metres per year;
    /// below zero, they part.
    pub closing: f64,
    /// From 0, ocean floor, to 1, continent.
    pub continent: f64,
    /// From 0 to 1: how much this is an old, stable middle of a continent.
    pub core: f64,
    /// Height that the plates alone give, in metres from the sea's level.
    pub height: f64,
    /// From 0 to 1: how volcanic the place is.
    pub volcanic: f64,
    /// Metres per year: how the ground here moves, along the surface.
    pub motion: DVec3,
}

pub struct HotSpot {
    /// Fixed deep below; plates slide over it.
    pub at: DVec3,
    pub strength: f64,
}

pub struct Plates {
    pub settings: Settings,
    pub plates: Vec<Plate>,
    pub hot_spots: Vec<HotSpot>,
    seed: u64,
    /// Above this, the crust noise counts as continent.
    shore: f64,
}

fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A direction spread evenly over the sphere, from two numbers between 0 and 1.
fn on_sphere(a: f64, b: f64) -> DVec3 {
    let y = 2.0 * a - 1.0;
    let r = (1.0 - y * y).max(0.0).sqrt();
    DVec3::new(r * (2.0 * PI * b).cos(), y, r * (2.0 * PI * b).sin())
}

/// A bump that is 1 at `at`, and falls to nothing `width` to either side.
fn bump(x: f64, at: f64, width: f64) -> f64 {
    let t = ((x - at) / width).abs().min(1.0);
    let s = 1.0 - t * t;
    s * s
}

impl Plates {
    pub fn new(settings: Settings) -> Self {
        let seed = derive(settings.seed, Subsystem::Plates, 0);
        let plates = (0..settings.count as u64)
            .map(|i| {
                let h = mix(seed ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15));
                // A few centimetres a year: between 1 and 9 over the planet's radius.
                let speed = (0.01 + 0.08 * unit(mix(h ^ 5))) / settings.radius;
                Plate {
                    middle: on_sphere(unit(mix(h ^ 1)), unit(mix(h ^ 2))),
                    turning: on_sphere(unit(mix(h ^ 3)), unit(mix(h ^ 4))) * speed,
                    weight: 0.25 * unit(mix(h ^ 6)),
                    lean: 2.0 * unit(mix(h ^ 7)) - 1.0,
                }
            })
            .collect();
        let hot_spots = (0..settings.hot_spots as u64)
            .map(|i| {
                let h = mix(seed ^ 0xabcd ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15));
                HotSpot {
                    at: on_sphere(unit(mix(h ^ 1)), unit(mix(h ^ 2))),
                    strength: 0.5 + 0.5 * unit(mix(h ^ 3)),
                }
            })
            .collect();
        let mut world = Self {
            settings,
            plates,
            hot_spots,
            seed,
            shore: 0.0,
        };
        // Find the level of the crust noise that leaves the wanted share of ocean.
        let mut samples: Vec<f64> = (0..20_000u64)
            .map(|i| {
                let h = mix(seed ^ 0x51ed ^ i);
                let p = on_sphere(unit(h), unit(mix(h)));
                world.crust(p, world.nearest(p).0)
            })
            .collect();
        samples.sort_by(f64::total_cmp);
        let cut = (settings.ocean.clamp(0.0, 1.0) * (samples.len() - 1) as f64) as usize;
        world.shore = samples[cut];
        world
    }

    /// The two plates nearest to a place, and how much nearer the first is,
    /// as an angle. Their edges are ragged: the place is nudged by noise first.
    fn nearest(&self, p: DVec3) -> (usize, usize, f64) {
        let warp = |scale: f64, salt: u64| {
            DVec3::new(
                gradient(p * scale, self.seed ^ salt).value,
                gradient(p * scale + 31.7, self.seed ^ salt).value,
                gradient(p * scale + 71.3, self.seed ^ salt).value,
            )
        };
        let q = (p + warp(2.2, 1) * 0.16 + warp(9.0, 2) * 0.035).normalize();
        let (mut first, mut second) = ((0, f64::MAX), (0, f64::MAX));
        for (i, plate) in self.plates.iter().enumerate() {
            let away = plate.middle.angle_between(q) - plate.weight;
            if away < first.1 {
                second = first;
                first = (i, away);
            } else if away < second.1 {
                second = (i, away);
            }
        }
        (first.0, second.0, second.1 - first.1)
    }

    /// The crust noise: high where the crust is continent. It leans with the
    /// plate, so that some plates are mostly ocean and some mostly land.
    fn crust(&self, p: DVec3, plate: usize) -> f64 {
        let broad = gradient(p * 1.6, self.seed ^ 11).value;
        let detail = gradient(p * 4.5, self.seed ^ 12).value * 0.45
            + gradient(p * 11.0, self.seed ^ 13).value * 0.18;
        broad + detail + 0.35 * self.plates[plate].lean
    }

    /// How the ground of a plate moves at a place, in metres per year.
    pub fn motion(&self, plate: usize, p: DVec3) -> DVec3 {
        self.plates[plate].turning.cross(p) * self.settings.radius
    }

    /// From 0 to 1: how much a place is continent, on a given plate.
    fn continent(&self, p: DVec3, plate: usize) -> f64 {
        smooth(-0.07, 0.07, self.crust(p, plate) - self.shore)
    }

    pub fn at(&self, p: DVec3) -> Place {
        let r = self.settings.radius;
        let (plate, other, margin) = self.nearest(p);
        // Half the difference in nearness is the way to the boundary.
        let to_boundary = 0.5 * margin * r;
        let km = to_boundary / 1000.0;
        let continent = self.continent(p, plate);

        // How the two plates move against each other, across their boundary.
        let across = (self.plates[other].middle - self.plates[plate].middle).normalize_or_zero();
        let across = (across - p * across.dot(p)).normalize_or_zero();
        let relative = self.motion(plate, p) - self.motion(other, p);
        let closing = relative.dot(across);
        let sliding = (relative - across * closing).length();

        // What the other side is made of, judged a little way across.
        let over_there = (p + across * (2.0 * margin + 0.02)).normalize();
        let other_continent = self.continent(over_there, other);
        let land = continent > 0.5;
        let other_land = other_continent > 0.5;

        let near = km < 900.0;
        let meeting = if !near {
            Meeting::None
        } else if closing.abs() < 0.008 && sliding > closing.abs() {
            Meeting::Sliding
        } else if closing < 0.0 {
            Meeting::Parting
        } else if land && other_land {
            Meeting::Collision
        } else if land != other_land {
            // Ocean floor is the heavier: it dives.
            if land {
                Meeting::Overriding
            } else {
                Meeting::Diving
            }
        } else if plate < other {
            // Two ocean floors: one of them must give. By rule, the plate
            // with the higher number.
            Meeting::Overriding
        } else {
            Meeting::Diving
        };

        // Height. Continents float high, ocean floor lies deep.
        let pace = (closing.abs() / 0.05).clamp(0.2, 1.6);
        // The edge of a continent: shelf, then slope.
        let mut height = -4300.0 + (4300.0 + 350.0) * smooth(0.0, 1.0, continent);
        let mut volcanic: f64 = 0.0;
        match meeting {
            Meeting::Collision => {
                height += 4200.0 * pace * bump(km, 0.0, 700.0);
            }
            Meeting::Overriding => {
                if land {
                    // A mountain belt with volcanoes, some way in from the coast.
                    height += 3600.0 * pace * bump(km, 280.0, 320.0);
                } else {
                    // A chain of volcanic islands.
                    height += 4600.0 * pace.min(1.1) * bump(km, 200.0, 110.0);
                }
                volcanic = bump(km, 240.0, 150.0);
            }
            Meeting::Diving => {
                height -= 4200.0 * bump(km, 0.0, 110.0);
            }
            Meeting::Parting => {
                if land {
                    // A rift: a sunken floor between raised shoulders.
                    height += 1500.0 * bump(km, 110.0, 130.0) - 1300.0 * bump(km, 0.0, 55.0);
                    volcanic = 0.6 * bump(km, 0.0, 120.0);
                } else {
                    volcanic = 0.4 * bump(km, 0.0, 40.0);
                }
            }
            Meeting::Sliding | Meeting::None => {}
        }
        if !land && closing < 0.0 && matches!(meeting, Meeting::Parting | Meeting::None) {
            // Ocean floor sinks as it ages on its way from the ridge: by the
            // square root of its age, down to the deep plain.
            let age_my = to_boundary / (0.5 * closing.abs()).max(0.005) / 1.0e6;
            let ridge = -2600.0 - 350.0 * age_my.min(90.0).sqrt();
            height = height.min(ridge.max(-5800.0)).max(ridge.min(height));
            height = height * (1.0 - continent) + (height.max(-200.0)) * continent;
        }

        // Hot spots: a volcano above each, and a fading trail where the plate
        // has carried older ones away.
        let drift = self.motion(plate, p);
        for spot in &self.hot_spots {
            let away = spot.at.angle_between(p) * r;
            if away > 2.5e6 {
                continue;
            }
            let to_spot = spot.at - p * spot.at.dot(p);
            let along = drift.normalize_or_zero();
            // How far downstream of the spot this place lies, and how far off the trail.
            let down = -to_spot.dot(along) * r;
            let off = (to_spot * r + along * down).length();
            let trail = if down >= 0.0 {
                (1.0 - down / 2.2e6).max(0.0) * bump(off / 1000.0, 0.0, 70.0)
            } else {
                0.0
            };
            let top = bump(away / 1000.0, 0.0, 90.0);
            // Islands in a row, not a wall: the spot breaks through now and then.
            let beads = 0.5 + 0.5 * (down / 9.0e4 * PI).cos();
            let rise = spot.strength * top.max(trail * beads * 0.8);
            height += 5200.0 * rise * (1.0 - 0.6 * continent);
            volcanic = volcanic.max(spot.strength * top);
        }

        // Old stable middles: continent, far from every boundary.
        let core = smooth(0.6, 1.0, continent) * smooth(900.0, 1800.0, km);

        Place {
            plate,
            other,
            to_boundary,
            meeting,
            closing,
            continent,
            core,
            height,
            volcanic: volcanic.clamp(0.0, 1.0),
            motion: drift,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn earth() -> Plates {
        Plates::new(Settings {
            seed: 1,
            radius: 6_371_000.0,
            count: 12,
            ocean: 0.6,
            hot_spots: 8,
        })
    }

    fn places(count: u64) -> impl Iterator<Item = DVec3> {
        (0..count).map(|i| {
            let h = mix(0x7777 ^ i);
            on_sphere(unit(h), unit(mix(h)))
        })
    }

    #[test]
    fn the_shell_is_whole_and_the_land_share_is_as_set() {
        let w = earth();
        let mut area = vec![0usize; w.plates.len()];
        let mut land = 0;
        let total = 30_000;
        for p in places(total) {
            let here = w.at(p);
            assert!(here.plate < w.plates.len() && here.other != here.plate);
            assert!(here.to_boundary >= 0.0);
            area[here.plate] += 1;
            if here.continent > 0.5 {
                land += 1;
            }
        }
        // Every plate has ground of its own.
        assert!(area.iter().all(|a| *a > 0), "{area:?}");
        let share = land as f64 / total as f64;
        println!("continent: {:.1}% of the surface", share * 100.0);
        assert!((share - 0.4).abs() < 0.03, "{share}");
    }

    #[test]
    fn plates_move_at_centimetres_a_year() {
        let w = earth();
        for p in places(2000) {
            let here = w.at(p);
            let speed = here.motion.length();
            assert!(speed < 0.10, "{speed}");
            // Along the surface.
            assert!(here.motion.dot(p).abs() < 1e-9);
        }
    }

    #[test]
    fn relief_follows_from_meetings() {
        let w = earth();
        let (mut deepest_trench, mut deepest_plain) = (0.0_f64, 0.0_f64);
        let mut seen = std::collections::HashSet::new();
        let mut volcanoes = 0;
        for p in places(60_000) {
            let here = w.at(p);
            seen.insert(here.meeting as u8);
            if here.meeting == Meeting::Diving {
                deepest_trench = deepest_trench.min(here.height);
            }
            if here.meeting == Meeting::None {
                deepest_plain = deepest_plain.min(here.height);
                // Nothing high grows far from a boundary, except over a hot spot.
                if here.volcanic == 0.0 {
                    assert!(here.height < 1500.0, "{here:?}");
                }
            }
            if here.volcanic > 0.5 {
                volcanoes += 1;
            }
            assert!(here.height > -9500.0 && here.height < 9500.0, "{here:?}");
        }
        println!("deepest trench {deepest_trench:.0} m, deepest plain {deepest_plain:.0} m");
        assert!(deepest_trench < deepest_plain - 1500.0);
        // Every kind of meeting occurs on a world of a dozen plates.
        assert_eq!(seen.len(), 6, "{seen:?}");
        assert!(volcanoes > 100);
    }

    #[test]
    fn the_same_seed_gives_the_same_world() {
        let (a, b) = (earth(), earth());
        for p in places(500) {
            let (x, y) = (a.at(p), b.at(p));
            assert_eq!(x.plate, y.plate);
            assert_eq!(x.height, y.height);
        }
    }

    #[test]
    fn a_hot_spot_leaves_its_trail_downstream() {
        let w = earth();
        let r = w.settings.radius;
        let mut checked = 0;
        for spot in &w.hot_spots {
            let here = w.at(spot.at);
            let along = here.motion.normalize_or_zero();
            if along == DVec3::ZERO || here.continent > 0.2 || here.meeting != Meeting::None {
                continue;
            }
            // Older volcanoes lie where the plate is going, not where it came from.
            // At a bead of the chain, four bead-lengths out.
            let step = 3.6e5 / r;
            let down = w.at((spot.at + along * step).normalize());
            let up = w.at((spot.at - along * step).normalize());
            if down.plate == here.plate && up.plate == here.plate && down.meeting == up.meeting {
                assert!(down.height > up.height, "{} {}", down.height, up.height);
                checked += 1;
            }
        }
        assert!(checked >= 1);
    }
}
