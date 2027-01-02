//! The way from a great bird's lair into the cave that it is by.
//!
//! The owner, of the lair: "it can link into cave networks but doesn't
//! necessarily have to all of the time. give it a 45% chance". Where a lair is
//! by a cave (`walls/lair.rs`), rock lies between them, up to more than a
//! kilometre of it, and one of them stands high over the other.
//!
//! **What made it.** Two openings at different heights: air is drawn from one
//! to the other through every crack, warm out of the upper one in winter, cold
//! out of the lower one in summer, and water takes the same cracks. So it is
//! opened like the rest of the cave, by the cave's own hand, and goes on in
//! its measure; but it is nowhere so narrow as the narrowest caves are.
//!
//! **Where it runs.** Never steeper than four metres in ten; never close under
//! the ground, under water, through a piece of cliff, through the cave's mouth
//! or through another passage. Where it must climb more than the way is long, it
//! winds. It is looked for from the lair until it meets a passage.
//!
//! **Where it ends.** At the back of the piece of cliff that holds the lair:
//! see [`WayIn`]. The rock of that piece, between there and the lair, belongs
//! to the walls, and they must open it.
//!
//! **Why it is not laid with the cave.** A lair asks for the caves near by. If
//! a cave asked for the lairs, each would wait for the other. So a cave is
//! first found without it, and whoever shows caves or walks in them asks
//! [`Planet::caves_and_ways`].

use super::*;
use crate::walls::Wall;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

/// Metres between the places that are tried, and between their heights.
const ACROSS: f64 = 10.0;
const UP: f64 = 2.0;
/// Metres about a cave's mouth within which its lair is.
const REACH: f64 = 1600.0;
/// Places tried before it is given up.
const MOST: usize = 600_000;
/// How much the way still to go counts beside the way gone: somewhat over what
/// a metre costs on the whole, or all the country would be tried.
const EAGER: f64 = 1.8;
/// Metres of rock that must be over its roof, with what that may rise; and
/// where it comes into a cave that itself lies close under the ground.
const OVER: f64 = 8.0;
const OVER_AT_LAST: f64 = 1.5;

/// The eight ways to go on, each an eighth of a circle from the last.
const WAYS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// Where a way comes to the back of the cliff that holds a lair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WayIn {
    /// The piece of cliff.
    pub wall: PatchId,
    /// From the planet's centre: the middle of the way's floor where it ends,
    /// right behind the piece; and of the lair's floor at its far end. The
    /// rock between them is the walls' to open.
    pub from: DVec3,
    pub to: DVec3,
    /// Metres: half as wide as the way is there, and how high.
    pub half: f64,
    pub high: f64,
}

impl Planet {
    /// The caves whose squares come within so many metres of a place, each
    /// with the way to a lair, if it has one.
    pub fn caves_and_ways(&self, direction: DVec3, reach: f64) -> Vec<Arc<Cave>> {
        (self.caves_near(direction, reach).into_iter())
            .map(|cave| self.with_way(&cave).unwrap_or(cave))
            .collect()
    }

    /// A cave with the ways to the lairs that are by it; nothing if none is.
    pub fn with_way(&self, cave: &Cave) -> Option<Arc<Cave>> {
        cave.with_way
            .get_or_init(|| {
                let up = crate::cube::unit(cave.origin);
                let mut own: Option<Cave> = None;
                let mut walls = self.cliffs_near(up, REACH);
                walls.sort_by_key(|w| (w.id.face as u8, w.id.x, w.id.y));
                for wall in &walls {
                    let by = (*self.lair_by(wall.id))
                        .as_ref()
                        .is_some_and(|l| l.wall == wall.id && l.cave == Some(cave.id));
                    if by && let Some(with) = self.way_to(own.as_ref().unwrap_or(cave), wall) {
                        own = Some(with);
                    }
                }
                own.map(Arc::new)
            })
            .clone()
    }

    /// Where a way comes to a wall's lair, and where in the lair it is to
    /// come out.
    fn way_in(&self, wall: &Wall, half: f64, high: f64) -> Option<WayIn> {
        let hole = self.lair_in(wall)?;
        let (nest, _) = self.lair_nest(wall)?;
        let mouth = self.place_of(wall, &hole);
        let tall = nest.length();
        let lies = |along: f64, out: f64| {
            let at = wall.corner + (wall.ways[0] * along + wall.ways[1] * out) * wall.cell;
            crate::cube::unit(at) * tall
        };
        // Its far end: straight in from its mouth, and as far aside as it turns.
        let c = wall.cells(mouth);
        let along = c[0] + hole.turns / wall.cell;
        Some(WayIn {
            wall: wall.id,
            from: lies(along, -(half + 1.0) / wall.cell),
            to: lies(along, c[1] - 0.92 * hole.deep / wall.cell),
            half,
            high,
        })
    }

    /// The cave with a way from one of its passages to the lair in a wall.
    fn way_to(&self, cave: &Cave, wall: &Wall) -> Option<Cave> {
        let half = (0.85 * cave.bore).clamp(0.9, 2.2);
        let high = 1.1 + 1.1 * half;
        let way_in = self.way_in(wall, half, high)?;
        let start = cave.local(way_in.from);
        let place = |p: DVec3| {
            let at = cave.origin + cave.ways[0] * p.x + cave.ways[1] * p.y;
            crate::cube::unit(at)
        };
        // Where it may come into the cave: dry passages, well in.
        let hands = |p: DVec3| {
            (cave.halls.iter())
                .any(|h| h.shape.hewn && h.at.truncate().distance(p.truncate()) < h.half + 12.0)
        };
        let far = |a: DVec3, b: DVec3| {
            let off = a - b;
            off.truncate()
                .length()
                .max(off.z.abs() / (2.0 * UP / ACROSS))
        };
        let mut ends: Vec<usize> = (1..cave.knots.len())
            .filter(|k| {
                let k = &cave.knots[*k];
                k.way > 45.0 && !k.shaft && k.flow <= 0.0 && !hands(k.at)
            })
            .collect();
        ends.sort_by(|a, b| {
            far(cave.knots[*a].at, start).total_cmp(&far(cave.knots[*b].at, start))
        });
        ends.truncate(16);
        let left =
            |p: DVec3| (ends.iter().map(|k| far(cave.knots[*k].at, p))).fold(f64::MAX, f64::min);
        if ends.is_empty() {
            return None;
        }

        // How high it may lie at most under a place of the ground, or not at all.
        let cliffs = self.cliffs_near(place(start * 0.5), 1.3 * REACH);
        let mut lids: HashMap<(i32, i32), f64> = HashMap::new();
        let mut lid = |x: i32, y: i32, p: DVec3| {
            *lids.entry((x, y)).or_insert_with(|| {
                let to = place(p);
                let (ground, water) = self.ground_and_water(to, 4.0);
                // (And as low as it is anywhere on the way to the next place.)
                let ground = (WAYS.iter())
                    .map(|(x, y)| {
                        let off = DVec3::new(f64::from(*x), f64::from(*y), 0.0);
                        self.height(place(p + off * 0.5 * ACROSS), 2.0).value
                    })
                    .fold(ground.value, f64::min);
                let at = to * (self.radius + ground);
                if water.is_some_and(|w| w.deep > -3.0) || cliffs.iter().any(|w| w.near(at)) {
                    return f64::MIN;
                }
                ground - cave.base - high
            })
        };
        let long = TILE as f64 * cave.cell;
        let by_mouth = |p: DVec3| {
            let wide = half + 6.0;
            (0..3).all(|d| {
                let from = -MOUTH[d] * long;
                (from - wide..from + long + wide).contains(&p[d])
            })
        };

        // The shortest way, by steps that turn no more than an eighth of a
        // circle: so where it must climb steeply it goes round and round.
        type At = (i32, i32, i32, u8);
        let lies = |a: &At| {
            start
                + DVec3::new(
                    f64::from(a.0) * ACROSS,
                    f64::from(a.1) * ACROSS,
                    f64::from(a.2) * UP,
                )
        };
        // (Away from the wall at first.)
        let inward = -DVec3::from_array(cave.ways.map(|w| wall.ways[1].dot(w)));
        let mut open: BinaryHeap<(Reverse<u64>, At)> = BinaryHeap::new();
        let mut came: HashMap<At, (f64, At)> = HashMap::new();
        for (k, way) in WAYS.iter().enumerate() {
            let way = DVec3::new(f64::from(way.0), f64::from(way.1), 0.0).normalize();
            if way.dot(inward) > 0.6 {
                let at = (0, 0, 0, k as u8);
                came.insert(at, (0.0, at));
                open.push((Reverse((left(start) * 16.0) as u64), at));
            }
        }
        let mut done: HashSet<At> = HashSet::new();
        let mut met = None;
        while let Some((_, at)) = open.pop() {
            if !done.insert(at) {
                continue;
            }
            let p = lies(&at);
            let end = (ends.iter()).find(|k| {
                let off = p - cave.knots[**k].at;
                off.truncate().length() < 1.5 * ACROSS && off.z.abs() < 1.6 * UP
            });
            if let Some(end) = end {
                met = Some((at, *end));
                break;
            }
            if done.len() > MOST {
                break;
            }
            let so_far = came[&at].0;
            for turn in [7u8, 0, 1] {
                let k = (at.3 + turn) % 8;
                let (dx, dy) = WAYS[k as usize];
                for dz in -2..=2 {
                    let to = (at.0 + dx, at.1 + dy, at.2 + dz, k);
                    if done.contains(&to) {
                        continue;
                    }
                    let q = lies(&to);
                    let over = OVER_AT_LAST + (OVER - OVER_AT_LAST) * smooth(20.0, 70.0, left(q));
                    if q.z > lid(to.0, to.1, q) - over || cave.base + q.z < 7.0 || by_mouth(q) {
                        continue;
                    }
                    if left(q) > 25.0 && cave.air(q + DVec3::Z * 0.5 * high).free > -5.0 {
                        continue;
                    }
                    // Some rock is easier than other rock: so it winds.
                    let hard = 1.0 + 0.35 * (1.0 + crate::noise::value(q / 60.0, cave.seed ^ 31));
                    let cost = so_far + p.distance(q) * hard;
                    if came.get(&to).is_none_or(|c| c.0 > cost) {
                        came.insert(to, (cost, at));
                        open.push((Reverse(((cost + EAGER * left(q)) * 16.0) as u64), to));
                    }
                }
            }
        }
        let (mut at, end) = met?;

        // From the cave to the lair, bent a little and in steps of a cave's.
        let mut bends = vec![cave.knots[end].at];
        loop {
            let p = lies(&at);
            let before = came[&at].1;
            if before == at {
                bends.push(p);
                break;
            }
            let sway = |k: u64| crate::noise::value(p / 19.0, cave.seed ^ (32 + k));
            bends.push(p + DVec3::new(2.2 * sway(0), 2.2 * sway(1), 0.5 * sway(2)));
            at = before;
        }
        // (Where it met the cave it may stand nearly over it: it comes in from
        // farther off, no steeper than elsewhere.)
        while bends.len() > 2 && {
            let off = bends[1] - bends[0];
            let run = off.truncate().length();
            run < 6.0 || off.z.abs() > 0.45 * run
        } {
            bends.remove(1);
        }
        let mut with = cave.clone();
        with.with_way = Default::default();
        let first = with.knots.len();
        let mut last = end;
        for i in 1..bends.len() {
            let b = |k: usize| bends[k.min(bends.len() - 1)];
            let (p0, p1, p2, p3) = (b(i.max(2) - 2), b(i - 1), b(i), b(i + 1));
            let steps = (p1.distance(p2) / STEP).round().max(1.0) as usize;
            for s in 1..=steps {
                let t = s as f64 / steps as f64;
                let p = 0.5
                    * (2.0 * p1
                        + (p2 - p0) * t
                        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
                        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t);
                let p = p.with_z(p1.z + (p2.z - p1.z) * t);
                let swell = 1.0 + 0.30 * crate::noise::value(p / 23.0, cave.seed ^ 35);
                let way = with.knots[last].way + with.knots[last].at.distance(p);
                let knot = Knot::new(p, half * swell, high * (0.6 + 0.4 * swell), way, last);
                with.knots.push(knot);
                last = with.knots.len() - 1;
            }
        }
        // (Rock over all of it, or there is none: a bend may cut a corner.)
        let bare = with.knots[first..].iter().any(|k| {
            let ground = self.height(place(k.at), 2.0).value - cave.base;
            ground - k.at.z - k.high < 1.0
        });
        if bare {
            return None;
        }
        with.knots[last].half = half;
        with.knots[last].high = high;
        with.ways_in.push(way_in);
        with.grown_from(first);
        Some(with)
    }
}

impl Cave {
    /// Makes room for the knots from one on, which it was found without.
    fn grown_from(&mut self, first: usize) {
        self.index = Self::indexed(&self.knots);
        let long = TILE as f64 * self.cell;
        let mut had: HashSet<[i32; 3]> = self.tiles.iter().copied().collect();
        for k in first..self.knots.len() {
            let (a, b) = Self::around(&self.knots, k);
            // (Tiles of a narrow cave are small: only where there is air.)
            let (one, two) = (&self.knots[k], &self.knots[self.knots[k].from]);
            let (half, high) = (one.half.max(two.half) + 0.9, one.high.max(two.high));
            let wide = DVec3::new(half, half, 0.9);
            let least = one.at.min(two.at) - wide;
            let most = one.at.max(two.at) + wide + DVec3::Z * (high + (0.9 * high).min(4.0));
            let of = |v: DVec3| -> [i32; 3] {
                std::array::from_fn(|d| (v[d] / long + MOUTH[d]).floor() as i32)
            };
            let (from, to) = (of(least), of(most));
            for x in from[0]..=to[0] {
                for y in from[1]..=to[1] {
                    for z in from[2]..=to[2] {
                        if had.insert([x, y, z]) {
                            self.tiles.push([x, y, z]);
                        }
                    }
                }
            }
            self.low = self.low.min(a);
            // Whoever stands over it is near it as well.
            self.top = self.top.max(b + DVec3::Z * 60.0);
        }
        self.tiles.truncate(80 * NAMES);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lairs by a cave are found, and from each a way leads into its cave that
    /// one can go: no step too steep, rock over all of it, and air from its
    /// one end to the other.
    #[test]
    fn a_way_leads_from_a_lair_into_its_cave() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let mut seen = HashSet::new();
        let (mut by, mut dug) = (0, 0);
        for k in 0..60_000u32 {
            let y = 0.95 - 1.9 * (f64::from(k) + 0.5) / 60_000.0;
            let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
            let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
            if planet.unwatered(to, 400.0).value < crate::walls::lair::HIGH {
                continue;
            }
            let id = PatchId::containing(to, 13);
            if !seen.insert((id.face as u8, id.x / 3, id.y / 3)) {
                continue;
            }
            let Some(lair) = (*planet.lair_by(id)).clone() else {
                continue;
            };
            let Some(cave) = lair.cave.and_then(|c| planet.cave_in(c)) else {
                continue;
            };
            by += 1;
            let began = std::time::Instant::now();
            let with = planet.with_way(&cave);
            let took = began.elapsed().as_secs_f64();
            let wall = planet.wall_in(lair.wall).expect("its wall");
            let (from, _) = planet.lair_to_cave(&wall).expect("its cave");
            let Some(with) = with else {
                println!(
                    "{}: no way, {:.0} m off, {took:.1} s",
                    cave.name(),
                    from.distance(cave.origin)
                );
                continue;
            };
            dug += 1;
            // What was there is there still, under the same names.
            assert_eq!(with.knots[..cave.knots.len()], cave.knots[..]);
            assert_eq!(with.tiles[..cave.tiles.len()], cave.tiles[..]);
            assert_eq!(with.id, cave.id);
            let new = &with.knots[cave.knots.len()..];
            let long: f64 = (new.iter())
                .map(|k| k.at.distance(with.knots[k.from].at))
                .sum();
            let end = with.ways_in.last().expect("where it ends");
            println!(
                "{} of {:.1} m: {:.0} m off, {:.0} m up; a way of {long:.0} m, {} tiles more, {took:.1} s; at {:?}",
                cave.name(),
                2.0 * cave.bore,
                from.distance(cave.origin),
                from.length() - cave.origin.length(),
                with.tiles.len() - cave.tiles.len(),
                from.normalize()
            );
            // It ends right behind the piece of cliff, near the lair's far end.
            let last = with.world(new.last().expect("knots").at);
            assert!(last.distance(end.from) < 1.0, "{}", last.distance(end.from));
            assert!(!wall.near(end.from));
            let left = end.from.distance(end.to);
            println!("  {left:.0} m of the cliff's rock between it and the lair");
            assert!(left < 90.0);
            for k in new {
                let before = with.knots[k.from].at;
                let run = (k.at - before).truncate().length();
                let steep = (k.at.z - before.z).abs() / run.max(0.1);
                assert!(steep < 0.75, "steep: {steep:.2}");
                let pos = with.world(k.at);
                let ground = planet.height(pos.normalize(), 2.0).value;
                let over = ground - with.base - k.at.z - k.high;
                assert!(over > 1.0, "a roof of {over:.1} m");
                // Air a little over its floor, and half way to the last.
                for p in [k.at, k.at.midpoint(before)] {
                    let free = with.air(p + DVec3::Z * 0.45 * k.high).free;
                    assert!(free > 0.0, "closed: {free:.2} at {p:.1}");
                }
            }
            // Its tiles hold all of it, and the first of them has a skin.
            for k in [new.len() / 3, new.len() - 1] {
                let pos = with.world(new[k].at + DVec3::Z * 0.4);
                let tile = (0..with.tiles.len())
                    .find(|t| with.off_tile(*t, pos) <= 0.0)
                    .expect("a tile about it");
                let hewn = planet.hew(&Arc::new(with.tile(tile)), DVec3::ZERO);
                assert!(hewn.triangles.len() > 100, "nothing to be seen of it");
            }
            if by >= 24 {
                break;
            }
        }
        println!("{dug} of {by} lairs by a cave have a way into it");
        assert!(dug >= 1 && dug * 2 >= by);
    }
}
