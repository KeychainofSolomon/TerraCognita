//! Rock that comes to the surface and stands there: knee-high ledges to
//! blocks as high as a house's first floor, side by side with gaps to walk
//! through.
//!
//! None of it is a shape that was made beforehand. What stands at a place is
//! cut from the rock of that place, along the cracks that run through that
//! country, and in blocks: each block lies between two cracks one way, two
//! the other way, and two beds. How far apart those are, how round the
//! corners have worn, how far one bed stands back behind the next, whether
//! sand has eaten at the foot: all that follows from the kind of rock, the
//! rain, the frost, the wind, the slope and the sea.
//!
//! The nooks are what is missing from it. A crack that has opened wide is a
//! gap to walk through, several that cross are a maze, one that ends is an
//! alcove, and where the upper bed still lies over it, a den. What came off
//! lies about: flat, or leant against the wall it fell to, or jammed in a
//! gap. Those are let down until something holds them (`rests`).
//!
//! First a plan is made ([`Planet::outcrops_in`]), which is quick, and tells
//! where nothing can grow and no stone can lie. From the plan the rock itself
//! is made ([`Planet::raise`]), coarse or fine, beside the drawing. It is
//! drawn as ground (`Planet::skin`), and whoever walks, and the wind, meets
//! the cells that it was drawn from.

use crate::boulders::{ease, hexes, of_size};
use crate::cube::PatchId;
use crate::gravity::Pull;
use crate::hewn::{Block, Stuff, Works};
use crate::patch::SurfacePoint;
use crate::rock::Kind;
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use crate::walls::Wall;
use glam::{DMat3, DVec3};
use std::sync::Arc;

/// Metres that it stands over the ground at most, and that one block of it
/// is wide at most.
pub const HIGHEST: f64 = 5.0;
pub const WIDEST: f64 = 20.0;
/// Metres high from which it is cut on the spot. Below that the shared
/// stones do (`boulders.rs`).
const LEAST: f64 = 1.1;
/// Metres to a cell: near by, and seen from afar.
pub const FINE: f64 = 0.33;
pub const COARSE: f64 = 0.8;
/// Cells that one of them may have. Larger ones have wider cells.
const MOST: f64 = 480_000.0;
/// Metres of rock under the ground.
const ROOT: f64 = 1.4;
/// Metres left free between what stands side by side: room to pass.
const PASSAGE: f64 = 1.1;

/// What tells the cracks one way from those the other way.
const CRACKS: [u64; 2] = [0x11, 0x2200];

/// Of what make the rock of a place is.
#[derive(Clone, Copy, Debug)]
struct Make {
    kind: Kind,
    /// Metres between upright cracks, and between beds.
    apart: f64,
    bed: f64,
    /// Metres that corners have worn round.
    round: f64,
    /// Metres that one bed may stand back behind another.
    ledge: f64,
    /// Metres that a crack has opened to each side.
    gap: f64,
    rough: f64,
    /// How unlike in height the blocks are, from 0 to 1.
    broken: f64,
    /// Metres that damp and sand have eaten in at the foot.
    foot: f64,
    /// Metres that it is narrower for each metre up, and how round its blocks
    /// are seen from above, from 0 to 1.
    taper: f64,
    turned: f64,
    /// Whether its uppermost bed is hard and juts out over the rest.
    cap: bool,
    /// Metres that it may stand over the ground.
    limit: f64,
    /// Whether its top lies level, though it stands on a slope: it goes into
    /// the hill behind it, and stands out from it before.
    level: bool,
    pull: Pull,
    /// Metres above the average sea at which waves have, if they come here.
    sea: Option<f64>,
    seed: u64,
}

/// A mass of rock that stands where it was made.
#[derive(Clone, Debug)]
struct Mass {
    /// Its middle, along the two cracks, in metres from the outcrop's.
    at: [f64; 2],
    half: [f64; 2],
    high: f64,
    /// The ground's height at its middle, and how it climbs both ways.
    ground: f64,
    climbs: [f64; 2],
    cuts: Vec<Cut>,
    seed: u64,
}

/// Where rock is missing from a mass: a crack that has opened.
#[derive(Clone, Copy, Debug)]
struct Cut {
    /// Which way it runs: along the first cracks or the second.
    way: usize,
    /// Metres from the mass's middle, across its run.
    at: f64,
    wide: f64,
    /// From where to where it runs. One that does not come out is an alcove.
    from: f64,
    to: f64,
    /// Metres above the ground that rock still lies over it, if any does.
    roof: Option<f64>,
}

/// A block that came off.
#[derive(Clone, Copy, Debug)]
struct Fallen {
    mid: DVec3,
    ways: DMat3,
    half: DVec3,
    round: f64,
    /// How many corners have come off it.
    chips: u64,
    seed: u64,
}

/// What is to be laid out at a place.
#[derive(Clone, Copy, Debug)]
enum Wanted {
    /// Crags, so many metres high at most.
    Crags(f64),
    /// What came down from a wall.
    Rubble,
    Tall(Tall),
}

/// What stands together, before it is cut.
#[derive(Debug)]
pub struct Outcrop {
    /// The square that it stands in, and which of that square's it is.
    pub id: (PatchId, u8),
    /// If it is one of the great ones, which.
    pub tall: Option<Tall>,
    middle: DVec3,
    /// Along the first cracks, along the second, and up.
    ways: [DVec3; 3],
    radius: f64,
    make: Make,
    masses: Vec<Mass>,
    fallen: Vec<Fallen>,
    /// The box round it all, in metres from its middle; up from the sea.
    low: DVec3,
    high: DVec3,
    rain: f64,
    warmth: f64,
    frost: f64,
}

/// All that stands in one square of the ground.
pub type Standing = Vec<Arc<Outcrop>>;

/// An outcrop as rock.
pub struct Raised {
    pub plan: Arc<Outcrop>,
    pub fine: bool,
    /// Where its cells lie in the world.
    pub wall: Arc<Wall>,
    block: Block,
    /// What is drawn of it: as of a patch of ground.
    pub center: DVec3,
    pub points: Vec<SurfacePoint>,
    pub triangles: Vec<u16>,
}

fn unit(bits: u64) -> f64 {
    (bits >> 11) as f64 / (1u64 << 53) as f64
}

/// Lots drawn from a seed, by number.
fn lots(seed: u64) -> impl Fn(u64) -> f64 {
    move |k| unit(mix(seed ^ k.wrapping_mul(0x9e37_79b9_7f4a_7c15)))
}

/// The two lines on either side of a place, of many that lie so far apart
/// on average but never evenly, one of them at nought; and the number of the space between.
fn between(t: f64, apart: f64, seed: u64) -> (i64, f64, f64) {
    let line = |k: i64| {
        let off = if k == 0 {
            0.0
        } else {
            0.55 * (unit(mix(seed ^ k as u64)) - 0.5)
        };
        (k as f64 + off) * apart
    };
    let mut k = (t / apart).floor() as i64;
    if t < line(k) {
        k -= 1;
    } else if t >= line(k + 1) {
        k += 1;
    }
    (k, line(k), line(k + 1))
}

/// Metres to a box with round edges, from a place told from its middle.
/// `turned` rounds its four upright sides together: at 1 it is a drum.
fn drum(p: DVec3, half: DVec3, round: f64, turned: f64) -> f64 {
    let round = round.min(0.9 * half.min_element());
    let flat = half.x.min(half.y) * turned.clamp(0.0, 1.0);
    let flat = flat.max(round);
    let q = [p.x.abs() - half.x + flat, p.y.abs() - half.y + flat];
    let side = q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0) - flat;
    let q = [side + round, p.z.abs() - half.z + round];
    q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0) - round
}

/// Metres to a box with round corners, from a place told from its middle.
fn boxed(p: DVec3, half: DVec3, round: f64) -> f64 {
    let round = round.min(0.9 * half.min_element());
    let q = p.abs() - half + round;
    q.max(DVec3::ZERO).length() + q.max_element().min(0.0) - round
}

/// Rock seldom breaks square: metres beyond the planes along which corners
/// have come off a block, below nought within them all. `out`: which way is
/// outwards, for that is where they came off.
fn chipped(p: DVec3, half: DVec3, out: f64, many: u64, seed: u64) -> f64 {
    (0..many)
        .map(|k| {
            let lot = |i: u64| unit(mix(seed ^ mix(16 * k + i)));
            let turn = out + (2.2 + 1.6 * k as f64) * (lot(1) - 0.5);
            let rise = 0.12 + 0.85 * lot(2);
            let flat = libm::cos(rise);
            let n = DVec3::new(
                flat * libm::cos(turn),
                flat * libm::sin(turn),
                libm::sin(rise),
            );
            n.dot(p) - n.abs().dot(half) * (0.60 + 0.26 * lot(3))
        })
        .fold(f64::MIN, f64::max)
}

fn hardness(kind: Kind) -> f64 {
    match kind {
        Kind::Granite | Kind::Basalt => 0.8,
        Kind::Limestone => 0.68,
        Kind::Sandstone => 0.55,
        Kind::Mudstone => 0.35,
    }
}

impl Make {
    /// What rock of a kind is like after ages in such a climate.
    fn of(
        here: &crate::boulders::Rocky,
        sea: Option<f64>,
        wind: f64,
        pull: Pull,
        seed: u64,
    ) -> Self {
        let lot = lots(seed);
        let span = |k: u64, a: f64, b: f64| a + (b - a) * lot(k);
        // Between cracks, between beds; round, ledge, rough, broken.
        let (apart, bed, round, ledge, rough, broken) = match here.kind {
            // (Its level cracks came when the load over it went.)
            Kind::Granite => (span(1, 2.4, 4.2), span(2, 1.3, 2.4), 0.85, 0.06, 0.07, 0.30),
            Kind::Sandstone => (span(1, 3.0, 5.5), span(2, 0.6, 1.2), 0.28, 0.42, 0.05, 0.22),
            Kind::Limestone => (span(1, 2.0, 3.6), span(2, 0.9, 1.7), 0.40, 0.16, 0.13, 0.30),
            Kind::Basalt => (span(1, 1.0, 1.35), 9.0, 0.10, 0.0, 0.03, 0.50),
            Kind::Mudstone => (span(1, 1.6, 2.6), span(2, 0.6, 0.8), 0.30, 0.30, 0.10, 0.40),
        };
        // Frost splits along the cracks and leaves edges; rain and salt
        // round them off.
        let sharp = 0.75 * here.frost;
        let hard = hardness(here.kind);
        Self {
            kind: here.kind,
            apart,
            bed,
            round: round * (1.0 - sharp) * span(3, 0.7, 1.2),
            ledge: ledge * span(4, 0.6, 1.2),
            gap: 0.05 + 0.08 * here.rain + 0.10 * here.frost,
            rough,
            broken: (broken + 0.30 * here.frost) * span(5, 0.6, 1.2),
            foot: crate::erosion::at_the_foot(here.rain, here.warmth, wind, hard),
            taper: 0.07,
            turned: 0.0,
            cap: false,
            limit: HIGHEST,
            level: false,
            pull,
            sea,
            seed,
        }
    }
}

impl Cut {
    /// Metres that a place lies within it, below nought outside.
    fn within(&self, p: [f64; 2], z: f64) -> f64 {
        let (along, across) = (p[self.way], p[1 - self.way] - self.at);
        let bend = 0.22 * libm::sin(along * 0.9 + 7.0 * self.at);
        let half = 0.5 * self.wide;
        let ends = (along - self.from).min(self.to - along);
        match self.roof {
            // Open to the sky it is wider at its top.
            None => (half + 0.09 * z.max(0.0) - (across - bend).abs()).min(ends),
            Some(roof) => {
                let t = (across - bend) / half;
                (half - (across - bend).abs())
                    .min(ends)
                    .min(roof - 0.45 * t * t - z)
            }
        }
    }
}

impl Mass {
    fn over(&self, p: [f64; 2]) -> f64 {
        self.ground + self.climbs[0] * p[0] + self.climbs[1] * p[1]
    }

    /// Metres to its rock, below nought within it, and to the nearest crack.
    fn free(&self, make: &Make, at: DVec3) -> (f64, f64) {
        let p = [at.x - self.at[0], at.y - self.at[1]];
        let out = (p[0].abs() - self.half[0]).max(p[1].abs() - self.half[1]);
        if out > 1.5 {
            return (out, out);
        }
        let lot = |k: u64| unit(mix(self.seed ^ k));
        // ---- Which block of it.
        let columns = make.kind == Kind::Basalt;
        let (name, mid, half, edge) = if columns {
            let (hex, edge) = hexes(p[0] / make.apart, p[1] / make.apart);
            const TALL: f64 = 1.732_050_8;
            let mid = [hex[0] * make.apart, hex[1] * make.apart];
            let name = [(2.0 * hex[0]) as i64, (2.0 * hex[1] / TALL) as i64];
            (name, mid, [0.5 * make.apart; 2], edge * make.apart)
        } else {
            let sway = 0.10 * libm::sin(0.7 * p[1] + 6.0 * lot(1));
            // (It begins at a crack, as it ends at one.)
            let [w, h] = self.half;
            let (i, a, b) = between(p[0] + sway + w, make.apart, self.seed ^ CRACKS[0]);
            let (j, c, d) = between(p[1] + h, make.apart, self.seed ^ CRACKS[1]);
            let (a, b) = ((a - w).max(-w), (b - w).min(w));
            let (c, d) = ((c - h).max(-h), (d - h).min(h));
            let edge = (p[0] + sway - a)
                .min(b - p[0] - sway)
                .min(p[1] - c)
                .min(d - p[1]);
            let mid = [0.5 * (a + b), 0.5 * (c + d)];
            ([i, j], mid, [0.5 * (b - a), 0.5 * (d - c)], edge)
        };
        let own = |k: u64| {
            unit(mix(self.seed
                ^ mix(name[0] as u64 ^ (k << 48))
                ^ mix(name[1] as u64).rotate_left(21)))
        };
        // ---- How high that one still stands: least far out. The outermost
        // have come off here and there.
        let far = [0, 1].map(|d| mid[d] / self.half[d]);
        let far = far[0].hypot(far[1]);
        let gone = half[0] < 0.35 || half[1] < 0.35 || far > 0.80 + 0.55 * own(1);
        if gone {
            return (edge.abs().max(0.12).max(out), edge.abs());
        }
        let base = if make.level {
            self.ground
        } else {
            self.over(mid)
        };
        let falls = 0.28 * far * far + make.broken * own(2) * (0.35 + 0.65 * far.min(1.0));
        let top = (self.high * (1.0 - falls)).max(0.35);
        // What is too slender for its height has long since come down.
        let deep = 2.0 * half[0].min(half[1]);
        let holds = |top: f64| crate::steady::standing(top, deep, 25.0, 2.5, make.pull) > 1.2;
        let mut most = make.limit;
        while !columns && !holds(most) && most > 1.0 {
            most *= 0.9;
        }
        let top = top.min(most);
        let z = at.z - base;
        let ins = make.gap + 0.10 * own(3);
        // Sand flies low, and waves work along their line.
        let near = |off: f64, wide: f64| libm::exp(-(off / wide) * (off / wide));
        let stands = if make.level { at.z - self.over(p) } else { z };
        let eaten = make.foot * near(stands.max(0.0), 0.7)
            + make.sea.map_or(0.0, |s| 0.7 * near(at.z - s, 0.9));
        // (From its sides: no bed is eaten thinner.)
        let ins = ins + eaten;
        let mut free = if columns {
            (ins - edge).max(z - top)
        } else {
            // Beds run through all of the mass; so its ledges do.
            let bed = |z: f64| between(z, make.bed, self.seed ^ 0x33_0000);
            let (_, under, over) = bed(top);
            // (No bed is a sliver.)
            let top = if top - under < 0.35 * make.bed && under > 0.4 {
                under
            } else {
                over.min(most).min(self.high.max(under + 0.4))
            };
            let (k, low, high) = bed(z.min(top - 1.0e-3));
            let low = match low {
                low if low > 0.3 => low,
                _ if make.level => -60.0,
                _ => -9.0,
            };
            let high = high.min(top);
            let back = make.ledge * unit(mix(self.seed ^ 0x44 ^ k as u64))
                + 0.10 * unit(mix(self.seed ^ k as u64 ^ mix(name[0] as u64 ^ 0x99)));
            // (The one rests in the other: no light comes between.)
            let deep = 0.5 * (high - low) + if high < top { 0.12 } else { 0.0 };
            // It is narrower the higher up; but a hard cap has kept its size.
            let back = if make.cap && high >= top {
                ins
            } else {
                ins + back + make.taper * z.max(0.0)
            };
            let chips = chipped(
                DVec3::new(p[0] - mid[0], p[1] - mid[1], z - 0.5 * top),
                DVec3::new(half[0], half[1], 0.5 * top),
                libm::atan2(mid[1], mid[0]) + if far < 0.05 { 6.3 * own(4) } else { 0.0 },
                if far < 0.05 { 4 } else { 2 },
                mix(self.seed ^ mix(name[0] as u64) ^ mix(name[1] as u64).rotate_left(9)),
            );
            let half = DVec3::new(half[0] - back, half[1] - back, deep);
            let half = half.max(DVec3::new(0.25, 0.25, 0.2));
            drum(
                DVec3::new(
                    at.x - self.at[0] - mid[0],
                    p[1] - mid[1],
                    z - 0.5 * (low + high),
                ),
                half,
                make.round,
                make.turned,
            )
            .max(if make.cap { f64::MIN } else { chips })
        };
        // ---- What is missing from it.
        for cut in &self.cuts {
            free = free.max(cut.within(p, at.z - self.over(p)));
        }
        (free, edge.abs())
    }
}

impl Fallen {
    fn free(&self, at: DVec3) -> f64 {
        let d = at - self.mid;
        if d.length_squared() > (self.half.length() + 1.0).powi(2) {
            return d.length() - self.half.length();
        }
        let p = self.ways.transpose() * d;
        boxed(p, self.half, self.round).max(chipped(p, self.half, 0.0, self.chips, self.seed))
    }

    /// Places all over its skin.
    fn skin(&self) -> impl Iterator<Item = DVec3> + '_ {
        (0..27).filter(|k| *k != 13).map(|k| {
            let w = DVec3::new((k % 3) as f64, (k / 3 % 3) as f64, (k / 9) as f64) - 1.0;
            // (Its corners are round.)
            let by = 1.0 - 0.42 * self.round / self.half.min_element() * (w.length() - 1.0);
            self.mid + self.ways * (self.half * w * by.max(0.5))
        })
    }

    /// A block that lies flat on the ground, or nearly.
    fn lying(at: [f64; 2], ground: f64, half: DVec3, tilt: [f64; 2], turn: f64) -> (DVec3, DMat3) {
        let ways = DMat3::from_rotation_z(turn)
            * DMat3::from_rotation_x(tilt[0])
            * DMat3::from_rotation_y(tilt[1]);
        // Earth lies up against it: some of it stands in the ground.
        (DVec3::new(at[0], at[1], ground + 0.72 * half.z), ways)
    }
}

/// The box round so many masses and stones, in metres from their middle.
fn boxed_in(masses: &[Mass], fallen: &[Fallen]) -> (DVec3, DVec3) {
    let (mut low, mut high) = (DVec3::MAX, DVec3::MIN);
    let mut take = |p: DVec3| {
        low = low.min(p);
        high = high.max(p);
    };
    for m in masses {
        for k in 0..4 {
            let p = [
                (f64::from(k % 2) * 2.0 - 1.0) * m.half[0],
                (f64::from(k / 2) * 2.0 - 1.0) * m.half[1],
            ];
            let ground = m.over(p);
            take(DVec3::new(m.at[0] + p[0], m.at[1] + p[1], ground));
            take(DVec3::new(m.at[0], m.at[1], ground + m.high));
        }
    }
    for f in fallen {
        f.skin().for_each(&mut take);
    }
    (low, high)
}

impl Outcrop {
    /// Metres from a place to its rock, below nought within it; or as good as
    /// endless well off it.
    pub(crate) fn off(&self, pos: DVec3) -> f64 {
        let at = self.local(pos);
        let near = (at - self.low).min(self.high - at).min_element();
        if near < -2.0 {
            return f64::MAX;
        }
        self.free(at).0
    }

    fn free(&self, at: DVec3) -> (f64, f64) {
        let mut best = (f64::MAX, f64::MAX);
        for mass in &self.masses {
            let f = mass.free(&self.make, at);
            if f.0 < best.0 {
                best = f;
            }
        }
        for stone in &self.fallen {
            let f = stone.free(at);
            if f < best.0 {
                best = (f, 1.0);
            }
        }
        best
    }

    /// A place given from the planet's centre, in metres along the cracks
    /// from its middle, and up from the sea.
    fn local(&self, pos: DVec3) -> DVec3 {
        let d = pos - self.middle * self.radius;
        DVec3::from_array(self.ways.map(|w| d.dot(w)))
    }

    fn world(&self, at: DVec3) -> DVec3 {
        let [a, b, up] = self.ways;
        self.middle * self.radius + a * at.x + b * at.y + up * at.z
    }

    /// Whether it stands within so many metres of a place, seen from above.
    pub fn covers(&self, pos: DVec3, by: f64) -> bool {
        let p = self.local(pos);
        self.masses.iter().any(|m| {
            let off = [p.x - m.at[0], p.y - m.at[1]];
            let q = [0, 1].map(|d| (off[d].abs() - m.half[d]).max(0.0));
            // (In a gap that is open to the sky there is ground.)
            q[0].hypot(q[1]) < by
                && !m
                    .cuts
                    .iter()
                    .any(|c| c.roof.is_none() && c.within(off, 0.0) > by)
        }) || self.fallen.iter().any(|f| {
            let wide = f.half.x.max(f.half.y);
            (p.x - f.mid.x).hypot(p.y - f.mid.y) < 0.9 * wide + by
        })
    }

    /// For each thing that stands in it: its foot, how far it reaches aside,
    /// and how high it stands.
    pub fn feet(&self) -> impl Iterator<Item = (DVec3, f64, f64)> + '_ {
        let masses = self.masses.iter().map(|m| {
            let at = DVec3::new(m.at[0], m.at[1], m.ground);
            (self.world(at), m.half[0].max(m.half[1]), m.high)
        });
        let fallen = self.fallen.iter().map(|f| {
            let reach = f.half.x.max(f.half.y);
            let low = DVec3::new(f.mid.x, f.mid.y, f.mid.z - 0.72 * f.half.z);
            (self.world(low), reach, 1.7 * f.half.z)
        });
        masses.chain(fallen)
    }

    /// Its rock as round pieces, for whoever has to go round it: the foot of
    /// each as a direction, how far it reaches aside, and how high.
    pub fn rounds(&self) -> Vec<(DVec3, f32, f32)> {
        const STEP: f64 = 1.1;
        let mut out = Vec::new();
        for m in &self.masses {
            let many = m.half.map(|h| (2.0 * h / STEP).ceil() as i32);
            for k in 0..many[0] * many[1] {
                let p = [
                    (f64::from(k % many[0]) + 0.5) * STEP - m.half[0],
                    (f64::from(k / many[0]) + 0.5) * STEP - m.half[1],
                ];
                let ground = m.over(p);
                let at = |z: f64| DVec3::new(m.at[0] + p[0], m.at[1] + p[1], ground + z);
                let rock = |z: f64| m.free(&self.make, at(z)).0 < 0.0;
                // (Under a roof one can go.)
                if !rock(0.4) && !rock(1.0) {
                    continue;
                }
                let top = (0..18)
                    .map(|i| m.high - 0.3 * f64::from(i))
                    .find(|z| rock(*z));
                if let Some(top) = top.filter(|t| *t > 0.3) {
                    let to = self.world(at(0.0)).normalize();
                    out.push((to, 0.75 * STEP as f32, top as f32));
                }
            }
        }
        for f in &self.fallen {
            // (What is jammed over one's head is not in the way.)
            let low = f.mid.z - f.half.max_element();
            let ground = self
                .masses
                .first()
                .map_or(low, |m| m.over([f.mid.x - m.at[0], f.mid.y - m.at[1]]));
            if f.mid.z - f.half.z < ground + 1.0 {
                let wide = 0.45 * (f.half.x + f.half.y);
                out.push((
                    self.world(f.mid).normalize(),
                    wide as f32,
                    1.6 * f.half.z as f32,
                ));
            }
        }
        out
    }

    pub fn middle(&self) -> DVec3 {
        self.world(0.5 * (self.low + self.high))
    }

    /// Metres from its middle to its farthest corner, along the ground.
    pub fn reach(&self) -> f64 {
        0.5 * (self.high - self.low).truncate().length()
    }

    pub fn kind(&self) -> Kind {
        self.make.kind
    }

    /// Metres that the highest of it stands.
    pub fn high(&self) -> f64 {
        self.masses.iter().map(|m| m.high).fold(0.0, f64::max)
    }

    /// Gaps, alcoves and dens in it.
    pub fn nooks(&self) -> usize {
        self.masses.iter().map(|m| m.cuts.len()).sum()
    }

    /// How many gaps, alcoves and dens it has, how many blocks lean, and how
    /// many are jammed or lie.
    pub fn told(&self) -> String {
        let cuts = || {
            self.masses
                .iter()
                .flat_map(|m| m.cuts.iter().map(move |c| (m, c)))
        };
        let open = |m: &Mass, c: &Cut| {
            let h = m.half[c.way];
            c.from <= -h && c.to >= h
        };
        let gaps = cuts().filter(|(m, c)| open(m, c)).count();
        let dens = cuts().filter(|(_, c)| c.roof.is_some()).count();
        let alcoves = cuts().count() - gaps - dens;
        let leaning = self.fallen.iter().filter(|f| f.ways.z_axis.z < 0.9);
        format!(
            "{}{} of {:?}, {:.1} m high, {:.0} m wide; {gaps} gaps, {alcoves} alcoves, {dens} dens; {} blocks lie, {} of them aslant",
            self.tall.map_or(String::new(), |t| format!("{t:?}: ")),
            self.masses.len(),
            self.make.kind,
            self.high(),
            2.0 * self.reach(),
            self.fallen.len(),
            leaning.count(),
        )
    }
}

impl Raised {
    /// How much of a place is its rock, from 0 to 1.
    fn full(&self, pos: DVec3) -> f64 {
        let c = self.wall.cells(pos);
        let inside = (0..3).all(|d| (0.0..self.wall.size[d] as f64).contains(&c[d]));
        if inside { self.block.full(c) } else { 0.0 }
    }

    /// Metres from a place to its rock, below nought within it, as far as a
    /// few cells tell.
    pub fn free(&self, pos: DVec3) -> f64 {
        let c = self.wall.cells(pos);
        let off = |d: usize| (-c[d]).max(c[d] - self.wall.size[d] as f64).max(0.0);
        let off = DVec3::new(off(0), off(1), off(2)).length();
        if off > 0.0 {
            return (off + 0.5) * self.wall.cell;
        }
        (0.5 - self.block.full(c)) * 2.0 * self.wall.cell
    }

    /// The top of it under someone's feet: see [`crate::solid::footing`].
    pub fn floor(&self, feet: DVec3, step: f64, tall: f64) -> Option<f64> {
        let c = self.wall.cells(feet);
        let near = (0..2).all(|d| (-2.0..self.wall.size[d] as f64 + 2.0).contains(&c[d]));
        if !near || c[2] > self.wall.size[2] as f64 + 40.0 {
            return Some(f64::MIN);
        }
        let low = -(c[2] * self.wall.cell).max(0.0);
        let there = |at: DVec3| self.full(at) > 0.5;
        crate::solid::footing(there, self.plan.ways[2], feet, step, tall, low)
    }

    /// Cubic metres of it.
    pub fn volume(&self) -> f64 {
        let sum: f64 = self.block.left.iter().map(|l| f64::from(*l)).sum();
        sum * self.wall.cell.powi(3)
    }
}

impl Planet {
    /// What stands in a square of the ground, before it is cut.
    pub fn outcrops_in(&self, id: PatchId) -> Arc<Standing> {
        let key = (id.face as u8, id.x, id.y);
        self.outcrops.get_or(key, || self.plan_outcrops(id))
    }

    /// All that stand within so many metres of a place.
    pub fn outcrops_near(&self, direction: DVec3, reach: f64) -> Vec<Arc<Outcrop>> {
        let mut all = Vec::new();
        for id in self.rock_squares(direction, reach + 25.0) {
            all.extend(
                self.outcrops_in(id)
                    .iter()
                    .filter(|o| {
                        o.middle().normalize().distance(direction) * self.radius < reach + o.reach()
                    })
                    .cloned(),
            );
        }
        all
    }

    fn plan_outcrops(&self, id: PatchId) -> Vec<Arc<Outcrop>> {
        let mut out: Vec<Arc<Outcrop>> = Vec::new();
        let Some(here) = self.rocky(id) else {
            return out;
        };
        let lot = lots(mix(here.seed ^ 0x0c0b));
        let half = here.half;
        // The great ones have their places first.
        let tall = self.tall_near(here.middle, 2.0 * half);
        let taken = |o: &Outcrop| {
            tall.iter().any(|t| {
                let d = o.middle().normalize().distance(t.middle().normalize());
                d * self.radius < o.reach() + t.reach()
            })
        };
        for g in 0..2u8 {
            let k = 100 * (u64::from(g) + 1);
            if lot(k) >= here.many * if g == 0 { 1.0 } else { 0.35 } {
                continue;
            }
            let c = [lot(k + 1), lot(k + 2)].map(|l| (2.0 * l - 1.0) * half * 0.55);
            // The barer the country, the more of it stands out.
            let most = match here.kind {
                Kind::Mudstone => 1.7,
                Kind::Basalt => 4.6,
                _ => HIGHEST,
            };
            let rich = (here.many / 1.5).min(1.0);
            let least = LEAST + 0.5 * rich;
            let great = least + (most - least).max(0.0) * libm::pow(lot(k + 3), 1.6 - 0.8 * rich);
            let seed = mix(here.seed ^ 0x9000 ^ k);
            if let Some(o) = self.plan_one(&here, (id, g), c, Wanted::Crags(great), seed)
                // Where two meet there is room to pass, or one is not.
                && !taken(&o)
                && out.iter().all(|other| {
                    let d = (o.middle().normalize() - other.middle().normalize()).length();
                    d * self.radius > o.reach() + other.reach()
                })
            {
                out.push(Arc::new(o));
            }
        }
        // Under a wall lies what came down from it, and nothing stands.
        if here.wall > 0.0
            && let Some(o) =
                self.plan_one(&here, (id, 2), [0.0; 2], Wanted::Rubble, mix(here.seed ^ 7))
            && !taken(&o)
        {
            out.clear();
            out.push(Arc::new(o));
        }
        out
    }

    /// Lays out what stands about one place: the masses, `great` metres high
    /// at most, along the country's cracks, and what has come off them.
    fn plan_one(
        &self,
        here: &crate::boulders::Rocky,
        id: (PatchId, u8),
        c: [f64; 2],
        wanted: Wanted,
        seed: u64,
    ) -> Option<Outcrop> {
        let (great, under_wall, tall) = match wanted {
            Wanted::Crags(great) => (great, false, None),
            Wanted::Rubble => (0.0, true, None),
            // (What comes off a hillside comes off as large as a house.)
            Wanted::Tall(Tall::Shoulder) => {
                (4.0 + 8.0 * unit(mix(seed ^ 3)), false, Some(Tall::Shoulder))
            }
            Wanted::Tall(tall) => (4.0, false, Some(tall)),
        };
        let lot = lots(seed);
        let [east, north] = here.ways;
        let off =
            |a: f64, b: f64| crate::cube::unit(here.middle + (east * a + north * b) / self.radius);
        let middle = off(c[0], c[1]);
        // Along the cracks.
        let (s, co) = (libm::sin(here.along), libm::cos(here.along));
        let first = (east * co + north * s).reject_from(middle).normalize();
        let ways = [first, middle.cross(first), middle];
        let to = |at: [f64; 2]| {
            crate::cube::unit(middle + (ways[0] * at[0] + ways[1] * at[1]) / self.radius)
        };
        let in_square = |at: [f64; 2]| {
            let d = (to(at) - here.middle) * self.radius;
            d.dot(east).abs() < 0.98 * here.half && d.dot(north).abs() < 0.98 * here.half
        };
        // Nothing stands where a piece of cliff or a cave's mouth has the
        // ground's place, nor before the Builders' gate.
        let walls = self.walls_near(middle, 40.0);
        let gate = self.gate().up;
        let holds = |at: [f64; 2], lean: f64| -> Option<(f64, [f64; 2])> {
            let to = to(at);
            let (ground, water, blown) = self.ground_water_and_sand(to, 2.0);
            let steep = ground.slope.length() / self.radius;
            let wet = water.is_some_and(|w| w.deep > -1.0) && ground.value > 0.0;
            if !in_square(at)
                || steep > lean
                || ground.value < tall.map_or(1.2, Tall::least)
                || wet
                || blown > 0.5
                || to.distance(gate) * self.radius < crate::gate::stand::CLEAR + 12.0
            {
                return None;
            }
            let pos = to * (self.radius + ground.value);
            if walls.iter().any(|w| w.near(pos)) {
                return None;
            }
            let climbs = [0, 1].map(|d| ground.slope.dot(ways[d]) / self.radius);
            Some((ground.value, climbs))
        };
        let shore = here.height < 7.0;
        let mut make = Make::of(here, shore.then_some(1.4), 8.0, self.pull(), seed);
        if let Some(tall) = tall {
            tall.make(&mut make);
        }
        let make = make;
        // ---- What stands: one, and others beside it along the cracks, with
        // room to pass between.
        let mut masses: Vec<Mass> = Vec::new();
        let many = if let Some(tall) = tall {
            tall.many(lot(1))
        } else if under_wall {
            0
        } else {
            1 + (lot(1) * (1.2 + 3.2 * (here.many / 1.5).min(1.0))) as usize
        };
        let steep = ease(0.15, 0.6, here.rise);
        let down =
            [ways[0], ways[1]].map(|w| here.down[0] * east.dot(w) + here.down[1] * north.dot(w));
        let downhill = usize::from(down[1].abs() > down[0].abs());
        for i in 0..many {
            let k = 40 * (i as u64 + 1);
            let high = great * (1.0 - 0.13 * i as f64) * (0.78 + 0.22 * lot(k));
            if high < LEAST {
                break;
            }
            // Wide where the ground is level; a slope lets less of it stand.
            let long = high * (0.7 + 1.9 * lot(k + 1) * (1.0 - 0.6 * steep));
            let long = long.clamp(0.9, 0.5 * WIDEST);
            let short = (long * (0.45 + 0.5 * lot(k + 2))).max(0.8);
            let mut half = if lot(k + 3) < 0.5 {
                [long, short]
            } else {
                [short, long]
            };
            let high = if let Some(tall) = tall {
                let ground = if tall == Tall::Shoulder {
                    here.rise
                } else {
                    here.height.min(0.0)
                };
                let size = tall.size(i, ground, |n| lot(k + 20 + n));
                half = size.0;
                if tall == Tall::Shoulder && downhill == 0 {
                    // (The second of its breadths goes down the hill.)
                    half.swap(0, 1);
                }
                size.1
            } else {
                high
            };
            if make.kind != Kind::Basalt && make.apart < WIDEST {
                // (It ends where a crack ends it, more or less.)
                half = half.map(|h| ((2.0 * h / make.apart).round().max(1.0)) * 0.5 * make.apart);
                half = half.map(|h| h.min(0.5 * WIDEST));
            }
            let at = if i == 0 {
                [0.0; 2]
            } else {
                // Next to one that stands, on one of its four sides.
                let by = &masses[(lot(k + 4) * masses.len() as f64) as usize % masses.len()];
                let side = (lot(k + 5) * 3.99) as usize;
                let (d, way) = (side % 2, if side < 2 { 1.0 } else { -1.0 });
                let mut at = by.at;
                at[d] += way * (by.half[d] + half[d] + PASSAGE + 0.7 * lot(k + 6));
                at[1 - d] += (lot(k + 7) - 0.5) * by.half[1 - d];
                at
            };
            let room = masses.iter().all(|m| {
                (0..2).any(|d| (at[d] - m.at[d]).abs() > m.half[d] + half[d] + 0.95 * PASSAGE)
            });
            // It must hold at its corners as in its middle.
            let corners = [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]]
                .map(|w: [f64; 2]| [0, 1].map(|d| at[d] + 0.9 * w[d] * half[d]));
            let steepest = match tall {
                Some(Tall::Shoulder) => 2.6,
                Some(_) => 1.4,
                None => 0.8,
            };
            let ground = holds(at, steepest);
            let (true, Some((ground, climbs))) = (
                room && corners.iter().all(|c| holds(*c, steepest + 0.3).is_some()),
                ground,
            ) else {
                if i == 0 {
                    return None;
                }
                continue;
            };
            let seed = mix(seed ^ (0xaa00 + i as u64));
            masses.push(Mass {
                at,
                half,
                high,
                ground,
                climbs,
                cuts: match tall {
                    Some(Tall::Pillars | Tall::Lone) => Vec::new(),
                    Some(Tall::Stack) => worn_through(half, high, ground, &make, seed),
                    _ => cuts(half, high, &make, seed),
                },
                seed,
            });
        }
        // ---- What came off.
        let mut fallen: Vec<Fallen> = Vec::new();
        let clear = |stone: &Fallen, masses: &[Mass], fallen: &[Fallen], gap: f64| {
            stone.skin().chain([stone.mid]).all(|p| {
                masses.iter().all(|m| m.free(&make, p).0 > gap)
                    && fallen.iter().all(|f| f.free(p) > gap)
            }) && fallen
                .iter()
                .all(|f| f.skin().chain([f.mid]).all(|p| stone.free(p) > gap))
        };
        for (i, mass) in masses.iter().enumerate() {
            let k = 1000 + 50 * i as u64;
            if lot(k) < 0.45
                && let Some(stone) = jammed(mass, &make, mix(seed ^ k))
            {
                fallen.push(stone);
            }
            if lot(k + 1) < 0.5
                && let Some(stone) = leant(mass, &masses, &make, mix(seed ^ (k + 1)))
                && holds([stone.mid.x, stone.mid.y], 0.7).is_some()
                && fallen
                    .iter()
                    .all(|f| f.mid.distance(stone.mid) > f.half.length() + stone.half.length())
            {
                fallen.push(stone);
            }
        }
        // A great boulder on what is left of its fellows; or on three stones,
        // or on the ground if they do not hold it.
        if tall == Some(Tall::Perched) {
            let (ground, climbs) = holds([0.0; 2], 0.5)?;
            let half = 1.5 + 1.3 * lot(900);
            let big = Fallen {
                mid: DVec3::new(0.0, 0.0, ground + 3.0 * half),
                ways: DMat3::from_rotation_z(6.0 * lot(901))
                    * DMat3::from_rotation_x(0.3 * (lot(902) - 0.5)),
                half: half * DVec3::new(1.0 + 0.4 * lot(903), 0.9, 0.75 + 0.35 * lot(904)),
                round: 0.55 * half,
                chips: 4,
                seed: mix(seed ^ 77),
            };
            // It hangs a little over the ground, and under it stand three of
            // what lay there: each as high as from the ground to it.
            let mut big = big;
            let reach = big.skin().map(|p| big.mid.z - p.z).fold(0.0, f64::max);
            big.mid.z = ground + reach + 0.45 + 0.35 * lot(905);
            let mut feet: Vec<[f64; 2]> = Vec::new();
            for i in 0..3u64 {
                let turn = std::f64::consts::TAU * (i as f64 + 0.5 * lot(910 + i)) / 3.0;
                let far = half * (0.34 + 0.16 * lot(920 + i));
                let at = [far * libm::cos(turn), far * libm::sin(turn)];
                let on = ground + climbs[0] * at[0] + climbs[1] * at[1];
                let under = (0..60)
                    .map(|k| on + 0.05 * f64::from(k))
                    .find(|z| big.free(DVec3::new(at[0], at[1], *z)) < 0.0)?;
                let (low, high) = (on - 0.35, under + 0.12);
                let wide = 0.42 + 0.20 * lot(930 + i);
                fallen.push(Fallen {
                    mid: DVec3::new(at[0], at[1], 0.5 * (low + high)),
                    ways: DMat3::from_rotation_z(6.0 * lot(940 + i)),
                    half: DVec3::new(1.15 * wide, wide, 0.5 * (high - low)),
                    round: 0.4 * wide,
                    chips: 1,
                    seed: mix(seed ^ (950 + i)),
                });
                feet.push(at);
            }
            // Its weight lies between them, by as much as it may be shaken.
            if tall::steady(&feet, big.mid.z - ground - 0.6) < tall::STEADY {
                return None;
            }
            let stone = big;
            fallen.push(stone);
        }
        // The uppermost bed of a shoulder may reach out over the hill, where
        // what lay under it has come away.
        if tall == Some(Tall::Shoulder) {
            for (i, mass) in masses.iter().enumerate() {
                let k = 2600 + 20 * i as u64;
                if lot(k) < 0.45 {
                    continue;
                }
                fallen.extend(tall::tongue(
                    mass,
                    &make,
                    downhill,
                    down[downhill],
                    mix(seed ^ k),
                ));
            }
        }
        // On the top of a pile the uppermost block may have worn loose from
        // those under it.
        for (i, mass) in masses.iter().enumerate() {
            let k = 2000 + 60 * i as u64;
            let loose = match tall {
                Some(Tall::Tor | Tall::Lone) => 0.75,
                Some(_) => 0.25,
                None if make.kind == Kind::Granite && mass.high > 2.0 => 0.35,
                None => 0.0,
            };
            if lot(k) >= loose {
                continue;
            }
            let mut best: Option<(Fallen, f64)> = None;
            for j in 0..3 {
                let k = k + 1 + 8 * j;
                let half = (0.09 * mass.high + 0.55) * (0.8 + 0.6 * lot(k));
                let at = [0, 1].map(|d| {
                    mass.at[d] + 0.55 * mass.half[d] * (2.0 * lot(k + 1 + d as u64) - 1.0)
                });
                let stone = Fallen {
                    mid: DVec3::new(at[0], at[1], mass.ground + mass.high + 2.5 * half),
                    ways: DMat3::from_rotation_z(6.0 * lot(k + 3))
                        * DMat3::from_rotation_x(0.6 * (lot(k + 4) - 0.5)),
                    half: half * DVec3::new(1.0 + 0.5 * lot(k + 5), 0.9, 0.7 + 0.4 * lot(k + 6)),
                    round: (0.4 * make.round + 0.25 * half).min(0.6 * half),
                    chips: 3,
                    seed: mix(seed ^ k),
                };
                let Some((stone, steady)) = tall::rests(stone, |p| mass.free(&make, p).0) else {
                    continue;
                };
                // (On its top, not somewhere down its side.)
                if stone.mid.z > mass.ground + 0.6 * mass.high
                    && best.as_ref().is_none_or(|b| steady < b.1)
                {
                    best = Some((stone, steady));
                }
            }
            fallen.extend(best.map(|b| b.0));
        }
        let largest = if under_wall {
            0.55 * HIGHEST
        } else {
            (0.55 * great).max(LEAST)
        };
        let many = if under_wall {
            here.wall * (5.0 + 10.0 * lot(2))
        } else {
            masses.len() as f64 * (0.6 + 2.2 * lot(2)) * (1.0 + here.frost)
        } as u64;
        for i in 0..many {
            let k = 3000 + 20 * i;
            let high = of_size(lot(k), LEAST, largest.max(LEAST + 0.1));
            let half = DVec3::new(
                0.5 * high * (0.8 + 1.0 * lot(k + 1)),
                0.5 * high * (0.7 + 0.6 * lot(k + 2)),
                0.58 * high,
            );
            let at = if let Some(m) = masses.get(i as usize % masses.len().max(1)) {
                // All round it on the level, below it on a slope.
                let turn = libm::atan2(down[1], down[0])
                    + (lot(k + 3) - 0.5) * std::f64::consts::TAU * (1.0 - 0.8 * steep);
                let way = [libm::cos(turn), libm::sin(turn)];
                let edge = [0, 1]
                    .map(|d| m.half[d] / way[d].abs().max(1.0e-3))
                    .into_iter()
                    .fold(f64::MAX, f64::min);
                let far = edge + half.x + 0.2 + high * 1.6 * lot(k + 4);
                [0, 1].map(|d| m.at[d] + way[d] * far)
            } else {
                [lot(k + 3), lot(k + 4)].map(|l| (2.0 * l - 1.0) * 0.8 * here.half)
            };
            let Some((ground, climbs)) = holds(at, 0.75) else {
                continue;
            };
            // It lies on a side, as the ground does, and a little askew.
            let turn = std::f64::consts::TAU * lot(k + 5);
            let tilt = [lot(k + 6), lot(k + 7)].map(|l| 0.5 * (l - 0.5));
            let (mid, lies) = Fallen::lying(at, ground, half, tilt, turn);
            let slope = DVec3::new(-climbs[0], -climbs[1], 1.0).normalize();
            let on = glam::DQuat::from_rotation_arc(DVec3::Z, slope);
            let stone = Fallen {
                mid,
                ways: DMat3::from_quat(on) * lies,
                half,
                round: (0.6 * make.round + 0.04 * high).min(0.4 * high),
                chips: 5,
                seed: mix(seed ^ k),
            };
            if clear(&stone, &masses, &fallen, 0.12) {
                fallen.push(stone);
            }
        }
        if masses.is_empty() && fallen.is_empty() {
            return None;
        }
        let (low, high) = boxed_in(&masses, &fallen);
        let rim = DVec3::new(1.2, 1.2, 0.0);
        Some(Outcrop {
            id,
            tall,
            middle,
            ways,
            radius: self.radius,
            make,
            masses,
            fallen,
            low: low - rim - DVec3::Z * ROOT,
            high: high + rim + DVec3::Z * 0.8,
            rain: here.rain,
            warmth: here.warmth,
            frost: here.frost,
        })
    }

    /// Cuts an outcrop from its rock, lets the weather at it and gives it a
    /// skin, in cells so many metres wide: `FINE` is what one may touch, and
    /// only that is worn. `wind` is the one that blows most there, in m/s. Takes from a
    /// hundredth of a second to half a one: not for the thread that draws.
    pub fn raise(&self, plan: &Arc<Outcrop>, cell: f64, wind: DVec3) -> Raised {
        let o = &**plan;
        let long = o.high - o.low;
        let least = libm::cbrt(long.x * long.y * long.z / MOST);
        let fine = cell <= FINE;
        let cell = cell.max(least);
        let size = (long / cell).ceil().to_array().map(|n| n as usize + 2);
        let wall = Arc::new(Wall {
            id: o.id.0,
            corner: o.world(o.low),
            ways: o.ways,
            size,
            cell,
            foot: 0.0,
            high: long.z,
            shore: false,
            rib: None,
            age: 0,
            cave: None,
        });
        let [nx, ny, _] = size;
        let count = size.iter().product::<usize>();
        let place = |k: usize| {
            let at = [k % nx, k / nx % ny, k / nx / ny].map(|i| (i as f64 + 0.5) * cell);
            o.low + DVec3::from_array(at)
        };
        let ground: Vec<f64> = (0..nx * ny)
            .map(|k| {
                let to = crate::cube::unit(o.world(place(k)));
                self.height(to, 2.0 * cell).value
            })
            .collect();
        let rough = |p: DVec3, wide: f64, k: u64| {
            crate::noise::value(p / wide, derive(self.seed, Subsystem::Rock, 0xb030 + k))
        };
        // How far each cell is from the rock, as it was cut.
        let mut rock = vec![0.0f32; count];
        let mut crack = vec![0.0f32; count];
        for k in 0..count {
            let p = place(k);
            let (mut free, edge) = o.free(p);
            if free.abs() < 1.0 {
                free += o.make.rough * (rough(p, 1.6, 1) + 0.6 * rough(p, 0.75, 2));
            }
            rock[k] = free as f32;
            crack[k] = edge as f32;
        }
        let hard = hardness(o.make.kind);
        let index = |at: [f64; 3]| {
            let [x, y, z] = at.map(|m| (m / cell) as usize);
            (z * ny + y) * nx + x
        };
        // (The ground is in the block as well: it bears, it hides, and sand
        // flies over it. Nothing wears it here.)
        let mut block = Block::new(size, cell, |at| {
            let k = index(at);
            let earth = (ground[k % (nx * ny)] - (o.low.z + at[2])) / cell + 0.5;
            let stone = 0.5 - f64::from(rock[k]) / cell;
            let e = f64::from(crack[k]) / 0.2;
            Stuff {
                fills: earth.max(stone),
                hard: if stone > 0.0 { hard } else { 3.0 },
                // (No more than in a cliff: waves work at a crack with the
                // third power of it, and would saw a stack off at its foot.)
                weak: 1.0 + 1.0 * libm::exp(-e * e),
            }
        });
        let works = Works {
            pull: self.pull(),
            rain: o.rain,
            frost: o.frost,
            wind: [wind.dot(o.ways[0]), wind.dot(o.ways[1])],
            sea: o.make.sea.map(|s| s - o.low.z),
            loose: true,
            rolled: 0.0,
        };
        // (From afar it is only as it was cut. What lies loose touches at a
        // few points, which coarse cells would miss.)
        if fine {
            for _ in 0..3 {
                block.wear(&works, 1.0);
            }
            block.settle(self.pull());
        }
        let (center, points, triangles) = self.skin(&wall, &block);
        let (points, triangles) = self.dress(o, &wall, &rock, center, points, &triangles);
        // What is left for whoever walks into it is the rock alone.
        for (left, free) in block.left.iter_mut().zip(&rock) {
            *left = left.min((0.5 - free / cell as f32).clamp(0.0, 1.0));
        }
        Raised {
            plan: plan.clone(),
            fine,
            wall,
            block,
            center,
            points,
            triangles,
        }
    }

    /// Takes from a skin what is not rock but the ground beside it, and tells
    /// of the rest how much earth and green lie on it.
    fn dress(
        &self,
        o: &Outcrop,
        wall: &Wall,
        rock: &[f32],
        center: DVec3,
        mut points: Vec<SurfacePoint>,
        triangles: &[u16],
    ) -> (Vec<SurfacePoint>, Vec<u16>) {
        let [nx, ny, nz] = wall.size;
        let up = o.ways[2];
        // How much of the green it lets on: what is damp and not too cold.
        let green = ease(0.14, 0.42, o.rain) * ease(-8.0, 3.0, o.warmth);
        let stone: Vec<bool> = points
            .iter_mut()
            .map(|p| {
                let pos = center + glam::Vec3::from(p.offset).as_dvec3();
                let c = wall.cells(pos);
                let i = [0, 1, 2].map(|d| (c[d].max(0.0) as usize).min(wall.size[d] - 1));
                let free = f64::from(rock[(i[2] * ny + i[1]) * nx + i[0]]);
                let is = free < 0.75 * wall.cell && i[2] < nz;
                let flat = glam::Vec3::from(p.normal).as_dvec3().dot(up);
                let at = o.local(pos);
                let patchy = crate::noise::value(at / 2.3, o.make.seed ^ 0x71);
                let lies = green * ease(0.80, 0.96, flat) * ease(-0.25, 0.30, patchy);
                // From 1, all as the ground is by its slope, to 1.4, where
                // it is bare whatever its slope (`strata` in `planet.wgsl`).
                p.parent_offset[1] = (1.4 - 0.4 * lies) as f32;
                if !is {
                    // Its lowest edge goes into the ground beside it.
                    let sunk = pos - up * (0.6 * wall.cell);
                    p.offset = (sunk - center).as_vec3().to_array();
                }
                is
            })
            .collect();
        let mut number = vec![u16::MAX; points.len()];
        let mut kept = Vec::new();
        let mut list = Vec::with_capacity(triangles.len() / 2);
        for t in triangles.chunks_exact(3) {
            if !t.iter().any(|i| stone[usize::from(*i)]) {
                continue;
            }
            for i in t {
                let n = &mut number[usize::from(*i)];
                if *n == u16::MAX {
                    *n = kept.len() as u16;
                    kept.push(points[usize::from(*i)]);
                }
                list.push(*n);
            }
        }
        if kept.is_empty() {
            return (vec![SurfacePoint::speck()], vec![0, 0, 0]);
        }
        (kept, list)
    }
}

/// Which cracks of a mass have opened, by its size.
fn cuts(half: [f64; 2], high: f64, make: &Make, seed: u64) -> Vec<Cut> {
    let lot = lots(seed ^ 0xc075);
    // To the nearest crack across that way.
    let crack = |way: usize, at: f64| {
        if make.kind == Kind::Basalt {
            return at;
        }
        let w = half[1 - way];
        let (_, a, b) = between(at + w, make.apart, seed ^ CRACKS[1 - way]);
        let near = if at + w - a < b - at - w {
            a - w
        } else {
            b - w
        };
        if near.abs() < half[1 - way] - 0.6 {
            near
        } else {
            at
        }
    };
    let mut out: Vec<Cut> = Vec::new();
    let long = usize::from(half[1] > half[0]);
    let far = half.map(|h| h + 3.0);
    // Right through: across the longer way first, then along it.
    let through = |way: usize, at: f64, wide: f64| Cut {
        way,
        at,
        wide,
        from: -far[way],
        to: far[way],
        roof: None,
    };
    if half[long] > 3.2 && lot(1) < 0.8 {
        let n = 1 + usize::from(half[long] > 6.0) + usize::from(half[long] > 8.5);
        for i in 0..n {
            let k = 10 + 4 * i as u64;
            let step = 2.0 * half[long] / (n as f64 + 1.0);
            let at = -half[long] + step * (i as f64 + 1.0) + 0.3 * step * (lot(k) - 0.5);
            let at = crack(1 - long, at);
            out.push(through(1 - long, at, 1.05 + 0.75 * lot(k + 1)));
        }
        if half[1 - long] > 3.0 && lot(2) < 0.7 {
            let at = 0.5 * half[1 - long] * (lot(3) - 0.5);
            out.push(through(long, crack(long, at), 1.05 + 0.5 * lot(4)));
        }
    }
    // From one side in, and no further.
    for i in 0..2u64 {
        let k = 40 + 10 * i;
        let way = (lot(k) * 2.0) as usize;
        let deep = 1.3 + 2.2 * lot(k + 1);
        if high < 1.5 || half[way] * 2.0 < deep + 1.2 || half[1 - way] < 1.7 || lot(k + 2) > 0.55 {
            continue;
        }
        let wide = (1.3 + 1.6 * lot(k + 3)).min(half[1 - way]);
        let at = (half[1 - way] - 0.5 * wide - 0.6).max(0.0) * (2.0 * lot(k + 4) - 1.0);
        let h = half[way];
        let (from, to) = if lot(k + 5) < 0.5 {
            (-h - 3.0, -h + deep)
        } else {
            (h - deep, h + 3.0)
        };
        // A roof only where enough rock lies over it for so wide a hole.
        let roof = 1.5 + 0.7 * lot(k + 6);
        let roof = (high * 0.72 - roof > 0.45 * wide).then_some(roof);
        out.push(Cut {
            way,
            at,
            wide,
            from,
            to,
            roof,
        });
    }
    out
}

/// Where waves have worked through a stack along a crack: from the sea floor
/// to some metres above the sea, as much as its roof bears.
fn worn_through(half: [f64; 2], high: f64, ground: f64, make: &Make, seed: u64) -> Vec<Cut> {
    let lot = lots(seed ^ 0x5ea);
    // Through its thinner side.
    let way = usize::from(half[1] < half[0]);
    let wide = (2.0 + 2.6 * lot(1)).min(0.8 * half[1 - way]);
    let roof = -ground + 2.5 + 4.0 * lot(2);
    let over = high * 0.7 - roof;
    let lip = crate::steady::Lip {
        juts: 0.5 * wide,
        thick: over.max(0.1),
        hard: hardness(make.kind),
        wet: 1.0,
        bears: 0.0,
        wind: 30.0,
    };
    if lot(3) > 0.65 || over < 1.5 || crate::steady::lip(&lip, make.pull) < 2.0 {
        return Vec::new();
    }
    let at = 0.35 * half[1 - way] * (2.0 * lot(4) - 1.0);
    vec![Cut {
        way,
        at,
        wide,
        from: -half[way] - 3.0,
        to: half[way] + 3.0,
        roof: Some(roof),
    }]
}

/// A block that has come down in a gap of a mass and is held by both its
/// walls: let down from the top until it touches.
fn jammed(mass: &Mass, make: &Make, seed: u64) -> Option<Fallen> {
    let lot = lots(seed);
    let cut = mass
        .cuts
        .iter()
        .find(|c| c.roof.is_none() && c.to - c.from > 2.0 * mass.half[c.way])?;
    let half = 0.5 * cut.wide * (1.12 + 0.30 * lot(1));
    let along = 1.2 * mass.half[cut.way] * (lot(2) - 0.5);
    let mut at = [0.0; 2];
    at[cut.way] = mass.at[cut.way] + along;
    at[1 - cut.way] = mass.at[1 - cut.way] + cut.at + 0.22 * libm::sin(along * 0.9 + 7.0 * cut.at);
    let ground = mass.over([at[0] - mass.at[0], at[1] - mass.at[1]]);
    let mut z = mass.high;
    while z > half + 0.9 {
        let mid = DVec3::new(at[0], at[1], ground + z);
        if mass.free(make, mid).0 < half {
            // Held only if walls stand up to its middle on both sides.
            let beside = |way: f64| {
                let mut p = mid;
                p[1 - cut.way] += way * (half + 0.45);
                mass.free(make, p).0 < 0.0
            };
            return (beside(1.0) && beside(-1.0)).then(|| Fallen {
                mid,
                ways: DMat3::from_rotation_z(6.0 * lot(3)) * DMat3::from_rotation_x(lot(4)),
                half: DVec3::new(1.12, 1.0, 1.05) * half,
                round: 0.62 * half,
                chips: 2,
                seed,
            });
        }
        z -= 0.05;
    }
    None
}

/// A slab that stood beside a mass and has tipped over towards it: turned
/// about its foot until it lies against rock.
fn leant(mass: &Mass, masses: &[Mass], make: &Make, seed: u64) -> Option<Fallen> {
    let lot = lots(seed);
    if mass.high < 1.9 {
        return None;
    }
    let side = (lot(1) * 3.99) as usize;
    let (d, way) = (side % 2, if side < 2 { 1.0 } else { -1.0 });
    let half = DVec3::new(
        (0.40 + 0.45 * lot(2)) * mass.half[1 - d].min(2.4),
        0.16 + 0.05 * mass.high,
        0.5 * mass.high * (0.85 + 0.35 * lot(3)),
    );
    let mut foot = [0.0; 2];
    foot[d] = mass.at[d] + way * (mass.half[d] + 0.45 * mass.high * (0.75 + 0.5 * lot(4)));
    foot[1 - d] = mass.at[1 - d] + (mass.half[1 - d] - half.x).max(0.0) * (2.0 * lot(5) - 1.0);
    let ground = mass.over([foot[0] - mass.at[0], foot[1] - mass.at[1]]);
    let foot = DVec3::new(foot[0], foot[1], ground - 0.25);
    // Its breadth lies along the wall, its flat side towards it.
    let (mut broad, mut to) = (DVec3::ZERO, DVec3::ZERO);
    broad[1 - d] = 1.0;
    to[d] = -way;
    for step in 0..26 {
        // Degrees from upright.
        let tips = (6.0 + 2.0 * f64::from(step)).to_radians();
        let long = DVec3::Z * libm::cos(tips) + to * libm::sin(tips);
        let thin = broad.cross(long);
        let stone = Fallen {
            mid: foot + long * half.z,
            ways: DMat3::from_cols(broad, long.cross(broad), long),
            half,
            chips: 1,
            seed,
            round: 0.10 + 0.25 * make.round.min(half.y),
        };
        debug_assert!(thin.is_finite());
        let meets = stone
            .skin()
            .filter(|p| masses.iter().any(|m| m.free(make, *p).0 < 0.0))
            .count();
        if meets > 0 {
            // It leans as a ladder does: too upright it is no lean-to, too
            // flat its foot would slide away.
            return (18.0..52.0).contains(&tips.to_degrees()).then_some(stone);
        }
    }
    None
}

mod afar;
mod by_falls;
mod tall;
#[cfg(test)]
mod tests;

pub use afar::{Afar, Cutting, Sort};
pub use tall::Tall;
