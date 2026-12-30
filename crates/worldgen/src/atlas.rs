//! The atlas: what is worked out once for a whole world, and kept.
//!
//! The plates are asked about every place on a grid that covers the six
//! faces of the planet, and the answers are stored. The terrain then reads
//! large shapes from here, smoothly between the grid's points, and adds its
//! own fine detail. The grid is the same for every computer and every
//! setting of quality: it is part of what a seed means.
//!
//! Later, the world's history will be stepped through time on this grid.

use crate::cube::{Face, even_out, unit};
use crate::drainage::windward;
use crate::field::Field;
use crate::plates::Plates;
use crate::seed::{Subsystem, derive};
use glam::DVec3;
use std::cell::RefCell;
use std::f64::consts::FRAC_PI_4;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Squares along one side of a face: about 26 km each at Earth's size.
pub const CELLS: usize = 384;
/// Points kept beyond each edge of a face, for reading smoothly near it.
const PAD: usize = 2;
const SIDE: usize = CELLS + 1 + 2 * PAD;
const CHANNELS: usize = 23;
/// What is kept for one grid point.
type Point = [f32; CHANNELS];

/// What the atlas says about one place. Each comes with its slope.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    /// Above zero: continent. Below: ocean floor. See `plates::Place::crust`.
    pub crust: Field,
    /// Metres that meetings of plates and hot spots add or take away.
    pub relief: Field,
    /// From 0 to 1: how much mountains are being built.
    pub belt: Field,
    /// From 0 to 1.
    pub volcanic: Field,
    /// From 0 to 1: old, stable middle of a continent.
    pub core: Field,
    /// How thick mountains stand in this stretch of a belt: chains of them, with
    /// lower country between.
    pub chains: Field,
    /// From 0 on plains to 1 in broken country, before mountains.
    pub rough: Field,
}

/// How odd the soil is, and how much crystal it holds, at a middling place.
const ODD_AT_LARGE: f64 = 0.42;
const VEINS_AT_LARGE: f64 = 0.35;

/// Why the soil of a place is not like others: rock has made it so. What grows
/// or lies there by rain, warmth and the lie of the land is told in `ground.rs`.
struct Causes {
    /// From 0 to 1: how far the soil is from ordinary.
    odd: f64,
    /// From 0 to 1: how much hot or salt water has left crystals there.
    veins: f64,
    /// What has made it odd: near 0 fire, near a half the oil of old sea mud
    /// before a range, near 1 rock of the deep, or soil that has been rained
    /// on since before there were beasts.
    which: f64,
}

impl Causes {
    fn of(at: &Sample, grain: &crate::folds::Grain, rain: f32, high: f32) -> Self {
        let up = |from: f64, to: f64, x: f64| crate::plates::smooth(from, to, x);
        let (folded, rain) = (grain.folded.value, f64::from(rain));
        let (core, belt) = (at.core.value, at.belt.value);
        // Fresh lava, ash and sour gas.
        let fire = up(0.15, 0.7, at.volcanic.value).max(0.45 * grain.traps.value);
        // Where a range has pressed the land before it down, sea mud was buried
        // deep enough to cook, and what came of it seeps up again.
        let oil = up(150.0, 700.0, folded)
            * (1.0 - up(1200.0, 2400.0, folded))
            * (1.0 - up(0.04, 0.25, belt))
            * (1.0 - 0.7 * core);
        // The floor of a sea that closed, pushed up between two lands: rock
        // full of metals that few plants bear.
        let deep = up(1500.0, 3800.0, folded) * libm::exp(-grain.rest / 160.0) * 0.8;
        // The oldest land, where it is wet: all that feeds has been washed out.
        let poor = 0.75 * up(0.55, 1.0, core) * up(0.42, 0.66, rain);
        let all = [(fire, 0.08), (oil, 0.5), (deep.max(poor), 0.92)];
        let sum: f64 = all.iter().map(|a| a.0 * a.0).sum();
        let which = all.iter().map(|a| a.0 * a.0 * a.1).sum::<f64>() + 0.02 * 0.5;
        // Hot water runs under fire and in the roots of old ranges that have worn
        // down to it; salt and gypsum stay behind in low dry land.
        let roots = up(900.0, 2600.0, folded) * up(30.0, 90.0, grain.rest);
        let dry = (1.0 - up(0.10, 0.34, rain)) * (1.0 - up(500.0, 1400.0, f64::from(high)));
        Self {
            odd: 1.0 - (1.0 - fire) * (1.0 - oil) * (1.0 - deep.max(poor)),
            veins: 1.0 - (1.0 - 0.7 * fire) * (1.0 - 0.8 * roots) * (1.0 - 0.8 * dry),
            which: which / (sum + 0.02),
        }
    }
}

pub struct Atlas {
    /// Face after face, row after row.
    points: Vec<Point>,
    /// A number of its own, by which what is remembered of it is found.
    name: u64,
}

fn new_name() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The direction of a grid point, which may lie a little beyond its face.
fn direction(face: Face, i: usize, j: usize) -> DVec3 {
    let place = |k: usize| even_out((k as f64 - PAD as f64) * 2.0 / CELLS as f64 - 1.0);
    let [out, u, v] = face.axes().map(|a| a.as_dvec3());
    unit(out + u * place(i) + v * place(j))
}

/// Shapes of the land that are far wider than the grid's squares: read from
/// here they need not be worked out anew for every point of the ground.
struct Wide {
    chains: f64,
    rough: f64,
    /// Folds by which those of the last push, and of the one before, swing.
    swing: [f64; 2],
    /// From 0 to 1: how high the folds rise here; each dies out somewhere.
    runs: f64,
    /// Metres that the layers of rock sag and arch over whole countries.
    level: f64,
}

impl Wide {
    fn of(world: u64, d: DVec3) -> Self {
        let n = |often: f64, by: f64, part: Subsystem, k: u64| {
            crate::noise::value(d * often + DVec3::splat(by), derive(world, part, k))
        };
        let step = |from: f64, to: f64, x: f64| crate::plates::smooth(from, to, x);
        let stretch = step(-0.45, 0.25, n(9.0, 11.7, Subsystem::MountainBelts, 0));
        let chains = Field::constant(n(26.0, 4.9, Subsystem::MountainBelts, 1)).ridge(1.6);
        let swing = |k: u64| {
            1.1 * n(86.0, 0.0, Subsystem::Folds, k) + 0.3 * n(150.0, 0.0, Subsystem::Folds, k + 1)
        };
        Self {
            chains: (stretch * 0.65 + 0.35) * (chains.value * 0.8 + 0.2),
            rough: step(-0.15, 0.40, n(14.0, 3.3, Subsystem::Roughness, 0)),
            swing: [swing(0), swing(10)],
            runs: step(-0.42, 0.10, n(122.0, 0.0, Subsystem::Folds, 2)),
            level: 400.0 * n(3.0, 3.7, Subsystem::Rock, 0)
                + 1500.0 * n(40.0, 8.8, Subsystem::Rock, 1),
        }
    }
}

/// The plates' answer for one grid point: an average over the point and
/// four places around it, so that nothing finer than the grid is kept by
/// chance. The places depend on the direction alone, so a point on the edge
/// of two faces gets the same answer from both.
fn point(plates: &Plates, d: DVec3) -> Point {
    const STEP: f64 = 0.75 * std::f64::consts::FRAC_PI_2 / CELLS as f64;
    let least = if d.x.abs() <= d.y.abs() && d.x.abs() <= d.z.abs() {
        DVec3::X
    } else if d.y.abs() <= d.z.abs() {
        DVec3::Y
    } else {
        DVec3::Z
    };
    let a = unit(d.cross(least));
    let b = d.cross(a);
    let mut total = [0.0f64; CHANNELS];
    for (offset, weight) in [
        (DVec3::ZERO, 2.0),
        (a * STEP, 1.0),
        (a * -STEP, 1.0),
        (b * STEP, 1.0),
        (b * -STEP, 1.0),
    ] {
        let at = unit(d + offset);
        let wide = Wide::of(plates.settings.seed, at);
        let shores = crate::coasts::lies(plates, at);
        let here = plates.at(shores.from);
        let values = [
            here.crust,
            here.relief,
            here.belt,
            here.volcanic,
            here.core,
            wide.chains,
            wide.rough,
            shores.moved,
            shores.armed,
            here.across + wide.swing[0] * crate::folds::APART[0],
            here.folded,
            here.once + wide.swing[1] * crate::folds::APART[1],
            here.crossed,
            here.rest,
            here.traps,
            wide.runs,
            wide.level,
            // What `skies` finds out: rain and warmth first.
            0.0,
            0.0,
            here.shakes,
            0.0,
            0.0,
            0.0,
        ];
        for (sum, value) in total.iter_mut().zip(values) {
            *sum += value * weight / 6.0;
        }
    }
    total.map(|t| t as f32)
}

/// Weights of four neighbouring points for a place `t` of the way from the
/// second to the third, and how the weights change with `t`. The curve goes
/// through the points themselves.
fn weights(t: f64) -> ([f64; 4], [f64; 4]) {
    let (t2, t3) = (t * t, t * t * t);
    (
        [
            0.5 * (-t3 + 2.0 * t2 - t),
            0.5 * (3.0 * t3 - 5.0 * t2 + 2.0),
            0.5 * (-3.0 * t3 + 4.0 * t2 + t),
            0.5 * (t3 - t2),
        ],
        [
            0.5 * (-3.0 * t2 + 4.0 * t - 1.0),
            0.5 * (9.0 * t2 - 10.0 * t),
            0.5 * (-9.0 * t2 + 8.0 * t + 1.0),
            0.5 * (3.0 * t2 - 2.0 * t),
        ],
    )
}

impl Atlas {
    /// Asks the plates about every grid point. All processor cores share the
    /// work; the result does not depend on how many there are.
    /// The atlas of a world: read from the folder where rivers are kept, or
    /// made now and kept there. `hangs_on` is all that these plates came of.
    ///
    /// Some thirty of its points are worked out all the same and must be those
    /// of the file, to the last bit: so a world that is made otherwise some day
    /// is not given an old atlas.
    pub(crate) fn of(plates: &Plates, hangs_on: &[u64]) -> Self {
        let mut head: Vec<u8> = b"TCATLAS2".to_vec();
        for v in [
            u64::from(crate::GENERATOR_VERSION),
            SIDE as u64,
            CHANNELS as u64,
        ]
        .iter()
        .chain(hangs_on)
        {
            head.extend(v.to_le_bytes());
        }
        let count = 6 * SIDE * SIDE;
        for k in (0..count).step_by(count / 31) {
            let at = direction(Face::ALL[k / SIDE / SIDE], k % SIDE, k / SIDE % SIDE);
            for v in point(plates, at) {
                head.extend(v.to_le_bytes());
            }
        }
        let numbers = crate::rivers::kept::numbers("atlas", head, count * CHANNELS, || {
            Self::build(plates).skies(plates).points.into_flattened()
        });
        Self {
            points: numbers.as_chunks::<CHANNELS>().0.to_vec(),
            name: new_name(),
        }
    }

    pub fn build(plates: &Plates) -> Self {
        let mut points = vec![[0.0f32; CHANNELS]; 6 * SIDE * SIDE];
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
        let mut shares: Vec<Vec<(usize, &mut [Point])>> =
            (0..workers).map(|_| Vec::new()).collect();
        for (row, line) in points.chunks_mut(SIDE).enumerate() {
            shares[row % workers].push((row, line));
        }
        std::thread::scope(|scope| {
            for share in shares {
                scope.spawn(move || {
                    for (row, line) in share {
                        let face = Face::ALL[row / SIDE];
                        for (i, value) in line.iter_mut().enumerate() {
                            *value = point(plates, direction(face, i, row % SIDE));
                        }
                    }
                });
            }
        });
        Self {
            points,
            name: new_name(),
        }
    }

    /// Reads the atlas in a direction from the planet's centre, which need
    /// not have length 1.
    pub fn at(&self, d: DVec3) -> Sample {
        Self::sample(self.read::<0, 7>(d))
    }

    fn sample([crust, relief, belt, volcanic, core, chains, rough]: [Field; 7]) -> Sample {
        // A smooth curve through points overshoots a little beside a steep
        // step. Shares cannot go below nothing.
        Sample {
            crust,
            relief,
            belt: belt.at_least(0.0),
            volcanic: volcanic.at_least(0.0),
            core: core.at_least(0.0),
            chains: chains.at_least(0.0),
            rough: rough.at_least(0.0).at_most(1.0),
        }
    }

    /// How much small bays and capes move the shore there, and how far arms of
    /// the sea reach in: see `coasts.rs`.
    pub(crate) fn shores(&self, d: DVec3) -> [Field; 2] {
        self.read::<7, 2>(d).map(|f| f.at_least(0.0))
    }

    /// How the land was pushed together there: see `folds.rs`.
    pub fn grain(&self, d: DVec3) -> crate::folds::Grain {
        Self::pushed(self.read::<9, 10>(d))
    }

    fn pushed(all: [Field; 10]) -> crate::folds::Grain {
        let [
            across,
            folded,
            once,
            crossed,
            rest,
            traps,
            runs,
            level,
            rain,
            warmth,
        ] = all;
        crate::folds::Grain {
            across,
            folded: folded.at_least(0.0),
            once,
            crossed: crossed.at_least(0.0),
            rest: rest.value.max(0.0),
            traps: traps.at_least(0.0).at_most(1.0),
            runs: runs.at_least(0.0).at_most(1.0),
            level,
            rain: rain.value.clamp(0.0, 1.0),
            warmth: warmth.value,
        }
    }

    /// From 0 to 1: how much the ground shakes there.
    pub fn shakes(&self, d: DVec3) -> f64 {
        self.read::<19, 1>(d)[0].value.clamp(0.0, 1.0)
    }

    /// Rain, and warmth at the sea's level.
    pub(crate) fn sky(&self, d: DVec3) -> (f64, f64) {
        let [rain, warmth] = self.read::<17, 2>(d).map(|f| f.value);
        (rain.clamp(0.0, 1.0), warmth)
    }

    /// The climate there at the sea's level, but for what changes within a few
    /// miles: its pockets are not told, and its crystal only by how much more
    /// there is than elsewhere (`biome::pockets`).
    pub(crate) fn climate(&self, d: DVec3) -> crate::biome::Climate {
        let [rain, warmth, _, strange, crystal, kind] =
            self.read::<17, 6>(d).map(|f| f.value as f32);
        crate::biome::Climate {
            warmth,
            rain: rain.clamp(0.0, 1.0),
            pocket: 0.0,
            strange,
            kind: kind.clamp(0.0, 1.0),
            crystal,
        }
    }

    /// The wind carries the rain in from the sea: where it climbs a range it
    /// lets it fall, behind the range it has little left, and far from any sea
    /// it has shed most of it on the way. (By the belts of a world that turns
    /// in a day as Earth's; a planet does not know its own day yet.)
    fn skies(mut self, plates: &Plates) -> Self {
        let radius = plates.settings.radius;
        let weather = crate::weather::Weather::new(crate::weather::Settings {
            seed: plates.settings.seed,
            day: 86_400.0,
            radius,
        });
        // What a range stands at large: its high ground and half its peaks.
        let stands = |d: DVec3| {
            let s = self.at(d);
            let land = Plates::plain(s.crust).value + s.relief.value;
            (land + 1500.0 * s.belt.value) as f32
        };
        const RAIN: usize = 17;
        let all: Vec<[f32; 7]> = (0..self.points.len())
            .map(|k| {
                let d = direction(Face::ALL[k / SIDE / SIDE], k % SIDE, k / SIDE % SIDE);
                let own = stands(d);
                let sky = crate::biome::climate(d.as_vec3(), 0.0, plates.settings_pull());
                if own < -200.0 {
                    return [sky.rain, sky.warmth, sky.strange, 0.0, sky.kind, 0.0, 0.0];
                }
                let wind = weather.belt_wind(d);
                let strong = (wind.length() / crate::weather::BELT_WIND).min(1.0);
                let from = -wind.normalize_or_zero();
                let upwind = |far: f64| stands(unit(d + from * (far / radius)));
                let before = [60.0e3, 110.0e3, 180.0e3, 280.0e3, 400.0e3].map(upwind);
                let falls = windward(own.max(0.0), &before.map(|h| h.max(0.0)), strong as f32);
                // How many of these lie on land: none by a windward shore.
                let inland = [250.0e3, 500.0e3, 900.0e3, 1400.0e3, 2000.0e3]
                    .iter()
                    .take_while(|far| upwind(**far) > 0.0)
                    .count();
                let share = falls * (1.18 - 0.085 * inland as f32 * strong as f32);
                let rain = sky.rain * share;
                let grain = self.grain(d);
                let why = Causes::of(&self.at(d), &grain, rain, own);
                let [folded, crossed] = grain.shows(radius);
                // Odd soil has a cause in the rock; chance only says where in it.
                [
                    rain,
                    sky.warmth,
                    sky.strange + (0.17 * (why.odd - ODD_AT_LARGE)) as f32,
                    (0.13 * (why.veins - VEINS_AT_LARGE)) as f32,
                    why.which as f32 + 0.30 * (sky.kind - 0.5),
                    folded as f32,
                    crossed as f32,
                ]
            })
            .collect();
        for (point, rain) in self.points.iter_mut().zip(all) {
            point[RAIN..RAIN + 2].copy_from_slice(&rain[..2]);
            // (Between them stands how much the ground shakes.)
            point[RAIN + 3..].copy_from_slice(&rain[2..5]);
            // The metres that were piled up have told all that they can.
            (point[10], point[12]) = (rain[5], rain[6]);
        }
        self
    }

    /// `N` of the channels, the `FIRST` and those behind it.
    #[inline]
    fn read<const FIRST: usize, const N: usize>(&self, d: DVec3) -> [Field; N] {
        let at = Stencil::at(d, CELLS);
        let base = at.face as usize * SIDE * SIDE;
        at.read::<FIRST, N, CHANNELS>(|j, i| {
            let row = base + (j + PAD - 1) * SIDE + i + PAD - 1;
            self.points[row..row + 4].try_into().expect("four points")
        })
    }

    /// What the plates built at a place, with the capes and bays of its shores
    /// from the widest down to some six kilometres, for ground whose points lie
    /// close together (`coasts.rs`). Each square of the grid is worked out on
    /// a grid sixteen times as fine when first somebody stands in it, and is
    /// read from there by all that follow.
    pub(crate) fn near(&self, world: u64, d: DVec3) -> Near {
        let at = Stencil::at(d, CELLS * FINER);
        let (a, b) = (at.i / FINER, at.j / FINER);
        let key = (self.name, (at.face as usize * CELLS + b) * CELLS + a);
        let tile = TILES.with(|tiles| {
            let mut tiles = tiles.borrow_mut();
            let k = tiles.iter().position(|t| t.0 == key)?;
            tiles[..=k].rotate_right(1);
            Some(tiles[0].1.clone())
        });
        let tile = tile.unwrap_or_else(|| {
            let made = Rc::new(self.tile(world, at.face, a, b));
            TILES.with(|tiles| {
                let mut tiles = tiles.borrow_mut();
                tiles.truncate(TILES_KEPT - 1);
                tiles.insert(0, (key, made.clone()));
            });
            made
        });
        let (i, j) = (a * FINER, b * FINER);
        let all = at.read::<0, NEAR, NEAR>(|y, x| {
            let row = (y - j) * TILE + x - i;
            tile[row..row + 4].try_into().expect("four points")
        });
        let part = |k: usize| all[k];
        Near {
            place: Self::sample(std::array::from_fn(part)),
            shores: [part(7), part(8)].map(|f| f.at_least(0.0)),
            grain: Self::pushed(std::array::from_fn(|k| part(9 + k))),
        }
    }

    fn tile(&self, world: u64, face: Face, a: usize, b: usize) -> Vec<[f32; NEAR]> {
        let (cells, [out, u, v]) = ((CELLS * FINER) as f64, face.axes().map(|a| a.as_dvec3()));
        let place =
            |k: usize, by: usize| even_out(((by * FINER + k) as f64 - 1.0) * 2.0 / cells - 1.0);
        (0..TILE * TILE)
            .map(|k| {
                let d = unit(out + u * place(k % TILE, a) + v * place(k / TILE, b));
                let s = crate::coasts::wide_bays(world, self, d, 0.0);
                let mut all = [0.0; NEAR];
                let built = [
                    s.crust, s.relief, s.belt, s.volcanic, s.core, s.chains, s.rough,
                ];
                for (to, from) in all.iter_mut().zip(built) {
                    *to = from.value as f32;
                }
                for (to, from) in all[7..].iter_mut().zip(self.read::<7, 12>(d)) {
                    *to = from.value as f32;
                }
                all
            })
            .collect()
    }
}

/// How many times finer the grid is that ground close by is read from; points
/// along the side of one square of it, with those that reading needs beyond its
/// edges; and how many squares each worker remembers.
const FINER: usize = 16;
const TILE: usize = FINER + 3;
const TILES_KEPT: usize = 40;
/// What is kept of each point there: the first of the atlas's own numbers.
const NEAR: usize = 19;
type Tile = ((u64, usize), Rc<Vec<[f32; NEAR]>>);

thread_local! {
    static TILES: RefCell<Vec<Tile>> = const { RefCell::new(Vec::new()) };
}

/// All that ground close by asks of the plates.
pub(crate) struct Near {
    pub place: Sample,
    pub shores: [Field; 2],
    pub grain: crate::folds::Grain,
}

/// The sixteen points of a grid round a place, and what each counts there.
struct Stencil {
    face: Face,
    /// The square of the face that the place lies in.
    i: usize,
    j: usize,
    x: ([f64; 4], [f64; 4]),
    y: ([f64; 4], [f64; 4]),
    slopes: [DVec3; 2],
}

impl Stencil {
    #[inline]
    fn at(d: DVec3, cells: usize) -> Self {
        let [x, y, z] = d.abs().to_array();
        let face = if x >= y && x >= z {
            [Face::XPos, Face::XNeg][usize::from(d.x < 0.0)]
        } else if y >= z {
            [Face::YPos, Face::YNeg][usize::from(d.y < 0.0)]
        } else {
            [Face::ZPos, Face::ZNeg][usize::from(d.z < 0.0)]
        };
        let [out, u, v] = face.axes().map(|a| a.as_dvec3());
        let depth = d.dot(out);
        // Where on the face, from -1 to 1 each way, evened out as the patches are.
        let place = |axis: DVec3| {
            let flat = d.dot(axis) / depth;
            let slope = (axis - out * flat) / depth;
            let even = libm::atan(flat) / FRAC_PI_4;
            let at = (even + 1.0) * 0.5 * cells as f64;
            let per_flat = 0.5 * cells as f64 / FRAC_PI_4 / (1.0 + flat * flat);
            (at, slope * per_flat)
        };
        let ((x, x_slope), (y, y_slope)) = (place(u), place(v));
        let first = |c: f64| (c.max(0.0) as usize).min(cells - 1);
        let (i, j) = (first(x), first(y));
        Self {
            face,
            i,
            j,
            x: weights(x - i as f64),
            y: weights(y - j as f64),
            slopes: [x_slope, y_slope],
        }
    }

    /// `row(j, i)`: four points in a row; it is asked for one square more than
    /// there is before the place's own, so that no number goes below nought.
    #[inline]
    fn read<'a, const FIRST: usize, const N: usize, const ALL: usize>(
        &self,
        row: impl Fn(usize, usize) -> &'a [[f32; ALL]; 4],
    ) -> [Field; N] {
        let ((wx, dx), (wy, dy)) = (self.x, self.y);
        // Each row of four first, then the four rows.
        let (mut value, mut by_x, mut by_y) = ([0.0f64; N], [0.0f64; N], [0.0f64; N]);
        for b in 0..4 {
            let row = row(self.j + b, self.i);
            for c in 0..N {
                let t = |a: usize| f64::from(row[a][FIRST + c]);
                let (p, q, r, s) = (t(0), t(1), t(2), t(3));
                let along = wx[0] * p + wx[1] * q + wx[2] * r + wx[3] * s;
                let turns = dx[0] * p + dx[1] * q + dx[2] * r + dx[3] * s;
                value[c] += wy[b] * along;
                by_x[c] += wy[b] * turns;
                by_y[c] += dy[b] * along;
            }
        }
        std::array::from_fn(|c| Field {
            value: value[c],
            slope: self.slopes[0] * by_x[c] + self.slopes[1] * by_y[c],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plates::Settings;

    fn plates(seed: u64) -> Plates {
        Plates::new(Settings {
            seed,
            radius: 6_371_000.0,
            count: None,
            gravity: crate::gravity::EARTH,
            ocean: 0.6,
            hot_spots: 8,
        })
    }

    fn places(count: u32) -> impl Iterator<Item = DVec3> {
        (0..count).map(move |i| {
            let y = 1.0 - (2.0 * f64::from(i) + 1.0) / f64::from(count);
            let r = (1.0 - y * y).sqrt();
            let a = f64::from(i) * 2.399_963_229_728_653;
            DVec3::new(r * libm::cos(a), y, r * libm::sin(a))
        })
    }

    #[test]
    fn the_atlas_agrees_with_the_plates_and_with_itself() {
        let world = plates(1);
        let began = std::time::Instant::now();
        let atlas = Atlas::build(&world);
        println!("built in {:.1} s", began.elapsed().as_secs_f64());
        let again = Atlas::build(&world);
        assert!(atlas.points == again.points);

        let (mut off, mut worst_slope) = (Vec::new(), 0.0f64);
        for d in places(4000) {
            let here = atlas.at(d);
            let truth = world.at(crate::coasts::lies(&world, d).from);
            off.push((here.relief.value + Plates::plain(here.crust).value - truth.height).abs());
            // The slope that is handed out is the slope that is there.
            for axis in DVec3::AXES {
                let e = 1e-7;
                let measured = (atlas.at(d + axis * e).relief.value
                    - atlas.at(d - axis * e).relief.value)
                    / (2.0 * e);
                let error = (here.relief.slope.dot(axis) - measured).abs();
                worst_slope = worst_slope.max(error / (1.0 + here.relief.slope.length()));
            }
        }
        off.sort_by(f64::total_cmp);
        println!(
            "height from the atlas against the plates: half of all places within {:.0} m, nine in ten within {:.0} m; slopes off by at most {:.5} of themselves",
            off[2000], off[3600], worst_slope
        );
        assert!(off[2000] < 60.0 && off[3600] < 600.0);
        assert!(worst_slope < 1e-3);
    }

    #[test]
    fn faces_meet_without_a_step() {
        let atlas = Atlas::build(&plates(2));
        let mut worst = 0.0f64;
        // Along the edge between two faces, a hair to either side.
        for k in 0..2000 {
            let t = -1.0 + 2.0 * (f64::from(k) + 0.5) / 2000.0;
            for (a, b, c) in [
                (DVec3::X, DVec3::Y, DVec3::Z),
                (DVec3::Y, DVec3::Z, DVec3::X),
            ] {
                let on = |lean: f64| atlas.at(a * (1.0 + lean) + b * (1.0 - lean) + c * t);
                let (one, other) = (on(1e-9), on(-1e-9));
                worst = worst.max((one.relief.value - other.relief.value).abs());
                worst = worst.max((one.crust.value - other.crust.value).abs() * 4650.0);
            }
        }
        println!("largest step where two faces meet: {worst:.4} m");
        assert!(worst < 0.05);
    }
}
