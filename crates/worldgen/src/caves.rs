//! Caves: hollows in the rock, each only where something made one.
//!
//! ## What makes them
//!
//! - **Water** in limestone. Rain that has gone through soil is sour and
//!   eats lime. It sinks in where it can, and runs out lower down; of all the
//!   ways through the rock, the one that carries most grows fastest and takes
//!   the others' water. So there is a trunk and there are branches.
//! - **Sour water from below**, in limestone under dry country: it eats out
//!   great halls, and leaves gypsum, which grows into crystals.
//! - **Lava.** A stream of thin lava skins over, and runs on below its own
//!   roof. When it ends the tunnel runs empty: one long smooth tube.
//! - **Hot veins** in the old floor: small hollows lined with quartz.
//! - **Frost**: where it never thaws, damp air grows ice on the rock.
//!
//! ## How one is held
//!
//! A cave is a tree of knots, each with a floor, a breadth and a height; and
//! one field, `air`, that says how far a place is from rock. Everything asks
//! that field: the skin that is drawn, the walker's feet, and the dark. It is
//! drawn in tiles of some forty metres, made as one comes near; each has the
//! skin that pieces of cliff have (`walls.rs`). The ground stays whole above,
//! and is left open only at the mouth.

use crate::cube::PatchId;
use crate::rock::{self, Kind};
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use crate::walls::Wall;
use glam::DVec3;
use std::sync::Arc;

mod way;
pub use way::WayIn;

/// The level of the squares that may hold one cave each: 2.4 km across.
const LEVEL: u8 = 12;
/// Cells along each side of a tile.
pub const TILE: usize = 48;
/// Where the mouth lies in its tile, as shares of it.
pub(crate) const MOUTH: [f64; 3] = [0.5, 0.25, 0.36];
/// Tiles that differ by their level alone.
const NAMES: usize = 180;
/// Metres to a box of a cave's index.
const BOX: f64 = 32.0;
/// Metres between knots.
const STEP: f64 = 5.0;

/// What made a cave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Water,
    Below,
    Lava,
    Veins,
    Frost,
}

impl Cause {
    /// By a short word, for tools.
    pub fn called(word: &str) -> Option<Self> {
        Some(match word {
            "lime" => Self::Water,
            "gypsum" => Self::Below,
            "tube" => Self::Lava,
            "quartz" => Self::Veins,
            "frost" => Self::Frost,
            _ => return None,
        })
    }
}

/// A place in the middle of a passage's floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knot {
    /// Metres along, into the hill and up from the mouth.
    pub at: DVec3,
    /// Half as wide as it is there, and how high.
    pub half: f64,
    pub high: f64,
    /// Metres to walk from the mouth.
    pub way: f64,
    /// The knot before it; the first is its own.
    pub from: usize,
    /// Cubic metres a second that run here: nought where the water has long
    /// found another way.
    pub flow: f64,
    /// Metres that the bed lies under the floor, and half as wide as it is.
    pub bed: f64,
    pub banks: f64,
    /// Whether one comes here from the knot before down a shaft.
    pub shaft: bool,
}

impl Knot {
    pub(crate) fn new(at: DVec3, half: f64, high: f64, way: f64, from: usize) -> Self {
        Self {
            at,
            half,
            high,
            way,
            from,
            flow: 0.0,
            bed: 0.0,
            banks: 0.0,
            shaft: false,
        }
    }

    /// Metres from the mouth's height at which its water stands.
    pub fn level(&self) -> f64 {
        self.at.z - (0.25 * self.bed).min(0.12)
    }
}

/// A great room: rounder and wider than any passage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hall {
    /// In the middle of its floor.
    pub at: DVec3,
    pub half: f64,
    pub high: f64,
    /// Metres deep that a lake lies in it; and at what height it stands.
    pub lake: f64,
    pub level: f64,
    pub way: f64,
    /// Cubic metres a second that run through it.
    pub flow: f64,
    /// What time has made of it: see `chamber.rs`.
    pub shape: crate::chamber::Chamber,
}

/// Rock left or grown between floor and roof.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pillar {
    at: DVec3,
    thick: f64,
    high: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cave {
    pub id: PatchId,
    pub cause: Cause,
    /// From the planet's centre to the mouth.
    pub origin: DVec3,
    /// Along the slope, into the hill, and up.
    pub ways: [DVec3; 3],
    /// Metres above the sea at the mouth.
    pub base: f64,
    /// What the folds add to a height here to get its bed (`rock.rs`).
    pub(crate) fold: f64,
    pub knots: Vec<Knot>,
    pub halls: Vec<Hall>,
    /// Whether it goes down to the water as a net (`delve.rs`).
    pub deep: bool,
    /// Metres that the water table lies above the mouth: less than nought.
    pub table: f64,
    pillars: Vec<Pillar>,
    /// The tiles that hold anything of it; the mouth's is the first.
    pub tiles: Vec<[i32; 3]>,
    pub(crate) seed: u64,
    /// Metres to a cell of its skin: the finer the narrower it is.
    pub cell: f64,
    /// Half as wide as its passages are for the most part, in metres. What
    /// ate it out decides that, and nobody who might want to go in.
    pub bore: f64,
    /// The lowest and the highest that it reaches, with its rock around it.
    low: DVec3,
    top: DVec3,
    /// Which knots come near each box of so many metres ([`BOX`]).
    index: std::collections::HashMap<[i32; 3], Vec<u32>>,
    /// What it has from the country over it.
    pub above: crate::countries::Above,
    /// The same cave with the way to a great bird's lair, if one is by it:
    /// see `caves/way.rs`. Found when first asked for.
    with_way: std::sync::OnceLock<Option<Arc<Cave>>>,
    /// Where that way comes to the lair, in a cave that has it.
    pub ways_in: Vec<WayIn>,
}

/// What is to be known of a place in a cave.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    /// Metres to the rock; below nought within it.
    pub free: f64,
    /// Metres to walk from the mouth.
    pub way: f64,
    /// How wide and high the passage is there.
    pub half: f64,
    pub high: f64,
    /// Cubic metres a second that run past it.
    pub flow: f64,
    /// Whether it was cut by hands.
    pub hewn: bool,
}

pub(crate) struct Lot(pub(crate) u64);

impl Lot {
    pub(crate) fn next(&mut self) -> f64 {
        self.0 = mix(self.0);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub(crate) fn between(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

pub(crate) fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Metres: further into rock or air than this nobody asks how far it is; and
/// a place that far in has nothing but the same within `SURE` less some two.
pub(crate) const SURE: f64 = 9.0;

impl Cave {
    pub fn local(&self, pos: DVec3) -> DVec3 {
        let off = pos - self.origin;
        DVec3::from_array(self.ways.map(|w| off.dot(w)))
    }

    pub fn world(&self, p: DVec3) -> DVec3 {
        self.origin + self.ways[0] * p.x + self.ways[1] * p.y + self.ways[2] * p.z
    }

    /// Whether a place lies in or right beside the box that holds it all.
    pub fn near(&self, pos: DVec3) -> bool {
        let p = self.local(pos);
        p.cmpge(self.low).all() && p.cmple(self.top).all()
    }

    /// The box about a knot's passage towards the knot before it.
    fn around(knots: &[Knot], k: usize) -> (DVec3, DVec3) {
        let (a, b) = (knots[k], knots[knots[k].from]);
        let wide = if a.shaft {
            a.half.max(b.half).max(b.high) + 3.0
        } else {
            // (With what the roof may have risen.)
            a.half
                .max(b.half)
                .max((a.high.max(b.high) * 2.2).min(a.high.max(b.high) + 6.0))
                + 3.0
        };
        (a.at.min(b.at) - wide, a.at.max(b.at) + wide)
    }

    fn indexed(knots: &[Knot]) -> std::collections::HashMap<[i32; 3], Vec<u32>> {
        let mut all: std::collections::HashMap<[i32; 3], Vec<u32>> = Default::default();
        for k in 1..knots.len() {
            let (from, to) = Self::around(knots, k);
            let (from, to) = (
                (from / BOX).floor().as_ivec3(),
                (to / BOX).floor().as_ivec3(),
            );
            for x in from.x..=to.x {
                for y in from.y..=to.y {
                    for z in from.z..=to.z {
                        all.entry([x, y, z]).or_default().push(k as u32);
                    }
                }
            }
        }
        all
    }

    /// The knots whose passage towards the knot before them comes near a box.
    fn beside(&self, low: DVec3, top: DVec3) -> Vec<u32> {
        let (from, to) = (
            (low / BOX).floor().as_ivec3(),
            (top / BOX).floor().as_ivec3(),
        );
        let mut all = Vec::new();
        for x in from.x..=to.x {
            for y in from.y..=to.y {
                for z in from.z..=to.z {
                    all.extend(self.index.get(&[x, y, z]).into_iter().flatten().copied());
                }
            }
        }
        if from != to {
            all.sort_unstable();
            all.dedup();
        }
        all.retain(|k| {
            let (from, to) = Self::around(&self.knots, *k as usize);
            from.cmple(top).all() && to.cmpge(low).all()
        });
        all
    }

    /// The rooms that come near a box.
    fn halls_by(&self, low: DVec3, top: DVec3) -> Vec<u32> {
        (0..self.halls.len() as u32)
            .filter(|n| {
                let h = &self.halls[*n as usize];
                let (up, down) = h.shape.reaches(h);
                let wide = DVec3::new(h.half, h.half, 0.0) + SURE;
                (h.at - wide - DVec3::Z * down).cmple(top).all()
                    && (h.at + wide + DVec3::Z * up).cmpge(low).all()
            })
            .collect()
    }

    /// The air at a place, by its measures from the mouth.
    pub fn air(&self, p: DVec3) -> Air {
        self.air_among(p, &self.beside(p, p), &self.halls_by(p, p))
    }

    fn air_among(&self, p: DVec3, near: &[u32], halls: &[u32]) -> Air {
        let nothing = Air {
            free: -9.0,
            way: f64::MAX,
            half: 0.0,
            high: 0.0,
            flow: 0.0,
            hewn: false,
        };
        let mut best = nothing;
        let mut free = f64::MIN;
        let mut over = 0.0;
        // Walls that hands have made are walls: no other room and no passage
        // goes through them, but by a door.
        let mut within = None;
        for &n in halls {
            let hall = &self.halls[n as usize];
            if !hall.shape.hewn {
                continue;
            }
            let off = p - hall.at;
            if off.length_squared() < 40.0 * 40.0 {
                let (aside, inside) = hall.shape.walls(hall, off);
                if aside < 0.0 {
                    within = Some((n, inside, off.z));
                }
            }
        }
        for &n in halls {
            let hall = &self.halls[n as usize];
            if within.is_some_and(|w| w.0 != n) {
                continue;
            }
            let off = p - hall.at;
            // (Left out only where it is so far that nobody asks how far: else
            // its rock would seem thicker than it is.)
            let (up, down) = hall.shape.reaches(hall);
            if off.truncate().length() > hall.half + SURE
                || off.z > up + SURE
                || off.z < -down - SURE
            {
                continue;
            }
            let (own, floor, hewn) = hall.shape.free(hall, off);
            if own > best.free {
                best = Air {
                    free: own,
                    way: hall.way + off.truncate().length() * 0.3,
                    half: hall.half,
                    high: hall.high,
                    flow: hall.flow,
                    hewn,
                };
                over = floor;
            }
            free = free.max(own);
        }
        let door = match within {
            Some((_, true, _)) => return self.finished(p, best, free, over),
            Some((_, false, high)) => 3.1 - high,
            None => f64::MAX,
        };
        for k in near {
            let mut b = self.knots[*k as usize];
            let mut a = self.knots[b.from];
            if b.shaft && b.at.z > a.at.z {
                // (One that comes down to it from above.)
                (a, b) = (
                    Knot { high: b.high, ..b },
                    Knot {
                        shaft: true,
                        half: b.half,
                        ..a
                    },
                );
            }
            let along = b.at - a.at;
            if b.shaft {
                // A round well, wider at its foot, where the water beats.
                let t = ((a.at.z - p.z) / (a.at.z - b.at.z).max(0.1)).clamp(0.0, 1.0);
                let axis = a.at + along * t;
                let half = a.half.min(b.half) + (b.half - a.half.min(b.half)) * t.powi(3);
                let aside = (p - axis).truncate().length();
                let bowl = b.bed * (1.0 - (aside / b.banks.max(0.1)).powi(2)).max(0.0);
                let own = (half - aside)
                    .min(p.z - b.at.z + bowl)
                    .min(a.at.z + a.high * 0.9 - p.z)
                    .min(door);
                if own > best.free {
                    best = Air {
                        free: own,
                        way: a.way + (b.way - a.way) * t,
                        half,
                        high: (a.at.z - b.at.z).min(40.0),
                        flow: b.flow,
                        hewn: false,
                    };
                    over = p.z - b.at.z;
                }
                free = free.max(own);
                continue;
            }
            let t = ((p - a.at).dot(along) / along.length_squared().max(1.0e-9)).clamp(0.0, 1.0);
            let s = t * t * (3.0 - 2.0 * t);
            let floor = a.at + along * t;
            let (half, high) = (
                a.half + (b.half - a.half) * s,
                a.high + (b.high - a.high) * s,
            );
            let off = p - floor;
            let aside = off.truncate().length();
            // Far in, neither roof nor floor keeps its height: where a crack
            // crosses it has gone up, and there what fell lies in a heap, if
            // no stream has carried it off.
            let (mut lifts, mut heap) = (0.0, 0.0);
            if off.length() < 2.0 * half + 2.0 * high && b.way > 45.0 && floor.z < -25.0 {
                let crack = crate::noise::value(floor / 15.0, self.seed ^ 21)
                    + 0.4 * crate::noise::value(floor / 6.0, self.seed ^ 22);
                lifts = (1.3 * high).min(6.0) * (crack - 0.10).max(0.0) * 1.5;
                if b.flow <= 0.0 {
                    let lies = crate::noise::value(p.with_z(floor.z) / 4.6, self.seed ^ 23);
                    heap = 0.30 * high * (0.8 * crack + 0.6 * lies).clamp(0.0, 1.0);
                }
            }
            // An oval whose belly lies low, cut off by the floor.
            let mid = 0.40 * high;
            let up = if off.z > mid {
                0.60 * high + lifts
            } else {
                0.85 * high
            };
            let round = (1.0 - glam::DVec2::new(aside / half, (off.z - mid) / up).length())
                * half.min(0.6 * high);
            // The stream has its own bed in the floor.
            let bed = a.bed + (b.bed - a.bed) * t;
            let banks = (a.banks + (b.banks - a.banks) * t).max(0.05);
            let bowl = bed * (1.0 - (aside / banks).powi(2)).max(0.0);
            let own = round.min(off.z + bowl - heap).min(door);
            if own > best.free {
                best = Air {
                    free: own,
                    way: a.way + (b.way - a.way) * t,
                    half,
                    high,
                    flow: b.flow,
                    hewn: false,
                };
                over = off.z;
            }
            // Where passages meet their corners are round.
            const ROUND: f64 = 0.7;
            free = if free == f64::MIN {
                own
            } else {
                let h = (0.5 + 0.5 * (own - free) / ROUND).clamp(0.0, 1.0);
                free + (own - free) * h + ROUND * h * (1.0 - h)
            };
        }
        self.finished(p, best, free, over)
    }

    /// The air at a place with the hand of time on its walls.
    fn finished(&self, p: DVec3, best: Air, mut free: f64, over: f64) -> Air {
        if free < -3.0 {
            return Air {
                free: free.max(-9.0),
                ..best
            };
        }
        // No wall is smooth. How rough it is, is its maker's hand.
        let (coarse, fine, ledges) = match self.cause {
            Cause::Water => (1.0, 0.35, 3.2),
            Cause::Below => (1.5, 0.30, 1.6),
            Cause::Lava => (0.35, 0.10, 0.0),
            Cause::Veins => (1.2, 0.55, 0.0),
            Cause::Frost => (0.8, 0.20, 1.0),
        };
        // The floor is what has settled there: nearly even. (And what was
        // dressed is only chipped.)
        let wall = if best.hewn {
            0.10
        } else {
            0.22 + 0.78 * smooth(0.3, 1.8, over)
        };
        let seed = self.seed;
        let mut rough = coarse * crate::noise::value(p / 5.3, seed ^ 1);
        rough += fine * crate::noise::value(p / 1.9, seed ^ 2);
        if ledges > 0.0 {
            // Firm beds stand out, soft ones are eaten back.
            // The wider the way, the further they have come to stand out.
            let far = (best.half / 2.5).clamp(1.0, 2.6);
            rough -= ledges * far * rock::bed(self.base + p.z + self.fold).0;
        }
        // (What is narrow has small bumps, but they can close it.)
        free += rough * wall * (best.half / 1.7).clamp(0.12, 1.0);
        for pillar in &self.pillars {
            let off = p - pillar.at;
            let far = off.truncate().length();
            if far > pillar.thick * 3.0 {
                continue;
            }
            // Slim in the middle, broad where it meets floor and roof.
            let t = (2.0 * off.z / pillar.high - 1.0).abs().min(1.4);
            let ribs =
                0.12 * crate::noise::value(DVec3::new(off.x, off.y, off.z * 0.15) / 0.7, seed ^ 3);
            let thick = pillar.thick * (0.62 + 0.75 * t.powi(4)) + ribs;
            free = free.min(far - thick);
        }
        Air { free, ..best }
    }

    /// How dark it is at a place, from 0 in the open to 1 where no light
    /// comes. `ground`: metres that the ground lies above the sea there.
    pub fn dark(&self, pos: DVec3, ground: f64) -> f64 {
        let p = self.local(pos);
        let high = self.base + p.z;
        if high > ground - 0.5 {
            return 0.0;
        }
        let air = self.air(p);
        if air.free < -2.5 {
            return 0.0;
        }
        self.fades(air.way)
    }

    /// How dark it is so many metres from the mouth: the narrower it is, the
    /// sooner.
    pub fn fades(&self, way: f64) -> f64 {
        let wide = (self.bore / 2.2).clamp(0.15, 1.5);
        smooth(6.0 * wide, 34.0 * wide, way)
    }

    /// How far a place is under the spell of the deep, from 0 to 1. The owner:
    /// "the deeper into the earth you go the more magical it gets, though
    /// other worldly laws like physics and erosion continue to apply
    /// naturally". It shines and grows; nothing else is let off anything.
    pub fn wonder(&self, p: DVec3) -> f64 {
        smooth(70.0, 900.0, -p.z)
    }

    /// The floor under someone whose feet are at a place: how many metres
    /// above the feet it lies, as `Hewn::floor` tells it; `ground` as above.
    pub fn floor(&self, feet: DVec3, ground: f64, step: f64, tall: f64) -> Option<f64> {
        let p = self.local(feet);
        let (under, over) = (p - DVec3::Z * 60.0, p + DVec3::Z * (step + tall));
        let (near, halls) = (self.beside(under, over), self.halls_by(under, over));
        let top = ground - self.base;
        let rock = |z: f64| -> f64 {
            // Above nought in rock.
            let air = self.air_among(DVec3::new(p.x, p.y, z), &near, &halls).free;
            (top - z).min(-air)
        };
        let mut at = p.z + step;
        if rock(at) > 0.0 {
            return None;
        }
        let lowest = self.low.z - 2.0;
        let mut below = at - 0.25;
        while rock(below) <= 0.0 {
            at = below;
            below -= if top - below < -2.0 {
                // Through open air at once down to the ground.
                (below - top - 1.0).max(0.25)
            } else {
                // (Down a shaft in strides, and never through a ledge.)
                (-0.4 * rock(below)).clamp(0.25, 6.0)
            };
            if below < lowest {
                break;
            }
        }
        for _ in 0..12 {
            let mid = 0.5 * (at + below);
            if rock(mid) > 0.0 {
                below = mid;
            } else {
                at = mid;
            }
        }
        let mut head = at + 0.35;
        while head < at + tall {
            if rock(head) > 0.0 {
                return None;
            }
            head += 0.3;
        }
        Some(at - p.z)
    }

    /// The tile of a number, as a piece that `walls.rs` can skin.
    pub fn tile(self: &Arc<Self>, k: usize) -> Wall {
        let size = TILE + 2;
        let lies = self.tiles[k];
        let corner: [f64; 3] = std::array::from_fn(|d| {
            (f64::from(lies[d]) - MOUTH[d]) * TILE as f64 * self.cell - self.cell
        });
        Wall {
            // (Levels that no patch has: names of tiles.)
            id: PatchId {
                level: if k == 0 {
                    LEVEL
                } else {
                    64 + (k % NAMES) as u8
                },
                // (A square has few numbers, and there is room above them.)
                x: self.id.x + ((k / NAMES) as u32) * (1 << LEVEL),
                ..self.id
            },
            corner: self.world(DVec3::from_array(corner)),
            ways: self.ways,
            size: [size; 3],
            cell: self.cell,
            foot: 0.0,
            high: 0.0,
            shore: false,
            rib: None,
            age: 0,
            cave: Some((self.clone(), k)),
        }
    }

    /// Metres from a place to the nearest part of a tile.
    pub fn off_tile(&self, k: usize, pos: DVec3) -> f64 {
        let p = self.local(pos);
        let long = TILE as f64 * self.cell;
        let far = |d: usize| {
            let from = (f64::from(self.tiles[k][d]) - MOUTH[d]) * long;
            (from - p[d]).max(p[d] - from - long).max(0.0)
        };
        far(0).hypot(far(1)).hypot(far(2))
    }

    /// The air at many places of one tile: what is near is found once.
    pub fn asks(&self, low: DVec3, top: DVec3) -> impl Fn(DVec3) -> Air + '_ {
        let near = self.beside(low, top);
        let halls = self.halls_by(low, top);
        move |p| self.air_among(p, &near, &halls)
    }

    /// The most roomy place of it: where to go to see it.
    pub fn heart(&self) -> &Knot {
        self.knots
            .iter()
            .filter(|k| k.way > 25.0)
            .max_by(|a, b| (a.half * a.high).total_cmp(&(b.half * b.high)))
            .unwrap_or(&self.knots[0])
    }

    /// How long all its passages are together, in metres.
    pub fn length(&self) -> f64 {
        self.knots
            .iter()
            .map(|k| k.at.distance(self.knots[k.from].at))
            .sum()
    }

    pub fn name(&self) -> &'static str {
        match self.cause {
            Cause::Water => "Limestone cave",
            Cause::Below => "Gypsum halls",
            Cause::Lava => "Lava tube",
            Cause::Veins => "Crystal hollow",
            Cause::Frost => "Frost cave",
        }
    }
}

/// Half as wide as a roof `over` metres thick lets a hollow be, if it would
/// be `half` wide: what is wider has long come down. (Rock on both sides bears
/// some six times what a ledge does, as in `hewn.rs`.)
pub fn widest_roof(half: f64, over: f64, hard: f64, wet: f64, pull: crate::gravity::Pull) -> f64 {
    let holds = |half: f64| {
        let lip = crate::steady::Lip {
            juts: half,
            thick: over.max(0.1),
            hard,
            wet,
            bears: 0.0,
            wind: 0.0,
        };
        6.0 * crate::steady::lip(&lip, pull) >= 1.0
    };
    let mut half = half;
    while half > 0.1 && !holds(half) {
        half *= 0.92;
    }
    half
}

impl Planet {
    /// The caves whose squares come within so many metres of a place.
    pub fn caves_near(&self, direction: DVec3, reach: f64) -> Vec<Arc<Cave>> {
        if !self.has_plates() {
            return Vec::new();
        }
        let east = direction.any_orthonormal_vector();
        let north = direction.cross(east);
        let side = std::f64::consts::FRAC_PI_2 / f64::from(1u32 << LEVEL) * self.radius;
        let steps = (reach / (0.6 * side)).ceil().max(1.0) as i32;
        let mut seen = Vec::new();
        let mut all = Vec::new();
        for i in -steps..=steps {
            for j in -steps..=steps {
                let off = (east * f64::from(i) + north * f64::from(j)) * (reach / f64::from(steps));
                let id =
                    PatchId::containing(crate::cube::unit(direction + off / self.radius), LEVEL);
                if !seen.contains(&id) {
                    seen.push(id);
                    all.extend(self.cave_in(id));
                }
            }
        }
        all
    }

    /// The square that a direction lies in, for `cave_in`.
    pub fn cave_square(direction: DVec3) -> PatchId {
        PatchId::containing(direction, LEVEL)
    }

    /// How wide a square is, as an angle.
    fn square(&self) -> f64 {
        std::f64::consts::FRAC_PI_2 / f64::from(1u32 << LEVEL)
    }

    /// The cave that a square holds, if any.
    pub fn cave_in(&self, id: PatchId) -> Option<Arc<Cave>> {
        if let Some(known) = self.walls().caves(id) {
            return known;
        }
        let found = self.find_cave(id).map(Arc::new);
        self.walls().keep_cave(id, found)
    }

    /// The cave of a square, found anew: for tools that time it.
    pub fn dig_again(&self, id: PatchId) -> Option<Cave> {
        self.find_cave(id)
    }

    fn find_cave(&self, id: PatchId) -> Option<Cave> {
        let seed = derive(
            self.seed,
            Subsystem::Rock,
            0x4341_5645_0000_0000
                ^ (u64::from(id.face as u8) << 58)
                ^ (u64::from(id.x) << 29)
                ^ u64::from(id.y),
        );
        let mut lot = Lot(mix(seed));
        // Land at all? (Asked first, for most of a world is sea.)
        let middle = id.direction(1, 1, 2);
        if self.height(middle, 500.0).value < 20.0 {
            return None;
        }
        // A few places, and the best of them.
        let mut best: Option<(f64, DVec3, Cause)> = None;
        // Lava is narrow: chance would seldom hit it.
        if let Some(flows) = self.flows() {
            for up in flows.tubes(middle, 0.75 * self.square(), self.years()) {
                if PatchId::containing(up, LEVEL) != id || self.height(up, 4.0).value < 12.0 {
                    continue;
                }
                if self.hollows(up, 100.0).is_some_and(|h| h.0 == Cause::Lava) {
                    best = Some((2.0, up, Cause::Lava));
                    break;
                }
            }
        }
        for tried in 0..24 {
            if best.is_some_and(|b| b.0 > 1.5) {
                break;
            }
            // (Where eight places have no rock for it, the rest have none.)
            if tried == 8 && best.is_none() {
                return None;
            }
            let (i, j) = (
                (lot.next() * 40.0) as u32 + 12,
                (lot.next() * 40.0) as u32 + 12,
            );
            let up = id.direction(i, j, 64);
            let here = self.height(up, 4.0);
            if here.value < 25.0 {
                continue;
            }
            let steep = here.slope.length() / self.radius;
            let Some((cause, likely)) = self.hollows(up, here.value) else {
                continue;
            };
            // Best where a hillside lets one walk straight in.
            let suits =
                likely * (0.25 + smooth(0.06, 0.35, steep)) * (1.0 - smooth(0.7, 1.0, steep));
            if suits > best.map_or(0.0, |b| b.0) {
                best = Some((suits, up, cause));
            }
        }
        let (_, up, cause) = best?;
        // Not every place that could have one has one.
        let often = match cause {
            Cause::Water => 0.55,
            Cause::Below => 0.40,
            Cause::Lava => 0.60,
            Cause::Veins => 0.22,
            Cause::Frost => 0.30,
        };
        if lot.next() > often {
            return None;
        }
        // Neither among cliffs with an inside of their own, nor by water.
        if self
            .cliffs_near(up, 60.0)
            .iter()
            .any(|w| w.middle().normalize().distance(up) * self.radius < w.reach() + 45.0)
        {
            return None;
        }
        (0..4).find_map(|_| self.dig(id, up, cause, &mut lot))
    }

    /// What would have hollowed the rock at a place, and how likely.
    fn hollows(&self, up: DVec3, height: f64) -> Option<(Cause, f64)> {
        let climate = self.climate(up, height as f32);
        let warmth = f64::from(climate.warmth);
        let rain = f64::from(climate.rain);
        if let Some((years, silica)) = self.young_rock(up) {
            // Only thin lava runs far enough under its skin; and it must
            // have cooled and run dry.
            return (years > 30.0 && silica < 52.5).then_some((Cause::Lava, 1.0));
        }
        let stone = self.beds(up, 4.0).at(height - 8.0);
        match stone.kind {
            Kind::Limestone if warmth < -3.0 => Some((Cause::Frost, 0.8)),
            Kind::Limestone if rain > 0.30 => Some((Cause::Water, 0.6 + 0.4 * rain)),
            Kind::Limestone => Some((Cause::Below, 0.7)),
            Kind::Granite => Some((Cause::Veins, 0.35)),
            // Old sea floors and old lava still hold their tubes for a while.
            Kind::Basalt => Some((Cause::Lava, 0.4)),
            _ => None,
        }
    }

    /// Metres down to the water that a cave would come to: that of the country,
    /// or in open lime, where that is lower, of the valley it drains to.
    fn stands_down(&self, up: DVec3, height: f64, cause: Cause) -> f64 {
        let country = self.sands().and_then(|s| s.down(up)).unwrap_or(0.0);
        let mut down = country;
        if cause == Cause::Water {
            let (a, b) = {
                let a = up.any_orthonormal_vector();
                (a, up.cross(a))
            };
            for far in [900.0, 2000.0, 3600.0] {
                for k in 0..8 {
                    let t = f64::from(k) * std::f64::consts::FRAC_PI_4 + far;
                    let to = up + (a * libm::cos(t) + b * libm::sin(t)) * (far / self.radius);
                    let there = self.height(crate::cube::unit(to), 60.0).value;
                    down = down.max(height - crate::aquifer::in_open_rock(there, far));
                }
            }
        }
        down.min(height).max(0.0)
    }

    /// Lays a cave from a mouth into the hill; nothing if it finds no room.
    fn dig(&self, id: PatchId, up: DVec3, cause: Cause, lot: &mut Lot) -> Option<Cave> {
        let here = self.height(up, 2.0);
        let rises = here.slope - up * up.dot(here.slope);
        let steep = rises.length() / self.radius;
        let some = up.any_orthonormal_vector();
        let turn = lot.between(0.0, std::f64::consts::TAU);
        // Into the hill; a tube under a gentle slope runs down it, as its
        // lava did.
        let into = match cause {
            _ if steep > 0.06 => rises.normalize(),
            _ => some * libm::cos(turn) + up.cross(some) * libm::sin(turn),
        };
        let ways = [into.cross(up), into, up];
        let origin = up * (self.radius + here.value);
        // Hollows are the wider the less the roof weighs.
        let light = self.pull().reach().sqrt().clamp(0.7, 3.0);
        let place = |p: DVec3| {
            let at = origin + ways[0] * p.x + ways[1] * p.y;
            crate::cube::unit(at)
        };
        let ground = |p: DVec3| self.height(place(p), 2.0).value - here.value;
        let wet = |p: DVec3| {
            self.ground_and_water(place(p), 8.0)
                .1
                .is_some_and(|w| w.deep > -3.0)
        };
        let (half, high, steps, forks) = match cause {
            Cause::Water => (lot.between(1.7, 2.8), lot.between(3.0, 4.6), 70, 4),
            Cause::Below => (lot.between(2.0, 3.0), lot.between(3.0, 4.2), 34, 2),
            Cause::Lava => (lot.between(3.6, 5.4), lot.between(4.2, 5.6), 75, 1),
            Cause::Veins => (lot.between(1.5, 1.9), lot.between(2.7, 3.2), 11, 1),
            Cause::Frost => (lot.between(1.8, 2.8), lot.between(3.0, 4.0), 26, 1),
        };
        // How far it was eaten out: by how much there was to eat it, how
        // soft the rock is, and how long it lasted. Most stay narrow, a few
        // grow wide. No thought is given to who might fit through.
        let climate = self.climate(up, here.value as f32);
        let hard = self.beds(up, 4.0).at(here.value - 8.0).hard;
        let soft = libm::exp(-1.6 * (hard - 0.6)).clamp(0.5, 1.7);
        let eats = match cause {
            Cause::Frost => 0.8,
            _ => 1.0,
        };
        let lasted = match cause {
            // A tube is as wide as its stream of lava was.
            Cause::Lava => lot.between(0.35, 1.35),
            _ => libm::exp(lot.between(-1.9, 0.75)),
        };
        let soft = if cause == Cause::Lava { 1.0 } else { soft };
        let eaten = match cause {
            Cause::Water => crate::erosion::eaten_by_seeping(f64::from(climate.rain), hard, lasted),
            _ => eats * soft * lasted,
        }
        .clamp(0.10, 2.4);
        let (half, high) = (half * light * eaten, high * light * eaten);
        let steps = ((steps as f64 * eaten.sqrt().clamp(0.35, 1.2)) as usize).max(5);
        let forks = if eaten < 0.4 { forks.min(1) } else { forks };
        // Where lime stands high over the water in the ground, the stream that
        // made it did not stop here: it found its way down.
        let table = -self.stands_down(up, here.value, cause);
        let deep_one = matches!(cause, Cause::Water | Cause::Below)
            && half > 1.0
            && table < -70.0
            && lot.next() < 0.75;
        // (What is that large is made of coarser cells, or it would be endless.)
        let cell = if deep_one {
            0.8
        } else {
            (0.42 * half).clamp(0.16, 0.8)
        };
        // How long it took, how hard the air draws through it and how much
        // the warmth outside swings from day to night and over the year.
        // (The climate as it is on the whole: `Planet` knows no weather.)
        let years = 1.5e5 * lasted;
        let draws = (2.0 + here.value / 500.0).min(9.0);
        let swings = 6.0 + 20.0 * (1.0 - up.y.abs()) * up.y.abs() * 4.0 * 0.5;
        let long = TILE as f64 * cell;
        let first = Knot {
            at: {
                // Its mouth lies in the ground, and no further out than the
                // tile that opens it reaches.
                let out = -(0.13 * long).min(5.0);
                let at = DVec3::new(0.0, out, 0.0);
                at + DVec3::Z * (ground(at) - 0.06 * high)
            },
            ..Knot::new(DVec3::ZERO, half * 1.15, high, 0.0, 0)
        };
        if wet(first.at) || wet(DVec3::new(0.0, 12.0, 0.0)) {
            return None;
        }
        // A roof has weight. Where it is too wide for how thick it is it has
        // long come down, and what is left is as wide as one that holds.
        // (Rock on both sides bears some six times what a ledge does, as in
        // `hewn.rs`.)
        let spans = |half: f64, over: f64| -> f64 {
            widest_roof(half, over, hard, f64::from(climate.rain), self.pull())
        };
        let mut knots = vec![first];
        let mut heads: Vec<(usize, f64, usize, f64)> = vec![(0, 0.0, steps, 1.0)];
        let mut forked = 0;
        while let Some((start, heading, steps, share)) = heads.pop() {
            let mut heading = heading;
            let mut last = start;
            let mut turning = 0.0;
            for step in 0..steps {
                let k = knots[last];
                let entering = k.way < (0.68 * long).min(26.0);
                turning = 0.7 * turning
                    + lot.between(-1.0, 1.0)
                        * match cause {
                            _ if entering => 0.05,
                            Cause::Lava => 0.10,
                            Cause::Veins => 0.12,
                            _ => 0.30,
                        };
                // Along a passage it is now wide, now narrow; and here and
                // there water has cut down through the floor: a high cleft.
                let swell = 1.0 + 0.45 * crate::noise::value(k.at / 23.0, lot.0 & 0xffff);
                let cleft = cause == Cause::Water
                    && !entering
                    && crate::noise::value(k.at / 41.0, id.x.into()) > 0.22;
                let (own_half, own_high) = if cleft {
                    (half * 0.62, high * 1.9)
                } else {
                    (half * swell, high * (0.6 + 0.4 * swell))
                };
                let (own_half, own_high) = (own_half * share, own_high * share);
                let need = if entering {
                    -9.0
                } else {
                    // A narrow hole needs little rock over it.
                    (3.5 * eaten.min(1.0)).max(0.5) + 0.35 * own_half
                };
                let found = [0.0, 0.35, -0.35, 0.8, -0.8, 1.3, -1.3]
                    .into_iter()
                    .take(if entering { 1 } else { 7 })
                    .find_map(|aside| {
                        let turn = heading + turning + aside;
                        let to = k.at + DVec3::new(libm::sin(turn), libm::cos(turn), 0.0) * STEP;
                        let top = ground(to);
                        // How deep it wants to lie.
                        let falls = if entering {
                            // Down until there is a roof over it.
                            if top - k.at.z - own_high < (4.5 * eaten).clamp(1.0, 4.5) {
                                -0.50
                            } else {
                                -0.10
                            }
                        } else if cause == Cause::Lava {
                            ((top - own_high - 6.0 - k.at.z) / STEP).clamp(-0.28, 0.28)
                        } else {
                            let deep = top - own_high - k.at.z;
                            let way = 0.5 * crate::noise::value(k.at / 17.0, id.y.into());
                            if deep > 32.0 {
                                way.max(0.0) + 0.2
                            } else if deep < 6.0 {
                                -0.4
                            } else {
                                way
                            }
                        };
                        let to = DVec3::new(to.x, to.y, k.at.z + falls * STEP);
                        // As much rock over its shoulders as over its head.
                        let side = DVec3::new(libm::cos(turn), -libm::sin(turn), 0.0) * own_half;
                        let cover =
                            top.min(ground(to + side)).min(ground(to - side)) - to.z - own_high;
                        let fits = cover > need
                            && here.value + to.z > 7.0
                            && to.x.hypot(to.y) < 900.0
                            // Not back into where it has been.
                            && !knots.iter().any(|o| {
                                o.way + 3.0 * STEP < k.way
                                    && o.at.distance(to) < o.half + own_half + 2.0
                            })
                            && !wet(to);
                        fits.then_some((to, turn))
                    });
                let Some((to, turn)) = found else {
                    break;
                };
                heading = turn - turning * 0.5;
                let over = ground(to) - to.z - own_high;
                let way = k.way + k.at.distance(to);
                // The wind that draws through it has eaten it as well.
                let by_air = crate::erosion::air_opens(draws, swings, way, years);
                let own_half = own_half + by_air;
                knots.push(Knot::new(
                    to,
                    if entering {
                        own_half
                    } else {
                        spans(own_half, over)
                    },
                    own_high + 1.5 * by_air,
                    way,
                    last,
                ));
                last = knots.len() - 1;
                if forked < forks && step > 8 && step + 6 < steps && lot.next() < 0.11 {
                    forked += 1;
                    let side = if lot.next() < 0.5 { 1.0 } else { -1.0 };
                    let left = ((steps - step) as f64 * lot.between(0.3, 0.7)) as usize;
                    heads.push((
                        last,
                        heading + side * lot.between(0.8, 1.35),
                        left,
                        share * lot.between(0.65, 0.85),
                    ));
                }
            }
        }
        let halls_made = if deep_one {
            let ground = |p: DVec3| ground(p);
            crate::delve::delve(
                self,
                &crate::delve::From {
                    up,
                    base: here.value,
                    table,
                    rain: f64::from(climate.rain),
                    warmth: f64::from(climate.warmth),
                    years,
                    seed: lot.0,
                    place: &place,
                    ground: &ground,
                },
                &mut knots,
            )
        } else {
            Vec::new()
        };
        // It must have come under a roof within the mouth's tile, and gone
        // on from there.
        let far = knots.iter().map(|k| k.way).fold(0.0, f64::max);
        let least = (if cause == Cause::Veins { 30.0 } else { 70.0 }) * eaten.clamp(0.25, 1.0);
        let roofed = knots
            .iter()
            .filter(|k| k.at.y > 0.44 * long && k.way < 40.0)
            .all(|k| ground(k.at) - k.at.z - k.high > (1.5 * eaten).min(1.5));
        if far < least || !roofed {
            return None;
        }
        // Halls: where passages meet and at their ends.
        let halls = match cause {
            Cause::Water => 3,
            Cause::Below => 2,
            Cause::Lava => 0,
            _ => 1,
        };
        // A roof that has come down to the day: only close under the ground,
        // where rock over a room is thin; in wet lime, on land that lies
        // level enough to hold a hollow.
        let mut halls_made = halls_made;
        {
            let mut lot = Lot(mix(lot.0 ^ 0x5111));
            let wide = 0.155 * long;
            let mid = DVec3::new(0.0, 0.26 * long, 0.0);
            let round = (0..8).map(|k| {
                let t = f64::from(k) * std::f64::consts::FRAC_PI_4;
                ground(mid + DVec3::new(libm::cos(t), libm::sin(t), 0.0) * 1.3 * wide)
            });
            let (low, top) = round.fold((f64::MAX, f64::MIN), |a, z| (a.0.min(z), a.1.max(z)));
            if cause == Cause::Water
                && climate.rain > 0.30
                && cell > 0.55
                && top - low < 0.55 * wide
                && lot.next() < 0.30
            {
                let deep = lot.between(11.0, 19.0);
                let mut hall = Hall {
                    at: mid.with_z(low - deep),
                    half: lot.between(10.0, 16.0),
                    high: deep - lot.between(3.0, 4.5),
                    lake: 0.0,
                    level: f64::MIN,
                    way: 0.0,
                    flow: 0.0,
                    shape: Default::default(),
                };
                let fold = self.beds(up, 4.0).fold;
                hall.shape = crate::chamber::Chamber::fallen_in(
                    &hall,
                    here.value + fold,
                    deep + top - low,
                    wide,
                    lot.0,
                );
                halls_made.push(hall);
            }
        }
        let mut pillars = Vec::new();
        for n in 0..halls {
            let (from, to) = match cause {
                Cause::Veins => (0.75, 1.0),
                Cause::Below if n == 0 => (0.8, 1.0),
                _ => (0.3 + 0.2 * f64::from(n), 0.55 + 0.2 * f64::from(n)),
            };
            let at = lot.between(from, to) * far;
            let Some(k) = (1..knots.len())
                .filter(|k| knots[*k].way > 34.0 && !knots[*k].shaft && knots[*k].flow == 0.0)
                .min_by(|a, b| {
                    (knots[*a].way - at)
                        .abs()
                        .total_cmp(&(knots[*b].way - at).abs())
                })
            else {
                continue;
            };
            let size = match cause {
                Cause::Water => lot.between(6.0, 13.0),
                Cause::Below => lot.between(9.0, 17.0),
                Cause::Veins => lot.between(4.0, 6.5),
                _ => lot.between(5.0, 9.0),
            } * light
                * eaten.min(1.4);
            // As large as the rock over it lets it be.
            let own = knots[k];
            let over = (0..8)
                .map(|t| {
                    let t = f64::from(t) * std::f64::consts::FRAC_PI_4;
                    ground(own.at + DVec3::new(libm::cos(t), libm::sin(t), 0.0) * size)
                })
                .fold(ground(own.at), f64::min)
                - own.at.z;
            let tall = (size * lot.between(0.8, 1.25)).min(over - 5.0);
            if tall < own.high {
                continue;
            }
            knots[k].half = spans(size.min(1.6 * tall), over - tall).max(own.half);
            knots[k].high = tall;
            if cause == Cause::Water {
                for _ in 0..(size * 0.6) as usize {
                    let turn = lot.between(0.0, std::f64::consts::TAU);
                    let far = size * lot.between(0.25, 0.75);
                    pillars.push(Pillar {
                        at: own.at + DVec3::new(libm::cos(turn), libm::sin(turn), 0.0) * far,
                        thick: lot.between(0.75, 1.5),
                        high: tall * (1.0 - 0.45 * (far / size).powi(2)),
                    });
                }
            }
        }
        let mut tiles = vec![[0, 0, 0]];
        let mut had = std::collections::HashSet::from([[0, 0, 0]]);
        let mut fill = |tiles: &mut Vec<[i32; 3]>, from: DVec3, to: DVec3| {
            let of = |v: DVec3| -> [i32; 3] {
                std::array::from_fn(|d| (v[d] / long + MOUTH[d]).floor() as i32)
            };
            let (from, to) = (of(from), of(to));
            for x in from[0]..=to[0] {
                for y in from[1]..=to[1] {
                    for z in from[2]..=to[2] {
                        if had.insert([x, y, z]) {
                            tiles.push([x, y, z]);
                        }
                    }
                }
            }
        };
        for k in &knots {
            let wide = if k.shaft { k.half } else { k.half.max(k.high) } + 2.5;
            let (from, to) = (
                k.at.min(knots[k.from].at) - DVec3::new(wide, wide, 2.5),
                k.at.max(knots[k.from].at)
                    + DVec3::new(
                        wide,
                        wide,
                        k.high
                            + 2.5
                            + if k.way > 45.0 && !k.shaft {
                                (0.9 * k.high).min(4.0)
                            } else {
                                0.0
                            },
                    ),
            );
            fill(&mut tiles, from, to);
        }
        for hall in &halls_made {
            let (up, down) = hall.shape.reaches(hall);
            let wide = DVec3::new(hall.half, hall.half, 0.0) + 3.0;
            let (from, to) = (
                hall.at - wide - DVec3::Z * down,
                hall.at + wide + DVec3::Z * up,
            );
            fill(&mut tiles, from, to);
        }
        tiles.truncate(80 * NAMES);
        let mut low = DVec3::splat(f64::MAX);
        let mut top = DVec3::splat(f64::MIN);
        for k in &knots {
            let wide = DVec3::new(k.half, k.half, k.high) + 3.0;
            low = low.min(k.at - wide);
            top = top.max(k.at + wide);
        }
        for hall in &halls_made {
            let (up, down) = hall.shape.reaches(hall);
            let wide = DVec3::new(hall.half, hall.half, up) + 3.0;
            low = low.min(hall.at - wide.with_z(down + 3.0));
            top = top.max(hall.at + wide);
        }
        // Whoever stands over it is near it as well.
        top.z += 60.0;
        let mut cave = Cave {
            index: Cave::indexed(&knots),
            id,
            cause,
            origin,
            ways,
            base: here.value,
            fold: self.beds(up, 4.0).fold,
            knots,
            deep: deep_one,
            halls: halls_made,
            table,
            pillars,
            tiles,
            seed: lot.0,
            cell,
            bore: half,
            low,
            top,
            above: crate::countries::Above::default(),
            with_way: Default::default(),
            ways_in: Vec::new(),
        };
        cave.above = crate::countries::Above {
            mean: f64::from(climate.warmth),
            winter: f64::from(climate.warmth) - crate::frost::seasons(up),
            rain: f64::from(climate.rain),
            warms: self.warms_down(up),
            floods: if !cave.deep {
                0.0
            } else {
                cave.floods(7.0, self.pull()).min(4.0)
            },
            pull: self.pull().get(),
        };
        Some(cave)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn earth() -> &'static Planet {
        static EARTH: std::sync::OnceLock<Planet> = std::sync::OnceLock::new();
        EARTH.get_or_init(|| Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH))
    }

    fn some_caves(most: usize) -> (Vec<Arc<Cave>>, usize) {
        let planet = earth();
        let mut found = Vec::new();
        let mut looked = 0;
        for k in 0..40_000u64 {
            let mut lot = Lot(mix(k ^ 0xcafe));
            let z = lot.between(-0.95, 0.95);
            let t = lot.between(0.0, std::f64::consts::TAU);
            let r = (1.0 - z * z).sqrt();
            let d = DVec3::new(r * t.cos(), z, r * t.sin());
            if planet.height(d, 5000.0).value < 30.0 {
                continue;
            }
            looked += 1;
            found.extend(planet.cave_in(Planet::cave_square(d)));
            if found.len() >= most {
                break;
            }
        }
        (found, looked)
    }

    #[test]
    fn caves_lie_under_a_roof_and_can_be_walked_from_end_to_end() {
        let planet = earth();
        let (caves, looked) = some_caves(40);
        println!("{} caves in {looked} squares of land", caves.len());
        let mut blocked = 0;
        let mut all = 0;
        for cave in &caves {
            println!(
                "{}: {:.1} m wide, {:.0} m long, {} tiles, {:.0} m wide at most, mouth at {:.0} m",
                cave.name(),
                2.0 * cave.bore,
                cave.length(),
                cave.tiles.len(),
                2.0 * cave.heart().half,
                cave.base
            );
            for k in &cave.knots[1..] {
                let pos = cave.world(k.at);
                let ground = planet.height(pos.normalize(), 2.0).value;
                if k.way > 30.0 {
                    let over = ground - cave.base - k.at.z - k.high;
                    assert!(over > 0.1, "{}: roof of {over} m", cave.name());
                }
            }
            // Walk to the farthest place, as a walker does: up steps of half
            // a metre, round what is in the way, and never through rock.
            let mut trail = vec![
                (0..cave.knots.len())
                    .max_by(|a, b| cave.knots[*a].way.total_cmp(&cave.knots[*b].way))
                    .unwrap(),
            ];
            while *trail.last().unwrap() != 0 {
                trail.push(cave.knots[*trail.last().unwrap()].from);
            }
            trail.reverse();
            let ground = |at: DVec3| planet.height(cave.world(at).normalize(), 2.0).value;
            let mut at = cave.knots[0].at;
            at.z = ground(at) - cave.base;
            let mut worst = 0.0f64;
            let mut there = 0.0;
            'way: for k in &trail[1..] {
                let to = cave.knots[*k].at;
                for _ in 0..200 {
                    let left = DVec3::new(to.x - at.x, to.y - at.y, 0.0);
                    if left.length() < 1.2 {
                        // (Over its roof is not in it.)
                        if at.z > to.z + 2.5 {
                            break 'way;
                        }
                        there = cave.knots[*k].way;
                        continue 'way;
                    }
                    let step = left.normalize() * 0.3;
                    let next = [0.0f64, 0.6, -0.6, 1.2, -1.2, 1.7, -1.7]
                        .into_iter()
                        .find_map(|turn| {
                            let step = DVec3::new(
                                step.x * turn.cos() - step.y * turn.sin(),
                                step.x * turn.sin() + step.y * turn.cos(),
                                0.0,
                            );
                            let feet = at + step;
                            let floor = cave.floor(cave.world(feet), ground(feet), 0.5, 1.7)?;
                            Some(feet + DVec3::Z * floor)
                        });
                    let Some(next) = next else {
                        break 'way;
                    };
                    worst = worst.max(at.z - next.z);
                    at = next;
                }
                break;
            }
            let end = cave.knots[*trail.last().unwrap()].way;
            println!("    walked {there:.0} of {end:.0} m, deepest step down {worst:.1} m");
            all += 1;
            blocked += i32::from(there < 0.9 * end);
        }
        println!("{blocked} of {all} caves could not be walked to the end");
        // Nobody made them for walkers: some let one in and some do not.
        assert!(caves.len() >= 20 && blocked * 10 > all && blocked * 10 < 9 * all);
        // Something is cut into some walls, and never where daylight comes.
        let walls: Vec<_> = caves
            .iter()
            .flat_map(|c| {
                crate::scratches::sites(c)
                    .into_iter()
                    .map(move |s| (c, s.0))
            })
            .collect();
        println!("{} walls with something cut into them", walls.len());
        assert!(walls.len() > 5);
        for (cave, site) in &walls {
            let before = cave.air(site.middle - site.into * 0.25);
            assert!(before.free > 0.0 && before.way > 9.0, "{before:?}");
        }
        // The same again.
        let again = planet.find_cave(caves[0].id).unwrap();
        assert_eq!(again, *caves[0]);
    }

    /// `Planet::hollow` takes a lump of cells for all rock or all air when its
    /// middle is far enough from any wall. No cell of such a lump may be
    /// anything else.
    #[test]
    fn a_lump_far_from_any_wall_is_all_one() {
        let planet = earth();
        let (caves, _) = some_caves(40);
        let mut deep: Vec<_> = caves.iter().filter(|c| !c.halls.is_empty()).collect();
        deep.extend(caves.iter().filter(|c| c.halls.is_empty()).take(6));
        let _ = planet;
        let (mut taken, mut asked) = (0, 0);
        for cave in deep {
            let long = TILE as f64 * cave.cell;
            let sure = 2.0 * cave.cell * 3.0f64.sqrt() + 4.0;
            let step = (cave.tiles.len() / 25).max(1);
            for tile in cave.tiles.iter().step_by(step) {
                let low = DVec3::from_array(std::array::from_fn(|d| {
                    (f64::from(tile[d]) - MOUTH[d]) * long
                }));
                let air = cave.asks(low, low + long);
                for k in 0..343u32 {
                    let at = DVec3::new(
                        f64::from(k % 7) + 0.5,
                        f64::from(k / 7 % 7) + 0.5,
                        f64::from(k / 49) + 0.5,
                    ) * 4.0
                        * cave.cell;
                    asked += 1;
                    let mid = air(low + at).free;
                    if mid.abs() <= sure {
                        continue;
                    }
                    taken += 1;
                    for c in 0..64u32 {
                        let off =
                            DVec3::new(f64::from(c % 4), f64::from(c / 4 % 4), f64::from(c / 16))
                                - 1.5;
                        let own = air(low + at + off * cave.cell).free;
                        assert!(
                            own * mid > 0.0,
                            "{}: {mid:.1} in the middle, {own:.1} beside it, at {:?}",
                            cave.name(),
                            low + at + off * cave.cell
                        );
                    }
                }
            }
        }
        println!("{taken} of {asked} lumps are all one");
        assert!(taken * 3 > asked);
    }
}
