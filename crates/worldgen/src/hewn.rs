//! Rock with an inside, and what wears it.
//!
//! The ground elsewhere is a skin: one height over each spot, and nothing
//! behind it. Here a piece of cliff is a body, of cells about a metre wide,
//! and time works on it. No shape is asked for. Overhangs, hollows, holes
//! and arches are what is left.
//!
//! What wears a face: rain, frost and salt everywhere; water that seeps out
//! low down, above rock that lets none through; the sea along its line; sand
//! that the wind carries, within a metre or two of the floor. Soft beds go
//! first and cracks before all.
//!
//! What resists: hard rock, and **rock that is pressed**. Grains under load
//! lock together, and what bears nothing crumbles off (Bruthans and others,
//! 2014, `docs/research/stone-that-curls.md`). So the weight is followed
//! from every cell down to the ground, round every hollow; where it runs,
//! the rock stays, and that is the curve of an arch.
//!
//! What no longer holds falls (`steady.rs`). All by the world's own pull.

use crate::gravity::Pull;
use crate::steady;

/// Pascals of load at which wear is halved.
const LOCKS: f64 = 1.5e5;
/// Load never slows it to less than this share.
const AT_LEAST: f64 = 0.12;

/// What works on a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Works {
    pub pull: Pull,
    /// From 0, desert, to 1.
    pub rain: f64,
    /// How hard frost works at its cracks, from 0 to 1 (`frost::splits`).
    pub frost: f64,
    /// The wind that blows most, in m/s, along the block's first two ways.
    pub wind: [f64; 2],
    /// Metres above the block's floor at which the sea stands, if it does.
    pub sea: Option<f64>,
    /// It lies loose in the open: nothing goes on beyond its sides.
    pub loose: bool,
    /// How much running water rolls it about, from 0 to 1: that knocks off
    /// every corner alike, and heeds no crack and no bed.
    pub rolled: f64,
}

/// A block of rock: its cells along the cliff, out of it, and up.
#[derive(Clone, Debug)]
pub struct Block {
    pub size: [usize; 3],
    /// Metres that a cell is wide.
    pub cell: f64,
    /// How hard each is, from 0 to 1.
    hard: Vec<f32>,
    /// How much of each is left, from 0, air, to 1.
    pub left: Vec<f32>,
    /// How much faster than its hardness says each wears: cracks.
    weak: Vec<f32>,
    /// Pascals that each bears.
    pub load: Vec<f32>,
    /// How far each is from the ground, along rock, in half cells.
    way: Vec<u16>,
}

/// The rock at a point: how much of the cell it fills, how hard it is, and
/// how many times faster it wears for lying on a crack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stuff {
    pub fills: f64,
    pub hard: f64,
    pub weak: f64,
}

const FAR: u16 = u16::MAX;

impl Block {
    /// Fills a block: `stuff` tells what is at a point, in metres along, out
    /// and up from its lowest corner.
    pub fn new(size: [usize; 3], cell: f64, stuff: impl Fn([f64; 3]) -> Stuff) -> Self {
        let count = size[0] * size[1] * size[2];
        let mut block = Self {
            size,
            cell,
            hard: Vec::with_capacity(count),
            left: Vec::with_capacity(count),
            weak: Vec::with_capacity(count),
            load: vec![0.0; count],
            way: vec![FAR; count],
        };
        for z in 0..size[2] {
            for y in 0..size[1] {
                for x in 0..size[0] {
                    let at = [x, y, z].map(|i| (i as f64 + 0.5) * cell);
                    let s = stuff(at);
                    block.left.push(s.fills.clamp(0.0, 1.0) as f32);
                    block.hard.push(s.hard as f32);
                    block.weak.push(s.weak as f32);
                }
            }
        }
        block
    }

    /// The same with a row of air around its four sides.
    pub fn padded(&self) -> Self {
        let [nx, ny, nz] = self.size;
        Self::new([nx + 2, ny + 2, nz], 1.0, |at| {
            let [x, y, z] = at.map(|m| m as usize);
            let inside = (1..=nx).contains(&x) && (1..=ny).contains(&y);
            let i = if inside {
                self.index([x - 1, y - 1, z])
            } else {
                0
            };
            Stuff {
                fills: if inside { f64::from(self.left[i]) } else { 0.0 },
                hard: 0.0,
                weak: 0.0,
            }
        })
    }

    pub fn index(&self, [x, y, z]: [usize; 3]) -> usize {
        (z * self.size[1] + y) * self.size[0] + x
    }

    /// How hard the rock of a cell is, from 0 to 1.
    pub fn hardness(&self, at: [usize; 3]) -> f64 {
        let at = std::array::from_fn(|d| at[d].min(self.size[d] - 1));
        f64::from(self.hard[self.index(at)])
    }

    fn solid(&self, i: usize) -> bool {
        self.left[i] > 0.5
    }

    /// Follows the weight. First how far every cell is from the ground, along
    /// rock: straight down is shortest, aside is long, up is longest. Then
    /// from the farthest to the nearest each hands on what it bears, to all
    /// that lie nearer.
    pub fn bear(&mut self, pull: Pull) {
        let [nx, ny, nz] = self.size;
        let layer = nx * ny;
        self.way.fill(FAR);
        for i in 0..layer {
            if self.solid(i) {
                self.way[i] = 0;
            }
        }
        for z in 1..nz {
            for y in 0..ny {
                for x in 0..nx {
                    let i = self.index([x, y, z]);
                    if !self.solid(i) {
                        continue;
                    }
                    let mut best = FAR;
                    for (dx, dy) in AROUND {
                        if let Some([a, b]) = self.beside(x, y, dx, dy) {
                            let w = self.way[self.index([a, b, z - 1])];
                            let cost = 2 + 2 * (dx.abs() + dy.abs()) as u16;
                            best = best.min(w.saturating_add(cost));
                        }
                    }
                    self.way[i] = best;
                }
            }
            // Aside, both ways, twice: hollows are not wide.
            for _ in 0..2 {
                for forth in [true, false] {
                    for k in 0..layer {
                        let k = if forth { k } else { layer - 1 - k };
                        let i = z * layer + k;
                        if !self.solid(i) {
                            continue;
                        }
                        let (x, y) = (k % nx, k / nx);
                        for (dx, dy) in SIDES {
                            if let Some([a, b]) = self.beside(x, y, dx, dy) {
                                let w = self.way[self.index([a, b, z])];
                                self.way[i] = self.way[i].min(w.saturating_add(6));
                            }
                        }
                    }
                }
            }
        }
        // What hangs, hangs from above.
        for i in (0..layer * (nz - 1)).rev() {
            if self.solid(i) {
                self.way[i] = self.way[i].min(self.way[i + layer].saturating_add(10));
            }
        }
        let mut order: Vec<u32> = (0..self.way.len() as u32)
            .filter(|&i| self.way[i as usize] != FAR)
            .collect();
        order.sort_unstable_by_key(|&i| std::cmp::Reverse(self.way[i as usize]));
        let own = (steady::STONE * pull.get() * self.cell) as f32;
        self.load.fill(0.0);
        for i in order {
            let i = i as usize;
            let bears = self.load[i] + own * self.left[i];
            self.load[i] = bears;
            let (x, y, z) = (i % nx, i / nx % ny, i / layer);
            let here = self.way[i];
            if here == 0 {
                continue;
            }
            let (mut to, mut n, mut sum) = ([(0usize, 0f32); 14], 0, 0f32);
            let mut try_one = |j: usize, cost: f32, way: &[u16]| {
                if way[j] < here {
                    let share = f32::from(here - way[j]).min(cost) / (cost * cost);
                    to[n] = (j, share);
                    n += 1;
                    sum += share;
                }
            };
            for (dx, dy) in AROUND {
                if let Some([a, b]) = self.beside(x, y, dx, dy) {
                    if z > 0 {
                        let cost = 2.0 + 2.0 * (dx.abs() + dy.abs()) as f32;
                        try_one(self.index([a, b, z - 1]), cost, &self.way);
                    }
                    if dx.abs() + dy.abs() == 1 {
                        try_one(self.index([a, b, z]), 6.0, &self.way);
                    }
                }
            }
            if z + 1 < nz {
                try_one(i + layer, 10.0, &self.way);
            }
            for &(j, share) in &to[..n] {
                self.load[j] += bears * share / sum;
            }
        }
    }

    fn beside(&self, x: usize, y: usize, dx: i32, dy: i32) -> Option<[usize; 2]> {
        let (a, b) = (x as i32 + dx, y as i32 + dy);
        (a >= 0 && b >= 0 && a < self.size[0] as i32 && b < self.size[1] as i32)
            .then_some([a as usize, b as usize])
    }

    /// One step of time: every face loses what works on it takes, by what it
    /// is and what it bears. Then what cannot hold falls.
    pub fn wear(&mut self, works: &Works, step: f64) {
        if self.way[0] == FAR {
            self.bear(works.pull);
        }
        let [nx, ny, nz] = self.size;
        let layer = nx * ny;
        let mut lost: Vec<(usize, f32)> = Vec::new();
        // Metres to the floor below, and whether the sky is seen, are asked
        // column by column.
        for y in 0..ny {
            for x in 0..nx {
                // Near the block's own sides nothing changes, for there it
                // joins the ground; and from there inwards the change grows
                // slowly, or the block would show as a box cut into the hill.
                let ease = |cells: usize, over: f64| {
                    let t = ((cells as f64 - 5.0) / over).clamp(0.0, 1.0);
                    t * t * (3.0 - 2.0 * t)
                };
                let free = if works.loose {
                    f64::from(u8::from(x > 0 && y > 0 && x + 1 < nx && y + 1 < ny))
                } else {
                    ease(x.min(nx - 1 - x), 20.0) * ease(y.min(ny - 1 - y), 8.0)
                };
                if free <= 0.0 {
                    continue;
                }
                let mut top = nz;
                while top > 0 && !self.solid((top - 1) * layer + y * nx + x) {
                    top -= 1;
                }
                for z in if works.loose { 1 } else { 3 }..top {
                    let i = z * layer + y * nx + x;
                    if self.left[i] <= 0.0 {
                        continue;
                    }
                    // How open it lies, and to where.
                    let (mut open, mut faces, mut to) = (0.0, 0, [0.0; 2]);
                    for (dx, dy) in AROUND {
                        let Some([a, b]) = self.beside(x, y, dx, dy) else {
                            continue;
                        };
                        for up in 0..3 {
                            if z + up > nz {
                                continue;
                            }
                            // Over the block's top the hill goes on, if it is rock
                            // up to there.
                            let over = (z + up - 1).min(nz - 1);
                            let air = !self.solid(over * layer + b * nx + a);
                            if air {
                                open += 1.0;
                                faces +=
                                    i32::from(dx.abs() + dy.abs() + (up as i32 - 1).abs() == 1);
                                to[0] += f64::from(dx);
                                to[1] += f64::from(dy);
                            }
                        }
                    }
                    if faces == 0 {
                        continue;
                    }
                    // A face in a flat wall sees nine of its neighbours open.
                    let open = (open / 9.0f64).min(2.0);
                    let height = z as f64 * self.cell;
                    // Rain, where it reaches; salt everywhere; and frost, by
                    // way of the cracks.
                    let gapes = f64::from(self.weak[i]);
                    let mut takes = 0.03
                        + 0.16 * works.frost * gapes * gapes
                        + if z + 1 == top {
                            crate::erosion::rain_on_rock(works.rain)
                        } else {
                            0.0
                        };
                    // Water that has sunk in comes out above rock that lets
                    // none through, and brings salt and frost to that line.
                    let tight = (1..=3).any(|d| z > d && self.hard[i - d * layer] < 0.3)
                        && self.hard[i] >= 0.3;
                    if tight {
                        // It comes by way of the cracks.
                        let crack = f64::from(self.weak[i]);
                        takes += crate::erosion::seeps(works.rain) * crack * crack;
                    }
                    if let Some(sea) = works.sea {
                        // Waves drive water and air into cracks, and work
                        // there many times as fast as on a whole face.
                        let off = (height - sea) / 2.2;
                        let crack = f64::from(self.weak[i]);
                        takes += 0.6 * crack * crack * crack * libm::exp(-off * off);
                    }
                    // Sand on the wind: low down, on faces turned to it, in
                    // dry country.
                    let mut floor = 0;
                    'down: for d in 1..=3usize.min(z) {
                        for (dx, dy) in SIDES {
                            if let Some([a, b]) = self.beside(x, y, dx, dy)
                                && !self.solid((z - d + 1) * layer + b * nx + a)
                                && self.solid((z - d) * layer + b * nx + a)
                            {
                                floor = d;
                                break 'down;
                            }
                        }
                    }
                    let speed = works.wind[0].hypot(works.wind[1]);
                    if floor > 0 && works.sea.is_none_or(|s| height > s) {
                        let length = to[0].hypot(to[1]).max(1.0e-6);
                        let meets = -(to[0] * works.wind[0] + to[1] * works.wind[1])
                            / (length * speed.max(1.0e-6));
                        let dry = crate::erosion::sand_flies(works.rain);
                        takes += 0.5 * dry * (speed / 8.0).powi(2) * (0.4 + 0.6 * meets).max(0.0)
                            / floor as f64;
                    }
                    let hard = f64::from(self.hard[i]);
                    let soft = libm::exp(-4.0 * (hard - 0.5));
                    // What a cell bears is shared with those beside it: rock
                    // is one body, and has no cells.
                    let (mut bears, mut n) = (0.0, 0.0);
                    for d in [0, 1, nx, layer] {
                        for j in [i.wrapping_sub(d), i + d] {
                            if self.load.get(j).is_some_and(|l| *l > 0.0) {
                                bears += f64::from(self.load[j]);
                                n += 1.0;
                            }
                        }
                    }
                    let locks = bears / f64::max(n, 1.0) / LOCKS;
                    let locks = (1.0 / (1.0 + locks * locks)).max(AT_LEAST);
                    if works.rolled > 0.0 {
                        // Corners stick out furthest, and are hit the most.
                        let knocks = step * 0.10 * works.rolled * (open - 0.9).max(0.0) * free;
                        lost.push((i, knocks as f32));
                    }
                    let goes = step
                        * 0.25
                        * takes
                        * open
                        * soft
                        * (1.0
                            + if works.loose { 1.0 } else { 0.2 }
                                * (f64::from(self.weak[i]) - 1.0))
                        * locks
                        * free;
                    lost.push((i, goes as f32));
                }
            }
        }
        for (i, goes) in lost {
            self.left[i] = (self.left[i] - goes).max(0.0);
        }
        self.fall(works);
    }

    /// How much of a point is rock, from 0 to 1, read between the cells;
    /// above the piece none, below it all.
    pub fn full(&self, cells: [f64; 3]) -> f64 {
        let q = cells.map(|c| c - 0.5);
        let mut sum = 0.0;
        for k in 0..8usize {
            let mut share = 1.0;
            let mut i = [0usize; 3];
            for d in 0..3 {
                let low = q[d].floor();
                let o = (k >> d & 1) as f64;
                let u = q[d] - low;
                share *= if o > 0.0 { u } else { 1.0 - u };
                let at = low + o;
                if d == 2 && at >= self.size[2] as f64 {
                    share = 0.0;
                }
                i[d] = at.clamp(0.0, self.size[d] as f64 - 1.0) as usize;
            }
            if share > 0.0 {
                sum += share * f64::from(self.left[self.index(i)]);
            }
        }
        sum
    }

    /// Takes away what is joined to nothing.
    pub fn settle(&mut self, pull: Pull) {
        self.bear(pull);
        for i in 0..self.left.len() {
            if self.way[i] == FAR {
                self.left[i] = self.left[i].min(0.4);
            }
        }
    }

    /// Lets go what no longer holds: roofs that are too thin for how far they
    /// reach, and what is joined to nothing.
    fn fall(&mut self, works: &Works) -> usize {
        let [nx, ny, nz] = self.size;
        let layer = nx * ny;
        let mut goes = Vec::new();
        const REACH: usize = 24;
        for z in 1..nz {
            for y in 2..ny.saturating_sub(2) {
                for x in 2..nx - 2 {
                    let i = z * layer + y * nx + x;
                    if !self.solid(i) || self.solid(i - layer) {
                        continue;
                    }
                    let mut thick = 1;
                    while z + thick < nz && self.solid(i + thick * layer) {
                        thick += 1;
                    }
                    // How far to what stands on something, each way.
                    let far = |dx: i32, dy: i32| {
                        (1..=REACH).find_map(|d| {
                            let [a, b] = self.beside(x, y, dx * d as i32, dy * d as i32)?;
                            let j = z * layer + b * nx + a;
                            if !self.solid(j) {
                                return Some(REACH + 1);
                            }
                            self.solid(j - layer).then_some(d)
                        })
                    };
                    let [w, e, s, n] = SIDES.map(|(dx, dy)| far(dx, dy).unwrap_or(REACH + 1));
                    let near = w.min(e).min(s).min(n);
                    // Held on both sides it is a beam or an arch, and bears
                    // some six times what a lip does.
                    let held = w.max(e).min(s.max(n)) <= REACH;
                    let lip = steady::Lip {
                        juts: near as f64 * self.cell,
                        thick: thick as f64 * self.cell,
                        hard: f64::from(self.hard[i]),
                        wet: works.rain,
                        bears: 0.0,
                        wind: 0.0,
                    };
                    let holds = steady::lip(&lip, works.pull) * if held { 6.0 } else { 1.0 };
                    if near > REACH || holds < 1.0 {
                        goes.push(i);
                    }
                }
            }
        }
        let mut fell = goes.len();
        for i in goes {
            self.left[i] = 0.0;
        }
        self.bear(works.pull);
        for i in 0..self.left.len() {
            if self.way[i] == FAR && self.solid(i) {
                self.left[i] = 0.0;
                fell += 1;
            }
        }
        fell
    }
}

const SIDES: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const AROUND: [(i32, i32); 9] = [
    (0, 0),
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gravity::EARTH;

    fn works() -> Works {
        Works {
            pull: Pull(EARTH),
            rain: 0.1,
            frost: 0.1,
            wind: [0.0, -6.0],
            sea: None,
            loose: false,
            rolled: 0.0,
        }
    }

    /// A table: a slab on two feet.
    fn table() -> Block {
        Block::new([30, 14, 20], 1.0, |[x, _, z]| Stuff {
            fills: f64::from(!(2.0..=12.0).contains(&z) || !(8.0..22.0).contains(&x)),
            hard: 0.9,
            weak: 1.0,
        })
    }

    /// All weight comes down to the ground, whatever way it goes; and over a
    /// hollow it goes round: the feet bear more than the lintel's middle.
    #[test]
    fn weight_goes_round_a_hollow() {
        let mut b = table();
        b.bear(Pull(EARTH));
        let own = steady::STONE * EARTH * b.cell;
        let all: f64 = b.left.iter().map(|l| f64::from(*l) * own).sum();
        // What the lowest cells bear, and those of the floor under the
        // hollow, is all there is.
        let down: f64 = (0..30 * 14).map(|i| f64::from(b.load[i])).sum();
        assert!((down / all - 1.0).abs() < 1.0e-3, "{down} {all}");
        let at = |x: usize, z: usize| b.load[b.index([x, 7, z])];
        assert!(at(6, 8) > 5.0 * at(15, 12), "{} {}", at(6, 8), at(15, 12));
        // On a light world everything bears less, in the same shape.
        let mut light = table();
        light.bear(Pull(0.5 * EARTH));
        let i = b.index([6, 7, 8]);
        assert!((light.load[i] / b.load[i] - 0.5).abs() < 1.0e-4);
    }

    /// Soft rock goes before hard, what bears nothing before what is
    /// pressed, and nothing grows.
    #[test]
    fn wear_takes_the_soft_and_the_idle_first() {
        let wall = |hard: fn(f64) -> f64| {
            Block::new([40, 40, 30], 1.0, move |[_, y, z]| Stuff {
                fills: f64::from(y < 20.0 || z < 3.0),
                hard: hard(z),
                weak: 1.0,
            })
        };
        let mut b = wall(|z| if (12.0..15.0).contains(&z) { 0.3 } else { 0.7 });
        let before = b.left.clone();
        for _ in 0..60 {
            b.wear(&works(), 6.0);
        }
        assert!(b.left.iter().zip(&before).all(|(a, b)| a <= b));
        let depth = |b: &Block, z: usize| {
            (0..40)
                .filter(|y| b.left[b.index([20, *y, z])] > 0.5)
                .count()
        };
        // The soft bed lies back under the hard one: an overhang.
        assert!(
            depth(&b, 13) < depth(&b, 18),
            "{} {}",
            depth(&b, 13),
            depth(&b, 18)
        );
        // Its sides are as they were, for there it joins the ground.
        assert!((0..40).all(|y| b.left[b.index([1, y, 13])] == before[b.index([1, y, 13])]));
    }

    /// What is joined to nothing falls, and so does a roof that is too thin.
    #[test]
    fn what_cannot_hold_falls() {
        let mut b = Block::new([40, 20, 24], 1.0, |[x, y, z]| {
            let floats = (30.0..34.0).contains(&x) && (8.0..12.0).contains(&y) && z > 15.0;
            let lip = x < 26.0 && (10.0..11.0).contains(&z);
            Stuff {
                fills: f64::from(z < 3.0 || x < 8.0 && z < 11.0 || lip || floats),
                hard: 0.6,
                weak: 1.0,
            }
        });
        for _ in 0..30 {
            b.fall(&works());
        }
        assert_eq!(b.left[b.index([32, 10, 18])], 0.0);
        assert_eq!(
            b.left[b.index([22, 10, 10])],
            0.0,
            "a lip 18 m long, 1 m thick"
        );
        assert_eq!(b.left[b.index([8, 10, 10])], 1.0, "its root");
    }
}
