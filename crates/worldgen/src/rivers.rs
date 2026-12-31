//! Rivers: fresh water that rises on high ground and runs down to the sea.
//!
//! Which way every piece of land drains, and how much passes there, is
//! worked out once for the whole world (`drainage.rs`). From that this file
//! makes the rivers themselves:
//!
//! 1. A **river** begins where enough water has gathered, and follows the
//!    drainage to the sea. On its way it is laid through the lowest ground
//!    near it.
//! 2. Its **water stands at a level that only ever falls** on the way down.
//!    That is the one rule nothing here may break.
//! 3. Its **size follows from how much it carries**: how wide, how deep, how
//!    fast (Leopold and Maddock, 1953; see `docs/research/rivers.md`).
//! 4. The **land is cut to fit it**: a bed, banks, a level floor beside it,
//!    and the slopes of a valley up to the ground as it was.
//!
//! ## Rock
//!
//! Before its level is set a river cuts its bed down, by the law that is used
//! for this everywhere: as fast as the rock is soft, the water much and the
//! way steep. So a river in soft country lies deep in a wide valley, and one
//! that crosses hard rock hangs in a gorge with fast water. What it cuts out
//! goes down with it, colours it, and is laid down where it runs slower;
//! what was cut is what was laid down and what reached the sea.
//!
//! ## Wind
//!
//! How much water there is hangs on the wind: ranges that stand in its way
//! take the rain (`drainage.rs`). And in dry country it takes the sand that
//! rivers lay down and builds dunes of it (`sands.rs`).
//!
//! ## Gravity
//!
//! How wide, how deep and how fast a river is follows from the pull: its
//! weight along the slope against the drag of its bed ([`Size::of`]). Where
//! the way is steep and the rock hard it does not run down evenly but falls
//! from step to step ([`stairs`]).
//!
//! ## Still water
//!
//! A hollow on its way a river fills: a lake (`rivers/lakes.rs`). On the
//! level floors beside slow rivers the ground lies little over the water or
//! under it: old arms and marsh. The small water that feeds the rivers is in
//! `rivers/creeks.rs`.
//!
//! For any point of the ground [`Rivers::carve`] gives the land with its
//! rivers cut in, and the water there: how deep, and how it runs. Nothing
//! is simulated while one plays.

mod creeks;
pub(crate) use creeks::only_rivers;
/// Metres between points of ground from which brooks are not shown.
pub(crate) const BROOKS_SEEN: f64 = 40.0;
pub(crate) mod handy;
pub(crate) mod kept;
mod lakes;

use crate::erosion::{cuts, side_of};
pub use kept::{keep_in, numbers as kept_numbers};
pub use lakes::Lake;

use crate::cube::{Face, PatchId};
use crate::drainage::{Drainage, NOWHERE};
use crate::field::Field;
use crate::gravity::Pull;
use crate::noise::gradient;
use crate::seed::{Subsystem, derive};
use crate::terrain::Planet;
use glam::DVec3;
pub(crate) use handy::Handy;
use std::collections::HashMap;
use std::sync::Arc;

/// The level of the cube on whose cells the drainage is worked out: on a
/// planet as large as Earth, 20 km across.
const LEVEL: u8 = 9;
/// Metres of water that run off in a year where it is as wet as can be.
/// A stand-in: rain has no measure in this world yet. Rain there is taken
/// as 2 m a year, of which a little under half runs off.
const RUNS_OFF: f64 = 0.9;
const YEAR: f64 = 31_557_600.0;
/// Cubic metres a second from which a stream counts as a river here. Lesser
/// ones are to come.
const LEAST: f64 = 22.0;
/// Between two cells a river is laid through so many places more.
const STEPS: usize = 8;
/// Metres to either side within which a river can change the ground.
pub const REACH: f64 = 3000.0;
/// Metres that a river cuts through what stands in its way, at the most.
/// Where that is not enough, the water stands higher than the ground lay.
const CUTS: f64 = 800.0;
/// Years for which the rivers have cut at the land as it lies now.
const YEARS: f64 = 200_000.0;
/// Metres a year that a cubic metre a second cuts on a slope of one, in rock
/// of middling hardness (the law takes the root of the water). A stand-in of
/// the right size: in rock like this a river of 100 m3/s that falls 5 m in a
/// kilometre cuts some 0.2 mm a year.
const CUTTING: f64 = 4.0e-3;
/// Metres that a river falls in each metre, at the least.
const FALLS: f64 = 2.0e-5;

/// A place on a river.
#[derive(Clone, Copy, Debug)]
struct Knot {
    at: DVec3,
    /// Metres over the sea at which its water stands.
    level: f64,
    /// Cubic metres a second.
    flow: f64,
    /// The place its water comes from, the greater if there are two, and
    /// the place it goes to; its own number at a spring and at the sea.
    up: u32,
    down: u32,
    /// How the country is that it runs through.
    here: Country,
    /// The lowest its water may ever stand and still run to the sea.
    least: f64,
    /// Whether it lies under a lake.
    lake: bool,
}

/// What a river has to do with where it runs, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Country {
    /// How hard the rock is that it cuts.
    hard: f64,
    /// How much silt the water carries.
    mud: f64,
    /// How much of what it carried it has laid down here.
    laid: f64,
    /// How dry the land beside it is.
    dry: f64,
}

impl Country {
    fn mixed(self, with: Country, share: f64) -> Country {
        let m = |a: f64, b: f64| a + (b - a) * share;
        Country {
            hard: m(self.hard, with.hard),
            mud: m(self.mud, with.mud),
            laid: m(self.laid, with.laid),
            dry: m(self.dry, with.dry),
        }
    }
}

/// How wide and how deep a river is that carries so much, and how fast it
/// runs. The three multiplied give back what it carries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub wide: f64,
    pub deep: f64,
    pub fast: f64,
}

impl Size {
    /// From cubic metres a second, on a slope of so many metres a metre, in
    /// country and under a pull.
    ///
    /// Depth and speed keep a balance: water runs just so fast that the drag
    /// of its bed holds the weight of it that pulls it down the slope
    /// ([`Pull::rushes`]). Of the width there is no such law, for it is the
    /// banks that give way: a river wears its bed until the water can just
    /// no longer move what lies on it. Coarse stuff from hard rock keeps it
    /// narrow and deep; sand lets it spread (Parker and others, 2007). On a
    /// steep way it cuts itself in narrow (Finnegan and others, 2005).
    fn of(flow: f64, slope: f64, here: &Country, pull: Pull) -> Self {
        let flow = flow.max(0.01);
        let slope = slope.max(FALLS);
        let g = pull.get().max(0.01);
        // Metres across that a grain of its bed is: from sand to boulders.
        let grain = 0.0006 * 10.0f64.powf(2.4 * here.hard) * (1.0 - 0.7 * here.laid);
        let against = flow / ((g * grain).sqrt() * grain * grain);
        let wide = 4.63 * against.powf(0.0667) * flow.powf(0.4) / g.powf(0.2)
            * (slope / 0.002).powf(-3.0 / 16.0).clamp(0.45, 1.3)
            * (1.0 + 0.7 * braids(flow, slope, here));
        // flow = wide x deep x speed, and speed goes with the root of deep.
        let one = pull.rushes(1.0, slope);
        let deep = (flow / (wide * one)).powf(2.0 / 3.0);
        Self {
            wide,
            deep,
            fast: flow / (wide * deep),
        }
    }
}

/// Metres a second that a river runs which carries so much, on such a slope,
/// in middling country.
pub fn speed_of(flow: f64, slope: f64, pull: Pull) -> f64 {
    let here = Country {
        hard: 0.4,
        ..Country::default()
    };
    Size::of(flow, slope, &here, pull).fast
}

/// How much a river parts round bars and islands, from 0 to 1: where it is
/// too steep for so much water to keep to one bed (Leopold and Wolman,
/// 1957), and where it lays down more than it can carry on. Not in hard rock.
fn braids(flow: f64, slope: f64, here: &Country) -> f64 {
    let steep = slope / (0.0125 * flow.max(1.0).powf(-0.44));
    let parts =
        ((steep - 0.6) / 1.2).clamp(0.0, 1.0) * (1.0 - ((slope - 0.02) / 0.03).clamp(0.0, 1.0));
    let hemmed = ((here.hard - 0.45) / 0.25).clamp(0.0, 1.0);
    (parts.max(0.8 * here.laid) * (1.0 - hemmed)).clamp(0.0, 1.0)
}

/// Metres of a step, on the average: they are uneven, some 35 to 110 m.
const HIGH: f64 = 64.0;

/// Where on its steps a steep way is: see [`stairs`].
#[derive(Clone, Copy, Debug)]
struct Near {
    /// Metres of way to the next edge, and since the last foot.
    before: f64,
    past: f64,
    /// Metres that the water has come down from the edge above it, if it is
    /// falling; and how much of a step there is, from 0 to 1.
    fell: Option<f64>,
    steep: f64,
}

fn near_steps(level: f64, slope: f64, hard: f64, over: f64) -> Near {
    let steep = stepped(slope, hard);
    let on = (level + 21.0 * (level / 47.0).sin()) / HIGH;
    let part = on - on.floor();
    let edge = (over * slope / HIGH).clamp(0.004, 0.5);
    let way = HIGH / slope.max(1.0e-3);
    Near {
        // (Counted from the top: a way comes to a step's edge as its own part
        // of the measure runs out.)
        before: part * way,
        past: (1.0 - edge - part).max(0.0) * way,
        fell: (part >= 1.0 - edge).then(|| (1.0 - part) / edge * 0.9 * HIGH),
        steep,
    }
}

/// How fast water goes at a place of its way, given how it would without any
/// step. It is one and the same water: before an edge it gathers speed until
/// it goes over as fast as `falling_water.rs` lets it go; falling it is as fast
/// as so much of a fall makes it; and from the foot it shoots on and is
/// calmed over some tens of metres. So nothing that it carries jumps.
fn with_steps(fast: f64, near: &Near, over_each: f64, pull: f64) -> f64 {
    let leaves = crate::falling_water::leaves(over_each, pull).max(fast);
    let own = match near.fell {
        // (Air and rock hold it: no more than some 32 m/s.)
        Some(fell) => (leaves * leaves + 2.0 * pull * fell).sqrt().min(32.0),
        None => {
            let gathers = libm::exp(-near.before / 9.0);
            // What comes down gives most of its speed to the pool.
            let shoots = 0.32 * (2.0 * pull * 0.9 * HIGH).sqrt() * libm::exp(-near.past / 26.0);
            (fast + (leaves - fast) * gathers).max(fast + shoots.min(9.0))
        }
    };
    fast + (own - fast) * near.steep
}

/// How much a way falls in steps, from 0 to 1: where it is steep and its rock
/// is hard.
fn stepped(slope: f64, hard: f64) -> f64 {
    ((slope - 0.03) / 0.04).clamp(0.0, 1.0) * ((hard - 0.3) / 0.2).clamp(0.0, 1.0)
}

/// Metres that a great fall has eaten back in its middle, where the most water
/// goes, before its banks: so its edge is a horseshoe. Small ones run
/// straight across. `share`: how far aside, from 0 in the middle to 1 at the
/// bank; `half`: metres from the middle to a bank.
fn eaten_back(flow: f64, half: f64, share: f64) -> f64 {
    let great = ((flow - 120.0) / 900.0).clamp(0.0, 1.0);
    let aside = (1.0 - share * share).max(0.0);
    0.9 * great * half * aside * aside
}

/// Where a river comes down steeply over hard rock the beds hold it up, and
/// it wears back what lies under them: so it falls from step to step, with
/// quiet water between. From the level at which it would stand on an even
/// way, and how that falls: the level on the steps, and how many times
/// faster or slower it falls there. Every level is asked by itself, so two
/// stretches agree where they meet. Last comes, from 0 to 1, how much the
/// water that came down has dug itself a pool there.
///
/// `over` is the metres of its way in which it falls: few in the river, more
/// away from it, where rubble and rain have laid the cliff back.
fn stairs(level: f64, slope: f64, hard: f64, over: f64) -> (f64, f64, f64) {
    let steep = stepped(slope, hard);
    if steep <= 0.0 {
        return (level, 1.0, 0.0);
    }
    let on = level + 21.0 * (level / 47.0).sin();
    let turns = 1.0 + 21.0 / 47.0 * (level / 47.0).cos();
    let n = (on / HIGH).floor();
    let part = on / HIGH - n;
    // Of its way it takes a few metres to fall, however long the way is.
    let edge = (over * slope / HIGH).clamp(0.004, 0.5);
    let (fallen, change) = if part < 1.0 - edge {
        (0.10 * part / (1.0 - edge), 0.10 / (1.0 - edge))
    } else {
        (0.10 + 0.90 * (part - 1.0 + edge) / edge, 0.90 / edge)
    };
    // The pool lies in the first fifty metres below the foot.
    let past = (1.0 - edge - part) * HIGH / slope / 50.0;
    let pool = if (0.0..1.0).contains(&past) {
        (std::f64::consts::PI * past).sin().powi(2)
    } else {
        0.0
    };
    // Back from the uneven measure to metres.
    let mut own = level;
    let to = (n + fallen) * HIGH;
    for _ in 0..6 {
        let off = own + 21.0 * (own / 47.0).sin() - to;
        own -= off / (1.0 + 21.0 / 47.0 * (own / 47.0).cos());
    }
    let back = turns / (1.0 + 21.0 / 47.0 * (own / 47.0).cos());
    (
        level + (own - level) * steep,
        1.0 + (change * back - 1.0) * steep,
        pool * steep,
    )
}

/// The water at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Water {
    /// Metres of water over the ground; below nought, how far the ground
    /// stands out of it.
    pub deep: f64,
    /// Which way it runs, and how fast in metres a second.
    pub runs: DVec3,
    /// Metres that it falls in each metre of its way.
    pub slope: f64,
    /// How much silt it carries, from 0, clear, to 1, thick.
    pub mud: f64,
    /// Metres from bank to bank; nought for a lake.
    pub wide: f64,
    /// How much it is falling just there, from 0 to 1.
    pub falls: f64,
    /// Where it is a lake: metres over the sea at which it stands. (Then
    /// `deep` is only told once the ground is made.)
    pub lake: Option<f64>,
}

/// Water that falls at one go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    /// Where its foot is, and how many metres over the sea.
    pub at: DVec3,
    pub foot: f64,
    /// Metres that it falls.
    pub tall: f64,
    /// Cubic metres a second.
    pub flow: f64,
}

pub struct Rivers {
    radius: f64,
    seed: u64,
    pull: Pull,
    /// What was cut out of the land, what of it was laid down on the way,
    /// and what reached the sea, in cubic kilometres.
    pub moved: [f64; 3],
    knots: Vec<Knot>,
    /// For each cell of [`GRID`] near a river, the knots whose stretch
    /// of river may reach it: where they begin in `near`, and how many.
    cells: HashMap<u32, (u32, u32)>,
    near: Vec<u32>,
    lakes: Vec<Lake>,
    shores: HashMap<u32, lakes::Shore>,
    creeks: creeks::Creeks,
    /// The steep stretches that have been asked for so far.
    steep: Handy<u32, [f64; 17]>,
    held: Handy<u32, [f64; HELD + 1]>,
    /// For small cells that were looked at from near, the stretches that
    /// pass them.
    passing: Handy<u32, Vec<Curve>>,
}

type Stretches = Arc<Vec<Curve>>;

const GRID: u8 = LEVEL + 1;

fn cell_of(id: PatchId) -> u32 {
    let side = 1usize << id.level;
    let face = Face::ALL.iter().position(|f| *f == id.face).unwrap_or(0);
    (face * side * side + id.y as usize * side + id.x as usize) as u32
}

/// A number from 0 to 1 that belongs to a number.
fn lot(seed: u64, of: u64) -> f64 {
    (derive(seed, Subsystem::Rivers, of) >> 11) as f64 / (1u64 << 53) as f64
}

/// Works something out for many things on all cores, in their order.
fn on_all_cores<T: Sync, R: Send + Clone + Default>(
    of: &[T],
    f: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let mut out = vec![R::default(); of.len()];
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let share = of.len().div_ceil(workers).max(1);
    std::thread::scope(|scope| {
        for (part, from) in out.chunks_mut(share).zip(of.chunks(share)) {
            let f = &f;
            scope.spawn(move || {
                for (r, t) in part.iter_mut().zip(from) {
                    *r = f(t);
                }
            });
        }
    });
    out
}

impl Rivers {
    /// A world with no river yet.
    fn without_any(planet: &Planet) -> Self {
        let (seed, radius) = (planet.seed, planet.radius);
        Self {
            radius,
            seed,
            pull: planet.pull(),
            moved: [0.0; 3],
            knots: Vec::new(),
            cells: HashMap::new(),
            near: Vec::new(),
            lakes: Vec::new(),
            shores: HashMap::new(),
            creeks: Default::default(),
            steep: Handy::of(60_000),
            held: Handy::of(60_000),
            passing: Handy::of(3_000),
        }
    }

    /// Lays the rivers of a world on its land as it was before them.
    pub fn new(planet: &Planet, drainage: &Drainage) -> Self {
        let (seed, radius) = (planet.seed, planet.radius);
        let ground = |d: DVec3, spacing: f64| planet.unwatered(d, spacing).value;
        let side = 1usize << LEVEL;
        let middle = |cell: usize| {
            PatchId {
                face: Face::ALL[cell / (side * side)],
                level: LEVEL,
                x: (cell % side) as u32,
                y: (cell / side % side) as u32,
            }
            .direction(1, 1, 2)
        };
        let wide = std::f64::consts::FRAC_PI_2 * radius / side as f64;
        // What the rain of the wettest cell gives, in cubic metres a second.
        let unit = wide * wide * RUNS_OFF / YEAR;
        let carries = |cell: usize| f64::from(drainage.flow[cell]) * unit;

        // The cells that rivers pass, highest water first: so every river
        // is met before the one it runs into.
        let mut passed: Vec<u32> = (0..drainage.to.len())
            .filter(|&c| drainage.to[c] != NOWHERE && carries(c) >= LEAST)
            .map(|c| c as u32)
            .collect();
        passed.sort_by(|a, b| {
            let of = |c: &u32| drainage.filled[*c as usize];
            of(b).total_cmp(&of(a)).then(a.cmp(b))
        });

        // In its cell each river passes the lowest of a few places.
        let off = |at: DVec3, along: DVec3, by: f64| (at + along * (by / radius)).normalize();
        let axes = |at: DVec3| {
            let a = at.any_orthonormal_vector();
            (a, at.cross(a))
        };
        let lowest = |of: &[DVec3]| {
            of.iter()
                .map(|&d| (ground(d, 400.0), d))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap_or((0.0, DVec3::Y))
        };
        // How much the ground differs between a few places.
        let spread = |of: &[DVec3]| {
            let all = of.iter().map(|&d| ground(d, 400.0));
            let ends = all.fold((f64::MAX, f64::MIN), |e, h| (e.0.min(h), e.1.max(h)));
            ends.1 - ends.0
        };
        // In uneven country water does not stay where it was put: it goes on
        // down to the bottom of the valley there.
        let settled = |mut from: (f64, DVec3), uneven: f64| {
            if uneven < 70.0 {
                return from;
            }
            for far in [500.0, 350.0, 220.0] {
                let (a, b) = axes(from.1);
                let round: [DVec3; 6] = std::array::from_fn(|k| {
                    let turn = std::f64::consts::TAU * k as f64 / 6.0;
                    off(from.1, a * turn.cos() + b * turn.sin(), far)
                });
                let low = lowest(&round);
                if low.0 < from.0 {
                    from = low;
                }
            }
            from
        };
        let node = |cell: u32| {
            let at = middle(cell as usize);
            let (a, b) = axes(at);
            let mut of = vec![at];
            for k in 0..5u64 {
                let turn =
                    std::f64::consts::TAU * (k as f64 + lot(seed, u64::from(cell) * 8)) / 5.0;
                let far = wide * (0.18 + 0.14 * lot(seed, u64::from(cell) * 8 + 1 + k));
                of.push(off(at, a * turn.cos() + b * turn.sin(), far));
            }
            settled(lowest(&of), spread(&of))
        };
        let clock = std::time::Instant::now();
        let told = |what: &str| {
            if cfg!(test) {
                println!("  {what} by {:.1} s", clock.elapsed().as_secs_f64());
            }
        };
        let nodes = on_all_cores(&passed, |&cell| node(cell));
        told("cells");

        let mut knots: Vec<Knot> = Vec::new();
        // The ground at each knot as it was.
        let mut lies: Vec<f64> = Vec::new();
        let mut own: HashMap<u32, u32> = HashMap::with_capacity(passed.len());
        for (&cell, &(low, at)) in passed.iter().zip(&nodes) {
            let k = knots.len() as u32;
            own.insert(cell, k);
            lies.push(low);
            knots.push(Knot {
                at,
                level: 0.0,
                flow: carries(cell as usize),
                up: k,
                down: k,
                here: Country::default(),
                least: 0.0,
                lake: false,
            });
        }
        // Where a river meets the sea it goes on into the sea's cell.
        let mut mouths: HashMap<u32, u32> = HashMap::new();
        let mut stretches: Vec<(u32, u32, f64)> = Vec::new();
        for &cell in &passed {
            let to = drainage.to[cell as usize];
            let end = *own.get(&to).unwrap_or(&NOWHERE);
            let end = if end != NOWHERE {
                end
            } else {
                *mouths.entry(to).or_insert_with(|| {
                    let k = knots.len() as u32;
                    lies.push(-50.0);
                    knots.push(Knot {
                        at: middle(to as usize),
                        level: 0.0,
                        flow: 0.0,
                        up: k,
                        down: k,
                        here: Country::default(),
                        least: 0.0,
                        lake: false,
                    });
                    k
                })
            };
            let flow = knots[own[&cell] as usize].flow;
            knots[end as usize].flow = knots[end as usize].flow.max(flow);
            stretches.push((own[&cell], end, flow));
        }

        // Between two cells: places in turn, each the lowest of three that
        // lie side by side across the way.
        let between = on_all_cores(&stretches, |&(from, to, _)| {
            let (a, b) = (knots[from as usize].at, knots[to as usize].at);
            let along = (b - a).normalize();
            let long = (b - a).length() * radius;
            let mut places = Vec::with_capacity(STEPS - 1);
            // The bend of the whole stretch, and of its parts.
            let bend = (lot(seed, u64::from(from) * 16 + 9) - 0.5) * 0.30 * long;
            let mut aside = 0.0;
            for s in 1..STEPS {
                let t = s as f64 / STEPS as f64;
                let line = a.lerp(b, t).normalize();
                let across = line.cross(along).normalize();
                let ends = (std::f64::consts::PI * t).sin();
                let sway = (lot(seed, u64::from(from) * 16 + s as u64) - 0.5) * 0.10 * long;
                let here = 0.5 * aside + 0.5 * bend * ends + sway * ends.sqrt();
                let step = 0.055 * long * ends.sqrt();
                let of = [here - step, here, here + step];
                let of = of.map(|by| (ground(off(line, across, by), 400.0), by));
                let best = of
                    .into_iter()
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .unwrap_or((0.0, here));
                let most = of.iter().map(|o| o.0).fold(f64::MIN, f64::max);
                aside = best.1;
                places.push(settled((best.0, off(line, across, best.1)), most - best.0));
            }
            places
        });
        told("between");
        for (&(from, to, flow), places) in stretches.iter().zip(&between) {
            let mut last = from;
            for &(low, at) in places {
                let k = knots.len() as u32;
                lies.push(low);
                knots.push(Knot {
                    at,
                    level: 0.0,
                    flow,
                    up: last,
                    down: k,
                    here: Country::default(),
                    least: 0.0,
                    lake: false,
                });
                knots[last as usize].down = k;
                last = k;
            }
            knots[last as usize].down = to;
            // At a meeting the greater river is the one that goes on.
            let end = knots[to as usize].up;
            if end == to || knots[end as usize].flow < flow {
                knots[to as usize].up = last;
            }
        }

        let mut rivers = Self::without_any(planet);
        rivers.knots = knots;
        let lies = rivers.lowest_beside(&lies, &ground);
        told("beside");
        let rock = rivers.rock_there(planet, &lies);
        told("rock");
        rivers.set_levels(&lies, &rock, planet.pull());
        rivers.fill_hollows(&lies, &|d| ground(d, 600.0));
        told("lakes");
        rivers.carry_silt(&lies);
        rivers.note_where_they_run();
        told("notes");
        rivers
    }

    /// The knots from the springs down: every one after all that run into it.
    fn downstream(&self) -> Vec<u32> {
        let many = self.knots.len();
        let mut waits = vec![0u32; many];
        for (k, knot) in self.knots.iter().enumerate() {
            if knot.down as usize != k {
                waits[knot.down as usize] += 1;
            }
        }
        let mut order: Vec<u32> = (0..many as u32)
            .filter(|&k| waits[k as usize] == 0)
            .collect();
        let mut next = 0;
        while next < order.len() {
            let k = order[next];
            next += 1;
            let down = self.knots[k as usize].down;
            if down != k {
                waits[down as usize] -= 1;
                if waits[down as usize] == 0 {
                    order.push(down);
                }
            }
        }
        order
    }

    /// The lowest ground along each stretch of river and right beside it: a
    /// river that stood higher would run out over its bank there. Asked
    /// closely only where the country is uneven.
    fn lowest_beside(
        &self,
        lies: &[f64],
        ground: &(impl Fn(DVec3, f64) -> f64 + Sync),
    ) -> Vec<f64> {
        let all: Vec<u32> = (0..self.knots.len() as u32).collect();
        on_all_cores(&all, |&k| {
            let (own, knot) = (lies[k as usize], &self.knots[k as usize]);
            let uneven = [knot.up, knot.down]
                .iter()
                .any(|&n| (lies[n as usize] - own).abs() > 40.0);
            let Some(curve) = self.curve(k) else {
                return own;
            };
            if !uneven {
                return own;
            }
            let aside = 0.5 * Size::of(knot.flow, 0.005, &knot.here, self.pull).wide + 25.0;
            let mut low = own;
            for t in [0.15, 0.5, 0.85] {
                // The place on the ground that this place on it stands for.
                let on = curve.at(t).normalize();
                let at = self.unbent(on);
                let across = on.cross(curve.along(t)).normalize_or_zero();
                for by in [-aside, 0.0, aside] {
                    let d = (at + across * (by / self.radius)).normalize();
                    low = low.min(ground(d, 200.0));
                }
            }
            low
        })
    }

    /// How hard the rock is in which each knot's bed is cut, and how dry the
    /// land is beside it.
    fn rock_there(&self, planet: &Planet, lies: &[f64]) -> Vec<Country> {
        let all: Vec<usize> = (0..self.knots.len()).collect();
        on_all_cores(&all, |&k| {
            let at = self.knots[k].at.normalize();
            let beds = planet.beds(at, 400.0);
            // Of the pile it has to go through, not of one layer.
            let hard = [0.0, 25.0, 60.0, 110.0, 180.0]
                .iter()
                .map(|deep| beds.at(lies[k] - deep).hard)
                .sum::<f64>()
                / 5.0;
            let rain = planet.climate(at, lies[k] as f32).rain;
            Country {
                hard,
                dry: 1.0 - ((f64::from(rain) - 0.12) / 0.22).clamp(0.0, 1.0),
                ..Country::default()
            }
        })
    }

    /// Cuts the rivers down and sets how high their water stands: never
    /// higher than the ground beside it, nor than anywhere upstream.
    fn set_levels(&mut self, lies: &[f64], rock: &[Country], pull: Pull) {
        let order = self.downstream();
        assert_eq!(order.len(), self.knots.len(), "a river runs in a ring");
        let usual = Country {
            hard: 0.5,
            ..Country::default()
        };
        let bank = |flow: f64| 0.6 + 0.25 * Size::of(flow, 0.001, &usual, pull).deep;
        let far = |a: &Knot, b: &Knot| a.at.distance(b.at) * self.radius;

        // The cutting: metres a year = erodibility x root of the water x
        // slope. Taken in long steps of time from the sea up, each place by
        // what the one below it has become: so no step is too long (Braun
        // and Willett, 2013).
        let mut bed: Vec<f64> = lies.iter().map(|h| h.max(0.0)).collect();
        const TIMES: usize = 8;
        for _ in 0..TIMES {
            for &k in order.iter().rev() {
                let knot = &self.knots[k as usize];
                if knot.down == k {
                    bed[k as usize] = 0.0;
                    continue;
                }
                let below = bed[knot.down as usize];
                let gives = CUTTING * cuts(rock[k as usize].hard) * pull.against_earth();
                let share = gives * knot.flow.sqrt() * (YEARS / TIMES as f64)
                    / far(knot, &self.knots[knot.down as usize]).max(1.0);
                let own = &mut bed[k as usize];
                *own = own.min((*own + share * below) / (1.0 + share)).max(below);
            }
        }

        // From the sea up: how low it may lie at the least, for it can cut
        // only so deep, and must stand over what it runs down to.
        let mut least = vec![0.0f64; order.len()];
        let mut reaches = vec![0.0f64; order.len()];
        for &k in order.iter().rev() {
            let knot = &self.knots[k as usize];
            if knot.down != k {
                let down = &self.knots[knot.down as usize];
                least[k as usize] = (lies[k as usize] - bank(knot.flow) - CUTS)
                    .max(least[knot.down as usize] + far(knot, down) * FALLS);
                reaches[k as usize] = reaches[knot.down as usize] + far(knot, down) * FALLS;
            }
        }
        // From the springs down: as high as its cutting left it, but lower
        // than all that runs into it.
        let mut most = vec![f64::MAX; order.len()];
        for &k in &order {
            let knot = self.knots[k as usize];
            let level = if knot.down == k {
                0.0
            } else {
                (bed[k as usize].min(lies[k as usize]) - bank(knot.flow))
                    .min(most[k as usize])
                    .max(least[k as usize])
            };
            self.knots[k as usize].level = level;
            self.knots[k as usize].here = rock[k as usize];
            self.knots[k as usize].least = reaches[k as usize];
            if knot.down != k {
                let below = level - far(&knot, &self.knots[knot.down as usize]) * FALLS;
                let m = &mut most[knot.down as usize];
                *m = m.min(below);
            }
        }
    }

    /// Hands what was cut out of the land down the rivers. Each can carry so
    /// much, the more water and the steeper the more; what is over is laid
    /// down on its valley's floor.
    fn carry_silt(&mut self, lies: &[f64]) {
        let order = self.downstream();
        let mut load = vec![0.0f64; order.len()];
        let [mut cut, mut laid, mut sea] = [0.0f64; 3];
        for &k in &order {
            let knot = self.knots[k as usize];
            if knot.down == k {
                sea += load[k as usize];
                continue;
            }
            let down = self.knots[knot.down as usize];
            let far = knot.at.distance(down.at) * self.radius;
            let deep = (lies[k as usize] - knot.level).clamp(0.0, CUTS);
            let size = Size::of(knot.flow, 0.001, &knot.here, self.pull);
            // A valley's cross-section: its floor and its two sides.
            let own = far * deep * (size.wide + deep / side_of(knot.here.hard));
            cut += own;
            let has = load[k as usize] + own;
            // Cubic metres of silt a year that so much water can carry: it
            // goes with the water and the root of the slope.
            let slope = ((knot.level - down.level) / far.max(1.0)).max(FALLS);
            let can = knot.flow * YEAR * YEARS * 1.2e-5 * (slope / 0.0005).sqrt();
            // In a lake the water stands, and what it carried sinks.
            let left = if knot.lake {
                0.7 * has
            } else {
                (has - can).max(0.0) * (1.0 - (-far / 60_000.0).exp())
            };
            laid += left;
            load[knot.down as usize] += has - left;
            let here = &mut self.knots[k as usize].here;
            // Of the water that ran in that time, how much was silt: a clear
            // stream has a millionth or less. (Only what the great valleys
            // gave is counted, so all is some thirty times too little: a
            // hundred millionths stands for the thickest.)
            let share = (has - left) / (knot.flow * YEAR * YEARS);
            here.mud = ((share.max(1.0e-9).log10() + 6.0) / 2.0).clamp(0.0, 1.0);
            here.laid = (left / (far * 400.0 * size.wide.max(10.0)) * 40.0).clamp(0.0, 1.0);
        }
        self.moved = [cut, laid, sea].map(|m| m / 1.0e9);
    }

    /// Whether a river may change the ground there, as points so many
    /// metres apart show it.
    pub fn reach(&self, direction: DVec3, spacing: f64) -> bool {
        self.lake_at(direction).is_some()
            || (spacing <= 6000.0 && !self.about(direction).is_empty())
    }

    /// Notes for each cell of a grid which stretches of river may reach it.
    fn note_where_they_run(&mut self) {
        let knots: Vec<u32> = (0..self.knots.len() as u32).collect();
        let cells = on_all_cores(&knots, |&k| {
            let mut own: Vec<u32> = Vec::new();
            let Some(curve) = self.curve(k) else {
                return own;
            };
            let long =
                (curve.0[0].distance(curve.0[1]) + curve.0[1].distance(curve.0[2])) * self.radius;
            let many = (long / 2500.0).ceil().max(1.0) as usize;
            // Steps shorter than the narrowest cell, so that none is missed.
            for s in 0..=many {
                let at = curve.at(s as f64 / many as f64);
                let a = at.any_orthonormal_vector();
                let b = at.cross(a);
                for x in -1..=1 {
                    for z in -1..=1 {
                        let by = (a * f64::from(x) + b * f64::from(z)) * (REACH + 1500.0);
                        let d = (at + by / self.radius).normalize();
                        let cell = cell_of(PatchId::containing(d, GRID));
                        if !own.contains(&cell) {
                            own.push(cell);
                        }
                    }
                }
            }
            own
        });
        let mut all: Vec<(u32, u32)> = Vec::new();
        for (k, own) in cells.iter().enumerate() {
            all.extend(own.iter().map(|&cell| (cell, k as u32)));
        }
        all.sort_unstable();
        self.near = all.iter().map(|a| a.1).collect();
        for (i, &(cell, _)) in all.iter().enumerate() {
            self.cells.entry(cell).or_insert((i as u32, 0)).1 += 1;
        }
    }

    /// The stretch of river about a knot: from half way to the knot above
    /// it to half way to the one below, bent smoothly. Where a river ends
    /// in a greater one it goes on to that one's middle.
    fn curve(&self, k: u32) -> Option<Curve> {
        let knot = self.knots[k as usize];
        if knot.up == k && knot.down == k {
            return None;
        }
        let of = |k: u32| self.knots[k as usize];
        let (up, down) = (of(knot.up), of(knot.down));
        // In the midst of a lake no river is seen.
        if knot.lake && up.lake && down.lake {
            return None;
        }
        let half = |a: Knot, b: Knot| ((a.at + b.at) * 0.5, 0.5 * (a.level + b.level));
        // (The country at its two ends, as the next stretch has it too.)
        let lands = [
            knot.here.mixed(up.here, 0.5),
            knot.here
                .mixed(down.here, if knot.down == k { 0.0 } else { 0.5 }),
        ];
        let (a, la) = if knot.up == k {
            (knot.at, knot.level)
        } else {
            half(up, knot)
        };
        let (b, lb) = if knot.down == k {
            (knot.at, knot.level)
        } else if down.up != k && down.up != knot.down {
            // It joins a greater one, whose middle bends past the knot.
            let (p, lp) = half(of(down.up), down);
            let (q, lq) = if down.down == knot.down {
                (down.at, down.level)
            } else {
                half(down, of(down.down))
            };
            (
                p * 0.25 + down.at * 0.5 + q * 0.25,
                (0.25 * lp + 0.5 * down.level + 0.25 * lq).min(knot.level),
            )
        } else {
            half(knot, down)
        };
        Some(Curve(
            [a, knot.at, b],
            [la, knot.level, lb],
            knot.flow,
            lands,
            None,
            None,
        ))
    }

    /// How high the ground lies, from what it was, where the valley of a
    /// river that carries more than so much has been cut into it: a lesser
    /// one that comes to its edge falls into it.
    fn in_greater_valley(&self, d: DVec3, land: f64, than: f64) -> f64 {
        let at = self.bent(d).0;
        let mut low = land;
        for &k in self.about(d) {
            if self.knots[k as usize].flow < 1.02 * than {
                continue;
            }
            let Some(curve) = self.curve(k) else { continue };
            let (t, foot) = curve.nearest(at);
            let far = foot.distance(at) * self.radius;
            if far > REACH {
                continue;
            }
            let (level, change) = curve.level(t);
            let run = curve.along(t).length() * self.radius;
            let slope = (-change / run.max(1.0)).max(FALLS);
            let here = curve.3[0].mixed(curve.3[1], t);
            let size = Size::of(curve.2, slope.min(0.08), &here, self.pull);
            // (As `carve_rivers` cuts it, without what is small.)
            let rise = self
                .profile(
                    d,
                    f64::MAX,
                    Field::constant(far),
                    0.5 * size.wide,
                    size,
                    curve.2,
                    slope,
                    &here,
                    None,
                )
                .1
                .value;
            let fades = 1.0 - Field::constant(far).smoothstep(0.62 * REACH, REACH).value;
            low = low.min(land - (land - level - rise).max(0.0) * fades);
        }
        low
    }

    /// The stretch about a knot, on a steep way with its water let down to
    /// where the ground lies: knots are too far apart to tell of a cliff.
    fn close_curve(&self, planet: &Planet, k: u32) -> Option<Curve> {
        let mut curve = self.curve(k)?;
        if curve.1[0] - curve.1[2] < 25.0 {
            return Some(curve);
        }
        curve.4 = Some(*self.steep.get_or(k, || self.let_down(planet, &curve)));
        curve.5 = Some(*self.held.get_or(k, || self.held_up(planet, k, &curve)));
        Some(curve)
    }

    /// For even steps along a steep stretch, how high the water stands at the
    /// highest place that it still has to pass. A step may reach deeper than
    /// the river goes on below it: such a pit fills until it runs over.
    fn held_up(&self, planet: &Planet, k: u32, curve: &Curve) -> [f64; HELD + 1] {
        // What is further down than a few stretches lies lower in any case.
        let mut below = f64::MIN;
        let mut on = self.knots[k as usize].down;
        for _ in 0..3 {
            let Some(mut next) = self.curve(on) else {
                break;
            };
            if next.1[0] - next.1[2] >= 25.0 {
                next.4 = Some(*self.steep.get_or(on, || self.let_down(planet, &next)));
            }
            for j in 0..=HELD / 2 {
                let t = j as f64 / (HELD / 2) as f64;
                below = below.max(self.stand(&next, t, 9.0, 0.0).level);
            }
            on = match self.knots[on as usize].down {
                to if to == on => break,
                to => to,
            };
        }
        // (Where it joins a greater one, that one's level is the last word.)
        below = below.min(curve.1[2]);
        let mut of = [0.0; HELD + 1];
        for j in (0..=HELD).rev() {
            let own = self.stand(curve, j as f64 / HELD as f64, 9.0, 0.0).level;
            below = below.max(own);
            of[j] = below;
        }
        of
    }

    /// Metres that a fall's edge lies lower for having gone back so far.
    fn worn(&self, even: f64, here: &Country, back: f64) -> f64 {
        if back > 0.0 {
            back * even.clamp(0.0, 0.20) * stepped(even, here.hard)
        } else {
            0.0
        }
    }

    /// How a stretch's water stands at a place on its way. `over`: metres of
    /// its way in which it takes a step (see [`stairs`]). `back`: metres by
    /// which a fall has eaten its way upstream there, more than at the banks.
    fn stand(&self, curve: &Curve, t: f64, over: f64, back: f64) -> Stand {
        let (level, change) = curve.level(t);
        let run = curve.along(t).length() * self.radius;
        let even = -change / run.max(1.0);
        let here = curve.3[0].mixed(curve.3[1], t);
        let worn = self.worn(even, &here, back);
        let (level, mut times, mut pool) = stairs(level - worn, even, here.hard, over);
        let held = curve.5.as_ref().map_or(f64::MIN, |of| {
            // (Where its edge has gone back, by what lies below the old one.)
            let on = t + back / run.max(1.0);
            of[((on * HELD as f64).ceil().max(0.0) as usize).min(HELD)]
        });
        if held > level {
            // Quiet, as on a step.
            times = times.min(0.1);
            pool = 0.0;
        }
        Stand {
            level: level.max(held),
            change: change * times,
            even,
            times,
            pool,
            here,
        }
    }

    /// The water's level at seventeen places along a steep stretch.
    fn let_down(&self, planet: &Planet, curve: &Curve) -> [f64; 17] {
        let size = Size::of(curve.2, 0.02, &curve.3[0], self.pull);
        let aside = 0.5 * size.wide + 22.0;
        let mut of = [0.0; 17];
        let mut last = curve.1[0];
        for (i, level) in of.iter_mut().enumerate() {
            let t = i as f64 / 16.0;
            let mut own = curve.level(t).0;
            if i > 0 && i < 16 {
                let on = curve.at(t).normalize();
                let at = self.unbent(on);
                let across = on.cross(curve.along(t)).normalize_or_zero();
                for by in [-aside, 0.0, aside] {
                    let d = (at + across * (by / self.radius)).normalize();
                    let land = planet.unwatered(d, 60.0).value;
                    own = own.min(self.in_greater_valley(d, land, curve.2) - 1.2);
                }
            }
            last = last.min(own).max(curve.1[2]);
            *level = last;
        }
        of
    }

    /// The stretches of river that may change the ground there, as points so
    /// many metres apart show it. Small cells looked at from near remember
    /// their own. Not from far: there each point has a cell to itself, and to
    /// remember them all once took gigabytes.
    fn stretches_near(&self, planet: &Planet, direction: DVec3, spacing: f64) -> Stretches {
        let id = PatchId::containing(direction, lakes::FINE);
        let find = |middle: DVec3, wide: f64| -> Vec<Curve> {
            let of = self.about(direction).iter().filter_map(|&k| {
                let curve = self.curve(k)?;
                let [a, b, c] = curve.0;
                let whole = (a.distance(b) + b.distance(c)) * self.radius;
                if b.distance(middle) * self.radius > whole + REACH + 500.0 + wide {
                    return None;
                }
                if spacing < 700.0 {
                    self.close_curve(planet, k)
                } else {
                    Some(curve)
                }
            });
            of.collect()
        };
        if spacing > 60.0 {
            return Arc::new(find(direction, 0.0));
        }
        let wide = std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << lakes::FINE);
        self.passing
            .get_or(cell_of(id), || find(id.direction(1, 1, 2), wide))
    }

    /// The knots near a direction.
    fn about(&self, direction: DVec3) -> &[u32] {
        match self
            .cells
            .get(&cell_of(PatchId::containing(direction, GRID)))
        {
            Some(&(from, many)) => &self.near[from as usize..(from + many) as usize],
            None => &[],
        }
    }

    /// Bends a place by a little, so that rivers wind and their banks are
    /// not drawn with a ruler: the place it stands for, and how each of its
    /// three numbers changes from place to place.
    fn bent(&self, direction: DVec3) -> (DVec3, [DVec3; 3]) {
        self.bent_by(
            direction,
            &[(1900.0, 210.0), (520.0, 66.0), (135.0, 14.0)],
            0,
        )
    }

    /// The place on the ground that a place on a river's course stands for.
    fn unbent(&self, on: DVec3) -> DVec3 {
        let mut at = on;
        for _ in 0..3 {
            at = on - (self.bent(at).0 - at);
        }
        at.normalize()
    }

    /// Bends by waves of so many metres' length and height.
    fn bent_by(&self, direction: DVec3, waves: &[(f64, f64)], which: usize) -> (DVec3, [DVec3; 3]) {
        let mut at = direction;
        let mut turns = [DVec3::X, DVec3::Y, DVec3::Z];
        for (n, &(long, by)) in waves.iter().enumerate() {
            let often = self.radius / long;
            for i in 0..3 {
                let seed = derive(
                    self.seed,
                    Subsystem::Rivers,
                    1 << 60 | (which + n * 3 + i) as u64,
                );
                let g = gradient(direction * often + DVec3::splat(5.3 * i as f64), seed);
                at[i] += g.value * by / self.radius;
                turns[i] += g.slope * (often * by / self.radius);
            }
        }
        (at, turns)
    }

    /// Two lands (the ground, and where its layers lie by), both with the
    /// rivers cut into them, and the water there if a river
    /// is near. `spacing` is the metres between points of ground: what is
    /// too fine to be shown by them is left out, or made just wide enough.
    ///
    /// `rained`: the metres that rain has cut there on its way to the river.
    /// No water digs below the river it runs to: what lies lower is given
    /// back.
    ///
    /// Last comes how much the ground there is the river's own bed and bank,
    /// from 0 to 1.
    pub fn carve(
        &self,
        planet: &Planet,
        direction: DVec3,
        spacing: f64,
        land: [Field; 2],
        rained: f64,
    ) -> ([Field; 2], Option<Water>, Field) {
        let (before, was) = (land, land[0].value);
        let (land, own, zone) = self.carve_rivers(planet, direction, spacing, land, rained);
        let (land, own, zone) = if spacing < creeks::SEEN {
            self.carve_creeks(planet, direction, spacing, land, own, zone)
        } else {
            (land, own, zone)
        };
        // Where the land lies under the sea already, a river has come to its end:
        // it may cut a channel in the floor of a bay, but builds no dam across.
        let over = before[0] + -planet.sea;
        let (land, own) = if over.value < -0.3 {
            let ashore = over.smoothstep(-4.0, -0.3);
            let kept = |k: usize| {
                let built = (land[k] + before[k] * -1.0).at_least(0.0);
                land[k] + built * (ashore + -1.0)
            };
            ([kept(0), kept(1)], None)
        } else {
            (land, own)
        };
        let Some((lake, sure)) = self.lake_at(direction) else {
            return (land, own, zone);
        };
        // From far off only its middle is known to hold water.
        if !sure && spacing > 700.0 {
            return (land, own, zone);
        }
        let deep = lake.level - land[0].value;
        // (The gorge by which a river leaves it was no part of it.)
        if own.is_some_and(|w| w.deep > deep.max(-2.0) || was > lake.level) {
            return (land, own, zone);
        }
        let still = Water {
            deep,
            runs: DVec3::ZERO,
            slope: 0.0,
            mud: own.map_or(0.12, |w| 0.5 * w.mud),
            wide: 0.0,
            falls: 0.0,
            lake: Some(lake.level),
        };
        (land, Some(still), zone)
    }

    /// The same for the rivers alone.
    fn carve_rivers(
        &self,
        planet: &Planet,
        direction: DVec3,
        spacing: f64,
        land: [Field; 2],
        rained: f64,
    ) -> ([Field; 2], Option<Water>, Field) {
        let none = Field::constant(0.0);
        if spacing > 6000.0 || self.about(direction).is_empty() {
            return (land, None, none);
        }
        let near = self.stretches_near(planet, direction, spacing);
        // (Bends move a place by five hundred metres at the very most.)
        let close = |c: &&Curve| c.at_least_off(direction) * self.radius < REACH + 800.0;
        if !near.iter().any(|c| close(&c)) {
            return (land, None, none);
        }
        let (at, turns) = self.bent(direction);
        let unbend = |v: DVec3| turns[0] * v.x + turns[1] * v.y + turns[2] * v.z;
        // Banks draw in and stand back, and bars of gravel reach out from
        // them: each side by itself.
        let uneven = |long: f64, which: u64| {
            let often = self.radius / long;
            let seed = derive(self.seed, Subsystem::Rivers, 1 << 61 | which);
            let mut f = gradient(direction * often, seed);
            f.slope *= often;
            f
        };
        let banks = std::cell::LazyCell::new(|| uneven(310.0, 0) * 0.55 + uneven(74.0, 1) * 0.22);
        let mut cut = land;
        let mut best: Option<(Water, Field, Field, f64)> = None;
        for curve in near.iter().filter(close) {
            // Far from it, no need to ask how far.
            let [a, b, c] = curve.0;
            let whole = (a.distance(b) + b.distance(c)) * self.radius;
            if b.distance(at) * self.radius > whole + REACH + 400.0 {
                continue;
            }
            let (t, foot) = curve.nearest(at);
            // Only what lies along the ground counts, not over or under it:
            // a bend lifts a place a little, and a stretch cuts through the
            // round of the world.
            let aside = at - foot;
            let aside = (aside - direction * direction.dot(aside)) * self.radius;
            let far = aside.length();
            if far > REACH {
                continue;
            }
            // Beyond its ends the next stretch tells.
            let run = curve.along(t);
            let long = run.length() * self.radius;
            let way = run / run.length().max(1.0e-12);
            let half = 0.5 * Size::of(curve.2, 0.02, &curve.3[0], self.pull).wide;
            let stand = |far: f64| {
                let back = eaten_back(curve.2, half, far / half);
                self.stand(curve, t, 9.0 + 0.16 * far, back)
            };
            let Stand {
                level,
                change,
                even,
                times,
                pool,
                here,
            } = stand(far);
            let even = even.max(0.0);
            // Between two falls it runs as on the way that is left there.
            let slope = (even * times.min(1.0)).max(FALLS);
            let falls = ((times - 1.5) / 3.0).clamp(0.0, 1.0) * f64::from(even > 0.03);
            let mut size = Size::of(curve.2, slope.min(0.08), &here, self.pull);
            if even > 0.03 && times != 1.0 {
                let on = curve.level(t).0
                    - self.worn(even, &here, eaten_back(curve.2, half, far / half));
                let near = near_steps(on, even, here.hard, 9.0 + 0.16 * far);
                size.fast = with_steps(
                    size.fast,
                    &near,
                    curve.2 / size.wide.max(1.0),
                    self.pull.get(),
                );
            }
            // Too narrow to be shown by these points it is drawn as wide as
            // they can hold, until it is not worth showing.
            let shown = (0.5 * size.wide).max((0.8 * spacing).min(4.0 * size.wide));
            let seen = 1.0 - ((spacing / size.wide - 4.0) / 6.0).clamp(0.0, 1.0);
            let off = Field {
                value: far,
                slope: if far > 1.0e-6 {
                    unbend(aside / far) * self.radius
                } else {
                    DVec3::ZERO
                },
            };
            // (The step is drawn out more the further off, and that has a
            // slope of its own.)
            let drawn = if times == 1.0 {
                DVec3::ZERO
            } else {
                let on = stand(far + 0.5).level;
                off.slope * ((on - level) * 2.0)
            };
            // Fading out away from the water: a valley's side has its own ways.
            let by = off.smoothstep(2.0 * shown + 10.0, 5.0 * shown + 60.0) * -1.0 + 1.0;
            let off = if by.value > 0.0 {
                (off + *banks * by * shown).at_least(0.0)
            } else {
                off
            };
            let stands = Field {
                value: level,
                slope: unbend(way) * (change / long.max(1.0) * self.radius) + drawn,
            };
            // Where in this stretch: how far down it, and how far to one side.
            let across = direction.cross(way).normalize_or_zero();
            let on = Reach {
                down: Field {
                    value: t * whole,
                    slope: unbend(way) * self.radius,
                },
                whole,
                side: Field {
                    value: aside.dot(across) / shown,
                    slope: unbend(across) * (self.radius / shown),
                },
                seed: derive(self.seed, Subsystem::Rivers, b.x.to_bits() ^ b.z.to_bits()),
            };
            let (deep, mut rise, stream) = self.profile(
                direction,
                spacing,
                off,
                shown,
                size,
                curve.2,
                slope,
                &here,
                (times == 1.0).then_some(&on),
            );
            // A fall digs the deeper the higher it is and the more comes down
            // (its bed is left out of the slope that is told): a great one
            // nearly half as deep as it is high. (Under the Horseshoe Fall of
            // Niagara, 57 m high, lie some 35 m of water.)
            let dug = pool
                * (1.0 - (far / shown).powi(2)).max(0.0)
                * (3.0 + 0.6 * curve.2.sqrt()).min(0.45 * HIGH);
            rise.value -= dug;
            let deep = deep + dug;
            let floor = stands + rise;
            // A valley is cut as far as these points can show one.
            let broad = 300.0 + 4.0 * size.wide;
            let shows = 1.0 - ((spacing / broad - 0.5) / 1.5).clamp(0.0, 1.0);
            let fades = off.smoothstep(0.62 * REACH, REACH) * -shows + shows;
            // What stands over the valley's shape is taken off, with a
            // rounded brow.
            for (cut, land) in cut.iter_mut().zip(land) {
                let over = land + floor * -1.0;
                *cut = lower(*cut, land + rounded(over, 6.0) * fades * -1.0);
            }
            // What rain has cut below the river that it runs to is given back.
            let least = stands + off * crate::erosion::RUNS_DOWN;
            for cut in &mut cut {
                let under = least + *cut * -1.0;
                if under.value > 0.0 && rained > 0.0 {
                    let back = if under.value < rained {
                        under
                    } else {
                        Field::constant(rained)
                    };
                    *cut = *cut + back * fades;
                }
            }
            let water = Water {
                deep,
                runs: (way - direction * way.dot(direction)).normalize_or_zero()
                    * (size.fast * stream),
                slope,
                mud: here.mud,
                wide: size.wide,
                // (Across the stream as its speed is: none of it on the banks.)
                falls: falls * stream,
                lake: None,
            };
            if seen > 0.0 && best.as_ref().is_none_or(|b| deep > b.0.deep) {
                let zone =
                    off.smoothstep(shown + 3.0, shown + 14.0 + 0.8 * size.wide) * -shows + shows;
                best = Some((water, floor, zone, seen));
            }
        }
        let Some((mut water, floor, zone, seen)) = best else {
            return (cut, None, none);
        };
        // In its bed and on its banks the ground is the river's own, also
        // where the land lay lower.
        // (Not where a lake lies on it: there it runs out into deep water.)
        let lake = self.lake_at(direction).map(|l| l.0.level);
        let shaped = cut.map(|cut| {
            let raised = floor + cut * -1.0;
            match lake {
                Some(lake) if raised.value > 0.0 => {
                    cut + raised * zone * (cut + -lake).smoothstep(-6.0, 0.0)
                }
                _ => cut + raised * zone,
            }
        });
        if water.deep < -40.0 {
            return (shaped, None, zone);
        }
        if seen < 1.0 {
            water.deep = water.deep.min(water.deep * seen - 0.2 * (1.0 - seen));
        }
        (shaped, Some(water), zone)
    }

    /// The land with the creeks cut into it, after the rivers.
    fn carve_creeks(
        &self,
        planet: &Planet,
        direction: DVec3,
        spacing: f64,
        land: [Field; 2],
        mut water: Option<Water>,
        mut zone: Field,
    ) -> ([Field; 2], Option<Water>, Field) {
        let Some(near) = self.creeks_near(planet, direction) else {
            return (land, water, zone);
        };
        let close = |c: &&Curve| c.at_least_off(direction) * self.radius < creeks::REACH + 120.0;
        if !near.iter().any(|c| close(&c)) {
            return (land, water, zone);
        }
        let (at, turns) = self.bent_small(direction);
        let unbend = |v: DVec3| turns[0] * v.x + turns[1] * v.y + turns[2] * v.z;
        let mut cut = land;
        for curve in near.iter().filter(close) {
            let [a, b, c] = curve.0;
            let whole = (a.distance(b) + b.distance(c)) * self.radius;
            if b.distance(at) * self.radius > whole + creeks::REACH {
                continue;
            }
            let (t, foot) = curve.nearest(at);
            let aside = at - foot;
            let aside = (aside - direction * direction.dot(aside)) * self.radius;
            let far = aside.length();
            if far > creeks::REACH {
                continue;
            }
            let run = curve.along(t);
            let long = run.length() * self.radius;
            let way = run / run.length().max(1.0e-12);
            let (level, change) = curve.level(t);
            let slope = (-change / long.max(1.0)).max(FALLS);
            let size = Size::of(curve.2, slope.min(0.1), &curve.3[0], self.pull);
            let shown = (0.5 * size.wide).max((0.8 * spacing).min(2.5 * size.wide));
            let seen = 1.0 - ((spacing / size.wide - 2.0) / 4.0).clamp(0.0, 1.0);
            let off = Field {
                value: far,
                slope: if far > 1.0e-6 {
                    unbend(aside / far) * self.radius
                } else {
                    DVec3::ZERO
                },
            };
            let stands = Field {
                value: level,
                slope: unbend(way) * (change / long.max(1.0) * self.radius),
            };
            let half = shown;
            let bank = 0.35 + 0.4 * size.deep;
            let rise = if far < half {
                let across = off * (1.0 / half);
                across * across * size.deep + -size.deep
            } else {
                let out = off + -half;
                out.smoothstep(0.0, 1.5 + 2.0 * bank) * bank
                    + (out + -(2.0 + size.wide)).at_least(0.0)
                        * (0.8 * side_of(curve.3[0].hard) + 0.1)
            };
            let floor = stands + rise;
            let fades = (off.smoothstep(0.4 * creeks::REACH, creeks::REACH) * -1.0 + 1.0) * seen;
            cut = cut.map(|cut| cut + rounded(cut + floor * -1.0, 1.5) * fades * -1.0);
            // Its own bed and lip, but not out in the river it runs into.
            let own =
                (off.smoothstep(half + 0.5, half + 4.0) * -1.0 + 1.0) * seen * (zone * -1.0 + 1.0);
            let deep = -rise.value * seen - 0.15 * (1.0 - seen);
            if own.value > 0.0 {
                cut = cut.map(|cut| {
                    let raised = floor + cut * -1.0;
                    if raised.value < 2.5 {
                        cut + raised * own
                    } else {
                        cut
                    }
                });
                zone = zone + own;
            }
            if water.is_none_or(|w| w.lake.is_none() && deep > w.deep) && deep > -6.0 {
                water = Some(Water {
                    deep,
                    runs: (way - direction * way.dot(direction)).normalize_or_zero() * size.fast,
                    slope,
                    mud: 0.0,
                    wide: size.wide,
                    falls: 0.0,
                    lake: None,
                });
            }
        }
        if zone.value > 1.0 {
            zone = Field::constant(1.0);
        }
        (cut, water, zone)
    }

    /// A river's bed and what lies beside it, `off` metres from its middle:
    /// how deep the water stands, how high the ground is over the water's
    /// level, and whether the water there runs (1) or stands (0).
    #[allow(clippy::too_many_arguments)]
    fn profile(
        &self,
        direction: DVec3,
        spacing: f64,
        off: Field,
        half: f64,
        size: Size,
        flow: f64,
        slope: f64,
        here: &Country,
        on: Option<&Reach>,
    ) -> (f64, Field, f64) {
        // Things that go with a river's width have one of a few lengths, or
        // they would drift as it widens.
        let long = 2.0f64.powf((1.7 * size.wide).max(8.0).log2().round());
        let mottled = |by: f64, which: u64| {
            creeks::mottled(self.radius, self.seed, direction, long * by, which)
        };
        if off.value < half {
            // A bed deepest in the middle, flatter the wider.
            let across = off * (1.0 / half);
            let round = across * across;
            let mut bed = (round * round * 0.5 + round * 0.5) * size.deep + -size.deep;
            // Where it carries too much for one bed it lays down bars, and
            // runs round them in several arms that part and meet again.
            let parts = braids(flow, slope, here);
            if let Some(on) = on
                && parts > 0.15
                && spacing < 0.12 * size.wide
            {
                let ragged = mottled(0.30, 1) + mottled(0.11, 2) * 0.45;
                bed = bed + on.bars(size.wide, parts, ragged) * (1.05 * size.deep + 0.5);
            }
            return (-bed.value, bed, 1.0);
        }
        let out = off + -half;
        // The bank, then the level floor that its floods lay down, wider the
        // greater and the slower the river, then the valley's side.
        let bank = 0.7 + 0.22 * size.deep.min(12.0);
        let calm = 1.0 / (1.0 + slope / 0.0015);
        let floor = 8.0 + size.wide * (0.3 + 3.2 * calm * (1.3 - here.hard) + 3.0 * here.laid);
        let mut banks = out.smoothstep(0.0, 4.0 + 2.5 * bank) * bank;
        // Floods drop their sand first: so the bank is the highest part of
        // the floor, and behind it lies low wet ground, with old arms of the
        // river that it has left.
        let low = calm * (1.0 - 0.9 * here.dry) * (1.25 - here.hard).clamp(0.0, 1.0);
        if low > 0.05 && floor > 40.0 && spacing < 0.12 * floor {
            let behind = out.smoothstep(0.10 * floor, 0.40 * floor)
                * (out.smoothstep(0.70 * floor, floor) * -1.0 + 1.0)
                * low;
            let sinks = Field::constant(bank - 0.30) + mottled(0.30, 3) * -0.9;
            let arms = (mottled(1.6, 4) + mottled(0.5, 5) * 0.12).ridge(9.0);
            banks = banks + behind * (sinks + arms * (1.6 + 0.1 * bank)) * -1.0;
        }
        let side = (out + -floor).at_least(0.0);
        // Sides rise gently at first and then at one steepness.
        let steep = side_of(here.hard);
        let soft = 60.0;
        let sides = if side.value < soft {
            side * side * (0.5 / soft)
        } else {
            side + -0.5 * soft
        } * steep;
        let rise = banks + out * 0.002 + sides;
        (-rise.value, rise, 0.0)
    }
}

impl Rivers {
    /// Falls that rivers of at least so much water make, for whoever wants
    /// to see one: the foot of each, which way the water goes on, and how
    /// many metres it falls. The highest first.
    pub fn falls(
        &self,
        planet: &Planet,
        flow: f64,
        keep: impl Fn(DVec3) -> bool,
    ) -> Vec<(DVec3, DVec3, f64)> {
        let mut all = Vec::new();
        for (k, knot) in self.knots.iter().enumerate() {
            if knot.flow < flow || knot.here.hard < 0.5 || knot.lake || !keep(knot.at.normalize()) {
                continue;
            }
            let Some(curve) = self.curve(k as u32) else {
                continue;
            };
            let long = curve.0[0].distance(curve.0[2]) * self.radius;
            if curve.1[0] - curve.1[2] < 0.07 * long {
                continue;
            }
            let curve = self.close_curve(planet, k as u32).unwrap_or(curve);
            let stands = |t: f64| self.stand(&curve, t, 9.0, 0.0).level;
            let step = 20.0 / long;
            let mut best = (0.0, 0.0);
            let mut t = 0.1;
            while t < 0.85 {
                let high = stands(t) - stands(t + step);
                if high > best.0 {
                    best = (high, t + step);
                }
                t += 0.5 * step;
            }
            if best.0 > 30.0 {
                all.push((
                    self.unbent(curve.at(best.1).normalize()),
                    curve.along(best.1).normalize(),
                    best.0,
                ));
            }
        }
        all.sort_by(|a, b| b.2.total_cmp(&a.2));
        all
    }

    /// All that rivers fall at one go near a place, from some four metres on.
    /// For the ear: a fall is narrow, and whoever asks here and there misses it.
    pub fn falls_about(&self, planet: &Planet, place: DVec3, within: f64) -> Vec<Drop> {
        let mut all = Vec::new();
        let cell = cell_of(PatchId::containing(place, GRID));
        let Some(&(from, many)) = self.cells.get(&cell) else {
            return all;
        };
        for &k in &self.near[from as usize..(from + many) as usize] {
            let knot = &self.knots[k as usize];
            if knot.lake || knot.here.hard < 0.2 {
                continue;
            }
            let Some(curve) = self.close_curve(planet, k) else {
                continue;
            };
            let long = curve.0[0].distance(curve.0[2]) * self.radius;
            if curve.1[0] - curve.1[2] < 0.03 * long {
                continue;
            }
            const STEP: f64 = 12.0;
            let steps = (long / STEP).ceil().clamp(2.0, 3000.0) as usize;
            let stands = |t: f64| self.stand(&curve, t, 9.0, 0.0).level;
            let even = |t: f64| self.stand(&curve, t, 9.0, 0.0).even;
            let mut before: Option<f64> = None;
            let mut tall = 0.0;
            for s in 0..=steps {
                let t = s as f64 / steps as f64;
                let at = curve.at(t).normalize();
                if at.distance(place) * self.radius > within {
                    (before, tall) = (None, 0.0);
                    continue;
                }
                let level = stands(t);
                let drop = before.map_or(0.0, |b: f64| b - level);
                before = Some(level);
                // As steep as a stair, or steeper; and a step, far steeper
                // than its way is on the whole. (A torrent that only runs
                // down a steep mountainside falls nowhere free.)
                if drop > 0.45 * STEP && drop > 2.5 * even(t) * STEP {
                    tall += drop;
                    if s < steps {
                        continue;
                    }
                }
                if tall > 4.0 {
                    all.push(Drop {
                        at: self.unbent(at),
                        foot: level,
                        tall,
                        flow: knot.flow,
                    });
                }
                tall = 0.0;
            }
        }
        all
    }

    /// A creek with many forks, for whoever wants to see one: a place on
    /// it, and which way it runs there.
    pub fn a_creek(&self, planet: &Planet, keep: impl Fn(DVec3) -> bool) -> Option<(DVec3, DVec3)> {
        let of = (0..self.knots.len() as u32)
            .step_by(397)
            .filter(|&k| keep(self.knots[k as usize].at.normalize()))
            .max_by_key(|&k| self.creeks_of(planet, k).len())?;
        let creeks = self.creeks_of(planet, of);
        let c = creeks.iter().max_by(|a, b| a.2.total_cmp(&b.2))?;
        Some((c.at(0.5).normalize(), c.along(0.5).normalize()))
    }

    /// The sand that rivers bring into dry country: where, and how many
    /// cubic metres a year, if so much of their water is sand.
    pub(crate) fn sand_in_dry_country(&self, load: f64) -> impl Iterator<Item = (DVec3, f64)> {
        self.knots
            .iter()
            .filter(|k| k.here.dry > 0.0 && !k.lake)
            .map(move |k| {
                let sand = k.flow * YEAR * load * k.here.dry * (0.15 + 0.85 * k.here.laid);
                (k.at.normalize(), sand)
            })
    }

    /// How many places its rivers are told by, for whoever counts.
    pub fn count(&self) -> usize {
        self.knots.len()
    }

    /// The course of the river that carries the most of those that pass
    /// `keep`, from its spring to the sea: directions, metres over the sea
    /// at which the water stands, and cubic metres a second.
    pub fn greatest(&self, keep: impl Fn(DVec3, f64) -> bool) -> Vec<(DVec3, f64, f64)> {
        let mouth = (0..self.knots.len() as u32)
            .filter(|&k| self.knots[k as usize].down == k && self.knots[k as usize].up != k)
            .filter(|&k| keep(self.knots[k as usize].at, self.knots[k as usize].flow))
            .max_by(|&a, &b| {
                let of = |k: u32| self.knots[k as usize].flow;
                of(a).total_cmp(&of(b)).then(b.cmp(&a))
            });
        mouth.map_or(Vec::new(), |k| self.course(k))
    }

    /// The course of a river that comes down fast at some place that passes
    /// `keep`: of those that carry at least `flow`, the one that lies
    /// highest where it falls more than one metre in fifty.
    pub fn steepest(
        &self,
        flow: f64,
        keep: impl Fn(DVec3) -> bool,
    ) -> (DVec3, Vec<(DVec3, f64, f64)>) {
        let falls = |k: u32| {
            let a = &self.knots[k as usize];
            let b = &self.knots[a.down as usize];
            (a.level - b.level) / (a.at.distance(b.at) * self.radius).max(1.0)
        };
        let from = (0..self.knots.len() as u32)
            .filter(|&k| self.knots[k as usize].flow >= flow && keep(self.knots[k as usize].at))
            .filter(|&k| (0.02..0.06).contains(&falls(k)))
            .max_by(|&a, &b| {
                let of = |k: u32| self.knots[k as usize].level;
                of(a).total_cmp(&of(b)).then(b.cmp(&a))
            });
        let Some(from) = from else {
            return (DVec3::Y, Vec::new());
        };
        let mut course = self.course(from);
        let mut on = from;
        while self.knots[on as usize].down != on {
            on = self.knots[on as usize].down;
            let knot = self.knots[on as usize];
            course.push((knot.at.normalize(), knot.level, knot.flow));
        }
        (self.knots[from as usize].at.normalize(), course)
    }

    /// From the spring of the river that passes a knot down to that knot.
    fn course(&self, mut k: u32) -> Vec<(DVec3, f64, f64)> {
        let mut course = Vec::new();
        loop {
            let knot = self.knots[k as usize];
            course.push((knot.at.normalize(), knot.level, knot.flow));
            if knot.up == k {
                break;
            }
            k = knot.up;
        }
        course.reverse();
        course
    }
}

/// A place in a stretch of river.
struct Reach {
    /// Metres from where the stretch begins, and how long it is.
    down: Field,
    whole: f64,
    /// From -1 at one bank to 1 at the other.
    side: Field,
    /// The stretch's own number.
    seed: u64,
}

impl Reach {
    /// The bars that lie in it, from 0 to 1: long and narrow with the
    /// stream, blunt where it meets them and drawn out to a tail behind, as
    /// running water leaves what it lays down. By turns nearer to one bank
    /// and to the other, never against either: there is always a way past.
    fn bars(&self, wide: f64, parts: f64, ragged: Field) -> Field {
        let mut all = Field::constant(0.0);
        let many = (self.whole / (4.2 * wide)).floor().min(12.0);
        for k in 0..many as u64 {
            let lot = |n: u64| {
                (crate::seed::mix(self.seed ^ (k * 8 + n)) >> 11) as f64 / (1u64 << 53) as f64
            };
            if lot(0) > 0.75 * parts {
                continue;
            }
            let long = wide * (0.8 + 0.9 * lot(1));
            let at = self.whole * (k as f64 + 0.5 + 0.3 * (lot(2) - 0.5)) / many;
            // A share of the half-width.
            let broad = 0.12 + 0.17 * lot(3);
            let hand = if (k + self.seed % 2).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let aside = hand * (0.12 + 0.36 * lot(4));
            let x = (self.down + -at) * (1.0 / long);
            if x.value.abs() >= 1.0 {
                continue;
            }
            // Broadest a third of the way down.
            let taper = x * -0.55 + 1.0;
            let y = (self.side + -aside + ragged * 0.16) * (1.0 / broad);
            let y = Field {
                value: y.value / taper.value,
                slope: (y.slope * taper.value - taper.slope * y.value)
                    / (taper.value * taper.value),
            };
            // Its edge is eaten into, and its back uneven.
            let over = x * x * -1.0 + y * y * -1.0 + ragged * 0.55 + 1.0;
            if over.value > 0.0 {
                all = all + over.smoothstep(0.0, 0.75) * (0.75 + 0.25 * lot(5));
            }
        }
        all
    }
}

/// Nought or more of a field, with the turn rounded over so many metres.
fn rounded(f: Field, over: f64) -> Field {
    if f.value <= -over {
        Field::constant(0.0)
    } else if f.value >= over {
        f
    } else {
        let g = f + over;
        g * g * (0.25 / over)
    }
}

fn lower(a: Field, b: Field) -> Field {
    if a.value <= b.value { a } else { b }
}

/// A bent stretch of river: its two ends and what it bends towards, the
/// water's level at each, how much it carries, the country at its ends,
/// and on a steep way the level at sixteen even steps, as the ground lets it,
/// and how high it is held by what lies below it.
#[derive(Clone, Copy, Debug)]
struct Curve(
    [DVec3; 3],
    [f64; 3],
    f64,
    [Country; 2],
    Option<[f64; 17]>,
    Option<[f64; HELD + 1]>,
);

/// Even steps along a steep stretch at which it is known how high the water
/// must stand to go on from there.
const HELD: usize = 64;

/// The water of a stretch at a place on its way, falls and all.
#[derive(Clone, Copy, Debug)]
struct Stand {
    level: f64,
    /// How its level changes with `t`.
    change: f64,
    /// Metres that its way falls in each metre, without the steps.
    even: f64,
    /// How many times faster than that it falls just there.
    times: f64,
    /// How much of a pool the water that came down has dug, from 0 to 1.
    pool: f64,
    here: Country,
}

impl Curve {
    fn at(&self, t: f64) -> DVec3 {
        let [a, b, c] = self.0;
        let s = 1.0 - t;
        a * (s * s) + b * (2.0 * s * t) + c * (t * t)
    }

    /// How its place changes with `t`.
    fn along(&self, t: f64) -> DVec3 {
        let [a, b, c] = self.0;
        (b - a) * (2.0 * (1.0 - t)) + (c - b) * (2.0 * t)
    }

    /// The water's level, and how that changes with `t`. As its three
    /// numbers fall one after the other, it falls all the way.
    fn level(&self, t: f64) -> (f64, f64) {
        if let Some(of) = &self.4 {
            // From step to step without ever rising (Fritsch and Carlson,
            // 1980: the turn at each is the harmonic mean of its sides').
            let n = ((t * 16.0) as usize).min(15);
            let u = t * 16.0 - n as f64;
            let rise = |i: usize| of[i + 1] - of[i];
            let turn = |i: usize| {
                let (a, b) = (rise(i.saturating_sub(1)), rise(i.min(15)));
                if a * b <= 0.0 {
                    0.0
                } else {
                    2.0 * a * b / (a + b)
                }
            };
            let (p, q, m, w) = (of[n], of[n + 1], turn(n), turn(n + 1));
            let (u2, u3) = (u * u, u * u * u);
            return (
                p * (2.0 * u3 - 3.0 * u2 + 1.0)
                    + m * (u3 - 2.0 * u2 + u)
                    + q * (3.0 * u2 - 2.0 * u3)
                    + w * (u3 - u2),
                16.0 * ((p - q) * (6.0 * u2 - 6.0 * u)
                    + m * (3.0 * u2 - 4.0 * u + 1.0)
                    + w * (3.0 * u2 - 2.0 * u)),
            );
        }
        let [a, b, c] = self.1;
        let s = 1.0 - t;
        (
            a * (s * s) + b * (2.0 * s * t) + c * (t * t),
            2.0 * s * (b - a) + 2.0 * t * (c - b),
        )
    }

    /// Where along it a place lies nearest, and that place on it.
    /// How far off it is at the least, quickly told: it never strays from
    /// the straight way between its ends by more than a quarter of its bend.
    fn at_least_off(&self, at: DVec3) -> f64 {
        let [a, b, c] = self.0;
        let (way, to) = (c - a, at - a);
        let t = (to.dot(way) / way.length_squared().max(1.0e-30)).clamp(0.0, 1.0);
        to.distance(way * t) - 0.25 * (a - b * 2.0 + c).length()
    }

    fn nearest(&self, at: DVec3) -> (f64, DVec3) {
        let far = |t: f64| self.at(t).distance_squared(at);
        let mut best = (0.0, far(0.0));
        for k in 1..=5 {
            let t = f64::from(k) / 5.0;
            let d = far(t);
            if d < best.1 {
                best = (t, d);
            }
        }
        let [a, b, c] = self.0;
        let bend = (a - b * 2.0 + c) * 2.0;
        let mut t: f64 = best.0;
        for _ in 0..4 {
            let (p, v) = (self.at(t) - at, self.along(t));
            let turn = v.dot(v) + p.dot(bend);
            let step = p.dot(v) / turn.max(0.25 * v.dot(v)).max(1.0e-30);
            t = (t - step).clamp(0.0, 1.0);
        }
        if far(t) > best.1 {
            t = best.0;
        }
        (t, self.at(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Planet;

    pub(super) fn earth() -> &'static Planet {
        static EARTH: std::sync::OnceLock<Planet> = std::sync::OnceLock::new();
        EARTH.get_or_init(|| Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH))
    }

    fn usual() -> Country {
        Country {
            hard: 0.5,
            ..Country::default()
        }
    }

    #[test]
    fn what_a_river_carries_is_its_width_by_its_depth_by_its_speed() {
        for flow in [3.0, 40.0, 900.0, 60_000.0] {
            for slope in [1.0e-5, 1.0e-3, 0.02] {
                let s = Size::of(flow, slope, &usual(), Pull::EARTH);
                assert!((s.wide * s.deep * s.fast - flow).abs() < 1.0e-6 * flow);
                assert!((0.1..12.0).contains(&s.fast), "{flow} {slope}: {s:?}");
            }
        }
        let small = Size::of(10.0, 0.001, &usual(), Pull::EARTH);
        assert!((8.0..20.0).contains(&small.wide), "{small:?}");
    }

    #[test]
    fn every_river_falls_from_its_spring_to_the_sea() {
        let planet = earth();
        let began = std::time::Instant::now();
        let rivers = planet.rivers().unwrap();
        println!("laid in {:.1} s", began.elapsed().as_secs_f64());
        let (mut springs, mut longest, mut high) = (0, 0.0f64, 0.0f64);
        let (mut dammed, mut level) = (0, 0);
        let up = rivers
            .knots
            .iter()
            .filter(|k| rivers.knots[k.down as usize].level > k.level);
        assert_eq!(up.count(), 0, "places where a river runs up");
        for start in 0..rivers.knots.len() as u32 {
            let k = rivers.knots[start as usize];
            let next = rivers.knots[k.down as usize];
            // (A lake is level, and so is the way between two of its pools.)
            assert!(next.level <= k.level, "{k:?} {next:?}");
            level += usize::from(next.level == k.level && !k.lake && k.level > 0.0);
            let lay = planet.unwatered(k.at.normalize(), 400.0).value;
            // (Not where it has already run out into the sea.)
            dammed += usize::from(lay > 0.0 && k.level > lay + 3.0 && k.down != start && !k.lake);
            if k.up != start || k.down == start {
                continue;
            }
            springs += 1;
            high = high.max(k.level);
            let (mut at, mut long) = (start, 0.0);
            while rivers.knots[at as usize].down != at {
                let a = rivers.knots[at as usize];
                let b = rivers.knots[a.down as usize];
                long += a.at.distance(b.at) * planet.radius;
                at = a.down;
            }
            assert_eq!(rivers.knots[at as usize].level, 0.0);
            longest = longest.max(long);
        }
        let [cut, laid, sea] = rivers.moved;
        println!("cut {cut:.0} km3, laid down {laid:.0}, to the sea {sea:.0}");
        assert!((cut - laid - sea).abs() < 1.0e-6 * cut, "stuff was lost");
        assert!(laid > 0.1 * cut && sea > 0.1 * cut);
        let course = rivers.greatest(|_, _| true);
        let (_, top, _) = course[0];
        let flow = course.last().unwrap().2;
        println!(
            "{} places, {springs} springs, the highest at {high:.0} m; the longest runs {:.0} km; \
             the greatest carries {flow:.0} m3/s from {top:.0} m, {:?}; {:.1} in 100 stand over the land",
            rivers.count(),
            longest / 1000.0,
            Size::of(flow, 3.0e-5, &usual(), Pull::EARTH),
            100.0 * dammed as f64 / rivers.count() as f64
        );
        println!("{level} of {} places level but in no lake", rivers.count());
        assert!(level * 50 < rivers.count());
        assert!(springs > 500 && longest > 1.0e6);
    }

    /// Over what rock rivers run: where they could sink into the ground.
    #[test]
    #[ignore = "tells a person what there is; checks nothing"]
    fn where_rivers_could_sink() {
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        let mut met = std::collections::BTreeMap::<String, [f64; 3]>::new();
        let mut all = [0.0f64; 3];
        for (k, knot) in rivers.knots.iter().enumerate() {
            if knot.down as usize == k || knot.level < 5.0 {
                continue;
            }
            let long =
                knot.at.distance(rivers.knots[knot.down as usize].at) * planet.radius / 1000.0;
            let class = usize::from(knot.flow > 60.0) + usize::from(knot.flow > 400.0);
            let at = knot.at.normalize();
            let kind = planet.beds(at, 400.0).at(knot.level).kind;
            let rain = planet.climate(at, knot.level as f32).rain;
            let air = if rain > 0.30 {
                "wet"
            } else if rain > 0.16 {
                "dry"
            } else {
                "desert"
            };
            met.entry(format!("{kind:?}, {air}")).or_default()[class] += long;
            all[class] += long;
        }
        println!("kilometres of river, small (to 60 m3/s), middling (to 400), great: {all:.0?}");
        for (on, long) in met {
            let share: [f64; 3] = std::array::from_fn(|c| 100.0 * long[c] / all[c]);
            println!("{on}: {long:.0?} km, {share:.1?} in 100");
        }
    }

    #[test]
    fn water_lies_in_its_bed_and_dry_ground_stands_out_of_it() {
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        let (mut wet, mut dry, mut jumps) = (0, 0, 0);
        for k in (0..rivers.knots.len() as u32).step_by(997) {
            let Some(curve) = rivers.curve(k) else {
                continue;
            };
            let (level, _) = curve.level(0.5);
            if level < 5.0 || rivers.knots[k as usize].lake {
                continue;
            }
            let middle = curve.at(0.5).normalize();
            let across = middle.cross(curve.along(0.5)).normalize();
            let mut last = None;
            for step in -60..=60 {
                let d = (middle + across * f64::from(step) * 4.0 / planet.radius).normalize();
                let (ground, water) = planet.ground_and_water(d, 1.0);
                let Some(w) = water else { continue };
                assert!((w.runs.dot(d)).abs() < 1.0e-6 * w.runs.length().max(1.0));
                if w.deep > 0.05 {
                    wet += 1;
                    // Level from bank to bank, but where two rivers meet.
                    let stands = ground.value + w.deep;
                    if let Some(was) = last
                        && f64::abs(stands - was) > 0.6
                    {
                        jumps += 1;
                    }
                    last = Some(stands);
                } else {
                    last = None;
                    dry += 1;
                }
            }
        }
        println!("{wet} wet, {dry} dry, {jumps} jumps");
        assert!(jumps < wet / 60, "{jumps} jumps in {wet}");
        assert!(wet > 300 && dry > 300);
    }

    #[test]
    fn soft_rock_is_cut_deeper_and_lies_back_further() {
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        // How deep rivers of one size lie in their land, by its rock.
        let (mut soft, mut hard) = ((0.0, 0.0), (0.0, 0.0));
        for k in &rivers.knots {
            if !(40.0..400.0).contains(&k.flow) || k.level < 300.0 || k.here.laid > 0.5 {
                continue;
            }
            let into = if k.here.hard < 0.42 {
                &mut soft
            } else if k.here.hard > 0.62 {
                &mut hard
            } else {
                continue;
            };
            let deep = planet.unwatered(k.at.normalize(), 400.0).value - k.level;
            into.0 += deep.clamp(0.0, CUTS);
            into.1 += 1.0;
        }
        let (soft_deep, hard_deep) = (soft.0 / soft.1, hard.0 / hard.1);
        println!(
            "in soft rock {soft_deep:.0} m deep ({}), in hard {hard_deep:.0} ({})",
            soft.1, hard.1
        );
        assert!(soft_deep > 1.15 * hard_deep);
        assert!(side_of(0.9) > 3.0 * side_of(0.1));
    }

    #[test]
    fn a_weaker_pull_makes_a_river_slower_deeper_and_wider() {
        let here = usual();
        let earth = Size::of(300.0, 0.001, &here, Pull(9.0));
        let light = Size::of(300.0, 0.001, &here, Pull(1.6));
        assert!(light.fast < 0.7 * earth.fast, "{earth:?} {light:?}");
        assert!(light.deep > earth.deep && light.wide > earth.wide);
        // And hard rock a narrower and deeper bed than sand.
        let of = |hard: f64| Size::of(300.0, 0.0002, &Country { hard, ..here }, Pull::EARTH);
        let (sand, rock) = (of(0.1), of(0.9));
        assert!(
            sand.wide > 1.5 * rock.wide && rock.deep > 1.2 * sand.deep,
            "{sand:?} {rock:?}"
        );
    }

    /// Down a steep way the water's speed goes over without a jump from river
    /// to edge, to fall, to pool, to river: what is drawn on it has no seam.
    #[test]
    fn water_gathers_speed_falls_and_calms_without_a_jump() {
        let (slope, hard, over, each) = (0.12, 0.8, 9.0, 4.0);
        let at = |down: f64| {
            let level = 900.0 - down * slope;
            let near = near_steps(level, slope, hard, over);
            with_steps(1.6, &near, each, crate::gravity::EARTH)
        };
        let leaves = crate::falling_water::leaves(each, crate::gravity::EARTH);
        let (mut most, mut least, mut jump) = (0.0f64, f64::MAX, 0.0f64);
        let mut last = at(0.0);
        const STEP: f64 = 0.02;
        for k in 1..200_000 {
            let down = f64::from(k) * STEP;
            let own = at(down);
            most = most.max(own);
            least = least.min(own);
            // (At the foot it strikes the pool: that is a jump in truth, and
            // lies in the spray.)
            let foot = near_steps(900.0 - down * slope, slope, hard, over).past < 0.5;
            if !foot {
                jump = jump.max((own - last).abs() / STEP);
            }
            last = own;
        }
        println!(
            "from {least:.1} to {most:.1} m/s, over the edge with {leaves:.1}; at most {jump:.1} m/s more in a metre"
        );
        assert!((1.5..1.8).contains(&least) && most > 25.0);
        // Over the edge itself it is as fast on the one side as on the other.
        let edge = (0..100_000)
            .map(|k| f64::from(k) * STEP)
            .find(|d| {
                let near = |d: f64| {
                    near_steps(900.0 - d * slope, slope, hard, over)
                        .fell
                        .is_some()
                };
                near(d + STEP) && !near(*d)
            })
            .expect("an edge");
        assert!((at(edge) - leaves).abs() < 0.2 && (at(edge + STEP) - leaves).abs() < 1.2);
    }

    #[test]
    fn steep_rivers_fall_in_steps_and_never_rise() {
        let mut last = (f64::MIN, 0.0);
        let mut steepest: f64 = 0.0;
        for k in 0..400_000 {
            let level = f64::from(k) * 0.01;
            let (stands, times, _) = stairs(level, 0.12, 0.8, 9.0);
            assert!(
                stands >= last.0 - 1.0e-6,
                "{level}: {stands} after {}",
                last.0
            );
            assert!((stands - level).abs() < 130.0);
            steepest = steepest.max(times);
            last = (stands, times);
        }
        println!("a fall is {steepest:.0} times as steep as the way");
        assert!(steepest > 20.0);
        assert_eq!(
            stairs(900.0, 0.01, 0.9, 9.0),
            (900.0, 1.0, 0.0),
            "gentle ways are even"
        );
        assert_eq!(
            stairs(900.0, 0.2, 0.1, 9.0),
            (900.0, 1.0, 0.0),
            "soft rock wears even"
        );
    }

    /// Below a fall the water stands at least as high as wherever it has to
    /// go to next: no river climbs out of a pit.
    #[test]
    fn water_never_climbs_below_a_fall() {
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        let falls = rivers.falls(planet, 60.0, |_| true);
        let (mut most, mut seen) = (0.0f64, 0);
        for k in falls.iter().step_by(11).flat_map(|(foot, ..)| {
            let cell = cell_of(PatchId::containing(*foot, GRID));
            let (from, many) = rivers.cells[&cell];
            rivers.near[from as usize..(from + many) as usize].iter()
        }) {
            let Some(curve) = rivers.close_curve(planet, *k) else {
                continue;
            };
            if curve.5.is_none() || rivers.knots[*k as usize].lake {
                continue;
            }
            seen += 1;
            let mut lowest = f64::MAX;
            for s in 0..=600 {
                let level = rivers.stand(&curve, f64::from(s) / 600.0, 9.0, 0.0).level;
                most = most.max(level - lowest);
                lowest = lowest.min(level);
            }
        }
        println!("{seen} steep stretches; at most {most:.1} m up again");
        assert!(seen > 50 && most < 4.0);
    }

    /// The edge of a great fall is a horseshoe; that of a small one is not.
    #[test]
    fn great_falls_eat_back_in_their_middle() {
        assert_eq!(eaten_back(60.0, 10.0, 0.0), 0.0);
        assert!(eaten_back(6000.0, 100.0, 0.0) > 60.0);
        assert!(eaten_back(6000.0, 100.0, 1.0) < 1.0);
    }

    #[test]
    fn lakes_lie_level_and_hold_their_water() {
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        let lakes = rivers.lakes();
        let wet = rivers.shores.values().filter(|s| s.wet).count();
        let area = wet as f64 * 1.222 * 1.222;
        let greatest = lakes
            .iter()
            .max_by(|a, b| a.area.total_cmp(&b.area))
            .unwrap();
        println!(
            "{} lakes, {area:.0} km2; the greatest {greatest:?}",
            lakes.len()
        );
        assert!(lakes.len() > 100);
        // From each lake's deepest place outward: water, all at one height,
        // until ground stands out of it.
        let (mut shores, mut walls) = (0, 0);
        for lake in lakes.iter().step_by((lakes.len() / 150).max(1)) {
            let (a, b) = (lake.at.any_orthonormal_vector(), lake.at);
            for turn in 0..6 {
                let turn = f64::from(turn) * 1.047;
                let way = a * turn.cos() + b.cross(a) * turn.sin();
                let mut was_wet = false;
                for step in 0..1500 {
                    let d = (lake.at + way * (f64::from(step) * 40.0 / planet.radius)).normalize();
                    let (ground, water) = planet.ground_and_water(d, 40.0);
                    let wet = water.is_some_and(|w| w.deep > 0.0);
                    if was_wet && !wet {
                        shores += 1;
                        // Dry ground must stand over the lake.
                        if ground.value < lake.level - 3.0 && water.is_none_or(|w| w.lake.is_some())
                        {
                            walls += 1;
                            println!(
                                "wall {:.0} m, {step} steps out, {water:?}",
                                lake.level - ground.value
                            );
                        }
                        break;
                    }
                    was_wet = wet;
                }
            }
        }
        println!("{shores} shores, {walls} where the water would stand as a wall");
        assert!(shores > 100 && walls * 25 < shores, "{walls} of {shores}");
    }

    #[test]
    fn creeks_run_down_to_their_river_and_fork() {
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        let began = std::time::Instant::now();
        let (mut some, mut many, mut over, mut asked) = (0, 0, 0, 0);
        for k in (0..rivers.knots.len() as u32).step_by(1201) {
            let creeks = rivers.creeks_of(planet, k);
            asked += 1;
            some += usize::from(!creeks.is_empty());
            for c in creeks.iter() {
                many += 1;
                assert!(c.1[0] >= c.1[1] && c.1[1] >= c.1[2], "{:?}", c.1);
                let lay = planet.with_rivers_only(c.0[1].normalize(), 120.0);
                over += usize::from(c.1[1] > lay + 0.5);
            }
        }
        let each = began.elapsed().as_secs_f64() / f64::from(asked) * 1000.0;
        println!(
            "{some} of {asked} have creeks, {many} stretches, {over} over the ground; {each:.2} ms each"
        );
        assert!(some * 5 > asked as usize && over == 0);
    }

    /// The owner: "what about naturally occurring creeks and the likes that
    /// dont have rivers flowing to them?" Land between rivers has brooks of
    /// its own: down to the sea, or into the ground where the ground drinks.
    /// They run down all their way, never over the ground, and carry water.
    #[test]
    fn brooks_run_where_no_river_does() {
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        let (mut land, mut reached, mut stretches, mut over, mut wet, mut to_sea) =
            (0, 0, 0, 0, 0, 0);
        let mut seen = std::collections::HashSet::new();
        for k in 0..6000u32 {
            let y = 0.9 - 1.8 * (f64::from(k) + 0.5) / 6000.0;
            let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
            let d = DVec3::new(r * turn.cos(), y, r * turn.sin());
            if planet.unwatered(d, 400.0).value < 2.0 {
                continue;
            }
            land += 1;
            let id = PatchId::containing(d, lakes::FINE);
            let brooks = rivers.brooks_by(planet, id);
            if brooks.is_empty() || !seen.insert(cell_of(id)) {
                continue;
            }
            reached += 1;
            for c in brooks.iter() {
                stretches += 1;
                assert!(c.1[0] >= c.1[1] && c.1[1] >= c.1[2], "{:?}", c.1);
                let lay = planet.with_rivers_only(c.0[1].normalize(), 120.0);
                over += usize::from(c.1[1] > lay + 0.5);
                to_sea += usize::from(c.1[2] < 0.5);
                // Whoever goes across it finds water. (It winds a little
                // about the line it is laid on.)
                let middle = c.at(0.5).normalize();
                let across = middle.cross(c.along(0.5)).normalize_or_zero();
                wet += usize::from((-10..=10).any(|i| {
                    let to = (middle + across * (f64::from(i) * 5.0 / planet.radius)).normalize();
                    planet
                        .ground_and_water(to, 2.0)
                        .1
                        .is_some_and(|w| w.deep > 0.0)
                }));
            }
        }
        println!(
            "of {land} places on land {reached} lie by a brook; {stretches} stretches, {over} over \
             the ground, {wet} with water in the middle, {to_sea} at the sea"
        );
        assert!(
            reached * 60 > land && reached * 4 < land,
            "{reached} of {land}"
        );
        assert!(over == 0 && wet * 10 > stretches * 7 && to_sea > 0);
    }

    #[test]
    fn no_river_runs_on_a_dam() {
        // How far the water stands over the land beside it: where it falls,
        // and anywhere on steep ways.
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        let (mut asked, mut over) = (0, 0);
        for k in (0..rivers.knots.len() as u32).step_by(211) {
            let Some(curve) = rivers.close_curve(planet, k) else {
                continue;
            };
            if curve.4.is_none() || rivers.knots[k as usize].lake {
                continue;
            }
            let aside = 0.5 * Size::of(curve.2, 0.02, &curve.3[0], Pull::EARTH).wide + 130.0;
            for t in [0.2, 0.45, 0.7] {
                let on = curve.at(t).normalize();
                let at = rivers.unbent(on);
                let across = on.cross(curve.along(t)).normalize();
                let level = curve.level(t).0;
                let beside = |by: f64| {
                    let d = (at + across * (by / planet.radius)).normalize();
                    planet.height(d, 5.0).value
                };
                asked += 1;
                over += usize::from(beside(-aside).max(beside(aside)) < level - 12.0);
            }
        }
        println!("{over} of {asked} places on steep ways stand over both sides");
        // (Steep mountain streams come down in steps, and at some of those the
        // water has not yet cut in: under four in a hundred, by some 20 m.)
        assert!(over * 25 < asked, "{over} of {asked}");
    }

    #[test]
    fn no_stretch_of_a_river_runs_dry() {
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        let (mut runs, mut dry) = (0, 0);
        for k in (0..rivers.knots.len() as u32).step_by(2003) {
            let Some(curve) = rivers.curve(k) else {
                continue;
            };
            let at = curve.at(0.5).normalize();
            let across = at.cross(curve.along(0.5)).normalize();
            let deepest = (-400..=400)
                .filter_map(|m| {
                    let d = (at + across * f64::from(m) / planet.radius).normalize();
                    rivers
                        .carve(
                            planet,
                            d,
                            1.0,
                            [Field::constant(curve.level(0.5).0 + 3.0); 2],
                            0.0,
                        )
                        .1
                })
                .map(|w| w.deep)
                .fold(f64::MIN, f64::max);
            let (_, change) = curve.level(0.5);
            let slope = -change / (curve.along(0.5).length() * planet.radius);
            let size = Size::of(curve.2, slope.min(0.08), &curve.3[0], Pull::EARTH);
            runs += 1;
            if deepest < 0.35 * size.deep {
                dry += 1;
                println!(
                    "{deepest:.1} of {size:?} falls {slope:.4} at {:?} {:?}",
                    curve.1, curve.3[0]
                );
            }
        }
        println!("{dry} of {runs} stretches are dry or nearly");
        assert!(dry * 50 < runs, "{dry} of {runs}");
    }

    #[test]
    fn land_far_from_rivers_costs_no_more_than_before() {
        let planet = earth();
        planet.rivers();
        let spots: Vec<DVec3> = (0..900)
            .map(|k| {
                let y = 1.0 - (2.0 * f64::from(k) + 1.0) / 900.0;
                let a = 2.399_963 * f64::from(k);
                let r = (1.0 - y * y).sqrt();
                DVec3::new(r * a.sin(), y, r * a.cos())
            })
            .filter(|d| planet.unwatered(*d, 500.0).value > 20.0)
            // As a patch asks: many points close together.
            .flat_map(|d| {
                let (a, b) = (d.any_orthonormal_vector(), d);
                (0..100).map(move |k| {
                    let turn = 2.4 * f64::from(k);
                    let way = a * turn.cos() + b.cross(a) * turn.sin();
                    (d + way * (f64::from(k) / 6_371_000.0)).normalize()
                })
            })
            .collect();
        let time = |f: &dyn Fn(DVec3) -> f64| {
            let began = std::time::Instant::now();
            let sum: f64 = spots.iter().map(|d| f(*d)).sum();
            assert!(sum.is_finite());
            began.elapsed().as_secs_f64() / spots.len() as f64 * 1.0e6
        };
        // (Creeks are laid the first time that one comes by.)
        time(&|d| planet.ground_and_water(d, 2.0).0.value);
        let without = time(&|d| planet.unwatered(d, 2.0).value);
        // (The sand that is laid on it afterwards is no river's doing.)
        let with = time(&|d| planet.built(d, 2.0, planet.rivers(), 0.0).0.value);
        let near = spots
            .iter()
            .filter(|d| planet.ground_and_water(**d, 2.0).1.is_some())
            .count();
        println!(
            "a point of land: {without:.1} us without rivers, {with:.1} with; {near} of {} lie in a valley",
            spots.len()
        );
        // (A loose bound: other tests run beside this one.)
        assert!(with < 1.8 * without, "{with:.1} for {without:.1}");
    }

    #[test]
    fn the_slope_told_is_the_slope_there() {
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        let (mut worst, mut many): (f64, usize) = (0.0, 0);
        for k in (0..rivers.knots.len() as u32).step_by(1511) {
            let Some(curve) = rivers.curve(k) else {
                continue;
            };
            let middle = curve.at(0.4).normalize();
            let across = middle.cross(curve.along(0.4)).normalize();
            for step in [-700.0, -160.0, -31.0, 9.0, 53.0, 420.0] {
                let d = (middle + across * step / planet.radius).normalize();
                let flat = [Field::constant(curve.level(0.4).0 + 90.0); 2];
                let here = rivers.carve(planet, d, 1.0, flat, 0.0).0[0];
                let hair = 0.05 / planet.radius;
                let there = (d + across * hair).normalize();
                let back = (d - across * hair).normalize();
                let measured = (rivers.carve(planet, there, 1.0, flat, 0.0).0[0].value
                    - rivers.carve(planet, back, 1.0, flat, 0.0).0[0].value)
                    / 0.1;
                let told = here.slope.dot(across) / planet.radius;
                many += 1;
                if (told - measured).abs() > 0.05 {
                    worst += 1.0;
                }
            }
        }
        // At a crease between two stretches the two may differ.
        println!("{worst} of {many} differ");
        assert!(worst < 0.04 * many as f64);
    }
}
