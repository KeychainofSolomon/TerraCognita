//! The surfaces of what lives in the sea, each grown by the process that
//! makes it. See `docs/research/sea.md`.
//!
//! The same principle as for the bark of trees: a surface is the trace of
//! how a thing grew. So none of these is a noise that happens to look right.
//! Each picture follows what makes the real one:
//!
//! - **Cups.** Polyps bud where there is room. Each sits in a cup with a
//!   wall, crossed by upright plates in multiples of six, long and short in
//!   turn. Most corals.
//! - **Maze.** Polyps that divide and never wall themselves off share
//!   valleys. Wall and valley each keep the other at a distance, which is
//!   run here until it settles. Brain corals.
//! - **Plates.** One great polyp: plates from its mouth to its rim, and new,
//!   shorter ones set in wherever the old have grown too far apart.
//!   Mushroom coral, lettuce coral.
//! - **Shell.** The rim adds layer upon layer. Every layer is a line, close
//!   together in lean seasons; folds of the rim leave ribs.
//! - **Sponge.** Water goes in through many small pores and out through few
//!   large ones, by canals that run together towards them.
//! - **Warts.** Skin over muscle: wrinkles across the body, where it
//!   shortens, and warts in rows, large ones and small ones between.
//! - **Net.** Small plates under the skin that meet in a net, with a blunt
//!   spine at every joint. Sea stars.
//! - **Blade.** The rim of a blade grows faster than its middle and has to
//!   buckle: ruffles that die away inwards. Kelp and other weeds.
//! - **Veins.** Straight veins side by side, tied by cross veins; old ends
//!   grown over with specks. Sea grasses.
//! - **Rings.** A tube built from its mouth, collar upon collar. Worms.
//! - **Glass.** A square lattice with crossed braces in every second cell;
//!   the others are open. Venus' flower basket.
//! - **Barbs.** A rib with barbs on both sides and water between them.
//!   Feather stars, sea pens, plumes.
//! - **Bell.** Clear jelly with canals from the middle to the rim, forked
//!   between the first ones, and a ring canal. Jellyfish.
//! - **Column.** Muscles up a soft wall, and rows of suckers. Anemones.
//! - **Tubes.** A branch lengthens from one polyp at its tip; the others bud
//!   below it on a spiral and lean after it, each a scale with a mouth.
//!   Staghorn and table corals.
//! - **Honeycomb.** Cups so close that neighbours share their walls.
//! - **Bubbles.** Bags blown up with water until they press on each other.
//! - **Knobs.** Swellings of the colony, all over small cups.
//! - **Thorns.** A horny rod with thorns in rows. Black corals.
//! - **Joints.** Lime and horn in turn, so that a rod can bend. Bamboo coral.
//! - **Mesh.** Twigs in one plane that fuse wherever they touch. Sea fans.
//! - **Pigment.** Cells along a shell's rim set each other off to make dye
//!   and then must rest. The rim moves on, so time is drawn as space: slanting
//!   lines that end where two meet.
//! - **Scutes.** Ribs whose rim flares now and then, and is left standing.
//! - **Flakes.** Thin layers with torn rims, laid down anyhow. Oysters.
//! - **Test.** An urchin's shell: five double rows of plates with knobs for
//!   the spines, and between them five with pores for the feet.
//! - **Petals.** The same flattened: the pores draw five petals.
//! - **Sieve.** A blade that tears as it stretches: small holes near the
//!   foot, wide ones further out.
//! - **Crust.** Lime weeds that spread from many points in rings, and heave
//!   up their rims where they meet.
//! - **Gills.** Thin sheets folded side by side, with vessels across.
//!
//! **They can change.** A surface is grown from a few numbers that a line can
//! inherit and change, [`Traits`], within the [`Bounds`] of its kind of
//! surface. What stands in the world has the middle ones; the evolution lab
//! lets them drift. How that follows real evolution is in `docs/research/sea.md`.
//!
//! As with bark, all pictures share one average tone, so that nothing
//! changes its colour when it is too far for its figures to be seen.

use crate::seed::mix;
use std::f32::consts::TAU;

/// What its surface is. The number is the picture's place, plus one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skin {
    Plain = 0,
    Cups = 1,
    Maze = 2,
    Plates = 3,
    Shell = 4,
    Sponge = 5,
    Warts = 6,
    Net = 7,
    Blade = 8,
    Veins = 9,
    Rings = 10,
    Glass = 11,
    Barbs = 12,
    Bell = 13,
    Column = 14,
    Tubes = 15,
    Honeycomb = 16,
    Bubbles = 17,
    Knobs = 18,
    Thorns = 19,
    Joints = 20,
    Mesh = 21,
    Pigment = 22,
    Scutes = 23,
    Flakes = 24,
    Test = 25,
    Petals = 26,
    Sieve = 27,
    Crust = 28,
    Gills = 29,
}

/// How many pictures there are.
pub const COUNT: usize = 29;

/// The numbers a surface is grown from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traits {
    /// Size of its figures against the usual one.
    pub scale: f32,
    /// How far apart they stand.
    pub open: f32,
    /// How far they stray from a regular order.
    pub wild: f32,
    /// How high they stand, from 0 to 1.
    pub relief: f32,
    /// Something that comes in whole numbers: plates of a cup, ribs, rows.
    pub count: u8,
}

/// Between what a kind of surface can vary, taken widely from living
/// relatives. Counts are those that occur, in order.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub scale: (f32, f32),
    pub open: (f32, f32),
    pub wild: (f32, f32),
    pub relief: (f32, f32),
    pub counts: &'static [u8],
}

const fn within(open: (f32, f32), wild: (f32, f32), counts: &'static [u8]) -> Bounds {
    Bounds {
        scale: (0.5, 2.2),
        open,
        wild,
        relief: (0.25, 1.0),
        counts,
    }
}

impl Skin {
    /// Whether its picture has holes: the water between barbs, the open
    /// cells of a lattice, the tears in a blade. Only what is thin may wear
    /// such a surface. On a solid the holes would open onto nothing, and
    /// the body would be seen in pieces.
    pub fn holes(self) -> bool {
        matches!(self, Skin::Glass | Skin::Barbs | Skin::Mesh | Skin::Sieve)
    }

    /// The nearest surface without holes: what a solid wears in its place.
    pub fn whole(self) -> Skin {
        match self {
            Skin::Sieve => Skin::Blade,
            Skin::Barbs => Skin::Gills,
            Skin::Mesh => Skin::Knobs,
            Skin::Glass => Skin::Sponge,
            other => other,
        }
    }

    pub const ALL: [Skin; COUNT + 1] = [
        Skin::Plain,
        Skin::Cups,
        Skin::Maze,
        Skin::Plates,
        Skin::Shell,
        Skin::Sponge,
        Skin::Warts,
        Skin::Net,
        Skin::Blade,
        Skin::Veins,
        Skin::Rings,
        Skin::Glass,
        Skin::Barbs,
        Skin::Bell,
        Skin::Column,
        Skin::Tubes,
        Skin::Honeycomb,
        Skin::Bubbles,
        Skin::Knobs,
        Skin::Thorns,
        Skin::Joints,
        Skin::Mesh,
        Skin::Pigment,
        Skin::Scutes,
        Skin::Flakes,
        Skin::Test,
        Skin::Petals,
        Skin::Sieve,
        Skin::Crust,
        Skin::Gills,
    ];

    /// Metres that one picture covers around and along a grown body; 0 where
    /// it is fitted to the body itself, once or a whole number of times.
    /// Figures a few millimetres across are drawn about three times life
    /// size, or nobody would ever see them; the sky does the same with its
    /// moons.
    pub const fn covers(self) -> (f32, f32) {
        match self {
            Skin::Plain => (1.0, 1.0),
            Skin::Cups | Skin::Honeycomb | Skin::Knobs => (0.17, 0.17),
            Skin::Maze | Skin::Sponge | Skin::Crust => (0.36, 0.36),
            Skin::Warts => (0.18, 0.18),
            Skin::Net => (0.13, 0.13),
            Skin::Bubbles => (0.22, 0.22),
            Skin::Tubes => (0.13, 0.17),
            Skin::Thorns => (0.08, 0.16),
            Skin::Joints => (0.10, 0.60),
            Skin::Rings => (0.12, 0.16),
            Skin::Glass => (0.10, 0.10),
            Skin::Column | Skin::Gills => (0.16, 0.20),
            Skin::Blade | Skin::Sieve => (0.0, 0.70),
            Skin::Veins => (0.0, 0.45),
            Skin::Mesh => (0.30, 0.30),
            Skin::Plates
            | Skin::Shell
            | Skin::Scutes
            | Skin::Flakes
            | Skin::Pigment
            | Skin::Barbs
            | Skin::Bell
            | Skin::Test
            | Skin::Petals => (0.0, 0.0),
        }
    }

    pub const fn bounds(self) -> Bounds {
        const SOME: (f32, f32) = (0.75, 1.45);
        const TAME: (f32, f32) = (0.3, 1.8);
        match self {
            // Stony corals keep to six and its doubles.
            Skin::Cups | Skin::Honeycomb => within(SOME, TAME, &[6, 12, 24]),
            Skin::Plates => within((0.7, 1.5), TAME, &[1, 2, 3]),
            Skin::Shell | Skin::Scutes => within((0.6, 1.8), (0.0, 2.0), &[0, 2, 3, 4, 5, 6, 8]),
            Skin::Sponge => within((0.7, 1.4), TAME, &[3, 4, 5, 6, 7, 8]),
            Skin::Blade | Skin::Sieve => within(SOME, (0.2, 2.2), &[2, 3, 4, 5, 6, 8]),
            Skin::Veins => within(SOME, TAME, &[3, 5, 7, 9, 11]),
            Skin::Rings => within((0.6, 1.6), (0.2, 1.8), &[6, 8, 11, 14, 18]),
            Skin::Barbs => within((0.7, 1.3), (0.5, 1.5), &[10, 13, 16, 20, 26]),
            Skin::Column => within(SOME, TAME, &[8, 12, 16, 24]),
            Skin::Thorns => within(SOME, TAME, &[4, 5, 6, 8, 10]),
            Skin::Joints => within((0.6, 1.8), (0.2, 1.8), &[2, 3, 4, 5, 6]),
            Skin::Gills => within(SOME, TAME, &[8, 10, 12, 14, 18]),
            // Built on fours, on fives or on squares, and never otherwise.
            Skin::Bell => within(SOME, TAME, &[2]),
            Skin::Test | Skin::Petals => within(SOME, (0.2, 1.4), &[5]),
            Skin::Glass => within((0.8, 1.2), (0.0, 0.0), &[4]),
            _ => within(SOME, TAME, &[1]),
        }
    }

    /// The middle of what it can be: how it stands in the world.
    pub const fn usual(self) -> Traits {
        let count = match self {
            Skin::Cups | Skin::Honeycomb | Skin::Column | Skin::Gills => 12,
            Skin::Plates | Skin::Bell => 2,
            Skin::Shell | Skin::Scutes | Skin::Blade | Skin::Glass | Skin::Joints => 4,
            Skin::Sponge | Skin::Test | Skin::Petals => 5,
            Skin::Sieve => 3,
            Skin::Veins => 7,
            Skin::Rings => 11,
            Skin::Barbs => 16,
            Skin::Thorns => 6,
            _ => 1,
        };
        Traits {
            scale: 1.0,
            open: 1.0,
            wild: 1.0,
            relief: 0.8,
            count,
        }
    }
}

/// Points along the side of a picture.
pub const SIDE: u32 = 128;
const N: usize = SIDE as usize;

/// A spot of a picture: how high it stands and a tone of its own, both from
/// 0 to 1, and whether anything is there at all.
#[derive(Clone, Copy, Default)]
struct Spot {
    high: f32,
    tone: f32,
    there: f32,
}

type Field = Vec<Spot>;

struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = mix(self.0.wrapping_add(0x9e37_79b9_7f4a_7c15));
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The shorter way between two places on a picture that repeats.
fn wrap(d: f32) -> f32 {
    d - d.round()
}

/// Soft noise from 0 to 1 with so many bumps across and along the picture.
fn bumps(u: f32, v: f32, across: i32, along: i32, salt: u64) -> f32 {
    let lot = |x: i32, y: i32| {
        let (x, y) = (x.rem_euclid(across) as u64, y.rem_euclid(along) as u64);
        (mix(x ^ (y << 20) ^ (salt << 40)) >> 40) as f32 / (1u64 << 24) as f32
    };
    let (x, y) = (u * across as f32, v * along as f32);
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(0.0, 1.0, x - i), smooth(0.0, 1.0, y - j));
    let at = |a: i32, b: i32| lot(i as i32 + a, j as i32 + b);
    let low = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let high = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    low + (high - low) * fy
}

/// Asks a rule for every spot. `u` runs around, `v` along, both 0 to 1.
fn drawn(rule: impl Fn(f32, f32) -> Spot) -> Field {
    (0..N * N)
        .map(|k| {
            rule(
                ((k % N) as f32 + 0.5) / N as f32,
                ((k / N) as f32 + 0.5) / N as f32,
            )
        })
        .collect()
}

fn solid(high: f32, tone: f32) -> Spot {
    Spot {
        high: high.clamp(0.0, 1.0),
        tone: tone.clamp(0.0, 1.0),
        there: 1.0,
    }
}

/// Buds one after another, each where most room is left, until no gap wider
/// than `room` remains. Returns their places, and how far each is from its
/// nearest neighbour.
fn budded(room: f32, seed: u64) -> Vec<(f32, f32, f32)> {
    let mut dice = Dice(seed);
    let mut all: Vec<(f32, f32)> = vec![(dice.roll(), dice.roll())];
    let far = |all: &[(f32, f32)], p: (f32, f32), but: usize| {
        all.iter()
            .enumerate()
            .filter(|(k, _)| *k != but)
            .map(|(_, q)| wrap(p.0 - q.0).hypot(wrap(p.1 - q.1)))
            .fold(9.0, f32::min)
    };
    loop {
        let best = (0..260)
            .map(|_| (dice.roll(), dice.roll()))
            .map(|p| (far(&all, p, usize::MAX), p))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .expect("some were tried");
        if best.0 < room {
            break;
        }
        all.push(best.1);
    }
    (0..all.len())
        .map(|k| (all[k].0, all[k].1, far(&all, all[k], k)))
        .collect()
}

fn cups(t: Traits) -> Field {
    let polyps = budded(0.165 * t.open, 11);
    let count = polyps.len() as f32;
    drawn(|u, v| {
        // The nearest polyp, measured in its own size.
        let (k, near) = polyps
            .iter()
            .enumerate()
            .map(|(k, p)| (k, wrap(u - p.0).hypot(wrap(v - p.1)) / p.2))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .expect("there are polyps");
        let p = polyps[k];
        // The first to bud are the oldest and have grown widest.
        let wide = 0.47 / t.open.max(1.0).sqrt() - 0.13 * t.wild * k as f32 / count;
        let r = near / wide;
        let turn = wrap(v - p.1).atan2(wrap(u - p.0)) / TAU + k as f32 * 0.377;
        // Half the plates reach the middle, half of them stop on the way.
        let plate = |n: f32, shift: f32| {
            let x = turn * n + shift;
            1.0 - smooth(0.10, 0.34, (x - x.round()).abs())
        };
        let half = f32::from(t.count) * 0.5;
        let first = plate(half, 0.0);
        let second = plate(half, 0.5) * smooth(0.45, 0.62, r);
        let plates = first.max(second);
        let wall = (-((r - 1.0) / 0.17).powi(2)).exp();
        let grain = bumps(u, v, 40, 40, 5);
        let high = if r < 1.0 {
            // The pit, its plates, and the small knot in its middle.
            let pit = 0.10 + 0.28 * r * r;
            let knot = 0.35 * (1.0 - smooth(0.10, 0.24, r));
            pit + plates * 0.34 * smooth(0.12, 0.4, r) + knot + 0.52 * wall
        } else {
            // Outside the wall the plates run on a little as ribs.
            let ribs = plates * 0.22 * (1.0 - smooth(1.0, 1.45, r));
            0.36 + 0.52 * wall + ribs + 0.12 * grain
        };
        solid(high, 1.0 - smooth(0.55, 1.05, r))
    })
}

fn maze(t: Traits) -> Field {
    // Each spot is drawn to be what its near neighbours are, and not what
    // those a little further off are. Repeated, that settles into walls and
    // valleys of one width that wind and never cross.
    let mut dice = Dice(23);
    let mut now: Vec<f32> = (0..N * N).map(|_| dice.roll() * 2.0 - 1.0).collect();
    const R: i32 = 9;
    let mut kernel = Vec::new();
    for y in -R..=R {
        for x in -R..=R {
            let r2 = (x * x + y * y) as f32;
            let (a, b) = (10.0 * t.open, 31.0 * t.open);
            let near = (-r2 / a).exp() / a;
            let far = (-r2 / b).exp() / b;
            if r2 <= (R * R) as f32 {
                kernel.push((x, y, near - far));
            }
        }
    }
    let n = N as i32;
    let at = |f: &[f32], x: i32, y: i32| f[(y.rem_euclid(n) * n + x.rem_euclid(n)) as usize];
    for _ in 0..18 {
        now = (0..n * n)
            .map(|k| {
                let (x, y) = (k % n, k / n);
                let pull: f32 = kernel
                    .iter()
                    .map(|(a, b, w)| w * at(&now, x + a, y + b))
                    .sum();
                (pull * 9.0).tanh()
            })
            .collect();
    }
    // Rounded: from the bottom of a valley to the crest of a wall.
    let round: Vec<f32> = (0..n * n)
        .map(|k| {
            let (x, y) = (k % n, k / n);
            let mut sum = 0.0;
            for b in -2..=2 {
                for a in -2..=2 {
                    sum += at(&now, x + a, y + b);
                }
            }
            0.5 + 0.5 * (sum / 25.0)
        })
        .collect();
    // The plates run from the crest down into the valley, side by side. So
    // specks are smeared along the slope, which draws them out into lines.
    let specks: Vec<f32> = (0..N * N).map(|_| dice.roll()).collect();
    (0..n * n)
        .map(|k| {
            let (x, y) = ((k % n) as f32, (k / n) as f32);
            let mut sum = at(&specks, k % n, k / n);
            let mut count = 1.0;
            for way in [-1.0f32, 1.0] {
                let (mut px, mut py) = (x, y);
                for _ in 0..5 {
                    let (i, j) = (px.round() as i32, py.round() as i32);
                    let gx = at(&round, i + 1, j) - at(&round, i - 1, j);
                    let gy = at(&round, i, j + 1) - at(&round, i, j - 1);
                    let len = gx.hypot(gy).max(1.0e-4);
                    px += way * gx / len;
                    py += way * gy / len;
                    sum += at(&specks, px.round() as i32, py.round() as i32);
                    count += 1.0;
                }
            }
            let plate = smooth(0.38, 0.62, sum / count);
            let h = round[k as usize];
            // The crest itself has a shallow groove.
            let groove = 0.16 * smooth(0.90, 0.99, h);
            solid(
                0.10 + 0.72 * smooth(0.12, 0.86, h) - groove
                    + 0.26 * plate * (1.0 - (2.0 * h - 1.0).powi(2)).max(0.12),
                1.0 - h,
            )
        })
        .collect()
}

/// `v` runs from the mouth out to the rim.
fn plates(t: Traits) -> Field {
    drawn(|u, v| {
        let stray = (bumps(u, v, 4, 5, 31) - 0.5) * 0.020 * t.wild;
        let set_of = f32::from(t.count);
        let mut high = 0.12;
        // Every new set stands in the gaps of all before it, starts further
        // out, and stays lower.
        for (set, (many, start)) in [(1.0, 0.0), (1.0, 0.12), (2.0, 0.34), (4.0, 0.60)]
            .iter()
            .enumerate()
        {
            let shift = if set == 0 { 0.0 } else { 0.5 };
            let many = many * set_of;
            let x = (u + stray) * many + shift;
            let off = (x - x.round()).abs() / many * set_of * 0.5;
            // Teeth along the top of each.
            let teeth = 0.85 + 0.15 * (v * TAU * (14.0 + 6.0 * set as f32)).sin();
            let top = (0.95 - 0.14 * set as f32) * teeth;
            let grown = smooth(*start, start + 0.10, v);
            high = f32::max(high, top * grown * (1.0 - smooth(0.006, 0.030, off)));
        }
        solid(high, 1.0 - v)
    })
}

/// `v` runs from the hinge to the rim: the first layer to the last.
fn shell(t: Traits) -> Field {
    // Seasons: how much was added each time. Growth slows with age.
    let mut dice = Dice(41);
    let mut lines = vec![0.0f32];
    let mut at = 0.0;
    while at < 1.0 {
        let season = 0.5 + 0.5 * (at * TAU * 3.5).sin();
        at += (0.022 + 0.050 * season)
            * t.open
            * (1.0 + 0.4 * t.wild * (2.0 * dice.roll() - 1.0)).max(0.3)
            * (1.15 - 0.55 * at);
        lines.push(at);
    }
    drawn(|u, v| {
        // The rim is folded: it is further on at the ribs, so every line
        // bends out over them.
        let rib = if t.count == 0 {
            0.0
        } else {
            0.5 + 0.5 * (u * TAU * f32::from(t.count)).cos()
        };
        let place = v - 0.030 * rib + 0.012 * (bumps(u, 0.5, 9, 1, 42) - 0.5);
        let k = lines
            .partition_point(|l| *l <= place)
            .clamp(1, lines.len() - 1);
        let (from, to) = (lines[k - 1], lines[k]);
        let t = ((place - from) / (to - from)).clamp(0.0, 1.0);
        // Each layer laps out from under the one before it.
        let step = 0.45 + 0.55 * smooth(0.0, 0.30, t) - 0.18 * t;
        // A long pause leaves a dark line.
        let lean = 1.0 - smooth(0.020, 0.050, to - from);
        let fine = 0.92 + 0.08 * bumps(u, v, 60, 3, 43);
        solid(
            (0.22 + 0.42 * step + 0.34 * rib) * fine,
            0.25 + 0.6 * lean * (1.0 - t),
        )
    })
}

fn sponge(t: Traits) -> Field {
    // Few outlets, and pores budded between.
    let outs = budded(0.40 * t.open, 57);
    let pores = budded(0.052, 58);
    drawn(|u, v| {
        let mut near: Vec<(f32, usize)> = outs
            .iter()
            .enumerate()
            .map(|(k, p)| (wrap(u - p.0).hypot(wrap(v - p.1)), k))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (r, k) = near[0];
        let p = outs[k];
        let turn = wrap(v - p.1).atan2(wrap(u - p.0)) / TAU;
        // Canals run in to it, and join as they come: there are twice as
        // many further out.
        let bend = (bumps(u, v, 7, 7, 59 + k as u64) - 0.5) * 0.14 * t.wild;
        let many = f32::from(t.count);
        let canal = |many: f32, wide: f32| {
            let x = (turn + bend) * many + k as f32 * 0.3;
            1.0 - smooth(wide * 0.4, wide, (x - x.round()).abs() / many * r * TAU)
        };
        let inner = canal(many, 0.016) * (1.0 - smooth(0.15, 0.26, r));
        let outer =
            canal(many * 2.0, 0.011) * smooth(0.10, 0.14, r) * (1.0 - smooth(0.22, 0.34, r));
        let mouth = 1.0 - smooth(0.045, 0.070, r);
        let lip = (-((r - 0.082) / 0.020).powi(2)).exp();
        let pore = pores
            .iter()
            .map(|q| wrap(u - q.0).hypot(wrap(v - q.1)))
            .fold(9.0, f32::min);
        let pit = 1.0 - smooth(0.008, 0.020, pore);
        let body = 0.62 + 0.16 * (bumps(u, v, 9, 9, 60) - 0.5);
        solid(
            (body - 0.24 * inner.max(outer) - 0.34 * pit + 0.26 * lip) * (1.0 - mouth)
                + 0.03 * mouth,
            0.5 * lip + 0.35 * bumps(u, v, 5, 5, 61),
        )
    })
}

fn warts(t: Traits) -> Field {
    let large = budded(0.22 * t.open, 71);
    let small = budded(0.085, 72);
    drawn(|u, v| {
        // It shortens along its length, so its skin folds across it.
        let x = v * 13.0 + (bumps(u, v, 5, 7, 73) - 0.5) * 1.5 * t.wild;
        let fold = 0.5 + 0.5 * (x * TAU).cos();
        let deep = 0.4 + 0.6 * bumps(u, v, 6, 5, 74);
        let cone = |all: &[(f32, f32, f32)], share: f32| {
            all.iter()
                .map(|p| 1.0 - wrap(u - p.0).hypot(wrap(v - p.1)) / (p.2 * share))
                .fold(0.0, f32::max)
        };
        let (a, b) = (cone(&large, 0.40), cone(&small, 0.38));
        solid(
            0.30 + 0.16 * fold * deep + 0.50 * smooth(0.0, 0.8, a) + 0.20 * smooth(0.0, 0.8, b),
            smooth(0.15, 0.9, a),
        )
    })
}

fn net(t: Traits) -> Field {
    let plates = budded(0.13 * t.open, 83);
    drawn(|u, v| {
        let mut far: Vec<f32> = plates
            .iter()
            .map(|p| wrap(u - p.0).hypot(wrap(v - p.1)))
            .collect();
        far.sort_by(f32::total_cmp);
        // On a bar two meshes are equally near, at a joint three.
        let bar = 1.0 - smooth(0.0, 0.032, far[1] - far[0]);
        let joint = 1.0 - smooth(0.0, 0.050, far[2] - far[0]);
        // In the meshes the skin is thin, with small soft gills.
        let gills = bumps(u, v, 34, 34, 84);
        solid(
            0.18 + 0.12 * gills + 0.38 * bar + 0.42 * smooth(0.25, 0.9, joint),
            smooth(0.3, 0.9, joint),
        )
    })
}

/// `u` runs from rim to rim, `v` along the blade.
fn blade(t: Traits) -> Field {
    drawn(|u, v| {
        let out = (2.0 * u - 1.0).abs();
        let side = if u < 0.5 { 0.0 } else { 0.43 };
        // How far the rim is too long for the middle: the folds it is forced
        // into are deepest at the rim and split into finer ones there.
        let wide = (v + side) * f32::from(t.count) + (bumps(u, v, 1, 5, 91) - 0.5) * 0.7 * t.wild;
        let ruffle = (wide * TAU).cos() * out.powf(1.6);
        let finer = (wide * TAU * 2.0 + 1.0).cos() * smooth(0.55, 1.0, out) * 0.55;
        // Between middle and rim the sheet bulges in rows.
        let bulge = (v * TAU * 9.0 + side * 9.0).cos()
            * (1.0 - ((out - 0.42) / 0.26).powi(2)).max(0.0)
            * 0.35;
        // The middle is thick and smooth.
        let middle = 1.0 - smooth(0.05, 0.20, out);
        let streak = bumps(u, v, 34, 4, 92) - 0.5;
        solid(
            0.50 + 0.24 * ruffle + 0.16 * finer + 0.20 * bulge + 0.12 * middle + 0.10 * streak,
            0.55 * middle + 0.35 * bumps(u, v, 6, 9, 93),
        )
    })
}

fn veins(t: Traits) -> Field {
    drawn(|u, v| {
        let vein = |n: f32, w: f32| {
            let x = u * n - 0.5;
            1.0 - smooth(w * 0.4, w, (x - x.round()).abs() / n)
        };
        let many = f32::from(t.count);
        let long = vein(many, 0.15 / many).max(0.7 * vein(many * 2.0, 0.08 / many));
        // Cross veins tie each pair of long ones, at places of their own.
        let lane = (u * many).floor();
        let y = v * 9.0 + t.wild * bumps((lane + 0.5) / many, 0.5, i32::from(t.count), 1, 101);
        let tie = 1.0 - smooth(0.02, 0.07, (y - y.round()).abs());
        let specks = smooth(0.74, 0.86, bumps(u, v, 22, 40, 102));
        solid(
            0.42 + 0.34 * long + 0.14 * tie + 0.18 * specks,
            0.75 * specks + 0.2 * bumps(u, v, 3, 6, 103),
        )
    })
}

fn rings(t: Traits) -> Field {
    // Collars of uneven height: it built when there was mud to build with.
    let mut dice = Dice(113);
    let cuts: Vec<f32> = {
        let steps: Vec<f32> = (0..t.count)
            .map(|_| 1.0 + 0.5 * t.wild * (2.0 * dice.roll() - 1.0))
            .collect();
        let sum: f32 = steps.iter().sum();
        let mut at = 0.0;
        steps
            .iter()
            .map(|s| {
                at += s / sum;
                at
            })
            .collect()
    };
    drawn(|u, v| {
        let y = (v + 0.014 * (bumps(u, v, 5, 3, 114) - 0.5)).rem_euclid(1.0);
        let k = cuts.partition_point(|c| *c <= y).min(cuts.len() - 1);
        let from = if k == 0 { 0.0 } else { cuts[k - 1] };
        let t = (y - from) / (cuts[k] - from);
        // Each widens to a lip, and the next begins inside it.
        let lip = 0.30 + 0.52 * t.powf(1.6) * (1.0 - smooth(0.93, 1.0, t));
        solid(
            lip + 0.14 * (bumps(u, v, 26, 8, 115) - 0.5),
            0.7 * smooth(0.6, 0.95, t),
        )
    })
}

fn glass(t: Traits) -> Field {
    drawn(|u, v| {
        let (x, y) = (u * 4.0, v * 4.0);
        let line = |d: f32, w: f32| 1.0 - smooth(w * 0.55, w, d.abs());
        let grid = line(x - x.round(), 0.13 / t.open).max(line(y - y.round(), 0.13 / t.open));
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        // Every second cell is braced, by a pair of struts each way.
        let braced = (i + j) % 2 == 0;
        let (a, b) = (x - x.floor(), y - y.floor());
        let brace = if braced {
            line((a - b).abs() - 0.16, 0.09).max(line((a + b - 1.0).abs() - 0.16, 0.09))
        } else {
            0.0
        };
        let high = grid.max(brace * 0.8);
        Spot {
            high,
            tone: grid,
            there: if high > 0.25 || braced && a.min(b) > 0.42 && a.max(b) < 0.58 {
                1.0
            } else {
                0.0
            },
        }
    })
}

/// `u` runs from side to side, `v` from foot to tip.
fn barbs(t: Traits) -> Field {
    drawn(|u, v| {
        let out = (2.0 * u - 1.0).abs();
        let rib = 1.0 - smooth(0.05, 0.14, out);
        // Barbs lean towards the tip and stand on either side in turn.
        let turn = if u < 0.5 { 0.5 } else { 0.0 };
        let y = v * f32::from(t.count) - out * 2.2 * t.wild + turn;
        let barb = 1.0 - smooth(0.16 / t.open, 0.34 / t.open, (y - y.round()).abs());
        // Joints of the rib.
        let joint = 0.5 + 0.5 * (v * TAU * 32.0).cos();
        let high = (rib * (0.75 + 0.25 * joint)).max(barb * (0.75 - 0.25 * out));
        Spot {
            high,
            tone: out,
            there: f32::from(u8::from(rib > 0.3 || barb > 0.4)),
        }
    })
}

/// `u` runs around the bell, `v` from its middle to its rim.
fn bell(t: Traits) -> Field {
    drawn(|u, v| {
        let canal = |many: f32, shift: f32, from: f32, wide: f32| {
            let x = u * many + shift + (bumps(u, v, 4, 4, 121) - 0.5) * 0.10 * v * t.wild;
            (1.0 - smooth(wide * 0.4, wide, (x - x.round()).abs() / many * (0.25 + v)))
                * smooth(from, from + 0.06, v)
        };
        // Two straight ones to a quarter; between them others that fork.
        let straight = canal(2.0, 0.0, 0.16, 0.012);
        let fork = (v - 0.46).max(0.0) * 0.20 * t.open;
        let forked = canal(2.0, 0.5 + fork, 0.24, 0.010).max(canal(2.0, 0.5 - fork, 0.24, 0.010));
        let ring = (-((v - 0.95) / 0.022).powi(2)).exp();
        let lines = straight.max(forked).max(ring);
        // One of the four stomachs with what it breeds, a horseshoe.
        let (x, y) = ((u - 0.5) * (0.35 + v) * 1.5, v - 0.30);
        let r = x.hypot(y);
        let shoe = (-((r - 0.115) / 0.034).powi(2)).exp() * smooth(-0.10, 0.02, y + 0.06);
        let clear = 0.28 + 0.10 * bumps(u, v, 18, 18, 122);
        solid(clear + 0.40 * lines + 0.52 * shoe, lines.max(shoe))
    })
}

fn column(t: Traits) -> Field {
    drawn(|u, v| {
        // Muscles pull lengthwise; the wall folds between them.
        let many = f32::from(t.count);
        let x = u * many + (bumps(u, v, 4, 3, 131) - 0.5) * 0.5 * t.wild;
        let fold = 0.5 + 0.5 * (x * TAU).cos();
        // Suckers in rows along every second fold, larger towards the top.
        let row = (u * many * 0.5).floor();
        let (a, b) = (
            u * many * 0.5 - row - 0.5,
            v * 8.0 + 0.5 * (row % 2.0) - (v * 8.0 + 0.5 * (row % 2.0)).floor() - 0.5,
        );
        let r = a.hypot(b * 0.9);
        let sucker = 1.0 - smooth(0.17, 0.27, r);
        let dent = 1.0 - smooth(0.05, 0.12, r);
        solid(0.34 + 0.22 * fold + 0.34 * sucker - 0.28 * dent, sucker)
    })
}

/// A lattice of places on a spiral: so many around and along, every second
/// row shifted. Returns where in its cell a spot lies, from -0.5 to 0.5.
fn spiral(u: f32, v: f32, around: f32, along: f32) -> (f32, f32) {
    let y = v * along;
    let row = y.floor();
    let x = u * around + 0.5 * (row.rem_euclid(2.0));
    (x - x.floor() - 0.5, y - row - 0.5)
}

fn tubes(t: Traits) -> Field {
    drawn(|u, v| {
        let stray = (bumps(u, v, 6, 6, 141) - 0.5) * 0.04 * t.wild;
        let mut best = solid(0.20 + 0.10 * bumps(u, v, 30, 30, 142), 0.0);
        // Two lattices set into each other, so that scales overlap.
        for (shift, many) in [(0.0, 5.0), (0.5, 5.0)] {
            let (a, b) = spiral(u + stray, v + shift / 6.0 * 0.5, many, 6.0);
            let a = a * t.open;
            // A half tube: it leaves the branch below and stands clear of it
            // at its lip, where its mouth looks up.
            let up = smooth(-0.46, 0.22, b);
            let wide = 0.16 + 0.12 * up;
            let round = (1.0 - (a / wide).powi(2)).max(0.0).sqrt();
            let ends = 1.0 - smooth(0.24, 0.32, b + 0.35 * a * a);
            let mouth = 1.0 - smooth(0.6, 1.0, (a / 0.13).hypot((b - 0.13) / 0.10));
            let high = round * (0.28 + 0.66 * up) * ends - 0.62 * mouth * ends;
            if high > best.high {
                best = solid(high, up * ends);
            } else if mouth * ends > 0.5 && round > 0.0 {
                best = solid(0.10, 0.1);
            }
        }
        best
    })
}

fn honeycomb(t: Traits) -> Field {
    let polyps = budded(0.175 * t.open, 151);
    drawn(|u, v| {
        let mut far: Vec<(f32, usize)> = polyps
            .iter()
            .enumerate()
            .map(|(k, p)| (wrap(u - p.0).hypot(wrap(v - p.1)), k))
            .collect();
        far.sort_by(|a, b| a.0.total_cmp(&b.0));
        let edge = (far[1].0 - far[0].0) * 0.5;
        let p = polyps[far[0].1];
        let turn = wrap(v - p.1).atan2(wrap(u - p.0)) / TAU + far[0].1 as f32 * 0.29;
        let half = f32::from(t.count) * 0.5;
        let plate = |shift: f32| {
            let x = turn * half + shift;
            1.0 - smooth(0.12, 0.34, (x - x.round()).abs())
        };
        let r = far[0].0 / (far[0].0 + edge);
        let plates = plate(0.0).max(plate(0.5) * smooth(0.45, 0.65, r));
        // One wall serves both sides.
        let wall = 1.0 - smooth(0.004, 0.026, edge);
        let pit = 0.08 + 0.35 * r.powi(2);
        solid(
            (pit + 0.34 * plates * smooth(0.2, 0.5, r)).max(0.95 * wall),
            1.0 - smooth(0.4, 0.95, r),
        )
    })
}

fn bubbles(t: Traits) -> Field {
    let bags = budded(0.19 * t.open, 161);
    drawn(|u, v| {
        let (mut high, mut own) = (0.0f32, 0.0);
        for (k, p) in bags.iter().enumerate() {
            let share = 0.66 + 0.10 * t.wild * ((k * 7 % 5) as f32 / 4.0 - 0.5);
            let r = wrap(u - p.0).hypot(wrap(v - p.1)) / (p.2 * share);
            let h = (1.0 - r * r).max(0.0).sqrt() * (0.85 + 0.15 * (k % 3) as f32 / 2.0);
            if h > high {
                high = h;
                // Stretched skin is clear on top, and thin lines run up it.
                own = 1.0 - r;
            }
        }
        solid(0.08 + 0.90 * high, own)
    })
}

fn knobs(t: Traits) -> Field {
    let lumps = budded(0.25 * t.open, 171);
    let cups = budded(0.062, 172);
    drawn(|u, v| {
        let lump = lumps
            .iter()
            .map(|p| 1.0 - (wrap(u - p.0).hypot(wrap(v - p.1)) / (p.2 * 0.62)).powi(2))
            .fold(0.0, f32::max);
        let cup = cups
            .iter()
            .map(|p| wrap(u - p.0).hypot(wrap(v - p.1)) / p.2)
            .fold(9.0, f32::min);
        let pit = 1.0 - smooth(0.16, 0.34, cup);
        let rim = (-((cup - 0.42) / 0.12).powi(2)).exp();
        solid(
            0.24 + 0.52 * lump.sqrt() + 0.16 * rim - 0.24 * pit,
            pit.max(0.4 * lump),
        )
    })
}

fn thorns(t: Traits) -> Field {
    drawn(|u, v| {
        let stray = (bumps(u, v, 5, 9, 181) - 0.5) * 0.05 * t.wild;
        let (a, b) = spiral(u + stray, v, f32::from(t.count), 10.0);
        // A thorn leans towards the tip: steep above, long below.
        let long = if b > 0.12 {
            (b - 0.12) / 0.14
        } else {
            (0.12 - b) / 0.52
        };
        let r = (a * t.open / 0.20).hypot(long);
        let thorn = (1.0 - r).max(0.0);
        let grain = bumps(u, v, 40, 7, 182);
        solid(0.26 + 0.10 * grain + 0.66 * thorn, thorn)
    })
}

fn joints(t: Traits) -> Field {
    drawn(|u, v| {
        let many = f32::from(t.count);
        let y = v * many + (bumps(0.5, v, 1, 5, 191) - 0.5) * 0.3 * t.wild;
        let off = (y - y.round()).abs() / t.open;
        // Horn: a short dark waist. Lime: long, pale, finely grooved.
        let horn = 1.0 - smooth(0.055, 0.085, off);
        let swell = 0.18 * (1.0 - smooth(0.09, 0.22, off));
        let x = u * 16.0 + (bumps(u, v, 5, 4, 192) - 0.5);
        let groove = 0.5 + 0.5 * (x * TAU).cos();
        solid(
            (0.66 + swell + 0.12 * groove) * (1.0 - 0.80 * horn),
            1.0 - horn,
        )
    })
}

fn mesh(t: Traits) -> Field {
    let holes = budded(0.125 * t.open, 201);
    drawn(|u, v| {
        // Meshes are longer than wide: twigs grow outwards.
        let mut far: Vec<f32> = holes
            .iter()
            .map(|p| (wrap(u - p.0) * 1.35).hypot(wrap(v - p.1) * 0.75))
            .collect();
        far.sort_by(f32::total_cmp);
        let edge = (far[1] - far[0]) * 0.5;
        let twig = 1.0 - smooth(0.0, 0.021, edge);
        // Polyps sit along each twig.
        let polyp = bumps(u, v, 44, 44, 202);
        Spot {
            high: (0.35 + 0.65 * twig.sqrt()) * (0.80 + 0.20 * polyp),
            tone: smooth(0.55, 0.8, polyp),
            there: f32::from(u8::from(edge < 0.0165)),
        }
    })
}

/// `u` runs along the rim, `v` is time.
fn pigment(t: Traits) -> Field {
    // Each cell of the rim rests, makes dye, or recovers. Dye sets off its
    // neighbours; a cell that has just stopped cannot be set off. Now and
    // then one starts by itself.
    let mut dice = Dice(211);
    let dye = (5.0 * t.open).round() as i32;
    let tired = (13.0 * t.open).round() as i32;
    let mut now = vec![0i32; N];
    let mut rows = Vec::new();
    for step in 0..N + 60 {
        let before = now.clone();
        for k in 0..N {
            let near = [(k + 1) % N, (k + N - 1) % N];
            now[k] = match before[k] {
                0 => {
                    let set_off = near.iter().any(|j| (1..=2).contains(&before[*j]));
                    let alone = dice.roll() < 0.0016 * t.wild + 0.0004;
                    i32::from(set_off && dice.roll() < 0.72 || alone)
                }
                s if s >= dye + tired => 0,
                s => s + 1,
            };
        }
        if step >= 60 {
            rows.push(
                now.iter()
                    .map(|s| (1..=dye).contains(s))
                    .collect::<Vec<_>>(),
            );
        }
    }
    drawn(|u, v| {
        let (x, y) = ((u * N as f32) as usize % N, (v * N as f32) as usize % N);
        let dyed = rows[y][x];
        let line = 0.5 + 0.5 * (v * TAU * 26.0).cos();
        let base = if dyed { 0.20 } else { 0.72 };
        solid(base + 0.10 * line, f32::from(u8::from(!dyed)))
    })
}

fn scutes(t: Traits) -> Field {
    let shell = shell(t);
    let many = f32::from(t.count.max(2));
    drawn(|u, v| {
        let k = ((v * N as f32) as usize).min(N - 1) * N + ((u * N as f32) as usize).min(N - 1);
        let x = u * many;
        let rib = (0.5 + 0.5 * (x * TAU).cos()).powf(0.7);
        // The rim flared, wider each time, and grew on beneath.
        let which = x.round().rem_euclid(many);
        let y = v.powf(0.8) * 5.0 / t.open + 0.37 * which * t.wild;
        let s = y - y.floor();
        let arch = s + 0.35 * (x - x.round()).powi(2) * 4.0;
        let flare = smooth(0.35, 0.95, arch) * (1.0 - smooth(1.0, 1.06, arch));
        let under = 1.0 - smooth(0.0, 0.16, s);
        let h = shell[k].high * 0.55 + rib * (0.55 * flare - 0.22 * under);
        solid(h + 0.10, flare * rib)
    })
}

fn flakes(t: Traits) -> Field {
    drawn(|u, v| {
        // Rims stray far, each layer in its own way, and hide what is below.
        let mut top = (0.10f32, 0.0f32);
        let many = (9.0 / t.open).round() as i32;
        for k in 0..=many + 1 {
            let salt = 221 + k as u64;
            let ragged = (bumps(u, 0.5, 4, 1, salt) - 0.5) * 0.20
                + (bumps(u, 0.5, 11, 1, salt + 40) - 0.5) * 0.09
                + (bumps(u, 0.5, 29, 1, salt + 80) - 0.5) * 0.035;
            let rim = (k as f32 + 0.5) / many as f32 + ragged * t.wild;
            // Later layers reach further and lie beneath the earlier ones.
            if v <= rim {
                let back = rim - v;
                let lip = 1.0 - smooth(0.0, 0.05, back);
                let own = bumps(u, v, 7, 9, salt + 120);
                top = (0.40 + 0.36 * lip + 0.26 * own - 0.8 * back.min(0.2), lip);
                break;
            }
        }
        solid(top.0, 0.4 * top.1 + 0.4 * bumps(u, v, 5, 3, 340))
    })
}

fn test(t: Traits) -> Field {
    drawn(|u, v| {
        let x = u * 5.0;
        let field = x - x.floor();
        // Of every fifth, the wider part bears spines, the narrower feet.
        let spines = field < 0.64;
        let a = if spines {
            field / 0.64
        } else {
            (field - 0.64) / 0.36
        };
        let half = (a * 2.0).floor();
        let across = a * 2.0 - half - 0.5;
        let rows = if spines { 7.0 } else { 14.0 } / t.open;
        let y = v * rows.round() + 0.5 * half;
        let along = y - y.floor() - 0.5;
        // Plates join in a zigzag.
        let seam = smooth(0.0, 0.05, 0.5 - along.abs()) * smooth(0.0, 0.05, 0.5 - across.abs());
        if spines {
            let r = (across * 1.5).hypot(along * 1.2) / 0.52;
            let boss = (1.0 - r * r * 2.4).max(0.0).sqrt();
            let ring = (-((r - 0.82) / 0.10).powi(2)).exp();
            let nipple = 1.0 - smooth(0.10, 0.20, r);
            solid(
                (0.26 + 0.42 * boss + 0.24 * nipple + 0.16 * ring) * (0.55 + 0.45 * seam),
                boss,
            )
        } else {
            let pore = |dx: f32| 1.0 - smooth(0.07, 0.15, (across + dx).hypot(along * 0.8));
            let pores = pore(0.17).max(pore(-0.10));
            solid((0.46 + 0.08 * seam) * (1.0 - 0.85 * pores), 0.0)
        }
    })
}

/// `u` runs around, `v` from the middle to the rim.
fn petals(t: Traits) -> Field {
    drawn(|u, v| {
        let x = u * 5.0;
        let a = (x - x.round()).abs();
        // A petal's edge: it opens, and closes again before the rim.
        let shape = ((v - 0.05) / 0.60).clamp(0.0, 1.0);
        let edge = 0.30
            * t.open
            * (shape * std::f32::consts::PI).sin().max(0.0).sqrt()
            * (1.0 - 0.35 * shape);
        let on = (-((a - edge) / 0.045).powi(2)).exp() * smooth(0.0, 0.05, shape * (1.0 - shape));
        let slit = 0.5 + 0.5 * (v * TAU * 26.0).cos();
        let knobs = bumps(u, v, 60, 34, 231);
        let gap = 1.0 - smooth(0.02, 0.05, a) * 1.0;
        solid(
            0.42 + 0.26 * knobs - 0.36 * on * slit - 0.10 * gap * smooth(0.6, 0.9, v),
            1.0 - on,
        )
    })
}

fn sieve(t: Traits) -> Field {
    let holes = budded(0.115 * t.open, 241);
    let blade = blade(t);
    drawn(|u, v| {
        let k = ((v * N as f32) as usize).min(N - 1) * N + ((u * N as f32) as usize).min(N - 1);
        let out = (2.0 * u - 1.0).abs();
        // The older the tissue, the further it has been stretched.
        let torn = 0.10 + 0.34 * (0.5 - 0.5 * (v * TAU).cos());
        let r = holes
            .iter()
            .map(|p| (wrap(u - p.0) * 1.3).hypot(wrap(v - p.1) * 0.8) / p.2)
            .fold(9.0, f32::min);
        let keeps = !(0.14..=0.93).contains(&out);
        let rim = (-((r - torn - 0.07) / 0.06).powi(2)).exp();
        Spot {
            high: (blade[k].high * 0.8 + 0.30 * rim + if out < 0.12 { 0.2 } else { 0.0 }).min(1.0),
            tone: blade[k].tone,
            there: f32::from(u8::from(keeps || r > torn)),
        }
    })
}

fn crust(t: Traits) -> Field {
    let starts = budded(0.30 * t.open, 251);
    drawn(|u, v| {
        let stray = ((bumps(u, v, 7, 7, 252) - 0.5) * 0.09
            + (bumps(u, v, 17, 17, 253) - 0.5) * 0.03)
            * t.wild;
        let mut far: Vec<(f32, usize)> = starts
            .iter()
            .enumerate()
            .map(|(k, p)| {
                // Some spread faster than others.
                let pace = 0.85 + 0.3 * (k * 5 % 7) as f32 / 6.0;
                (wrap(u - p.0).hypot(wrap(v - p.1)) / pace + stray, k)
            })
            .collect();
        far.sort_by(|a, b| a.0.total_cmp(&b.0));
        let edge = far[1].0 - far[0].0;
        let heave = 1.0 - smooth(0.0, 0.045, edge);
        let seam = 1.0 - smooth(0.0, 0.010, edge);
        let ring = 0.5 + 0.5 * (far[0].0 * TAU * 22.0).cos();
        let pits = smooth(0.80, 0.90, bumps(u, v, 24, 24, 254));
        solid(
            0.36 + 0.14 * ring + 0.44 * heave - 0.55 * seam - 0.20 * pits,
            0.3 * ring + 0.7 * heave,
        )
    })
}

fn gills(t: Traits) -> Field {
    drawn(|u, v| {
        let x = u * f32::from(t.count) + (bumps(u, v, 4, 6, 261) - 0.5) * 0.7 * t.wild;
        let off = x - x.floor();
        // Sheets lean over each other like pages.
        let page = smooth(0.0, 0.70, off) * (1.0 - smooth(0.80, 1.0, off));
        let y = v * 18.0 + 0.5 * x.floor().rem_euclid(2.0);
        let vessel = 0.5 + 0.5 * (y * TAU).cos();
        solid(0.14 + 0.70 * page + 0.14 * vessel * page, page * vessel)
    })
}

/// A picture of the make described at [`textures`] from plain fields: how
/// high each spot stands, its tone, and whether anything is there. For
/// `crate::pattern`.
pub(crate) fn picture_of(spots: impl Fn(usize) -> (f32, f32, bool)) -> Vec<Vec<u8>> {
    let field: Field = (0..N * N)
        .map(|k| {
            let (high, tone, there) = spots(k);
            Spot {
                there: f32::from(u8::from(there)),
                ..solid(high, tone)
            }
        })
        .collect();
    lit(&field)
}

/// Grows one surface from its numbers. See [`textures`] for what it holds.
pub fn picture(skin: Skin, t: Traits) -> Vec<Vec<u8>> {
    let field = match skin {
        Skin::Plain => drawn(|_, _| solid(0.5, 0.5)),
        Skin::Cups => cups(t),
        Skin::Maze => maze(t),
        Skin::Plates => plates(t),
        Skin::Shell => shell(t),
        Skin::Sponge => sponge(t),
        Skin::Warts => warts(t),
        Skin::Net => net(t),
        Skin::Blade => blade(t),
        Skin::Veins => veins(t),
        Skin::Rings => rings(t),
        Skin::Glass => glass(t),
        Skin::Barbs => barbs(t),
        Skin::Bell => bell(t),
        Skin::Column => column(t),
        Skin::Tubes => tubes(t),
        Skin::Honeycomb => honeycomb(t),
        Skin::Bubbles => bubbles(t),
        Skin::Knobs => knobs(t),
        Skin::Thorns => thorns(t),
        Skin::Joints => joints(t),
        Skin::Mesh => mesh(t),
        Skin::Pigment => pigment(t),
        Skin::Scutes => scutes(t),
        Skin::Flakes => flakes(t),
        Skin::Test => test(t),
        Skin::Petals => petals(t),
        Skin::Sieve => sieve(t),
        Skin::Crust => crust(t),
        Skin::Gills => gills(t),
    };
    lit(&field)
}

/// All pictures in the order of [`Skin`], without the plain one.
pub fn textures() -> Vec<Vec<Vec<u8>>> {
    std::thread::scope(|on| {
        let all: Vec<_> = Skin::ALL[1..]
            .iter()
            .map(|s| on.spawn(|| picture(*s, s.usual())))
            .collect();
        all.into_iter()
            .map(|h| h.join().expect("a picture"))
            .collect()
    })
}

/// A field of heights as a picture, from full size down: red is
/// how light a spot is, half being the average; green and blue which way it
/// leans; alpha 0 where nothing is there, else a tone of its own from a half
/// to 1.
fn lit(all: &Field) -> Vec<Vec<u8>> {
    let n = N as i32;
    let height = |x: i32, y: i32| all[(y.rem_euclid(n) * n + x.rem_euclid(n)) as usize].high;
    // Little light gets into a pit, and what stands above its
    // surroundings catches more of it.
    let mut light: Vec<f32> = (0..n * n)
        .map(|k| {
            let (x, y) = (k % n, k / n);
            let around: f32 = [(-3, 0), (3, 0), (0, -3), (0, 3)]
                .iter()
                .map(|(a, b)| height(x + a, y + b))
                .sum::<f32>()
                / 4.0;
            let h = height(x, y);
            (0.45 + 0.95 * h + 0.65 * (h - around)).max(0.20)
        })
        .collect();
    let there: f32 = all.iter().map(|s| s.there).sum();
    let mean = light.iter().zip(all).map(|(l, s)| l * s.there).sum::<f32>() / there;
    light.iter_mut().for_each(|l| *l /= mean);
    let mut level: Vec<[f32; 4]> = (0..n * n)
        .map(|k| {
            let (x, y) = (k % n, k / n);
            let s = all[k as usize];
            [
                // Behind a gap the average, so that rims do not darken.
                0.5 * if s.there > 0.5 {
                    light[k as usize]
                } else {
                    1.0
                },
                0.5 + (height(x + 1, y) - height(x - 1, y)) * 0.8,
                0.5 + (height(x, y + 1) - height(x, y - 1)) * 0.8,
                if s.there > 0.5 {
                    0.5 + 0.5 * s.tone
                } else {
                    0.0
                },
            ]
            .map(|v| v.clamp(0.0, 1.0))
        })
        .collect();
    let mut sizes = Vec::new();
    let mut n = N;
    loop {
        sizes.push(
            level
                .iter()
                .flat_map(|p| p.map(|v| (v * 255.0).round() as u8))
                .collect(),
        );
        if n == 1 {
            return sizes;
        }
        n /= 2;
        level = (0..n * n)
            .map(|k| {
                let (x, y) = (k % n * 2, k / n * 2);
                std::array::from_fn(|c| {
                    (level[y * n * 2 + x][c]
                        + level[y * n * 2 + x + 1][c]
                        + level[(y + 1) * n * 2 + x][c]
                        + level[(y + 1) * n * 2 + x + 1][c])
                        / 4.0
                })
            })
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_share_one_tone_and_repeat_around() {
        let began = std::time::Instant::now();
        let all = textures();
        println!(
            "{} pictures in {:.0} ms",
            all.len(),
            began.elapsed().as_secs_f64() * 1000.0
        );
        assert_eq!(all.len(), COUNT);
        for (k, sizes) in all.iter().enumerate() {
            let skin = Skin::ALL[k + 1];
            let last = sizes.last().expect("a last size");
            assert!(
                (f32::from(last[0]) - 127.5).abs() < 9.0,
                "{skin:?}: {}",
                last[0]
            );
            // What runs from rim to rim, once, needs no way around.
            if matches!(skin, Skin::Blade | Skin::Sieve | Skin::Veins | Skin::Barbs) {
                continue;
            }
            let red = |x: usize, y: usize| f32::from(sizes[0][(y * N + x) * 4]);
            let step = |a: usize, b: usize| {
                (0..N).map(|y| (red(a, y) - red(b, y)).abs()).sum::<f32>() / N as f32
            };
            let within = (1..N).map(|x| step(x, x - 1)).fold(0.0, f32::max);
            assert!(step(0, N - 1) <= within * 1.10, "{skin:?} has a seam");
        }
    }

    #[test]
    fn polyps_leave_no_gap_and_do_not_overlap() {
        let all = budded(0.165, 11);
        assert!(all.iter().all(|p| p.2 >= 0.165));
        assert!(all.len() > 14, "{}", all.len());
    }

    /// At both ends of what it can be, every surface is still a surface.
    #[test]
    fn all_surfaces_hold_up_to_their_bounds() {
        for skin in &Skin::ALL[1..] {
            let (b, usual) = (skin.bounds(), skin.usual());
            assert!(b.counts.contains(&usual.count), "{skin:?}");
            for (open, wild, count) in [
                (b.open.0, b.wild.0, b.counts[0]),
                (b.open.1, b.wild.1, *b.counts.last().expect("a count")),
            ] {
                let t = Traits {
                    open,
                    wild,
                    count,
                    ..usual
                };
                let p = &picture(*skin, t)[0];
                let red: Vec<f32> = p.chunks(4).map(|c| f32::from(c[0])).collect();
                let mean = red.iter().sum::<f32>() / red.len() as f32;
                let off = red.iter().map(|r| (r - mean).abs()).sum::<f32>() / red.len() as f32;
                assert!(off > 2.5, "{skin:?} at {t:?} is flat: {off}");
            }
        }
    }

    #[test]
    #[ignore = "a look, not a check"]
    fn which_have_holes() {
        for (skin, picture) in Skin::ALL[1..].iter().zip(textures()) {
            let open = picture[0].chunks(4).filter(|p| p[3] < 77).count();
            let share = open as f32 / (picture[0].len() / 4) as f32;
            if share > 0.0 {
                println!("{skin:?}: {:.0}% open", 100.0 * share);
            }
        }
    }
}
