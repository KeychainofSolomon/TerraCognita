//! What the wind does to dry land: it takes sand where the ground is bare and
//! loose, carries it, and drops it where it slackens or where plants hold it.
//!
//! ## The sand's ledger
//!
//! Worked out once for the whole world, on cells of some 40 km. The wind can
//! carry only so much; the stronger it blows the more, by the third power.
//! Where it carries less than it could it takes up what lies loose: what dry
//! rivers have brought, and what soft bare rock crumbles to. Where it carries
//! more than it can, the rest is dropped and piles up. What was taken is what
//! was dropped and what blew into the sea; a test holds that.
//!
//! ## The shape of the dunes
//!
//! Two things decide it (Wasson and Hyde, 1983): how much sand there is, and
//! from how many directions the wind blows in the course of a year, for the
//! belts of wind move north and south with the seasons.
//!
//! - One direction: ridges **across** the wind with a gentle back and a steep
//!   front. Where sand is short they break up into **crescents** whose horns
//!   run ahead, for the low ends of a dune move faster than its high middle.
//! - Two directions: long ridges **along** the middle of the two.
//! - Many: **stars**, that grow up and go nowhere.
//!
//! ## What is left behind
//!
//! Where sand was taken the fine stuff is gone and stones are left lying side
//! by side. Soft rock is cut into long hulls along the wind, some four times
//! as long as wide, blunt in front (`docs/research/sand.md`).

use crate::cube::{Edge, Face, PatchId};
use crate::field::Field;
use crate::rivers::{Handy, Rivers};
use crate::seed::{Subsystem, derive};
use crate::terrain::Planet;
use crate::weather::{BELT_WIND, Settings, Weather};
use glam::DVec3;
use std::sync::Arc;

/// The level of the cube on whose cells the ledger is kept.
const LEVEL: u8 = 8;
/// Years for which the wind has blown as it does now.
const YEARS: f64 = 100_000.0;
/// Cubic metres of sand a year that a wind of [`BELT_WIND`] carries over each
/// metre across it, on bare dry ground. Great deserts have 10 to 40.
const CARRIES: f64 = 16.0;
/// Metres a year that bare soft rock crumbles to sand.
const CRUMBLES: f64 = 3.0e-5;
/// How much sand there is in a river's water, by volume.
const LOAD: f64 = 6.0e-5;
/// Radians that the belts of wind move north and south in a year.
const SEASONS: f64 = 0.11;

/// How a cell stands with the wind.
#[derive(Clone, Copy, Debug, Default)]
struct Cell {
    /// Metres of sand that lie there, spread evenly.
    sand: f32,
    /// Metres of ground that the wind has taken.
    worn: f32,
    /// How hard its rock is.
    hard: f32,
    /// Metres down to the water under the ground (`aquifer.rs`).
    down: f32,
}

/// A hollow that the wind has dug down to the water. Wet sand does not
/// blow: so it digs that far, and no further.
#[derive(Clone, Copy, Debug)]
pub struct Oasis {
    /// Its middle, and a name of its own.
    pub at: DVec3,
    pub key: (u64, i64, i64),
    /// Metres down to the water at its middle, from the country's ground;
    /// and how deep the water is there.
    pub down: f64,
    pub deep: f64,
    /// How far out a place lies: 1 at the water's edge. And metres to walk
    /// from there to the edge; and which way is out, along the ground.
    pub out: f64,
    pub beyond: f64,
    pub way: DVec3,
}

/// The sand of a world.
pub struct Sands {
    radius: f64,
    seed: u64,
    weather: Weather,
    /// How thin the air is against Earth's: dunes are the longer.
    thin: f64,
    cells: Vec<Cell>,
    /// Cubic kilometres that the wind took up, dropped on land, and blew
    /// into the sea.
    pub moved: [f64; 3],
    around: Handy<u32, Vec<Node>>,
}

/// The middle of a cell, with what its dunes are drawn by.
#[derive(Clone, Copy, Debug)]
struct Node {
    at: DVec3,
    sand: f64,
    worn: f64,
    hard: f64,
    down: f64,
    /// Which way the sand goes, and across it.
    along: DVec3,
    across: DVec3,
    /// From 0 where the wind always blows one way to 1 where it blows from
    /// everywhere.
    turns: f64,
    /// Metres that its dunes stand high, and that lie between two.
    high: f64,
    apart: f64,
    which: u64,
}

fn id_of(cell: usize) -> PatchId {
    let side = 1usize << LEVEL;
    PatchId {
        face: Face::ALL[cell / (side * side)],
        level: LEVEL,
        x: (cell % side) as u32,
        y: (cell / side % side) as u32,
    }
}

fn number(id: PatchId) -> usize {
    let side = 1usize << LEVEL;
    let face = Face::ALL.iter().position(|f| *f == id.face).unwrap_or(0);
    face * side * side + id.y as usize * side + id.x as usize
}

/// The wind of a year at a place: the way it goes on the whole, how much it
/// could carry against [`BELT_WIND`], and what share of that goes that way
/// (the rest is blown to and fro).
fn year(weather: &Weather, up: DVec3) -> (DVec3, f64, f64) {
    let north = DVec3::Y - up * up.y;
    let north = north.normalize_or_zero();
    let (mut sum, mut all) = (DVec3::ZERO, 0.0);
    for part in [-1.0, -0.4, 0.4, 1.0] {
        let there = (up + north * (part * SEASONS)).normalize();
        let wind = weather.belt_wind(there);
        let wind = wind - up * wind.dot(up);
        let pushes = (wind.length() / BELT_WIND).powi(3);
        sum += wind.normalize_or_zero() * pushes;
        all += pushes;
    }
    (
        sum.normalize_or_zero(),
        all / 4.0,
        if all > 0.0 { sum.length() / all } else { 0.0 },
    )
}

fn smooth(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Raise it when the wind is made to do otherwise.
const BLOWN: u64 = 1;

impl Sands {
    /// The sands of a world: read from the folder where its rivers are kept, or
    /// worked out now and kept there.
    pub(crate) fn of(planet: &Planet, rivers: Option<&Rivers>) -> Self {
        let mut head: Vec<u8> = b"TCSANDS1".to_vec();
        for v in [
            BLOWN,
            crate::rivers::kept::belongs(planet),
            u64::from(rivers.is_some()),
        ] {
            head.extend(v.to_le_bytes());
        }
        let count = 6 * (1usize << LEVEL) * (1usize << LEVEL);
        // (The three sums of what has moved come last.)
        let numbers = crate::rivers::kept::numbers("sands", head, count * 4 + 6, || {
            let own = Self::new(planet, rivers);
            let mut all: Vec<f32> = (own.cells.iter())
                .flat_map(|c| [c.sand, c.worn, c.hard, c.down])
                .collect();
            for v in own.moved {
                let bits = v.to_bits();
                all.extend([bits as u32, (bits >> 32) as u32].map(f32::from_bits));
            }
            all
        });
        let (cells, moved) = numbers.split_at(count * 4);
        Self {
            cells: (cells.as_chunks::<4>().0.iter())
                .map(|[sand, worn, hard, down]| Cell {
                    sand: *sand,
                    worn: *worn,
                    hard: *hard,
                    down: *down,
                })
                .collect(),
            moved: std::array::from_fn(|k| {
                let [low, high] = [moved[2 * k], moved[2 * k + 1]].map(|v| u64::from(v.to_bits()));
                f64::from_bits(low | high << 32)
            }),
            ..Self::bare(planet)
        }
    }

    /// Without any sand.
    fn bare(planet: &Planet) -> Self {
        Self {
            radius: planet.radius,
            seed: derive(planet.seed, Subsystem::Sands, 0),
            weather: Weather::new(Settings {
                seed: planet.seed,
                // (As in `drainage.rs`.)
                day: 86_400.0,
                radius: planet.radius,
            }),
            thin: 1.0,
            cells: Vec::new(),
            moved: [0.0; 3],
            around: Handy::of(4_000),
        }
    }

    pub fn new(planet: &Planet, rivers: Option<&Rivers>) -> Self {
        let side = 1usize << LEVEL;
        let count = 6 * side * side;
        let radius = planet.radius;
        let own = Self::bare(planet);
        let weather = &own.weather;
        let wide = std::f64::consts::FRAC_PI_2 * radius / side as f64;
        let area = wide * wide;

        #[derive(Clone, Copy, Default)]
        struct Land {
            height: f64,
            dry: f64,
            hard: f64,
            lowest: f64,
            rain: f64,
            passes: f64,
            /// Cubic metres a year: what could be carried, and what is loose.
            could: f64,
            loose: f64,
            brought: f64,
            to: [(u32, f32); 4],
        }
        let mut land = vec![Land::default(); count];
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
        let share = count.div_ceil(workers);
        std::thread::scope(|scope| {
            for (part, own) in land.chunks_mut(share).enumerate() {
                scope.spawn(move || {
                    for (k, out) in own.iter_mut().enumerate() {
                        let id = id_of(part * share + k);
                        let at = id.direction(1, 1, 2);
                        let height = planet.unwatered(at, 6000.0).value;
                        out.height = height;
                        if height < 0.0 {
                            continue;
                        }
                        let climate =
                            crate::biome::climate(at.as_vec3(), height as f32, planet.pull());
                        let rain = f64::from(climate.rain);
                        let mean = f64::from(climate.warmth);
                        out.dry =
                            crate::erosion::loose_and_dry(rain) * crate::frost::frees_sand(mean);
                        out.rain = rain;
                        let rock = planet.beds(at, 400.0).at(height - 60.0);
                        out.passes =
                            crate::aquifer::passes(rock.kind) * crate::frost::lets_through(mean);
                        if out.dry > 0.0 {
                            out.hard = planet.beds(at, 400.0).at(height).hard;
                        }
                        // Its lowest ground, as far as nine looks tell.
                        out.lowest = (0..9)
                            .map(|k| {
                                let to = id.direction(1 + 3 * (k % 3), 1 + 3 * (k / 3), 8);
                                planet.unwatered(to, 6000.0).value
                            })
                            .fold(height, f64::min);
                        let (way, pushes, goes) = year(weather, at);
                        out.could = CARRIES * pushes * goes * out.dry * wide;
                        out.loose = CRUMBLES * area * (1.0 - out.hard) * out.dry;
                        // To the cells it blows towards, each by how far it
                        // lies that way.
                        let mut sum = 0.0;
                        for (n, edge) in Edge::ALL.into_iter().enumerate() {
                            let next = id.neighbour(edge);
                            let to = (next.direction(1, 1, 2) - at).normalize();
                            let part = to.dot(way).max(0.0);
                            out.to[n] = (number(next) as u32, part as f32);
                            sum += part;
                        }
                        for to in &mut out.to {
                            to.1 /= (sum as f32).max(1.0e-6);
                        }
                    }
                });
            }
        });
        // ---- The water under it all.
        let ground: Vec<crate::aquifer::Ground> = land
            .iter()
            .enumerate()
            .map(|(k, l)| crate::aquifer::Ground {
                height: l.height,
                lowest: l.lowest,
                rain: l.rain,
                passes: l.passes.max(0.02),
                beside: Edge::ALL.map(|e| number(id_of(k).neighbour(e)) as u32),
            })
            .collect();
        let table = crate::aquifer::table(&ground, wide, planet.pull());
        if let Some(rivers) = rivers {
            for (at, sand) in rivers.sand_in_dry_country(LOAD) {
                let cell = &mut land[number(PatchId::containing(at, LEVEL))];
                cell.brought = cell.brought.max(sand);
            }
        }
        // Rising ground takes the wind's strength.
        let could: Vec<f64> = land
            .iter()
            .map(|l| {
                let ahead: f64 =
                    l.to.iter()
                        .map(|t| land[t.0 as usize].height.max(0.0) * f64::from(t.1))
                        .sum();
                l.could * (-(ahead - l.height).max(0.0) / 260.0).exp()
            })
            .collect();

        // What each hands on, until that no longer changes. (A desert's
        // breadth is a few dozen cells.)
        let mut out = vec![0.0f64; count];
        let mut comes = vec![0.0f64; count];
        for _ in 0..160 {
            comes.fill(0.0);
            for (l, o) in land.iter().zip(&out) {
                if *o > 0.0 {
                    for (to, part) in l.to {
                        comes[to as usize] += o * f64::from(part);
                    }
                }
            }
            for c in 0..count {
                let l = &land[c];
                out[c] = if l.height < 0.0 {
                    0.0
                } else {
                    (comes[c] + l.brought + l.loose).min(could[c])
                };
            }
        }
        let mut cells = vec![Cell::default(); count];
        let [mut took, mut dropped, mut sea] = [0.0f64; 3];
        for c in 0..count {
            let l = &land[c];
            if l.height < 0.0 {
                sea += comes[c];
                continue;
            }
            // What rivers brought lies there in any case; rock is only
            // attacked where the wind has strength left.
            let lies = comes[c] + l.brought;
            let crumbled = (out[c] - lies).max(0.0);
            let left = lies + crumbled - out[c];
            took += l.brought + crumbled;
            dropped += left;
            cells[c] = Cell {
                // (Where plants hold it, it is soil and no dune.)
                sand: (left * YEARS / area * l.dry) as f32,
                worn: (crumbled * YEARS / area) as f32,
                hard: l.hard as f32,
                down: (l.height - table[c]).max(0.0) as f32,
            };
        }
        // No desert has sand much deeper than this on the whole: a heap that
        // high spreads out over the land about it.
        const DEEP: f32 = 48.0;
        for _ in 0..120 {
            let was: Vec<f32> = cells.iter().map(|c| c.sand).collect();
            for (c, own) in was.iter().enumerate() {
                let more = (own - DEEP).max(0.0) * 0.8;
                if more <= 0.0 {
                    continue;
                }
                let next = land[c].to.map(|t| t.0 as usize);
                let open = next.iter().filter(|n| land[**n].height >= 0.0).count();
                if open == 0 {
                    continue;
                }
                cells[c].sand -= more;
                for n in next.into_iter().filter(|n| land[*n].height >= 0.0) {
                    cells[n].sand += more / open as f32;
                }
            }
        }
        Self {
            cells,
            moved: [took, dropped, sea].map(|m| m * YEARS / 1.0e9),
            ..own
        }
    }

    fn node(&self, id: PatchId) -> Node {
        let which = number(id);
        let cell = self.cells[which];
        let at = id.direction(1, 1, 2);
        let (along, _, goes) = year(&self.weather, at);
        let along = if along == DVec3::ZERO {
            at.any_orthonormal_vector()
        } else {
            along
        };
        let sand = f64::from(cell.sand);
        // As high as its sand allows, and as far apart as such dunes are:
        // some 16 times their height where they stand close, twice that
        // where sand is short.
        let high = (5.0 + 1.45 * sand).min(80.0);
        let full = (sand / 18.0).min(1.0);
        Node {
            at,
            sand,
            worn: f64::from(cell.worn),
            hard: f64::from(cell.hard),
            down: f64::from(cell.down),
            along,
            across: at.cross(along),
            turns: 1.0 - goes,
            high,
            apart: high * (34.0 - 21.0 * full) * self.thin,
            which: which as u64,
        }
    }

    /// The cells about a cell, or nothing where the wind has no hand in it.
    fn nodes(&self, direction: DVec3) -> Option<Arc<Vec<Node>>> {
        let id = PatchId::containing(direction, LEVEL);
        // (None at all stands for no wind.)
        let own = self.around.get_or(number(id) as u32, || {
            let mut ids = vec![id];
            for a in Edge::ALL.map(|e| id.neighbour(e)) {
                ids.push(a);
                ids.extend(Edge::ALL.map(|e| a.neighbour(e)));
            }
            ids.sort_by_key(|i| number(*i));
            ids.dedup();
            let any = ids.iter().any(|i| {
                let c = self.cells[number(*i)];
                c.sand > 0.3 || c.worn > 0.3
            });
            if any {
                ids.into_iter().map(|i| self.node(i)).collect()
            } else {
                Vec::new()
            }
        });
        (!own.is_empty()).then_some(own)
    }

    /// Whether the wind has had a hand in the country about there.
    pub fn near(&self, direction: DVec3) -> bool {
        self.nodes(direction).is_some()
    }

    /// What the wind has laid on the ground there or taken from it, in
    /// metres, on land that is so steep (metres in a metre). `spacing` is
    /// the metres between points of ground. Then, from 1 where all is sand
    /// to -1 where only stones are left; and the metres of sand if it were
    /// spread evenly.
    ///
    /// How steep the land is costs as much to tell as the land itself, so it
    /// is asked for only where on level land there would be anything.
    pub fn at(
        &self,
        direction: DVec3,
        spacing: f64,
        steep: impl FnOnce() -> f64,
    ) -> (Field, f64, f64) {
        let nothing = (Field::constant(0.0), 0.0, 0.0);
        let Some(nodes) = self.nodes(direction) else {
            return nothing;
        };
        let cell = std::f64::consts::FRAC_PI_2 / f64::from(1u32 << LEVEL);
        let mut near: [(f64, usize); 13] = [(0.0, 0); 13];
        let (mut sum, mut sharp) = (0.0, 0.0);
        let [mut sand, mut worn, mut hard] = [0.0f64; 3];
        for (n, node) in nodes.iter().enumerate().take(13) {
            let far = node.at.distance(direction) / (1.45 * cell);
            let w = (1.0 - far * far).max(0.0);
            let broad = w * w;
            sum += broad;
            sand += broad * node.sand;
            worn += broad * node.worn;
            hard += broad * node.hard;
            // Each cell has dunes of its own; where two meet they run into
            // each other over a few kilometres.
            let own = w.powi(9);
            near[n] = (own, n);
            sharp += own;
        }
        if sum <= 0.0 {
            return nothing;
        }
        (sand, worn, hard) = (sand / sum, worn / sum, hard / sum);
        // Sand lies in patches with bare ground between, the more so the
        // less there is. None on steep ground.
        let patch = crate::noise::value(direction * (self.radius / 11_000.0), self.seed)
            + 0.5 * crate::noise::value(direction * (self.radius / 3_700.0), self.seed ^ 1);
        // In the midst of a sand sea it is thinner here and thicker there, but
        // no longer bare.
        let uneven = 1.5 - 1.0 * smooth(6.0, 30.0, sand);
        let own = (sand * (1.0 + uneven * patch).max(0.0) - 0.5 + 1.2 * patch).max(0.0);
        if own <= 0.15 && worn <= 0.25 && sand <= 0.4 {
            return nothing;
        }
        let hold = 1.0 - smooth(0.38, 0.72, steep());
        let own = own * hold;
        let covered = smooth(0.15, 2.2, own);
        let stripped = smooth(0.25, 1.6, worn) * (1.0 - covered) * hold;
        // Between dunes the ground is swept: stones, and next to nothing that
        // grows.
        let swept = (0.8 * smooth(0.4, 4.0, sand) * (1.0 - covered)).max(stripped);
        if covered <= 0.0 && swept <= 0.0 {
            return nothing;
        }
        let mut lies = Field::constant(0.0);
        for (w, n) in near.iter().take(nodes.len().min(13)) {
            let w = w / sharp;
            if w < 0.02 {
                continue;
            }
            let node = &nodes[*n];
            let (x, y) = (
                (direction - node.at).dot(node.along) * self.radius,
                (direction - node.at).dot(node.across) * self.radius,
            );
            let high = |x: f64, y: f64| {
                let mut all = 0.0;
                if covered > 0.0 {
                    all += self.dunes(node, x, y, own, spacing) * covered;
                }
                if stripped > 0.0 {
                    all -= self.hulls(node, x, y, hard, spacing) * stripped;
                }
                all
            };
            let here = high(x, y);
            let e = 0.35f64.max(0.02 * spacing);
            let slope = node.along * ((high(x + e, y) - here) / e)
                + node.across * ((high(x, y + e) - here) / e);
            lies = lies
                + Field {
                    value: here,
                    slope: slope * self.radius,
                } * w;
        }
        (lies, covered - swept, own)
    }

    /// Metres down to the water under a place, from the country's ground.
    pub fn down(&self, direction: DVec3) -> Option<f64> {
        let nodes = self.nodes(direction)?;
        let cell = std::f64::consts::FRAC_PI_2 / f64::from(1u32 << LEVEL);
        let (mut sum, mut down) = (0.0, 0.0);
        for node in nodes.iter() {
            let far = node.at.distance(direction) / (1.45 * cell);
            let w = (1.0 - far * far).max(0.0).powi(2);
            sum += w;
            down += w * node.down;
        }
        (sum > 0.0).then(|| down / sum)
    }

    /// The hollow that the wind has dug down to the water near a place, if
    /// it has: only in dry loose country, and the deeper the water lies the
    /// seldomer.
    pub fn oasis(&self, direction: DVec3) -> Option<Oasis> {
        // Squares of some three kilometres, each with one at the most.
        const SIDE: f64 = 3200.0;
        let nodes = self.nodes(direction)?;
        let node = nodes
            .iter()
            .min_by(|a, b| {
                let far = |n: &Node| n.at.distance_squared(direction);
                far(a).total_cmp(&far(b))
            })
            .filter(|n| n.sand > 0.8 || n.worn > 0.8)?;
        let (x, y) = (
            (direction - node.at).dot(node.along) * self.radius,
            (direction - node.at).dot(node.across) * self.radius,
        );
        let (i, j) = ((x / SIDE).floor(), (y / SIDE).floor());
        let lot = |n: u64| self.lot(node, i, j, 700 + n);
        // Between dunes, and as long as the way between them.
        let far = (1.0 + 0.9 * lot(1)) * 1.0;
        let long = 130.0 + 420.0 * lot(2) * lot(2) + 60.0 * far;
        let wide = long * (0.22 + 0.33 * lot(3));
        let mid = (
            (i + 0.5 + 0.22 * (lot(4) - 0.5)) * SIDE,
            (j + 0.5 + 0.22 * (lot(5) - 0.5)) * SIDE,
        );
        let at = (node.at + (node.along * mid.0 + node.across * mid.1) / self.radius).normalize();
        let down = self.down(at)?;
        // The wind digs forty metres at the most, and seldom that.
        if lot(6) > 0.55 * (1.0 - down / 42.0) {
            return None;
        }
        // Along the ridges, as the ways between them lie.
        let lies = if node.turns > 0.36 {
            0.0
        } else {
            std::f64::consts::FRAC_PI_2
        };
        let (s, c) = (lies + 0.5 * (lot(7) - 0.5)).sin_cos();
        let (dx, dy) = (x - mid.0, y - mid.1);
        let (u, v) = (dx * c + dy * s, dy * c - dx * s);
        // No shore is an oval.
        let shore = 1.0
            + 0.42 * self.noise(node, x / (0.55 * long), y / (0.55 * long), 71)
            + 0.20 * self.noise(node, x / (0.18 * long), y / (0.18 * long), 72);
        let out = (u / long).hypot(v / wide) / shore.max(0.45);
        let away = u.hypot(v);
        // Metres to its edge, along the line to its middle.
        let beyond = if out > 1.0e-3 {
            away * (1.0 - 1.0 / out)
        } else {
            -wide
        };
        if beyond > 420.0 {
            return None;
        }
        // (Uphill lies away from the nearest shore.)
        let grows = (u / (long * long), v / (wide * wide));
        let length = grows.0.hypot(grows.1).max(1.0e-12);
        let (gu, gv) = (grows.0 / length, grows.1 / length);
        let way = node.along * (gu * c - gv * s) + node.across * (gu * s + gv * c);
        Some(Oasis {
            at,
            key: (node.which, i as i64, j as i64),
            down,
            deep: 1.0 + 6.0 * lot(8) * (wide / 200.0).min(1.0),
            out,
            beyond,
            way,
        })
    }

    /// Where the wind has dug to the water, for whoever wants to see it:
    /// the largest squares about its dry cells are looked through.
    pub fn oases(&self, most: usize) -> Vec<Oasis> {
        let mut all: Vec<Oasis> = Vec::new();
        for c in (0..self.cells.len()).step_by(7) {
            let cell = self.cells[c];
            if cell.down > 38.0 || cell.sand < 2.0 {
                continue;
            }
            let node = self.node(id_of(c));
            for k in 0..36 {
                let (i, j) = (f64::from(k % 6) - 2.5, f64::from(k / 6) - 2.5);
                let to = (node.at + (node.along * i + node.across * j) * (3200.0 / self.radius))
                    .normalize();
                if let Some(own) = self.oasis(to)
                    && !all.iter().any(|o| o.key == own.key)
                {
                    all.push(own);
                }
            }
            if all.len() >= most {
                break;
            }
        }
        all
    }

    fn noise(&self, node: &Node, x: f64, y: f64, which: u64) -> f64 {
        crate::noise::value(
            DVec3::new(x, y, 0.37 + which as f64 * 7.0),
            self.seed ^ (node.which << 8) ^ which,
        )
    }

    /// Metres that the dunes of a cell stand over the ground, at a place so
    /// far down the wind and across it, where there is so much sand.
    fn dunes(&self, node: &Node, x: f64, y: f64, sand: f64, spacing: f64) -> f64 {
        let (high, apart) = (node.high, node.apart);
        // What points this far apart cannot show is spread evenly.
        let shows = 1.0 - smooth(0.10, 0.35, spacing / (0.45 * apart));
        let level = 0.30 * sand;
        let full = (sand / (0.75 * high)).min(1.3);
        let mut own = 0.0;
        // How much of a slip face a place is: nothing rides on those.
        let mut lee = 0.0f64;
        if shows > 0.0 {
            // How the three forms share the place.
            let star = smooth(0.62, 0.86, node.turns);
            let along = smooth(0.25, 0.48, node.turns) * (1.0 - star);
            let across = 1.0 - star - along;
            if across > 0.0 {
                // Short of sand each dune stands by itself; with enough of it
                // they join into ridges.
                let joined = smooth(0.42, 0.68, full);
                if joined > 0.0 {
                    let (h, slips) = self.crescents(node, x, y, full, high, apart, 0);
                    own += across * joined * h;
                    lee = lee.max(across * joined * slips);
                }
                if joined < 1.0 {
                    own += across * (1.0 - joined) * self.barchans(node, x, y, full);
                }
            }
            if along > 0.0 {
                let ridge = self.ridges(node, x, y, full);
                own += along * ridge;
                // (Nor on its flanks: there the wind runs along it, and
                // dunes across it would stand like the teeth of a comb.)
                lee = lee.max(smooth(0.0, 0.3, along) * smooth(0.03, 0.2, ridge / high));
            }
            if star > 0.0 {
                // Low crests of one wind lie between the stars.
                let low = self
                    .crescents(node, x, y, 0.75, 0.13 * high, 0.24 * apart, 50)
                    .0;
                own += star * self.stars(node, x, y, full).max(low);
            }
        }
        let mut all = level + own * shows + (1.0 - shows) * 0.28 * high * full.min(1.0);
        // Great dunes carry lesser ones, a few hundred metres apart, that
        // stand a little askew to them. That is what makes a sea of sand
        // billow, wave upon wave.
        let mid = (0.27 * apart).clamp(90.0, 260.0);
        if apart > 2.6 * mid && spacing < 0.16 * mid && full > 0.25 {
            let (s, c) = (0.35 * self.noise(node, x / 4000.0, y / 4000.0, 60)).sin_cos();
            let (u, v) = (x * c - y * s, x * s + y * c);
            let here =
                0.45 + 0.55 * smooth(-0.30, 0.25, self.noise(node, x / 900.0, y / 700.0, 61));
            // Less where the great one falls off steeply by itself.
            let free = (1.0 - 0.85 * smooth(0.25, 0.50, node.turns)) * (1.0 - lee);
            let (lesser, slips) = self.crescents(node, u, v, 0.78, 0.066 * mid, mid, 62);
            lee = lee.max(slips);
            all += lesser
                * here
                * free
                * smooth(0.25, 0.6, full)
                * (1.0 - smooth(0.08, 0.16, spacing / mid));
        }
        // On the backs of great dunes ride small ones, as long as the wind
        // needs to fill itself with sand: some 25 m in Earth's air.
        let small = 27.0 * self.thin;
        if spacing < 0.2 * small && apart > 4.0 * small && full > 0.35 {
            // (Not up the steep sides of stars and long ridges: there the wind
            // is turned along them.)
            let free = (1.0 - 0.9 * smooth(0.2, 0.45, node.turns)) * (1.0 - lee);
            let here = smooth(-0.25, 0.25, self.noise(node, x / 210.0, y / 130.0, 44));
            let little = self.crescents(node, x, y, 0.8, 0.8, small, 40).0;
            all += little * smooth(0.35, 0.7, full) * free * here * (1.0 - spacing / (0.2 * small));
        }
        all
    }

    /// Ridges across the wind, broken into crescents where sand is short.
    #[allow(clippy::too_many_arguments)]
    fn crescents(
        &self,
        node: &Node,
        x: f64,
        y: f64,
        full: f64,
        high: f64,
        apart: f64,
        which: u64,
    ) -> (f64, f64) {
        // How the crests swing.
        let swing = |y: f64| {
            self.noise(node, x / (5.0 * apart), y / (1.25 * apart), which) * 0.62
                + self.noise(node, x / (2.2 * apart), y / (0.5 * apart), which + 1) * 0.24
        };
        let swings = swing(y);
        let of = |crest: f64| {
            // How high this crest is just here. It is asked at the crest, not
            // at the place itself, or its foot would be torn.
            let about = crest * apart;
            let stands = |y: f64| {
                let n = self.noise(node, about / (1.3 * apart), y / (0.72 * apart), which + 2);
                smooth(-0.30, 0.34, n + 0.62 * (full - 0.62))
            };
            let tall = stands(y);
            if tall <= 0.02 {
                return (0.0, 0.0);
            }
            let h = high * tall;
            // Low ends run ahead: horns.
            let runs = |tall: f64, swing: f64| about + apart * (swing + 0.42 * (1.0 - tall));
            let at = runs(tall, swings);
            let d = x - at;
            if d < 0.0 {
                // The back: 9 to 12 times as long as high, rounded.
                // (As a power of a cosine; Kroy and others, 2005.)
                let t = (-d / (10.5 * high.min(1.6 * h))).min(1.0);
                (h * (std::f64::consts::FRAC_PI_2 * t).cos().powf(1.5), 0.0)
            } else {
                // The front, as steep as dry sand lies: 32 degrees. Here it
                // breaks off at an edge, there the crest is round and leads
                // over into it: edges come and go along a crest.
                let round = high
                    * 0.55
                    * smooth(
                        -0.12,
                        0.28,
                        self.noise(node, about / (0.8 * apart), y / (0.42 * apart), which + 3),
                    );
                let far = (d * d + round * round).sqrt();
                // Sand slides straight down its face, and where the crest
                // runs aslant that is not down the wind.
                let on = y + 0.02 * apart;
                let aslant = (runs(stands(on), swing(on)) - at) / (0.02 * apart);
                let own = (h - 0.62 * (far - round) / aslant.hypot(1.0)).max(0.0);
                // (Smooth at the crest, or what rides on it would be cut.)
                let slips = (d / far.max(1.0e-9)).min(smooth(0.0, 0.14 * high, d));
                (own, if own > 0.0 { slips } else { 0.0 })
            }
        };
        let k = (x / apart).round();
        let (best, next) = (-2..=2).map(|o| of(k + f64::from(o))).fold(
            ((0.0f64, 0.0f64), 0.0f64),
            |(best, next), own| {
                if own.0 > best.0 {
                    (own, best.0)
                } else {
                    (best, next.max(own.0))
                }
            },
        );
        // (A slip face ends softly where the next dune's back begins.)
        (best.0, best.1 * smooth(0.0, 0.14 * high, best.0 - next))
    }

    /// Crescents that stand alone, each as those that were measured are
    /// (Hersen and others; Sauermann and others, 2000): of its height follow
    /// its breadth, its length and its horns, and the edge of its front is a
    /// parabola open down the wind.
    fn barchans(&self, node: &Node, x: f64, y: f64, full: f64) -> f64 {
        let most = node.high.min(22.0);
        let cell = 8.8 + 8.6 * most;
        let (long, wide) = (1.7 * cell, 1.15 * cell);
        let (i, j) = ((x / long).floor(), (y / wide).floor());
        let mut best = 0.0f64;
        for a in -1..=1 {
            for b in -1..=1 {
                let (u, v) = (i + f64::from(a), j + f64::from(b));
                let lot = |n: u64| self.lot(node, u, v, n);
                if lot(1) > 0.25 + 1.1 * full {
                    continue;
                }
                // Many small ones, few large.
                let h = most * (0.28 + 0.72 * lot(2) * lot(2));
                let half = 0.5 * (8.8 + 8.6 * h);
                let (dx, dy) = (
                    x - (u + 0.25 + 0.5 * lot(3)) * long,
                    y - (v + 0.2 + 0.6 * lot(4)) * wide,
                );
                // One horn is often the longer.
                let lame = 1.0 + 0.35 * (lot(5) - 0.5) * dy.signum();
                let s = dy / half;
                if s.abs() >= 1.0 {
                    continue;
                }
                let brow = 1.0 - s * s;
                let crest = h * brow;
                let edge = 5.6 * h * lame * s * s;
                let back = (10.8 + 5.5 * h) * (0.45 + 0.55 * brow.sqrt());
                let d = dx - edge;
                let own = if d < 0.0 {
                    let t = (-d / back).min(1.0);
                    crest * (std::f64::consts::FRAC_PI_2 * t).cos().powf(1.5)
                } else {
                    // Down the front, measured straight away from its edge.
                    let leans = 11.2 * h * lame * s / half;
                    crest - 0.62 * d / leans.hypot(1.0)
                };
                best = best.max(own);
            }
        }
        best
    }

    /// A number from 0 to 1 that belongs to a square of a cell's own grid.
    fn lot(&self, node: &Node, u: f64, v: f64, n: u64) -> f64 {
        let h = derive(
            self.seed ^ node.which,
            Subsystem::Sands,
            n ^ ((u as i64 as u64) << 20) ^ ((v as i64 as u64) << 42),
        );
        (h >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Ridges along the wind. Each winds, and on the outside of every bend
    /// lies a slip face: so the steep side changes over from left to right
    /// and back, and the crest between is sharp.
    fn ridges(&self, node: &Node, x: f64, y: f64, full: f64) -> f64 {
        let (high, apart) = (node.high * 1.05, node.apart * 1.1);
        let of = |k: f64| {
            let n = self.noise(node, x / (3.4 * apart), k * 7.7, 12);
            let tall = smooth(-0.55, 0.30, n + 0.5 * (full - 0.6));
            let h = high * tall;
            if h < 0.05 {
                return 0.0;
            }
            // Broad wandering, and the winding of the crest itself.
            let wander = self.noise(node, x / (2.6 * apart), k * 3.3, 10) * 0.42;
            // (No two bends alike, and long stretches with hardly any.)
            let bend = 19.0 * high;
            let turn = std::f64::consts::TAU
                * (x / bend + 1.5 * self.noise(node, x / (1.7 * bend), k * 5.1, 11));
            let winds = smooth(-0.35, 0.40, self.noise(node, x / (2.3 * bend), k * 6.3, 13));
            let turns = turn.sin() * (0.15 + 0.85 * winds);
            let d = y - apart * (k + wander) - 1.1 * high * turns;
            // Which side slips: 32 degrees there, some 12 on the other.
            let left = 0.5 + 0.5 * (turn + 0.5).sin() * (0.3 + 0.7 * winds);
            let lean = if d > 0.0 { left } else { 1.0 - left };
            let slope = 0.20 + 0.40 * lean;
            let t = (h - d.abs() * slope).max(0.0);
            // Its foot runs out softly.
            if t < 0.18 * h {
                t * t / (0.36 * h) + 0.09 * h * (t / (0.18 * h))
            } else {
                t
            }
        };
        let k = (y / apart).round();
        (-1..=1).map(|o| of(k + f64::from(o))).fold(0.0, f64::max)
    }

    /// Stars: long dunes that run together from three to five sides and pile
    /// up where they meet (Zhang and others, 2012). A pyramid with sharp
    /// winding arms, and flat faces between them as steep as sand lies.
    fn stars(&self, node: &Node, x: f64, y: f64, full: f64) -> f64 {
        const FACE: f64 = 0.50;
        let (high, apart) = (node.high * 2.0, node.apart * 1.1);
        let mut best = 0.0f64;
        let (i, j) = ((x / apart).floor(), (y / apart).floor());
        for a in -1..=1 {
            for b in -1..=1 {
                let (u, v) = (i + f64::from(a), j + f64::from(b));
                let lot = |n: u64| self.lot(node, u, v, n);
                let tall = (0.38 + 0.62 * lot(1)) * smooth(0.0, 0.5, full - 0.6 * lot(2) + 0.25);
                if tall < 0.05 {
                    continue;
                }
                let h = high * tall;
                let (dx, dy) = (
                    x - (u + 0.2 + 0.6 * lot(3)) * apart,
                    y - (v + 0.2 + 0.6 * lot(4)) * apart,
                );
                let far = dx.hypot(dy);
                if far > 8.5 * h {
                    continue;
                }
                best = best.max(h - FACE * far);
                let arms = 3 + (lot(5) * 2.99) as u64;
                for k in 0..arms {
                    let turn = std::f64::consts::TAU
                        * ((k as f64 + 0.55 * (lot(10 + k) - 0.5)) / arms as f64 + lot(7));
                    let (s, c) = turn.sin_cos();
                    let (r, d) = (dx * c + dy * s, dy * c - dx * s);
                    if r <= 0.0 {
                        continue;
                    }
                    let reach = h * (4.0 + 4.2 * lot(20 + k));
                    let t = r / reach;
                    if t >= 1.0 {
                        continue;
                    }
                    // Down from the peak at once, then along a lower crest
                    // that sinks to nothing.
                    let crest = h * (0.42 * (1.0 - t).powi(5) + 0.58 * (1.0 - t));
                    let swing = 0.55
                        * h
                        * (t * 4.0).min(1.0)
                        * (std::f64::consts::TAU * (r / (2.9 * h) + lot(30 + k))).sin();
                    best = best.max(crest - FACE * (d - swing).abs());
                }
            }
        }
        best.max(0.0)
    }

    /// Metres that the wind has cut between the hulls it leaves of soft
    /// rock: nought on a hull's back, most in the lane beside it.
    fn hulls(&self, node: &Node, x: f64, y: f64, hard: f64, spacing: f64) -> f64 {
        let soft = 1.0 - smooth(0.34, 0.52, hard);
        let one_way = 1.0 - smooth(0.35, 0.7, node.turns);
        let cut = soft * one_way * smooth(0.8, 2.5, node.worn);
        if cut <= 0.0 {
            return 0.0;
        }
        // In broad fields with level ground between.
        let field = smooth(-0.22, 0.05, self.noise(node, x / 5200.0, y / 3100.0, 20));
        // Each country has a size of its own.
        let wide = 38.0 + 80.0 * self.lot(node, 0.0, 0.0, 90).powi(2);
        let shows = 1.0 - smooth(0.12, 0.35, spacing / wide);
        if field * shows <= 0.0 {
            return 0.0;
        }
        let long = 4.0 * wide;
        // Rows of hulls, each row set off against the next.
        let row = (y / (1.55 * wide)).round();
        let mut stands = 0.0f64;
        for r in [row - 1.0, row, row + 1.0] {
            let set = self.noise(node, r * 9.1, 3.3, 21) * 3.0;
            let k = (x / (1.35 * long) + set).round();
            for c in [k - 1.0, k, k + 1.0] {
                let lot = |n: f64| self.noise(node, r * 5.3 + n, c * 7.9 + 0.5, 22) + 0.5;
                let size = 0.55 + 0.75 * lot(0.31).clamp(0.0, 1.0);
                let (dx, dy) = (
                    (x - (c - set) * 1.35 * long) / (0.5 * long * size),
                    (y - (r + 0.35 * (lot(0.77) - 0.5)) * 1.55 * wide) / (0.5 * wide * size),
                );
                // Blunt towards the wind, drawn out behind it.
                let dx = if dx < 0.0 { dx * 1.7 } else { dx * 0.82 };
                let taper = 1.0 - 0.45 * dx.clamp(0.0, 1.0);
                let over = 1.0 - dx * dx - (dy / taper) * (dy / taper);
                stands = stands.max(smooth(0.0, 0.62, over) * size.sqrt());
            }
        }
        // As high as the root of their breadth.
        let high = 1.25 * wide.sqrt();
        high * cut * field * shows * (1.0 - stands.min(1.0))
    }

    /// The dunes at a place, in a word, if it lies among them.
    pub fn name(&self, direction: DVec3, blown: f64) -> Option<&'static str> {
        if blown < -0.45 {
            let node = self.node(PatchId::containing(direction, LEVEL));
            return Some(if node.hard < 0.42 && node.turns < 0.5 && node.worn > 1.5 {
                "Wind-cut desert"
            } else {
                "Stone desert"
            });
        }
        if blown < 0.4 {
            return None;
        }
        let node = self.node(PatchId::containing(direction, LEVEL));
        Some(match node.turns {
            t if t > 0.74 => "Star dunes",
            t if t > 0.36 => "Long dunes",
            _ if node.sand < 7.0 => "Crescent dunes",
            _ => "Dune sea",
        })
    }

    /// Where dunes of a form stand, for whoever wants to see them: directions
    /// with the metres of sand there, the most first. Below nought: metres
    /// that the wind has taken, where the rock is soft.
    pub fn places(&self, form: &str) -> Vec<(DVec3, f64)> {
        let mut all: Vec<(DVec3, f64)> = (0..self.cells.len())
            .filter(|c| self.cells[*c].sand > 2.0 || self.cells[*c].worn > 1.0)
            .map(|c| self.node(id_of(c)))
            .filter(|n| match form {
                "across" => n.sand > 9.0 && n.turns < 0.25,
                "crescents" => (2.0..6.0).contains(&n.sand) && n.turns < 0.25,
                "along" => n.sand > 6.0 && (0.48..0.62).contains(&n.turns),
                "stars" => n.sand > 6.0 && n.turns > 0.86,
                "hulls" => n.worn > 1.8 && n.hard < 0.34 && n.turns < 0.35,
                "stones" => n.worn > 1.2 && n.hard > 0.5,
                _ => false,
            })
            .map(|n| (n.at, if n.sand > 2.0 { n.sand } else { -n.worn }))
            .collect();
        all.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn earth() -> &'static Planet {
        static EARTH: std::sync::OnceLock<Planet> = std::sync::OnceLock::new();
        EARTH.get_or_init(|| Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH))
    }

    #[test]
    fn no_sand_is_lost_and_deserts_are_partly_sand() {
        let planet = earth();
        planet.rivers();
        let began = std::time::Instant::now();
        let sands = planet.sands().unwrap();
        println!("worked out in {:.1} s", began.elapsed().as_secs_f64());
        let [took, dropped, sea] = sands.moved;
        println!("took {took:.0} km3, dropped {dropped:.0}, into the sea {sea:.0}");
        assert!((took - dropped - sea).abs() < 0.01 * took, "sand was lost");
        let (mut land, mut dry, mut sandy, mut worn, mut most) = (0, 0, 0, 0, 0.0f32);
        for (c, cell) in sands.cells.iter().enumerate() {
            let at = id_of(c).direction(1, 1, 2);
            let height = planet.unwatered(at, 6000.0).value;
            if height < 0.0 {
                continue;
            }
            land += 1;
            let rain = crate::biome::climate(at.as_vec3(), height as f32, planet.pull()).rain;
            dry += usize::from(rain < 0.18);
            sandy += usize::from(cell.sand > 2.0 && rain < 0.18);
            worn += usize::from(cell.worn > 0.6);
            most = most.max(cell.sand);
        }
        println!(
            "{:.1}% of the land is dry; of that {:.0}% is sand, {:.0}% stripped; most {most:.0} m",
            100.0 * dry as f64 / land as f64,
            100.0 * sandy as f64 / dry as f64,
            100.0 * worn as f64 / dry as f64,
        );
        for form in ["across", "crescents", "along", "stars", "hulls", "stones"] {
            println!("{form}: {} places", sands.places(form).len());
        }
        // Earth's deserts are sand for about a fifth.
        assert!((0.08..0.45).contains(&(sandy as f64 / dry as f64)));
        for form in ["across", "along", "stars"] {
            assert!(!sands.places(form).is_empty(), "no {form}");
        }
    }

    #[test]
    fn dunes_are_no_steeper_than_sand_lies_and_have_a_gentle_back() {
        let planet = earth();
        let sands = planet.sands().unwrap();
        for form in ["across", "crescents", "along", "stars"] {
            let Some(&(at, metres)) = sands.places(form).first() else {
                continue;
            };
            let node = sands.node(PatchId::containing(at, LEVEL));
            let (mut worst, mut top, mut wrong, mut asked): (f64, f64, _, _) = (0.0, 0.0, 0, 0);
            let mut low = f64::MAX;
            for k in 0..6000 {
                let turn = 2.4 * f64::from(k);
                let far = 30.0 * f64::from(k).sqrt() / planet.radius;
                let d =
                    (at + (node.along * turn.cos() + node.across * turn.sin()) * far).normalize();
                let (h, _, _) = sands.at(d, 1.0, || 0.0);
                (top, low) = (top.max(h.value), low.min(h.value));
                let steep = h.slope.length() / planet.radius;
                asked += 1;
                // (At a crest and in the lap of two cells it may be more.)
                wrong += usize::from(steep > 0.80);
                worst = worst.max(steep);
            }
            println!(
                "{form}: {metres:.0} m of sand; from {low:.1} to {top:.1} m, {:.0} m apart; steepest {worst:.2}, {wrong} of {asked} too steep",
                node.apart
            );
            // (Stars are nearly all crests.)
            let few = if form == "stars" { 30 } else { 50 };
            assert!(wrong * few < asked, "{form}: {wrong} of {asked}");
            assert!(top - low > 3.0, "{form} is flat");
        }
    }

    #[test]
    fn rivers_stay_clear_of_sand() {
        let planet = earth();
        let rivers = planet.rivers().unwrap();
        let (mut wet, mut buried) = (0, 0);
        for (at, _) in rivers.sand_in_dry_country(LOAD).step_by(97).take(4000) {
            let (_, water, blown) = planet.ground_water_and_sand(at, 2.0);
            if water.is_some_and(|w| w.deep > 0.0) {
                wet += 1;
                buried += usize::from(blown != 0.0);
            }
        }
        println!("{wet} wet places in dry country, {buried} with sand on them");
        assert!(wet > 50 && buried == 0);
    }

    /// What sand costs whoever makes ground.
    #[test]
    #[ignore = "a clock, not a check"]
    fn how_long_dunes_take() {
        let planet = earth();
        let sands = planet.sands().unwrap();
        let dunes = sands.places("across");
        let plain: Vec<_> = (0..400)
            .map(|k| sands.node(id_of(k * 977)).at)
            .filter(|d| !sands.near(*d) && planet.height(*d, 1000.0).value > 50.0)
            .collect();
        for (what, all) in [
            (
                "dunes",
                dunes.iter().map(|d| d.0).take(40).collect::<Vec<_>>(),
            ),
            ("plain", plain.into_iter().take(40).collect()),
        ] {
            let clock = std::time::Instant::now();
            for d in &all {
                let id = PatchId::containing(*d, 13);
                std::hint::black_box(crate::patch::PatchData::generate(planet, id));
            }
            let each = clock.elapsed().as_secs_f64() * 1000.0 / all.len() as f64;
            println!("{what}: {each:.1} ms a patch");
        }
    }
}
