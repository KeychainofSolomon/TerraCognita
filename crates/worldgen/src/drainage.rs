//! Where water goes.
//!
//! For the whole planet: which way every piece of land drains, how much
//! water passes through it, and where it stands as lakes. Worked out once,
//! on a grid of cells; see `docs/geology.md`.
//!
//! Nothing is simulated over time. The sea rises inland, lowest ground
//! first. Ground that it reaches over a rim higher than itself lies in a
//! hollow and is filled to that rim, so that the filled surface falls
//! towards the sea everywhere (priority flood; Barnes, Lehman and Mulla,
//! 2014). Then every cell drains to the neighbour towards which that
//! surface falls most steeply, and rain is handed downstream and added up.

use crate::cube::{Edge, Face, PatchId};
use crate::terrain::Planet;
use crate::weather::{Settings, Weather};
use glam::DVec3;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// A cell that drains nowhere: the sea.
pub const NOWHERE: u32 = u32::MAX;
/// Metres by which filled ground stands over its own to count as a lake.
pub const LAKE: f32 = 0.5;

/// The drainage of a planet. Cells are the patches of one level of the cube,
/// face after face, row after row.
pub struct Drainage {
    pub level: u8,
    /// Metres over the sea: the ground itself.
    pub height: Vec<f32>,
    /// Metres over the sea: the ground with its hollows filled to the brim,
    /// in whole millimetres. Where it stands over `height`, there is a lake.
    pub filled: Vec<f64>,
    /// The cell that each cell drains to, or [`NOWHERE`] in the sea.
    pub to: Vec<u32>,
    /// Water passing through, in cells' worth of the wettest rain.
    pub flow: Vec<f32>,
    /// Rain that fell on land, and rain that reached the sea, in the same measure.
    pub fallen: f64,
    pub arrived: f64,
    /// Cells in which a river has kept its bed through a range that rose.
    pub kept: usize,
}

/// How much of the rain that a place would have it gets, by what the wind
/// passed on its way there: `before` is how high the ground stands upwind,
/// the nearest first, and `strong`, from 0 to 1, how steadily it blows.
///
/// Air that is driven up a slope cools and rains out; each 1,200 m of climb
/// doubles the rain. Behind a range 1,500 m higher a third is left. Both are
/// stand-ins of the right size, not measured for this world. (`libm`: the rain
/// here decides how deep the ground is cut, on every computer alike.)
pub fn windward(height: f32, before: &[f32], strong: f32) -> f32 {
    let climbs = (height - before.first().copied().unwrap_or(height)).max(0.0);
    let range = before.iter().copied().fold(0.0, f32::max);
    let shadow = libm::expf(-(range - height).max(0.0) / 1400.0);
    let all = (1.0 + climbs / 1200.0).min(2.5) * shadow;
    1.0 + (all - 1.0) * strong
}

/// Metres that ground must have been raised by mountain building to count
/// as risen.
const RISEN: f32 = 250.0;
/// What a river must carry to hold its bed at all, in cells' worth of rain.
const TRUNK: f64 = 15.0;

/// Whether a river that carries so much saws through ground that rises so
/// many metres as fast as it rises. A river cuts by how much it carries and
/// how steeply it falls; what rises against it makes it steeper, until it
/// holds or is dammed. Great trunk rivers hold, small ones do not.
fn saws(carries: f64, rise: f32) -> bool {
    let km = f64::from(rise) / 1000.0;
    carries >= TRUNK + 25.0 * km * km
}

impl Drainage {
    /// Works out the drainage on the cells of a level: at level 9, 1.57
    /// million cells of about 20 km on a planet the size of Earth.
    pub fn new(planet: &Planet, level: u8) -> Self {
        Self::laid(planet, level, true)
    }

    /// `older`: whether great rivers keep their way through ranges that rose.
    fn laid(planet: &Planet, level: u8, older: bool) -> Self {
        let side = 1usize << level;
        let count = 6 * side * side;
        let id = |cell: usize| PatchId {
            face: Face::ALL[cell / (side * side)],
            level,
            x: (cell % side) as u32,
            y: (cell / side % side) as u32,
        };
        let cell_of = |id: PatchId| {
            let face = Face::ALL
                .iter()
                .position(|f| *f == id.face)
                .expect("a face of the cube");
            (face * side * side + id.y as usize * side + id.x as usize) as u32
        };
        let middle = |cell: usize| id(cell).direction(1, 1, 2);
        let spacing = std::f64::consts::FRAC_PI_2 * planet.radius / side as f64;

        // The ground and the rain, on all cores.
        let mut ground = vec![(0.0f32, 0.0f32); count];
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
        let share = count.div_ceil(workers);
        std::thread::scope(|scope| {
            for (part, cells) in ground.chunks_mut(share).enumerate() {
                let middle = &middle;
                scope.spawn(move || {
                    for (k, cell) in cells.iter_mut().enumerate() {
                        let d = middle(part * share + k);
                        let height = planet.unwatered(d, spacing).value as f32;
                        *cell = (
                            height,
                            crate::biome::climate(d.as_vec3(), height, planet.pull()).rain,
                        );
                    }
                });
            }
        });
        let height: Vec<f32> = ground.iter().map(|g| g.0).collect();

        // The wind carries the rain in: where it climbs a range it lets it
        // fall, and behind the range it has little left. (The belts of a
        // world that turns in a day as Earth's; a planet does not know its
        // own day yet. What grows does not know of this rain either: that
        // moves the biomes, and is a step of its own.)
        let weather = Weather::new(Settings {
            seed: planet.seed,
            day: 86_400.0,
            radius: planet.radius,
        });
        for cell in 0..count {
            if height[cell] < 0.0 {
                continue;
            }
            let here = middle(cell);
            let wind = weather.belt_wind(here);
            let strong = (wind.length() / crate::weather::BELT_WIND).min(1.0);
            let from = -wind.normalize_or_zero();
            let upwind = |far: f64| {
                let there = (here + from * (far / planet.radius)).normalize();
                height[cell_of(PatchId::containing(there, level)) as usize].max(0.0)
            };
            let before = [60.0e3, 110.0e3, 180.0e3, 280.0e3, 400.0e3].map(upwind);
            ground[cell].1 *= windward(height[cell], &before, strong as f32);
        }

        // The eight cells around each. Across an edge of the cube the four
        // that share a side are found by the cube's own rule; the four at
        // the corners by going on from two of those.
        let around = |cell: usize| -> [u32; 8] {
            let own = id(cell);
            let sides = Edge::ALL.map(|e| own.neighbour(e));
            let here = middle(cell);
            let at = |p: PatchId| p.direction(1, 1, 2);
            let corner = |a: usize, b: usize| {
                let beyond = (at(sides[a]) + at(sides[b]) - here).normalize();
                PatchId::containing(beyond, level)
            };
            // The order of `Edge::ALL` is low x, high x, low y, high y.
            let mut all = [
                cell_of(sides[0]),
                cell_of(sides[1]),
                cell_of(sides[2]),
                cell_of(sides[3]),
                cell_of(corner(0, 2)),
                cell_of(corner(0, 3)),
                cell_of(corner(1, 2)),
                cell_of(corner(1, 3)),
            ];
            // At a corner of the cube two of them may be the same cell, or
            // the cell itself: those count once, or not at all.
            for k in 0..8 {
                if all[k] == cell as u32 || all[..k].contains(&all[k]) {
                    all[k] = NOWHERE;
                }
            }
            all
        };

        // Filling, direction and amount, for a ground.
        let drain = |height: &[f32]| {
            // Filling, in millimetres, so that the order is the same everywhere.
            let mm = |h: f32| (f64::from(h) * 1000.0).round() as i64;
            let mut filled = vec![i64::MIN; count];
            let mut reached = vec![false; count];
            let mut rising = BinaryHeap::new();
            for cell in 0..count {
                if height[cell] < 0.0 {
                    reached[cell] = true;
                    filled[cell] = 0;
                }
            }
            for cell in 0..count {
                if height[cell] < 0.0
                    && around(cell)
                        .iter()
                        .any(|n| *n != NOWHERE && height[*n as usize] >= 0.0)
                {
                    rising.push(Reverse((0i64, cell as u32)));
                }
            }
            while let Some(Reverse((level, cell))) = rising.pop() {
                for next in around(cell as usize) {
                    if next == NOWHERE || reached[next as usize] {
                        continue;
                    }
                    reached[next as usize] = true;
                    // A hair above where the water came from: so the filled
                    // surface falls towards the sea even across a lake.
                    let stands = mm(height[next as usize]).max(level + 1);
                    filled[next as usize] = stands;
                    rising.push(Reverse((stands, next)));
                }
            }

            // Direction: where the filled surface falls most steeply.
            let mut to = vec![NOWHERE; count];
            for cell in 0..count {
                if height[cell] < 0.0 || !reached[cell] {
                    continue;
                }
                let here = middle(cell);
                let mut steepest = 0.0;
                for next in around(cell) {
                    if next == NOWHERE {
                        continue;
                    }
                    let fall = (filled[cell] - filled[next as usize]) as f64;
                    let far = here.distance(middle(next as usize));
                    if fall / far > steepest {
                        steepest = fall / far;
                        to[cell] = next;
                    }
                }
            }

            // Amount: from the highest filled ground down.
            let mut order: Vec<u32> = (0..count as u32)
                .filter(|c| to[*c as usize] != NOWHERE)
                .collect();
            order.sort_by_key(|c| Reverse((filled[*c as usize], *c)));
            let mut flow = vec![0.0f64; count];
            let (mut fallen, mut arrived) = (0.0, 0.0);
            for &cell in &order {
                let rain = f64::from(ground[cell as usize].1);
                fallen += rain;
                flow[cell as usize] += rain;
                let next = to[cell as usize] as usize;
                if height[next] < 0.0 {
                    arrived += flow[cell as usize];
                } else {
                    flow[next] += flow[cell as usize];
                }
            }
            (filled, to, flow, fallen, arrived)
        };
        // Rivers that are older than their mountains. A range rises slowly, and
        // a great river that ran there before saws its bed down as fast: it
        // keeps its course, in a gorge straight through the range, where water
        // laid out today would go round. Small rivers cannot: they are dammed
        // and turned aside. (So do the Indus, the Sutlej and the Brahmaputra
        // through the Himalaya: `docs/research/rivers.md`.)
        // The land before: without what the plates are building now.
        let rise: Vec<f32> = (0..count)
            .map(|cell| {
                if height[cell] <= 0.0 {
                    return 0.0;
                }
                let belt = planet.place(middle(cell)).map_or(0.0, |p| p.belt.value);
                (0.85 * belt.clamp(0.0, 1.0)) as f32 * height[cell]
            })
            .collect();
        let mut height = height;
        let mut kept = 0;
        if older && rise.iter().any(|r| *r > RISEN) {
            let before: Vec<f32> = height.iter().zip(&rise).map(|(h, r)| h - r).collect();
            let (old, ran, carried, ..) = drain(&before);
            let mut order: Vec<u32> = (0..count as u32)
                .filter(|c| ran[*c as usize] != NOWHERE)
                .collect();
            order.sort_by_key(|c| (old[*c as usize], *c));
            // From the sea upward: its way must be open all the way down.
            let mut open = vec![false; count];
            for &cell in &order {
                let cell = cell as usize;
                let next = ran[cell] as usize;
                let below = height[next] < 0.0 || open[next];
                open[cell] = below && (rise[cell] <= RISEN || saws(carried[cell], rise[cell]));
                if open[cell] && rise[cell] > RISEN && carried[cell] >= TRUNK {
                    // Its bed lies where it lay, and the range stands beside it.
                    let bed = (old[cell] as f64 / 1000.0) as f32;
                    if bed < height[cell] {
                        height[cell] = bed;
                        kept += 1;
                    }
                }
            }
        }
        let (filled, to, flow, fallen, arrived) = drain(&height);
        Self {
            level,
            filled: filled
                .iter()
                .zip(&height)
                .map(|(f, h)| {
                    if *h < 0.0 {
                        f64::from(*h)
                    } else {
                        *f as f64 / 1000.0
                    }
                })
                .collect(),
            height,
            to,
            flow: flow.iter().map(|f| *f as f32).collect(),
            fallen,
            arrived,
            kept,
        }
    }

    /// The cell that a direction from the planet's centre passes through.
    pub fn cell(&self, direction: DVec3) -> usize {
        let side = 1usize << self.level;
        let id = PatchId::containing(direction, self.level);
        let face = Face::ALL
            .iter()
            .position(|f| *f == id.face)
            .expect("a face of the cube");
        face * side * side + id.y as usize * side + id.x as usize
    }

    /// Metres of water standing on a cell: a lake, if more than [`LAKE`].
    pub fn depth(&self, cell: usize) -> f32 {
        (self.filled[cell] - f64::from(self.height[cell])).max(0.0) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn earth() -> &'static (Planet, Drainage) {
        static EARTH: std::sync::OnceLock<(Planet, Drainage)> = std::sync::OnceLock::new();
        EARTH.get_or_init(|| {
            let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
            // A coarser grid than the program will use: the rules are the same.
            let drainage = Drainage::new(&planet, 7);
            (planet, drainage)
        })
    }

    #[test]
    fn all_land_drains_to_the_sea_downhill() {
        let (_, d) = earth();
        let land = d.height.iter().filter(|h| **h >= 0.0).count();
        assert!(land > 10_000, "{land}");
        let mut longest = 0;
        for start in 0..d.height.len() {
            if d.height[start] < 0.0 {
                assert_eq!(d.to[start], NOWHERE);
                continue;
            }
            // Downhill all the way, so no loops; and never stuck on land.
            let (mut cell, mut steps) = (start, 0);
            while d.height[cell] >= 0.0 {
                let next = d.to[cell] as usize;
                assert_ne!(d.to[cell], NOWHERE, "land that drains nowhere");
                assert!(d.filled[next] < d.filled[cell] || d.height[next] < 0.0);
                // To the millimetre it was rounded to.
                assert!(d.filled[cell] >= f64::from(d.height[cell]) - 0.001);
                cell = next;
                steps += 1;
            }
            longest = longest.max(steps);
        }
        println!("{land} cells of land; the longest way to the sea has {longest} steps");
    }

    #[test]
    fn what_reaches_the_sea_is_what_fell() {
        let (_, d) = earth();
        println!("fell {:.1}, arrived {:.1}", d.fallen, d.arrived);
        assert!(d.fallen > 100.0);
        assert!((d.fallen - d.arrived).abs() < 1.0e-6 * d.fallen);
        // Water gathers: some cell carries the rain of thousands.
        let greatest = d.flow.iter().fold(0.0f32, |a, b| a.max(*b));
        assert!(f64::from(greatest) > d.fallen / 200.0, "{greatest}");
    }

    #[test]
    fn rain_falls_before_a_range_and_not_behind_it() {
        let level = windward(300.0, &[300.0, 300.0], 1.0);
        let front = windward(1500.0, &[300.0, 100.0], 1.0);
        let behind = windward(300.0, &[900.0, 2500.0, 200.0], 1.0);
        assert!((level - 1.0).abs() < 1.0e-6);
        assert!(front > 1.8 && behind < 0.3, "{front} {behind}");
        assert_eq!(windward(300.0, &[900.0, 2500.0], 0.0), 1.0, "no wind");
    }

    /// Some great rivers are older than their mountains and go through them;
    /// small ones never do. (Few: most ranges stand along a coast, over the
    /// trench that lifts them, and rivers run away from them, as from the Andes.)
    #[test]
    fn great_rivers_keep_their_way_through_ranges_that_rose() {
        let (_, drainage) = earth();
        println!("{} cells of gorge through risen ground", drainage.kept);
        assert!((1..6000).contains(&drainage.kept));
        assert!(saws(400.0, 3000.0) && !saws(30.0, 3000.0) && !saws(10.0, 300.0));
    }

    #[test]
    fn the_same_every_time() {
        let (planet, d) = earth();
        let again = Drainage::new(planet, 7);
        assert_eq!(d.to, again.to);
        assert_eq!(d.filled, again.filled);
    }

    /// Where rivers end, and where they would if the sun took water from lakes:
    /// a map of both, with and without rivers older than their mountains.
    #[test]
    #[ignore = "writes a picture for a person to look at; takes a while"]
    fn map_where_rivers_end() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let level = 9u8;
        let side = 1usize << level;
        let wide = std::f64::consts::FRAC_PI_2 * planet.radius / side as f64;
        let unit = wide * wide * 0.9 / 31_557_600.0;
        for older in [false, true] {
            let d = Drainage::laid(&planet, level, older);
            let land: Vec<usize> = (0..d.height.len())
                .filter(|c| d.height[*c] >= 0.0)
                .collect();
            let mut order = land.clone();
            order.sort_by(|a, b| d.filled[*b].total_cmp(&d.filled[*a]).then(b.cmp(a)));
            let mouth = land.iter().filter(|c| d.height[d.to[**c] as usize] < 0.0);
            let mut mouths: Vec<f64> = mouth.map(|c| f64::from(d.flow[*c]) * unit).collect();
            mouths.sort_by(|a, b| b.total_cmp(a));
            println!(
                "older {older}: kept {}; {} mouths over 22 m3/s, {} over 1000; the greatest {:.0?}",
                d.kept,
                mouths.iter().filter(|m| **m > 22.0).count(),
                mouths.iter().filter(|m| **m > 1000.0).count(),
                &mouths[..8]
            );
            // What runs off by a rule that knows the sun (Budyko, 1974): in dry
            // country nearly all that falls dries where it fell.
            let place = |c: usize| {
                PatchId {
                    face: Face::ALL[c / (side * side)],
                    level,
                    x: (c % side) as u32,
                    y: (c / side % side) as u32,
                }
                .direction(1, 1, 2)
            };
            let mut runs = vec![0.0f64; d.height.len()];
            let mut thirst = vec![0.0f64; d.height.len()];
            let mut airs = [0usize; 4];
            for &c in &land {
                let k = crate::biome::climate(place(c).as_vec3(), d.height[c], planet.pull());
                let falls = (2.0 * f64::from(k.rain)).max(0.001);
                let dries = 0.35 * (0.058 * f64::from(k.warmth)).exp();
                let dry = dries / falls;
                let kept = (dry * (1.0 / dry).tanh() * (1.0 - (-dry).exp())).sqrt();
                runs[c] = falls * (1.0 - kept);
                thirst[c] = dries - falls;
                // By rain over thirst, as the UN counts drylands.
                airs[[0.05, 0.2, 0.5].iter().filter(|a| 1.0 / dry > **a).count()] += 1;
            }
            println!(
                "  of the land, by rain over thirst: under 0.05 {:.1}, to 0.2 {:.1}, to 0.5 {:.1}, wetter {:.1} in 100",
                100.0 * airs[0] as f64 / land.len() as f64,
                100.0 * airs[1] as f64 / land.len() as f64,
                100.0 * airs[2] as f64 / land.len() as f64,
                100.0 * airs[3] as f64 / land.len() as f64
            );
            for least in [LAKE, 30.0] {
                let wet = |c: usize| d.depth(c) > least;
                let mut end = vec![NOWHERE; d.height.len()];
                let mut wants = vec![0.0f64; d.height.len()];
                for &c in order.iter().rev().filter(|c| wet(**c)) {
                    let to = d.to[c] as usize;
                    end[c] = if d.height[to] >= 0.0 && wet(to) {
                        end[to]
                    } else {
                        c as u32
                    };
                    wants[end[c] as usize] += thirst[c];
                }
                let mut has = runs.clone();
                let mut closed = vec![false; d.height.len()];
                for &c in &order {
                    if end[c] == c as u32 && has[c] < wants[c] {
                        closed[c] = true;
                        continue;
                    }
                    has[d.to[c] as usize] += has[c];
                }
                let mut inland = vec![false; d.height.len()];
                let mut by = [[0usize; 2]; 9];
                for &c in order.iter().rev() {
                    inland[c] = closed[c]
                        || (d.height[d.to[c] as usize] >= 0.0 && inland[d.to[c] as usize]);
                    let lat = place(c).y.asin().to_degrees().abs();
                    let b = &mut by[(lat / 10.0) as usize % 9];
                    b[0] += 1;
                    b[1] += usize::from(inland[c]);
                }
                println!(
                    "  with that, hollows over {least} m: {} closed, {:.1} in 100 of the land drains inland; by ten degrees of latitude, land and share of it: {:.0?}",
                    closed.iter().filter(|c| **c).count(),
                    100.0 * inland.iter().filter(|c| **c).count() as f64 / land.len() as f64,
                    by.map(|b| (
                        100.0 * b[0] as f64 / land.len() as f64,
                        100.0 * b[1] as f64 / b[0].max(1) as f64
                    ))
                );
            }
            // The lake that each cell lies under, by its last cell.
            let wet = |c: usize, least: f32| d.height[c] >= 0.0 && d.depth(c) > least;
            for least in [LAKE, 30.0, 150.0] {
                let mut end = vec![NOWHERE; d.height.len()];
                let mut lakes: std::collections::HashMap<u32, (f64, f64, f32)> = Default::default();
                for &c in order.iter().rev() {
                    if !wet(c, least) {
                        continue;
                    }
                    let to = d.to[c] as usize;
                    end[c] = if wet(to, least) { end[to] } else { c as u32 };
                    let at = PatchId {
                        face: Face::ALL[c / (side * side)],
                        level,
                        x: (c % side) as u32,
                        y: (c / side % side) as u32,
                    }
                    .direction(1, 1, 2);
                    let k = crate::biome::climate(at.as_vec3(), d.filled[c] as f32, planet.pull());
                    // Metres a year that open water loses, less what rains on it.
                    let dries =
                        0.35 * (0.058 * f64::from(k.warmth)).exp() - 2.0 * f64::from(k.rain);
                    let l = lakes.entry(end[c]).or_default();
                    *l = (l.0 + 1.0, l.1 + dries, l.2.max(d.depth(c)));
                }
                // From the springs down, less what closed lakes keep.
                let mut own = vec![0.0f64; d.height.len()];
                for &c in &land {
                    own[c] = f64::from(d.flow[c]);
                }
                for &c in &land {
                    let t = d.to[c] as usize;
                    if d.height[t] >= 0.0 {
                        own[t] -= f64::from(d.flow[c]);
                    }
                }
                let mut flow = own;
                let mut closed = std::collections::HashMap::new();
                for &c in &order {
                    let mut out = flow[c];
                    if end[c] == c as u32 {
                        let l = lakes[&end[c]];
                        // Rain on the lake is in the flow already, less its 0.9.
                        if out * 0.9 < l.1 {
                            closed.insert(end[c], l);
                            out = 0.0;
                        }
                    }
                    let t = d.to[c] as usize;
                    if d.height[t] >= 0.0 {
                        flow[t] += out;
                    }
                }
                let mut inland = vec![false; d.height.len()];
                for &c in order.iter().rev() {
                    let t = d.to[c] as usize;
                    inland[c] =
                        closed.contains_key(&(c as u32)) || (d.height[t] >= 0.0 && inland[t]);
                }
                let share =
                    100.0 * land.iter().filter(|c| inland[**c]).count() as f64 / land.len() as f64;
                println!(
                    "  hollows over {least} m deep: {}, of them closed {}; {share:.1} in 100 of the land would drain inland",
                    lakes.len(),
                    closed.len()
                );
                if least != 30.0 {
                    continue;
                }
                let (w, h) = (2048usize, 1024usize);
                let mut file = format!("P6 {w} {h} 255\n").into_bytes();
                for j in 0..h {
                    for i in 0..w {
                        let lat = std::f64::consts::FRAC_PI_2
                            - std::f64::consts::PI * (j as f64 + 0.5) / h as f64;
                        let lon = std::f64::consts::TAU * (i as f64 + 0.5) / w as f64;
                        let c = d.cell(DVec3::new(
                            lat.cos() * lon.cos(),
                            lat.sin(),
                            -lat.cos() * lon.sin(),
                        ));
                        let high = d.height[c];
                        let color = if high < 0.0 {
                            [18.0, 28.0, 44.0]
                        } else {
                            let tone = (0.40 + 0.45 * (high / 3000.0).min(1.0)) * 255.0;
                            let base = if inland[c] {
                                [tone * 1.1, tone * 0.72, tone * 0.45]
                            } else {
                                [tone, tone * 0.97, tone * 0.86]
                            };
                            let much = ((d.flow[c] * unit as f32 / 200.0).max(1.0).ln() / 4.0)
                                .clamp(0.0, 1.0)
                                .sqrt();
                            let blue = if wet(c, 30.0) {
                                [90.0, 170.0, 230.0]
                            } else {
                                [20.0, 70.0, 210.0]
                            };
                            let much = if wet(c, 30.0) { 1.0 } else { much };
                            std::array::from_fn(|n| base[n] + (blue[n] - base[n]) * much)
                        };
                        file.extend(color.map(|v: f32| v.min(255.0) as u8));
                    }
                }
                std::fs::write(std::env::temp_dir().join(format!("ends-{older}.ppm")), file)
                    .expect("written");
            }
        }
    }

    /// Writes a map of the world's drainage and prints what it holds.
    #[test]
    #[ignore = "writes a picture for a person to look at; takes a while"]
    fn map_the_drainage() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let began = std::time::Instant::now();
        let level = std::env::var("TC_DRAINAGE_LEVEL").map_or(9, |l| l.parse().expect("a level"));
        let d = Drainage::new(&planet, level);
        let took = began.elapsed().as_secs_f64();
        let land: Vec<usize> = (0..d.height.len())
            .filter(|c| d.height[*c] >= 0.0)
            .collect();
        let lakes = land.iter().filter(|c| d.depth(**c) > LAKE).count();
        let deepest = land.iter().map(|c| d.depth(*c)).fold(0.0, f32::max);
        let mut flows: Vec<f32> = land.iter().map(|c| d.flow[*c]).collect();
        flows.sort_by(f32::total_cmp);
        let greatest = flows.last().copied().unwrap_or(0.0);
        println!(
            "level {level}: {} cells, {} of land, worked out in {took:.1} s",
            d.height.len(),
            land.len()
        );
        println!(
            "lakes cover {:.1}% of the land; the deepest is {deepest:.0} m",
            100.0 * lakes as f64 / land.len() as f64
        );
        println!(
            "the greatest river carries {:.1}% of all rain that falls on land",
            100.0 * f64::from(greatest) / d.fallen
        );

        // How high the land stands. On Earth about a quarter lies below
        // 200 m, half below 450 m, and a tenth above 2,000 m.
        let mut heights: Vec<f32> = land.iter().map(|c| d.height[*c]).collect();
        heights.sort_by(f32::total_cmp);
        let below =
            |m: f32| 100.0 * heights.partition_point(|h| *h < m) as f64 / heights.len() as f64;
        println!(
            "land below 100 m: {:.0}%, 200 m: {:.0}%, 500 m: {:.0}%, 1000 m: {:.0}%, 2000 m: {:.0}%; half lies below {:.0} m; on average {:.0} m",
            below(100.0),
            below(200.0),
            below(500.0),
            below(1000.0),
            below(2000.0),
            heights[heights.len() / 2],
            heights.iter().map(|h| f64::from(*h)).sum::<f64>() / heights.len() as f64
        );

        // The map: longitude across, latitude down.
        const WIDE: usize = 2048;
        const HIGH: usize = 1024;
        let mut pixels = Vec::with_capacity(WIDE * HIGH * 3);
        for j in 0..HIGH {
            let latitude =
                std::f64::consts::FRAC_PI_2 - std::f64::consts::PI * (j as f64 + 0.5) / HIGH as f64;
            for i in 0..WIDE {
                let longitude = std::f64::consts::TAU * (i as f64 + 0.5) / WIDE as f64;
                let direction = DVec3::new(
                    latitude.cos() * longitude.cos(),
                    latitude.sin(),
                    -latitude.cos() * longitude.sin(),
                );
                let cell = d.cell(direction);
                let h = d.height[cell];
                let color = if h < 0.0 {
                    [18, 28, 44]
                } else if d.depth(cell) > LAKE {
                    [90, 150, 210]
                } else {
                    // Land: paler the higher; rivers darker blue the greater.
                    let tone = (0.35 + 0.5 * (h / 3000.0).min(1.0)) * 255.0;
                    let river = ((d.flow[cell].max(1.0).ln() - 3.0) / 5.0).clamp(0.0, 1.0);
                    let mix = |land: f32, water: f32| (land + (water - land) * river) as u8;
                    [
                        mix(tone, 20.0),
                        mix(tone * 0.97, 70.0),
                        mix(tone * 0.86, 200.0),
                    ]
                };
                pixels.extend(color);
            }
        }
        let mut file = format!("P6 {WIDE} {HIGH} 255\n").into_bytes();
        file.extend(pixels);
        let to = std::env::temp_dir().join("drainage.ppm");
        std::fs::write(&to, file).expect("written");
        println!("written to {}", to.display());
    }
}
