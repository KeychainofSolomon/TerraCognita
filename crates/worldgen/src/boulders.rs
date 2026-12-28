//! Loose rock: from a pebble to a boulder of seven metres, and heaps of them.
//!
//! A loose rock is a piece of the rock it lies on. It has no recipe of its
//! own: it is cut out of that rock along its cracks and beds, as a body with
//! an inside (`hewn.rs`), and then the same weather works on it that wears
//! the cliffs, by the same rules. What granite, sandstone, limestone, basalt
//! and mudstone come out like is what is left. See
//! `docs/research/loose-rock.md`.
//!
//! The shapes are made once ([`shapes`]) and stand in the world many times;
//! where, how large and in which colour follows from the ground there
//! ([`Planet::rocks_near`]).

use crate::cube::PatchId;
use crate::flora::{Build, KINDS, OPEN_GROUND, Plant, VARIANTS};
use crate::gravity::{EARTH, Pull};
use crate::hewn::{Block, Stuff, Works};
use crate::patch::SurfacePoint;
use crate::rock::{BASALT, Kind};
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::{DVec3, Vec3};
use std::sync::{Arc, OnceLock};

/// No loose rock is higher than this, or wider than twice as much.
pub const TALLEST: f64 = 7.0;
/// Cells across a rock's greatest side.
const ACROSS: usize = 34;

/// What a loose rock is cut from, and what it has been through. The rock lab
/// has a handle for each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rock {
    pub kind: Kind,
    /// From 0, crumbles, to 1, stands for ages.
    pub hard: f64,
    /// Metres high, and wide and deep as so many of its heights.
    pub high: f64,
    pub wide: [f64; 2],
    /// Metres between its upright cracks.
    pub apart: f64,
    /// Metres to a bed. None if it has no beds.
    pub bed: Option<f64>,
    /// Radians that its beds lean.
    pub lean: f64,
    /// How much rain it has had, from 0, desert, to 1.
    pub rain: f64,
    /// The wind that has blown on it, in metres a second.
    pub wind: f64,
    /// Rolled about by water: worn on all sides alike.
    pub rolled: f64,
    /// How long it has lain, in steps of wear.
    pub age: u32,
    pub pull: Pull,
    pub seed: u64,
}

/// How a rock came to lie where it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Past {
    /// It has stood in the open for ages, where the ground round it went.
    Weathered,
    /// It fell from a cliff or was split by frost, not long ago.
    Fallen,
    /// Water has rolled it.
    Rolled,
}

impl Rock {
    /// A rock of a kind, as most of them are.
    pub fn of(kind: Kind, past: Past, high: f64, seed: u64) -> Self {
        let lot = |k: u64| unit(mix(seed ^ k.wrapping_mul(0x9e37_79b9_7f4a_7c15)));
        let between = |k: u64, a: f64, b: f64| a + (b - a) * lot(k);
        // Metres between cracks and beds, for a rock three metres high.
        let (hard, apart, bed, wide) = match kind {
            Kind::Granite => (
                0.78,
                between(1, 1.5, 2.7),
                // (No beds: cracks that lie level, from when the load over
                // it went. They make it stand in piles.)
                Some(between(4, 1.1, 2.1)),
                between(2, 0.8, 1.8),
            ),
            Kind::Sandstone => (
                between(3, 0.50, 0.66),
                between(1, 2.2, 5.0),
                Some(between(4, 0.42, 0.95)),
                between(2, 0.7, 1.9),
            ),
            Kind::Limestone => (
                0.70,
                between(1, 1.3, 2.6),
                Some(between(4, 0.9, 1.8)),
                between(2, 0.9, 1.7),
            ),
            Kind::Basalt => (0.82, between(1, 0.62, 0.85), None, between(2, 0.7, 1.5)),
            Kind::Mudstone => (
                0.30,
                between(1, 0.8, 1.5),
                Some(between(4, 0.22, 0.4)),
                between(2, 1.5, 1.9),
            ),
        };
        let of_size = (high / 3.0).max(0.02);
        let age = match past {
            Past::Weathered => 16 + (lot(6) * 16.0) as u32,
            Past::Fallen => 2 + (lot(6) * 4.0) as u32,
            Past::Rolled => 12 + (lot(6) * 10.0) as u32,
        };
        // (Mud turned to stone does not last: what is seen of it is young.)
        let age = if kind == Kind::Mudstone {
            1 + age / 6
        } else {
            age
        };
        Self {
            kind,
            hard,
            high,
            wide: [wide, wide * between(5, 0.62, 0.95)],
            apart: apart * of_size,
            bed: bed.map(|b| b * of_size),
            // Where it stands its beds lie as they were laid; what fell lies
            // as it fell.
            lean: if past == Past::Weathered {
                between(7, -0.12, 0.12)
            } else {
                between(7, -0.7, 0.7)
            },
            rain: if past == Past::Weathered && lot(8) < 0.5 {
                0.05
            } else {
                0.6
            },
            wind: 9.0,
            rolled: f64::from(u8::from(past == Past::Rolled)),
            age,
            pull: Pull(EARTH),
            seed,
        }
    }

    /// Cuts it out of its rock.
    pub fn cut(&self) -> Block {
        let (w, d) = (self.high * self.wide[0], self.high * self.wide[1]);
        let cell = (w.max(d).max(self.high) * 1.12) / ACROSS as f64;
        // Room for air all round; its foot stands in the ground.
        let size = [w, d, self.high].map(|m| (m / cell).ceil() as usize + 5);
        let mid = [0.5 * size[0] as f64 * cell, 0.5 * size[1] as f64 * cell];
        let lot = |k: u64| unit(mix(self.seed ^ k.wrapping_mul(0xa24b_aed4_963e_e407)));
        let noise =
            |p: DVec3, wide: f64, k: u64| crate::noise::value(p / wide, self.seed ^ (k << 40));
        let turn = lot(20) * std::f64::consts::PI;
        let (s, c) = turn.sin_cos();
        let shift = [lot(21) * 9.0, lot(22) * 9.0];
        let columns = self.kind == Kind::Basalt;
        Block::new(size, cell, |at| {
            let p = DVec3::new(at[0] - mid[0], at[1] - mid[1], at[2] - 2.0 * cell);
            // Along its own cracks, which lean with it.
            let up = p.z + self.lean * p.x;
            let x = p.x - self.lean * p.z;
            let (u, v) = (x * c + p.y * s, p.y * c - x * s);
            // ---- The cracks: which piece of it a place is in, and how far
            // from the nearest of them.
            let (piece, off) = if columns {
                hexes(u / self.apart + shift[0], v / self.apart + shift[1])
            } else {
                let sway = 0.16 * (up / self.apart * 1.7 + 6.0 * lot(23)).sin();
                let row = (v / self.apart + shift[1] + sway).floor();
                // Neighbouring rows are cracked at other places, as in a wall.
                let a = u / self.apart + shift[0] + 0.37 * row + sway;
                let b = v / self.apart + shift[1] + sway;
                let edge = |t: f64| 0.5 - (t - t.floor() - 0.5).abs();
                ([a.floor(), row], edge(a).min(edge(b)))
            };
            let own = |k: u64| {
                unit(mix(self.seed
                    ^ mix((piece[0] as i64 as u64) ^ (k << 50))
                    ^ mix(piece[1] as i64 as u64).rotate_left(17)))
            };
            // ---- How far it reached when it came free. Each piece between
            // cracks broke off at a height of its own.
            let (half_w, half_d) = (0.5 * w, 0.5 * d);
            let rough =
                if columns { 0.3 } else { 1.0 } * 0.13 * self.high * noise(p, 0.45 * self.high, 1)
                    + 0.05 * self.high * noise(p, 0.17 * self.high, 2);
            // It broke free along its cracks, so it is squarer than round:
            // granite and mudstone least.
            let square = match self.kind {
                Kind::Granite | Kind::Mudstone => 2.6,
                Kind::Basalt => 2.2,
                _ => 4.5,
            };
            let round = ((p.x / half_w).abs().powf(square) + (p.y / half_d).abs().powf(square))
                .powf(1.0 / square);
            let steps = if columns { 0.85 } else { 0.55 };
            let mut top = self.high * (1.0 - steps * own(3) * (0.15 + round.min(1.2)));
            if let Some(bed) = self.bed {
                // Beds part along their own line.
                top = ((top / bed).ceil() * bed).max(bed);
            }
            let top = top.min(self.high);
            let side = (1.0 - round) * half_w.min(half_d);
            // A column stands whole or not at all.
            let side = if columns && own(5) + 0.25 < round {
                -cell
            } else {
                side
            };
            let inside = side.min(top - up) + rough;
            // What stands in the ground is there, whatever is above it.
            let fills = if p.z < 0.0 {
                (side + 0.1 * self.high) / cell
            } else {
                inside / cell
            } + 0.5;
            // ---- How firm it is.
            let mut hard = self.hard + 0.20 * noise(p, 0.5 * self.high, 4);
            let mut level = 0.0f64;
            if let Some(bed) = self.bed {
                let t = up / bed + 3.0;
                let firm = unit(mix(self.seed ^ 0x77 ^ (t.floor() as i64 as u64)));
                let seam = t - t.floor();
                let seam = libm::exp(-(seam.min(1.0 - seam) / 0.11).powi(2));
                match self.kind {
                    Kind::Granite => {}
                    Kind::Limestone => hard += 0.16 * (firm - 0.5) - 0.15 * seam,
                    // Mud between two beds of sand; and beds unlike each other.
                    _ => hard += 0.50 * (firm - 0.5) - 0.45 * seam,
                }
                level = if self.kind == Kind::Granite {
                    seam
                } else {
                    0.0
                };
            }
            let crack = libm::exp(-(off / 0.07).powi(2)).max(level);
            let mut weak = 1.0 + if columns { 5.0 } else { 9.0 } * crack;
            if self.kind == Kind::Sandstone && self.rain < 0.3 {
                // Salt eats hollows into dry sandstone, side by side.
                let hollow = noise(p, 0.17 * self.high, 5);
                weak += 5.0 * ((hollow - 0.16) / 0.12).clamp(0.0, 1.0);
            }
            if self.kind == Kind::Limestone {
                // Rain runs down it and takes it along, in runnels.
                let round_it = p.y.atan2(p.x) * 4.5 + 2.0 * noise(p, 0.8 * self.high, 6);
                let runnel = (round_it.sin() * 0.5 + 0.5).powi(2);
                weak += (1.0 + 5.0 * self.rain) * runnel;
            }
            Stuff {
                fills,
                hard: hard.clamp(0.05, 1.0),
                weak,
            }
        })
    }

    /// Cuts it and lets the weather at it.
    pub fn make(&self) -> Block {
        let mut block = self.cut();
        // Sand on the wind reaches a metre or so, and small stones lie in
        // it whole: they are worn on all sides.
        let works = Works {
            pull: self.pull,
            // (These are shapes for every country.)
            frost: 0.03,
            rain: self.rain,
            wind: [self.wind, 0.35 * self.wind],
            sea: None,
            loose: true,
            rolled: self.rolled,
        };
        let stands = |b: &Block| {
            let layer = b.size[0] * b.size[1];
            let top = b.left.iter().rposition(|l| *l > 0.5).unwrap_or(0) / layer;
            top as f64 * b.cell
        };
        for _ in 0..self.age {
            let before = block.left.clone();
            block.wear(&works, 1.6);
            // What has worn down to half is a heap of crumbs, and no rock.
            if stands(&block) < 0.55 * self.high {
                block.left = before;
                break;
            }
        }
        // Whatever came loose last is not left in the air.
        block.settle(self.pull);
        block
    }
}

/// The six-sided column that a place lies in, and how far it is from its
/// edge, both in columns.
fn hexes(x: f64, y: f64) -> ([f64; 2], f64) {
    const TALL: f64 = 1.732_050_8;
    let near = |ox: f64, oy: f64| {
        let i = (x - ox).round() + ox;
        let j = ((y - oy) / TALL).round() * TALL + oy;
        ([i, j], (x - i).hypot(y - j))
    };
    let (a, b) = (near(0.0, 0.0), near(0.5, 0.5 * TALL));
    let (own, other) = if a.1 < b.1 { (a, b) } else { (b, a) };
    // (Rows are half a column apart: told in halves, so that each has a
    // number of its own.)
    (
        [own.0[0] * 2.0, own.0[1] * 2.0],
        0.5 * (other.1 - own.1).min(1.0 - 2.0 * (x - own.0[0]).abs()),
    )
}

fn unit(bits: u64) -> f64 {
    (bits >> 11) as f64 / (1u64 << 53) as f64
}

/// A rock's skin, one unit high, up along y, with its foot in the ground.
#[derive(Clone, Debug, Default)]
pub struct Skin {
    pub corners: Vec<Vec3>,
    /// How much lighter or darker than its rock each corner is.
    pub shade: Vec<f32>,
    pub triangles: Vec<u16>,
    /// Metres that were made one unit.
    pub top: f32,
}

/// The skin of a block, in steps of so many cells.
pub fn skin(block: &Block, step: usize) -> Skin {
    let size = block.size.map(|n| n.div_ceil(step) + 2);
    // How full each larger cell is, with air round it all, and its rock's
    // firmness.
    let full = |x: usize, y: usize, z: usize| -> (f32, f32) {
        let (mut sum, mut hard, mut n) = (0.0, 0.0, 0.0f32);
        if x > 0 && y > 0 && x + 1 < size[0] && y + 1 < size[1] && z + 1 < size[2] {
            for c in 0..step.pow(3) {
                let at = [
                    (x - 1) * step + c % step,
                    (y - 1) * step + c / step % step,
                    z * step + c / (step * step),
                ];
                if (0..3).all(|d| at[d] < block.size[d]) {
                    sum += block.left[block.index(at)];
                    hard += block.hardness(at) as f32;
                }
                n += 1.0;
            }
        }
        (sum / n.max(1.0), hard / n.max(1.0))
    };
    let index = |x: usize, y: usize, z: usize| (z * size[1] + y) * size[0] + x;
    let mut cells = vec![(0.0f32, 0.0f32); size[0] * size[1] * size[2]];
    for z in 0..size[2] {
        for y in 0..size[1] {
            for x in 0..size[0] {
                cells[index(x, y, z)] = full(x, y, z);
            }
        }
    }
    // A corner in every box of eight cells that the surface runs through.
    let mut out = Skin::default();
    let mut known = vec![u16::MAX; cells.len()];
    let wide = step as f32 * block.cell as f32;
    let middle = [0, 1].map(|d| 0.5 * block.size[d] as f32 * block.cell as f32);
    for z in 0..size[2] - 1 {
        for y in 0..size[1] - 1 {
            for x in 0..size[0] - 1 {
                let eight: [(f32, f32); 8] = std::array::from_fn(|k| {
                    cells[index(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2))]
                });
                let inside = eight.iter().filter(|c| c.0 > 0.5).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let (mut at, mut n) = (Vec3::ZERO, 0.0);
                for (a, b) in EDGES {
                    let (p, q) = (eight[a].0, eight[b].0);
                    if (p > 0.5) != (q > 0.5) {
                        let t = (0.5 - p) / (q - p);
                        at += place(a).lerp(place(b), t);
                        n += 1.0;
                    }
                }
                let at = at / n + Vec3::new(x as f32, y as f32, z as f32);
                let firm = eight.iter().map(|c| c.0 * c.1).sum::<f32>()
                    / eight.iter().map(|c| c.0).sum::<f32>().max(1.0e-3);
                known[index(x, y, z)] = out.corners.len() as u16;
                // (Cells are asked at their middles, the first of them lies
                // outside, and two cells stand in the ground.)
                out.corners.push(Vec3::new(
                    (at.x - 0.5) * wide - middle[0],
                    (at.z + 0.5) * wide - 2.0 * block.cell as f32,
                    (at.y - 0.5) * wide - middle[1],
                ));
                out.shade.push(firm);
            }
        }
    }
    // And a face across every edge between rock and air.
    for z in 0..size[2] - 1 {
        for y in 1..size[1] - 1 {
            for x in 1..size[0] - 1 {
                let here = cells[index(x, y, z)].0 > 0.5;
                for d in 0..3 {
                    let next = [x, y, z].map(|v| v);
                    let next = {
                        let mut n = next;
                        n[d] += 1;
                        n
                    };
                    if d == 2 && next[2] >= size[2] {
                        continue;
                    }
                    let there = cells[index(next[0], next[1], next[2])].0 > 0.5;
                    if here == there || (z == 0 && d != 2) {
                        continue;
                    }
                    let (e, f) = ((d + 1) % 3, (d + 2) % 3);
                    let ring = [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[i, j]| {
                        let mut c = [x, y, z];
                        c[e] = c[e].wrapping_sub(i);
                        c[f] = c[f].wrapping_sub(j);
                        if c.iter().zip(size).all(|(a, n)| *a < n) {
                            known[index(c[0], c[1], c[2])]
                        } else {
                            u16::MAX
                        }
                    });
                    if ring.contains(&u16::MAX) {
                        continue;
                    }
                    let [a, b, c, g] = ring;
                    // (x, z, y is the other hand from x, y, z.)
                    if here {
                        out.triangles.extend([a, c, b, a, g, c]);
                    } else {
                        out.triangles.extend([a, b, c, a, c, g]);
                    }
                }
            }
        }
    }
    // One unit high. How firm a bed is shows: firm ones are the light ones.
    let top = out
        .corners
        .iter()
        .map(|c| c.y)
        .fold(0.0, f32::max)
        .max(1e-3);
    // Large steps can miss its foot: seen from far it would hang in the air.
    let low = out.corners.iter().map(|c| c.y).fold(top, f32::min);
    if low > 0.0 && low < top {
        let longer = top / (top - low);
        for c in &mut out.corners {
            c.y = top - (top - c.y) * longer;
        }
    }
    let mean = out.shade.iter().sum::<f32>() / out.shade.len().max(1) as f32;
    out.corners.iter_mut().for_each(|c| *c /= top);
    out.top = top;
    out.shade
        .iter_mut()
        .for_each(|s| *s = (1.0 + 1.9 * (*s - mean)).clamp(0.50, 1.55));
    out
}

const EDGES: [(usize, usize); 12] = [
    (0, 1),
    (2, 3),
    (4, 5),
    (6, 7),
    (0, 2),
    (1, 3),
    (4, 6),
    (5, 7),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

fn place(k: usize) -> Vec3 {
    Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32)
}

/// A rock as it is made once and stands in many places.
pub struct Made {
    pub rock: Rock,
    pub block: Block,
    /// From near and from far.
    pub skins: [Skin; 2],
    /// Its greatest reach aside from its middle, in its own heights.
    pub reach: f32,
    /// Metres that it came out high, before its skin was made one unit high.
    pub top: f32,
}

/// The kinds of rock, as the shapes lie in order.
pub const ORDER: [Kind; 5] = [
    Kind::Granite,
    Kind::Sandstone,
    Kind::Limestone,
    Kind::Basalt,
    Kind::Mudstone,
];
/// How many boulders and how many stones there are of each kind: two of each
/// three stood long, in dry air and in wet, and one is fresh; of the stones
/// one was rolled by water.
pub const BOULDERS: usize = 6;
pub const STONES: usize = 3;

/// Every loose rock there is: for each kind its boulders, then its stones.
pub fn shapes() -> &'static [Made] {
    static ALL: OnceLock<Vec<Made>> = OnceLock::new();
    ALL.get_or_init(|| {
        let list: Vec<(Kind, usize)> = ORDER
            .iter()
            .flat_map(|k| (0..BOULDERS + STONES).map(move |v| (*k, v)))
            .collect();
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get());
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut all: Vec<(usize, Made)> = std::thread::scope(|scope| {
            let hands: Vec<_> = (0..hands)
                .map(|_| {
                    scope.spawn(|| {
                        let mut own = Vec::new();
                        loop {
                            let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some((kind, v)) = list.get(k) else {
                                break own;
                            };
                            own.push((k, one(*kind, *v)));
                        }
                    })
                })
                .collect();
            hands
                .into_iter()
                .flat_map(|h| h.join().expect("a rock is made"))
                .collect()
        });
        all.sort_by_key(|a| a.0);
        all.into_iter().map(|a| a.1).collect()
    })
}

fn one(kind: Kind, v: usize) -> Made {
    let seed = mix(0xb0_01de ^ (kind as u64) << 8 ^ v as u64);
    let rock = if v < BOULDERS {
        let past = if v % 3 == 2 {
            Past::Fallen
        } else {
            Past::Weathered
        };
        Rock {
            // The first in dry air, the second in wet.
            rain: if v.is_multiple_of(3) { 0.05 } else { 0.65 },
            ..Rock::of(kind, past, 3.6, seed)
        }
    } else {
        let past = [Past::Rolled, Past::Weathered, Past::Fallen][v - BOULDERS];
        Rock::of(kind, past, 0.5, seed)
    };
    let mut made = rock.made(if v < BOULDERS { [2, 5] } else { [6, 6] });
    // What is small is many, and has few faces.
    let most = if v < BOULDERS { 1500 } else { 84 };
    let mut step = if v < BOULDERS { 2 } else { 6 };
    while made.skins[0].triangles.len() / 3 > most {
        step += 1;
        made.skins[0] = skin(&made.block, step);
    }
    made.top = made.skins[0].top;
    made.reach = made.skins[0]
        .corners
        .iter()
        .map(|c| c.x.hypot(c.z))
        .fold(0.0, f32::max);
    if v >= BOULDERS {
        made.skins[1] = made.skins[0].clone();
    }
    let mut far = 5;
    while v < BOULDERS && made.skins[1].triangles.len() / 3 > 60 {
        far += 1;
        made.skins[1] = skin(&made.block, far);
    }
    made
}

impl Rock {
    /// Made whole, with skins in steps of so many cells.
    pub fn made(&self, steps: [usize; 2]) -> Made {
        let block = self.make();
        let skins = steps.map(|s| skin(&block, s));
        let reach = skins[0]
            .corners
            .iter()
            .map(|c| c.x.hypot(c.z))
            .fold(0.0, f32::max);
        let top = skins[0].top;
        Made {
            rock: *self,
            block,
            skins,
            reach,
            top,
        }
    }
}

/// The layer of rock that shows at a height, for whoever has it at hand.
pub fn order_of(kind: Kind) -> usize {
    ORDER.iter().position(|k| *k == kind).unwrap_or(0)
}

/// The colour of a rock as an instance carries it: the root of each part, so
/// that dark ones keep their steps, and 255 for "it has one".
pub fn packed(colour: [f32; 3]) -> [u8; 4] {
    let c = colour.map(|c| (c.clamp(0.0, 1.0).sqrt() * 255.0).round() as u8);
    [c[0], c[1], c[2], 255]
}

// ---- Where they lie.

/// A loose rock in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    /// Its foot, from the planet's centre.
    pub foot: DVec3,
    /// Metres high.
    pub high: f64,
    pub turn: f64,
    /// Which of [`shapes`].
    pub shape: usize,
    pub colour: [f32; 3],
}

impl Loose {
    /// How a place lies in the block that this rock was cut to, in cells.
    fn cells(&self, pos: DVec3) -> [f64; 3] {
        let made = &shapes()[self.shape];
        let up = self.foot.normalize();
        // (As `plant_point` in `planet.wgsl` turns it.)
        let east = up
            .cross(DVec3::Y)
            .normalize_or(up.cross(DVec3::X).normalize());
        let north = up.cross(east);
        let x = east * self.turn.cos() + north * self.turn.sin();
        let z = x.cross(up);
        let by = f64::from(made.top) / self.high;
        let d = pos - self.foot;
        let (cell, size) = (made.block.cell, made.block.size);
        [
            d.dot(x) * by / cell + 0.5 * size[0] as f64,
            d.dot(z) * by / cell + 0.5 * size[1] as f64,
            (d.dot(up) + (0.08 * self.high).min(0.25)) * by / cell + 2.0,
        ]
    }

    /// Metres to a cell of it, as it stands here.
    fn cell(&self) -> f64 {
        let made = &shapes()[self.shape];
        made.block.cell * self.high / f64::from(made.top)
    }

    /// How far aside from its foot it can reach, in metres.
    pub fn reach(&self) -> f64 {
        f64::from(shapes()[self.shape].reach) * self.high
    }

    /// How far aside most of it reaches, in metres.
    pub fn breadth(&self) -> f64 {
        0.8 * self.reach()
    }

    /// Metres from a place to its rock, below nought within it: as far as
    /// a few cells tell.
    pub fn free(&self, pos: DVec3) -> f64 {
        let far = pos.distance(self.foot) - self.high.hypot(self.reach());
        if far > 1.0 {
            return far;
        }
        let c = self.cells(pos);
        (0.5 - shapes()[self.shape].block.full(c)) * 2.0 * self.cell()
    }

    /// The top of it under someone whose feet are at a place: metres above
    /// the feet, or below them; `None` if it stands in their way, and minus
    /// infinity if there is none of it under them.
    ///
    /// Whoever stands there is not a line but some half a metre across: so
    /// none gets with the eye into a rock by walking along it.
    pub fn floor(&self, feet: DVec3, step: f64, tall: f64) -> Option<f64> {
        const HALF: f64 = 0.28;
        let up = self.foot.normalize();
        if (feet - self.foot).reject_from(up).length() > self.reach() + 0.5 {
            return Some(f64::MIN);
        }
        let block = &shapes()[self.shape].block;
        let there = |by: f64| block.full(self.cells(feet + up * by)) > 0.5;
        let aside = {
            let a = up.any_orthonormal_vector();
            [a, -a, up.cross(a), a.cross(up)].map(|a| a * HALF)
        };
        let mut by = step;
        while by < tall {
            // (At the feet it is enough that the middle is free, or no one
            // could step up onto anything round.)
            let wide = by > step + 0.3;
            if there(by)
                || wide
                    && aside
                        .iter()
                        .any(|a| block.full(self.cells(feet + *a + up * by)) > 0.5)
            {
                return None;
            }
            by += 0.25;
        }
        let low = (self.foot - feet).dot(up) - 0.3;
        let mut by = step;
        while by > low {
            if there(by) {
                return Some(by);
            }
            by -= 0.05;
        }
        Some(f64::MIN)
    }
}

/// Metres to the side of the squares that rocks are asked for in.
const SIDE: f64 = 48.0;

impl Planet {
    fn rock_level(&self) -> u8 {
        (std::f64::consts::FRAC_PI_2 * self.radius / SIDE)
            .log2()
            .ceil() as u8
    }

    /// The loose rocks from about a metre up that lie in a square of the
    /// ground, the greatest of them first.
    fn rocks_in(&self, id: PatchId) -> Arc<Vec<Loose>> {
        let key = (id.face as u8, id.x, id.y);
        self.loose.get_or(key, || self.lay_rocks(id))
    }

    fn lay_rocks(&self, id: PatchId) -> Vec<Loose> {
        let mut out: Vec<Loose> = Vec::new();
        let seed = derive(self.seed, Subsystem::Rock, 0xb01d)
            ^ (id.face as u64) << 60
            ^ u64::from(id.x) << 29
            ^ u64::from(id.y);
        let lot = |k: u64| unit(mix(mix(seed) ^ k.wrapping_mul(0x9e37_79b9_7f4a_7c15)));
        let middle = id.direction(1, 1, 2);
        let ground = self.height(middle, 12.0);
        if ground.value < 1.5 {
            return out;
        }
        let rise = ground.slope.length() / self.radius;
        let climate = crate::biome::climate(middle.as_vec3(), ground.value as f32, self.pull());
        let rain = f64::from(climate.rain);
        let layer = self.beds(middle, 30.0).at(ground.value);
        let built = f64::from(self.rock(middle)[0]);
        let kind = if built > 0.5 {
            Kind::Basalt
        } else {
            layer.kind
        };
        let hard = if built > 0.5 { 0.8 } else { layer.hard };
        // How much of the rock is laid bare: by drought, by frost, by a slope
        // that sheds its soil. Elsewhere it lies under earth and green, and
        // only here and there does the hardest of it look out.
        let ease = |a: f64, b: f64, x: f64| {
            let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let bare = (0.10
            + 0.55 * (1.0 - ease(0.08, 0.34, rain))
            + 0.60 * ease(0.16, 0.50, rise)
            // (Cold sheds the soil, and frost splits what it bares.)
            + 0.15 * (1.0 - ease(-6.0, 4.0, f64::from(climate.warmth)))
            + 0.35
                * crate::frost::splits(
                    f64::from(climate.warmth),
                    crate::frost::seasons(middle),
                    rain,
                ))
        .min(1.0);
        // Rock comes to the surface in places, and there are wide ones
        // without: some hundreds of metres of each.
        let shows = crate::noise::value(
            middle * (self.radius / 420.0),
            derive(self.seed, Subsystem::Rock, 0xb01e),
        ) + 0.35
            * crate::noise::value(
                middle * (self.radius / 130.0),
                derive(self.seed, Subsystem::Rock, 0xb01f),
            );
        let shows = ease(-0.05, 0.42, shows);
        // The foot of a wall: what has come down from it lies there. Looked
        // for uphill.
        let uphill = ground.slope.normalize_or_zero();
        let mut wall = 0.0f64;
        if rise > 0.12 && rise < 1.0 {
            for far in [25.0, 55.0] {
                let there = (middle + uphill * (far / self.radius)).normalize();
                let above = self.height(there, 6.0);
                wall = wall.max(ease(1.1, 1.9, above.slope.length() / self.radius));
            }
        }
        // ---- How many groups, and what of.
        let many = 1.5 * bare * shows * ease(0.2, 0.7, hard) + 0.06;
        let half =
            0.5 * std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << id.level.min(31));
        let east = DVec3::Y.cross(middle).normalize_or(DVec3::X);
        let north = middle.cross(east);
        let most = match kind {
            Kind::Mudstone => 1.4,
            Kind::Basalt => 5.5,
            _ => TALLEST,
        };
        // What is wanted: where, in metres from the middle, how high, how it
        // came there, and how far into others it may reach, as a share of
        // both their breadths.
        struct Wish {
            at: [f64; 2],
            high: f64,
            past: Past,
            leans: f64,
            lot: u64,
        }
        let mut wishes: Vec<Wish> = Vec::new();
        // Few great, many small: of what breaks there are some five times as
        // many of half the size. `least` and `greatest` in metres.
        let size = |t: f64, least: f64, greatest: f64| {
            const FALLS: f64 = 2.2;
            let (a, b) = (least.powf(-FALLS), greatest.powf(-FALLS));
            (a + (b - a) * t).powf(-1.0 / FALLS)
        };
        // The country's cracks run two ways, the same for miles: what stands
        // where it was made stands along them.
        let along = std::f64::consts::PI
            * crate::noise::value(
                middle * (self.radius / 9000.0),
                derive(self.seed, Subsystem::Rock, 0xb020),
            );
        let down = {
            let d = [-uphill.dot(east), -uphill.dot(north)];
            let l = d[0].hypot(d[1]).max(1.0e-9);
            [d[0] / l, d[1] / l]
        };
        for g in 0..2u64 {
            if lot(1 + g) >= many * if g == 0 { 1.0 } else { 0.35 } {
                continue;
            }
            let k = 1000 * (g + 1);
            let c = [
                (2.0 * lot(k) - 1.0) * half * 0.7,
                (2.0 * lot(k + 1) - 1.0) * half * 0.7,
            ];
            // (Who leads a group is no crumb.)
            let great = 1.5 + (most - 1.5).max(0.0) * lot(k + 2).powf(1.25);
            let which = lot(k + 4);
            // On a slope they lie strewn or in a trail; on level ground and
            // on a height they stand where the ground went from round them.
            let (tor, field) = (
                0.42 * (1.0 - ease(0.15, 0.45, rise)),
                0.30 + 0.35 * ease(0.1, 0.4, rise),
            );
            if which < tor {
                // A tor: some great ones side by side along the cracks,
                // touching, and the smaller the further from the heart.
                let n = 3 + (lot(k + 5) * 4.0) as u64;
                let mut reached = [0.0f64; 4];
                for i in 0..n {
                    let j = k + 10 + 4 * i;
                    let high = great * (1.0 - 0.13 * i as f64) * (0.75 + 0.35 * lot(j));
                    // Out along one of the four ways, next to the last there.
                    let way = if i == 0 {
                        0
                    } else {
                        (lot(j + 1) * 3.99) as usize
                    };
                    let far = if i == 0 {
                        0.0
                    } else {
                        reached[way] + 0.62 * high
                    };
                    reached[way] = far + 0.62 * high;
                    if i == 0 {
                        reached = [0.62 * high; 4];
                    }
                    let turn = along + way as f64 * std::f64::consts::FRAC_PI_2;
                    wishes.push(Wish {
                        at: [
                            c[0] + turn.cos() * far + 0.2 * high * (lot(j + 2) - 0.5),
                            c[1] + turn.sin() * far + 0.2 * high * (lot(j + 3) - 0.5),
                        ],
                        high,
                        past: Past::Weathered,
                        leans: 0.34,
                        lot: j,
                    });
                }
            } else if which < tor + field {
                // A field: strewn thickly in the middle and thinly outside.
                let n = 9 + (lot(k + 5) * 20.0) as u64;
                let wide = 7.0 + 10.0 * lot(k + 6);
                for i in 0..n {
                    let j = k + 10 + 4 * i;
                    let turn = lot(j) * std::f64::consts::TAU;
                    let far = wide * lot(j + 1);
                    wishes.push(Wish {
                        at: [c[0] + turn.cos() * far, c[1] + turn.sin() * far],
                        high: size(lot(j + 2), 0.4, (0.75 * great).max(0.8)),
                        past: if lot(j + 3) < 0.35 {
                            Past::Weathered
                        } else {
                            Past::Fallen
                        },
                        leans: 0.12,
                        lot: j,
                    });
                }
            } else {
                // One by itself, and what has come off it, downhill of it.
                wishes.push(Wish {
                    at: c,
                    high: great,
                    past: Past::Weathered,
                    leans: 0.0,
                    lot: k,
                });
                let n = (lot(k + 5) * 9.0) as u64;
                for i in 0..n {
                    let j = k + 10 + 4 * i;
                    let steep = ease(0.05, 0.35, rise);
                    let far = great * (0.7 + 3.4 * lot(j) * (0.5 + steep));
                    // All round it on the level, below it on a slope.
                    let turn = down[1].atan2(down[0])
                        + (lot(j + 1) - 0.5) * std::f64::consts::TAU * (1.0 - 0.85 * steep);
                    wishes.push(Wish {
                        at: [c[0] + turn.cos() * far, c[1] + turn.sin() * far],
                        high: size(lot(j + 2), 0.35, (0.55 * great).max(0.5)),
                        past: Past::Fallen,
                        leans: 0.15,
                        lot: j,
                    });
                }
            }
        }
        if wall > 0.0 {
            for i in 0..(wall * (6.0 + 16.0 * lot(3))) as u64 {
                let j = 5000 + 4 * i;
                wishes.push(Wish {
                    at: [(2.0 * lot(j) - 1.0) * half, (2.0 * lot(j + 1) - 1.0) * half],
                    high: size(lot(j + 2), 0.45, 0.8 * most),
                    past: Past::Fallen,
                    leans: 0.22,
                    lot: j,
                });
            }
        }
        // ---- The great ones first; a lesser one only where there is room.
        // Two may lean on each other, but none stands in another.
        wishes.sort_by(|a, b| b.high.total_cmp(&a.high));
        for w in wishes {
            // (What lies outside belongs to other ground.)
            if w.at.iter().any(|m| m.abs() > half * 0.98) {
                continue;
            }
            let at = (middle + (east * w.at[0] + north * w.at[1]) / self.radius).normalize();
            let (here, water, blown) = self.ground_water_and_sand(at, 2.0);
            let lean = here.slope.length() / self.radius;
            // Not on a face too steep to lie on, nor in a river (those have
            // stones of their own), and no small one looks out of deep sand.
            if lean > if w.past == Past::Weathered { 0.9 } else { 0.75 }
                || here.value < 1.2
                || water.is_some_and(|d| d.deep > -1.0)
                || (blown > 0.35 && w.high < 3.0)
            {
                continue;
            }
            // Nor what a flood would have carried off: it reaches some two
            // metres over the water of most days.
            if water.is_some_and(|d| {
                d.deep > -2.0 && crate::erosion::carries(d.deep + 2.0, d.slope) > w.high
            }) {
                continue;
            }
            let own = self.beds(at, 12.0).at(here.value);
            let (kind, colour) = if built > 0.5 {
                (Kind::Basalt, BASALT)
            } else {
                (own.kind, own.colour)
            };
            let bits = mix(seed ^ w.lot.wrapping_mul(0x632b_e59b_d9b4_e019));
            let variant = match w.past {
                Past::Weathered if rain < 0.22 => 0,
                Past::Weathered => 1,
                _ => 2,
            } + 3 * (bits >> 60 & 1) as usize;
            let shape = order_of(kind) * (BOULDERS + STONES) + variant;
            let reach = f64::from(shapes()[shape].reach);
            let mut high = w.high.min(TALLEST / reach.max(1.0));
            if kind == Kind::Mudstone {
                high = high.min(1.4);
            }
            // Sand and earth lie up against it: some of it stands in them.
            let foot = at * (self.radius + here.value - (0.06 + 0.35 * lean) * high);
            let room = out.iter().all(|o| {
                let both = o.breadth() + 0.8 * reach * high;
                foot.distance(o.foot) > (1.0 - w.leans) * both
            });
            if room {
                out.push(Loose {
                    foot,
                    high,
                    // Those that stand where they were made are turned as
                    // their cracks run.
                    turn: if w.leans > 0.3 {
                        along + (unit(mix(bits)) * 4.0).floor() * std::f64::consts::FRAC_PI_2
                    } else {
                        unit(mix(bits)) * std::f64::consts::TAU
                    }
                    .rem_euclid(std::f64::consts::TAU),
                    shape,
                    colour,
                });
            }
        }
        out.sort_by(|a, b| b.high.total_cmp(&a.high));
        out
    }

    /// The loose rocks whose feet lie within so many metres of a place.
    pub fn rocks_near(&self, direction: DVec3, reach: f64) -> Vec<Loose> {
        if !self.has_plates() {
            return Vec::new();
        }
        let level = self.rock_level();
        let east = direction.any_orthonormal_vector();
        let north = direction.cross(east);
        let steps = (reach / (0.45 * SIDE)).ceil().max(1.0) as i32;
        let mut seen = Vec::new();
        let mut all = Vec::new();
        for i in -steps..=steps {
            for j in -steps..=steps {
                let off = (east * f64::from(i) + north * f64::from(j)) * (reach / f64::from(steps));
                let id =
                    PatchId::containing(crate::cube::unit(direction + off / self.radius), level);
                if !seen.contains(&id) {
                    seen.push(id);
                    all.extend(
                        self.rocks_in(id).iter().copied().filter(|r| {
                            r.foot.normalize().distance(direction) * self.radius < reach
                        }),
                    );
                }
            }
        }
        all
    }
}

/// How far a loose rock is seen, as a share of how far trees are: until it is
/// about two dots high on a screen 1440 dots high. In four steps, for what is seen
/// equally far is drawn in one go. Nought: no further than its kind.
pub fn seen_for(high: f32) -> f32 {
    match high {
        h if h >= 6.0 => 9.0,
        h if h >= 3.6 => 5.0,
        h if h >= 1.8 => 2.5,
        _ => 0.0,
    }
}

/// Puts on a patch the loose rocks that lie on it: on one too wide for trees those
/// that are still seen where it is drawn.
pub(crate) fn lay(
    planet: &Planet,
    id: PatchId,
    center: DVec3,
    points: &[SurfacePoint],
    plants: &mut Vec<Plant>,
) {
    // How many times as wide as the widest with trees. Ground so wide is drawn from
    // this distance on, as a share of how far trees are seen: see `plants_end`.
    let wider = 1u32
        .checked_shl(u32::from(
            crate::flora::cell_level(planet.radius).saturating_sub(id.level),
        ))
        .map_or(f32::MAX, |cells| cells as f32 / crate::flora::WIDEST as f32);
    let from = if wider > 1.0 { wider / 0.8 } else { 0.0 };
    if from >= seen_for(f32::MAX) || points.iter().all(|p| p.height < 1.0) {
        return;
    }
    let level = planet.rock_level();
    let rows = rows();
    let mut own: Vec<Loose> = Vec::new();
    if id.level <= level {
        let n = 1u32 << (level - id.level);
        for x in 0..n {
            for y in 0..n {
                own.extend(
                    planet
                        .rocks_in(PatchId {
                            level,
                            x: id.x * n + x,
                            y: id.y * n + y,
                            ..id
                        })
                        .iter(),
                );
            }
        }
    } else {
        let by = id.level - level;
        own.extend(
            planet
                .rocks_in(PatchId {
                    level,
                    x: id.x >> by,
                    y: id.y >> by,
                    ..id
                })
                .iter(),
        );
    }
    // (One may lie past the edge of the square that it was asked for in; it
    // belongs to the patch that its foot is on.)
    own.retain(|r| {
        (id.level <= level || PatchId::containing(r.foot.normalize(), id.level) == id)
            && seen_for(r.high as f32) > from
    });
    if own.is_empty() {
        return;
    }
    // Nothing grows out of a rock.
    plants.retain(|p| {
        let at = center + Vec3::from(p.offset).as_dvec3();
        own.iter()
            .all(|r| at.distance(r.foot) > (0.75 * r.reach()).min(0.9 * r.high))
    });
    for r in &own {
        plants.push(Plant {
            offset: (r.foot - center).as_vec3().to_array(),
            height: r.high as f32,
            turn: r.turn as f32,
            shape: (rows[r.shape / 3] * VARIANTS + r.shape % 3) as u16,
            row: OPEN_GROUND,
            warmth: points[0].climate[0],
            rain: points[0].climate[1],
            tint: (r.turn / std::f64::consts::TAU) as f32 * 0.99,
            clad: false,
            far: false,
            stone: packed(r.colour),
        });
    }
    plants.sort_by(|a, b| {
        let far = |p: &Plant| p.reach();
        a.shape.cmp(&b.shape).then(far(a).total_cmp(&far(b)))
    });
}

/// The row in [`KINDS`] of each three of [`shapes`].
fn rows() -> &'static [usize] {
    static ROWS: OnceLock<Vec<usize>> = OnceLock::new();
    ROWS.get_or_init(|| {
        (0..ORDER.len() * (BOULDERS + STONES) / 3)
            .map(|k| {
                KINDS
                    .iter()
                    .position(|kind| kind.build == Build::Stone && usize::from(kind.stems) == k)
                    .expect("a row for every three rocks")
            })
            .collect()
    })
}

/// The kind of small stone that lies on the ground at a place, by its row,
/// and its colour.
pub(crate) fn stone_of(planet: &Planet, at: DVec3) -> (usize, [u8; 4]) {
    let height = planet.unwatered(at, 30.0).value;
    let layer = planet.beds(at, 30.0).at(height);
    let (kind, colour) = if planet.rock(at)[0] > 0.5 {
        (Kind::Basalt, BASALT)
    } else {
        (layer.kind, layer.colour)
    };
    (
        rows()[order_of(kind) * (BOULDERS + STONES) / 3 + BOULDERS / 3],
        packed(colour),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over many places: none stands in another, none is too large, there
    /// are many small ones to a great one, and nobody walks through them.
    #[test]
    fn they_lie_in_groups_and_are_solid() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, EARTH);
        let (mut all, mut great, mut small, mut near, mut empty) = (0, 0, 0, 0, 0);
        for k in 0..900u32 {
            let y = 0.8 - 1.6 * f64::from(k) / 900.0;
            let a = 2.399_963 * f64::from(k);
            let r = (1.0 - y * y).sqrt();
            let d = DVec3::new(r * a.sin(), y, r * a.cos());
            if planet.height(d, 400.0).value < 20.0 {
                continue;
            }
            let level = planet.rock_level();
            let own = planet.rocks_in(PatchId::containing(d, level));
            empty += usize::from(own.is_empty());
            for (i, r) in own.iter().enumerate() {
                all += 1;
                great += usize::from(r.high > 3.0);
                small += usize::from(r.high < 1.2);
                assert!(r.high <= TALLEST && 2.0 * r.reach() <= 2.0 * TALLEST + 0.01);
                for o in &own[..i] {
                    let gap = r.foot.distance(o.foot) / (r.breadth() + o.breadth());
                    assert!(gap > 0.55, "one stands in another: {gap}");
                    near += usize::from(gap < 1.3);
                }
                // Its heart is rock, and far over it is air.
                let up = r.foot.normalize();
                let heart = r.foot + up * (0.35 * r.high);
                if r.free(heart) < 0.0 {
                    assert!(r.floor(heart - up * 0.8, 0.5, 1.7).is_none(), "a wall");
                }
                assert!(r.free(r.foot + up * (r.high + 2.0)) > 0.0);
                // From above one comes to stand on it.
                let over = r.floor(r.foot + up * (r.high + 0.5), 0.5, 1.7);
                assert!(over.is_some_and(|o| o < 0.6));
            }
        }
        println!(
            "{all} rocks: {great} over 3 m, {small} under 1.2 m; {near} close together; {empty} squares without"
        );
        assert!(all > 100 && great > all / 40 && small > 3 * great && near > all / 6);
    }

    #[test]
    fn every_rock_is_what_its_kind_and_its_past_make_of_it() {
        let began = std::time::Instant::now();
        let all = shapes();
        println!(
            "{} rocks in {:.1} s",
            all.len(),
            began.elapsed().as_secs_f64()
        );
        for m in all {
            let s = &m.skins[0];
            let left: f32 = m.block.left.iter().sum::<f32>() * (m.block.cell as f32).powi(3);
            println!(
                "{:?} {:.1} m: {} and {} faces, reach {:.2}, {left:.1} m3",
                m.rock.kind,
                m.rock.high,
                s.triangles.len() / 3,
                m.skins[1].triangles.len() / 3,
                m.reach
            );
            assert!(s.triangles.len() > 3 * 12, "something is left of it");
            assert!(m.reach < 2.0, "no wider than so many heights");
        }
    }
}
