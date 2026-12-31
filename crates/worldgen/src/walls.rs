//! Where rock stands with an inside: pieces of cliff that time has worked
//! on (`hewn.rs`), as they stand in the world.
//!
//! The world is laid out in squares of some 1.2 km. Each may hold one such
//! piece, at the steepest place in it, if that is a cliff high enough. It is
//! filled from the ground that is there: the same height, the same layers,
//! the same folds. Then it is worn, and skinned with points like the
//! ground's own, so that it is drawn, lit and coloured as ground. The
//! ground's mesh is left open where it stands.
//!
//! From many a cliff a rib of rock stands out. The cliff once stood as far
//! out as it does, and has fallen back on both sides of it, along two cracks.
//! The weather, or the sea, works on a rib from both sides, and first where
//! other cracks cross it. Where it is worn through, there is a hole.

pub mod lair;
mod ledges;

pub use ledges::{Hole, Ledge, Nose};

use crate::caves::Cave;
use crate::cube::PatchId;
use crate::hewn::{Block, Stuff, Works};
use crate::patch::SurfacePoint;
use crate::rock::{self, Kind};
use crate::seed::{Subsystem, derive};
use crate::terrain::Planet;
use glam::{DVec3, Vec3};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The level of patches that may hold one piece each.
const LEVEL: u8 = 13;
/// Ground of this level and finer is left open where a piece stands: points
/// some five metres apart. Coarser ground covers the piece's place whole: at
/// the foot of a cliff it stands many metres off, and one would look under
/// its edge.
pub const OPEN_FROM: u8 = 15;
/// Cells along the cliff, out of it, and up at most.
const LONG: usize = 96;
const OUT: usize = 64;
const HIGH: usize = 68;
/// The cell, counted outwards, at which the rim of the cliff stands.
const RIM: f64 = 20.0;
/// Cells above its floor below which a piece is not worn.
const LOWEST: f64 = 3.0;
/// Cells at the sides of a piece that are as the ground is.
const MARGIN: f64 = 4.0;

/// A piece of cliff, before it is worn.
#[derive(Clone, Debug, PartialEq)]
pub struct Wall {
    pub id: PatchId,
    /// From the planet's centre to the piece's lowest corner, inmost and
    /// at its beginning along the cliff.
    pub corner: DVec3,
    /// Along the cliff, out of it, and up.
    pub ways: [DVec3; 3],
    pub size: [usize; 3],
    /// Metres that a cell is wide.
    pub cell: f64,
    /// Metres above the average sea of its foot.
    pub foot: f64,
    /// Metres that the cliff is high.
    pub high: f64,
    /// Whether the sea stands at its foot.
    pub shore: bool,
    /// Metres that the rib is thick that stands out from it, if one does.
    pub rib: Option<f64>,
    /// Steps of time that have worked on it.
    pub age: usize,
    /// If it is no piece of cliff but a tile of a cave: which cave, and
    /// which of its tiles. The first holds the mouth, and the ground there.
    pub cave: Option<(Arc<Cave>, usize)>,
}

/// The pieces found so far; shared by every copy of a world.
#[derive(Default)]
pub struct Walls(
    Mutex<HashMap<PatchId, Option<Arc<Wall>>>>,
    Mutex<HashMap<PatchId, Option<Arc<Cave>>>>,
);

impl Walls {
    /// The cave of a square, if that has been asked before.
    pub(crate) fn caves(&self, id: PatchId) -> Option<Option<Arc<Cave>>> {
        self.1.lock().expect("caves").get(&id).cloned()
    }

    pub(crate) fn keep_cave(&self, id: PatchId, found: Option<Arc<Cave>>) -> Option<Arc<Cave>> {
        self.1
            .lock()
            .expect("caves")
            .entry(id)
            .or_insert(found)
            .clone()
    }
}

/// A piece as time has left it.
pub struct Hewn {
    pub wall: Arc<Wall>,
    block: Block,
    /// Its skin: from the planet's centre to its middle, points as those of
    /// a patch, and the corners of its triangles.
    pub center: DVec3,
    pub points: Vec<SurfacePoint>,
    pub triangles: Vec<u16>,
    /// What stands and hangs in it, if it is a tile of a cave.
    pub things: Vec<crate::flora::Plant>,
}

fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// How large the holes in a rib are, in square metres, seen along the cliff:
/// openings with rock above them and rock on the side away from the cliff.
fn holes(block: &Block) -> f64 {
    let [nx, ny, nz] = block.size;
    // Whether anything of the strip where a rib stands bars the view.
    let bars: Vec<bool> = (0..ny * nz)
        .map(|k| {
            let row = block.index([0, k % ny, k / ny]);
            block.left[row + nx / 2 - 18..row + nx / 2 + 18]
                .iter()
                .any(|l| *l > 0.5)
        })
        .collect();
    let mut cells = 0;
    for z in LOWEST as usize..nz - 1 {
        let row = &bars[z * ny..(z + 1) * ny];
        for y in 8..ny - 6 {
            if !row[y]
                // A roof, not a splinter.
                && (z + 1..nz).filter(|z| bars[z * ny + y]).count() >= 4
                && row[y + 1..ny - 4].contains(&true)
                && row[4..y].contains(&true)
            {
                cells += 1;
            }
        }
    }
    f64::from(cells) * block.cell * block.cell
}

impl Wall {
    /// A place given from the planet's centre, in cells along, out and up.
    pub fn cells(&self, pos: DVec3) -> [f64; 3] {
        self.ways.map(|w| (pos - self.corner).dot(w) / self.cell)
    }

    fn at(&self, cells: [f64; 3]) -> DVec3 {
        let [a, o, u] = self.ways;
        self.corner + (a * cells[0] + o * cells[1] + u * cells[2]) * self.cell
    }

    /// Whether the piece takes the ground's place at a point of it: within
    /// its sides, less a margin where both lie on each other.
    pub fn holds(&self, pos: DVec3) -> bool {
        let [x, y, _] = self.cells(pos);
        let m = MARGIN;
        (m..self.size[0] as f64 - m).contains(&x) && (m..self.size[1] as f64 - m).contains(&y)
    }

    /// Whether a place lies within its sides at all.
    pub fn near(&self, pos: DVec3) -> bool {
        let [x, y, _] = self.cells(pos);
        (0.0..self.size[0] as f64).contains(&x) && (0.0..self.size[1] as f64).contains(&y)
    }

    /// How much the ground at a place must keep its own shape, from 0 to 1:
    /// wholly where the piece is, for there the two meet, and ever less over
    /// the next metres. Elsewhere it slides into the coarser ground's shape
    /// with distance, which at the foot of a cliff lies many metres off.
    pub fn holds_still(&self, pos: DVec3) -> f64 {
        let [x, y, _] = self.cells(pos);
        let off = |c: f64, size: usize| (-c).max(c - size as f64).max(0.0);
        let off = off(x, self.size[0]).max(off(y, self.size[1]));
        (1.0 - off / 16.0).clamp(0.0, 1.0)
    }

    /// Whether it takes the place of the ground at a point of the ground:
    /// not where a hillside falls below the piece's floor, or rises above
    /// its top. There the ground goes on.
    pub fn takes(&self, ground: DVec3) -> bool {
        let z = self.cells(ground)[2];
        self.holds(ground) && (LOWEST..self.size[2] as f64 - 2.0).contains(&z)
    }

    /// Whether the piece has its own skin at a point of the ground, though it
    /// be in its margin. A square of ground that reaches farther than this
    /// must stay, or there would be nothing behind it.
    pub fn covers(&self, ground: DVec3) -> bool {
        let c = self.cells(ground);
        (0..3).all(|d| (1.5..self.size[d] as f64 - 2.0).contains(&c[d]))
    }

    /// Metres above the average sea below which there is only what the
    /// ground is.
    pub fn lowest(&self, radius: f64) -> f64 {
        self.corner.length() - radius + LOWEST * self.cell
    }

    /// Metres from its middle to its farthest corner, along the ground.
    pub fn reach(&self) -> f64 {
        0.5 * self.cell * (self.size[0] as f64).hypot(self.size[1] as f64)
    }

    pub fn middle(&self) -> DVec3 {
        self.at(self.size.map(|s| 0.5 * s as f64))
    }
}

impl Planet {
    /// The pieces that stand within so many metres of a place, and the mouths
    /// of caves: all that takes the ground's place.
    pub fn walls_near(&self, direction: DVec3, reach: f64) -> Vec<Arc<Wall>> {
        let mut all = self.cliffs_near(direction, reach);
        for cave in self.caves_near(direction, reach + 60.0) {
            let mouth = cave.tile(0);
            if mouth.middle().normalize().distance(direction) * self.radius < reach + mouth.reach()
            {
                all.push(Arc::new(mouth));
            }
        }
        all
    }

    /// The pieces of cliff alone.
    pub fn cliffs_near(&self, direction: DVec3, reach: f64) -> Vec<Arc<Wall>> {
        if !self.has_plates() {
            return Vec::new();
        }
        let east = direction.any_orthonormal_vector();
        let north = direction.cross(east);
        let side = std::f64::consts::FRAC_PI_2 / f64::from(1u32 << LEVEL) * self.radius;
        // Squares are nowhere narrower than two thirds of the mean.
        let steps = (reach / (0.6 * side)).ceil() as i32;
        let mut ids = std::collections::BTreeSet::new();
        for i in -steps..=steps {
            for j in -steps..=steps {
                let off = (east * f64::from(i) + north * f64::from(j)) * (reach / f64::from(steps));
                let id =
                    PatchId::containing(crate::cube::unit(direction + off / self.radius), LEVEL);
                ids.insert((id.face as u8, id.x, id.y, id.level));
                self.wall_in(id);
            }
        }
        let kept = self.walls().0.lock().expect("walls");
        kept.values()
            .flatten()
            .filter(|w| {
                ids.contains(&(w.id.face as u8, w.id.x, w.id.y, w.id.level))
                    && w.middle().normalize().distance(direction) * self.radius < reach + w.reach()
            })
            .cloned()
            .collect()
    }

    /// The piece that a square holds, if any.
    pub fn wall_in(&self, id: PatchId) -> Option<Arc<Wall>> {
        if let Some(known) = self.walls().0.lock().expect("walls").get(&id) {
            return known.clone();
        }
        let found = self.find_wall(id).map(Arc::new);
        self.walls()
            .0
            .lock()
            .expect("walls")
            .entry(id)
            .or_insert(found)
            .clone()
    }

    fn find_wall(&self, id: PatchId) -> Option<Wall> {
        const ACROSS: u32 = 16;
        let lot = derive(
            self.seed,
            Subsystem::Rock,
            0x5741_4c4c_0000_0000
                ^ (u64::from(id.face as u8) << 58)
                ^ (u64::from(id.x) << 29)
                ^ u64::from(id.y),
        );
        // The steepest place in the square, clear of its sides.
        let mut best = (0.0, DVec3::X);
        for k in 0..ACROSS * ACROSS {
            let to = id.direction(k % ACROSS * 4 + 2, k / ACROSS * 4 + 2, 64);
            let here = self.height(to, 8.0);
            if here.value < -30.0 {
                continue;
            }
            let steep = here.slope.length() / self.radius;
            if steep > best.0 {
                best = (steep, to);
            }
        }
        // A cliff climbs steeper than what has fallen from it.
        if best.0 < 1.1 {
            return None;
        }
        let up = best.1;
        let here = self.height(up, 2.0);
        let out = -(here.slope - up * up.dot(here.slope)).normalize_or_zero();
        if out == DVec3::ZERO || self.young_rock(up).is_some() {
            return None;
        }
        // Nor where a river, a creek or a lake has the ground: what falls
        // over a cliff there would fall behind the piece, or through it.
        let along = out.cross(up);
        let wet = |a: f64, b: f64| {
            let to = crate::cube::unit(up + (along * a + out * b) / self.radius);
            let water = self.ground_and_water(to, 8.0).1;
            water.is_some_and(|w| w.deep > -2.5)
        };
        if [-75.0, -50.0, -25.0, 0.0, 25.0, 50.0, 75.0]
            .iter()
            .any(|a| wet(*a, 0.0) || wet(*a, 25.0) || wet(*a, -20.0))
        {
            return None;
        }
        // Down to its foot and up to its rim.
        let height = |m: f64| {
            self.height(crate::cube::unit(up + out * (m / self.radius)), 2.0)
                .value
        };
        let end = |way: f64| {
            let (mut at, mut last) = (0.0, here.value);
            while at < 60.0 {
                let next = height(way * (at + 2.0));
                if (last - next) * way < 1.6 {
                    break;
                }
                (at, last) = (at + 2.0, next);
            }
            (at * way, last)
        };
        let ((_, foot), (rim, top)) = (end(1.0), end(-1.0));
        let high = top - foot.max(-4.0);
        if !(14.0..90.0).contains(&high) || top < 8.0 {
            return None;
        }
        let shore = foot < 1.5;
        let stone = self.beds(up, 2.0).at(0.5 * (foot + top));
        // Mud does not stand as a rib. And a rib is parted from its cliff, and
        // then pierced, where water comes out above a seam of mud in its lower
        // half; or by the sea. (Without either the cliff falls back as one.)
        let fold = self.beds(up, 2.0).fold;
        let seam = (2..(0.45 * high) as usize).any(|m| rock::bed(foot + m as f64 + fold).1);
        let rib = (stone.kind != Kind::Mudstone && (seam || shore) && unit(lot) < 0.9)
            .then(|| (7.0 + 6.0 * unit(lot.rotate_left(17))).min(0.4 * high));
        let cell = (high / 42.0).clamp(0.9, 2.2);
        // It must hold the ground at all its sides, or it would end in the air
        // there, or under a hill: where that takes more height than a piece may
        // have, none stands.
        let (mut low, mut top_of) = (foot - 8.0 * cell, foot + high + 6.0 + 2.0 * cell);
        let (half, inmost, outmost) = (0.5 * LONG as f64 - 1.0, 1.0 - RIM, OUT as f64 - 1.0 - RIM);
        for k in 0..=8 {
            let part = f64::from(k) / 8.0;
            let (a, b) = (
                half * (2.0 * part - 1.0),
                inmost + (outmost - inmost) * part,
            );
            for (a, b) in [(a, inmost), (a, outmost), (-half, b), (half, b)] {
                let to = up
                    + (out.cross(up) * a + out * b) * (cell / self.radius)
                    + out * (rim / self.radius);
                let ground = self.height(crate::cube::unit(to), cell).value;
                low = low.min(ground - 5.0 * cell);
                top_of = top_of.max(ground + 3.0 * cell);
            }
        }
        let tall = ((top_of - low) / cell).ceil() as usize;
        if tall > HIGH {
            return None;
        }
        let ways = [out.cross(up), out, up];
        let size = [LONG, OUT, tall];
        let corner = crate::cube::unit(up + out * (rim / self.radius)) * (self.radius + low)
            - ways[0] * (0.5 * LONG as f64 * cell)
            - out * (RIM * cell);
        Some(Wall {
            id,
            corner,
            ways,
            size,
            cell,
            foot,
            high,
            shore,
            rib,
            // (Where the land rises now walls are cut anew all the time; in old
            // land one wall has stood there and worn for ages.)
            age: 40
                + (60.0 * (0.4 * unit(lot.rotate_left(34)) + 0.6 * (1.0 - self.youth(up))))
                    as usize,
            cave: None,
        })
    }

    /// Fills a piece with the rock that is there, and lets time work on it.
    /// `wind` is the one that blows most there, in m/s. Takes a second or
    /// more: not for the thread that draws.
    pub fn hew(&self, wall: &Arc<Wall>, wind: DVec3) -> Hewn {
        if let Some((cave, tile)) = &wall.cave {
            return self.hollow(wall, cave, *tile);
        }
        let [nx, ny, _] = wall.size;
        let cell = wall.cell;
        // The ground and its beds, once for each column.
        let columns: Vec<(f64, rock::Beds)> = (0..nx * ny)
            .map(|k| {
                let at = wall.at([(k % nx) as f64 + 0.5, (k / nx) as f64 + 0.5, 0.0]);
                let to = crate::cube::unit(at);
                let height = self.height(to, cell).value;
                (height, self.beds(to, cell))
            })
            .collect();
        let round = |at: [f64; 3]| {
            // How much higher the round planet's sea lies below a corner of
            // the flat piece than under its middle: a millimetre.
            wall.at(at).length() - self.radius
        };
        let lot = |k: u64| {
            unit(derive(
                self.seed,
                Subsystem::Rock,
                k ^ (u64::from(wall.id.x) << 32) ^ u64::from(wall.id.y),
            ))
        };
        // Where the rim of the cliff runs, for each column along it.
        let rim: Vec<f64> = (0..nx)
            .map(|x| {
                let top = (0..8)
                    .map(|y| columns[y * nx + x].0)
                    .fold(f64::MIN, f64::max);
                (0..ny)
                    .rev()
                    .find(|y| columns[y * nx + x].0 > top - 0.25 * wall.high)
                    .unwrap_or(RIM as usize)
                    .clamp(10, 28) as f64
            })
            .collect();
        let apart = {
            let (h, b) = &columns[(ny / 2) * nx + nx / 2];
            b.at(h - 0.5 * wall.high).cracks.apart.clamp(16.0, 30.0)
        };
        let shift = lot(91);
        // The rib: where its middle runs, how far out it reaches, how high it
        // stands there.
        let root = rim[nx / 2];
        let reach = (0.8 * wall.high / cell).clamp(20.0, OUT as f64 - 12.0 - root);
        let lowest = wall.lowest(self.radius);
        let rib_at = |c: [f64; 3], height: f64| -> f64 {
            let Some(thick) = wall.rib else {
                return f64::MIN;
            };
            let bend = 3.0 * libm::sin(c[1] * 0.11 + 6.0 * shift) + 1.2 * libm::sin(c[1] * 0.37);
            let out = (c[1] - root) / reach;
            let (x, y) = (c[0] as usize, c[1] as usize);
            if out < -0.05 {
                return f64::MIN;
            }
            // It starts as high as the cliff it stands out from.
            let crest = columns[(root as usize - 3) * nx + x].0;
            let deep = (crest - height).max(0.0) / cell;
            // Its crest falls outwards, in steps and saddles.
            let top = crest
                - wall.high * (0.28 * out.max(0.0) + 0.07 * libm::sin(c[1] * 0.3 + 9.0 * shift));
            let half = 0.5 * thick / cell * (1.0 + 0.25 * libm::sin(c[1] * 0.23 + 4.0 * shift));
            let side = half + 0.10 * deep - (c[0] - 0.5 * nx as f64 - bend).abs();
            let end = (1.0 - out) * reach + 0.12 * deep;
            // It stands on ground, and does not hang over the piece's floor.
            let on = (columns[y * nx + x].0 - lowest) / cell - 1.5;
            side.min(end).min((top - height) / cell).min(on) + 0.5
        };
        let ledges = self.shaped(wall, wind);
        // Metres behind the face of the wall at a height. (Looked for from
        // within: a hill that stands across from it has a face of its own.)
        let within = |x: usize, y: f64, height: f64| {
            let face = (0..ny)
                .find(|k| columns[k * nx + x].0 <= height)
                .unwrap_or(ny);
            (if face == 0 { -9.0 } else { face as f64 } - y) * cell
        };
        let mut block = Block::new(wall.size, cell, |at| {
            let c = at.map(|m| m / cell);
            let (x, y) = (c[0] as usize, c[1] as usize);
            let (ground, beds) = &columns[y * nx + x];
            let height = round(c);
            let layer = beds.at(height);
            // Beds within a layer are not equally firm.
            let (firm, parting) = rock::bed(height + beds.fold);
            // And no bed is even along itself.
            let own = crate::noise::value(
                DVec3::from_array(at) / DVec3::new(9.0, 9.0, 3.5),
                derive(self.seed, Subsystem::Rock, 77),
            );
            let beds_here = matches!(layer.kind, Kind::Sandstone | Kind::Limestone);
            let hard = if beds_here && parting {
                0.2
            } else {
                (layer.hard + firm + 0.22 * own).clamp(0.05, 1.0)
            };
            // Cracks across the cliff, that let the weather in.
            // Two sets of them: across the cliff and along it.
            let sway = 0.10 * libm::sin(c[2] * cell / 9.0);
            let crack = |c: f64, apart: f64| {
                let t = c * cell / apart + shift + sway;
                let off = (t - t.floor() - 0.5) * apart;
                libm::exp(-(off / 2.5) * (off / 2.5))
            };
            let weak = 1.0 + 1.2 * crack(c[0], apart).max(crack(c[1], 0.7 * apart));
            let fills = ((ground - height) / cell + 0.5).max(rib_at(c, height));
            match ledges.at(c[0], height, |height| within(x, c[1], height)) {
                Some(ledges::Shaped::Air) => Stuff {
                    fills: 0.0,
                    hard,
                    weak,
                },
                Some(ledges::Shaped::Firm(firm)) => Stuff {
                    fills: fills.min(1.0).max(firm.min(1.0)),
                    // (What still stands is the hardest of it, without a crack.)
                    hard: 1.4,
                    weak: 0.3,
                },
                None => Stuff { fills, hard, weak },
            }
        });
        let climate = {
            let to = crate::cube::unit(wall.middle());
            self.climate(to, columns[nx / 2].0 as f32)
        };
        let works = Works {
            pull: self.pull(),
            rain: f64::from(climate.rain),
            frost: crate::frost::splits(
                f64::from(climate.warmth),
                crate::frost::seasons(wall.middle().normalize()),
                f64::from(climate.rain),
            ),
            wind: [wind.dot(wall.ways[0]), wind.dot(wall.ways[1])],
            sea: wall
                .shore
                .then(|| -round([0.5 * nx as f64, 0.5 * ny as f64, 0.0])),
            loose: false,
            rolled: 0.0,
        };
        if wall.rib.is_some() {
            // How far a rib has got is its own lot, not how many years it
            // took: hard rock takes long over what soft rock does soon. An
            // arch is a stage, and passes: so the lot is how wide the hole
            // has grown when one comes by. A rib that never opens wears down
            // until little of it stands.
            let stands = |block: &Block| -> f64 {
                let mut sum = 0.0;
                for z in 11..wall.size[2] {
                    for y in root as usize + 2..ny - 6 {
                        for x in nx / 2 - 16..nx / 2 + 16 {
                            sum += f64::from(block.left[block.index([x, y, z])]);
                        }
                    }
                }
                sum
            };
            let at_first = stands(&block);
            let wide = 15.0 + 0.10 * wall.high * wall.high * lot(92);
            for _ in 0..150 {
                block.wear(&works, 2.0);
                if holes(&block) > wide || stands(&block) < 0.35 * at_first {
                    break;
                }
            }
        } else {
            for _ in 0..wall.age {
                block.wear(&works, 1.5);
            }
        }
        // Whatever holes run to its sides, or has come down there: at the sides it
        // is the ground, for there the ground goes on.
        for y in 0..ny {
            for x in 0..nx {
                if x.min(nx - 1 - x).min(y).min(ny - 1 - y) > 3 {
                    continue;
                }
                let ground = columns[y * nx + x].0;
                for z in 0..wall.size[2] {
                    let height = round([x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5]);
                    let fills = ((ground - height) / cell + 0.5).clamp(0.0, 1.0);
                    let i = block.index([x, y, z]);
                    block.left[i] = fills as f32;
                }
            }
        }
        let (center, points, triangles) = self.skin(wall, &block);
        Hewn {
            wall: wall.clone(),
            block,
            center,
            points,
            triangles,
            things: Vec::new(),
        }
    }

    /// Fills a tile of a cave with rock and air, and skins it.
    fn hollow(&self, wall: &Arc<Wall>, cave: &Arc<Cave>, tile: usize) -> Hewn {
        let [nx, ny, nz] = wall.size;
        let cell = wall.cell;
        let mouth = tile == 0;
        let low = cave.local(wall.corner);
        let long = DVec3::new(nx as f64, ny as f64, nz as f64) * cell;
        let air = cave.asks(low, low + long);
        // Only at the mouth does the ground itself pass through.
        let ground: Vec<f64> = if mouth {
            (0..nx * ny)
                .map(|k| {
                    let at = wall.at([(k % nx) as f64 + 0.5, (k / nx) as f64 + 0.5, 0.0]);
                    self.height(crate::cube::unit(at), cell).value - cave.base
                })
                .collect()
        } else {
            vec![f64::MAX; nx * ny]
        };
        // Most of a tile is all rock or all air. Its middle tells that for
        // each lump of cells at once: the way to the nearest wall is known, and
        // no cell of the lump is further from the middle than that.
        const LUMP: usize = 4;
        let lumps = [nx, ny, nz].map(|n| n.div_ceil(LUMP));
        let sure = 0.5 * LUMP as f64 * cell * 3.0f64.sqrt() + 4.0;
        let whole: Vec<f64> = (0..lumps[0] * lumps[1] * lumps[2])
            .map(|k| {
                let at = [
                    k % lumps[0],
                    k / lumps[0] % lumps[1],
                    k / lumps[0] / lumps[1],
                ];
                let mid = DVec3::from_array(at.map(|i| (i as f64 + 0.5) * LUMP as f64 * cell));
                air(low + mid).free
            })
            .collect();
        let block = Block::new(wall.size, cell, |at| {
            let p = low + DVec3::from_array(at);
            let [x, y, z] = at.map(|m| (m / cell) as usize);
            let lump = (z / LUMP * lumps[1] + y / LUMP) * lumps[0] + x / LUMP;
            let free = if whole[lump].abs() > sure {
                whole[lump]
            } else {
                air(p).free
            };
            let side = x == 0 || y == 0 || x + 1 == nx || y + 1 == ny;
            // Closed at its sides, as the pieces of cliff are; but the way
            // in stays open.
            let fills = if mouth && side && free < -2.0 * cell {
                0.0
            } else {
                let over = ((ground[y * nx + x] - p.z) / cell).min(9.0);
                (over.min(-free / cell) + 0.5).clamp(0.0, 1.0)
            };
            Stuff {
                fills,
                hard: 0.5,
                weak: 1.0,
            }
        });
        let (center, mut points, mut triangles) = self.skin(wall, &block);
        if triangles.is_empty() {
            // All rock, or all air: one speck stands for it, for a tile is
            // drawn as every other.
            points = vec![SurfacePoint::speck()];
            triangles = vec![0, 0, 0];
        }
        // One rock for the whole cave, or its shade would change where two
        // tiles meet.
        let rock = self.makeup(cave.origin.normalize(), 2.0 * cell);
        for point in &mut points {
            let pos = center + Vec3::from(point.offset).as_dvec3();
            let p = cave.local(pos);
            let here = air(p);
            // Which of the two it is that ends here: the ground, or the rock
            // round the cave.
            let inside = if mouth {
                let [x, y, _] = wall.cells(pos);
                let k = (y as usize).min(ny - 1) * nx + (x as usize).min(nx - 1);
                // (The closed sides belong to the ground.)
                let edge = x.min(y).min(nx as f64 - x).min(ny as f64 - y);
                if edge < 2.0 && here.free < -1.25 * cell {
                    point.normal = cave.ways[2].as_vec3().to_array();
                    point.parent_normal = point.normal;
                    0.0
                } else {
                    (((ground[k] - p.z).abs() - here.free.abs()) / (1.1 * cell) + 0.4)
                        .clamp(0.0, 1.0)
                }
            } else {
                1.0
            };
            if inside > 0.5 {
                point.climate = rock;
                // How deep in the world, and so how strange (`Cave::wonder`).
                point.climate[2] = cave.wonder(p) as f32;
                // What it is like there: see `cave_color` for how it looks.
                let place = cave.place(p, &here);
                point.climate[0] = (-30.0 + 70.0 * place.flooded) as f32;
                point.climate[1] = place.ice as f32;
                point.climate[3] = place.slime as f32;
                point.climate[4] = place.sour as f32;
                point.climate[5] = place.hewn as f32;
            }
            let way = if here.way == f64::MAX { 99.0 } else { here.way };
            let dark = cave.fades(way);
            let [sees, ..] = point.parent_offset;
            let gate = 1.0
                - inside
                    * (1.0
                        - libm::exp(
                            -(way - 1.3 * cave.bore).max(0.0) / (5.0 * cave.bore).max(0.8),
                        ));
            // What it is made of, for the drawing: old lava, or ice on stone.
            point.mud = match cave.cause {
                crate::caves::Cause::Lava => 0.5,
                crate::caves::Cause::Frost => 1.0,
                _ => 0.0,
            } * inside as f32;
            // From 1 to 2: how much it is a cave's wall; from there on how
            // far from the light.
            point.parent_offset = [
                sees * gate as f32,
                (1.0 + inside * (1.0 + 0.99 * dark)) as f32,
                0.0,
            ];
        }
        crate::scratches::carve(cave, tile, center, &mut points, &mut triangles);
        let mut things = crate::hollows::furnish(self, cave, center, &points, tile);
        crate::laws::settle(&mut things, self.pull());
        if let Some(like) = points.first().copied() {
            crate::cavewater::pour(
                cave,
                tile,
                self.pull(),
                center,
                SurfacePoint {
                    climate: rock,
                    ..like
                },
                &mut points,
                &mut triangles,
            );
        }
        Hewn {
            wall: wall.clone(),
            block,
            center,
            points,
            triangles,
            things,
        }
    }

    /// The skin of a piece: a point in every cell that the surface passes
    /// through, at the middle of where it crosses the cell's edges ("surface
    /// nets"), joined to its neighbours. Its points tell of the ground what
    /// a patch's do. Under the sea they lie on it, as a patch's do.
    pub(crate) fn skin(&self, wall: &Wall, block: &Block) -> (DVec3, Vec<SurfacePoint>, Vec<u16>) {
        // Closed at its sides, as a body: ground seen from afar is coarser
        // than the piece, and where the two miss each other by some metres
        // there must be rock behind, not sky. So a row of air lies around it.
        // (A tile of a cave brings a row of its neighbours instead.)
        let tile = wall.cave.as_ref().map(|c| c.1);
        let padded;
        let block = if tile.is_some() {
            block
        } else {
            padded = block.padded();
            &padded
        };
        let shift = if tile.is_some() { 0.0 } else { 1.0 };
        let [nx, ny, nz] = block.size;
        let center = wall.middle();
        let full = |x: usize, y: usize, z: usize| f64::from(block.left[block.index([x, y, z])]);
        // Which way it faces is read from the rock as it is over some three
        // cells: light would jump from cell to cell otherwise.
        let mut soft = block.left.clone();
        for step in [1, nx, nx * ny] {
            let from = soft.clone();
            for i in step..soft.len() - step {
                soft[i] = 0.25 * from[i - step] + 0.5 * from[i] + 0.25 * from[i + step];
            }
        }
        let mut number = vec![u32::MAX; nx * ny * nz];
        // How much of the sky a point sees past the rock around it: rays go
        // out evenly over the sky, those near its zenith counting for most
        // as they do on level ground. Open level ground sees all of it, a
        // wall half, a ceiling none.
        const RAYS: usize = 40;
        const FAR: usize = 30;
        let rays: [[f64; 3]; RAYS] = std::array::from_fn(|k| {
            let up = libm::sqrt((k as f64 + 0.5) / RAYS as f64);
            let turn = k as f64 * 2.399_963_229_728_653;
            let flat = libm::sqrt(1.0 - up * up);
            [flat * libm::cos(turn), flat * libm::sin(turn), up]
        });
        let sees = |at: [f64; 3], faces: [f64; 3]| -> f64 {
            let long = faces.iter().map(|f| f * f).sum::<f64>().sqrt().max(1.0e-9);
            let mut seen = 0.0;
            for ray in &rays {
                let meets: f64 = ray.iter().zip(&faces).map(|(r, f)| r * f).sum::<f64>() / long;
                if meets <= 0.0 {
                    continue;
                }
                let free = (2..=FAR).all(|step| {
                    let q: [f64; 3] = std::array::from_fn(|d| at[d] + ray[d] * step as f64 - 0.5);
                    let inside = (0..3).all(|d| q[d] >= 0.0 && q[d] < block.size[d] as f64);
                    !inside || full(q[0] as usize, q[1] as usize, q[2] as usize) <= 0.5
                });
                if free {
                    // The rays lie as thick as their height above the
                    // horizon has it; a tilted face counts them its own way.
                    seen += meets / ray[2].max(0.15);
                }
            }
            (seen / RAYS as f64).min(1.0)
        };
        // Deep in a cave all that is asked of it is what rock it is.
        let lump = if tile.is_some_and(|t| t > 0) { 16 } else { 2 };
        let mut points = Vec::new();
        let mut makings: HashMap<(usize, usize), [f32; 14]> = HashMap::new();
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                // Most cells lie all in rock or all in air. That is told from
                // the four corners of each side, and one side is the next
                // cell's other.
                let row = block.index([0, y, z]);
                let side = |x: usize| -> u8 {
                    let i = row + x;
                    u8::from(block.left[i] > 0.5)
                        + u8::from(block.left[i + nx] > 0.5)
                        + u8::from(block.left[i + nx * ny] > 0.5)
                        + u8::from(block.left[i + nx * ny + nx] > 0.5)
                };
                let mut next = side(0);
                for x in 0..nx - 1 {
                    let before = std::mem::replace(&mut next, side(x + 1));
                    if matches!(before + next, 0 | 8) {
                        continue;
                    }
                    let v: [f64; 8] = std::array::from_fn(|k| {
                        full(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2 & 1)) - 0.5
                    });
                    let (mut sum, mut n) = ([0.0; 3], 0.0);
                    for a in 0..8usize {
                        for axis in 0..3 {
                            let b = a | 1 << axis;
                            if b == a || (v[a] > 0.0) == (v[b] > 0.0) {
                                continue;
                            }
                            let t = v[a] / (v[a] - v[b]);
                            for (d, s) in sum.iter_mut().enumerate() {
                                *s += if d == axis { t } else { (a >> d & 1) as f64 };
                            }
                            n += 1.0;
                        }
                    }
                    let c = [x, y, z];
                    // (Counted in the padded block; without its rim in the piece.)
                    let at: [f64; 3] = std::array::from_fn(|d| c[d] as f64 + 0.5 + sum[d] / n);
                    let own = [at[0] - shift, at[1] - shift, at[2]];
                    // It faces the way the rock grows less.
                    let less: [f64; 3] = std::array::from_fn(|axis| {
                        (0..8usize)
                            .map(|k| {
                                let i =
                                    block.index([x + (k & 1), y + (k >> 1 & 1), z + (k >> 2 & 1)]);
                                let v = f64::from(soft[i]);
                                if k >> axis & 1 == 0 { v } else { -v }
                            })
                            .sum()
                    });
                    let [a, o, u] = wall.ways;
                    let normal = (a * less[0] + o * less[1] + u * less[2]).normalize_or(u);
                    let mut pos = wall.at(own);
                    let height = pos.length() - self.radius;
                    if height < 0.0 && tile.is_none() {
                        pos *= self.radius / pos.length();
                    }
                    let climate = *makings
                        .entry((x / lump, y / lump))
                        .or_insert_with(|| self.makeup(crate::cube::unit(pos), 2.0 * wall.cell));
                    number[block.index([x, y, z])] = points.len() as u32;
                    points.push(SurfacePoint {
                        offset: (pos - center).as_vec3().to_array(),
                        normal: normal.as_vec3().to_array(),
                        height: height as f32,
                        parent_offset: [sees(at, less) as f32, 1.0, 0.0],
                        parent_normal: normal.as_vec3().to_array(),
                        parent_height: 0.0,
                        climate,
                        river: [crate::patch::DRY, 0.0, 0.0, 0.0],
                        mud: 0.0,
                        blown: 0.0,
                        burnt: 0.0,
                    });
                }
            }
        }
        let mut triangles = Vec::new();
        let mut square = |four: [u32; 4], turned: bool| {
            if four.contains(&u32::MAX) || four.iter().any(|i| *i > u32::from(u16::MAX)) {
                return;
            }
            let [a, b, c, d] = if turned {
                [four[3], four[2], four[1], four[0]]
            } else {
                four
            };
            // Cut the way it bends least, as the ground's own squares are.
            let n = |i: u32| Vec3::from(points[i as usize].normal);
            let list = if n(a).distance(n(c)) > n(b).distance(n(d)) {
                [a, b, d, b, c, d]
            } else {
                [a, b, c, a, c, d]
            };
            triangles.extend(list.map(|i| i as u16));
        };
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    // Of two tiles that meet, one has the squares between.
                    if tile.is_some() && (z == 0 || tile != Some(0) && (x == 0 || y == 0)) {
                        continue;
                    }
                    let here = full(x, y, z) > 0.5;
                    let at = |x: usize, y: usize, z: usize| number[block.index([x, y, z])];
                    if y > 0 && z > 0 && here != (full(x + 1, y, z) > 0.5) {
                        square(
                            [
                                at(x, y - 1, z - 1),
                                at(x, y, z - 1),
                                at(x, y, z),
                                at(x, y - 1, z),
                            ],
                            !here,
                        );
                    }
                    if x > 0 && z > 0 && here != (full(x, y + 1, z) > 0.5) {
                        square(
                            [
                                at(x - 1, y, z - 1),
                                at(x - 1, y, z),
                                at(x, y, z),
                                at(x, y, z - 1),
                            ],
                            !here,
                        );
                    }
                    if x > 0 && y > 0 && here != (full(x, y, z + 1) > 0.5) {
                        square(
                            [
                                at(x - 1, y - 1, z),
                                at(x, y - 1, z),
                                at(x, y, z),
                                at(x - 1, y, z),
                            ],
                            !here,
                        );
                    }
                }
            }
        }
        (center, points, triangles)
    }
}

impl Hewn {
    pub fn block(&self) -> &Block {
        &self.block
    }

    fn full(&self, cells: [f64; 3]) -> f64 {
        self.block.full(cells)
    }

    /// Metres from a place to its rock, below nought within it, as far as a
    /// cell tells; nothing where it does not stand in the ground's place.
    pub fn free(&self, pos: DVec3) -> Option<f64> {
        let c = self.wall.cells(pos);
        if !self.wall.holds(pos) || c[2] > self.wall.size[2] as f64 {
            return None;
        }
        if c[2] < LOWEST {
            return Some(-self.wall.cell);
        }
        Some((0.5 - self.full(c)) * 2.0 * self.wall.cell)
    }

    /// The floor under someone whose feet are at a place, given from the
    /// planet's centre: how many metres above the feet it lies (below them,
    /// less than nothing). They step up by no more than `step` metres and
    /// are `tall` metres high; if there is only rock at that height, or the
    /// roof hangs too low for them, a wall is in the way: `None`.
    pub fn floor(&self, feet: DVec3, step: f64, tall: f64) -> Option<f64> {
        let [x, y, z] = self.wall.cells(feet);
        let cell = self.wall.cell;
        // Straight up and down, rock grows more or less in straight lines
        // between the middles of cells. So whoever looks at those, and
        // nowhere else, misses nothing, however thin.
        let mut at = z + step / cell;
        let mut above = self.full([x, y, at]);
        if above > 0.5 {
            return None;
        }
        let floor = loop {
            let next = (at - 0.5).ceil() - 0.5;
            let below = self.full([x, y, next]);
            if below > 0.5 || next < 0.0 {
                let part = ((0.5 - above) / (below - above).max(1.0e-9)).clamp(0.0, 1.0);
                break at - (at - next) * part;
            }
            (at, above) = (next, below);
        };
        let top = floor + tall / cell;
        let mut next = (floor - 0.5).floor() + 1.5;
        while next < top {
            // (The cell that the floor itself lies in may be rock.)
            if next > floor + 0.25 && self.full([x, y, next]) > 0.5 {
                return None;
            }
            next += 1.0;
        }
        (tall <= 0.0 || self.full([x, y, top]) <= 0.5).then_some((floor - z) * cell)
    }

    /// If one stands on rock with nothing under it: how far it juts and how
    /// thick it is, in metres, and how hard it is.
    pub fn lip(&self, feet: DVec3) -> Option<(f64, f64, f64)> {
        let [x, y, z] = self.wall.cells(feet);
        let mut top = z;
        while top > 1.0 && self.full([x, y, top]) <= 0.5 {
            top -= 0.25;
        }
        let mut under = top;
        while under > 1.0 && self.full([x, y, under]) > 0.5 {
            under -= 0.25;
        }
        if under <= 1.0 {
            return None;
        }
        let far = (1..=24).find(|d| {
            (0..8).any(|k| {
                let turn = f64::from(k) * std::f64::consts::FRAC_PI_4;
                let d = f64::from(*d);
                let (a, b) = (x + d * libm::cos(turn), y + d * libm::sin(turn));
                self.full([a, b, under + 0.5]) > 0.5 && self.full([a, b, under - 1.0]) > 0.5
            })
        })?;
        let cell = self.wall.cell;
        let hard = self
            .block
            .hardness([x, y, 0.5 * (top + under)].map(|v| v.max(0.0) as usize));
        Some((f64::from(far) * cell, (top - under) * cell, hard))
    }

    /// How large the holes are that one sees through along the cliff, in
    /// square metres.
    pub fn holes(&self) -> f64 {
        holes(&self.block)
    }

    /// The share of its rock that lies over air: overhangs, roofs, lintels.
    pub fn over_air(&self) -> f64 {
        let [nx, ny, nz] = self.block.size;
        let (mut over, mut all) = (0, 0);
        for k in 0..nx * ny {
            let mut open = false;
            for z in 0..nz {
                let solid = self.block.left[z * nx * ny + k] > 0.5;
                open |= !solid;
                all += i32::from(solid);
                over += i32::from(solid && open);
            }
        }
        f64::from(over) / f64::from(all.max(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gravity::EARTH;

    /// Real pieces of the default world. Each is found again the same, its
    /// skin meets the ground at its sides, no triangle lies the wrong way
    /// round, and one can stand on its floor and under its roofs. Some have
    /// holes, though nothing asks for one but the wear.
    #[test]
    fn pieces_join_the_ground_and_can_be_stood_in() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, EARTH);
        // An arch in dry country, a sea cliff with caves, and one more.
        let places = [(4, 977, 2515), (4, 7335, 3590), (4, 6131, 12)];
        let (mut roofs, mut missed) = (0, 0);
        for (face, x, y) in places {
            let id = PatchId {
                face: crate::cube::Face::ALL[face],
                level: LEVEL,
                x,
                y,
            };
            let wall = planet.wall_in(id).expect("a cliff");
            assert_eq!(planet.find_wall(id).as_ref(), Some(&*wall));
            let wind = wall.ways[1] * -8.0;
            let made = planet.hew(&wall, wind);
            assert!(
                made.points.len() < usize::from(u16::MAX),
                "{}",
                made.points.len()
            );
            // At its sides it is the ground.
            let (mut n, mut off) = (0, 0.0f64);
            for p in &made.points {
                let at = made.center + Vec3::from(p.offset).as_dvec3();
                let [a, b, _] = wall.cells(at);
                let edge = a
                    .min(wall.size[0] as f64 - a)
                    .min(b)
                    .min(wall.size[1] as f64 - b);
                let steep = Vec3::from(p.normal).as_dvec3().dot(wall.ways[2]) < 0.8;
                if (0.8..2.5).contains(&edge) && !steep && p.height > 1.0 {
                    let ground = planet.height(at.normalize(), wall.cell).value;
                    off = off.max((ground - f64::from(p.height)).abs());
                    n += 1;
                }
            }
            assert!(n > 50 && off < 1.5 * wall.cell, "{n}: {off} m");
            // Its triangles face as their points do.
            let at = |i: u16| &made.points[usize::from(i)];
            let mut wrong = 0;
            for t in made.triangles.chunks(3) {
                // (What lies under the sea is drawn as the sea's face, flat.)
                if t.iter().all(|i| at(*i).height < 0.0) {
                    continue;
                }
                let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])].map(|p| Vec3::from(p.offset));
                let normal = Vec3::from(at(t[0]).normal) + Vec3::from(at(t[1]).normal);
                wrong += i32::from((b - a).cross(c - a).normalize_or_zero().dot(normal) < -0.5);
            }
            assert!(wrong * 100 < made.triangles.len() as i32 / 3, "{wrong}");
            // Under every roof there is a floor, below the roof.
            for k in 0..40 * 30 {
                let c = [28.0 + (k % 40) as f64, 14.0 + (k / 40) as f64];
                let top = wall.at([c[0], c[1], wall.size[2] as f64 - 1.0]);
                let Some(first) = made.floor(top, 0.0, 0.0) else {
                    continue;
                };
                let stand = top + wall.ways[2] * first;
                let again = made.floor(stand, 0.3, 0.0);
                missed += i32::from(!again.is_some_and(|f| f.abs() < 0.3));
                roofs += i32::from(made.lip(stand).is_some());
            }
        }
        assert!(roofs > 20 && missed == 0, "{roofs} {missed}");
    }
}
