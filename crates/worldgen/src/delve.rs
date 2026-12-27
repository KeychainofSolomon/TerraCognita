//! How water finds its way down through a mountain, and what it leaves open.
//!
//! ## The sums behind it (`docs/research/deep-caves.md`)
//!
//! A cave is the winner of a race. Rock is full of cracks, of widths that
//! differ by chance (evenly in their logarithms). What passes a crack goes
//! with the **third power** of its width, and what passes widens it: so the
//! widest widen fastest, until one has taken the others' water. The rest stay
//! as they are. In the end the water runs where, from its sink to its spring,
//! it met the least resistance; and each new stream finds the way there easier
//! by what others have opened. So streams join.
//!
//! That end can be had without running the race: the cheapest way through a
//! net of cracks, one sink after another, with what is open already all but
//! free (after Paris and others, 2021, and KarstNSim, 2024). What a crack
//! costs is made of what the water meets there:
//!
//! - its own chance width, and that of the country round it;
//! - the rock: lime gives way, the rest hardly;
//! - which way it lies: along one of the two sets of upright cracks, or along
//!   a seam between two beds, or against both;
//! - **the pull.** Over the water table water falls, and does not climb. Below
//!   it all is full, and it goes level, or down and up again.
//!
//! And **the land about was not always as deep.** While a river cuts down, the
//! water table follows it by stages. At each the caves spread level, and when
//! it sinks further they are left dry and new wells are cut down out of them.
//! So a mountain has storeys. Floods, last, press water through what lies
//! between two ways, and make loops.
//!
//! How wide each way is, follows from how much runs, how steep, how cold the
//! water, how hard and of what kind the rock, for how long, and how hard the
//! world pulls (`erosion::water_opens`); how great a room can be, from what
//! its roof bears (`caves::widest_roof`).
//!
//! Left out: the race itself, and so the many ways that lost it and are no
//! wider than a hand; and the spring: it is only known which way it lies.

use crate::caves::{Hall, Knot, Lot, widest_roof};
use crate::erosion::water_opens;
use crate::rock::{self, Kind};
use crate::seed::mix;
use crate::terrain::Planet;
use glam::DVec3;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// What is known at the mouth.
pub(crate) struct From<'a> {
    pub up: DVec3,
    /// Metres above the sea; and of the water table, above the mouth.
    pub base: f64,
    pub table: f64,
    pub rain: f64,
    pub warmth: f64,
    pub years: f64,
    pub seed: u64,
    /// The direction of a place, and the ground's height there over the mouth.
    pub place: &'a dyn Fn(DVec3) -> DVec3,
    pub ground: &'a dyn Fn(DVec3) -> f64,
}

const MOST: usize = 14_000;
/// Metres in a metre that water under the ground falls on its way to its
/// spring: in the mountain of Krubera 7 to 8 in a thousand.
const LEANS: f64 = 0.0075;

fn way_of(heading: f64) -> DVec3 {
    DVec3::new(libm::sin(heading), libm::cos(heading), 0.0)
}

/// Metres between the crossings of the net: along the ground, and up.
const WIDE: f64 = 34.0;
const TALL: f64 = 22.0;
/// Crossings to each side of the mouth.
const REACH: i32 = 20;
/// What a crack still costs once water has opened it.
const OPEN: f64 = 0.20;
const SIDE: usize = (2 * REACH + 3) as usize;

type Cross = [i32; 3];

/// The net of cracks in the mountain.
struct Net<'a> {
    from: &'a From<'a>,
    beds: rock::Beds,
    /// Which way its two sets of cracks run, in radians.
    cracks: [f64; 2],
    /// Where the water stands at this age of the world.
    table: f64,
    /// What water has opened, and how many times.
    open: HashMap<Cross, u32>,
    seed: u64,
    /// Degrees that the rock is warmer for each metre down.
    warms: f64,
    /// The rock of each storey of the net.
    rocks: Vec<(f64, bool)>,
    ground: std::cell::RefCell<HashMap<[i32; 2], f64>>,
    /// Where each crossing lies and how dear its country is, once asked.
    known: Vec<std::cell::Cell<Option<(glam::Vec3, f32)>>>,
}

fn chance(seed: u64, a: Cross, b: u64) -> f64 {
    let h = mix(seed
        ^ mix((a[0] as u64 & 0xffff) << 32
            | (a[1] as u64 & 0xffff) << 16
            | (a[2] as u64 & 0xffff))
        ^ b.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    (h >> 11) as f64 / (1u64 << 53) as f64
}

impl<'a> Net<'a> {
    fn new(planet: &Planet, from: &'a From<'a>, lot: &mut Lot) -> Self {
        let beds = planet.beds(from.up, 4.0);
        let first = lot.between(0.0, std::f64::consts::PI);
        let deep = (-from.table / TALL) as usize + 8;
        let rocks = (0..deep)
            .map(|k| {
                // How dear its rock is, and whether a tight seam bars it.
                let (mut dear, mut tight) = (0.0, false);
                for part in 0..8 {
                    let height = from.base - (k as f64 + f64::from(part) / 8.0) * TALL;
                    dear += match beds.at(height).kind {
                        Kind::Limestone => 1.0,
                        Kind::Sandstone => 2.0,
                        _ => 2.7,
                    } / 8.0;
                    tight |= rock::bed(height + beds.fold).1;
                }
                (dear, tight)
            })
            .collect();
        Self {
            from,
            beds,
            cracks: [first, first + lot.between(1.0, 1.6)],
            table: from.table,
            open: HashMap::new(),
            seed: from.seed,
            warms: planet.warms_down(from.up),
            rocks,
            ground: std::cell::RefCell::default(),
            known: vec![std::cell::Cell::new(None); SIDE * SIDE * (deep + 1)],
        }
    }

    fn place(c: Cross) -> usize {
        (c[2] as usize * SIDE + (c[1] + REACH + 1) as usize) * SIDE + (c[0] + REACH + 1) as usize
    }

    /// Where a crossing within the net lies, and how dear its country is.
    fn told(&self, c: Cross) -> (DVec3, f64) {
        let known = &self.known[Self::place(c)];
        let (at, dear) = known.get().unwrap_or_else(|| {
            let at = self.at(c);
            let country = crate::noise::value(at / 105.0, self.seed ^ 0xc0);
            let told = (at.as_vec3(), libm::exp(1.9 * country) as f32);
            known.set(Some(told));
            told
        });
        (at.as_dvec3(), f64::from(dear))
    }

    /// Where a crossing lies. (One over the other stands straight: an upright
    /// crack goes through many beds.)
    fn at(&self, c: Cross) -> DVec3 {
        let column = [c[0], c[1], 0];
        let aside = |n: u64| (chance(self.seed, column, n) - 0.5) * 0.86 * WIDE;
        DVec3::new(
            f64::from(c[0]) * WIDE + aside(1),
            f64::from(c[1]) * WIDE + aside(2) + 40.0,
            -(f64::from(c[2]) + 0.8 * (chance(self.seed, c, 3) - 0.5)) * TALL,
        )
    }

    fn nearest(&self, p: DVec3) -> Cross {
        let c = [
            (p.x / WIDE).round() as i32,
            ((p.y - 40.0) / WIDE).round() as i32,
            (-p.z / TALL).round() as i32,
        ];
        let mut best = (f64::MAX, c);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in 0..=1 {
                    let n = [c[0] + dx, c[1] + dy, c[2] + dz];
                    let far = self.at(n).distance(p);
                    if far < best.0 {
                        best = (far, n);
                    }
                }
            }
        }
        best.1
    }

    /// Whether there is rock enough over a crossing.
    fn within(&self, c: Cross) -> bool {
        if c[0] * c[0] + c[1] * c[1] > REACH * REACH
            || c[2] < 1
            || c[2] as usize >= self.rocks.len()
        {
            return false;
        }
        let ground = *self
            .ground
            .borrow_mut()
            .entry([c[0], c[1]])
            .or_insert_with(|| (self.from.ground)(self.at([c[0], c[1], 1])));
        self.told(c).0.z < ground - 24.0
    }

    /// What it costs water to go from one crossing to the next.
    fn costs(&self, a: Cross, b: Cross) -> f64 {
        let ((p, country), (q, _)) = (self.told(a), self.told(b));
        let off = q - p;
        let long = off.length();
        let level = off.x.hypot(off.y);
        let steep = -off.z / long;
        let (dear, tight) = self.rocks[a[2].max(b[2]) as usize];
        // The crack's own chance, and the country's. (Evenly spread in its
        // logarithm; and the third power is what makes them so unlike.)
        let (low, high) = if a < b { (a, b) } else { (b, a) };
        let which = high
            .iter()
            .zip(&low)
            .fold(0u64, |k, (x, y)| k * 3 + (x - y + 1) as u64);
        let own = chance(self.seed, low, 100 + which) + chance(self.seed, low, 200 + which) - 1.0;
        let mut cost = long * dear * country * libm::exp(2.3 * own);
        // Along the cracks, or across them.
        if level > 4.0 {
            let heading = off.x.atan2(off.y);
            let along = self
                .cracks
                .iter()
                .map(|c| (heading - c).sin().abs())
                .fold(1.0, f64::min);
            cost *= 0.55 + 1.5 * along * (level / long);
        }
        let mid = 0.5 * (p.z + q.z);
        if mid > self.table + 0.5 * TALL {
            // It falls. Only a tight seam holds it, and then it runs on that.
            cost *= if off.z > 1.0 {
                26.0
            } else {
                let falls = if tight { 2.4 } else { 0.42 };
                1.9 + (falls - 1.9) * steep.max(0.0)
            };
        } else {
            // All is full: level it goes best, close under the table.
            let under = (self.table - mid).max(0.0);
            cost *= 0.30 * (1.0 + 2.2 * steep.abs()) * (1.0 + under / 45.0);
        }
        if self.open.contains_key(&a) && self.open.contains_key(&b) {
            // (An old gallery that hangs over the water leaks: nothing runs
            // far along it before it finds a crack down.)
            cost *= if mid > self.table + 2.0 * TALL && steep < 0.4 {
                2.6 * OPEN
            } else {
                OPEN
            };
        }
        cost
    }

    /// The cheapest ways from many crossings to one, found from its end on:
    /// for all that runs down to one spring makes one tree. `shy`: how many
    /// times dearer they find what is open already; `about`: how many
    /// crossings from the end they may go at the most.
    fn ways(&self, starts: &[Cross], end: Cross, shy: f64, about: i32) -> Vec<Option<Vec<Cross>>> {
        let place = Self::place;
        // The cost from there, and by which of its neighbours it goes on.
        let mut best = vec![(f32::MAX, 0u8); SIDE * SIDE * self.rocks.len()];
        best[place(end)] = (0.0, 13);
        let step = |k: u8| {
            let k = i32::from(k);
            [k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1]
        };
        let mut left: std::collections::HashSet<Cross> = starts.iter().copied().collect();
        let mut next = BinaryHeap::from([(Reverse(0u32), end)]);
        while let Some((so_far, here)) = next.pop() {
            let known = f64::from(best[place(here)].0);
            if f64::from(so_far.0) > known * 64.0 + 1.0 {
                continue;
            }
            if left.remove(&here) && left.is_empty() {
                break;
            }
            for k in 0..27u8 {
                let d = step(k);
                let to = [here[0] + d[0], here[1] + d[1], here[2] + d[2]];
                if k == 13 || (0..3).any(|n| (to[n] - end[n]).abs() > about) || !self.within(to) {
                    continue;
                }
                // (It runs from there to here.)
                let mut cost = self.costs(to, here);
                if shy > 1.0 && self.open.contains_key(&to) {
                    cost *= shy / OPEN;
                }
                let all = known + cost;
                let old = &mut best[place(to)];
                if (all as f32) < old.0 {
                    *old = (all as f32, k);
                    next.push((Reverse((all * 64.0) as u32), to));
                }
            }
        }
        starts
            .iter()
            .map(|start| {
                if best[place(*start)].0 == f32::MAX {
                    return None;
                }
                let mut way = vec![*start];
                let mut at = *start;
                while at != end {
                    let back = step(best[place(at)].1);
                    at = [at[0] - back[0], at[1] - back[1], at[2] - back[2]];
                    way.push(at);
                }
                Some(way)
            })
            .collect()
    }
}

/// What has come of one stretch between two crossings.
#[derive(Clone, Copy, Default)]
struct Stretch {
    /// Cubic metres a second that went through it, all ages together, and what
    /// still does.
    ever: f64,
    now: f64,
    /// Years that it was in use.
    years: f64,
}

/// Digs on from the lowest end of what is there, down to the water.
pub(crate) fn delve(planet: &Planet, from: &From, knots: &mut Vec<Knot>) -> Vec<Hall> {
    let mut lot = Lot(from.seed ^ 0xde1e);
    let pull = planet.pull();
    // Where the water wants to go: the lowest land about.
    let spring = (0..48u32)
        .map(|k| {
            let heading = f64::from(k % 16) * std::f64::consts::TAU / 16.0;
            let far = [700.0, 1600.0, 3200.0][k as usize / 16];
            ((from.ground)(way_of(heading) * far) / far.sqrt(), heading)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(0.0, |s| s.1);
    // From the lowest place that has rock enough over it.
    let Some(start) = (0..knots.len())
        .filter(|k| {
            let k = &knots[*k];
            k.way > 32.0 && (from.ground)(k.at) - k.at.z - k.high > 8.0
        })
        .min_by(|a, b| knots[*a].at.z.total_cmp(&knots[*b].at.z))
    else {
        return Vec::new();
    };
    // What rain sinks in over some square kilometres of country.
    let catches = libm::exp(lot.between(-0.7, 1.6));
    let flow = 0.04 * catches * from.rain.max(0.05);
    let mut k = start;
    while k != 0 {
        let (deep, banks) = stream(flow, 0.10, knots[k].half, pull);
        (knots[k].flow, knots[k].bed, knots[k].banks) = (flow, deep, banks);
        k = knots[k].from;
    }
    let mut net = Net::new(planet, from, &mut lot);
    let mouth = {
        let mut c = net.nearest(knots[start].at - DVec3::Z * 0.7 * TALL);
        while !net.within(c) {
            c[2] += 1;
            if c[2] as usize >= net.rocks.len() {
                return Vec::new();
            }
        }
        c
    };
    // The sinks: the mouth, and hollows in the ground about it.
    let mut sinks = vec![(mouth, flow)];
    for _ in 0..4 + (lot.next() * 7.0) as usize {
        let far = WIDE * f64::from(REACH) * 0.85 * lot.next().sqrt();
        let p = way_of(lot.between(0.0, std::f64::consts::TAU)) * far;
        let mut c = net.nearest(p.with_z((from.ground)(p) - 40.0));
        for _ in 0..6 {
            if net.within(c) {
                break;
            }
            c[2] += 1;
        }
        if net.within(c) {
            sinks.push((c, flow * libm::exp(lot.between(-1.8, 0.8))));
        }
    }
    // The ages: the water stood high, then lower, then as now.
    let down = -from.table;
    let ages = (1.0 + down / 330.0 + lot.next()).min(5.0) as usize;
    let mut stretches: HashMap<(Cross, Cross), Stretch> = HashMap::new();
    let mut order: Vec<(Cross, Cross)> = Vec::new();
    for age in 0..ages {
        let part = (age as f64 + 1.0) / ages as f64;
        net.table = if age + 1 == ages {
            from.table
        } else {
            from.table * part * lot.between(0.86, 1.1)
        };
        let years = from.years * lot.between(0.6, 1.6);
        // Springs come out a little to this side or that at each age.
        let aim = spring + lot.between(-1.3, 1.3) * if age + 1 == ages { 0.3 } else { 1.0 };
        let round = WIDE * f64::from(REACH) * 0.82;
        // (Not right under where it has come down to: the water in the ground
        // leads it through the mountain before it lets it out.)
        let low = net
            .open
            .keys()
            .max_by_key(|c| (c[2], c[0], c[1]))
            .map_or(DVec3::ZERO, |c| net.at(*c).with_z(0.0));
        let aim = [0.0, 0.9, -0.9, 1.8, -1.8]
            .into_iter()
            .map(|by| aim + by)
            .find(|a| (way_of(*a) * round).distance(low) > 0.95 * round)
            .unwrap_or(aim + std::f64::consts::PI);
        let out = way_of(aim) * round;
        let mut end = net.nearest(out.with_z(net.table));
        for _ in 0..REACH {
            if net.within(end) {
                break;
            }
            // (Where the land falls away it comes out sooner.)
            let p = net.at(end) * DVec3::new(0.9, 0.9, 1.0);
            end = net.nearest(p.with_z(net.table));
        }
        if !net.within(end) {
            continue;
        }
        for s in stretches.values_mut() {
            s.now = 0.0;
        }
        // (Those farthest from the spring have had the longest to grow.)
        let mut lot_two = Lot(mix(from.seed ^ age as u64));
        let some: Vec<_> = sinks
            .iter()
            .enumerate()
            .filter(|(k, _)| *k == 0 || lot.next() < 0.62)
            .map(|(_, s)| *s)
            // And out of the galleries that the last age has left, water
            // finds new cracks down.
            .chain((0..if age > 0 { 2 + ages } else { 0 }).filter_map(|_| {
                let low = net.open.keys().map(|c| c[2]).max()?;
                let mut old: Vec<Cross> = net
                    .open
                    .keys()
                    .copied()
                    .filter(|c| c[2] + 4 >= low)
                    .collect();
                old.sort_unstable();
                let which = (lot_two.next() * old.len() as f64) as usize;
                Some((old[which], flow * lot_two.between(0.15, 0.7)))
            }))
            .collect();
        let starts: Vec<Cross> = some.iter().map(|s| s.0).collect();
        let found = net.ways(&starts, end, 1.0, i32::MAX);
        for ((_, flow), way) in some.into_iter().zip(found) {
            let Some(way) = way else {
                continue;
            };
            for w in way.windows(2) {
                let key = (w[0], w[1]);
                let s = stretches.entry(key).or_insert_with(|| {
                    order.push(key);
                    Stretch::default()
                });
                s.ever += flow;
                s.now += flow;
                s.years += years;
            }
            for c in way {
                *net.open.entry(c).or_default() += 1;
            }
        }
        // Floods press through what lies between two ways.
        let mut known: Vec<Cross> = net.open.keys().copied().collect();
        known.sort_unstable();
        for _ in 0..(3.0 + 6.0 * from.rain + down / 110.0) as usize {
            let a = known[(lot.next() * known.len() as f64) as usize];
            let near: Vec<Cross> = known
                .iter()
                .copied()
                .filter(|b| {
                    let far = net.at(a).distance(net.at(*b));
                    b[2] >= a[2] && b[2] - a[2] < 5 && (75.0..190.0).contains(&far)
                })
                .collect();
            if near.is_empty() {
                continue;
            }
            let b = near[(lot.next() * near.len() as f64) as usize];
            let Some(way) = net.ways(&[a], b, 5.0, 7).remove(0) else {
                continue;
            };
            if way.len() > 14 {
                continue;
            }
            for w in way.windows(2) {
                let key = (w[0], w[1]);
                if stretches.contains_key(&(w[1], w[0])) {
                    continue;
                }
                let s = stretches.entry(key).or_insert_with(|| {
                    order.push(key);
                    Stretch::default()
                });
                s.ever += 0.10 * flow;
                s.years += 0.5 * years;
            }
            for c in way {
                *net.open.entry(c).or_default() += 1;
            }
        }
    }
    // ---- From the net to what is open: from the mouth on, so that every
    // stretch hangs on one that is there.
    let mut hangs: HashMap<Cross, Vec<(Cross, Cross)>> = HashMap::new();
    for key in &order {
        hangs.entry(key.0).or_default().push(*key);
        hangs.entry(key.1).or_default().push(*key);
    }
    let first = knots[start];
    let begin = dig(
        &net,
        knots,
        start,
        net.at(mouth),
        &Stretch {
            ever: flow,
            now: flow,
            years: 2.0 * from.years,
        },
        &mut lot,
        pull,
        first.at.z,
    );
    let mut there: HashMap<Cross, usize> = HashMap::from([(mouth, begin)]);
    let mut done: std::collections::HashSet<(Cross, Cross)> = Default::default();
    let mut queue = std::collections::VecDeque::from([mouth]);
    while let Some(c) = queue.pop_front() {
        let mut ways = hangs.get(&c).cloned().unwrap_or_default();
        ways.sort_by(|a, b| stretches[b].now.total_cmp(&stretches[a].now));
        for key in ways {
            if !done.insert(key) || knots.len() > MOST {
                continue;
            }
            let other = if key.0 == c { key.1 } else { key.0 };
            let s = stretches[&key];
            let end = dig(
                &net,
                knots,
                there[&c],
                net.at(other),
                &s,
                &mut lot,
                pull,
                0.0,
            );
            if let std::collections::hash_map::Entry::Vacant(v) = there.entry(other) {
                v.insert(end);
                // (Where water runs first, then the rest.)
                if s.now > 0.0 {
                    queue.push_front(other);
                } else {
                    queue.push_back(other);
                }
            }
        }
    }
    // Side shafts come up under slopes: none of them out of the ground. (What
    // did has fallen in, and is a hollow in the ground above.)
    for k in &mut knots[1..] {
        if k.way < 24.0 {
            continue;
        }
        const CRUST: f64 = 3.0;
        let over = (from.ground)(k.at) - k.at.z;
        k.high = k.high.min((over - CRUST).max(0.8));
        k.at.z = k.at.z.min((from.ground)(k.at) - CRUST - k.high);
    }
    // ---- Rooms, where ways meet and beds have come down between them.
    let mut halls = Vec::new();
    let mut places: Vec<(Cross, usize)> = there.into_iter().collect();
    places.sort_unstable();
    let deep_most = (down / 1100.0).clamp(0.0, 1.6);
    let mut lakes = 0;
    for (c, k) in places {
        let ways = hangs.get(&c).map_or(0, Vec::len);
        let k = knots[k];
        let deep = (-k.at.z / 1100.0).clamp(0.0, 1.6);
        let meets = ways.saturating_sub(2) as f64;
        let low = k.at.z < from.table + 0.9 * TALL;
        let low = low && k.flow > 0.0;
        // Where the water first comes to the water, and at the end of its way,
        // it has worked longest.
        let likely = if low && lakes < 3 {
            0.75
        } else {
            0.03 + 0.26 * meets + if low { 0.16 } else { 0.0 }
        };
        if -k.at.z < 45.0 || lot.next() > likely {
            continue;
        }
        let wish = (6.0 + 27.0 * deep)
            * libm::exp(lot.between(-0.6, 0.75))
            * if low { 1.0 + 0.7 * deep_most } else { 1.0 };
        let lake = if k.at.z < from.table + 0.9 * TALL && k.flow > 0.0 && lakes < 9 {
            lakes += 1;
            2.0 + 0.10 * wish
        } else {
            0.0
        };
        let hard = net.beds.at(from.base + k.at.z).hard;
        let own = room(
            from,
            net.beds.fold,
            &k,
            wish,
            hard.max(0.45),
            lake,
            &mut lot,
            pull,
        );
        halls.extend(own);
    }
    // Where the builders fled when the moon broke: dry, over every flood,
    // neither cold nor hot, with rock enough over it for what fell; and no
    // other room so close that the two are one.
    let mut ruins = 0;
    for k in 0..halls.len() {
        let h: Hall = halls[k];
        let fits = h.lake <= 0.0
            && h.flow <= 0.0
            && h.half > 13.0
            && h.high > 8.0
            && h.at.z > from.table + 40.0
            && h.at.z < -50.0
            && (5.0..30.0).contains(&(from.warmth - 0.65 * h.at.z * net.warms));
        let alone = || {
            halls.iter().enumerate().all(|(n, o)| {
                n == k
                    || (o.at.z - h.at.z).abs() > h.high.max(o.high) + 6.0
                    || (o.at - h.at).with_z(0.0).length() > 0.7 * (h.half + o.half)
            })
        };
        if ruins < 2 && fits && alone() && lot.next() < 0.45 {
            ruins += 1;
            halls[k].shape.hewn = true;
        }
    }
    halls
}

/// Opens one stretch, from a knot to a place: over the water it runs along
/// first and then falls; in the water it goes as it will. Gives its last knot.
#[allow(clippy::too_many_arguments)]
fn dig(
    net: &Net,
    knots: &mut Vec<Knot>,
    start: usize,
    to: DVec3,
    s: &Stretch,
    lot: &mut Lot,
    pull: crate::gravity::Pull,
    _from: f64,
) -> usize {
    let a = knots[start];
    let off = to - a.at;
    let level = off.x.hypot(off.y);
    let rock = net.beds.at(net.from.base + 0.5 * (a.at.z + to.z));
    let lime = match rock.kind {
        Kind::Limestone => 1.0,
        Kind::Sandstone => 0.30,
        _ => 0.12,
    };
    let warmth = net.from.warmth - a.at.z.min(0.0) * net.warms;
    let opens = |slope: f64| {
        water_opens(s.ever, slope, warmth, rock.hard, lime, s.years, pull)
            * libm::exp(0.55 * crate::noise::value(a.at / 60.0, net.seed ^ 0x51))
    };
    let falls = -off.z;
    let well = falls > 7.0 && falls > 0.55 * level;
    let climbs = falls < -7.0 && -falls > 0.55 * level;
    let lean = if well {
        0.16
    } else {
        (falls / level.max(1.0)).abs().max(LEANS)
    };
    let half = (0.85 * opens(lean)).clamp(0.85, 8.0);
    // Over the water it cuts down: narrow and high. In it, round.
    let dry = a.at.z > net.from.table + 0.6 * TALL;
    let high = half
        * if dry {
            lot.between(2.0, 4.6)
        } else {
            lot.between(1.2, 1.7)
        };
    let mut last = start;
    // ---- Along, and never straight: it takes up the small cracks.
    let runs = if well { 0.16 * level } else { falls };
    let foot = DVec3::new(to.x, to.y, a.at.z - if climbs { 0.0 } else { runs });
    let steps = (level / 5.0).ceil() as usize;
    if level > 2.0 {
        let along = (foot - a.at).with_z(0.0).normalize_or(DVec3::X);
        let side = DVec3::new(along.y, -along.x, 0.0);
        let bows = 0.20 * level;
        let seed = net.seed ^ (start as u64) << 20;
        for step in 1..=steps {
            let t = step as f64 / steps as f64;
            let p = a.at + (foot - a.at) * t;
            let held = (std::f64::consts::PI * t).sin();
            let bow = held
                * bows
                * (crate::noise::value(p / 26.0, seed) * 1.5
                    + 0.7 * crate::noise::value(p / 11.0, seed ^ 7));
            let dips = if dry {
                0.0
            } else {
                held * 0.10 * level * crate::noise::value(p / 19.0, seed ^ 3)
            };
            let at = p + side * bow + DVec3::Z * dips;
            let k = knots[last];
            let swell = libm::exp(0.55 * crate::noise::value(at / 17.0, seed ^ 9));
            let mut own = Knot::new(
                at,
                half * swell,
                high * swell.sqrt(),
                k.way + k.at.distance(at),
                last,
            );
            if s.now > 0.0 {
                own.flow = s.now;
                (own.bed, own.banks) = stream(s.now, lean, own.half, pull);
            }
            knots.push(own);
            last = knots.len() - 1;
        }
    }
    // ---- And down, or up to where another falls in.
    let left = knots[last].at.z - to.z;
    if (well || climbs) && left.abs() > 3.0 {
        let round = (1.1 * opens(1.0)).clamp(1.1, 12.0);
        let parts = (left.abs() / 30.0).ceil() as usize;
        for part in 1..=parts {
            let above = knots[last];
            let end = part == parts;
            let mut own = Knot::new(
                above.at.with_z(above.at.z - left / parts as f64),
                round
                    * if end && well {
                        lot.between(1.1, 1.6)
                    } else {
                        1.0
                    },
                4.0 + round,
                above.way + left.abs() / parts as f64,
                last,
            );
            own.shaft = true;
            if s.now > 0.0 {
                own.flow = s.now;
                if end && well {
                    // What falls digs itself a pool.
                    own.bed = (0.3 + 0.035 * left).min(3.5);
                }
                own.banks = 0.62 * own.half;
            }
            knots.push(own);
            last = knots.len() - 1;
        }
    }
    last
}

impl crate::caves::Cave {
    /// Metres that the water stands over its usual height at the foot of the
    /// cave, when so many times as much comes down as on most days.
    ///
    /// What comes down must go out by the drowned way to the spring, and that
    /// is as wide as it is. The more it has to carry the harder the
    /// water must be pushed, and what pushes it is its own height: so it backs
    /// up in the wells, by the square of what comes (Darcy and Weisbach). In
    /// Krubera it has stood 228 m over its lowest pool.
    ///
    /// Left out: that it takes hours to fill, and that air is shut in.
    pub fn floods(&self, times: f64, pull: crate::gravity::Pull) -> f64 {
        // How rough a cave is to water that fills it, and how far it is from
        // the last lake to the spring: ways that no one has seen the end of.
        const ROUGH: f64 = 0.06;
        const OUT: f64 = 600.0;
        // Water makes its way out as wide as it needs it in the high water of
        // every year, some eight times what runs on most days, at a metre a
        // second or so. What comes once in a lifetime has to go through that
        // too.
        const YEARLY: f64 = 8.0;
        let foot = self.foot();
        let flow = self.knots.iter().map(|k| k.flow).fold(0.004, f64::max);
        let through = YEARLY * flow;
        let wide = (through * 4.0 / std::f64::consts::PI).sqrt();
        let fast = flow * times / through;
        let up = ROUGH * OUT / wide * fast * fast / (2.0 * pull.get());
        up.min(0.9 * -foot)
    }

    /// Whether a place lies under one of its lakes.
    pub fn under_water(&self, p: DVec3) -> bool {
        self.halls.iter().any(|h| {
            h.lake > 0.0
                && p.z < h.level + 0.05
                && p.z > h.at.z - h.lake - 6.0
                && (p - h.at).with_z(0.0).length() < h.half
        })
    }

    /// Good places to stand in a room, each with how high over the middle of
    /// its floor it lies: on what fell, on old floors, on the shelves along
    /// its walls. With room for one's head, and somewhat to see.
    pub fn stands(&self, hall: usize) -> Vec<(DVec3, f64)> {
        let h = &self.halls[hall];
        let (up, _) = h.shape.reaches(h);
        let mut all = Vec::new();
        for k in 0..60u32 {
            let turn = f64::from(k) * 2.399_963;
            let far = h.half * (0.30 + 0.52 * f64::from(k % 12) / 11.0);
            let flat = h.at + DVec3::new(turn.cos(), turn.sin(), 0.0) * far;
            // From the roof down: the topmost floor with air over it.
            let mut open = 0.0;
            let mut z = 0.8 * up;
            while z > -h.lake - 2.0 {
                if self.air(flat + DVec3::Z * z).free > 0.0 {
                    open += 0.5;
                } else if open > 4.0 {
                    let place = flat + DVec3::Z * (z + 0.5);
                    // With the room before one, and not down a chimney.
                    let eye = place + DVec3::Z * 1.7;
                    let to = h.at + DVec3::Z * 0.35 * h.high;
                    let open = (1..12).all(|k| {
                        let on = eye.lerp(to, f64::from(k) / 14.0);
                        self.air(on).free > 0.8
                    });
                    if open && z < 0.65 * h.high && !self.under_water(place) {
                        all.push((place, z + 0.5));
                    }
                    if z < 0.65 * h.high {
                        break;
                    }
                } else {
                    open = 0.0;
                }
                z -= 0.5;
            }
        }
        all
    }

    /// Whether a place lies in the open of a great room.
    pub(crate) fn in_hall(&self, p: DVec3) -> bool {
        self.halls.iter().any(|h| {
            (p - h.at).with_z(0.0).length() < 1.1 * h.half && {
                let (up, down) = h.shape.reaches(h);
                (-down..up).contains(&(p.z - h.at.z)) && h.shape.free(h, p - h.at).0 > 0.0
            }
        })
    }

    /// Whether a floor is that of a lake: a stream that comes there is over.
    pub(crate) fn in_lake(&self, floor: DVec3) -> bool {
        // (The way in may lie some metres over it: there it drips in.)
        self.halls.iter().any(|h| {
            let off = floor - h.at;
            h.lake > 0.0
                && off.x.hypot(off.y) < 0.95 * h.half
                && off.z < 0.8 * h.high
                && off.z > -h.lake - 6.0
        })
    }

    /// How high its lowest standing water lies, from the mouth.
    pub fn foot(&self) -> f64 {
        self.knots
            .iter()
            .map(|k| k.at.z)
            .fold(0.0, f64::min)
            .max(self.table)
    }

    /// How warm the rock is at a place, in degrees, the year round.
    pub fn warmth(&self, planet: &Planet, p: DVec3, flow: f64) -> f64 {
        let up = self.origin.normalize();
        let mean =
            f64::from(crate::biome::climate(up.as_vec3(), self.base as f32, planet.pull()).warmth);
        let deep = (-p.z).max(0.0);
        let rock = planet.warmth_below(up, mean, deep);
        let water = mean + planet.pull().get() * deep / 4186.0;
        rock + (water - rock) * self.washed(flow)
    }

    /// How much of the rock's heat water carries off, from 0 to 1, where so
    /// much of it runs. (Where none does, some of the cool still comes over
    /// from where it does.)
    pub fn washed(&self, flow: f64) -> f64 {
        if flow > 0.0 {
            flow / (flow + 0.004)
        } else if !self.deep {
            0.0
        } else {
            0.35
        }
    }

    /// Rooms where people could live: over the greatest floods, with water
    /// that stands near by, room to stand, and neither too cold nor too hot.
    /// Each with what speaks for it, the best first.
    pub fn homes(&self, planet: &Planet) -> Vec<(usize, f64)> {
        let high = self.foot() + self.floods(60.0, planet.pull());
        let mut all: Vec<(usize, f64)> = self
            .halls
            .iter()
            .enumerate()
            .filter(|(_, h)| h.half > 7.0 && h.lake <= 0.0 && h.at.z > high + 4.0)
            // (Nor where a stream runs through that swells.)
            .filter(|(_, h)| h.flow < 0.02)
            .filter_map(|(n, h)| {
                let warm = self.warmth(planet, h.at, h.flow);
                let water = self
                    .knots
                    .iter()
                    .filter(|k| k.bed > 0.0 && !k.shaft)
                    .map(|k| k.at.distance(h.at))
                    .fold(f64::MAX, f64::min);
                ((3.0..32.0).contains(&warm) && water < 260.0).then(|| {
                    let mild = 1.0 - ((warm - 18.0) / 16.0).abs().min(1.0);
                    (n, h.half.min(40.0) / 40.0 + mild + 1.0 - water / 260.0)
                })
            })
            .collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        all
    }
}

/// Metres deep and half as wide as a stream lies in its bed.
fn stream(flow: f64, lean: f64, half: f64, pull: crate::gravity::Pull) -> (f64, f64) {
    let wide = (1.6 * flow.max(1.0e-4).powf(0.4)).clamp(0.35, 1.3 * half);
    let one = pull.rushes(1.0, lean.max(0.002));
    let deep = (flow / (wide * one)).powf(2.0 / 3.0);
    // (Its bed is cut for more than runs in it now.)
    ((2.0 * deep + 0.10).clamp(0.14, 2.5), 0.5 * wide)
}

/// A room on a knot, as wide as its roof can be.
#[allow(clippy::too_many_arguments)]
fn room(
    from: &From,
    fold: f64,
    k: &Knot,
    wish: f64,
    hard: f64,
    lake: f64,
    lot: &mut Lot,
    pull: crate::gravity::Pull,
) -> Option<Hall> {
    let _ = (from.place)(k.at);
    let high = wish * lot.between(0.55, 0.95);
    let over = (from.ground)(k.at) - k.at.z - high;
    if over < 10.0 {
        return None;
    }
    // (Not all the rock over it bears as one: some beds together do.)
    let half = widest_roof(wish, over.min(12.0 + 0.10 * over), hard, 0.4, pull);
    if half < 5.0 {
        return None;
    }
    let high = high.min(1.5 * half);
    // (Its floor lies where the way comes in; a lake lies as high as the water.)
    // (All its lakes stand at one height: they are one water.)
    let at = if lake > 0.0 {
        k.at.with_z(from.table + 0.25)
    } else {
        k.at
    };
    let mut hall = Hall {
        at,
        half,
        high,
        lake,
        level: if lake > 0.0 { from.table } else { f64::MIN },
        way: k.way,
        // (All that sinks into the cave comes by here on its way out, whatever
        // runs in by this one passage: so a lake is cool, however deep.)
        flow: if lake > 0.0 { k.flow.max(0.03) } else { k.flow },
        shape: Default::default(),
    };
    let over = (from.ground)(at) - at.z - high;
    hall.shape =
        crate::chamber::Chamber::new(&hall, from.base + fold, over, (lot.next() * 1.0e15) as u64);
    Some(hall)
}
