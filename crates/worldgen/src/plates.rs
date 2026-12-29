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
//! Every function here whose result could differ between computers comes
//! from `libm`, as everywhere in the generator.
//!
//! This is the world as it is today. Nothing here is stepped through time
//! yet; that is the next part, and it starts from these plates.

use crate::cube::unit as cube_unit;
use crate::field::Field;
use crate::rifts;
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
    /// How light the crust is: above zero it floats as continent, below it
    /// lies as ocean floor. It does not jump where plates meet.
    pub crust: f64,
    /// From 0, ocean floor, to 1, continent.
    pub continent: f64,
    /// From 0 to 1: how much this is an old, stable middle of a continent.
    pub core: f64,
    /// Height that the plates alone give, in metres from the sea's level.
    pub height: f64,
    /// The part of that height which the meetings and hot spots add to the
    /// plain rise from ocean floor to continent.
    pub relief: f64,
    /// From 0 to 1: how much mountains are being built here.
    pub belt: f64,
    /// From 0 to 1: how volcanic the place is.
    pub volcanic: f64,
    /// Metres per year: how the ground here moves, along the surface.
    pub motion: DVec3,
}

/// How many of a world's hot spots are of the strong kind that rises from
/// the greatest depth. The Earth is held to have seven to ten such, among
/// forty to fifty in all.
const DEEP: u64 = 8;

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
    crate::gravity::Pull(gravity).tallest()
}

/// A hot spot's volcano at the speed plates usually have, for a strength of 1.
const USUAL_RISE: f64 = 5200.0;
/// Metres per year.
const USUAL_SPEED: f64 = 0.05;
/// Metres that a trench lies below the floor around it.
const TRENCH: f64 = 4200.0;
/// Runny lava makes flat mountains: so many metres up for each along.
const SHIELD_SLOPE: f64 = 0.06;
/// Years until a dead volcano of the trail is worn down and sunk.
const TRAIL_YEARS: f64 = 44.0e6;

pub struct Plates {
    pub settings: Settings,
    pub plates: Vec<Plate>,
    pub hot_spots: Vec<HotSpot>,
    /// The pieces that continents were welded together from.
    terranes: Vec<Terrane>,
    seed: u64,
    /// Above this, the crust noise counts as continent.
    shore: f64,
}

/// One of the pieces that a continent was welded together from, long
/// before today's plates. Old pieces are worn low and level; younger ones
/// stand higher; along the seams lie the stumps of the ranges that rose
/// when they were joined.
struct Terrane {
    middle: DVec3,
    /// From 0, joined not long ago, to 1, among the oldest ground there is.
    age: f64,
}

/// How many pieces the whole sphere is shared out among. Most lie under the
/// sea, where they do not show.
const TERRANES: u64 = 84;
/// Metres that the youngest pieces stand over the oldest, well inland.
const STEP: f64 = 900.0;
/// Metres that the oldest ground stands over the coastal plain.
const OLD_GROUND: f64 = 170.0;
/// Of the seams, how many in one are rifts that gave up, not ranges.
const GAVE_UP: f64 = 0.18;
/// Kilometres from a place where a third plate or piece comes as near as the
/// second within which what the second does fades out.
const CORNER: f64 = 90.0;
/// Metres that the stump of the youngest range still stands.
const STUMP: f64 = 1300.0;
/// Metres that the land bulges over a hot spot beneath a continent, and
/// the metres from its middle at which the bulge has gone.
const SWELL: (f64, f64) = (900.0, 900_000.0);

/// Radians by which the largest plates reach further than the smallest.
const GIANT: f64 = 0.55;
/// Radians from a boundary within which two plates even out their lean.
const LEAN_REACH: f64 = 0.07;
/// Half the width of the passage from ocean floor to continent, as crust.
pub const COAST: f64 = 0.07;
/// Radians into a plate from its boundary where its crust is judged.
const JUDGED: f64 = 0.03;
/// Radians of ground of its own that a plate must have around its middle.
const MARGIN: f64 = 0.12;

/// The nearest of the plates, or of the pieces of old continent.
struct Near {
    first: usize,
    second: usize,
    /// Radians by which the first is nearer than the second.
    margin: f64,
    /// Radians by which the second is nearer than the third.
    corner: f64,
}

impl Near {
    fn of(all: impl Iterator<Item = f64>) -> Self {
        let (mut first, mut second, mut third) = ((0, f64::MAX), (0, f64::MAX), f64::MAX);
        for (i, away) in all.enumerate() {
            if away < first.1 {
                third = second.1;
                second = first;
                first = (i, away);
            } else if away < second.1 {
                third = second.1;
                second = (i, away);
            } else if away < third {
                third = away;
            }
        }
        Self {
            first: first.0,
            second: second.0,
            margin: second.1 - first.1,
            corner: third - second.1,
        }
    }

    /// A number between 0 and 1 of the pair's own, the same from both sides.
    fn lot(&self, seed: u64, salt: u64) -> f64 {
        let pair = (self.first.min(self.second) * 256 + self.first.max(self.second)) as u64;
        unit(mix(seed ^ salt ^ pair.wrapping_mul(0x9e37_79b9_7f4a_7c15)))
    }

    /// From 0, where the third is as near as the second, to 1.
    fn clear(&self, radius: f64) -> f64 {
        smooth(0.0, CORNER, 0.5 * self.corner * radius / 1000.0)
    }
}

fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

pub(crate) fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The angle between two directions of length 1, the same on every computer.
fn angle(a: DVec3, b: DVec3) -> f64 {
    libm::acos(a.dot(b).clamp(-1.0, 1.0))
}

/// A direction spread evenly over the sphere, from two numbers between 0 and 1.
fn on_sphere(a: f64, b: f64) -> DVec3 {
    let y = 2.0 * a - 1.0;
    let r = (1.0 - y * y).max(0.0).sqrt();
    DVec3::new(r * libm::cos(2.0 * PI * b), y, r * libm::sin(2.0 * PI * b))
}

/// A bump that is 1 at `at`, and falls to nothing `width` to either side.
pub(crate) fn bump(x: f64, at: f64, width: f64) -> f64 {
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
                let speed = (0.0003 + 0.0897 * libm::pow(pace, 1.3)) / settings.radius;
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
                    && angle(plates[i].middle, other.middle) - other.weight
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
                    // The first few rise from the greatest depth; the rest
                    // are lesser ones, as most of the Earth's are.
                    strength: if i < DEEP {
                        0.5 + 0.5 * unit(mix(h ^ 3))
                    } else {
                        0.2 + 0.3 * unit(mix(h ^ 3))
                    },
                }
            })
            .collect();
        let terranes = (0..TERRANES)
            .map(|i| {
                let h = mix(seed ^ 0x7e44 ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15));
                Terrane {
                    middle: on_sphere(unit(mix(h ^ 1)), unit(mix(h ^ 2))),
                    age: unit(mix(h ^ 3)),
                }
            })
            .collect();
        let mut world = Self {
            settings,
            plates,
            hot_spots,
            terranes,
            seed,
            shore: 0.0,
        };
        // Find the level of the crust noise that leaves the wanted share of ocean.
        let mut samples: Vec<f64> = (0..20_000u64)
            .map(|i| {
                let h = mix(seed ^ 0x51ed ^ i);
                let p = on_sphere(unit(h), unit(mix(h)));
                let (plate, other, margin) = world.nearest(p);
                world.crust(p, world.lean(plate, other, 0.5 * margin))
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
        let near = self.near(p);
        (near.first, near.second, near.margin)
    }

    fn near(&self, p: DVec3) -> Near {
        let warp = |scale: f64, salt: u64| {
            DVec3::new(
                crate::noise::value(p * scale, self.seed ^ salt),
                crate::noise::value(p * scale + 31.7, self.seed ^ salt),
                crate::noise::value(p * scale + 71.3, self.seed ^ salt),
            )
        };
        let q = cube_unit(p + warp(2.2, 1) * 0.16 + warp(9.0, 2) * 0.035);
        let away = |plate: &Plate| angle(plate.middle, q) - plate.weight;
        Near::of(self.plates.iter().map(away))
    }

    /// The two pieces of old continent nearest to a place, and how much
    /// nearer the first is, as an angle. Their seams wander.
    fn pieces(&self, p: DVec3) -> Near {
        let warp = |scale: f64, salt: u64| {
            DVec3::new(
                crate::noise::value(p * scale, self.seed ^ salt),
                crate::noise::value(p * scale + 31.7, self.seed ^ salt),
                crate::noise::value(p * scale + 71.3, self.seed ^ salt),
            )
        };
        let q = cube_unit(p + warp(3.5, 31) * 0.10 + warp(12.0, 32) * 0.03);
        Near::of(self.terranes.iter().map(|piece| angle(piece.middle, q)))
    }

    /// The crust noise: high where the crust is continent. It leans with the
    /// plate, so that some plates are mostly ocean and some mostly land.
    fn crust(&self, p: DVec3, lean: f64) -> f64 {
        let broad = crate::noise::value(p * 1.6, self.seed ^ 11);
        let detail = crate::noise::value(p * 4.5, self.seed ^ 12) * 0.45
            + crate::noise::value(p * 11.0, self.seed ^ 13) * 0.18;
        broad + detail + 0.35 * lean
    }

    /// How much a plate leans towards continent at a place `away` radians
    /// from its boundary with another. At the boundary the two agree, so the
    /// crust does not jump there.
    fn lean(&self, plate: usize, other: usize, away: f64) -> f64 {
        let (own, theirs) = (self.plates[plate].lean, self.plates[other].lean);
        let middle = 0.5 * (own + theirs);
        middle + (own - middle) * smooth(0.0, LEAN_REACH, away)
    }

    /// The level that the crust alone gives, before plates meet: deep ocean
    /// floor, a steep rise, a shallow shelf under the sea, the shore, then
    /// lowlands that rise gently inland. One rule for the plates and for the
    /// terrain, which adds finer coasts to the crust first.
    pub fn plain(crust: Field) -> Field {
        crust.smoothstep(-COAST, COAST).smoothstep(0.0, 1.0) * 4150.0
            + -4300.0
            + crust.at_least(-0.5).at_most(1.0) * 1000.0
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
        let stay = libm::cbrt(USUAL_SPEED / speed);
        let rise = (USUAL_RISE * spot.strength * stay).min(tallest(self.settings.gravity));
        let reach = (rise / SHIELD_SLOPE).max(70_000.0);
        Volcano {
            rise,
            reach,
            trail: (speed * TRAIL_YEARS).max(reach),
        }
    }

    /// From 0 to 1: how much a place is continent, on a given plate.
    /// From 0 to 1: how much crust of a given lightness is continent.
    pub fn continent_of(crust: f64) -> f64 {
        smooth(-COAST, COAST, crust)
    }

    pub fn at(&self, p: DVec3) -> Place {
        let r = self.settings.radius;
        let near = self.near(p);
        let (plate, other, margin) = (near.first, near.second, near.margin);
        // Half the difference in nearness is the way to the boundary.
        let to_boundary = 0.5 * margin * r;
        let km = to_boundary / 1000.0;
        let crust = self.crust(p, self.lean(plate, other, 0.5 * margin)) - self.shore;
        let continent = Self::continent_of(crust);

        // How the two plates move against each other, across their boundary.
        let across = (self.plates[other].middle - self.plates[plate].middle).normalize_or_zero();
        let across = (across - p * across.dot(p)).normalize_or_zero();
        let relative = self.motion(plate, p) - self.motion(other, p);
        let closing = relative.dot(across);
        let sliding = (relative - across * closing).length();

        // What each side is made of, judged at the same two places from
        // either side: a little way into each plate from the boundary.
        let judged = |plate: usize, other: usize, step: f64| {
            let there = cube_unit(p + across * (0.5 * margin + step));
            self.crust(there, self.lean(plate, other, JUDGED)) - self.shore
        };
        let (own_crust, other_crust) =
            (judged(plate, other, -JUDGED), judged(other, plate, JUDGED));
        let (land, other_land) = (own_crust > 0.0, other_crust > 0.0);

        let meeting = if km >= 900.0 {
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
        let plain = Self::plain(Field::constant(crust)).value;
        let mut height = plain;
        let mut volcanic: f64 = 0.0;
        let mut belt: f64 = 0.0;
        // The faster two plates close, the more is built.
        let vigour = 0.4 + 0.6 * pace / 1.6;
        match meeting {
            Meeting::Collision => {
                // A high land, on which the mountains themselves stand.
                // The harder they push, the wider it is.
                let width = 250.0 + 450.0 * pace / 1.6;
                height += 1400.0 * pace * bump(km, 0.0, width);
                belt = vigour * bump(km, 0.0, width);
            }
            Meeting::Overriding => {
                if land {
                    // A mountain belt with volcanoes, some way in from the coast.
                    height += 1100.0 * pace * bump(km, 280.0, 320.0);
                    belt = vigour * bump(km, 280.0, 320.0);
                } else {
                    // A chain of volcanic islands: the arc stands high in
                    // some stretches and stays under water between them.
                    let stretch = smooth(-0.5, 0.4, crate::noise::value(p * 40.0, self.seed ^ 21));
                    height +=
                        4600.0 * pace.min(1.1) * bump(km, 200.0, 110.0) * (0.45 + 0.55 * stretch);
                    belt = 0.5 * bump(km, 200.0, 110.0);
                }
                // The near wall of the trench: it meets the far wall at the bottom.
                height -= TRENCH * bump(km, 0.0, 60.0) * (1.0 - continent);
                volcanic = bump(km, 240.0, 150.0);
            }
            Meeting::Diving => {
                // A trench is cut into ocean floor, not into continent.
                height -= TRENCH * bump(km, 0.0, 110.0) * (1.0 - continent);
            }
            Meeting::Parting => {
                // A rift only where continent is torn on both sides.
                if land && other_land {
                    // It fades out where the land ends, where a third plate
                    // comes near, and where the two begin to slide instead.
                    let slides = sliding / (sliding - closing).max(1e-9);
                    let whole = smooth(0.0, 0.06, own_crust.min(other_crust))
                        * near.clear(r)
                        * smooth(0.008, 0.016, -closing).max(smooth(0.5, 0.35, slides));
                    let turning = self.plates[plate].turning - self.plates[other].turning;
                    let open = whole
                        * rifts::opened(near.lot(self.seed, 51), -closing, turning.length() * r);
                    let foot = cube_unit(p + across * (0.5 * margin));
                    let side = if plate < other { km } else { -km };
                    let torn = rifts::living(foot, side, open, self.seed);
                    // What it lifts, it lifts inland: the shore keeps its line.
                    let lifts = if torn.height > 0.0 {
                        smooth(0.0, 0.25, crust)
                    } else {
                        1.0
                    };
                    height += torn.height * lifts;
                    belt = 0.3 * torn.shoulder;
                    volcanic = 0.6 * torn.lava;
                } else {
                    volcanic = 0.4 * bump(km, 0.0, 40.0);
                }
            }
            Meeting::Sliding | Meeting::None => {}
        }
        if continent <= 0.5 && closing < 0.0 && matches!(meeting, Meeting::Parting | Meeting::None)
        {
            // Ocean floor sinks as it ages on its way from the ridge: by the
            // square root of its age, down to the deep plain.
            let age_my = to_boundary / (0.5 * closing.abs()).max(0.005) / 1.0e6;
            let ridge = -2600.0 - 350.0 * age_my.min(90.0).sqrt();
            height = height.min(ridge.max(-5800.0)).max(ridge.min(height));
            height = height * (1.0 - continent) + (height.max(-200.0)) * continent;
        }

        // What the continent was made of. Its pieces stand at different
        // levels, the younger the higher, and the land steps from one to
        // the next across their seam; along the seam lies what is left of
        // the range that rose when they met, or of a rift that gave up. All of
        // it fades towards the shore, which keeps its plain.
        let inland = smooth(0.20, 0.50, crust);
        if inland > 0.0 {
            let near = self.pieces(p);
            let (own, next) = (&self.terranes[near.first], &self.terranes[near.second]);
            let seam = 0.5 * near.margin * r / 1000.0;
            let level = |piece: &Terrane| OLD_GROUND + STEP * libm::pow(1.0 - piece.age, 1.8);
            let share = 0.5 + 0.5 * smooth(0.0, 140.0, seam);
            let stands = level(own) * share + level(next) * (1.0 - share);
            // A seam is as young as the younger of the two it joins.
            let youth = 1.0 - own.age.min(next.age);
            let stretch = smooth(-0.6, 0.5, crate::noise::value(p * 28.0, self.seed ^ 33));
            // A narrow range where little land was pressed, a broad one where much.
            let pressed = near.lot(self.seed, 52);
            let width = 70.0 + 190.0 * pressed * pressed;
            let gave_up = near.lot(self.seed, 53) < GAVE_UP;
            let whole = near.clear(r);
            let (stump, trough) = if gave_up {
                (0.0, whole * rifts::dead(seam, pressed))
            } else {
                let left = whole * libm::pow(youth, 1.5) * bump(seam, 0.0, width);
                (left * (0.3 + 0.7 * stretch), 0.0)
            };
            height += inland * (stands + STUMP * stump + trough);
            belt = belt.max(inland * 0.3 * stump);
        }

        // Hot spots: a volcano above each, and a fading trail where the plate
        // has carried older ones away.
        let drift = self.motion(plate, p);
        for spot in &self.hot_spots {
            let away = angle(spot.at, p) * r;
            // Under a continent the heat lifts the land broadly.
            height += SWELL.0 * spot.strength * bump(away, 0.0, SWELL.1) * inland;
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
            let beads = 0.5 + 0.5 * libm::cos(down / volcano.reach * PI);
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
            crust,
            continent,
            core,
            height,
            relief: height - plain,
            belt: belt.clamp(0.0, 1.0),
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
        world(1, crate::gravity::EARTH)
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
                // Far from a boundary nothing is being built: what stands
                // there is old ground, the stump of an old range, and the
                // swell over a hot spot, none of them high mountains.
                if here.volcanic == 0.0 {
                    assert!(here.height < 4200.0, "{here:?}");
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
        let worlds: Vec<Plates> = (1..=24)
            .map(|seed| world(seed, crate::gravity::EARTH))
            .collect();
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
            let area = shares(&world(seed, crate::gravity::EARTH));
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
            let w = world(seed, crate::gravity::EARTH);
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
                    assert!(v.rise <= tallest(crate::gravity::EARTH));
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
        assert!((tallest(crate::gravity::EARTH) - 10_000.0).abs() < 1.0);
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
        let (earth, mars) = (stands(crate::gravity::EARTH), stands(3.71));
        println!(
            "tallest volcano found: {:.0} m and {:.0} km wide at Earth's gravity, {:.0} m and {:.0} km wide at Mars's",
            earth.0,
            earth.1 / 1000.0,
            mars.0,
            mars.1 / 1000.0
        );
        assert!(earth.0 <= 10_200.0 && mars.0 > 18_000.0);
    }

    #[test]
    fn both_sides_of_a_boundary_agree() {
        let (mut asked, mut agreed, mut same_speed) = (0, 0, 0);
        for seed in 1..=6 {
            let w = world(seed, crate::gravity::EARTH);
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

    #[test]
    fn no_cliff_runs_along_a_boundary() {
        let mut steps = Vec::new();
        for seed in 1..=6 {
            let w = world(seed, crate::gravity::EARTH);
            for p in places(3000) {
                // Two places 300 km apart on different plates: close in on
                // the boundary between them until they are a kilometre apart.
                let side = p.cross(DVec3::new(0.3, 0.5, 0.8)).normalize();
                let (mut a, mut b) = (p, (p + side * 0.047).normalize());
                if w.at(a).plate == w.at(b).plate {
                    continue;
                }
                while a.distance(b) * w.settings.radius > 1000.0 {
                    let middle = ((a + b) * 0.5).normalize();
                    if w.at(middle).plate == w.at(a).plate {
                        a = middle;
                    } else {
                        b = middle;
                    }
                }
                let (x, y) = (w.at(a), w.at(b));
                steps.push((x.height - y.height).abs());
            }
        }
        steps.sort_by(f64::total_cmp);
        let at = |share: f64| steps[((steps.len() - 1) as f64 * share) as usize];
        println!(
            "height change across {} boundary crossings of 1 km: half under {:.0} m, 95 in 100 under {:.0} m, the worst {:.0} m",
            steps.len(),
            at(0.5),
            at(0.95),
            at(1.0)
        );
        assert!(at(0.95) < 400.0);
    }
}
