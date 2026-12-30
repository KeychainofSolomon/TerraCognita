//! Lakes: where a river comes to a hollow it fills it, until the water finds
//! its way out over the lowest place in the rim.
//!
//! Which hollows those are the rivers tell: where their water would stand
//! over the ground. From the deepest place there the water rises over a fine
//! grid of cells, always into the lowest dry one next to it. It stops at the
//! height at which the river leaves, or lower, if on the way it finds a pass
//! from which it runs down into other country: then that is the outlet.

use super::{Rivers, cell_of, on_all_cores};
use crate::cube::{Edge, Face, PatchId};
use glam::DVec3;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::sync::Mutex;

/// The level of the cube on whose cells lakes are laid out: on a planet as
/// large as Earth, 1.2 km across.
pub(super) const FINE: u8 = 13;
/// The most cells that one lake may take: some 15,000 square kilometres.
const MOST: usize = 10_000;
/// Metres of depth up to which a hollow has long been filled with the silt
/// that its river brought: that is a wet plain now, and no lake.
const SILTED: f64 = 28.0;

/// A lake.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lake {
    /// Metres over the sea at which its water stands.
    pub level: f64,
    /// Metres from there to the deepest ground that was found.
    pub deep: f64,
    /// Square kilometres.
    pub area: f64,
    /// Its deepest place.
    pub at: DVec3,
}

/// The lake that a cell holds, or beside which it lies.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shore {
    pub lake: u32,
    /// Whether the cell's middle is under water.
    pub wet: bool,
}

fn id_of(cell: u32) -> PatchId {
    let side = 1usize << FINE;
    let cell = cell as usize;
    PatchId {
        face: Face::ALL[cell / (side * side)],
        level: FINE,
        x: (cell % side) as u32,
        y: (cell / side % side) as u32,
    }
}

/// Water that has risen in a hollow: the cells it took in their order, with
/// the ground of each, and how high it can stand before it runs out.
#[derive(Clone, Default)]
struct Risen {
    cells: Vec<(u32, f64)>,
    holds: f64,
}

/// Lets water rise from a cell to a level at the most.
fn rise(
    from: u32,
    to: f64,
    height: &impl Fn(u32) -> f64,
    outside: &impl Fn(u32, f64) -> bool,
) -> Risen {
    // In millimetres, so that the order is the same everywhere.
    let mm = |h: f64| (h * 1000.0).round() as i64;
    let mut seen = HashSet::from([from]);
    let mut edge = BinaryHeap::from([Reverse((mm(height(from)), from))]);
    let mut risen = Risen {
        cells: Vec::new(),
        holds: to,
    };
    let mut stands = f64::MIN;
    while let Some(Reverse((low, cell))) = edge.pop() {
        let low = low as f64 / 1000.0;
        if low >= to {
            return risen;
        }
        stands = stands.max(low);
        // It ran down to another river, or to the sea: so it went over a
        // pass, at the height it had reached.
        if low < 0.0 || outside(cell, stands) || risen.cells.len() >= MOST {
            risen.holds = stands;
            return risen;
        }
        risen.cells.push((cell, low));
        for next in Edge::ALL.map(|e| cell_of(id_of(cell).neighbour(e))) {
            if seen.insert(next) {
                edge.push(Reverse((mm(height(next)), next)));
            }
        }
    }
    risen
}

impl Rivers {
    /// Finds the hollows that the rivers cross and fills them; the rivers'
    /// levels are set to the lakes' that they run through.
    pub(super) fn fill_hollows(&mut self, lies: &[f64], ground: &(impl Fn(DVec3) -> f64 + Sync)) {
        let order = self.downstream();
        let many = self.knots.len();
        let stands = |k: u32| {
            let knot = &self.knots[k as usize];
            knot.down != k && knot.level > 1.0 && knot.level > lies[k as usize] + 2.0
        };
        // The knots of one hollow, by the last of them on the way down.
        let mut last = vec![u32::MAX; many];
        let mut groups: HashMap<u32, Vec<u32>> = HashMap::new();
        for &k in order.iter().rev() {
            if stands(k) {
                let down = self.knots[k as usize].down;
                let of = match last[down as usize] {
                    u32::MAX => k,
                    of => of,
                };
                last[k as usize] = of;
                groups.entry(of).or_default().push(k);
            }
        }
        let deep = |end: u32, of: &[u32]| {
            let low = of
                .iter()
                .map(|k| lies[*k as usize])
                .fold(f64::MAX, f64::min);
            self.knots[end as usize].level - low
        };
        let mut hollows: Vec<(u32, Vec<u32>)> = groups
            .into_iter()
            .filter(|(end, of)| deep(*end, of) > SILTED)
            .collect();
        // From the highest down.
        hollows.sort_by(|a, b| {
            let of = |k: u32| self.knots[k as usize].level;
            of(b.0).total_cmp(&of(a.0)).then(a.0.cmp(&b.0))
        });
        // Where other rivers run, and how high the lowest of them stands.
        let cell_at = |d: DVec3| cell_of(PatchId::containing(d.normalize(), FINE));
        let mut runs: HashMap<u32, (f64, u32)> = HashMap::with_capacity(many);
        for (k, knot) in self.knots.iter().enumerate() {
            let own = (knot.level, last[k]);
            let e = runs.entry(cell_at(knot.at)).or_insert(own);
            if own.0 < e.0 {
                *e = own;
            }
        }
        let clock = std::time::Instant::now();
        // Hollows lie beside each other: what one asked the next asks again.
        const PARTS: usize = 64;
        let known: Vec<Mutex<HashMap<u32, f64>>> = (0..PARTS).map(|_| Mutex::default()).collect();
        let height = |cell: u32| {
            let part = &known[(cell / 97) as usize % PARTS];
            if let Some(h) = part.lock().expect("no panic with it").get(&cell) {
                return *h;
            }
            let h = ground(id_of(cell).direction(1, 1, 2));
            part.lock().expect("no panic with it").insert(cell, h);
            h
        };
        let filled = on_all_cores(&hollows, |(end, knots)| {
            let to = self.knots[*end as usize].level;
            let outside = |cell: u32, stands: f64| {
                runs.get(&cell)
                    .is_some_and(|r| r.1 != *end && r.0 < stands - 3.0)
            };
            let mut all: Vec<Risen> = Vec::new();
            let mut under: HashSet<u32> = HashSet::new();
            let mut from: Vec<u32> = knots.clone();
            from.sort_by(|a, b| {
                lies[*a as usize]
                    .total_cmp(&lies[*b as usize])
                    .then(a.cmp(b))
            });
            // One hollow may hold several pools beside each other.
            for k in from {
                let cell = cell_at(self.knots[k as usize].at);
                if under.contains(&cell)
                    || all.len() >= 6
                    || lies[k as usize] > to - SILTED
                    || lies[k as usize] < 1.0
                {
                    continue;
                }
                let risen = rise(cell, to, &height, &outside);
                under.extend(risen.cells.iter().map(|c| c.0));
                all.push(risen);
            }
            all
        });

        if cfg!(test) {
            let cells: usize = filled.iter().flatten().map(|p| p.cells.len()).sum();
            println!(
                "  {} asked, {} hollows, {cells} cells, {:.1} s",
                known.iter().map(|k| k.lock().unwrap().len()).sum::<usize>(),
                hollows.len(),
                clock.elapsed().as_secs_f64()
            );
        }
        // Pools of two hollows that share ground are one water. And a lake
        // that runs out lower than was thought pulls the river below it down
        // as well, and so the next lake. Over and over until all agree.
        let mut held: HashMap<u32, Vec<(u32, f64)>> = HashMap::new();
        for (h, pools) in filled.iter().enumerate() {
            for (cell, low) in pools.iter().flat_map(|p| &p.cells) {
                held.entry(*cell).or_default().push((h as u32, *low));
            }
        }
        let mut shared: Vec<(u32, u32, f64)> = Vec::new();
        let mut lowest: HashMap<(u32, u32), f64> = HashMap::new();
        for of in held.values().filter(|of| of.len() > 1) {
            for (i, a) in of.iter().enumerate() {
                for b in &of[i + 1..] {
                    if a.0 != b.0 {
                        let low = lowest
                            .entry((a.0.min(b.0), a.0.max(b.0)))
                            .or_insert(f64::MAX);
                        *low = low.min(a.1);
                    }
                }
            }
        }
        shared.extend(lowest.into_iter().map(|((a, b), low)| (a, b, low)));
        shared.sort_by_key(|s| (s.0, s.1));
        let mut levels: Vec<f64> = hollows
            .iter()
            .zip(&filled)
            .map(|((end, _), pools)| {
                let own = self.knots[*end as usize];
                pools
                    .iter()
                    .fold(own.level, |l, p| l.min(p.holds - 0.5))
                    .max(own.least)
            })
            .collect();
        for _ in 0..60 {
            let mut changed = false;
            for &(a, b, low) in shared.iter().chain(shared.iter().rev()) {
                let (a, b) = (a as usize, b as usize);
                let one = levels[a].min(levels[b]);
                if one > low && levels[a] != levels[b] {
                    let least = |h: usize| self.knots[hollows[h].0 as usize].least;
                    levels[a] = one.max(least(a));
                    levels[b] = one.max(least(b));
                    changed = true;
                }
            }
            for (h, (end, knots)) in hollows.iter().enumerate() {
                let level = levels[h].min(self.knots[*end as usize].level);
                changed |= level < levels[h];
                levels[h] = level;
                for &k in knots {
                    self.knots[k as usize].level = level;
                }
                let (mut at, mut high) = (*end, level);
                loop {
                    let knot = self.knots[at as usize];
                    let next = self.knots[knot.down as usize];
                    high -= knot.at.distance(next.at) * self.radius * super::FALLS;
                    if knot.down == at || next.level <= high {
                        break;
                    }
                    self.knots[knot.down as usize].level = high.max(next.least);
                    changed = true;
                    at = knot.down;
                }
            }
            if !changed {
                break;
            }
        }
        for (h, ((_, knots), pools)) in hollows.iter().zip(&filled).enumerate() {
            for &k in knots {
                self.knots[k as usize].lake = lies[k as usize] < levels[h] - 1.0;
            }
            for pool in pools {
                self.keep_lake(levels[h], pool);
            }
        }
        self.run_in(&hollows);
    }

    /// A lake that ended up lower than was thought leaves ground dry that it
    /// was to cover. The river that runs over it down to the lake falls again,
    /// as rivers do, instead of standing level with the lake. (Between two
    /// pools of one lake it stays level: that is a strait.)
    fn run_in(&mut self, hollows: &[(u32, Vec<u32>)]) {
        let fall = |knots: &[super::Knot], k: u32| {
            let knot = &knots[k as usize];
            knot.at.distance(knots[knot.down as usize].at) * self.radius * super::FALLS
        };
        // Those with no water of the lake above them. (The knots of a hollow
        // are told from its end up.)
        let mut below = vec![false; self.knots.len()];
        let mut runs = vec![false; self.knots.len()];
        for (_, knots) in hollows {
            for &k in knots.iter().rev() {
                let knot = self.knots[k as usize];
                let wet = knot.lake || below[k as usize];
                runs[k as usize] = !wet;
                below[knot.down as usize] |= wet;
            }
        }
        // No higher than what runs into them from without allows.
        let mut most = vec![f64::MAX; self.knots.len()];
        for k in 0..self.knots.len() as u32 {
            let knot = self.knots[k as usize];
            if knot.down != k && !runs[k as usize] {
                let m = &mut most[knot.down as usize];
                *m = m.min(knot.level - fall(&self.knots, k));
            }
        }
        for (_, knots) in hollows {
            for &k in knots.iter().filter(|k| runs[**k as usize]) {
                let own = self.knots[k as usize];
                let high = self.knots[own.down as usize].level + fall(&self.knots, k);
                self.knots[k as usize].level = own.level.max(high.min(most[k as usize]));
            }
        }
        // And where one of them could not be raised, none below it may stand
        // higher than it. (Each has been raised, so none falls below what it was.)
        for k in self.downstream() {
            let knot = self.knots[k as usize];
            if knot.down != k && runs[knot.down as usize] {
                let next = &mut self.knots[knot.down as usize].level;
                *next = next.min(knot.level);
            }
        }
    }

    /// Notes a lake's cells, and those round it.
    fn keep_lake(&mut self, level: f64, pool: &Risen) {
        let Some(&(seed, low)) = pool.cells.first() else {
            return;
        };
        if low > level - 0.5 * SILTED {
            return;
        }
        // Those that still are joined to the deepest under this level.
        let under: HashSet<u32> = pool
            .cells
            .iter()
            .filter(|c| c.1 < level)
            .map(|c| c.0)
            .collect();
        let beside = |cell: u32| Edge::ALL.map(|e| cell_of(id_of(cell).neighbour(e)));
        let mut wet = vec![seed];
        let mut met = HashSet::from([seed]);
        let mut next = 0;
        while next < wet.len() {
            for n in beside(wet[next]) {
                if under.contains(&n) && met.insert(n) {
                    wet.push(n);
                }
            }
            next += 1;
        }
        if wet
            .iter()
            .all(|c| self.shores.get(c).is_some_and(|s| s.wet))
        {
            return;
        }
        let lake = self.lakes.len() as u32;
        let across = std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << FINE);
        self.lakes.push(Lake {
            level,
            deep: level - low,
            area: wet.len() as f64 * across * across / 1.0e6,
            at: id_of(seed).direction(1, 1, 2),
        });
        for &cell in &wet {
            self.shores.insert(cell, Shore { lake, wet: true });
        }
        for &cell in &wet {
            for side in beside(cell) {
                for n in std::iter::once(side).chain(beside(side)) {
                    self.shores.entry(n).or_insert(Shore { lake, wet: false });
                }
            }
        }
    }

    /// The lake that lies there or right beside it, and whether it is there
    /// for certain.
    pub(super) fn lake_at(&self, direction: DVec3) -> Option<(&Lake, bool)> {
        if self.lakes.is_empty() {
            return None;
        }
        self.shores
            .get(&cell_of(PatchId::containing(direction, FINE)))
            .map(|s| (&self.lakes[s.lake as usize], s.wet))
    }

    /// The lakes of this world.
    pub fn lakes(&self) -> &[Lake] {
        &self.lakes
    }
}
