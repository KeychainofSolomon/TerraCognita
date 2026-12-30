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
use glam::DVec3;
use std::f64::consts::FRAC_PI_4;

/// Squares along one side of a face: about 26 km each at Earth's size.
pub const CELLS: usize = 384;
/// Points kept beyond each edge of a face, for reading smoothly near it.
const PAD: usize = 2;
const SIDE: usize = CELLS + 1 + 2 * PAD;
const CHANNELS: usize = 18;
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
}

/// Why the soil of a place is not like others: rock has made it so. What grows
/// or lies there by rain, warmth and the lie of the land is told in `ground.rs`.
#[derive(Clone, Copy, Debug)]
pub struct Causes {
    /// From 0 to 1: how far the soil is from ordinary.
    pub odd: f64,
    /// From 0 to 1: how much hot or salt water has left crystals there.
    pub veins: f64,
    /// What has made it odd: near 0 fire, near a half the oil of old sea mud
    /// before a range, near 1 rock of the deep, or soil that has been rained
    /// on since before there were beasts.
    pub which: f64,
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
}

/// The direction of a grid point, which may lie a little beyond its face.
fn direction(face: Face, i: usize, j: usize) -> DVec3 {
    let place = |k: usize| even_out((k as f64 - PAD as f64) * 2.0 / CELLS as f64 - 1.0);
    let [out, u, v] = face.axes().map(|a| a.as_dvec3());
    unit(out + u * place(i) + v * place(j))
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
        let shores = crate::coasts::lies(plates, unit(d + offset));
        let here = plates.at(shores.from);
        let values = [
            here.crust,
            here.relief,
            here.belt,
            here.volcanic,
            here.core,
            shores.moved,
            shores.armed,
            here.across,
            here.folded,
            here.once,
            here.crossed,
            here.rest,
            here.traps,
            here.shakes,
            // Rain, and what the rock does to the soil: see `skies`.
            1.0,
            0.0,
            0.0,
            0.5,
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
        Self { points }
    }

    /// Reads the atlas in a direction from the planet's centre, which need
    /// not have length 1.
    pub fn at(&self, d: DVec3) -> Sample {
        let [crust, relief, belt, volcanic, core] = self.read::<0, 5>(d);
        // A smooth curve through points overshoots a little beside a steep
        // step. Shares cannot go below nothing.
        Sample {
            crust,
            relief,
            belt: belt.at_least(0.0),
            volcanic: volcanic.at_least(0.0),
            core: core.at_least(0.0),
        }
    }

    /// How much small bays and capes move the shore there, and how far arms of
    /// the sea reach in: see `coasts.rs`.
    pub(crate) fn shores(&self, d: DVec3) -> [Field; 2] {
        self.read::<5, 2>(d).map(|f| f.at_least(0.0))
    }

    /// How the land was pushed together there: see `folds.rs`.
    pub fn grain(&self, d: DVec3) -> crate::folds::Grain {
        let [across, folded, once, crossed, rest, traps] = self.read::<7, 6>(d);
        crate::folds::Grain {
            across,
            folded,
            once,
            crossed,
            rest: rest.value.max(0.0),
            traps: traps.at_least(0.0).at_most(1.0),
        }
    }

    /// From 0 to 1: how much the ground shakes there, and by how much the
    /// rain is more or less than its belt would have it.
    pub fn shakes(&self, d: DVec3) -> f64 {
        self.read::<13, 1>(d)[0].value.clamp(0.0, 1.0)
    }

    pub fn rained(&self, d: DVec3) -> f64 {
        self.read::<14, 1>(d)[0].value.max(0.0)
    }

    /// What the rock under a place makes of its soil: see `Causes`.
    pub fn causes(&self, d: DVec3) -> Causes {
        let [odd, veins, which] = self.read::<15, 3>(d).map(|f| f.value.clamp(0.0, 1.0));
        Causes { odd, veins, which }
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
        const RAIN: usize = CHANNELS - 4;
        let all: Vec<[f32; 4]> = (0..self.points.len())
            .map(|k| {
                let d = direction(Face::ALL[k / SIDE / SIDE], k % SIDE, k / SIDE % SIDE);
                let own = stands(d);
                if own < -200.0 {
                    return [1.0, 0.0, 0.0, 0.5];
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
                let rain = crate::biome::climate(d.as_vec3(), own, plates.settings_pull()).rain;
                let causes = Causes::of(&self.at(d), &self.grain(d), rain * share, own);
                [
                    share,
                    causes.odd as f32,
                    causes.veins as f32,
                    causes.which as f32,
                ]
            })
            .collect();
        for (point, rain) in self.points.iter_mut().zip(all) {
            point[RAIN..].copy_from_slice(&rain);
        }
        self
    }

    /// `N` of the channels, the `FIRST` and those behind it.
    #[inline]
    fn read<const FIRST: usize, const N: usize>(&self, d: DVec3) -> [Field; N] {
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
            let cells = (even + 1.0) * 0.5 * CELLS as f64 + PAD as f64;
            let per_flat = 0.5 * CELLS as f64 / FRAC_PI_4 / (1.0 + flat * flat);
            (cells, slope * per_flat)
        };
        let ((x, x_slope), (y, y_slope)) = (place(u), place(v));
        let first = |c: f64| (c.floor() as usize).clamp(1, SIDE - 3);
        let (i, j) = (first(x), first(y));
        let ((wx, dx), (wy, dy)) = (weights(x - i as f64), weights(y - j as f64));
        // Each row of four first, then the four rows.
        let (mut value, mut by_x, mut by_y) = ([0.0f64; N], [0.0f64; N], [0.0f64; N]);
        let base = face as usize * SIDE * SIDE;
        for b in 0..4 {
            let row = base + (j + b - 1) * SIDE + i - 1;
            let row: &[Point; 4] = self.points[row..row + 4].try_into().expect("four points");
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
            slope: x_slope * by_x[c] + y_slope * by_y[c],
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
