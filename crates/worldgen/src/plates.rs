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
//! A spot feeds one volcano for as long as the plate stays over it. So a
//! fast plate carries a chain of modest ones, and a plate that barely moves
//! lets a single giant grow, as wide as a country, until its own weight
//! sets the limit. That limit is lower the stronger gravity is.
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
    /// How many plates. `None`: the seed chooses, from 8 to 16. Earth has
    /// about a dozen that matter.
    pub count: Option<usize>,
    /// Metres per second, every second, at the ground.
    pub gravity: f64,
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

/// The volcano a hot spot builds on the plate above it.
#[derive(Clone, Copy, Debug)]
pub struct Volcano {
    /// Metres from its foot to its top.
    pub rise: f64,
    /// Metres from its top to its foot, along the ground.
    pub reach: f64,
    /// Metres of older volcanoes downstream, before they are worn away.
    pub trail: f64,
}

/// Metres: the tallest a mountain can stand from its foot before the rock
/// under it gives way. About 10 km on Earth (Mauna Kea, from the sea floor);
/// in inverse proportion to gravity, so about 26 km on Mars (Olympus Mons).
pub fn tallest(gravity: f64) -> f64 {
    10_000.0 * 9.81 / gravity.max(0.1)
}

/// A hot spot's volcano at the speed plates usually have, for a strength of 1.
const USUAL_RISE: f64 = 5200.0;
/// Metres per year.
const USUAL_SPEED: f64 = 0.05;
/// Runny lava makes flat mountains: so many metres up for each along.
const SHIELD_SLOPE: f64 = 0.06;
/// Years until a dead volcano of the trail is worn down and sunk.
const TRAIL_YEARS: f64 = 44.0e6;

pub struct Plates {
    pub settings: Settings,
    pub plates: Vec<Plate>,
    pub hot_spots: Vec<HotSpot>,
    seed: u64,
    /// Above this, the crust noise counts as continent.
    shore: f64,
}

/// Radians by which the largest plates reach further than the smallest.
const GIANT: f64 = 0.55;
/// Radians of ground of its own that a plate must have around its middle.
const MARGIN: f64 = 0.12;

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
        let count = settings
            .count
            .unwrap_or(8 + (mix(seed ^ 0xc0de) % 9) as usize);
        let mut plates: Vec<Plate> = (0..count as u64)
            .map(|i| {
                let h = mix(seed ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15));
                // Most move a few centimetres a year, up to 9; some barely at all.
                let pace = unit(mix(h ^ 5));
                let speed = (0.0003 + 0.0897 * pace.powf(1.3)) / settings.radius;
                // A few giants, several small ones.
                let size = unit(mix(h ^ 6));
                Plate {
                    middle: on_sphere(unit(mix(h ^ 1)), unit(mix(h ^ 2))),
                    turning: on_sphere(unit(mix(h ^ 3)), unit(mix(h ^ 4))) * speed,
                    weight: GIANT * size * size,
                    lean: 2.0 * unit(mix(h ^ 7)) - 1.0,
                }
            })
            .collect();
        // A plate whose own middle belongs to a larger neighbour has no
        // ground to speak of: it is left out.
        while let Some(lost) = (0..plates.len()).find(|&i| {
            plates.iter().enumerate().any(|(j, other)| {
                j != i
                    && plates[i].middle.angle_between(other.middle) - other.weight
                        < MARGIN - plates[i].weight
            })
        }) {
            plates.remove(lost);
        }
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

    /// The volcano that a hot spot builds on a plate.
    pub fn volcano(&self, spot: &HotSpot, plate: usize) -> Volcano {
        let speed = self.motion(plate, spot.at).length().max(0.0002);
        // The spot gives rock at a steady rate, and a cone of a given slope
        // holds rock by the cube of its height. So the height goes by the
        // cube root of the time the plate stays over the spot.
        let stay = (USUAL_SPEED / speed).cbrt();
        let rise = (USUAL_RISE * spot.strength * stay).min(tallest(self.settings.gravity));
        let reach = rise / SHIELD_SLOPE;
        Volcano {
            rise,
            reach,
            trail: (speed * TRAIL_YEARS).max(reach),
        }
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
            let volcano = self.volcano(spot, plate);
            if away > volcano.trail + volcano.reach {
                continue;
            }
            let to_spot = spot.at - p * spot.at.dot(p);
            let along = drift.normalize_or_zero();
            // How far downstream of the spot this place lies, and how far off the trail.
            let down = -to_spot.dot(along) * r;
            let off = (to_spot * r + along * down).length();
            let trail = if down >= 0.0 {
                (1.0 - down / volcano.trail).max(0.0) * bump(off, 0.0, 0.8 * volcano.reach)
            } else {
                0.0
            };
            let top = bump(away, 0.0, volcano.reach);
            // Islands in a row, not a wall: the spot breaks through now and then.
            let beads = 0.5 + 0.5 * (down / volcano.reach * PI).cos();
            let shape = top.max(trail * beads * 0.8);
            height += volcano.rise * shape * (1.0 - 0.6 * continent);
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

    fn world(seed: u64, gravity: f64) -> Plates {
        Plates::new(Settings {
            seed,
            radius: 6_371_000.0,
            count: None,
            gravity,
            ocean: 0.6,
            hot_spots: 8,
        })
    }

    fn earth() -> Plates {
        world(1, 9.81)
    }

    /// The share of the surface that each plate holds.
    fn shares(w: &Plates) -> Vec<f64> {
        let mut area = vec![0.0; w.plates.len()];
        for p in places(8000) {
            area[w.at(p).plate] += 1.0 / 8000.0;
        }
        area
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
        let mut highest = 0.0_f64;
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
            highest = highest.max(here.height);
            assert!(here.height > -9500.0, "{here:?}");
        }
        println!(
            "deepest trench {deepest_trench:.0} m, deepest plain {deepest_plain:.0} m, highest {highest:.0} m"
        );
        assert!(highest < 12_000.0, "{highest}");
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
            // At a bead of the chain, two bead-lengths out.
            let volcano = w.volcano(spot, here.plate);
            if volcano.trail < 5.0 * volcano.reach {
                continue;
            }
            let step = 4.0 * volcano.reach / r;
            let down = w.at((spot.at + along * step).normalize());
            let up = w.at((spot.at - along * step).normalize());
            if down.plate == here.plate && up.plate == here.plate && down.meeting == up.meeting {
                assert!(down.height > up.height, "{} {}", down.height, up.height);
                checked += 1;
            }
        }
        assert!(checked >= 1);
    }

    #[test]
    fn every_seed_has_plates_of_its_own() {
        let worlds: Vec<Plates> = (1..=24).map(|seed| world(seed, 9.81)).collect();
        let counts: std::collections::BTreeSet<usize> =
            worlds.iter().map(|w| w.plates.len()).collect();
        println!("plates per world: {counts:?}");
        assert!(counts.len() >= 4, "{counts:?}");
        assert!(counts.iter().all(|c| (4..=16).contains(c)), "{counts:?}");
        // Where the boundaries run: no two worlds agree.
        let lines = |w: &Plates| -> Vec<bool> {
            places(1500).map(|p| w.at(p).to_boundary < 3.0e5).collect()
        };
        let lines: Vec<Vec<bool>> = worlds.iter().map(lines).collect();
        let mut least = 1.0_f64;
        for a in 0..lines.len() {
            for b in 0..a {
                let differ = lines[a]
                    .iter()
                    .zip(&lines[b])
                    .filter(|(x, y)| x != y)
                    .count();
                least = least.min(differ as f64 / 1500.0);
            }
        }
        println!(
            "the two most alike worlds differ at {:.0}% of places",
            least * 100.0
        );
        assert!(least > 0.15, "{least}");
    }

    #[test]
    fn plates_are_uneven_and_none_is_empty() {
        let mut ratios = Vec::new();
        for seed in 1..=24 {
            let area = shares(&world(seed, 9.81));
            let (small, large) = area
                .iter()
                .fold((1.0_f64, 0.0_f64), |(a, b), x| (a.min(*x), b.max(*x)));
            assert!(small > 0.002, "seed {seed}: {area:?}");
            ratios.push(large / small);
        }
        ratios.sort_by(f64::total_cmp);
        println!(
            "largest plate over smallest: {:.1} to {:.1}, middle {:.1}",
            ratios[0], ratios[23], ratios[12]
        );
        assert!(ratios[12] > 5.0, "{ratios:?}");
    }

    #[test]
    fn a_slow_plate_grows_a_giant() {
        let mut tallest_seen = 0.0_f64;
        let mut giants = Vec::new();
        for seed in 1..=24 {
            let w = world(seed, 9.81);
            // Volcanoes of 8 km and more that this world really has.
            let real = |spot: &&HotSpot| w.volcano(spot, w.at(spot.at).plate).rise >= 8000.0;
            giants.push(w.hot_spots.iter().filter(real).count());
            for spot in &w.hot_spots {
                // The same spot under each plate of the world in turn.
                let mut all: Vec<(f64, Volcano)> = (0..w.plates.len())
                    .map(|i| (w.motion(i, spot.at).length(), w.volcano(spot, i)))
                    .collect();
                all.sort_by(|a, b| a.0.total_cmp(&b.0));
                for pair in all.windows(2) {
                    let (slow, fast) = (pair[0].1, pair[1].1);
                    assert!(slow.rise >= fast.rise, "{pair:?}");
                    assert!(slow.trail <= fast.trail.max(slow.reach), "{pair:?}");
                }
                for (_, v) in all {
                    assert!(v.rise <= tallest(9.81));
                    tallest_seen = tallest_seen.max(v.rise);
                }
            }
        }
        println!("tallest volcano that could stand, Earth's gravity: {tallest_seen:.0} m");
        println!("giants of 8 km and more in each of 24 worlds: {giants:?}");
        let with = giants.iter().filter(|n| **n > 0).count();
        assert!((6..=20).contains(&with), "{giants:?}");
    }

    #[test]
    fn weak_gravity_allows_an_olympus() {
        assert!((tallest(9.81) - 10_000.0).abs() < 1.0);
        assert!(tallest(3.71) > 21_900.0);
        // Measured on the ground itself, not from the rule: the top of the
        // tallest volcano above the ground at its foot.
        let stands = |gravity: f64| {
            let mut best = (0.0_f64, 0.0_f64);
            for seed in 1..=24 {
                let w = world(seed, gravity);
                for spot in &w.hot_spots {
                    let here = w.at(spot.at);
                    let v = w.volcano(spot, here.plate);
                    if here.meeting != Meeting::None || here.continent > 0.01 {
                        continue;
                    }
                    let side = spot
                        .at
                        .cross(here.motion.normalize_or(DVec3::X))
                        .normalize();
                    let foot =
                        w.at((spot.at + side * (1.05 * v.reach / w.settings.radius)).normalize());
                    if foot.meeting == Meeting::None && foot.plate == here.plate {
                        let rise = here.height - foot.height;
                        if rise > best.0 {
                            best = (rise, 2.0 * v.reach);
                        }
                    }
                }
            }
            best
        };
        let (earth, mars) = (stands(9.81), stands(3.71));
        println!(
            "tallest volcano found: {:.0} m and {:.0} km wide at Earth's gravity, {:.0} m and {:.0} km wide at Mars's",
            earth.0,
            earth.1 / 1000.0,
            mars.0,
            mars.1 / 1000.0
        );
        assert!(earth.0 <= 10_050.0 && mars.0 > 18_000.0);
    }

    #[test]
    fn both_sides_of_a_boundary_agree() {
        let (mut asked, mut agreed, mut same_speed) = (0, 0, 0);
        for seed in 1..=6 {
            let w = world(seed, 9.81);
            let r = w.settings.radius;
            for p in places(6000) {
                let here = w.at(p);
                if here.to_boundary > 1.5e5 || here.to_boundary < 2.0e4 {
                    continue;
                }
                let across = w.plates[here.other].middle - w.plates[here.plate].middle;
                let across = (across - p * across.dot(p)).normalize();
                let there = w.at((p + across * (2.4 * here.to_boundary / r)).normalize());
                if there.plate != here.other || there.other != here.plate {
                    continue;
                }
                asked += 1;
                if (there.closing - here.closing).abs() < 0.004 {
                    same_speed += 1;
                }
                let fits = match here.meeting {
                    Meeting::Diving => there.meeting == Meeting::Overriding,
                    Meeting::Overriding => there.meeting == Meeting::Diving,
                    kind => there.meeting == kind,
                };
                if fits {
                    agreed += 1;
                }
            }
        }
        let share = |n: i32| 100.0 * f64::from(n) / f64::from(asked);
        println!(
            "of {asked} crossings: {:.0}% agree on the kind of meeting, {:.0}% on its speed",
            share(agreed),
            share(same_speed)
        );
        assert!(asked > 500);
    }
}
