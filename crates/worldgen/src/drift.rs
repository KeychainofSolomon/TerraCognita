//! How the plates came to lie as they do.
//!
//! The history of the plates is stepped through once, when a world is made,
//! from the time when nearly all land was one continent (255 million years
//! ago on the world's clock, `docs/astronomy.md`) to today. Everything after
//! that is asked of the result by formula.
//!
//! What moves a plate is what is thought to move the Earth's:
//!
//! - **Sea floor that dives pulls** the plate it hangs on, the harder the
//!   older and colder it is. This is most of it.
//! - The plate above such a trench is drawn towards it, more weakly.
//! - Where two plates part, the warm high ridge pushes both away, weaker still.
//! - Two continents that meet hold each other up.
//! - The rock below holds everything back, and continents, which reach
//!   deeper, more than sea floor.
//!
//! From that follows what the map shows: great fast plates of sea floor,
//! slow continents, one ocean left over from the time of the one continent,
//! seas with matching shores on either side, ranges along the shores that
//! lead, and in the middle of land where two halves were joined.
//!
//! Each plate keeps its rock in a frame that turns with it, so that nothing
//! is blurred by moving. In each step every place asks which plates lie
//! there: none, and new floor is made; two, and one of them must go.
//!
//! Research: `docs/research/how-plates-move.md`.

pub(crate) mod grain;
pub mod grid;

use crate::noise;
use crate::seed::mix;
use glam::{DMat3, DVec3};
use grid::{COUNT, Grid, cell_of};
use std::collections::BTreeMap;

/// Million years ago that the one continent began to break.
pub const BEGAN: f64 = 256.0;
/// Million years in a step.
const STEP: f64 = 2.0;
/// Kilometres of the Earth's radius, by which the cells were judged.
const KM: f64 = 6371.0;
/// Radians in a million years: the usual speed of plates, about 4.5 cm a
/// year, and the greatest, about 11.
const USUAL: f64 = 0.0098;
const FASTEST: f64 = 0.0180;
/// Never more plates than this at a time.
pub const MOST: usize = 24;
/// Kilometres that a continent stretches before sea floor shows.
pub const STRETCH: f64 = 150.0;
/// The share of the globe under which a plate is too small to keep its own way.
const SLIVER: f64 = 0.006;

const FLOOR: u8 = 1;
const LAND: u8 = 2;

/// What lies at one cell of a plate.
#[derive(Clone, Copy, Default)]
struct Rock {
    /// Nothing, sea floor, or continent.
    kind: u8,
    /// Which of the plate's old frames this rock was made in.
    origin: u8,
    /// When it was made, in million years from today: below zero.
    born: f32,
    /// Metres that mountains stand here.
    up: f32,
    /// When they were last built up.
    built: f32,
    /// How much volcanoes over a trench have piled up here, as metres.
    arc: f32,
    /// When they last did.
    lit: f32,
    /// Which way it was last pushed together, and once before (`grain.rs`).
    pushed: grain::Kept,
    before: grain::Kept,
}

impl Rock {
    /// The same rock in the frame of another plate; `over` is the way from
    /// that one's frame to its own.
    fn turned(&mut self, over: DMat3) {
        for push in [&mut self.pushed, &mut self.before] {
            *push = grain::keep(over.transpose() * grain::of(*push));
        }
    }
}

struct Plate {
    /// Radians in a million years.
    turning: DVec3,
    /// From its own frame to the world's.
    frame: DMat3,
    rock: Vec<Rock>,
    /// From its own frame to the places where its rock lay when all was one
    /// continent. More than one after plates have been welded.
    origins: Vec<DMat3>,
    land: f64,
    all: f64,
    alive: bool,
}

/// A volcano that a hot spot left behind.
#[derive(Clone, Copy, Debug)]
pub struct Left {
    pub at: DVec3,
    /// Million years since it was over the spot.
    pub age: f64,
    /// Which spot.
    pub spot: usize,
    plate: usize,
}

/// Something worth telling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Event {
    Tears,
    SeaTears,
    Meets,
    Welds,
    LeavesPiece,
    GivesUp,
}

/// The world at one time, for the picture book: see `crate::tectonics`.
pub struct Picture {
    /// Million years from today.
    pub when: f64,
    pub plate: Vec<u8>,
    pub land: Vec<bool>,
    pub up: Vec<f32>,
    /// Million years since the rock was made.
    pub age: Vec<f32>,
}

/// How things lie today. All by cell of the grid.
pub struct Today {
    /// Radians a year, for each plate.
    pub turning: Vec<DVec3>,
    /// The middle of each plate.
    pub middle: Vec<DVec3>,
    /// Which plate lies at each cell.
    pub plate: Vec<u8>,
    /// The four plates nearest to each cell, and the radii to the edge of
    /// each: above zero within it.
    pub near: Vec<[(u8, f32); 4]>,
    /// Radii to the edge of continent: above zero on it.
    pub shore: Vec<f32>,
    /// Million years since the sea floor was made (told on past its edge).
    pub age: Vec<f32>,
    /// Metres that old and new mountains stand, and the years in millions
    /// since they were last built.
    pub up: Vec<f32>,
    pub rest: Vec<f32>,
    /// Metres that volcanoes over trenches piled up, and the million years
    /// since they went out.
    pub arc: Vec<f32>,
    pub out: Vec<f32>,
    /// Kilometres across the folds of the last push, and the metres it piled
    /// up; and the same of a push once before, another way (`grain.rs`).
    pub across: Vec<f32>,
    pub folded: Vec<f32>,
    pub once: Vec<f32>,
    pub crossed: Vec<f32>,
    /// From the world's frame to where the rock lay before it all moved.
    pub homes: Vec<DMat3>,
    pub home: Vec<u16>,
    /// Pairs of plates that were one continent not long ago: the million
    /// years since they began to part.
    pub torn: BTreeMap<(u8, u8), f64>,
    pub left: Vec<Left>,
    pub events: Vec<(f64, Event)>,
    pub pictures: Vec<Picture>,
}

/// Radii that `Today::near` and `Today::shore` reach.
pub const REACH: f64 = 0.30;

/// Metres that sea floor of a middling age sinks in so many million years.
pub fn sinks(million_years: f64) -> f64 {
    let depth = |age: f64| 315.0 * age.clamp(0.0, 85.0).sqrt();
    depth(25.0 + million_years.max(0.0)) - depth(25.0)
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        (mix(self.0) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.roll() * n as f64) as usize).min(n - 1)
    }

    fn direction(&mut self) -> DVec3 {
        loop {
            let v = DVec3::new(self.roll(), self.roll(), self.roll()) * 2.0 - 1.0;
            let l = v.length_squared();
            if l > 0.01 && l < 1.0 {
                return crate::cube::unit(v);
            }
        }
    }
}

/// The turn about an axis, by its length in radians.
fn turn(w: DVec3) -> DMat3 {
    let a = w.length();
    if a < 1.0e-15 {
        return DMat3::IDENTITY;
    }
    let k = w / a;
    let (s, c) = (libm::sin(a), libm::cos(a));
    let of = |v: DVec3| v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c));
    DMat3::from_cols(of(DVec3::X), of(DVec3::Y), of(DVec3::Z))
}

struct Pair {
    /// When they began to part, and how fast, as a turning of the first
    /// against the second.
    from: f64,
    push: DVec3,
    /// It gives up in the end.
    fails: bool,
    land: bool,
}

struct Drift<'a> {
    grid: &'static Grid,
    dice: Dice,
    now: f64,
    plates: Vec<Plate>,
    own: Vec<u8>,
    at: Vec<u32>,
    /// How long pairs of continents have pressed on each other.
    pressed: BTreeMap<(u8, u8), f64>,
    rifts: BTreeMap<(u8, u8), Pair>,
    left: Vec<Left>,
    events: Vec<(f64, Event)>,
    /// Which piece of old continent lies at a place of the first map.
    piece: &'a dyn Fn(DVec3) -> usize,
    /// The share of the globe that is continent.
    goal: f64,
    soft: Vec<f32>,
    /// When continents tear: million years from today, below zero.
    tears: Vec<f64>,
    last_split: f64,
    /// How many plates there should be at least.
    count: usize,
}

/// What a world's drift hangs on.
pub struct Start<'a> {
    pub seed: u64,
    /// Share of the globe that is ocean floor.
    pub ocean: f64,
    /// How many plates there should be today, at least.
    pub count: usize,
    pub spots: &'a [DVec3],
    pub piece: &'a dyn Fn(DVec3) -> usize,
    /// Which way the land was pushed before the one continent broke, as long
    /// as the metres that were piled up.
    pub seam: &'a dyn Fn(DVec3) -> DVec3,
    /// Whether to keep pictures of the way.
    pub watch: bool,
}

fn pair(a: usize, b: usize) -> (u8, u8) {
    (a.min(b) as u8, a.max(b) as u8)
}

pub fn run(start: &Start) -> Today {
    let mut world = Drift::begin(start);
    let mut pictures = Vec::new();
    let steps = (BEGAN / STEP) as usize;
    for step in 0..=steps {
        world.now = -BEGAN + step as f64 * STEP;
        if start.watch && step % 8 == 0 {
            pictures.push(world.picture());
        }
        if step < steps {
            world.step(start.spots);
        }
    }
    world.finish(pictures)
}

impl<'a> Drift<'a> {
    fn begin(start: &Start<'a>) -> Self {
        let grid = Grid::get();
        let mut dice = Dice(mix(start.seed ^ 0xd41f));
        let middle = dice.direction();
        let salt = mix(start.seed ^ 0x0ce);
        // The one continent: whatever lies nearest its middle, by a measure
        // that wanders.
        let near = |p: DVec3| {
            1.10 * noise::value(p * 1.7, salt)
                + 0.65 * noise::value(p * 3.7, salt ^ 1)
                + 0.30 * noise::value(p * 8.3, salt ^ 2)
                - 0.75 * p.distance(middle)
        };
        let mut order: Vec<(f64, usize)> = (0..COUNT).map(|c| (near(grid.at[c]), c)).collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        let goal = 1.0 - start.ocean;
        let mut land = vec![false; COUNT];
        let mut share = 0.0;
        for (_, c) in order {
            if share >= goal {
                break;
            }
            share += grid.share[c];
            land[c] = true;
        }
        // What it holds of sea in its midst is filled long since.
        let mut open = vec![false; COUNT];
        let far = (0..COUNT).filter(|c| !land[*c]);
        let far = far.max_by(|a, b| {
            let d = |c: &usize| grid.at[*c].distance(middle);
            d(a).total_cmp(&d(b))
        });
        let mut line: Vec<usize> = far.into_iter().collect();
        while let Some(c) = line.pop() {
            if !std::mem::replace(&mut open[c], true) {
                let beside = grid.beside[c].iter().map(|o| *o as usize);
                line.extend(beside.filter(|o| !land[*o] && !open[*o]));
            }
        }
        for c in 0..COUNT {
            land[c] |= !open[c];
        }
        // The sea round it: plates of old floor, most of them bound for the
        // continent's shores. Some of the floor hangs on the continent.
        let mut seas: Vec<DVec3> = Vec::new();
        for _ in 0..400 {
            let p = dice.direction();
            if seas.len() < 6
                && p.distance(middle) > 1.25
                && seas.iter().all(|s| s.distance(p) > 0.75)
            {
                seas.push(p);
            }
        }
        let shore = grid.from_edge(|c| land[c], REACH);
        let warp = |p: DVec3| {
            let n = |k: u64| noise::value(p * 3.0 + 7.7 * k as f64, salt ^ (9 + k));
            crate::cube::unit(p + DVec3::new(n(0), n(1), n(2)) * 0.25)
        };
        let new = |turning: DVec3| Plate {
            turning,
            frame: DMat3::IDENTITY,
            rock: vec![Rock::default(); COUNT],
            origins: vec![DMat3::IDENTITY],
            land: 0.0,
            all: 0.0,
            alive: true,
        };
        let mut plates = vec![new(DVec3::ZERO)];
        for s in &seas {
            let axis = s.cross(middle).normalize_or_zero();
            plates.push(new(axis * USUAL + dice.direction() * 0.002));
        }
        let mut own = vec![0u8; COUNT];
        for c in 0..COUNT {
            let p = warp(grid.at[c]);
            let hangs = f64::from(shore[c]) > -0.16 && noise::value(p * 1.3, salt ^ 20) > 0.12;
            let mut which = 0;
            if !land[c] && !hangs {
                let mut best = f64::MAX;
                for (i, s) in seas.iter().enumerate() {
                    if s.distance(p) < best {
                        best = s.distance(p);
                        which = i + 1;
                    }
                }
            }
            own[c] = which as u8;
            let age = 30.0 + 150.0 * (0.5 + noise::value(p * 2.1, salt ^ 21)).clamp(0.0, 1.0);
            plates[which].rock[c] = Rock {
                kind: if land[c] { LAND } else { FLOOR },
                born: (-BEGAN - if land[c] { 1500.0 } else { age }) as f32,
                built: -2000.0,
                lit: -2000.0,
                pushed: if land[c] {
                    grain::keep((start.seam)(grid.at[c]))
                } else {
                    Default::default()
                },
                ..Rock::default()
            };
        }
        // When the continents tear: often at first, then now and then, and
        // twice not long ago, so that young rifts and narrow seas are there.
        let mut tears = vec![-BEGAN + 4.0];
        let mut t = -BEGAN + 4.0;
        while t < -70.0 {
            t += if tears.len() < 4 { 12.0 } else { 40.0 } + 22.0 * dice.roll();
            tears.push(t);
        }
        tears.push(-34.0 + 10.0 * dice.roll());
        tears.push(-11.0 + 5.0 * dice.roll());
        Self {
            grid,
            dice,
            now: -BEGAN,
            plates,
            own,
            at: (0..COUNT as u32).collect(),
            pressed: BTreeMap::new(),
            rifts: BTreeMap::new(),
            left: Vec::new(),
            events: Vec::new(),
            piece: start.piece,
            goal,
            soft: vec![0.0; COUNT],
            tears,
            last_split: -BEGAN,
            count: start.count,
        }
        .weighed()
    }

    fn weighed(mut self) -> Self {
        self.weigh();
        self
    }

    fn here(&self, c: usize) -> Rock {
        self.plates[self.own[c] as usize].rock[self.at[c] as usize]
    }

    fn is_land(&self, c: usize) -> bool {
        self.here(c).kind == LAND
    }

    fn live(&self) -> usize {
        self.plates.iter().filter(|p| p.alive).count()
    }

    fn weigh(&mut self) {
        for p in &mut self.plates {
            (p.land, p.all) = (0.0, 0.0);
        }
        for c in 0..COUNT {
            let land = self.is_land(c);
            let p = &mut self.plates[self.own[c] as usize];
            p.all += self.grid.share[c];
            if land {
                p.land += self.grid.share[c];
            }
        }
        for i in 0..self.plates.len() {
            if self.plates[i].alive && self.plates[i].all == 0.0 {
                self.plates[i].alive = false;
                self.forget(i);
            }
        }
    }

    fn forget(&mut self, i: usize) {
        let has = |k: &(u8, u8)| k.0 as usize == i || k.1 as usize == i;
        self.pressed.retain(|k, _| !has(k));
        self.rifts.retain(|k, _| !has(k));
    }

    fn total_land(&self) -> f64 {
        self.plates.iter().filter(|p| p.alive).map(|p| p.land).sum()
    }

    /// Piles rock on a plate at a place.
    fn pile(&mut self, plate: usize, to: DVec3, way: DVec3, [much, most]: [f64; 2], arc: bool) {
        let p = &mut self.plates[plate];
        let rock = &mut p.rock[cell_of(p.frame.transpose() * to)];
        if rock.kind == 0 {
            return;
        }
        let rested = self.now as f32 - rock.built;
        let push = p.frame.transpose() * way * much;
        grain::write(&mut rock.pushed, &mut rock.before, push, rested);
        rock.up += (much * (1.0 - f64::from(rock.up) / most).max(0.0)) as f32;
        rock.built = self.now as f32;
        if arc {
            rock.arc += much as f32;
            rock.lit = self.now as f32;
        }
    }

    fn step(&mut self, spots: &[DVec3]) {
        let grid = self.grid;
        let n = self.plates.len();
        let before = self.own.clone();
        // What lies three cells or more inside a plate cannot meet another
        // in one step.
        let mut inner: Vec<bool> = (0..COUNT)
            .map(|c| {
                grid.beside[c]
                    .iter()
                    .all(|o| before[*o as usize] == before[c])
            })
            .collect();
        // Which plates could have come here since: all that lie within some
        // cells, one bit for each.
        let mut could: Vec<u32> = before.iter().map(|i| 1u32 << i).collect();
        for _ in 0..5 {
            could = (0..COUNT)
                .map(|c| {
                    let beside = grid.beside[c].iter().map(|o| could[*o as usize]);
                    beside.fold(could[c], |a, b| a | b)
                })
                .collect();
        }
        for _ in 0..3 {
            inner = (0..COUNT)
                .map(|c| inner[c] && grid.beside[c].iter().all(|o| inner[*o as usize]))
                .collect();
        }
        let was: Vec<Rock> = (0..COUNT).map(|c| self.here(c)).collect();
        for p in &mut self.plates {
            p.frame = turn(p.turning * STEP) * p.frame;
        }
        for l in &mut self.left {
            l.at = crate::cube::unit(turn(self.plates[l.plate].turning * STEP) * l.at);
        }
        let back: Vec<DMat3> = self.plates.iter().map(|p| p.frame.transpose()).collect();
        let lacks = self.goal - self.total_land();
        let ripe = (lacks * 14.0).clamp(0.0, 0.9);
        let mut meets: BTreeMap<(u8, u8), f64> = BTreeMap::new();
        let mut found = vec![0u32; n];
        for c in 0..COUNT {
            let p = grid.at[c];
            let mine = before[c] as usize;
            if inner[c] {
                let l = cell_of(back[mine] * p);
                if self.plates[mine].rock[l].kind != 0 {
                    self.at[c] = l as u32;
                    continue;
                }
            }
            let mut best: Option<usize> = None;
            let mut losers = [0usize; MOST];
            let mut lost = 0;
            for i in 0..n {
                if could[c] >> i & 1 == 0 || !self.plates[i].alive {
                    continue;
                }
                let l = cell_of(back[i] * p);
                let a = self.plates[i].rock[l];
                if a.kind == 0 {
                    continue;
                }
                found[i] = l as u32;
                let Some(q) = best else {
                    best = Some(i);
                    continue;
                };
                // Continent floats over sea floor; of two sea floors the
                // younger stays up; of two continents the larger.
                let b = self.plates[q].rock[found[q] as usize];
                let wins = if a.kind != b.kind {
                    a.kind > b.kind
                } else if a.kind == LAND {
                    self.plates[i].land > self.plates[q].land
                } else {
                    a.born > b.born + 0.5
                };
                if wins {
                    losers[lost] = q;
                    best = Some(i);
                } else {
                    losers[lost] = i;
                }
                lost += 1;
            }
            let Some(best) = best else {
                self.fill_gap(c, &before, &was, &back);
                continue;
            };
            self.own[c] = best as u8;
            self.at[c] = found[best];
            // Only what has gone well under is used up.
            let deep = grid.beside[c]
                .iter()
                .filter(|o| before[**o as usize] as usize == best)
                .count();
            if deep < 3 {
                continue;
            }
            for &i in &losers[..lost] {
                let l = found[i] as usize;
                let gone = self.plates[i].rock[l];
                self.plates[i].rock[l].kind = 0;
                let w = self.plates[i].turning - self.plates[best].turning;
                let way = w.cross(p).normalize_or_zero();
                if gone.kind == LAND {
                    *meets.entry(pair(i, best)).or_default() += 1.0;
                    for _ in 0..4 {
                        let km = -260.0 + 800.0 * self.dice.roll();
                        let much = 620.0 + 0.12 * f64::from(gone.up);
                        self.pile(
                            best,
                            crate::cube::unit(p + way * (km / KM)),
                            way,
                            [much, 6800.0],
                            false,
                        );
                    }
                    continue;
                }
                let lies = self.plates[best].rock[found[best] as usize].kind;
                let km = 130.0 + 220.0 * self.dice.roll();
                let (much, most) = if lies == LAND {
                    (230.0, 5200.0)
                } else {
                    (330.0, 5600.0)
                };
                self.pile(
                    best,
                    crate::cube::unit(p + way * (km / KM)),
                    way,
                    [much, most],
                    true,
                );
                // Islands that ride on the floor do not go down: they are
                // scraped off and stay as land.
                let scraped = gone.arc > 900.0 && lacks > -0.004 && self.dice.roll() < 0.5;
                if scraped || self.dice.roll() < ripe {
                    let km = 40.0 + 260.0 * self.dice.roll();
                    self.ripen(best, crate::cube::unit(p + way * (km / KM)));
                }
            }
        }
        self.tidy();
        self.straighten();
        if (self.now / STEP) as i64 % 3 == 0 {
            self.gather();
        }
        self.spots(spots);
        // (Slow work: done for two steps at a time.)
        if (self.now / STEP) as i64 % 2 == 0 {
            self.wear();
        }
        self.weigh();
        self.mend_shores();
        self.weigh();
        self.hold(&meets);
        self.steer();
        self.split();
        self.weigh();
        self.absorb();
    }

    /// Nothing lies here: new floor wells up, or a continent stretches.
    fn fill_gap(&mut self, c: usize, before: &[u8], was: &[Rock], back: &[DMat3]) {
        let grid = self.grid;
        let mine = before[c] as usize;
        let beside = grid.beside[c].map(|o| o as usize);
        let others: Vec<usize> = beside
            .iter()
            .map(|o| before[*o] as usize)
            .filter(|i| *i != mine && self.plates[*i].alive)
            .collect();
        let i = if !others.is_empty() && self.dice.roll() < 0.5 {
            others[self.dice.below(others.len())]
        } else {
            mine
        };
        let l = cell_of(back[i] * grid.at[c]);
        let mut rock = Rock {
            kind: FLOOR,
            born: self.now as f32,
            built: -2000.0,
            lit: -2000.0,
            ..Rock::default()
        };
        if others.is_empty() {
            // Only a fault of the grid.
            rock = was[beside[0]];
        } else if let Some(o) = beside
            .iter()
            .find(|o| before[**o] as usize == i && was[**o].kind == LAND)
        {
            // Pulled apart, and not yet torn.
            let torn = others.iter().any(|j| {
                self.rifts.get(&pair(mine, *j)).is_some_and(|r| {
                    let w = self.plates[mine].turning - self.plates[*j].turning;
                    let open = w.cross(grid.at[c]).length() * KM * (self.now - r.from).max(0.0);
                    r.land && open < 0.6 * STRETCH
                })
            });
            if torn && beside.iter().filter(|o| was[**o].kind == LAND).count() >= 2 {
                rock = was[*o];
                rock.up *= 0.6;
            }
        }
        if rock.origin as usize >= self.plates[i].origins.len() {
            rock.origin = 0;
        }
        self.plates[i].rock[l] = rock;
        self.own[c] = i as u8;
        self.at[c] = l as u32;
    }

    /// Lava that has piled up melts again below, and what is light in it
    /// gathers: new continent, beside older continent first.
    fn ripen(&mut self, plate: usize, to: DVec3) {
        let l = cell_of(self.plates[plate].frame.transpose() * to);
        if self.plates[plate].rock[l].kind != FLOOR {
            return;
        }
        let near: Vec<Rock> = self.grid.beside[l]
            .iter()
            .map(|o| self.plates[plate].rock[*o as usize])
            .filter(|r| r.kind == LAND)
            .collect();
        if self.dice.roll() > [0.004, 0.3, 1.0, 1.0, 1.0][near.len()] {
            return;
        }
        let now = self.now as f32;
        let rock = &mut self.plates[plate].rock[l];
        rock.kind = LAND;
        rock.born = now;
        rock.up = rock.up.max(350.0);
        if let Some(r) = near.first() {
            rock.origin = r.origin;
        }
    }

    /// A piece no wider than a cell left among another plate joins it, and a
    /// hole that wide in a continent closes.
    fn tidy(&mut self) {
        let grid = self.grid;
        for _ in 0..2 {
            for c in 0..COUNT {
                let i = self.own[c] as usize;
                let beside = grid.beside[c].map(|o| o as usize);
                let same = beside
                    .iter()
                    .filter(|o| self.own[**o] as usize == i)
                    .count();
                let l = self.at[c] as usize;
                if same == 4 && self.plates[i].rock[l].kind == LAND {
                    continue;
                }
                if same <= 1 {
                    let (mut most, mut like) = (0, None);
                    for o in beside {
                        let j = self.own[o];
                        if j as usize == i {
                            continue;
                        }
                        let many = beside.iter().filter(|m| self.own[**m] == j).count();
                        if many > most {
                            (most, like) = (many, Some(o));
                        }
                    }
                    let Some(like) = like.filter(|_| most >= 2) else {
                        continue;
                    };
                    let j = self.own[like] as usize;
                    let e = cell_of(self.plates[j].frame.transpose() * grid.at[c]);
                    let (old, model) = (self.plates[i].rock[l], self.here(like));
                    let rock = &mut self.plates[j].rock[e];
                    if rock.kind == 0 {
                        *rock = model;
                    }
                    if old.kind == LAND && rock.kind != LAND {
                        *rock = Rock {
                            origin: rock.origin,
                            ..old
                        };
                    }
                    self.plates[i].rock[l].kind = 0;
                    self.own[c] = j as u8;
                    self.at[c] = e as u32;
                } else if self.plates[i].rock[l].kind == FLOOR {
                    let firm = beside
                        .iter()
                        .filter(|o| self.own[**o] as usize == i && self.is_land(**o))
                        .count();
                    // (Or a crack one cell wide with land on both sides of it.)
                    let holds =
                        |k: usize| self.own[beside[k]] as usize == i && self.is_land(beside[k]);
                    let old = self.now - f64::from(self.plates[i].rock[l].born) > 20.0;
                    let crack = old && ((holds(0) && holds(1)) || (holds(2) && holds(3)));
                    if firm == 4 || crack {
                        let like = beside
                            .into_iter()
                            .find(|o| self.own[*o] as usize == i && self.is_land(*o));
                        let Some(like) = like.map(|o| self.here(o)) else {
                            continue;
                        };
                        self.plates[i].rock[l] = like;
                    }
                }
            }
        }
    }

    /// The line between two plates of sea floor is drawn taut: a tongue of one
    /// that reaches far into the other breaks off and goes with it.
    fn straighten(&mut self) {
        let grid = self.grid;
        for _ in 0..3 {
            let own = self.own.clone();
            for c in 0..COUNT {
                let i = own[c];
                if grid.beside[c].iter().all(|o| own[*o as usize] == i) || self.is_land(c) {
                    continue;
                }
                let mut votes = [0u8; MOST];
                for o in grid.beside[c] {
                    votes[own[o as usize] as usize] += 2;
                    for m in grid.beside[o as usize] {
                        if m as usize != c {
                            votes[own[m as usize] as usize] += 1;
                        }
                    }
                }
                let most = (0..MOST).max_by_key(|k| votes[*k]).unwrap_or(0);
                if most == i as usize || votes[i as usize] > 8 || votes[most] < 11 {
                    continue;
                }
                let e = cell_of(self.plates[most].frame.transpose() * grid.at[c]);
                let l = self.at[c] as usize;
                let old = self.plates[i as usize].rock[l];
                let rock = &mut self.plates[most].rock[e];
                if rock.kind == 0 {
                    *rock = Rock { origin: 0, ..old };
                }
                self.plates[i as usize].rock[l].kind = 0;
                self.own[c] = most as u8;
                self.at[c] = e as u32;
            }
        }
    }

    /// A plate is one piece. What has been cut off from it goes with the plate
    /// it borders on most, or on its own way if it is large.
    fn gather(&mut self) {
        let grid = self.grid;
        let mut which = vec![u32::MAX; COUNT];
        let mut parts: Vec<(usize, Vec<usize>)> = Vec::new();
        for start in 0..COUNT {
            if which[start] != u32::MAX {
                continue;
            }
            let (k, i) = (parts.len() as u32, self.own[start]);
            which[start] = k;
            let mut all = vec![start];
            let mut next = 0;
            while next < all.len() {
                for o in grid.beside[all[next]] {
                    let o = o as usize;
                    if self.own[o] == i && which[o] == u32::MAX {
                        which[o] = k;
                        all.push(o);
                    }
                }
                next += 1;
            }
            parts.push((i as usize, all));
        }
        let mut largest = vec![0usize; self.plates.len()];
        for (i, all) in &parts {
            largest[*i] = largest[*i].max(all.len());
        }
        let mut kept = vec![false; self.plates.len()];
        let mut given: Vec<usize> = Vec::new();
        for (i, all) in &parts {
            if all.len() == largest[*i] && !kept[*i] {
                kept[*i] = true;
                continue;
            }
            let share: f64 = all.iter().map(|c| grid.share[*c]).sum();
            if share > 0.02 && self.live() < self.count + 2 && self.live() + 2 < MOST {
                self.cut_off(*i, all);
                continue;
            }
            let mut beside: BTreeMap<u8, usize> = BTreeMap::new();
            for c in all {
                for o in grid.beside[*c] {
                    let j = self.own[o as usize];
                    if j as usize != *i {
                        *beside.entry(j).or_default() += 1;
                    }
                }
            }
            let Some((to, _)) = beside.iter().max_by_key(|(_, n)| **n) else {
                continue;
            };
            let to = *to as usize;
            given.push(to);
            // As two plates are welded, but for this piece alone.
            let over = self.plates[*i].frame.transpose() * self.plates[to].frame;
            let back = self.plates[to].frame.transpose();
            let mut frames: BTreeMap<u8, u8> = BTreeMap::new();
            if self.plates[to].origins.len() > 200 {
                self.make_room(to);
            }
            for c in all {
                let l = self.at[*c] as usize;
                let mut rock = self.plates[*i].rock[l];
                self.plates[*i].rock[l].kind = 0;
                rock.turned(over);
                let old = rock.origin;
                rock.origin = *frames.entry(old).or_insert_with(|| {
                    let own = self.plates[*i].origins[old as usize] * over;
                    let origins = &mut self.plates[to].origins;
                    if origins.len() > 250 {
                        return 0;
                    }
                    origins.push(own);
                    (origins.len() - 1) as u8
                });
                let e = cell_of(back * grid.at[*c]);
                self.plates[to].rock[e] = rock;
                self.own[*c] = to as u8;
                self.at[*c] = e as u32;
            }
        }
        given.sort_unstable();
        given.dedup();
        for i in given {
            self.settle(i);
        }
        self.fill_basins();
        for k in 0..self.left.len() {
            let now = self.own[cell_of(self.left[k].at)] as usize;
            if !self.plates[self.left[k].plate].alive {
                self.left[k].plate = now;
            }
        }
    }

    /// A small sea with land all round fills with what rivers bring, within some
    /// tens of millions of years; what was deep floor becomes a low plain.
    fn fill_basins(&mut self) {
        let grid = self.grid;
        let mut seen = vec![false; COUNT];
        for start in 0..COUNT {
            if seen[start] || self.is_land(start) {
                continue;
            }
            seen[start] = true;
            let mut all = vec![start];
            let mut next = 0;
            while next < all.len() {
                for o in grid.beside[all[next]] {
                    let o = o as usize;
                    if !seen[o] && !self.is_land(o) {
                        seen[o] = true;
                        all.push(o);
                    }
                }
                next += 1;
            }
            let share: f64 = all.iter().map(|c| grid.share[*c]).sum();
            let age = |c: &usize| self.now - f64::from(self.here(*c).born);
            let mean = all.iter().map(age).sum::<f64>() / all.len() as f64;
            // (Few are left at a time, as the Black Sea and the Caspian are.)
            if share > 0.006 || mean < 40.0 || self.dice.roll() < 0.5 {
                continue;
            }
            for c in all {
                let like = grid.beside[c]
                    .iter()
                    .map(|o| *o as usize)
                    .find(|o| self.own[*o] == self.own[c] && self.is_land(*o));
                let origin = like.map(|o| self.here(o).origin);
                let (i, l) = (self.own[c] as usize, self.at[c] as usize);
                let now = self.now as f32;
                let rock = &mut self.plates[i].rock[l];
                (rock.kind, rock.born, rock.up) = (LAND, now, 0.0);
                if let Some(origin) = origin {
                    rock.origin = origin;
                }
            }
        }
    }

    /// Fires fixed deep below leave volcanoes on whatever slides over them.
    fn spots(&mut self, spots: &[DVec3]) {
        for (which, at) in spots.iter().enumerate() {
            // The fire breaks through now here, now there, and now and then
            // it rests: no two gaps in a chain are alike.
            if self.dice.roll() < 0.30 {
                continue;
            }
            let off = self.dice.direction() * (0.012 * self.dice.roll());
            let at = crate::cube::unit(*at + off);
            self.left.push(Left {
                at,
                age: self.now,
                spot: which,
                plate: self.own[cell_of(at)] as usize,
            });
        }
        // What has gone under with its floor is no more.
        let (own, now) = (&self.own, self.now);
        self.left
            .retain(|l| own[cell_of(l.at)] as usize == l.plate && now - l.age < 130.0);
    }

    /// Mountains wear down, quickly while they are high; their stumps, on
    /// deep roots, last. Sea floor sinks as it cools, and what stands on it.
    fn wear(&mut self) {
        let gone = |years: f64| libm::exp(-2.0 * STEP / years) as f32;
        let (high, stump, sea) = (gone(115.0), gone(300.0), gone(42.0));
        for p in self.plates.iter_mut().filter(|p| p.alive) {
            for r in &mut p.rock {
                if r.kind == LAND {
                    r.up = if r.up > 700.0 {
                        700.0 + (r.up - 700.0) * high
                    } else {
                        r.up * stump
                    };
                } else {
                    r.up *= sea;
                }
            }
        }
    }

    /// Splinters are scraped off, and pressed on again where a continent is
    /// hollow; and wear carries from high places to low ones beside them.
    fn mend_shores(&mut self) {
        let grid = self.grid;
        let mut soft: Vec<f32> = (0..COUNT)
            .map(|c| if self.is_land(c) { 1.0 } else { 0.0 })
            .collect();
        grid.even_out(&mut soft, 3);
        let lacks = self.goal - self.total_land();
        let joins = (0.60 - (lacks * 2.5).clamp(0.0, 0.12)) as f32;
        let now = self.now as f32;
        for (c, soft) in soft.iter().copied().enumerate() {
            let (i, l) = (self.own[c] as usize, self.at[c] as usize);
            let rock = self.plates[i].rock[l];
            let roll = self.dice.roll();
            if rock.kind == LAND {
                if soft > 0.9 {
                    let o = grid.beside[c][(roll * 4.0) as usize & 3] as usize;
                    let (j, e) = (self.own[o] as usize, self.at[o] as usize);
                    if self.plates[j].rock[e].kind == LAND {
                        let by = (self.plates[j].rock[e].up - rock.up) * 0.05;
                        self.plates[i].rock[l].up += by;
                        self.plates[j].rock[e].up -= by;
                    }
                }
                let share = if soft < 0.22 { 0.35 } else { 0.06 };
                // The rims of continents are stretched thin, and more of them
                // goes under the more there is.
                let much = (-lacks * 25.0).clamp(0.0, 0.6);
                let rim = soft < 0.62 && rock.up < 500.0 && roll < much;
                if soft < 0.36 && lacks < 0.02 && roll < share || rim {
                    let r = &mut self.plates[i].rock[l];
                    (r.kind, r.born, r.up) = (FLOOR, now - 90.0, 600.0);
                }
            } else if lacks > -0.004 && soft > joins && roll < 0.10 {
                let like = grid.beside[c]
                    .iter()
                    .map(|o| *o as usize)
                    .find(|o| self.own[*o] as usize == i && self.is_land(*o));
                if let Some(o) = like {
                    let origin = self.here(o).origin;
                    let r = &mut self.plates[i].rock[l];
                    (r.kind, r.born, r.origin) = (LAND, now, origin);
                    r.up = r.up.min(500.0);
                }
            }
        }
        self.soft = soft;
    }

    /// Continents that press on each other slow each other down, until they
    /// are one plate.
    fn hold(&mut self, meets: &BTreeMap<(u8, u8), f64>) {
        for (&(a, b), many) in meets {
            let (i, j) = (a as usize, b as usize);
            if !self.plates[i].alive || !self.plates[j].alive {
                continue;
            }
            let so_far = self.pressed.entry((a, b)).or_default();
            if *so_far < 60.0 && *so_far + many >= 60.0 {
                self.events.push((self.now, Event::Meets));
            }
            *so_far += many;
            let f = (many * 0.0010).min(0.12);
            let (x, y) = (&self.plates[i], &self.plates[j]);
            let all = x.land + y.land + 1.0e-9;
            let mean = (x.turning * x.land + y.turning * y.land) / all;
            for k in [i, j] {
                let w = &mut self.plates[k].turning;
                *w += (mean - *w) * f;
            }
        }
        let ready: Vec<(u8, u8)> = self
            .pressed
            .iter()
            .filter(|(_, much)| **much > 450.0)
            .map(|(k, _)| *k)
            .collect();
        for (a, b) in ready {
            let (i, j) = (a as usize, b as usize);
            if !self.pressed.contains_key(&(a, b)) || self.live() < self.count.min(9) {
                continue;
            }
            if (self.plates[i].turning - self.plates[j].turning).length() < 0.0026 {
                self.weld(i, j);
                self.events.push((self.now, Event::Welds));
            }
        }
    }

    /// Makes two plates one.
    fn weld(&mut self, i: usize, j: usize) {
        let (big, small) = if self.plates[i].all > self.plates[j].all {
            (i, j)
        } else {
            (j, i)
        };
        // Where the small one's rock was made, told from the big one's frame.
        let over = self.plates[small].frame.transpose() * self.plates[big].frame;
        self.make_room(big);
        self.make_room(small);
        let first = self.plates[big].origins.len();
        let more: Vec<DMat3> = self.plates[small]
            .origins
            .iter()
            .map(|o| *o * over)
            .collect();
        self.plates[big].origins.extend(more);
        let back = self.plates[big].frame.transpose();
        for c in 0..COUNT {
            if self.own[c] as usize == small {
                let l = cell_of(back * self.grid.at[c]);
                let mut rock = self.here(c);
                rock.origin = (rock.origin as usize + first) as u8;
                rock.turned(over);
                self.plates[big].rock[l] = rock;
                self.own[c] = big as u8;
                self.at[c] = l as u32;
            }
        }
        for l in &mut self.left {
            if l.plate == small {
                l.plate = big;
            }
        }
        self.plates[small].alive = false;
        self.plates[small].rock.fill(Rock::default());
        self.forget(small);
        self.settle(big);
        self.weigh();
    }

    /// Rock that a plate keeps where another lies on top, or that shares its
    /// place with a neighbour of its own, does not show; but when the plate
    /// turns on, it would come up as specks. So what lies hidden becomes like
    /// what is seen there, or goes.
    fn settle(&mut self, i: usize) {
        let grid = self.grid;
        for l in 0..COUNT {
            if self.plates[i].rock[l].kind == 0 {
                continue;
            }
            let c = cell_of(self.plates[i].frame * grid.at[l]);
            if self.own[c] as usize != i {
                let deep = grid.beside[c]
                    .iter()
                    .all(|o| self.own[*o as usize] == self.own[c]);
                if deep {
                    self.plates[i].rock[l].kind = 0;
                }
            } else if self.at[c] as usize != l {
                self.plates[i].rock[l] = self.here(c);
            }
        }
    }

    /// Drops the old frames that no rock of a plate was made in.
    fn make_room(&mut self, i: usize) {
        let p = &mut self.plates[i];
        let mut used = vec![0usize; 256];
        for r in p.rock.iter().filter(|r| r.kind != 0) {
            used[r.origin as usize] += 1;
        }
        // At most half of all numbers: the rarest go with the first.
        let mut kept: Vec<usize> = (0..p.origins.len()).filter(|k| used[*k] > 0).collect();
        kept.sort_by_key(|k| std::cmp::Reverse(used[*k]));
        kept.truncate(120);
        if kept.is_empty() {
            kept.push(0);
        }
        let mut to = [0u8; 256];
        for (new, old) in kept.iter().enumerate() {
            to[*old] = new as u8;
        }
        p.origins = kept.iter().map(|k| p.origins[*k]).collect();
        for r in &mut p.rock {
            r.origin = to[r.origin as usize];
        }
    }

    /// What pulls and pushes each plate, and how fast it goes for that.
    fn steer(&mut self) {
        let grid = self.grid;
        let n = self.plates.len();
        let mut pull = vec![DVec3::ZERO; n];
        let mut drag = vec![DMat3::ZERO; n];
        for c in 0..COUNT {
            let (i, p) = (self.own[c] as usize, grid.at[c]);
            let rock = self.here(c);
            let holds = grid.share[c] * if rock.kind == LAND { 1.8 } else { 1.0 };
            drag[i] += (DMat3::IDENTITY - DMat3::from_cols(p * p.x, p * p.y, p * p.z)) * holds;
            for o in grid.beside[c] {
                let o = o as usize;
                let j = self.own[o] as usize;
                if j == i {
                    continue;
                }
                let to = (grid.at[o] - p).normalize_or_zero();
                let closing = (self.plates[i].turning - self.plates[j].turning)
                    .cross(p)
                    .dot(to);
                let other = self.here(o);
                let age = |r: Rock| (self.now - f64::from(r.born)).clamp(0.0, 200.0);
                let dives =
                    |a: Rock, b: Rock| a.kind == FLOOR && (b.kind == LAND || age(a) > age(b));
                let force = if closing > 0.0004 {
                    if dives(rock, other) {
                        // The older the heavier, as the root of its age.
                        (age(rock) / 80.0).sqrt().min(1.3)
                    } else if dives(other, rock) {
                        0.45
                    } else {
                        -1.0
                    }
                } else if closing < -0.0004 {
                    -0.22
                } else {
                    0.0
                };
                pull[i] += p.cross(to) * force;
            }
        }
        // How fast each would go, up to one number for all.
        let mut wants: Vec<DVec3> = (0..n)
            .map(|i| {
                if !self.plates[i].alive || self.plates[i].all <= 0.0 {
                    return DVec3::ZERO;
                }
                // (A little for every plate, so that a small one can be reckoned.)
                (drag[i] + DMat3::IDENTITY * 0.004).inverse() * pull[i]
            })
            .collect();
        // One number for all: such that the globe moves at its usual pace.
        let mut mean = 0.0;
        for (i, w) in wants.iter().enumerate() {
            mean += w.length_squared() * self.plates[i].all;
        }
        let scale = USUAL / mean.sqrt().max(1.0e-9);
        for w in &mut wants {
            *w *= scale;
        }
        let grows = 25.0;
        let now = self.now;
        for (&(a, b), r) in &self.rifts {
            let share = ((now - r.from) / grows).clamp(0.0, 1.0);
            if now - r.from > grows + 10.0 {
                continue;
            }
            wants[a as usize] += r.push * (0.5 * share);
            wants[b as usize] -= r.push * (0.5 * share);
        }
        for (p, want) in self.plates.iter_mut().zip(wants).filter(|(p, _)| p.alive) {
            let push = self.dice.direction() * 0.0003;
            p.turning += (want - p.turning) * 0.20 + push;
            let fast = p.turning.length();
            if fast > FASTEST {
                p.turning *= FASTEST / fast;
            }
        }
        // Rifts that give up, and the pushes of old ones that are spent.
        let tired: Vec<(u8, u8)> = self
            .rifts
            .iter()
            .filter(|(_, r)| r.fails && now - r.from > 14.0)
            .map(|(k, _)| *k)
            .collect();
        for (a, b) in tired {
            if self.rifts.contains_key(&(a, b)) {
                self.weld(a as usize, b as usize);
                self.events.push((now, Event::GivesUp));
            }
        }
    }

    fn heart(&self, plate: usize, land: bool) -> DVec3 {
        let mut sum = DVec3::ZERO;
        for c in 0..COUNT {
            if self.own[c] as usize == plate && (!land || self.is_land(c)) {
                sum += self.grid.at[c] * self.grid.share[c];
            }
        }
        sum.normalize_or(DVec3::Y)
    }

    /// Where a rock lay when all was one continent.
    fn home(&self, c: usize) -> DVec3 {
        let p = &self.plates[self.own[c] as usize];
        let l = self.at[c] as usize;
        p.origins[p.rock[l].origin as usize] * self.grid.at[l]
    }

    /// Continents tear at their times, and plates of sea floor when few are left.
    fn split(&mut self) {
        let live = self.live();
        if live + 2 > MOST {
            return;
        }
        if self.tears.first().is_some_and(|t| *t <= self.now) {
            self.tears.remove(0);
            let largest = (0..self.plates.len())
                .filter(|i| self.plates[*i].alive)
                .max_by(|a, b| self.plates[*a].land.total_cmp(&self.plates[*b].land));
            if let Some(k) = largest.filter(|k| self.plates[*k].land > 0.02) {
                self.tear(k, true);
                return;
            }
        }
        if live < self.count && self.now - self.last_split > 14.0 {
            let largest = (0..self.plates.len())
                .filter(|i| self.plates[*i].alive)
                .max_by(|a, b| {
                    let sea = |i: usize| self.plates[i].all - 0.6 * self.plates[i].land;
                    sea(*a).total_cmp(&sea(*b))
                });
            if let Some(k) = largest.filter(|k| self.plates[*k].all > 0.05) {
                let land = self.plates[k].land > 0.45 * self.plates[k].all;
                self.tear(k, land);
            }
        }
        self.leave_a_piece();
    }

    fn free_place(&mut self) -> usize {
        self.plates
            .iter()
            .position(|p| !p.alive)
            .unwrap_or_else(|| {
                self.plates.push(Plate {
                    turning: DVec3::ZERO,
                    frame: DMat3::IDENTITY,
                    rock: vec![Rock::default(); COUNT],
                    origins: vec![DMat3::IDENTITY],
                    land: 0.0,
                    all: 0.0,
                    alive: false,
                });
                self.plates.len() - 1
            })
    }

    /// Gives some of a plate's cells to a new plate, that starts out moving
    /// with the old one.
    fn cut_off(&mut self, k: usize, goes: &[usize]) -> usize {
        let to = self.free_place();
        self.forget(to);
        let (turning, frame) = (self.plates[k].turning, self.plates[k].frame);
        let origins = self.plates[k].origins.clone();
        let p = &mut self.plates[to];
        (p.turning, p.frame, p.origins, p.alive) = (turning, frame, origins, true);
        p.rock.fill(Rock::default());
        for &c in goes {
            let l = self.at[c] as usize;
            self.plates[to].rock[l] = self.plates[k].rock[l];
            self.plates[k].rock[l].kind = 0;
            self.own[c] = to as u8;
        }
        // Rock that lay hidden behind its neighbour goes along too.
        for l in 0..COUNT {
            let rock = self.plates[k].rock[l];
            if rock.kind != 0 && self.own[cell_of(frame * self.grid.at[l])] as usize == to {
                self.plates[to].rock[l] = rock;
                self.plates[k].rock[l].kind = 0;
            }
        }
        for i in 0..self.left.len() {
            if self.left[i].plate == k && self.own[cell_of(self.left[i].at)] as usize == to {
                self.left[i].plate = to;
            }
        }
        self.last_split = self.now;
        self.weigh();
        to
    }

    /// Tears a plate in two. A continent tears along its old seams.
    fn tear(&mut self, k: usize, land: bool) {
        let grid = self.grid;
        let middle = self.heart(k, land);
        // Of some cuts through its middle, the one that leaves the most even
        // halves and is not too long.
        let cells: Vec<usize> = (0..COUNT).filter(|c| self.own[*c] as usize == k).collect();
        let mut best: Option<(f64, Vec<usize>, DVec3)> = None;
        let which: Vec<usize> = (cells.iter())
            .map(|c| {
                if land && self.is_land(*c) {
                    (self.piece)(self.home(*c))
                } else {
                    0
                }
            })
            .collect();
        for _ in 0..7 {
            let across = middle.cross(self.dice.direction()).normalize_or(DVec3::X);
            let along = middle.cross(across);
            let (bend, sway) = (0.05 + 0.10 * self.dice.roll(), 6.3 * self.dice.roll());
            let side = |p: DVec3| {
                let a = libm::atan2(p.dot(along), p.dot(middle));
                p.dot(across)
                    + bend * libm::sin(2.7 * a + sway)
                    + 0.03 * libm::sin(11.0 * a + 2.0 * sway)
            };
            let mut goes = vec![false; COUNT];
            if land {
                // Each old piece goes whole to the side where its middle is.
                let mut pieces: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
                for (c, piece) in cells.iter().zip(&which) {
                    if self.is_land(*c) {
                        let e = pieces.entry(*piece).or_default();
                        e.0 += side(grid.at[*c]);
                        e.1 += 1.0;
                    }
                }
                for (c, piece) in cells.iter().zip(&which) {
                    let own = side(grid.at[*c]);
                    goes[*c] = match pieces.get(piece) {
                        Some((sum, many)) if self.is_land(*c) => sum / many + 0.25 * own > 0.0,
                        _ => own > 0.0,
                    };
                }
            } else {
                for c in &cells {
                    goes[*c] = side(grid.at[*c]) > 0.0;
                }
            }
            let (mut there, mut all, mut cut) = (0.0, 0.0, 0.0);
            for &c in &cells {
                let counts = if !land || self.is_land(c) {
                    grid.share[c]
                } else {
                    0.1 * grid.share[c]
                };
                all += counts;
                if goes[c] {
                    there += counts;
                }
                for o in grid.beside[c] {
                    if self.own[o as usize] as usize == k && goes[o as usize] != goes[c] {
                        cut += 1.0;
                    }
                }
            }
            let even: f64 = 4.0 * there * (all - there) / (all * all);
            let good = even * (0.6 + 0.8 * self.dice.roll()) - cut * 0.0006;
            if even > 0.30 && best.as_ref().is_none_or(|b| good > b.0) {
                let goes = cells.iter().copied().filter(|c| goes[*c]).collect();
                best = Some((good, goes, across));
            }
        }
        let Some((_, goes, across)) = best else {
            return;
        };
        let to = self.cut_off(k, &goes);
        // It opens like a zip: about a point that lies off one of its ends.
        let along = middle.cross(across);
        let off = (0.8 + 0.6 * self.dice.roll()) * if self.dice.roll() < 0.5 { -1.0 } else { 1.0 };
        let point = middle * libm::cos(off) + along * libm::sin(off);
        let way = point.cross(middle).dot(across).signum();
        let speed = (0.004 + 0.005 * self.dice.roll()) / libm::sin(off).abs().max(0.5);
        let push = point * (way * speed);
        let key = pair(to, k);
        let young = self.now > -40.0;
        let fails = land && !young && self.now > -BEGAN + 60.0 && self.dice.roll() < 0.22;
        self.rifts.insert(
            key,
            Pair {
                from: self.now,
                push: if key.0 as usize == to { push } else { -push },
                fails,
                land,
            },
        );
        self.events
            .push((self.now, if land { Event::Tears } else { Event::SeaTears }));
    }

    /// Now and then the crack between two halves jumps a little way into
    /// one of them. The strip between the old crack and the new stays behind
    /// in the widening sea: a long island far from any shore, as Madagascar.
    fn leave_a_piece(&mut self) {
        let ready: Vec<(u8, u8)> = self
            .rifts
            .iter()
            .filter(|(_, r)| r.land && !r.fails && (18.0..30.0).contains(&(self.now - r.from)))
            .map(|(k, _)| *k)
            .collect();
        for (a, b) in ready {
            if self.dice.roll() > 0.16 {
                continue;
            }
            let (from, to) = if self.dice.roll() < 0.5 {
                (a, b)
            } else {
                (b, a)
            };
            // A place on the young shore.
            let edge: Vec<usize> = (0..COUNT)
                .filter(|c| {
                    self.own[*c] == from
                        && self.is_land(*c)
                        && self.grid.beside[*c].iter().any(|o| {
                            let r = self.here(*o as usize);
                            r.kind == FLOOR && self.now - f64::from(r.born) < 32.0
                        })
                })
                .collect();
            if edge.len() < 30 {
                continue;
            }
            let heart = self.grid.at[edge[self.dice.below(edge.len())]];
            let wide = (300.0 + 380.0 * self.dice.roll()) / KM;
            let salt = mix(self.dice.0);
            // The land near it, and the young floor on to the old crack.
            let goes: Vec<usize> = (0..COUNT)
                .filter(|c| {
                    let p = self.grid.at[*c];
                    let far = p.distance(heart) * (1.0 + 0.8 * noise::value(p * 14.0, salt));
                    let r = self.here(*c);
                    self.own[*c] == from
                        && (far < wide
                            || (r.kind == FLOOR
                                && self.now - f64::from(r.born) < 32.0
                                && far < 1.5 * wide))
                })
                .collect();
            if goes.len() < 40 {
                continue;
            }
            let (from, to) = (from as usize, to as usize);
            let piece = self.cut_off(from, &goes);
            // From now on it goes with the other half.
            self.plates[piece].turning = self.plates[to].turning;
            self.weld(piece, to);
            self.events.push((self.now, Event::LeavesPiece));
            return;
        }
    }

    /// A sliver goes with the plate it borders on most.
    fn absorb(&mut self) {
        for i in 0..self.plates.len() {
            let p = &self.plates[i];
            if !p.alive || p.all > SLIVER {
                continue;
            }
            let mut beside: BTreeMap<u8, usize> = BTreeMap::new();
            for c in (0..COUNT).filter(|c| self.own[*c] as usize == i) {
                for o in self.grid.beside[c] {
                    let j = self.own[o as usize];
                    if j as usize != i {
                        *beside.entry(j).or_default() += 1;
                    }
                }
            }
            if let Some((j, _)) = beside.iter().max_by_key(|(_, n)| **n) {
                self.weld(i, *j as usize);
            }
        }
    }

    fn picture(&self) -> Picture {
        Picture {
            when: self.now,
            plate: self.own.clone(),
            land: (0..COUNT).map(|c| self.is_land(c)).collect(),
            up: (0..COUNT).map(|c| self.here(c).up).collect(),
            age: (0..COUNT)
                .map(|c| (self.now - f64::from(self.here(c).born)) as f32)
                .collect(),
        }
    }

    /// Rock piled up too high grows warm at its root and soft: it flows out
    /// sideways below, under the country behind, and lifts that. So behind
    /// the greatest ranges lies high and level land, as Tibet does behind the
    /// Himalaya, and no pile stands much higher than such land bears.
    fn flown_out(&self, mut up: Vec<f32>) -> Vec<f32> {
        const BEARS: f32 = 4000.0;
        for _ in 0..40 {
            let old = up.clone();
            for c in 0..COUNT {
                if !self.is_land(c) {
                    continue;
                }
                for o in self.grid.beside[c] {
                    let o = o as usize;
                    // (Only what is young is warm.)
                    let warm = self.now as f32 - self.here(c).built < 60.0;
                    if self.is_land(o) && self.own[o] == self.own[c] && warm {
                        let gives = 0.14 * (old[c] - old[o].max(BEARS)).max(0.0);
                        up[c] -= gives;
                        up[o] += gives;
                    }
                }
            }
        }
        up
    }

    fn finish(self, pictures: Vec<Picture>) -> Today {
        let grid = self.grid;
        // The plates that are left get new numbers, the largest first.
        let mut order: Vec<usize> = (0..self.plates.len())
            .filter(|i| self.plates[*i].alive)
            .collect();
        order.sort_by(|a, b| self.plates[*b].all.total_cmp(&self.plates[*a].all));
        let mut new = [0u8; 256];
        for (k, i) in order.iter().enumerate() {
            new[*i] = k as u8;
        }
        let plate: Vec<u8> = self.own.iter().map(|i| new[*i as usize]).collect();
        let many = order.len();
        let mut near = vec![[(0u8, -1.0f32); 4]; COUNT];
        for k in 0..many {
            let mut far = grid.from_edge(|c| plate[c] as usize == k, REACH);
            grid.even_out(&mut far, 2);
            for (c, d) in far.iter().enumerate() {
                // Kept in order, the innermost first.
                let row = &mut near[c];
                if let Some(at) = row.iter().position(|(_, e)| d > e) {
                    row[at..].rotate_right(1);
                    row[at] = (k as u8, *d);
                }
            }
        }
        let mut shore = grid.from_edge(|c| self.is_land(c), REACH);
        grid.even_out(&mut shore, 1);
        // The floor's age, told on under the land beside it.
        let mut age: Vec<f32> = (0..COUNT)
            .map(|c| {
                let r = self.here(c);
                if r.kind == FLOOR {
                    (self.now as f32 - r.born).min(200.0)
                } else {
                    -1.0
                }
            })
            .collect();
        for _ in 0..12 {
            let old = age.clone();
            for c in 0..COUNT {
                if old[c] < 0.0 {
                    let known = grid.beside[c]
                        .iter()
                        .map(|o| old[*o as usize])
                        .filter(|a| *a >= 0.0);
                    let (sum, n) = known.fold((0.0, 0.0f32), |(s, n), a| (s + a, n + 1.0));
                    if n > 0.0 {
                        age[c] = sum / n;
                    }
                }
            }
        }
        age.iter_mut().for_each(|a| *a = a.max(0.0));
        // (Floor is made in strips as wide as a cell: they are evened out.)
        grid.even_out(&mut age, 3);
        let smooth = |of: &dyn Fn(Rock) -> f32, times: usize| {
            let mut all: Vec<f32> = (0..COUNT).map(|c| of(self.here(c))).collect();
            grid.even_out(&mut all, times);
            all
        };
        let now = self.now as f32;
        let up = smooth(&|r| r.up, 1);
        let up = self.flown_out(up);
        let rest = smooth(&|r| (now - r.built).min(400.0), 1);
        let arc = smooth(&|r| r.arc.min(12_000.0), 1);
        let out = smooth(&|r| (now - r.lit).min(400.0), 1);
        let pushes = |of: &dyn Fn(Rock) -> grain::Kept| {
            let all: Vec<DVec3> = (0..COUNT)
                .map(|c| self.plates[self.own[c] as usize].frame * grain::of(of(self.here(c))))
                .collect();
            grain::across(&all)
        };
        let ((across, folded), (once, crossed)) = (pushes(&|r| r.pushed), pushes(&|r| r.before));
        let mut homes = Vec::new();
        let mut known: BTreeMap<(u8, u8), u16> = BTreeMap::new();
        let home = (0..COUNT)
            .map(|c| {
                let i = self.own[c];
                let origin = self.here(c).origin;
                *known.entry((i, origin)).or_insert_with(|| {
                    let p = &self.plates[i as usize];
                    homes.push(p.origins[origin as usize] * p.frame.transpose());
                    (homes.len() - 1) as u16
                })
            })
            .collect();
        let torn = self
            .rifts
            .iter()
            .filter(|(_, r)| r.land)
            .map(|((a, b), r)| {
                let (a, b) = (new[*a as usize], new[*b as usize]);
                ((a.min(b), a.max(b)), self.now - r.from)
            })
            .collect();
        Today {
            turning: order
                .iter()
                .map(|i| self.plates[*i].turning / 1.0e6)
                .collect(),
            middle: order.iter().map(|i| self.heart(*i, false)).collect(),
            plate,
            near,
            shore,
            age,
            up,
            rest,
            arc,
            out,
            across,
            folded,
            once,
            crossed,
            homes,
            home,
            torn,
            left: self
                .left
                .iter()
                .map(|l| Left {
                    age: self.now - l.age,
                    plate: new[l.plate] as usize,
                    ..*l
                })
                .collect(),
            events: self.events,
            pictures,
        }
    }
}

/// How many old frames, torn pairs and dead volcanoes are kept at most.
const KEPT: (usize, usize, usize) = (400, 40, 2000);

impl Today {
    /// The numbers it is kept as, always as many.
    pub const NUMBERS: usize =
        1 + MOST * 6 + COUNT * 20 + 1 + KEPT.0 * 9 + 1 + KEPT.1 * 3 + 1 + KEPT.2 * 5;

    pub fn numbers(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(Self::NUMBERS);
        let many = self.turning.len();
        out.push(many as f32);
        for k in 0..MOST {
            let of = |all: &[DVec3]| all.get(k).copied().unwrap_or_default();
            // (Turnings are small: in radians in a million years.)
            for v in [of(&self.turning) * 1.0e6, of(&self.middle)] {
                out.extend(v.to_array().map(|x| x as f32));
            }
        }
        for c in 0..COUNT {
            out.push(f32::from(self.plate[c]));
            for (k, d) in self.near[c] {
                out.extend([f32::from(k), d]);
            }
            out.extend([
                self.shore[c],
                self.age[c],
                self.up[c],
                self.rest[c],
                self.arc[c],
                self.out[c],
                f32::from(self.home[c].min(KEPT.0 as u16 - 1)),
                self.across[c],
                self.folded[c],
                self.once[c],
                self.crossed[c],
            ]);
        }
        let mut some = |n: usize, most: usize, wide: usize, of: &dyn Fn(usize) -> Vec<f64>| {
            out.push(n.min(most) as f32);
            for k in 0..most {
                if k < n {
                    out.extend(of(k).iter().map(|x| *x as f32));
                } else {
                    out.extend(std::iter::repeat_n(0.0, wide));
                }
            }
        };
        some(self.homes.len(), KEPT.0, 9, &|k| {
            self.homes[k].to_cols_array().to_vec()
        });
        let torn: Vec<_> = self.torn.iter().collect();
        some(torn.len(), KEPT.1, 3, &|k| {
            let ((a, b), years) = torn[k];
            vec![f64::from(*a), f64::from(*b), *years]
        });
        some(self.left.len(), KEPT.2, 5, &|k| {
            let l = &self.left[k];
            vec![l.at.x, l.at.y, l.at.z, l.age, l.spot as f64]
        });
        debug_assert_eq!(out.len(), Self::NUMBERS);
        out
    }

    pub fn of_numbers(numbers: &[f32]) -> Self {
        let mut rest = numbers.iter().copied();
        let mut next = || rest.next().unwrap_or(0.0);
        let vector = |next: &mut dyn FnMut() -> f32| {
            let mut one = || f64::from(next());
            DVec3::new(one(), one(), one())
        };
        let many = next() as usize;
        let (mut turning, mut middle) = (Vec::new(), Vec::new());
        for k in 0..MOST {
            let (t, m) = (vector(&mut next) * 1.0e-6, vector(&mut next));
            if k < many {
                turning.push(t);
                middle.push(crate::cube::unit(m));
            }
        }
        let with = || Vec::with_capacity(COUNT);
        let (mut shore, mut age, mut up, mut rested) = (with(), with(), with(), with());
        let (mut arc, mut out) = (with(), with());
        let (mut across, mut folded, mut once, mut crossed) = (with(), with(), with(), with());
        let mut plate = Vec::with_capacity(COUNT);
        let mut near = Vec::with_capacity(COUNT);
        let mut home = Vec::with_capacity(COUNT);
        for _ in 0..COUNT {
            plate.push(next() as u8);
            near.push(std::array::from_fn(|_| (next() as u8, next())));
            for all in [
                &mut shore,
                &mut age,
                &mut up,
                &mut rested,
                &mut arc,
                &mut out,
            ] {
                all.push(next());
            }
            home.push(next() as u16);
            for all in [&mut across, &mut folded, &mut once, &mut crossed] {
                all.push(next());
            }
        }
        let some = |most: usize, wide: usize, next: &mut dyn FnMut() -> f32| {
            let n = next() as usize;
            let all: Vec<Vec<f64>> = (0..most)
                .map(|_| (0..wide).map(|_| f64::from(next())).collect())
                .collect();
            all.into_iter().take(n).collect::<Vec<_>>()
        };
        let homes = some(KEPT.0, 9, &mut next)
            .iter()
            .map(|m| DMat3::from_cols_slice(m))
            .collect();
        let torn = some(KEPT.1, 3, &mut next)
            .iter()
            .map(|t| ((t[0] as u8, t[1] as u8), t[2]))
            .collect();
        let left = some(KEPT.2, 5, &mut next)
            .iter()
            .map(|l| {
                let at = crate::cube::unit(DVec3::new(l[0], l[1], l[2]));
                Left {
                    at,
                    age: l[3],
                    spot: l[4] as usize,
                    plate: plate[cell_of(at)] as usize,
                }
            })
            .collect();
        Self {
            turning,
            middle,
            plate,
            near,
            shore,
            age,
            up,
            rest: rested,
            arc,
            out,
            across,
            folded,
            once,
            crossed,
            homes,
            home,
            torn,
            left,
            events: Vec::new(),
            pictures: Vec::new(),
        }
    }
}
