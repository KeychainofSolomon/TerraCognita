//! One framework for the surfaces of living things. See `docs/patterns.md`.
//!
//! A [`Pattern`] is a short list of numbers that a line of plants or animals
//! inherits: one of six ways in which living surfaces are made, the width of
//! its figures in millimetres, and a few more. [`child`] lets it descend.
//! [`settle`] fits it to a part of a body, and there the shape decides what
//! comes out: a pattern has a width of its own, a part has a girth, and only
//! a whole number of figures fits around. Less than one: plain. One or two:
//! rings. More: figures. [`bake`] draws what was settled.
//!
//! All of it runs while a world is made. What is [`Settled`] is rounded to
//! steps that can be seen, so that kinds which would look alike share one
//! picture, and in play there are only pictures.

use crate::sea::skins::{SIDE, Skin, Traits, picture_of};
use crate::seed::mix;
use std::f32::consts::TAU;

/// How a surface is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    /// Two substances set each other off, one spreading faster: waves of one
    /// width. Spots, stripes, mazes.
    Waves,
    /// Units bud where there is room and keep each other off: cups, scales,
    /// warts.
    Packing,
    /// A growing rim lays layer on layer: growth lines and ribs.
    Rim,
    /// Channels grow towards what they feed and join: veins and nets.
    Branching,
    /// A skin that outgrows what it lies on folds or splits: wrinkles,
    /// furrows, plates of bark.
    Buckling,
    /// The same piece again along an axis: rings, joints, lattices.
    Segments,
    /// Units set one after another, each a fixed share of a turn from the
    /// last, so that every one finds the widest gap: the spirals of cones,
    /// of scales that overlap, of a sunflower.
    Spiral,
    /// A skin that dries or is stretched tears. Each crack stops at an older
    /// one, at a right angle: the hide of an elephant, of a crocodile's
    /// head, dried mud.
    Cracking,
    /// Strands that lie along a flow, each ending in a tip: hair, bristles,
    /// the barbs of a feather, fibres of a stem.
    Fibres,
    /// Waves that start at points and stand as rings around them, whole or
    /// broken into arcs: eye-spots, rosettes, the rings of lichen.
    Rosettes,
    /// Plates that grow at their edges, each keeping its first shape in its
    /// middle and a line for every season around it: a tortoise's shell.
    Scutes,
}

impl Way {
    pub const ALL: [Way; 11] = [
        Way::Waves,
        Way::Packing,
        Way::Rim,
        Way::Branching,
        Way::Buckling,
        Way::Segments,
        Way::Spiral,
        Way::Cracking,
        Way::Fibres,
        Way::Rosettes,
        Way::Scutes,
    ];

    /// Millimetres its figures can be wide, taken widely from the living.
    pub const fn widths(self) -> (f32, f32) {
        match self {
            Way::Waves => (2.0, 150.0),
            Way::Packing => (0.5, 80.0),
            Way::Rim => (0.3, 40.0),
            Way::Branching => (1.0, 120.0),
            Way::Buckling => (2.0, 300.0),
            Way::Segments => (1.0, 150.0),
            Way::Spiral => (1.0, 60.0),
            Way::Cracking => (3.0, 200.0),
            Way::Fibres => (0.2, 12.0),
            Way::Rosettes => (5.0, 150.0),
            Way::Scutes => (5.0, 200.0),
        }
    }

    /// The whole numbers that occur: plates of a cup, ribs, main veins,
    /// bars. Zero is none.
    pub const fn counts(self) -> &'static [u8] {
        match self {
            Way::Waves | Way::Spiral | Way::Cracking | Way::Fibres => &[0],
            // Arcs of a rosette; none is a whole ring.
            Way::Rosettes => &[0, 2, 3, 4, 5],
            // Lines of growth around a plate.
            Way::Scutes => &[2, 3, 4, 6],

            // Stony corals keep to six and its doubles; eight for the others.
            Way::Packing => &[0, 5, 6, 8, 12, 24],
            Way::Rim => &[0, 3, 5, 8, 13, 21],
            Way::Branching => &[0, 1, 3, 5, 7, 9],
            Way::Buckling => &[0],
            Way::Segments => &[0, 4, 6, 8],
        }
    }

    /// The ways a line can pass to, because the making is akin: units that
    /// no longer part make a maze; the walls of packed units are a net; a
    /// rim that pauses makes segments; folds are waves of a skin; hair and
    /// feathers began as scales; a skin that cracks where it once folded
    /// leaves plates.
    pub const fn kin(self) -> &'static [Way] {
        match self {
            Way::Waves => &[Way::Packing, Way::Buckling, Way::Rosettes],
            Way::Packing => &[Way::Waves, Way::Branching, Way::Spiral, Way::Scutes],
            Way::Rim => &[Way::Segments],
            Way::Branching => &[Way::Packing],
            Way::Buckling => &[Way::Waves, Way::Segments, Way::Cracking],
            Way::Segments => &[Way::Rim, Way::Buckling],
            Way::Spiral => &[Way::Packing, Way::Fibres],
            Way::Cracking => &[Way::Buckling, Way::Scutes],
            Way::Fibres => &[Way::Spiral],
            Way::Rosettes => &[Way::Waves],
            Way::Scutes => &[Way::Packing, Way::Cracking, Way::Rim],
        }
    }
}

/// What a line inherits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pattern {
    pub way: Way,
    /// Millimetres from one figure to the next.
    pub width: f32,
    /// How much lies between the figures, 0 to 1.
    pub open: f32,
    /// From anyhow, 0, to regular, 1.
    pub order: f32,
    /// How high it stands, 0 to 1.
    pub relief: f32,
    /// How much it runs one way, 0 to 1.
    pub grain: f32,
    pub count: u8,
}

/// The part of a body a pattern lies on, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// A stem, limb, tube or tentacle, by its girth.
    Tube(f32),
    /// A dome, cap or disc, by its width.
    Cap(f32),
    /// Something that grows at its edge, as a shell, by its width.
    Rim(f32),
    /// A blade or leaf, by its width.
    Blade(f32),
}

/// What comes out on a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    /// The part is narrower than one figure.
    Plain,
    /// Only rings fit around.
    Rings,
    Figures,
}

/// A pattern fitted to a part and rounded to what can be seen. Alike ones
/// are equal, and share a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Settled {
    pub way: Way,
    pub mode: Mode,
    /// Figures across the picture.
    pub across: u8,
    /// The rest in steps from 0 to 4.
    pub open: u8,
    pub order: u8,
    pub relief: u8,
    pub grain: u8,
    pub count: u8,
}

/// How a settled picture lies on its part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub picture: Settled,
    /// Times the picture goes around the part, or across it.
    pub times: u16,
    /// Metres of the part that one picture covers.
    pub covers: f32,
}

/// The most figures across one picture that can still be told apart.
const MOST_ACROSS: f32 = 10.0;

pub fn settle(p: &Pattern, part: Part) -> Fit {
    let (span, tube) = match part {
        Part::Tube(girth) => (girth, true),
        Part::Cap(w) | Part::Rim(w) | Part::Blade(w) => (w, false),
    };
    let fits = span * 1000.0 / p.width.max(0.01);
    // A rim lays down its lines however small it is.
    let growing = p.way == Way::Rim || p.way == Way::Segments;
    let mode = if fits < 0.75 && !growing {
        Mode::Plain
    } else if tube && fits < 2.5 && !growing {
        Mode::Rings
    } else {
        Mode::Figures
    };
    let whole = fits.round().max(1.0);
    let times = (whole / MOST_ACROSS).ceil().max(1.0);
    let across = if mode == Mode::Figures {
        (whole / times).round().max(1.0)
    } else {
        1.0
    };
    let step = |v: f32| (v.clamp(0.0, 1.0) * 4.0).round() as u8;
    let plain = mode == Mode::Plain;
    let picture = Settled {
        way: p.way,
        mode,
        across: across as u8,
        // What cannot be seen is not kept.
        open: if plain { 0 } else { step(p.open) },
        order: if plain { 0 } else { step(p.order) },
        relief: if plain { 0 } else { step(p.relief) },
        grain: if mode == Mode::Figures {
            step(p.grain)
        } else {
            0
        },
        // Plates of a cup show only while a cup is wide enough to be seen into.
        count: if mode != Mode::Figures || (p.way == Way::Packing && across > 6.0) {
            0
        } else {
            p.count
        },
    };
    Fit {
        picture,
        times: times as u16,
        covers: span / times,
    }
}

/// Soft noise from 0 to 1 that repeats after `n` bumps each way.
fn bumps(u: f32, v: f32, n: i32, salt: u64) -> f32 {
    let lot = |x: i32, y: i32| {
        let (x, y) = (x.rem_euclid(n) as u64, y.rem_euclid(n) as u64);
        (mix(x ^ (y << 20) ^ (salt << 40)) >> 40) as f32 / (1u64 << 24) as f32
    };
    let (x, y) = (u * n as f32, v * n as f32);
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (ease(x - i), ease(y - j));
    let at = |a: i32, b: i32| lot(i as i32 + a, j as i32 + b);
    let low = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let high = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    low + (high - low) * fy
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn wrap(d: f32) -> f32 {
    d - d.round()
}

struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = mix(self.0.wrapping_add(0x9e37_79b9_7f4a_7c15));
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// One spot: how high, its tone, and whether anything is there.
type Spot = (f32, f32, bool);

/// Waves of one width. What an unstable mix of two substances first grows
/// is a sum of waves whose length is fixed and whose direction is free; where
/// the stuff then saturates, it is all or nothing. Three waves at a third of
/// a turn give spots in rows; many give a maze; a lean to one side gives
/// spots in place of a maze.
fn waves(s: &Settled, seed: u64) -> impl Fn(f32, f32) -> Spot {
    let a = f32::from(s.across);
    let mut dice = Dice(seed);
    let mut set: Vec<(f32, f32, f32, f32)> = Vec::new();
    if s.mode == Mode::Rings {
        set.push((0.0, 2.0, 0.0, 1.0));
    } else {
        let reach = a.ceil() as i32 + 1;
        for kx in -reach..=reach {
            for ky in 0..=reach {
                let long = ((kx * kx + ky * ky) as f32).sqrt();
                if (long - a).abs() > 0.5 || (ky == 0 && kx <= 0) {
                    continue;
                }
                // With a grain, waves keep to one direction: stripes.
                let side = kx as f32 / long;
                let keeps = (-f32::from(s.grain) * 1.6 * side * side).exp();
                // Order leaves few directions standing.
                let lot = dice.roll();
                let stands = if lot < 1.0 - 0.22 * f32::from(s.order) {
                    1.0
                } else {
                    0.0
                };
                set.push((
                    kx as f32,
                    ky as f32,
                    dice.roll() * TAU,
                    keeps * stands * (0.5 + lot),
                ));
            }
        }
        if set.iter().all(|w| w.3 <= 0.0) {
            set.push((0.0, a, 0.0, 1.0));
        }
    }
    let power: f32 = set
        .iter()
        .map(|w| 0.5 * w.3 * w.3)
        .sum::<f32>()
        .sqrt()
        .max(1e-6);
    let lean = (f32::from(s.open) - 2.0) * 0.45;
    let relief = 0.25 + 0.19 * f32::from(s.relief);
    move |u, v| {
        let sum: f32 = set
            .iter()
            .map(|w| w.3 * (TAU * (w.0 * u + w.1 * v) + w.2).cos())
            .sum();
        let on = (2.6 * (sum / power - lean)).tanh();
        (0.5 + relief * on, 0.5 + 0.5 * on, true)
    }
}

/// The nearest two of a set of budded units, on a picture that repeats: how
/// far each is, and which way the nearest lies.
fn nearest_of(u: f32, v: f32, units: &[(f32, f32)]) -> (f32, f32, f32, usize) {
    let (mut first, mut second, mut turn, mut which) = (9.0f32, 9.0f32, 0.0, 0);
    for (k, p) in units.iter().enumerate() {
        let (dx, dy) = (wrap(u - p.0), wrap(v - p.1));
        let d = dx.hypot(dy);
        if d < first {
            (second, first, turn, which) = (first, d, dy.atan2(dx), k);
        } else if d < second {
            second = d;
        }
    }
    (first, second, turn, which)
}

fn nearest(u: f32, v: f32, units: &[(f32, f32)]) -> (f32, f32, f32) {
    let (first, second, turn, _) = nearest_of(u, v, units);
    (first, second, turn)
}

/// Units in rows that fit the picture, each strayed from its place the more
/// the less order there is.
fn budded(s: &Settled, seed: u64) -> Vec<(f32, f32)> {
    let across = i32::from(s.across.max(1));
    // Rows of a honeycomb are closer than its columns; an even number fits.
    let rows = (((across as f32) / 0.866 / 2.0).round() as i32 * 2).max(2);
    let stray = 0.42 * (1.0 - f32::from(s.order) / 4.0);
    let mut dice = Dice(seed);
    let mut all = Vec::new();
    for j in 0..rows {
        for i in 0..across {
            let x = (i as f32 + 0.5 * (j % 2) as f32 + (dice.roll() - 0.5) * 2.0 * stray)
                / across as f32;
            let y = (j as f32 + (dice.roll() - 0.5) * 2.0 * stray) / rows as f32;
            all.push((x, y));
        }
    }
    all
}

fn packing(s: &Settled, seed: u64) -> impl Fn(f32, f32) -> Spot {
    let units = budded(s, seed);
    let cell = 1.0 / f32::from(s.across.max(1));
    let wall = cell * (0.06 + 0.07 * f32::from(s.open));
    let relief = 0.4 + 0.15 * f32::from(s.relief);
    let plates = f32::from(s.count);
    let rings = s.mode == Mode::Rings;
    move |u, v| {
        let (first, second, turn) = if rings {
            // One unit after another along the part.
            let d = wrap(v * 2.0).abs() * 0.5;
            (d * cell * 2.0, (0.5 - d) * cell * 2.0 + d * cell * 2.0, 0.0)
        } else {
            nearest(u, v, &units)
        };
        let edge = second - first;
        let middle = (first / (0.5 * cell)).min(1.0);
        if plates < 1.0 {
            // Warts and scales: each unit a dome, with a groove between.
            let dome = (1.0 - middle * middle).max(0.0);
            let groove = smooth(0.0, wall, edge);
            return (0.5 + relief * (dome * groove - 0.45), dome, true);
        }
        // Cups: a wall around, plates from wall to middle, long and short
        // in turn, and a pit.
        let rim = 1.0 - smooth(0.0, wall, edge);
        let ray = 0.5 + 0.5 * (turn * plates).cos();
        let short = 0.5 + 0.5 * (turn * plates * 2.0).cos();
        let plate = ray.powi(3) * smooth(0.12, 0.35, middle)
            + 0.5 * short.powi(3) * smooth(0.5, 0.8, middle);
        let bowl = 0.25 + 0.45 * middle * middle;
        let high = rim.max(bowl * 0.6 + 0.4 * plate * (1.0 - rim));
        (0.5 + relief * (high - 0.55), plate.max(rim), true)
    }
}

/// A rim that grows lays down lines: close in lean times, far in fat ones.
/// Folds of the rim leave ribs; a rim that flares now and then leaves frills.
fn rim(s: &Settled, seed: u64) -> impl Fn(f32, f32) -> Spot {
    let lines = usize::from(s.across.max(1)) * 3;
    let mut dice = Dice(seed);
    let uneven = 0.9 * (1.0 - f32::from(s.order) / 4.0);
    let mut ends: Vec<f32> = Vec::with_capacity(lines + 1);
    let mut sum = 0.0;
    for _ in 0..lines {
        sum += ((dice.roll() - 0.5) * 2.0 * uneven).exp();
        ends.push(sum);
    }
    ends.iter_mut().for_each(|e| *e /= sum);
    let ribs = f32::from(s.count);
    let relief = 0.3 + 0.17 * f32::from(s.relief);
    let frill = usize::from(5 - s.open.min(4)) + 1;
    let slant = f32::from(s.grain);
    move |u, v| {
        let k = ends.partition_point(|e| *e < v).min(lines - 1);
        let from = if k == 0 { 0.0 } else { ends[k - 1] };
        let within = ((v - from) / (ends[k] - from).max(1e-5)).clamp(0.0, 1.0);
        // Each layer rises slowly and ends in a step.
        let step = within.powf(1.6) * (1.0 - smooth(0.90, 1.0, within));
        let flares = if k % frill == 0 { 1.0 } else { 0.35 };
        let fold = if ribs > 0.0 {
            0.5 + 0.5 * (u * TAU * ribs).cos()
        } else {
            0.5
        };
        // Colour is laid down at the rim too, and drawn out by its growing.
        let dye = (TAU * (ribs.max(2.0) * u + slant * f32::from(s.across) * v))
            .sin()
            .abs();
        let high = 0.35 * fold + 0.65 * step * flares * (0.4 + 0.6 * fold);
        (
            0.5 + relief * (high - 0.45),
            if slant > 1.5 { dye } else { step },
            true,
        )
    }
}

/// Veins: main ones side by side, and a net between them that closes around
/// every patch it feeds. Where the patches are let go, the net alone is left.
fn branching(s: &Settled, seed: u64) -> impl Fn(f32, f32) -> Spot {
    let units = budded(s, seed);
    let cell = 1.0 / f32::from(s.across.max(1));
    let mains = f32::from(s.count);
    let relief = 0.3 + 0.17 * f32::from(s.relief);
    let grain = f32::from(s.grain) / 4.0;
    let holes = s.open >= 3;
    let thick = cell
        * if holes {
            0.24
        } else {
            0.10 + 0.03 * f32::from(4 - s.open.min(4))
        };
    let salt = seed & 0xffff;
    move |u, v| {
        let sway = (bumps(u, v, 4, salt) - 0.5) * 0.4 * cell;
        // Along a grain the patches are long.
        let (first, second, _) = nearest(u, v * (1.0 - 0.6 * grain) + sway, &units);
        let net = 1.0 - smooth(0.0, thick, second - first);
        let main = if mains > 0.0 {
            let off = wrap((u + sway) * mains).abs() / mains;
            1.0 - smooth(0.0, thick * 1.6, off)
        } else {
            0.0
        };
        let vein = main.max(net * (0.6 + 0.4 * (1.0 - grain)));
        let there = !holes || vein > 0.25;
        (0.5 + relief * (vein - 0.35), vein, there)
    }
}

/// A skin that grows faster than what it lies on. Soft, it folds, and each
/// fold folds again at half the width. Stiff, it splits into furrows, and
/// cracks across cut the ridges into plates.
fn buckling(s: &Settled, seed: u64) -> impl Fn(f32, f32) -> Spot {
    let a = f32::from(s.across.max(1));
    let relief = 0.3 + 0.17 * f32::from(s.relief);
    let stray = 0.9 * (1.0 - f32::from(s.order) / 4.0);
    let stiff = f32::from(s.open) / 4.0;
    // With little grain the ridges are cut often: plates. With much: cords.
    let cuts = (a * (1.0 - f32::from(s.grain) / 4.0) * 1.5).round();
    let rings = s.mode == Mode::Rings;
    let salt = seed & 0xffff;
    move |u, v| {
        let (u, v) = if rings { (v * 2.0, u) } else { (u, v) };
        let wander = (bumps(u, v, 3, salt) - 0.5) * stray;
        let x = u * a + wander;
        let fold = 0.5 + 0.5 * (x * TAU).cos();
        let again = 0.5 + 0.5 * (x * 2.0 * TAU + 1.3).cos();
        let soft = 0.75 * fold + 0.25 * again;
        // A furrow is narrow and deep; the ridge between is broad.
        let ridge = smooth(0.0, 0.35, fold);
        let row = (x + 0.5).floor();
        let along = v * cuts + 0.37 * row + (bumps(u, v, 5, salt + 9) - 0.5) * stray;
        let crack = if cuts > 0.0 {
            smooth(0.0, 0.10, wrap(along).abs())
        } else {
            1.0
        };
        let hard = ridge * (0.45 + 0.55 * crack);
        let high = soft + (hard - soft) * stiff;
        (0.5 + relief * (high - 0.5), high, true)
    }
}

/// The same piece again along an axis: collars of a tube, joints of a rod;
/// with bars across, a lattice, whose windows may be open.
fn segments(s: &Settled, _seed: u64) -> impl Fn(f32, f32) -> Spot {
    let a = f32::from(s.across.max(1));
    let bars = f32::from(s.count);
    let relief = 0.3 + 0.17 * f32::from(s.relief);
    let knot = 0.10 + 0.08 * f32::from(s.open);
    let open = s.open >= 3 && bars > 0.0;
    let slope = f32::from(s.grain) / 4.0;
    move |u, v| {
        let y = v * a;
        let within = y - y.floor();
        // A collar: steep below, sloping above; or a plain joint.
        let collar = (1.0 - within).powf(1.0 + 2.0 * slope) * smooth(0.0, 0.08, within);
        let joint = 1.0 - smooth(0.0, knot, wrap(y).abs());
        let ring = collar * slope + joint * (1.0 - slope);
        let bar = if bars > 0.0 {
            1.0 - smooth(0.0, knot / a * bars, wrap(u * bars).abs())
        } else {
            0.0
        };
        let high = ring.max(bar);
        (0.5 + relief * (high - 0.4), high, !open || high > 0.2)
    }
}

/// Units on a spiral that closes on itself: each a share of a turn on from
/// the last, the share being one of the steps towards the golden one, so
/// that the picture repeats. Each is a scale that lies over the next.
fn spiral(s: &Settled, _seed: u64) -> impl Fn(f32, f32) -> Spot {
    let want = f32::from(s.across.max(1)).powi(2) * 1.15;
    let steps = [
        (1.0f32, 2.0f32),
        (2.0, 3.0),
        (3.0, 5.0),
        (5.0, 8.0),
        (8.0, 13.0),
        (13.0, 21.0),
        (21.0, 34.0),
        (34.0, 55.0),
        (55.0, 89.0),
        (89.0, 144.0),
    ];
    let (turn, n) = *steps
        .iter()
        .min_by(|a, b| (a.1 - want).abs().total_cmp(&(b.1 - want).abs()))
        .unwrap_or(&steps[4]);
    let units: Vec<(f32, f32)> = (0..n as usize)
        .map(|i| ((i as f32 * turn / n).fract(), (i as f32 + 0.5) / n))
        .collect();
    let cell = 1.0 / n.sqrt();
    let relief = 0.35 + 0.16 * f32::from(s.relief);
    let lean = 0.5 + 0.25 * f32::from(s.grain);
    let gap = cell * (0.04 + 0.05 * f32::from(s.open));
    let keel = f32::from(s.order) / 4.0;
    let rings = s.mode == Mode::Rings;
    move |u, v| {
        if rings {
            let w = (v * 2.0).fract();
            return (0.5 + relief * (w - 0.5), w, true);
        }
        let (first, second, turn) = nearest(u, v, &units);
        let (across, along) = (first * turn.cos() / cell, first * turn.sin() / cell);
        // Thick at its free end, thin where it is tucked under the next.
        let tilt = (0.5 - lean * along).clamp(0.0, 1.0);
        let edge = smooth(0.0, gap, second - first);
        let ridge = (1.0 - (across * 5.0).abs()).max(0.0) * keel;
        let high = edge * (0.25 + 0.75 * tilt) + 0.25 * ridge * edge;
        (0.5 + relief * (high - 0.5), tilt, true)
    }
}

/// Cracks, each older than those that end on it. The picture is cut in two
/// again and again, across the longer side as a stretched skin tears; old
/// cracks have had time to widen.
fn cracking(s: &Settled, seed: u64) -> impl Fn(f32, f32) -> Spot {
    let cell = 1.0 / f32::from(s.across.max(1));
    let mut dice = Dice(seed);
    let stray = 0.32 * (1.0 - f32::from(s.order) / 4.0);
    // With a grain, pieces stay long one way.
    let long = 1.0 + 0.5 * f32::from(s.grain);
    // A crack: where it runs, from where to where, across or along, its age.
    let mut cracks: Vec<(f32, f32, f32, bool, f32)> = vec![(0.0, 0.0, 1.0, true, 0.0)];
    if s.mode != Mode::Rings {
        cracks.push((0.0, 0.0, 1.0, false, 0.0));
        let mut open = vec![(0.0f32, 0.0f32, 1.0f32, 1.0f32, 1.0f32)];
        while let Some((x, y, w, h, age)) = open.pop() {
            if w.max(h * long) <= cell * 1.3 || cracks.len() > 400 {
                continue;
            }
            let at = 0.5 + (dice.roll() - 0.5) * 2.0 * stray;
            if w > h * long {
                cracks.push((x + w * at, y, y + h, false, age));
                open.push((x, y, w * at, h, age + 1.0));
                open.push((x + w * at, y, w * (1.0 - at), h, age + 1.0));
            } else {
                cracks.push((y + h * at, x, x + w, true, age));
                open.push((x, y, w, h * at, age + 1.0));
                open.push((x, y + h * at, w, h * (1.0 - at), age + 1.0));
            }
        }
    } else {
        cracks.push((0.5, 0.0, 1.0, true, 1.0));
    }
    let relief = 0.35 + 0.16 * f32::from(s.relief);
    let wide = cell * (0.05 + 0.03 * f32::from(s.open));
    let salt = seed & 0xffff;
    move |u, v| {
        // Nothing tears quite straight.
        // The picture repeats: what leaves on one side comes in on the other.
        // The first cracks lie away from the picture's edge.
        let x = (u + 0.28125 + (bumps(u, v, 6, salt) - 0.5) * 0.35 * cell).rem_euclid(1.0);
        let y = (v + 0.40625 + (bumps(u, v, 6, salt + 5) - 0.5) * 0.35 * cell).rem_euclid(1.0);
        let mut near = 1.0f32;
        for &(at, from, to, level, age) in &cracks {
            let (off, on) = if level { (y - at, x) } else { (x - at, y) };
            if on < from - 0.004 || on > to + 0.004 {
                continue;
            }
            near = near.min(wrap(off).abs() / (wide / (1.0 + 0.12 * age)));
        }
        let plate = smooth(0.0, 1.0, near);
        let swell = smooth(1.0, 5.0, near);
        (
            0.5 + relief * (plate * (0.75 + 0.25 * swell) - 0.7),
            plate,
            true,
        )
    }
}

/// Strands side by side along a flow. Each is round, begins under the one
/// before it and ends in a tip.
fn fibres(s: &Settled, seed: u64) -> impl Fn(f32, f32) -> Spot {
    let a = f32::from(s.across.max(1)) * 2.0;
    let relief = 0.35 + 0.16 * f32::from(s.relief);
    let stray = 1.6 * (1.0 - f32::from(s.order) / 4.0);
    // With more grain the strands are longer.
    let lengths = (5.0 - f32::from(s.grain)).max(1.0);
    let sparse = s.open >= 3;
    let rings = s.mode == Mode::Rings;
    let salt = seed & 0xffff;
    move |u, v| {
        let (u, v) = if rings { (v * 2.0, u) } else { (u, v) };
        let x = u * a + (bumps(u, v, 3, salt) - 0.5) * stray;
        let strand = x.floor().rem_euclid(a) as u64;
        let lot = (mix(strand ^ (salt << 20)) >> 40) as f32 / (1u64 << 24) as f32;
        let across = 1.0 - (2.0 * (x - x.floor()) - 1.0).abs();
        let along = (v * lengths + lot * 7.0).fract();
        // Thin at its tip, and lying on the next one there.
        let body = smooth(0.0, 0.25, 1.0 - along);
        let round = (across * (0.35 + 0.65 * body)).sqrt();
        let high = round * (0.55 + 0.45 * along) * (0.7 + 0.3 * lot);
        (
            0.5 + relief * (high - 0.45),
            round * body,
            !sparse || across * body > 0.3,
        )
    }
}

/// Rings around points: whole, as an eye-spot, or broken into arcs, as on
/// a spotted cat. Each has its own turn.
fn rosettes(s: &Settled, seed: u64) -> impl Fn(f32, f32) -> Spot {
    let units = budded(s, seed);
    let cell = 1.0 / f32::from(s.across.max(1));
    let arcs = f32::from(s.count);
    let relief = 0.25 + 0.12 * f32::from(s.relief);
    let at = 0.24 + 0.03 * f32::from(s.open);
    let wide = 0.05 + 0.012 * f32::from(4 - s.open.min(4));
    let heart = s.grain >= 2;
    let salt = seed & 0xffff;
    let rings = s.mode == Mode::Rings;
    move |u, v| {
        if rings {
            let w = 0.5 + 0.5 * (v * 2.0 * TAU).cos();
            return (0.5 + relief * (w - 0.5), w, true);
        }
        let (first, _, turn, which) = nearest_of(u, v, &units);
        let lot = (mix(which as u64 ^ (salt << 20)) >> 40) as f32 / (1u64 << 24) as f32;
        let r = first / cell * (0.9 + 0.2 * lot) + (bumps(u, v, 9, salt) - 0.5) * 0.08;
        let ring = (-((r - at) / wide).powi(2)).exp();
        let broken = if arcs > 0.0 {
            smooth(-0.2, 0.3, (turn * arcs + lot * TAU).cos())
        } else {
            1.0
        };
        let middle = if heart {
            (-(r / 0.12).powi(2)).exp()
        } else {
            0.0
        };
        let on = (ring * broken).max(middle);
        (0.5 + relief * (on - 0.3), on, true)
    }
}

/// Plates that grow at their edges. The first small plate stays in the
/// middle; around it, a ridge for every season, in the plate's own outline.
fn scutes(s: &Settled, seed: u64) -> impl Fn(f32, f32) -> Spot {
    let units = budded(s, seed);
    let cell = 1.0 / f32::from(s.across.max(1));
    let lines = f32::from(s.count.max(1));
    let relief = 0.35 + 0.16 * f32::from(s.relief);
    let groove = cell * (0.04 + 0.03 * f32::from(s.open));
    let domed = f32::from(s.grain) / 4.0;
    let rings = s.mode == Mode::Rings;
    move |u, v| {
        let (first, second, _) = if rings {
            let d = wrap(v * 2.0).abs() * 0.5 * cell * 2.0;
            (d, cell - d, 0.0)
        } else {
            nearest(u, v, &units)
        };
        // How far in from the plate's edge, 0 to about 1.
        let within = ((second - first) / cell).clamp(0.0, 1.0);
        let seam = smooth(0.0, groove / cell, within);
        // Lines only on what grew after the first plate.
        let grown = 1.0 - smooth(0.45, 0.60, within);
        let line = 0.5 + 0.5 * (within / 0.5 * lines * TAU).cos();
        let dome = within.sqrt();
        let high = seam * (0.55 + 0.25 * dome * domed + 0.20 * line * grown);
        (0.5 + relief * (high - 0.55), line * grown, true)
    }
}

/// Draws what was settled: a picture of the make of `sea::skins::textures`.
pub fn bake(s: &Settled) -> Vec<Vec<u8>> {
    // A picture follows from what it shows and from nothing else.
    let seed =
        mix(u64::from(s.across) ^ (u64::from(s.order) << 8) ^ ((s.way as u64) << 16) ^ 0x70a7);
    let n = SIDE as usize;
    let at = |k: usize| {
        (
            ((k % n) as f32 + 0.5) / n as f32,
            ((k / n) as f32 + 0.5) / n as f32,
        )
    };
    let draw = |rule: &dyn Fn(f32, f32) -> Spot| {
        let all: Vec<Spot> = (0..n * n)
            .map(|k| {
                let (u, v) = at(k);
                rule(u, v)
            })
            .collect();
        // All pictures stand at one height on average, so that nothing
        // changes its tone when it is too far off for its figures.
        let there = all.iter().filter(|s| s.2).count().max(1) as f32;
        let mean = all.iter().filter(|s| s.2).map(|s| s.0).sum::<f32>() / there;
        picture_of(|k| (all[k].0 - mean + 0.5, all[k].1, all[k].2))
    };
    if s.mode == Mode::Plain {
        return draw(&|_, _| (0.5, 0.5, true));
    }
    match s.way {
        Way::Waves => draw(&waves(s, seed)),
        Way::Packing => draw(&packing(s, seed)),
        Way::Rim => draw(&rim(s, seed)),
        Way::Branching => draw(&branching(s, seed)),
        Way::Buckling => draw(&buckling(s, seed)),
        Way::Segments => draw(&segments(s, seed)),
        Way::Spiral => draw(&spiral(s, seed)),
        Way::Cracking => draw(&cracking(s, seed)),
        Way::Fibres => draw(&fibres(s, seed)),
        Way::Rosettes => draw(&rosettes(s, seed)),
        Way::Scutes => draw(&scutes(s, seed)),
    }
}

/// What bears on a line where it lives, each from 0 to 1 but for the last.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    /// How little light there is.
    pub dim: f32,
    /// How much it is hunted or grazed.
    pub hunted: f32,
    /// How much larger the child is than its parent, as a natural logarithm.
    pub grew: f32,
}

/// A child's pattern. `roll` gives numbers from 0 to 1.
pub fn child(p: &Pattern, place: &Place, roll: &mut dyn FnMut() -> f32) -> Pattern {
    let mut c = *p;
    // Seldom, another way of making, among those akin. The numbers stay.
    if roll() < 0.02 {
        let kin = p.way.kin();
        c.way = kin[((roll() * kin.len() as f32) as usize).min(kin.len() - 1)];
        c.count = *c
            .way
            .counts()
            .iter()
            .min_by_key(|n| n.abs_diff(p.count))
            .unwrap_or(&0);
    }
    // Sizes slide, by shares. A figure is made of cells, and cells do not
    // grow with the body: a larger child has more figures, hardly larger
    // ones. In dim water they get smaller and stand further apart.
    let (low, high) = c.way.widths();
    let at = (2.0 * (c.width / low).max(1e-3).ln() / (high / low).ln() - 1.0).clamp(-1.0, 1.0);
    let step = 0.25 * place.grew - 0.05 * place.dim + (roll() - 0.5) * 0.24;
    // Near a bound the steps towards it get small.
    let room = if step > 0.0 { 1.0 - at } else { 1.0 + at };
    c.width = (c.width * (step * room.min(1.0)).exp()).clamp(low, high);
    let mut slide = |v: f32, pull: f32| {
        let step = pull + (roll() - 0.5) * 0.16;
        let room = if step > 0.0 { 1.0 - v } else { v };
        (v + step * (2.0 * room).min(1.0)).clamp(0.0, 1.0)
    };
    c.open = slide(c.open, 0.05 * place.dim);
    c.order = slide(c.order, 0.0);
    // Armour rises with hunters, and sinks without them: it costs.
    c.relief = slide(c.relief, 0.25 * (0.15 + 0.75 * place.hunted - c.relief));
    c.grain = slide(c.grain, 0.0);
    // Counts jump, to the next that occurs.
    let counts = c.way.counts();
    let lot = roll();
    if !(0.05..=0.95).contains(&lot) {
        let now = counts.iter().position(|n| *n == c.count).unwrap_or(0);
        let next = if lot < 0.05 {
            now.saturating_sub(1)
        } else {
            (now + 1).min(counts.len() - 1)
        };
        c.count = counts[next];
    }
    c
}

/// The hand-made surfaces of the sea as points of this space, as near as it
/// comes to them. Widths are those of the living things.
pub fn of_skin(skin: Skin, t: &Traits) -> Pattern {
    use Skin::*;
    let (way, width, grain, order) = match skin {
        Maze | Pigment => (
            Way::Waves,
            9.0,
            if matches!(skin, Pigment) { 0.8 } else { 0.0 },
            0.1,
        ),
        Cups | Honeycomb | Tubes | Knobs | Plates => (Way::Packing, 6.0, 0.0, 0.5),
        Warts | Net | Bubbles | Column | Test | Petals | Crust => (Way::Packing, 12.0, 0.0, 0.4),
        Shell | Scutes | Flakes => (Way::Rim, 3.0, 0.0, 0.4),
        Veins | Sponge | Mesh | Sieve | Barbs | Bell | Gills => (
            Way::Branching,
            8.0,
            if matches!(skin, Veins | Barbs | Gills) {
                0.9
            } else {
                0.1
            },
            0.5,
        ),
        Blade => (Way::Buckling, 40.0, 0.9, 0.3),
        Rings | Joints | Thorns | Glass => (Way::Segments, 10.0, 0.6, 0.9),
        Plain => (Way::Waves, 150.0, 0.0, 0.0),
    };
    let counts = way.counts();
    Pattern {
        way,
        width: (width * t.scale).clamp(way.widths().0, way.widths().1),
        open: (0.5 * t.open).clamp(0.0, 1.0),
        order: (order * (2.0 - t.wild)).clamp(0.0, 1.0),
        relief: t.relief,
        grain,
        count: *counts
            .iter()
            .min_by_key(|n| n.abs_diff(t.count))
            .unwrap_or(&0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const SOME: Pattern = Pattern {
        way: Way::Waves,
        width: 30.0,
        open: 0.5,
        order: 0.3,
        relief: 0.6,
        grain: 0.2,
        count: 0,
    };

    /// The same numbers give no pattern on a thread, rings on a stalk and
    /// figures on a trunk; and a figure keeps its true width.
    #[test]
    fn the_shape_decides_what_comes_out() {
        let on = |girth: f32| settle(&SOME, Part::Tube(girth));
        assert_eq!(on(0.01).picture.mode, Mode::Plain);
        assert_eq!(on(0.05).picture.mode, Mode::Rings);
        assert_eq!(on(0.30).picture.mode, Mode::Figures);
        assert_eq!(on(0.30).picture.across, 10);
        for girth in [0.3f32, 1.0, 3.0, 9.0] {
            let f = on(girth);
            let width = f.covers * 1000.0 / f32::from(f.picture.across);
            assert!(
                (width / SOME.width - 1.0).abs() < 0.1,
                "{girth}: {width} mm"
            );
        }
        // A shell has its lines from the first day.
        let shell = Pattern {
            way: Way::Rim,
            ..SOME
        };
        assert_eq!(settle(&shell, Part::Rim(0.004)).picture.mode, Mode::Figures);
    }

    #[test]
    fn every_way_bakes_a_whole_picture_of_one_tone_that_repeats() {
        let n = SIDE as usize;
        let began = std::time::Instant::now();
        let mut made = 0;
        for way in Way::ALL {
            for (girth, order, open) in [(0.04, 0.1, 0.2), (0.3, 0.5, 0.5), (0.9, 1.0, 0.9)] {
                let count = way.counts()[way.counts().len() / 2];
                let p = Pattern {
                    way,
                    order,
                    open,
                    count,
                    ..SOME
                };
                let s = settle(&p, Part::Tube(girth)).picture;
                let picture = bake(&s);
                assert_eq!(picture, bake(&s), "the same every time");
                made += 2;
                let full = &picture[0];
                assert_eq!(full.len(), n * n * 4);
                let there: Vec<&[u8]> = full.chunks_exact(4).filter(|p| p[3] > 0).collect();
                assert!(there.len() * 5 > n * n, "{s:?} is mostly holes");
                let mean = there.iter().map(|p| f32::from(p[0])).sum::<f32>() / there.len() as f32;
                assert!((mean - 127.5).abs() < 12.0, "{s:?}: tone {mean}");
                // No seam: the step over the edge is like the steps within.
                let red = |x: usize, y: usize| f32::from(full[((y % n) * n + x % n) * 4]);
                let step = |x: usize| {
                    (0..n)
                        .map(|y| (red(x, y) - red(x + 1, y)).abs())
                        .sum::<f32>()
                        / n as f32
                };
                let within = (0..n - 1).map(step).sum::<f32>() / (n - 1) as f32;
                assert!(
                    step(n - 1) < 3.0 * within + 4.0,
                    "{s:?}: seam {} against {within}",
                    step(n - 1)
                );
            }
        }
        println!(
            "{:.1} ms a picture",
            began.elapsed().as_secs_f32() * 1000.0 / made as f32
        );
    }

    /// Lines stay within their bounds for ever, follow their place, and a
    /// thousand kinds need far fewer pictures.
    #[test]
    fn descent_keeps_to_its_bounds_and_follows_the_place() {
        let mut dice = Dice(7);
        let mut pictures = HashSet::new();
        let (mut hunted, mut safe) = (0.0, 0.0);
        for line in 0..1000 {
            let place = Place {
                dim: 0.3,
                hunted: if line % 2 == 0 { 0.9 } else { 0.0 },
                grew: 0.0,
            };
            let mut p = Pattern {
                way: Way::ALL[line % 6],
                ..SOME
            };
            p.width = p.width.clamp(p.way.widths().0, p.way.widths().1);
            for _ in 0..60 {
                let mut roll = || dice.roll();
                p = child(&p, &place, &mut roll);
                let (low, high) = p.way.widths();
                assert!(p.width >= low && p.width <= high, "{p:?}");
                assert!(p.way.counts().contains(&p.count), "{p:?}");
                for v in [p.open, p.order, p.relief, p.grain] {
                    assert!((0.0..=1.0).contains(&v), "{p:?}");
                }
            }
            if line % 2 == 0 {
                hunted += p.relief
            } else {
                safe += p.relief
            }
            for girth in [0.02, 0.2, 1.5] {
                pictures.insert(settle(&p, Part::Tube(girth)).picture);
            }
        }
        println!(
            "relief {:.2} where hunted, {:.2} where not; {} pictures for 3000 parts of 1000 kinds",
            hunted / 500.0,
            safe / 500.0,
            pictures.len()
        );
        assert!(hunted > safe * 1.5 && hunted < 475.0 && safe > 25.0);
        assert!(pictures.len() < 2400);
    }

    #[test]
    fn the_hand_made_skins_have_a_place_in_it() {
        for skin in Skin::ALL {
            let p = of_skin(skin, &skin.usual());
            assert!(p.way.counts().contains(&p.count), "{skin:?}");
            let f = settle(&p, Part::Tube(0.4));
            assert!(f.times >= 1 && f.picture.across >= 1);
        }
    }
}
