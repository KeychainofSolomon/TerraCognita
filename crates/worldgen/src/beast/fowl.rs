//! The smaller birds, each after photographs of the living one: how it
//! stands, how thick its feathers make it, its head, its beak, and what is
//! drawn on which feathers. The body plan is one, and so are the joints of
//! its wings, which are the roc's (`roc/motion.rs`), and the laws it flies by
//! (`flier.rs`, `wings.rs`). How heavy it is, how far its wings reach and how
//! broad they are comes from what was measured (`lives/table.rs`), so that
//! what is drawn is what flies.
//!
//! All measures are in lengths of its trunk. It is painted at that size too,
//! as large as the roc is on its page, and then made small: paint that is
//! mixed for a beast does not get coarser on a starling.

use super::body::Part;
use super::parts::{Dab, Stroke};
use super::roc::motion::{ARM, Held, along};
use super::wings::Wings;
use super::{Beast, Hide, Paint, Rib, Skin, lot, smooth};
use crate::gravity::Pull;
use crate::lives::table::Bird;
use glam::{FloatExt, Quat, Vec2, Vec3};

/// What it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Perch {
    Stands,
    /// On its eggs, or on the water: its legs drawn up, its trunk level.
    Sits,
    Flies(Wings),
}

/// A colour as it is to be seen, against a photograph. A bird keeps itself
/// clean: it is not weathered as the beasts are, and what is white on it is.
fn dye(r: f32, g: f32, b: f32) -> Vec3 {
    let seen = Vec3::new(r, g, b);
    let light = seen.dot(Vec3::new(0.30, 0.59, 0.11));
    seen * (1.0 + 2.2 * (light / 0.125).powi(2))
}

/// The cuts of a spine are counted as if its neck had two: 0 to 6 the trunk,
/// 7 and 8 the neck, 9 to 13 the head. Where that is in truth.
fn cut_of(k: f32) -> f32 {
    if k <= 6.0 {
        k
    } else if k <= 9.0 {
        6.0 + (k - 6.0) * FINER as f32
    } else {
        k + 3.0 * (FINER as f32 - 1.0)
    }
}

fn counted(k: usize) -> f32 {
    let (k, more) = (k as f32, 3.0 * (FINER as f32 - 1.0));
    if k <= 6.0 {
        k
    } else if k <= 9.0 + more {
        6.0 + (k - 6.0) / FINER as f32
    } else {
        k - more
    }
}

/// So many cuts for one of the neck.
const FINER: usize = 2;
/// The last cut of the head, where the beak begins.
const FACE: usize = 13 + 3 * (FINER - 1);

/// The shape and the colours of one kind.
struct Plan {
    /// Lengths of its trunk for the cube root of its kilograms, and how much
    /// its feathers add to its girth.
    long: f32,
    full: f32,
    /// How steeply it holds its trunk when it stands.
    pitch: f32,
    /// Its trunk from the tail on: how far along, how high its middle, half
    /// its width, how far it goes up and down, in shares of its girth.
    trunk: [[f32; 5]; 7],
    /// From the end of the trunk: two places on its neck and the nape, as it
    /// stands and as it flies; how thick the neck is at the two.
    neck: [Vec2; 3],
    out: [Vec2; 3],
    thick: [f32; 2],
    /// The size of its head, and its cuts from the nape to the beak: forward,
    /// up, half its width, how far up and down, and how angular.
    head: f32,
    skull: [[f32; 6]; 5],
    /// How long its beak is, half its height and half its width at the root,
    /// how far it is hooked, and half its width at the end.
    beak: [f32; 5],
    /// Its tail: how long, half the width of a feather, how far it spreads
    /// in the air, and how much shorter the outer feathers are (less than
    /// nought: longer).
    tail: [f32; 4],
    /// The ground to its heel; from there to where the feathers begin; how
    /// thick its shank is; how long its middle toe.
    legs: [f32; 4],
    /// Where the ends of the shut wings lie, along the trunk.
    tips: f32,
    /// Whether the ends of its wings are fingers (1) or a point (0), and how
    /// broad the wing is at the body against its mean.
    fingers: f32,
    chord: f32,
    hunts: bool,
    web: bool,
    /// How the beak is coloured at its root and its end.
    horn: (Vec3, Vec3),
    shins: Vec3,
    iris: Vec3,
    eye: f32,
}

/// Trunks: of songbirds and crows; of those that hunt, broad in the
/// shoulder; and of those that swim, which are boats.
const SONG: [[f32; 5]; 7] = [
    [-0.56, 0.14, 0.18, 0.14, 0.14],
    [-0.44, 0.08, 0.52, 0.42, 0.44],
    [-0.28, 0.02, 0.84, 0.74, 0.82],
    [-0.08, 0.00, 1.00, 0.94, 1.04],
    [0.12, 0.00, 1.04, 1.00, 1.08],
    [0.30, 0.03, 0.92, 0.92, 0.98],
    [0.44, 0.10, 0.70, 0.74, 0.76],
];
const HAWK: [[f32; 5]; 7] = [
    [-0.56, 0.12, 0.18, 0.12, 0.14],
    [-0.42, 0.06, 0.50, 0.38, 0.46],
    [-0.25, 0.00, 0.80, 0.66, 0.80],
    [-0.06, 0.00, 1.00, 0.86, 1.00],
    [0.14, 0.00, 1.16, 1.00, 1.12],
    [0.32, 0.04, 1.12, 0.98, 1.04],
    [0.46, 0.12, 0.84, 0.82, 0.78],
];
const BOAT: [[f32; 5]; 7] = [
    [-0.58, 0.42, 0.20, 0.12, 0.14],
    [-0.44, 0.30, 0.62, 0.40, 0.60],
    [-0.26, 0.10, 0.96, 0.74, 0.94],
    [-0.06, 0.00, 1.10, 0.92, 1.04],
    [0.14, 0.00, 1.08, 0.96, 1.08],
    [0.32, 0.08, 0.92, 0.86, 1.04],
    [0.46, 0.24, 0.62, 0.64, 0.78],
];

const ROUND: [[f32; 6]; 5] = [
    [0.00, 0.00, 0.95, 0.95, 0.95, 0.0],
    [0.50, 0.08, 1.00, 0.98, 0.94, 0.0],
    [1.00, 0.06, 0.92, 0.90, 0.84, 0.1],
    [1.45, -0.04, 0.66, 0.62, 0.60, 0.1],
    [1.72, -0.12, 0.36, 0.34, 0.36, 0.0],
];
/// Flat above, with a ledge over the eyes.
const FIERCE: [[f32; 6]; 5] = [
    [0.00, 0.00, 0.94, 0.90, 0.95, 0.0],
    [0.52, 0.06, 1.00, 0.84, 0.94, 0.1],
    [1.02, 0.04, 0.96, 0.74, 0.84, 0.3],
    [1.45, -0.04, 0.70, 0.56, 0.62, 0.3],
    [1.72, -0.12, 0.42, 0.38, 0.40, 0.1],
];
/// Long, sloping without a step into the beak.
const SLOPED: [[f32; 6]; 5] = [
    [0.00, 0.00, 0.86, 0.90, 0.90, 0.0],
    [0.55, 0.10, 0.94, 0.94, 0.92, 0.0],
    [1.10, 0.06, 0.88, 0.84, 0.84, 0.1],
    [1.65, -0.08, 0.66, 0.60, 0.62, 0.1],
    [2.00, -0.18, 0.46, 0.40, 0.40, 0.0],
];

const fn at2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn plan(of: Bird) -> Plan {
    let black = dye(0.0050, 0.0058, 0.0078);
    let plain = Plan {
        long: 0.25,
        full: 1.12,
        pitch: 0.60,
        trunk: SONG,
        neck: [at2(0.04, 0.06), at2(0.07, 0.12), at2(0.10, 0.17)],
        out: [at2(0.06, 0.03), at2(0.12, 0.05), at2(0.18, 0.06)],
        thick: [0.155, 0.138],
        head: 0.135,
        skull: ROUND,
        beak: [0.22, 0.036, 0.030, 0.0, 0.004],
        tail: [0.62, 0.052, 0.10, 0.02],
        legs: [0.28, 0.07, 0.013, 0.17],
        tips: -0.88,
        fingers: 0.3,
        chord: 1.15,
        hunts: false,
        web: false,
        horn: (black, black),
        shins: black,
        iris: dye(0.012, 0.008, 0.006),
        eye: 0.17,
    };
    match of {
        // Bill long and sharp and yellow, a flat crown running into it,
        // tail short, wings a triangle, legs pink.
        Bird::Starling => Plan {
            pitch: 0.62,
            skull: SLOPED,
            head: 0.122,
            beak: [0.23, 0.026, 0.024, 0.0, 0.004],
            tail: [0.40, 0.056, 0.09, -0.03],
            legs: [0.27, 0.08, 0.013, 0.20],
            tips: -0.82,
            fingers: 0.0,
            chord: 1.25,
            horn: (dye(0.060, 0.050, 0.030), dye(0.105, 0.080, 0.018)),
            shins: dye(0.080, 0.036, 0.024),
            eye: 0.15,
            ..plain
        },
        // Compact, small-billed; a grey shawl, a black cap, a pearl of an eye.
        Bird::Jackdaw => Plan {
            pitch: 0.62,
            head: 0.142,
            thick: [0.165, 0.150],
            beak: [0.185, 0.038, 0.030, 0.12, 0.004],
            tail: [0.72, 0.060, 0.10, 0.02],
            legs: [0.28, 0.11, 0.015, 0.19],
            tips: -1.04,
            fingers: 0.55,
            iris: dye(0.105, 0.115, 0.118),
            eye: 0.17,
            ..plain
        },
        // A round, large-eyed head sunk in the shoulders, a long tail.
        Bird::Kestrel => Plan {
            full: 1.20,
            pitch: 0.80,
            trunk: HAWK,
            neck: [at2(0.02, 0.05), at2(0.035, 0.095), at2(0.05, 0.14)],
            thick: [0.180, 0.158],
            head: 0.150,
            beak: [0.090, 0.040, 0.030, 1.0, 0.004],
            tail: [1.02, 0.058, 0.17, 0.03],
            legs: [0.24, 0.09, 0.016, 0.17],
            tips: -1.28,
            fingers: 0.0,
            hunts: true,
            horn: (dye(0.050, 0.055, 0.062), dye(0.010, 0.011, 0.014)),
            shins: dye(0.110, 0.072, 0.012),
            iris: dye(0.020, 0.010, 0.005),
            eye: 0.165,
            ..plain
        },
        // Heavy in the breast, thick yellow legs, short broad wings.
        Bird::Goshawk => Plan {
            full: 1.18,
            pitch: 0.82,
            trunk: HAWK,
            neck: [at2(0.02, 0.05), at2(0.04, 0.10), at2(0.055, 0.145)],
            thick: [0.172, 0.142],
            head: 0.130,
            skull: FIERCE,
            beak: [0.105, 0.044, 0.032, 1.0, 0.004],
            tail: [0.95, 0.075, 0.13, 0.04],
            legs: [0.32, 0.12, 0.026, 0.23],
            tips: -0.92,
            fingers: 0.8,
            chord: 1.20,
            hunts: true,
            horn: (dye(0.050, 0.056, 0.062), dye(0.010, 0.011, 0.014)),
            shins: dye(0.112, 0.078, 0.014),
            iris: dye(0.112, 0.036, 0.004),
            eye: 0.25,
            ..plain
        },
        // A barrel with no neck and a great round face.
        Bird::Owl => Plan {
            full: 1.46,
            pitch: 1.02,
            trunk: [
                [-0.56, 0.08, 0.20, 0.16, 0.16],
                [-0.42, 0.04, 0.58, 0.50, 0.54],
                [-0.24, 0.00, 0.86, 0.78, 0.86],
                [-0.05, 0.00, 1.00, 0.94, 1.02],
                [0.14, 0.00, 1.08, 1.00, 1.06],
                [0.32, 0.02, 1.08, 1.02, 1.02],
                [0.46, 0.04, 0.98, 0.94, 0.92],
            ],
            neck: [at2(0.00, 0.05), at2(-0.01, 0.10), at2(-0.04, 0.16)],
            out: [at2(0.04, 0.01), at2(0.08, 0.02), at2(0.12, 0.02)],
            thick: [0.255, 0.225],
            head: 0.232,
            skull: [
                [0.00, 0.02, 0.92, 0.90, 0.90, 0.0],
                [0.42, 0.12, 1.08, 1.02, 1.00, 0.0],
                [0.84, 0.12, 1.06, 1.00, 1.00, 0.0],
                [1.16, 0.08, 0.86, 0.82, 0.86, 0.0],
                [1.26, 0.06, 0.40, 0.40, 0.44, 0.0],
            ],
            beak: [0.105, 0.034, 0.026, 1.0, 0.004],
            tail: [0.52, 0.090, 0.11, 0.03],
            legs: [0.15, 0.05, 0.030, 0.13],
            tips: -0.86,
            fingers: 0.45,
            chord: 1.15,
            horn: (dye(0.085, 0.078, 0.045), dye(0.075, 0.066, 0.030)),
            shins: dye(0.060, 0.050, 0.036),
            iris: dye(0.003, 0.003, 0.004),
            eye: 0.19,
            ..plain
        },
        // Level, deep-breasted, a heavy bill, wings longer than the tail.
        Bird::Gull => Plan {
            long: 0.29,
            pitch: 0.24,
            trunk: BOAT,
            neck: [at2(0.05, 0.09), at2(0.08, 0.18), at2(0.10, 0.27)],
            out: [at2(0.07, 0.03), at2(0.14, 0.04), at2(0.20, 0.05)],
            thick: [0.140, 0.112],
            head: 0.118,
            skull: SLOPED,
            beak: [0.200, 0.031, 0.024, 0.45, 0.006],
            tail: [0.42, 0.064, 0.13, 0.01],
            legs: [0.23, 0.10, 0.014, 0.17],
            tips: -1.14,
            fingers: 0.0,
            web: true,
            horn: (dye(0.112, 0.084, 0.016), dye(0.112, 0.090, 0.030)),
            shins: dye(0.094, 0.056, 0.048),
            iris: dye(0.110, 0.104, 0.050),
            eye: 0.13,
            ..plain
        },
        // A low boat, a bottle-green head with a white ring, a flat bill.
        Bird::Mallard => Plan {
            long: 0.27,
            full: 1.10,
            pitch: 0.14,
            trunk: BOAT,
            neck: [at2(0.07, 0.10), at2(0.10, 0.20), at2(0.10, 0.31)],
            out: [at2(0.10, 0.04), at2(0.20, 0.07), at2(0.29, 0.10)],
            thick: [0.115, 0.082],
            head: 0.108,
            beak: [0.200, 0.032, 0.036, 0.0, 0.040],
            tail: [0.24, 0.056, 0.12, 0.03],
            legs: [0.13, 0.05, 0.016, 0.18],
            tips: -0.72,
            fingers: 0.0,
            chord: 1.20,
            web: true,
            horn: (dye(0.090, 0.082, 0.020), dye(0.084, 0.078, 0.024)),
            shins: dye(0.120, 0.048, 0.008),
            iris: dye(0.010, 0.007, 0.005),
            eye: 0.15,
            ..plain
        },
        // All neck, dagger and stilts.
        Bird::Heron => Plan {
            long: 0.33,
            full: 1.24,
            pitch: 0.62,
            neck: [at2(0.17, 0.20), at2(0.08, 0.46), at2(0.05, 0.78)],
            out: [at2(0.17, -0.12), at2(0.12, 0.04), at2(0.24, 0.10)],
            thick: [0.078, 0.046],
            head: 0.060,
            skull: [
                [0.00, 0.00, 0.80, 0.80, 0.80, 0.0],
                [0.70, 0.10, 0.92, 0.88, 0.86, 0.0],
                [1.50, 0.08, 0.86, 0.80, 0.80, 0.1],
                [2.20, -0.02, 0.64, 0.60, 0.60, 0.1],
                [2.70, -0.10, 0.46, 0.44, 0.44, 0.0],
            ],
            beak: [0.370, 0.027, 0.020, 0.0, 0.003],
            tail: [0.36, 0.070, 0.10, 0.02],
            legs: [0.46, 0.24, 0.015, 0.26],
            tips: -0.74,
            fingers: 0.7,
            chord: 1.10,
            horn: (dye(0.110, 0.070, 0.018), dye(0.110, 0.080, 0.030)),
            shins: dye(0.056, 0.044, 0.026),
            iris: dye(0.120, 0.092, 0.012),
            eye: 0.24,
            ..plain
        },
        // Heavy, level, a furrowed neck, a carrot for a bill.
        Bird::Goose => Plan {
            long: 0.29,
            full: 1.06,
            pitch: 0.16,
            trunk: BOAT,
            neck: [at2(0.10, 0.12), at2(0.12, 0.33), at2(0.11, 0.55)],
            out: [at2(0.17, 0.05), at2(0.36, 0.09), at2(0.55, 0.11)],
            thick: [0.100, 0.062],
            head: 0.082,
            skull: SLOPED,
            beak: [0.150, 0.040, 0.031, 0.0, 0.016],
            tail: [0.26, 0.058, 0.13, 0.03],
            legs: [0.19, 0.08, 0.018, 0.18],
            tips: -0.82,
            fingers: 0.35,
            web: true,
            horn: (dye(0.115, 0.054, 0.026), dye(0.110, 0.066, 0.040)),
            shins: dye(0.092, 0.050, 0.042),
            iris: dye(0.012, 0.008, 0.006),
            eye: 0.15,
            ..plain
        },
        // A door with a beak: the bill nearly as long as the head.
        Bird::Eagle => Plan {
            long: 0.26,
            full: 1.20,
            pitch: 0.80,
            trunk: HAWK,
            neck: [at2(0.04, 0.07), at2(0.08, 0.13), at2(0.11, 0.19)],
            out: [at2(0.08, 0.02), at2(0.15, 0.03), at2(0.22, 0.03)],
            thick: [0.176, 0.142],
            head: 0.126,
            skull: FIERCE,
            beak: [0.185, 0.054, 0.032, 1.0, 0.005],
            tail: [0.40, 0.085, 0.16, 0.10],
            legs: [0.22, 0.05, 0.034, 0.24],
            tips: -0.94,
            fingers: 1.0,
            chord: 1.06,
            hunts: true,
            horn: (dye(0.115, 0.086, 0.020), dye(0.112, 0.090, 0.036)),
            shins: dye(0.112, 0.080, 0.016),
            iris: dye(0.112, 0.092, 0.034),
            eye: 0.22,
            ..plain
        },
        // A black cloak, a white down collar, a bald and wrinkled head.
        Bird::Condor => Plan {
            long: 0.27,
            full: 1.16,
            pitch: 0.68,
            trunk: HAWK,
            neck: [at2(0.08, 0.07), at2(0.14, 0.12), at2(0.20, 0.16)],
            out: [at2(0.09, 0.02), at2(0.16, 0.03), at2(0.23, 0.03)],
            thick: [0.112, 0.078],
            head: 0.084,
            skull: [
                [0.00, 0.00, 0.90, 0.90, 0.92, 0.1],
                [0.60, 0.06, 0.96, 0.86, 0.94, 0.2],
                [1.20, 0.02, 0.88, 0.74, 0.84, 0.2],
                [1.80, -0.08, 0.60, 0.56, 0.60, 0.2],
                [2.15, -0.14, 0.48, 0.46, 0.46, 0.1],
            ],
            beak: [0.120, 0.038, 0.026, 1.0, 0.005],
            tail: [0.50, 0.085, 0.11, 0.03],
            legs: [0.20, 0.08, 0.026, 0.23],
            tips: -1.02,
            fingers: 1.0,
            chord: 1.08,
            horn: (dye(0.022, 0.020, 0.020), dye(0.098, 0.090, 0.070)),
            shins: dye(0.052, 0.048, 0.048),
            iris: dye(0.048, 0.020, 0.010),
            eye: 0.17,
            ..plain
        },
    }
}

/// What is drawn on a feather: its root, its end, and bars across it, as
/// many as there are, of a colour.
#[derive(Clone, Copy)]
struct Vane {
    root: Vec3,
    end: Vec3,
    bars: usize,
    bar: Vec3,
    /// A band just before the end, and the very end.
    band: Option<Vec3>,
    rim: Option<Vec3>,
}

fn vane(root: Vec3, end: Vec3) -> Vane {
    Vane {
        root,
        end,
        bars: 0,
        bar: end,
        band: None,
        rim: None,
    }
}

/// The colour of its coat at a cut of its spine (0 to 6 the trunk, 7 and 8
/// the neck, 9 to 13 the head), and so far up on it, from -1 to 1.
fn coat(of: Bird, k: f32, s: f32) -> Vec3 {
    let above = smooth(-0.15, 0.30, s);
    let head = smooth(8.4, 9.4, k);
    match of {
        Bird::Starling => {
            let green = dye(0.0062, 0.0120, 0.0096);
            let violet = dye(0.0082, 0.0066, 0.0122);
            violet.lerp(green, smooth(5.5, 3.0, k) * (0.4 + 0.6 * above))
        }
        Bird::Jackdaw => {
            let black = dye(0.0052, 0.0060, 0.0084);
            let slate = dye(0.0150, 0.0160, 0.0190);
            let shawl = dye(0.0680, 0.0700, 0.0770);
            let body = slate.lerp(black, above);
            // Grey lies on the nape and the sides of the neck; the cap and
            // the face before the eye stay black.
            let grey = smooth(6.4, 7.6, k) * smooth(11.2, 9.9, k) * smooth(-0.75, -0.15, s);
            let cap = smooth(9.4, 10.2, k) * smooth(0.45, 0.80, s);
            body.lerp(shawl, grey * (1.0 - cap))
        }
        Bird::Kestrel => {
            let rust = dye(0.0700, 0.0300, 0.0150);
            let cream = dye(0.1000, 0.0760, 0.0480);
            let grey = dye(0.0480, 0.0530, 0.0600);
            let throat = dye(0.1080, 0.0950, 0.0720);
            let body = cream.lerp(rust, above);
            let rump = grey.lerp(cream, 1.0 - above);
            body.lerp(rump, smooth(1.4, 0.4, k)).lerp(
                throat.lerp(grey, smooth(-0.55, -0.05, s)),
                smooth(7.4, 8.8, k),
            )
        }
        Bird::Goshawk => {
            let slate = dye(0.0200, 0.0230, 0.0270);
            let white = dye(0.1080, 0.1080, 0.1040);
            let cap = dye(0.0095, 0.0105, 0.0125);
            let down = dye(0.1240, 0.1240, 0.1220);
            white
                .lerp(slate, above)
                .lerp(down, smooth(1.6, 0.8, k) * (1.0 - above))
                .lerp(
                    white.lerp(cap, smooth(-0.55, -0.10, s)),
                    smooth(8.0, 9.2, k),
                )
        }
        Bird::Owl => {
            let bark = dye(0.0370, 0.0260, 0.0170);
            let pale = dye(0.0860, 0.0720, 0.0540);
            let crown = dye(0.0440, 0.0320, 0.0220);
            pale.lerp(bark, above).lerp(crown, head)
        }
        Bird::Gull => {
            let white = dye(0.1240, 0.1240, 0.1230);
            let mantle = dye(0.0540, 0.0590, 0.0650);
            let back = above * smooth(1.3, 2.0, k) * smooth(6.6, 5.6, k);
            white.lerp(mantle, back)
        }
        Bird::Mallard => {
            let flank = dye(0.0880, 0.0870, 0.0820);
            let back = dye(0.0360, 0.0290, 0.0230);
            let breast = dye(0.0310, 0.0150, 0.0095);
            let bottle = dye(0.0030, 0.0230, 0.0120);
            let black = dye(0.0050, 0.0056, 0.0066);
            flank
                .lerp(back, above)
                .lerp(black, smooth(2.0, 1.3, k))
                .lerp(breast, smooth(4.6, 5.2, k))
                .lerp(bottle, smooth(7.6, 8.0, k))
        }
        Bird::Heron => {
            let grey = dye(0.0480, 0.0530, 0.0600);
            let white = dye(0.1120, 0.1120, 0.1100);
            let nape = dye(0.0800, 0.0820, 0.0860);
            white
                .lerp(grey, above * smooth(6.6, 5.4, k))
                .lerp(nape, above * smooth(6.0, 7.0, k) * (1.0 - head))
        }
        Bird::Goose => {
            let brown = dye(0.0330, 0.0270, 0.0220);
            let pale = dye(0.0660, 0.0590, 0.0500);
            let vent = dye(0.1220, 0.1220, 0.1200);
            let neck = dye(0.0420, 0.0340, 0.0270);
            pale.lerp(brown, above)
                .lerp(vent, smooth(2.0, 1.0, k) * smooth(0.6, 0.0, s))
                .lerp(neck, smooth(6.0, 7.2, k))
        }
        Bird::Eagle => {
            let brown = dye(0.0270, 0.0190, 0.0125);
            let dark = dye(0.0180, 0.0128, 0.0090);
            let straw = dye(0.0760, 0.0580, 0.0360);
            dark.lerp(brown, above).lerp(straw, smooth(5.6, 8.6, k))
        }
        Bird::Condor => {
            let black = dye(0.0050, 0.0054, 0.0068);
            let bald = dye(0.0350, 0.0270, 0.0300);
            black.lerp(bald, smooth(6.6, 7.4, k))
        }
    }
}

/// The colour of its wing from above: so far out (0 at the body, 1 at its
/// end) and so far behind the bones (0 to 1); shut or spread it is the same.
fn wing(of: Bird, far: f32, back: f32) -> Vec3 {
    match of {
        Bird::Starling => dye(0.0062, 0.0105, 0.0090).lerp(dye(0.0088, 0.0082, 0.0072), back),
        Bird::Jackdaw => dye(0.0058, 0.0068, 0.0100),
        Bird::Kestrel => {
            dye(0.0720, 0.0310, 0.0155).lerp(dye(0.0150, 0.0115, 0.0100), smooth(0.52, 0.66, far))
        }
        Bird::Goshawk => dye(0.0205, 0.0235, 0.0275).lerp(dye(0.0150, 0.0165, 0.0190), far),
        Bird::Owl => dye(0.0360, 0.0250, 0.0165),
        Bird::Gull => dye(0.0560, 0.0610, 0.0670),
        Bird::Mallard => dye(0.0340, 0.0285, 0.0235),
        Bird::Heron => {
            dye(0.0520, 0.0570, 0.0640).lerp(dye(0.0090, 0.0100, 0.0130), smooth(0.55, 0.72, far))
        }
        Bird::Goose => {
            // The front of a greylag's wing is nearly white.
            dye(0.0450, 0.0465, 0.0480).lerp(dye(0.0300, 0.0245, 0.0200), smooth(0.20, 0.55, back))
        }
        Bird::Eagle => dye(0.0330, 0.0235, 0.0150).lerp(dye(0.0200, 0.0140, 0.0095), back),
        Bird::Condor => {
            let white = dye(0.1150, 0.1140, 0.1100);
            dye(0.0050, 0.0054, 0.0068).lerp(
                white,
                smooth(0.80, 0.95, back) * smooth(0.80, 0.70, far) * smooth(0.12, 0.22, far),
            )
        }
    }
}

/// Its wing from below.
fn lining(of: Bird) -> Vec3 {
    match of {
        Bird::Starling => dye(0.0240, 0.0195, 0.0160),
        Bird::Jackdaw => dye(0.0130, 0.0140, 0.0165),
        Bird::Kestrel => dye(0.0980, 0.0820, 0.0600),
        Bird::Goshawk => dye(0.0860, 0.0860, 0.0830),
        Bird::Owl => dye(0.0800, 0.0660, 0.0470),
        Bird::Gull => dye(0.1200, 0.1200, 0.1190),
        Bird::Mallard => dye(0.1120, 0.1100, 0.1050),
        Bird::Heron => dye(0.0420, 0.0460, 0.0520),
        Bird::Goose => dye(0.0560, 0.0560, 0.0560),
        Bird::Eagle => dye(0.0165, 0.0118, 0.0082),
        Bird::Condor => dye(0.0050, 0.0054, 0.0066),
    }
}

/// The feathers of the arm, `t` from the body to the wrist.
fn secondary(of: Bird, t: f32) -> Vane {
    let one = |c: Vec3| vane(c, c);
    match of {
        Bird::Starling => Vane {
            rim: Some(dye(0.0520, 0.0370, 0.0220)),
            ..one(dye(0.0095, 0.0088, 0.0082))
        },
        Bird::Jackdaw => vane(dye(0.0056, 0.0066, 0.0100), dye(0.0080, 0.0088, 0.0120)),
        Bird::Kestrel => Vane {
            bars: 2,
            bar: dye(0.0130, 0.0100, 0.0090),
            ..one(
                dye(0.0660, 0.0290, 0.0150).lerp(dye(0.0170, 0.0130, 0.0110), smooth(0.55, 0.9, t))
            )
        },
        Bird::Goshawk => Vane {
            bars: 3,
            bar: dye(0.0100, 0.0110, 0.0130),
            ..one(dye(0.0230, 0.0255, 0.0290))
        },
        Bird::Owl => Vane {
            bars: 4,
            bar: dye(0.0200, 0.0135, 0.0090),
            ..one(dye(0.0600, 0.0450, 0.0300))
        },
        Bird::Gull => Vane {
            rim: Some(dye(0.1240, 0.1240, 0.1230)),
            ..one(dye(0.0600, 0.0650, 0.0710))
        },
        Bird::Mallard => {
            // The mirror: blue between black, with white on both sides.
            let blue = dye(0.0080, 0.0130, 0.0560);
            let plain = one(dye(0.0400, 0.0340, 0.0285));
            if (0.45..0.98).contains(&t) {
                Vane {
                    band: Some(dye(0.0050, 0.0056, 0.0070)),
                    rim: Some(dye(0.1240, 0.1240, 0.1220)),
                    ..one(blue)
                }
            } else {
                plain
            }
        }
        Bird::Heron => vane(dye(0.0360, 0.0400, 0.0460), dye(0.0110, 0.0120, 0.0150)),
        Bird::Goose => Vane {
            rim: Some(dye(0.0980, 0.0920, 0.0820)),
            ..one(dye(0.0230, 0.0190, 0.0160))
        },
        Bird::Eagle => vane(dye(0.0165, 0.0118, 0.0082), dye(0.0125, 0.0092, 0.0068)),
        Bird::Condor => {
            let white = dye(0.1180, 0.1170, 0.1130);
            Vane {
                rim: Some(dye(0.0050, 0.0054, 0.0068)),
                ..vane(white, white * 0.9)
            }
        }
    }
}

/// The feathers of the hand, `t` from the wrist to the end.
fn primary(of: Bird, t: f32) -> Vane {
    let one = |c: Vec3| vane(c, c);
    match of {
        Bird::Starling => Vane {
            rim: Some(dye(0.0560, 0.0400, 0.0240)),
            ..one(dye(0.0170, 0.0140, 0.0120))
        },
        Bird::Jackdaw => one(dye(0.0054, 0.0062, 0.0088)),
        Bird::Kestrel => Vane {
            bars: 3,
            bar: dye(0.0230, 0.0170, 0.0135),
            ..one(dye(0.0130, 0.0100, 0.0090))
        },
        Bird::Goshawk => Vane {
            bars: 4,
            bar: dye(0.0095, 0.0105, 0.0125),
            ..one(dye(0.0230, 0.0250, 0.0280))
        },
        Bird::Owl => Vane {
            bars: 5,
            bar: dye(0.0170, 0.0115, 0.0080),
            ..one(dye(0.0640, 0.0480, 0.0320))
        },
        Bird::Gull => {
            let black = dye(0.0050, 0.0054, 0.0064);
            let grey = dye(0.0600, 0.0650, 0.0710);
            Vane {
                rim: Some(dye(0.1240, 0.1240, 0.1230)),
                ..vane(
                    grey.lerp(black, smooth(0.55, 0.95, t)),
                    grey.lerp(black, smooth(0.10, 0.45, t)),
                )
            }
        }
        Bird::Mallard => one(dye(0.0280, 0.0240, 0.0210)),
        Bird::Heron => one(dye(0.0080, 0.0090, 0.0115)),
        Bird::Goose => vane(dye(0.0320, 0.0300, 0.0290), dye(0.0100, 0.0095, 0.0095)),
        Bird::Eagle => one(dye(0.0095, 0.0072, 0.0056)),
        Bird::Condor => one(dye(0.0046, 0.0050, 0.0062)),
    }
}

fn rudder(of: Bird, middle: bool) -> Vane {
    let one = |c: Vec3| vane(c, c);
    match of {
        Bird::Starling => Vane {
            rim: Some(dye(0.0560, 0.0400, 0.0240)),
            ..one(dye(0.0130, 0.0115, 0.0100))
        },
        Bird::Jackdaw => one(dye(0.0056, 0.0064, 0.0092)),
        Bird::Kestrel => Vane {
            band: Some(dye(0.0060, 0.0060, 0.0070)),
            rim: Some(dye(0.1160, 0.1150, 0.1100)),
            ..one(dye(0.0540, 0.0590, 0.0660))
        },
        Bird::Goshawk => Vane {
            bars: 4,
            bar: dye(0.0115, 0.0125, 0.0145),
            rim: Some(dye(0.1000, 0.1000, 0.0960)),
            ..one(dye(0.0360, 0.0385, 0.0420))
        },
        Bird::Owl => Vane {
            bars: 4,
            bar: dye(0.0230, 0.0160, 0.0110),
            rim: Some(dye(0.0880, 0.0760, 0.0580)),
            ..one(dye(0.0480, 0.0350, 0.0230))
        },
        Bird::Gull => one(dye(0.1240, 0.1240, 0.1230)),
        Bird::Mallard => one(if middle {
            dye(0.0050, 0.0056, 0.0070)
        } else {
            dye(0.1180, 0.1160, 0.1100)
        }),
        Bird::Heron => vane(dye(0.0520, 0.0560, 0.0620), dye(0.0360, 0.0400, 0.0450)),
        Bird::Goose => Vane {
            rim: Some(dye(0.1220, 0.1220, 0.1200)),
            ..one(dye(0.0260, 0.0215, 0.0180))
        },
        Bird::Eagle => one(dye(0.1200, 0.1180, 0.1080)),
        Bird::Condor => one(dye(0.0048, 0.0052, 0.0064)),
    }
}

/// How its trunk lies, to lay things on it: the shut wings, for one.
struct Lain {
    trunk: [[f32; 5]; 7],
    round: f32,
    middle: Vec3,
    turn: (f32, f32),
    /// Which way the tail goes from the end of the trunk.
    tail: Vec3,
}

impl Lain {
    fn set(&self, x: f32, y: f32) -> Vec3 {
        let (s, c) = self.turn;
        self.middle + Vec3::new(x * c - y * s, x * s + y * c, 0.0)
    }

    /// The cut of the trunk so far along it, in lengths of it.
    fn cut(&self, x: f32) -> [f32; 5] {
        let t = &self.trunk;
        let k = (1..6).find(|k| x < t[*k][0]).unwrap_or(6);
        let f = ((x - t[k - 1][0]) / (t[k][0] - t[k - 1][0])).clamp(0.0, 1.0);
        std::array::from_fn(|n| t[k - 1][n].lerp(t[k][n], f) * if n > 0 { self.round } else { 1.0 })
    }

    /// A place upon its feathers: so far along, so many turns up from its
    /// side, on side `s`, that much off. Behind the trunk it lies on the
    /// tail. And which way is out there.
    fn hug(&self, x: f32, up: f32, off: f32, s: f32) -> (Vec3, Vec3) {
        const END: f32 = -0.40;
        let c = self.cut(x.max(END));
        let (sin, cos) = (up * std::f32::consts::TAU).sin_cos();
        let past = (END - x).max(0.0);
        // Over the tail the two wings come together and lie flat.
        let thin = 1.0 - 0.72 * smooth(0.0, 0.42, past);
        let (wide, high) = (c[2] * thin, if sin > 0.0 { c[3] } else { c[4] } * thin);
        let mid = self.set(x.max(END), c[1]) + self.tail * past;
        let along = self.turn;
        let rise = Vec3::new(-along.0, along.1, 0.0);
        let out = (rise * sin * wide + Vec3::Z * s * cos * high).normalize_or(Vec3::Z * s);
        (
            mid + rise * sin * high + Vec3::Z * s * cos * wide + out * off,
            out,
        )
    }
}

impl Beast {
    /// A bird, its beak towards x, grown for that pull.
    pub fn fowl(of: Bird, crunched: bool, pull: Pull, perch: Perch) -> Self {
        let long = plan(of).long * (of.measured()[0] as f32).powf(0.34);
        let b = Self::fowl_drawn(of, crunched, perch).sized(long);
        let b = if matches!(perch, Perch::Flies(_)) {
            b
        } else {
            b.grounded()
        };
        b.under(pull)
    }

    /// The same, its trunk one metre long.
    fn fowl_drawn(of: Bird, crunched: bool, perch: Perch) -> Self {
        let plan = plan(of);
        let [mass, span, area] = of.measured().map(|v| v as f32);
        let long = plan.long * mass.powf(0.34);
        // Flesh and bone weigh little less than water; feathers nothing.
        let round = (mass / (720.0 * std::f32::consts::PI * long * 0.62)).sqrt() / long * plan.full;
        let up = matches!(perch, Perch::Flies(_));
        let pitch = match perch {
            Perch::Stands => plan.pitch,
            Perch::Sits => 0.30 * plan.pitch,
            Perch::Flies(w) => 0.04 + w.noses,
        };
        let mut lain = Lain {
            trunk: plan.trunk,
            round,
            middle: Vec3::ZERO,
            turn: pitch.sin_cos(),
            tail: Vec3::NEG_X,
        };
        // It stands as high as its legs show, and holds its tail clear of the
        // ground.
        let [shank, shown, ..] = plan.legs;
        if !up {
            let low = plan.trunk[1..6]
                .iter()
                .map(|c| lain.set(c[0], (c[1] - 0.9 * c[4]) * round).y)
                .fold(f32::MAX, f32::min);
            lain.middle.y = if perch == Perch::Sits {
                -low
            } else {
                0.95 * shank + shown - low
            };
            let root = lain.set(-0.42, 0.0).y;
            let most = ((root - 0.07) / (plan.tail[0] + 0.16)).clamp(-0.2, 0.95);
            let falls = pitch.min(most.asin());
            lain.tail = Vec3::new(-falls.cos(), -falls.sin(), 0.0);
        } else {
            lain.middle.y = 1.0;
            lain.tail = Vec3::new(-lain.turn.1, -lain.turn.0, 0.0);
        }
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        // ---- Trunk, neck and head on one line.
        let mut spine: Vec<Rib> = plan
            .trunk
            .iter()
            .map(|c| {
                let p = lain.set(c[0], c[1] * round);
                (p.x, p.y, 0.0, c[2] * round, c[3] * round, c[4] * round, 0.0)
            })
            .collect();
        let base = lain.set(plan.trunk[6][0], plan.trunk[6][1] * round);
        let ways = if up { plan.out } else { plan.neck };
        let place = |v: Vec2| base + Vec3::new(v.x, v.y, 0.0);
        let nape = place(ways[2]);
        // The neck runs in one bow through its places.
        let tail_side = lain.set(plan.trunk[5][0], plan.trunk[5][1] * round);
        let h = plan.head;
        let next = nape + Vec3::new(plan.skull[1][0], plan.skull[1][1], 0.0) * h;
        let through = [tail_side, base, place(ways[0]), place(ways[1]), nape, next];
        let thick = [
            plan.trunk[6][3] * round,
            plan.thick[0],
            plan.thick[1],
            plan.skull[0][3] * h,
        ];
        for n in 1..3 * FINER {
            let t = n as f32 / FINER as f32;
            let (k, f) = (t as usize, t.fract());
            let [a, b, c, d] = [0, 1, 2, 3].map(|m| through[k + m]);
            let p = 0.5
                * (2.0 * b
                    + (c - a) * f
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
                    + (3.0 * b - a - 3.0 * c + d) * f * f * f);
            let r = thick[k].lerp(thick[k + 1], f);
            spine.push((p.x, p.y, 0.0, r, r, r, 0.0));
        }
        for c in plan.skull {
            spine.push((
                nape.x + c[0] * h,
                nape.y + c[1] * h,
                0.0,
                c[2] * h,
                c[3] * h,
                c[4] * h,
                c[5],
            ));
        }
        let bald = of == Bird::Condor;
        let ink = |k: usize, s: f32| {
            let hide = if bald && k >= 8 {
                Hide::Cracks
            } else {
                Hide::Feathers
            };
            (hide, coat(of, counted(k), s), 0.0)
        };
        let sides = if crunched { (8, 5) } else { (14, 8) };
        b.mantle(&spine, (0.18, 0.82), sides.0, ink);
        b.mantle(&spine, (-0.18, 0.18), sides.1, ink);
        b.trunk(&spine);
        b.fowl_beak(&plan, &spine);
        b.fowl_eyes(of, &plan, &spine);
        // ---- Tail.
        let [length, half, fan, short] = plan.tail;
        let root = lain.set(-0.40, 0.02 * round);
        let spread = if up { fan } else { 0.030 };
        let over = Vec3::new(-lain.tail.y, lain.tail.x, 0.0);
        let over = over * over.y.signum();
        for n in 0..7 {
            let f = n as f32 - 3.0;
            b.vane(
                rudder(of, n == 3),
                0.0,
                root + over * (0.030 - 0.009 * f.abs()) + Vec3::Z * 0.020 * f,
                (lain.tail + Vec3::Z * spread * f).normalize(),
                over + Vec3::Z * 0.06 * f,
                (length * (1.0 - short * f.abs()) + 0.16, half),
            );
        }
        // ---- Wings and legs.
        let reach = |k: f32| {
            let mut dry = Self {
                crunched: true,
                ..Self::default()
            };
            let still = Perch::Flies(Wings::STILL);
            dry.fowl_wing(of, &plan, &still, 1, k, area / (span * long), &lain);
            dry.corners.iter().map(|c| c.at.z).fold(0.0, f32::max)
        };
        // As long as was measured: the arm is stretched until it is.
        let (near, far) = (reach(0.5), reach(1.0));
        let k = 0.5 + 0.5 * (0.5 * span / long - near) / (far - near);
        for side in 0..2 {
            b.fowl_wing(of, &plan, &perch, side, k, area / (span * long), &lain);
            b.fowl_leg(of, &plan, perch != Perch::Stands, side, &lain);
        }
        b.fowl_marks(of, &plan, &spine, &lain);
        if let Perch::Flies(w) = perch {
            b.banked(&w, &lain, base.x);
        }
        b
    }

    /// Leant over into a turn, all but the head, which stays level; and the
    /// tail twisted against the rest.
    fn banked(&mut self, w: &Wings, lain: &Lain, neck: f32) {
        let middle = lain.middle;
        let turned = |p: Vec3| {
            let q = p - middle;
            let near = smooth(0.42, 0.30, q.z.abs());
            let head = near * smooth(neck, neck + 0.30, p.x);
            let tail = near * smooth(-0.45, -0.85, q.x);
            let roll = Quat::from_rotation_x(w.banks * (1.0 - 0.88 * head) + w.steers * tail);
            let hinge = Vec3::X * (neck - middle.x);
            let look = Quat::from_rotation_y(w.looks * head);
            middle + roll * (hinge + look * (q - hinge))
        };
        for c in &mut self.corners {
            c.at = turned(c.at);
        }
        for d in &mut self.dabs {
            d.at = turned(d.at);
        }
        for l in &mut self.strokes {
            l.ends = l.ends.map(turned);
        }
        for r in &mut self.solid {
            r.ends = r.ends.map(turned);
        }
    }

    fn stroke(&mut self, a: Vec3, b: Vec3, half: f32, ink: Vec3) {
        self.strokes.push(Stroke {
            ends: [a, b],
            half,
            ink,
        });
    }

    /// A line over the skin of a spine, from one turn about it to another, at
    /// a cut that may change on the way.
    fn belt(&mut self, spine: &[Rib], k: (f32, f32), turn: (f32, f32), half: f32, ink: Vec3) {
        let at = |t: f32| Self::on_skin(spine, cut_of(k.0.lerp(k.1, t)), turn.0.lerp(turn.1, t)).0;
        for n in 0..8 {
            self.stroke(at(n as f32 / 8.0), at((n + 1) as f32 / 8.0), half, ink);
        }
    }

    /// A feather, and what is drawn on it.
    fn vane(
        &mut self,
        v: Vane,
        bend: f32,
        root: Vec3,
        way: Vec3,
        out: Vec3,
        (long, half): (f32, f32),
    ) {
        self.bent_feather(bend, root, way, out, (long, half), (v.root, v.end));
        let aside = way.cross(out).normalize_or(Vec3::Z);
        let at = |t: f32, s: f32| {
            root + (way * t + out * bend * t * t) * long
                + aside * s * half
                + out * half * 0.22 * (1.0 - s.abs())
        };
        let mut across = |t: f32, thick: f32, ink: Vec3| {
            // Slanting a little to the end, as bars do.
            for s in [-1.0f32, 1.0] {
                let ends = [at(t + 0.02, 0.0), at(t, s)];
                self.strokes.push(Stroke {
                    ends,
                    half: thick,
                    ink,
                });
            }
        };
        for n in 0..v.bars {
            let t = 0.30 + 0.58 * (n as f32 + 0.5) / v.bars as f32;
            across(t, (0.16 * long / v.bars as f32).min(0.045 * long), v.bar);
        }
        if let Some(ink) = v.band {
            across(0.86, 0.055 * long, ink);
        }
        if let Some(ink) = v.rim {
            across(0.985, 0.040 * long, ink);
        }
    }

    /// Its beak: the upper half over the lower, shut, with a dark line
    /// between them, nostrils, and what else grows on it.
    fn fowl_beak(&mut self, plan: &Plan, spine: &[Rib]) {
        let last = spine[FACE];
        let [far, deep, wide, hook, end] = plan.beak;
        let root = Vec3::new(last.0 - 0.10 * plan.head, last.1, 0.0);
        let p = |x: f32, y: f32| root + Vec3::new(x * far, y, 0.0);
        let droop = 0.10 * deep;
        // Straight ones sink a little to their point; hooked ones bow, and
        // their end hangs down before the lower.
        let upper = [
            (p(-0.18, 0.20 * deep), wide * 1.05, deep * 0.98),
            (
                p(0.18, 0.24 * deep - droop),
                wide,
                deep * (0.86 + 0.14 * hook),
            ),
            (
                p(0.50, 0.22 * deep - 2.0 * droop + 0.05 * hook * deep),
                wide.lerp(end, 0.38),
                deep * (0.58 + 0.30 * hook),
            ),
            (
                p(0.80 + 0.04 * hook, -3.0 * droop - 0.20 * hook * deep),
                wide.lerp(end, 0.72),
                deep * (0.34 + 0.26 * hook),
            ),
            (
                p(1.0 - 0.02 * hook, -3.6 * droop - 1.15 * hook * deep),
                end,
                deep * (0.12 + 0.10 * hook),
            ),
        ];
        let cut = |c: &(Vec3, f32, f32)| (c.0, Vec3::Z, Vec3::Y, c.1, c.2);
        self.slab(&upper.each_ref().map(cut), Hide::Horn, plan.horn);
        let lower = [
            (p(-0.18, -0.72 * deep), wide * 0.88, deep * 0.44),
            (p(0.30, -0.66 * deep - droop), wide * 0.80, deep * 0.36),
            (
                p(
                    0.80 - 0.14 * hook,
                    -0.44 * deep - 3.0 * droop - 0.20 * hook * deep,
                ),
                (0.9 * wide).lerp(end, 0.80),
                deep * 0.16,
            ),
        ];
        let under = (plan.horn.0 * 0.8, plan.horn.1 * 0.8);
        self.slab(&lower.each_ref().map(cut), Hide::Horn, under);
        let solid = |c: &(Vec3, f32, f32)| (c.0, c.1.min(c.2).max(0.002));
        self.bone(Part::Trunk, &upper.each_ref().map(solid));
        for s in [-1.0f32, 1.0] {
            let side = |x: f32, y: f32, z: f32| p(x, y) + Vec3::Z * z * s;
            // The gape, from under the eye forward.
            self.stroke(
                side(-0.30, -0.46 * deep, wide * 1.05),
                side(0.66, -0.42 * deep - 2.4 * droop, wide.lerp(end, 0.55) * 0.9),
                0.0052,
                dye(0.0080, 0.0060, 0.0055),
            );
            self.stroke(
                side(0.16, 0.42 * deep, wide * 0.80),
                side(0.28, 0.36 * deep, wide * 0.80),
                0.0058,
                dye(0.0080, 0.0060, 0.0055),
            );
        }
        if plan.hunts {
            // The cere: bare yellow skin that the beak grows out of.
            let cere = [
                (p(-0.24, 0.20 * deep), wide * 1.16, deep * 1.06),
                (p(0.14, 0.26 * deep - droop), wide * 1.10, deep * 1.02),
            ];
            let skin = dye(0.112, 0.084, 0.018);
            self.slab(&cere.each_ref().map(cut), Hide::Cracks, (skin, skin * 0.9));
        }
    }

    fn fowl_eyes(&mut self, of: Bird, plan: &Plan, spine: &[Rib]) {
        let h = plan.head;
        for s in [-1.0f32, 1.0] {
            let on = |k: f32, turn: f32| Self::on_skin(spine, cut_of(k), 0.5 + s * turn);
            let (black, bare) = (dye(0.004, 0.004, 0.005), dye(0.112, 0.084, 0.018));
            match of {
                Bird::Owl => {
                    // Two shallow dishes of stiff feathers, rimmed dark, that
                    // meet over the beak; the eyes sit in the middle of them.
                    let face = spine[FACE - 1];
                    let out = Vec3::new(0.93, -0.02, 0.36 * s).normalize();
                    let up = Vec3::Y;
                    let aside = out.cross(up).normalize();
                    let up = aside.cross(out);
                    let mid = Vec3::new(face.0 + 0.06 * h, face.1 + 0.02 * h, 0.44 * h * s);
                    let ring = |u: f32, r: f32, high: f32| {
                        let (sin, cos) = (u * std::f32::consts::TAU).sin_cos();
                        // Taller than wide, and cut straight at the middle.
                        let q =
                            mid + (aside * cos * 0.56 + up * sin * 0.80) * r * h + out * high * h;
                        Vec3::new(q.x, q.y, if s > 0.0 { q.z.max(0.0) } else { q.z.min(0.0) })
                    };
                    let (rim, pale) = (dye(0.0180, 0.0120, 0.0080), dye(0.0900, 0.0760, 0.0560));
                    self.sheet((12, 3), Hide::Feathers, |u, v| {
                        let n = (v * 3.0).round() as usize;
                        (
                            ring(
                                u,
                                [1.10, 0.98, 0.62, 0.20][n],
                                [-0.16, 0.05, 0.00, -0.04][n],
                            ),
                            [rim, rim, pale, pale * 0.55][n],
                        )
                    });
                    for n in 0..22 {
                        let u = n as f32 / 22.0;
                        self.stroke(
                            ring(u, 0.44, 0.02),
                            ring(u + 0.01, 0.80, 0.04),
                            0.0050,
                            dye(0.0420, 0.0320, 0.0220),
                        );
                    }
                    // White brows that run down between the eyes.
                    for (a, b) in [((0.20, 0.96), (0.09, 0.42)), ((0.09, 0.42), (0.13, -0.10))] {
                        let y = |v: (f32, f32)| {
                            Vec3::new(face.0 + 0.17 * h, face.1 + v.1 * h * 0.7, v.0 * h * s)
                        };
                        self.stroke(y(a), y(b), 0.020, dye(0.1180, 0.1120, 0.0980));
                    }
                    self.bead(
                        (mid + out * 0.02 * h, out),
                        plan.eye * h,
                        plan.iris,
                        rim * 0.5,
                    );
                }
                _ if plan.hunts && of != Bird::Kestrel => {
                    let (eye, out) = on(11.35, 0.185);
                    let bone = coat(of, 11.0, 0.6) * 0.8;
                    self.hunting_eye(
                        (eye, (out + Vec3::X * 0.20).normalize()),
                        plan.eye * h * 1.25,
                        plan.iris * 2.0,
                        (bone, bare * 0.12),
                    );
                }
                _ => {
                    let (k, turn, ring) = match of {
                        // A falcon's: large, dark, ringed with yellow.
                        Bird::Kestrel => (11.35, 0.200, bare * 0.24),
                        Bird::Condor => (11.45, 0.205, dye(0.030, 0.018, 0.018)),
                        Bird::Heron => (11.60, 0.200, bare * 0.12),
                        Bird::Gull => (11.30, 0.190, bare * 0.14),
                        Bird::Goose => (11.25, 0.180, dye(0.090, 0.046, 0.026)),
                        _ => (11.35, 0.190, black),
                    };
                    let (eye, out) = on(k, turn);
                    let small = if ring == black { 0.82 } else { 1.0 };
                    let sunk = eye - out * 0.10 * plan.eye * h;
                    self.bead((sunk, out), plan.eye * h * small, plan.iris * 2.5, ring);
                }
            }
        }
    }

    /// A wing, laid out along the joints that the roc's has, stretched to
    /// what was measured; shut, it lies on the flank.
    #[allow(clippy::too_many_arguments)]
    fn fowl_wing(
        &mut self,
        of: Bird,
        plan: &Plan,
        perch: &Perch,
        side: usize,
        k: f32,
        chord: f32,
        lain: &Lain,
    ) {
        let s = if side == 0 { -1.0f32 } else { 1.0 };
        let shut = !matches!(perch, Perch::Flies(_));
        let held = match perch {
            Perch::Flies(w) => Held::at(super::Moment::Flies(*w), side),
            _ => Held::at(super::Moment::Flies(Wings::STILL), 1),
        };
        let from = held.arm[0];
        let shoulder = lain.set(0.30, 0.40 * lain.round) + Vec3::Z * 0.72 * lain.round * s;
        let put = |p: Vec3| {
            let q = (p - from) * k;
            shoulder + Vec3::new(q.x, q.y, q.z * s)
        };
        let dir = |v: Vec3| Vec3::new(v.x, v.y, v.z * s);
        let hug = |x: f32, a: f32, off: f32| lain.hug(x, a, off, s);
        let end: f32 = ARM.iter().sum();
        let knuckles = end - ARM[3];
        // Its breadth at the body, on the roc's page.
        let broad = chord * plan.chord / k;
        let cover = |far: f32| broad * (0.46 - 0.22 * smooth(knuckles * 0.6, end, far));
        let tips = plan.tips;
        // Where a place of the wing lies when it is shut: `v` from the
        // shoulder back, `u` from its upper edge down.
        let folded = |u: f32, v: f32, off: f32| {
            // What trails lies further back than what leads.
            let x = 0.40.lerp(-0.46, 0.70 * v + 0.30 * u * smooth(0.0, 0.2, v));
            let grown = smooth(-0.10, 0.30, v).sqrt();
            let top = 0.165 + 0.020 * v;
            let low = -0.045 - 0.055 * (3.1 * v).sin() + 0.075 * v * v;
            let mid = 0.075;
            let a = mid + (top.lerp(low, u) - mid) * grown;
            hug(x, a, off * (0.4 + 0.6 * grown))
        };
        // ---- The small feathers over arm and hand, above and below.
        let grid = if self.crunched { (4, 9) } else { (6, 16) };
        for above in [true, false] {
            self.sheet(grid, Hide::Feathers, |u, v| {
                let far = v * end;
                let (at, _, trail, up) = along(&held, far);
                let thin = 1.0 - 0.95 * smooth(knuckles, end, far);
                let behind = (-0.05 + (0.05 + cover(far)) * u) * thin;
                let bulge = 0.012 + 0.050 * (3.1 * u.powf(0.6)).sin();
                let high = bulge * thin * if above { 1.0 } else { -0.35 };
                let there = if shut {
                    folded(u, v, if above { 0.030 } else { -0.030 }).0
                } else {
                    put(at + trail * behind + up * high)
                };
                let ink = if above {
                    wing(of, far / end, u)
                } else {
                    lining(of)
                };
                (there, ink)
            });
        }
        let at = |n: usize| {
            if shut {
                folded(0.4, n as f32 * 0.25, -0.02).0
            } else {
                put(held.arm[n])
            }
        };
        let bones =
            [(0, 0.055), (1, 0.045), (2, 0.034), (3, 0.022)].map(|(n, r)| (at(n), r * k.min(1.0)));
        self.bone(Part::Limb(4 + side as u8), &bones);
        // ---- Two rows that lie over the roots of the long ones.
        let point = |t: f32, x: f32, a: f32, off: f32, to: (f32, f32)| {
            // Shut: a root on the flank, and which way it lies from there.
            let (root, out) = hug(x, a, off);
            let (aim, _) = hug(to.0, to.1, off * 0.8 + 0.004 * t);
            (root, (aim - root).normalize_or(Vec3::NEG_X), out)
        };
        for n in 0..6 {
            let t = n as f32 / 5.0;
            let own = lot(n + 20 * side, 135);
            let far = 0.10 + (knuckles - 0.10) * t;
            let (p, _, trail, up) = along(&held, far);
            let (root, way, up) = if shut {
                let a = 0.165.lerp(-0.030, t);
                point(t, 0.10 - 0.05 * t, a, 0.036, (-0.45, a.lerp(0.09, 0.5)))
            } else {
                (
                    put(p + trail * cover(far) * 0.42 + up * 0.050),
                    dir(trail),
                    dir(up),
                )
            };
            let ink = wing(of, far / end, 0.60);
            let v = Vane {
                rim: matches!(of, Bird::Starling | Bird::Goose | Bird::Owl)
                    .then(|| secondary(of, t).rim.unwrap_or(dye(0.0820, 0.0700, 0.0520))),
                ..vane(ink * 0.9, ink * (0.95 + 0.2 * own))
            };
            self.vane(
                v,
                0.0,
                root,
                way.normalize(),
                up.normalize(),
                (
                    if shut { 0.30 } else { 0.42 * broad * k },
                    if shut { 0.070 } else { 0.150 * k },
                ),
            );
        }
        // ---- The feathers of the arm.
        let many = if self.crunched { 8 } else { 11 };
        for n in 0..many {
            let t = n as f32 / (many - 1) as f32;
            let own = lot(n + 20 * side, 131);
            let far = 0.06 + (knuckles - 0.06) * t;
            let (p, bone, trail, up) = along(&held, far);
            let (root, way, up) = if shut {
                // The innermost lie uppermost, on the back.
                let a = 0.185.lerp(-0.035, t);
                let to = (-0.70, 0.150.lerp(0.060, t));
                point(t, -0.08 - 0.10 * t, a, 0.026 - 0.010 * t, to)
            } else {
                (
                    put(p + trail * cover(far) * 0.55 + up * 0.016),
                    // The outer ones turn towards those of the hand.
                    dir(trail + bone * 0.22 * t * t),
                    dir(up),
                )
            };
            let long = if shut {
                (0.44 + 0.16 * t) * (0.94 + 0.10 * own)
            } else {
                broad * k * (0.80 - 0.12 * t) * (0.96 + 0.08 * own)
            };
            let half = if shut { 0.062 } else { 0.165 * k };
            self.vane(
                secondary(of, t),
                held.bend * 0.35 * if shut { 0.0 } else { 1.0 },
                root,
                way.normalize(),
                up.normalize(),
                (long, half),
            );
        }
        // ---- And of the hand, which make its end.
        let ends = if self.crunched { 8 } else { 10 };
        let fingers = plan.fingers;
        for n in 0..ends {
            let f = n as f32 / (ends - 1) as f32;
            let far = knuckles - 0.14 + (ARM[3] + 0.14) * f;
            let (p, bone, trail, up) = along(&held, far);
            let turn = 0.10 + 1.32 * f.powf(1.1);
            // From those of the arm on without a step: to a point the last are
            // the longest; as fingers all are nearly alike, and the last but
            // two stand out furthest.
            let last = 1.02.lerp(0.90, fingers);
            let whole =
                (0.82 * broad).lerp(last, f.powf(1.3)) + (0.05 + 0.05 * fingers) * (3.1 * f).sin();
            let (root, way, up, long) = if shut {
                let a = 0.075.lerp(0.015, f);
                let x = -0.28 - 0.03 * f;
                // Each lies under the one before it, and reaches further.
                let to = (-0.55).lerp(tips, f.powf(0.8));
                let (root, way, out) = point(f, x, a, 0.016 - 0.008 * f, (to, 0.120));
                (root, way, out, (x - to).abs())
            } else {
                let way = trail * turn.cos() + bone * turn.sin() + up * 0.12 * f * fingers;
                (put(p + up * 0.010), dir(way), dir(up), whole * k)
            };
            let half = if shut {
                0.036
            } else {
                k * 0.105.lerp(0.054, fingers * smooth(0.2, 0.7, f))
            };
            self.vane(
                primary(of, f),
                held.bend * (0.4 + 0.6 * f) * if shut { 0.0 } else { 1.0 },
                root,
                way.normalize(),
                up.normalize(),
                (long, half),
            );
        }
    }

    fn fowl_leg(&mut self, of: Bird, plan: &Plan, up: bool, side: usize, lain: &Lain) {
        let s = if side == 0 { -1.0f32 } else { 1.0 };
        let [shank, _, thick, toe] = plan.legs;
        let round = lain.round;
        let hip = lain.set(-0.04, -0.30 * round) + Vec3::Z * 0.50 * round * s;
        let (knee, heel, foot) = if up {
            // Drawn up into the feathers; the long-legged trail them behind.
            let long = smooth(0.35, 0.45, shank);
            let back = lain.tail;
            let low = Vec3::Y * (0.86 - 0.35 * long) * round;
            let a = lain.set(-0.10, 0.0) - low + Vec3::Z * 0.34 * round * s;
            let b = a + back * (0.10 + 0.34 * long) - Vec3::Y * 0.02;
            (a, b, b + back * shank * 0.96 + Vec3::Y * 0.02)
        } else {
            // The feet under the middle of its weight, head and all.
            let under = lain.set(0.04, 0.0).x + 0.10 * plan.neck[2].x;
            let foot = Vec3::new(under, 0.016, 0.46 * round * s);
            let heel = foot + Vec3::new(-0.26, 0.96, 0.0) * shank;
            let knee = lain.set(0.02, -0.52 * round) + Vec3::Z * 0.40 * round * s;
            (knee, heel, foot)
        };
        let limb = Part::Limb(side as u8);
        // Its trousers: full on those that hunt, hidden on those that swim.
        let ink = match of {
            Bird::Kestrel => dye(0.1000, 0.0720, 0.0420),
            Bird::Goshawk => dye(0.1120, 0.1120, 0.1080),
            Bird::Eagle => dye(0.0200, 0.0140, 0.0098),
            _ => coat(of, 2.6, -0.8),
        };
        let fat = if plan.hunts { 1.25 } else { 0.92 };
        let end = knee.lerp(heel, if plan.hunts { 0.90 } else { 0.70 });
        let thigh = [
            (hip, 0.46 * round * fat),
            (knee, 0.34 * round * fat),
            (knee.lerp(heel, 0.40), 0.19 * round * fat),
            (end, 0.0150f32.max(1.25 * thick)),
        ];
        let crunched = std::mem::take(&mut self.crunched);
        self.tube(
            &thigh,
            if crunched { 6 } else { 9 },
            Hide::Feathers,
            (ink, ink * 0.85),
        );
        self.crunched = crunched;
        self.bone(limb, &thigh);
        if plan.hunts {
            // Loose, long feathers down the back of it.
            for n in 0..4 {
                let t = 0.15 + 0.22 * n as f32;
                let p = knee.lerp(heel, t) + Vec3::Z * 0.03 * s * (n % 2) as f32;
                let way = (heel - knee).normalize_or(Vec3::NEG_Y) + Vec3::NEG_X * 0.35;
                self.feather(
                    p + Vec3::NEG_X * 0.14 * round * fat * (1.0 - t),
                    way.normalize(),
                    Vec3::new(-0.8, 0.2, 0.5 * s).normalize(),
                    (0.17, 0.040),
                    (ink, ink * 0.8),
                );
            }
        }
        let horn = plan.shins;
        let bare = [
            (knee.lerp(heel, 0.60), thick * 1.05),
            (heel, thick * 1.30),
            (heel.lerp(foot, 0.45), thick * 0.92),
            (foot + (heel - foot) * 0.04, thick * 1.15),
        ];
        let hide = if of == Bird::Owl {
            Hide::Feathers
        } else {
            Hide::Cracks
        };
        let from = self.corners.len();
        self.plated(&bare, 7, 5.0, (horn * 0.9, horn));
        for c in &mut self.corners[from..] {
            c.hide = hide;
        }
        self.bone(limb, &bare);
        // Three toes ahead and one behind; an owl turns the outer one round.
        let outer = if of == Bird::Owl { 1.35 } else { 0.62 };
        let back = lain.tail;
        let mut tips = Vec::new();
        for (turn, far) in [(-0.50f32, 0.82), (0.02, 1.0), (outer, 0.84), (3.0, 0.52)] {
            let flat = Vec3::new(turn.cos(), 0.0, turn.sin() * s);
            let far = far * toe * if plan.web { 0.88 } else { 0.74 };
            let way = if up {
                (back + Vec3::NEG_Y * 0.25 + flat * 0.22).normalize()
            } else {
                flat
            };
            let places = [
                (foot, thick * 1.05),
                (
                    foot + way * far * 0.55 + Vec3::Y * 0.35 * thick,
                    thick * 0.86,
                ),
                (foot + way * far - Vec3::Y * 0.2 * thick, thick * 0.66),
            ];
            self.plated(&places, 6, 6.0, (horn, horn * 0.85));
            if !up {
                self.bone(limb, &places);
            }
            let sharp = if plan.hunts || of == Bird::Owl {
                0.080
            } else {
                0.036
            };
            let down = if up { Vec3::NEG_Y * 0.6 } else { Vec3::Y * 0.8 };
            self.claw(
                places[2].0 + Vec3::Y * 0.004,
                way,
                -down * if up { 1.0 } else { 0.4 },
                0.62 * thick,
                sharp,
            );
            tips.push(places[2].0);
        }
        if plan.web {
            for pair in [[0usize, 1], [1, 2]] {
                let [a, c] = pair.map(|n| tips[n]);
                self.sheet((2, 2), Hide::Cracks, |u, v| {
                    // Its edge is hollowed between the toes.
                    let rim = a.lerp(c, u)
                        - (a.midpoint(c) - foot) * 0.22 * (std::f32::consts::PI * u).sin();
                    (foot.lerp(rim, 0.10 + 0.88 * v), horn * 0.8)
                });
            }
        }
    }

    /// What only this one has: spots, bars, plumes and collars.
    fn fowl_marks(&mut self, of: Bird, plan: &Plan, spine: &[Rib], lain: &Lain) {
        let on = |k: f32, turn: f32| Self::on_skin(spine, cut_of(k), turn);
        let h = plan.head;
        // Loose feathers round the neck, that lie back over what is behind.
        let hackles = |b: &mut Self, k: f32, many: usize, out: f32, size: (f32, f32), ink: Vec3| {
            for n in 0..many {
                let own = lot(n + (k * 10.0) as usize, 137);
                let turn = (n as f32 + 0.4 * own + 0.5 * k.fract()) / many as f32;
                let (root, face) = on(k, turn);
                let behind = on(k - 0.8, turn).0 - root;
                let way = (behind.normalize_or(Vec3::NEG_X) + face * out).normalize();
                let ink = ink * (0.75 + 0.45 * own);
                b.feather(
                    root - face * 0.006,
                    way,
                    face,
                    (size.0 * (0.8 + 0.4 * own), size.1),
                    (ink * 0.75, ink),
                );
            }
        };
        match of {
            Bird::Starling => {
                // Buff points, small on the head and wide on flank and back.
                for n in 0..150 {
                    let (k, turn) = (0.8 + 9.6 * lot(n, 161), lot(n, 162));
                    let (at, _) = on(k, turn);
                    self.dabs.push(Dab {
                        at,
                        half: 0.0062 + 0.0058 * smooth(9.0, 3.0, k) * lot(n, 163),
                        ink: dye(0.0880, 0.0700, 0.0470),
                    });
                }
                hackles(
                    self,
                    7.2,
                    9,
                    0.22,
                    (0.10, 0.020),
                    dye(0.0130, 0.0100, 0.0180),
                );
            }
            Bird::Jackdaw => {
                hackles(
                    self,
                    7.6,
                    9,
                    0.12,
                    (0.13, 0.036),
                    dye(0.0580, 0.0600, 0.0670),
                );
            }
            Bird::Kestrel => {
                let ink = dye(0.0080, 0.0070, 0.0070);
                // Black arrowheads down the back, streaks down the breast.
                for n in 0..34 {
                    let (k, turn) = (2.2 + 4.6 * lot(n, 164), 0.5 + 0.50 * (lot(n, 165) - 0.5));
                    self.dabs.push(Dab {
                        at: on(k, turn).0,
                        half: 0.016,
                        ink,
                    });
                }
                for n in 0..42 {
                    let k = 2.4 + 4.6 * lot(n, 166);
                    let turn = 0.44 * (lot(n, 167) - 0.5);
                    self.stroke(on(k, turn).0, on(k + 0.30, turn).0, 0.0080, ink);
                }
                for s in [-1.0f32, 1.0] {
                    // The tear that runs down from a falcon's eye.
                    self.stroke(
                        on(11.5, 0.5 + 0.23 * s).0,
                        on(11.2, 0.5 + 0.38 * s).0,
                        0.013,
                        dye(0.0150, 0.0160, 0.0190),
                    );
                }
            }
            Bird::Goshawk => {
                let bar = dye(0.0270, 0.0280, 0.0300);
                for n in 0..21 {
                    let k = 1.9 + 0.29 * n as f32;
                    let wide = 0.24;
                    self.belt(spine, (k + 0.12, k - 0.05), (-wide, 0.0), 0.0072, bar);
                    self.belt(spine, (k - 0.05, k + 0.12), (0.0, wide), 0.0072, bar);
                }
                for s in [-1.0f32, 1.0] {
                    // The white brow.
                    let at = |k: f32, t: f32| on(k, 0.5 + s * t).0;
                    self.stroke(
                        at(12.3, 0.130),
                        at(11.0, 0.140),
                        0.0085,
                        dye(0.1240, 0.1240, 0.1220),
                    );
                    self.stroke(
                        at(11.0, 0.140),
                        at(9.9, 0.165),
                        0.0085,
                        dye(0.1240, 0.1240, 0.1220),
                    );
                }
                // White down under the tail.
                for n in 0..6 {
                    let f = n as f32 - 2.5;
                    let root = lain.set(-0.40, -0.22 * lain.round) + Vec3::Z * 0.030 * f;
                    self.feather(
                        root,
                        (lain.tail + Vec3::NEG_Y * 0.16 + Vec3::Z * 0.10 * f).normalize(),
                        Vec3::NEG_Y,
                        (0.24, 0.044),
                        (dye(0.1240, 0.1240, 0.1220), dye(0.1240, 0.1240, 0.1220)),
                    );
                }
            }
            Bird::Owl => {
                let dark = dye(0.0190, 0.0130, 0.0088);
                // Every feather has a dark shaft, and on the breast bars too.
                for n in 0..70 {
                    let (k, turn) = (1.6 + 5.6 * lot(n, 171), lot(n, 172));
                    self.stroke(on(k, turn).0, on(k + 0.42, turn).0, 0.0085, dark);
                    if (turn - 0.5).abs() > 0.28 {
                        for d in [0.10, 0.28] {
                            let a = on(k + d, turn - 0.018).0;
                            self.stroke(a, on(k + d, turn + 0.018).0, 0.0050, dark);
                        }
                    }
                }
                for n in 0..26 {
                    let (k, turn) = (9.0 + 2.6 * lot(n, 173), 0.5 + 0.5 * (lot(n, 174) - 0.5));
                    self.stroke(on(k, turn).0, on(k + 0.45, turn).0, 0.0090, dark);
                }
                // A row of white on each shoulder.
                for s in [-1.0f32, 1.0] {
                    for n in 0..5 {
                        let at = lain.hug(0.34 - 0.13 * n as f32, 0.150, 0.03, s).0;
                        self.dabs.push(Dab {
                            at,
                            half: 0.024,
                            ink: dye(0.1180, 0.1120, 0.0980),
                        });
                    }
                }
            }
            Bird::Gull => {
                // The red spot that its young peck at.
                let last = spine[FACE];
                let [far, deep, ..] = plan.beak;
                self.dabs.push(Dab {
                    at: Vec3::new(last.0 + 0.58 * far, last.1 - 0.80 * deep, 0.0),
                    half: 0.026,
                    ink: dye(0.0900, 0.0120, 0.0070),
                });
            }
            Bird::Mallard => {
                let white = dye(0.1240, 0.1240, 0.1220);
                self.belt(spine, (7.45, 7.45), (0.08, 0.92), 0.0190, white);
                // Fine grey lines over the flanks.
                for n in 0..26 {
                    let k = 2.2 + 0.095 * n as f32;
                    for s in [-1.0f32, 1.0] {
                        let turn = |t: f32| 0.5 + s * t;
                        let dark = dye(0.0520, 0.0500, 0.0470);
                        self.stroke(on(k, turn(0.28)).0, on(k + 0.1, turn(0.42)).0, 0.0035, dark);
                    }
                }
                // Two curls over the tail.
                for s in [-1.0f32, 1.0] {
                    let root = lain.set(-0.44, 0.52 * lain.round) + Vec3::Z * 0.014 * s;
                    let curl = |t: f32| {
                        let (sin, cos) = (t * 4.2).sin_cos();
                        root + Vec3::new(
                            -0.090 * t - 0.030 * sin,
                            0.034 * (1.0 - cos),
                            0.012 * s * t,
                        )
                    };
                    let places =
                        [0.0f32, 0.25, 0.5, 0.75, 1.0].map(|t| (curl(t), 0.017 * (1.0 - 0.7 * t)));
                    let black = dye(0.0050, 0.0056, 0.0070);
                    self.tube(&places, 5, Hide::Feathers, (black, black));
                }
                let last = spine[FACE];
                self.dabs.push(Dab {
                    at: Vec3::new(last.0 + 0.92 * plan.beak[0], last.1, 0.0),
                    half: 0.014,
                    ink: dye(0.0100, 0.0090, 0.0080),
                });
            }
            Bird::Heron => {
                let black = dye(0.0060, 0.0066, 0.0085);
                for s in [-1.0f32, 1.0] {
                    let at = |k: f32, t: f32| on(k, 0.5 + s * t).0;
                    // From over the eye to the nape, and on as two long
                    // plumes.
                    self.stroke(at(12.0, 0.120), at(10.6, 0.120), 0.0135, black);
                    self.stroke(at(10.6, 0.120), at(9.2, 0.060), 0.0145, black);
                    let root = at(9.2, 0.040);
                    let way = Vec3::new(-0.92, -0.38, 0.06 * s).normalize();
                    self.bent_feather(-0.10, root, way, Vec3::Y, (0.26, 0.010), (black, black));
                    // The dark shoulder.
                    self.dabs.push(Dab {
                        at: lain.hug(0.36, 0.05, 0.02, s).0,
                        half: 0.055,
                        ink: black,
                    });
                }
                // Dashes down the front of the neck.
                for n in 0..15 {
                    let k = 6.2 + 0.21 * n as f32;
                    let t = 0.030 * if n % 2 == 0 { 1.0 } else { -1.0 };
                    self.stroke(on(k, t).0, on(k + 0.13, t).0, 0.0070, black);
                }
                // Long loose feathers hang from the breast.
                for n in 0..6 {
                    let f = n as f32 - 2.5;
                    let (root, face) = on(6.1, 0.030 * f);
                    let way = Vec3::new(-0.10, -1.0, 0.05 * f).normalize();
                    let white = dye(0.1100, 0.1110, 0.1120);
                    self.feather(
                        root,
                        way,
                        face,
                        (0.26 - 0.02 * f.abs(), 0.017),
                        (white, white),
                    );
                }
            }
            Bird::Goose => {
                // Furrows down the neck, and pale edges in rows on the flank.
                for n in 0..12 {
                    let turn = n as f32 / 12.0;
                    let ink = dye(0.0230, 0.0185, 0.0150);
                    self.stroke(on(6.7, turn).0, on(7.9, turn + 0.03).0, 0.0055, ink);
                }
                let pale = dye(0.0880, 0.0800, 0.0690);
                let dark = dye(0.0280, 0.0230, 0.0190);
                for n in 0..10 {
                    let k = 1.7 + 0.42 * n as f32;
                    for s in [-1.0f32, 1.0] {
                        let turn = |t: f32| 0.5 + s * t;
                        self.belt(spine, (k, k + 0.18), (turn(0.22), turn(0.44)), 0.0085, pale);
                        self.belt(
                            spine,
                            (k + 0.14, k + 0.32),
                            (turn(0.24), turn(0.36)),
                            0.0085,
                            dark,
                        );
                    }
                }
            }
            Bird::Eagle => {
                // Lances of straw round neck and head.
                let straw = dye(0.0700, 0.0530, 0.0330);
                hackles(self, 7.9, 12, 0.24, (0.15, 0.024), straw);
                hackles(self, 6.7, 13, 0.20, (0.17, 0.030), straw * 0.62);
                for n in 0..46 {
                    let (k, turn) = (1.5 + 5.0 * lot(n, 175), lot(n, 176));
                    let ink = dye(0.0480, 0.0350, 0.0220);
                    self.stroke(on(k, turn - 0.02).0, on(k, turn + 0.02).0, 0.0085, ink);
                }
            }
            Bird::Condor => {
                let white = dye(0.1240, 0.1240, 0.1220);
                hackles(self, 7.0, 15, 0.85, (0.105, 0.034), white);
                hackles(self, 6.6, 15, 0.62, (0.120, 0.036), white);
                // The comb of the male, and folds down his neck.
                let top = |k: f32, up: f32| on(k, 0.5).0 + Vec3::Y * up * h;
                let flesh = dye(0.0340, 0.0210, 0.0230);
                let comb = [
                    (top(10.4, -0.05), 0.05 * h, 0.10 * h),
                    (top(11.2, 0.16), 0.13 * h, 0.30 * h),
                    (top(12.2, 0.22), 0.14 * h, 0.36 * h),
                    (top(13.0, 0.18), 0.10 * h, 0.26 * h),
                    (top(13.0, 0.10) + Vec3::X * 0.30 * h, 0.05 * h, 0.10 * h),
                ]
                .map(|(p, w, t)| (p, Vec3::Z, Vec3::Y, w, t));
                self.slab(&comb, Hide::Cracks, (flesh, flesh * 1.2));
                for n in 0..18 {
                    let (k, turn) = (7.2 + 4.8 * lot(n, 177), lot(n, 178));
                    let (p, out) = on(k, turn);
                    if (turn - 0.5).abs() > 0.12 && (11.0..12.0).contains(&k) {
                        continue;
                    }
                    let ink = [dye(0.0600, 0.0320, 0.0300), dye(0.0280, 0.0190, 0.0210)][n % 2];
                    self.wart(p, out, 0.10 * h, 0.07 * h, ink);
                }
                for n in 0..5 {
                    let k = 7.3 + 0.4 * n as f32;
                    let ink = dye(0.0200, 0.0130, 0.0140);
                    self.belt(spine, (k, k + 0.15), (0.15, 0.85), 0.0055, ink);
                }
            }
        }
    }

    /// The skin of a bird: painted with its wings spread, at the size it is
    /// written here, and worn at all times.
    pub fn fowl_skin(of: Bird, crunched: bool, _: Pull) -> Skin {
        let still = Perch::Flies(Wings::STILL);
        Self::fowl_drawn(of, crunched, still).painted(Paint {
            side: 320,
            clean: 0.8,
            face: 1.0,
            mixes: true,
            plates: 0.034,
            marks: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It stands on the ground, reaches as far as was measured, has the same
    /// faces standing and flying, and few of them.
    #[test]
    fn each_is_as_it_was_measured() {
        for of in Bird::ALL {
            let stands = Beast::fowl(of, true, Pull::EARTH, Perch::Stands);
            let flies = Beast::fowl(of, true, Pull::EARTH, Perch::Flies(Wings::STILL));
            assert_eq!(stands.triangles, flies.triangles);
            // On its eggs it is the same bird, and lower.
            let sits = Beast::fowl(of, true, Pull::EARTH, Perch::Sits);
            assert_eq!(sits.triangles, flies.triangles);
            assert!(sits.middle().y < 0.85 * stands.middle().y, "{of:?}");
            let wide = 2.0 * flies.corners.iter().map(|c| c.at.z).fold(0.0, f32::max);
            let low = stands
                .corners
                .iter()
                .map(|c| c.at.y)
                .fold(f32::MAX, f32::min);
            let high = stands
                .corners
                .iter()
                .map(|c| c.at.y)
                .fold(f32::MIN, f32::max);
            println!(
                "{of:?}: {} faces, stands {high:.2} m tall, {wide:.2} m wide of {:.2}",
                flies.triangles.len() / 3,
                of.measured()[1]
            );
            assert!(
                (f64::from(wide) / of.measured()[1] - 1.0).abs() < 0.10,
                "{of:?}"
            );
            assert!(low.abs() < 0.01 && flies.triangles.len() / 3 < 2800);
            assert!(
                flies
                    .corners
                    .iter()
                    .chain(&stands.corners)
                    .all(|c| c.at.is_finite())
            );
        }
    }
}
