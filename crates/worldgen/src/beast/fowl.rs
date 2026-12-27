//! The smaller birds. One plan for all: what differs is a row of proportions
//! and colours. How large it is, how far its wings reach and how broad they
//! are is not said here: that comes from what was measured on the living bird
//! (`lives/table.rs`), so that what is drawn is what flies.
//!
//! Its wings are moved by the same joints as the roc's (`roc/motion.rs`) and
//! by the same flight (`flier.rs`, `wings.rs`); it stands on its legs alone.

use super::roc::motion::{ARM, Held, along};
use super::wings::Wings;
use super::{Beast, DARK, Hide, Paint, Part, Rib, Skin, lot, smooth};
use crate::gravity::Pull;
use crate::lives::table::Bird;
use glam::{FloatExt, Vec3};

/// What it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Perch {
    Stands,
    Flies(Wings),
}

struct Shape {
    /// How steeply it holds its trunk when it stands.
    pitch: f32,
    /// Its neck and its legs, in lengths of its trunk; how much the neck is
    /// drawn into a bow.
    neck: f32,
    bow: f32,
    legs: f32,
    /// How large its head is.
    head: f32,
    /// Its beak: how long, how deep, how far hooked, how flat and broad.
    beak: [f32; 4],
    /// Its tail: how long, and how broad when it is spread.
    tail: [f32; 2],
    /// Whether the ends of its wings are fingers (1) or a point (0).
    fingers: f32,
    /// Whether it looks as those do that hunt.
    hunts: bool,
    web: bool,
    back: Vec3,
    belly: Vec3,
    face: Vec3,
    /// Its wings, and their ends.
    wing: Vec3,
    tips: Vec3,
    horn: Vec3,
    shins: Vec3,
    iris: Vec3,
}

const fn ink(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b)
}

const BLACK: Vec3 = ink(0.0032, 0.0042, 0.0066);
const BONE: Vec3 = ink(0.16, 0.13, 0.08);
const YOLK: Vec3 = ink(0.22, 0.12, 0.02);

fn shape(of: Bird) -> Shape {
    let plain = Shape {
        pitch: 0.65,
        neck: 0.16,
        bow: 0.0,
        legs: 0.42,
        head: 0.20,
        beak: [0.20, 0.050, 0.0, 0.0],
        tail: [0.55, 0.7],
        fingers: 0.3,
        hunts: false,
        web: false,
        back: BLACK,
        belly: BLACK,
        face: BLACK,
        wing: BLACK,
        tips: BLACK,
        horn: DARK,
        shins: DARK * 1.4,
        iris: ink(0.05, 0.03, 0.02),
    };
    match of {
        Bird::Starling => Shape {
            beak: [0.24, 0.040, 0.0, 0.0],
            tail: [0.42, 0.5],
            fingers: 0.0,
            back: ink(0.008, 0.012, 0.012),
            belly: ink(0.012, 0.010, 0.020),
            horn: BONE,
            shins: ink(0.10, 0.045, 0.030),
            ..plain
        },
        Bird::Jackdaw => Shape {
            face: ink(0.10, 0.10, 0.11),
            beak: [0.17, 0.060, 0.1, 0.0],
            iris: ink(0.34, 0.36, 0.36),
            ..plain
        },
        Bird::Kestrel => Shape {
            neck: 0.04,
            pitch: 0.95,
            head: 0.23,
            beak: [0.12, 0.062, 1.0, 0.0],
            tail: [0.80, 0.8],
            fingers: 0.0,
            hunts: true,
            back: ink(0.13, 0.055, 0.025),
            belly: ink(0.26, 0.19, 0.11),
            face: ink(0.10, 0.10, 0.11),
            wing: ink(0.12, 0.050, 0.022),
            tips: ink(0.014, 0.012, 0.012),
            shins: YOLK,
            ..plain
        },
        Bird::Goshawk => Shape {
            neck: 0.04,
            pitch: 0.95,
            head: 0.20,
            beak: [0.13, 0.070, 1.0, 0.0],
            tail: [0.85, 0.8],
            fingers: 0.7,
            hunts: true,
            back: ink(0.034, 0.040, 0.048),
            belly: ink(0.26, 0.25, 0.23),
            face: ink(0.024, 0.026, 0.030),
            wing: ink(0.036, 0.040, 0.046),
            tips: ink(0.018, 0.018, 0.020),
            shins: YOLK,
            iris: ink(0.30, 0.09, 0.01),
            ..plain
        },
        Bird::Owl => Shape {
            pitch: 1.12,
            neck: 0.0,
            head: 0.36,
            legs: 0.26,
            beak: [0.09, 0.060, 1.0, 0.0],
            tail: [0.42, 0.7],
            fingers: 0.5,
            back: ink(0.060, 0.038, 0.022),
            belly: ink(0.16, 0.11, 0.070),
            face: ink(0.115, 0.082, 0.055),
            wing: ink(0.056, 0.036, 0.022),
            tips: ink(0.040, 0.026, 0.017),
            horn: BONE,
            shins: ink(0.12, 0.09, 0.06),
            iris: ink(0.006, 0.005, 0.005),
            ..plain
        },
        Bird::Gull => Shape {
            pitch: 0.30,
            head: 0.18,
            beak: [0.24, 0.062, 0.5, 0.0],
            tail: [0.40, 0.8],
            fingers: 0.0,
            web: true,
            back: ink(0.14, 0.15, 0.16),
            belly: ink(0.62, 0.62, 0.60),
            face: ink(0.60, 0.60, 0.58),
            wing: ink(0.15, 0.16, 0.17),
            tips: BLACK,
            horn: YOLK,
            shins: ink(0.22, 0.12, 0.10),
            iris: ink(0.36, 0.32, 0.12),
            ..plain
        },
        Bird::Mallard => Shape {
            pitch: 0.18,
            neck: 0.30,
            bow: 0.25,
            head: 0.19,
            legs: 0.24,
            beak: [0.27, 0.050, 0.0, 1.0],
            tail: [0.30, 0.6],
            fingers: 0.0,
            web: true,
            back: ink(0.075, 0.062, 0.050),
            belly: ink(0.17, 0.155, 0.135),
            face: ink(0.008, 0.034, 0.018),
            wing: ink(0.066, 0.056, 0.048),
            tips: ink(0.030, 0.027, 0.026),
            horn: ink(0.17, 0.15, 0.03),
            shins: ink(0.26, 0.09, 0.02),
            ..plain
        },
        Bird::Heron => Shape {
            pitch: 0.75,
            neck: 1.15,
            bow: 1.0,
            head: 0.14,
            legs: 1.25,
            beak: [0.52, 0.048, 0.0, 0.0],
            tail: [0.32, 0.6],
            fingers: 0.6,
            back: ink(0.075, 0.085, 0.095),
            belly: ink(0.20, 0.20, 0.20),
            face: ink(0.34, 0.33, 0.32),
            wing: ink(0.080, 0.090, 0.100),
            tips: ink(0.012, 0.013, 0.016),
            horn: YOLK,
            shins: ink(0.07, 0.055, 0.035),
            iris: YOLK,
            ..plain
        },
        Bird::Goose => Shape {
            pitch: 0.20,
            neck: 0.62,
            bow: 0.15,
            head: 0.15,
            legs: 0.40,
            beak: [0.20, 0.080, 0.1, 0.4],
            tail: [0.28, 0.7],
            fingers: 0.2,
            web: true,
            back: ink(0.066, 0.056, 0.046),
            belly: ink(0.20, 0.18, 0.155),
            face: ink(0.085, 0.070, 0.056),
            wing: ink(0.072, 0.066, 0.060),
            tips: ink(0.022, 0.020, 0.019),
            horn: ink(0.26, 0.10, 0.03),
            shins: ink(0.22, 0.10, 0.07),
            ..plain
        },
        Bird::Eagle => Shape {
            neck: 0.04,
            pitch: 0.95,
            head: 0.20,
            beak: [0.24, 0.115, 1.0, 0.0],
            tail: [0.38, 1.0],
            fingers: 1.0,
            hunts: true,
            back: ink(0.050, 0.035, 0.022),
            belly: ink(0.046, 0.032, 0.021),
            face: ink(0.15, 0.12, 0.080),
            wing: ink(0.046, 0.032, 0.021),
            tips: ink(0.013, 0.010, 0.008),
            horn: YOLK,
            shins: YOLK,
            iris: ink(0.30, 0.24, 0.08),
            ..plain
        },
        Bird::Condor => Shape {
            pitch: 0.70,
            neck: 0.26,
            bow: 0.3,
            head: 0.15,
            beak: [0.17, 0.075, 1.0, 0.0],
            tail: [0.48, 0.8],
            fingers: 1.0,
            face: ink(0.12, 0.055, 0.045),
            horn: BONE,
            shins: ink(0.07, 0.060, 0.055),
            iris: ink(0.10, 0.03, 0.02),
            ..plain
        },
    }
}

impl Beast {
    /// A bird, its beak towards x, grown for that pull.
    pub fn fowl(of: Bird, crunched: bool, pull: Pull, perch: Perch) -> Self {
        let shape = shape(of);
        let [mass, span, area] = of.measured().map(|v| v as f32);
        // A trunk of that weight, half again as long as an egg is.
        let long = 0.36 * mass.powf(0.34);
        let round = (mass / (720.0 * std::f32::consts::PI * long * 0.62)).sqrt() / long;
        let up = matches!(perch, Perch::Flies(_));
        let pitch = match perch {
            Perch::Stands => shape.pitch,
            Perch::Flies(w) => 0.04 + w.noses,
        };
        let (s, c) = pitch.sin_cos();
        let hip = Vec3::new(0.0, shape.legs * 0.92 + 0.10, 0.0);
        let set = |x: f32, y: f32| hip + Vec3::new(x * c - y * s, x * s + y * c, 0.0);
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        // ---- Trunk, neck and head on one line.
        let mut line: Vec<(Vec3, f32, f32)> = [
            (-0.44, 0.02, 0.10, 0.6),
            (-0.32, 0.01, 0.55, 0.9),
            (-0.12, 0.0, 0.94, 1.0),
            (0.12, 0.0, 1.06, 1.08),
            (0.32, 0.02, 0.86, 1.0),
            (0.46, 0.06, 0.60, 0.95),
        ]
        .map(|(x, y, r, deep)| (set(x, y), r * round, deep))
        .to_vec();
        let base = line[5].0;
        // Feathers make a short neck as thick as the head; a long one is bare
        // of them.
        let slim = smooth(0.18, 0.55, shape.neck);
        let head = shape.head * (0.66 - 0.14 * slim);
        let neck = shape.neck + 0.02 + 0.06 * slim;
        // The head is held over the feet; in the air it is stretched out, or,
        // as herons do, drawn back between the shoulders.
        let folds = shape.bow > 0.8;
        let nape = base
            + match perch {
                Perch::Stands => Vec3::new(
                    0.10 + 0.30 * neck * c - 0.06 * s,
                    (0.70 + 0.24 * slim) * neck,
                    0.0,
                ),
                Perch::Flies(_) if folds => Vec3::new(0.20, 0.10, 0.0),
                Perch::Flies(_) => Vec3::new(neck, 0.16 * neck, 0.0),
            };
        let bend = if up && !folds { 0.0 } else { shape.bow };
        for t in [0.36f32, 0.70] {
            let bow = Vec3::new((t * std::f32::consts::TAU).sin(), 0.0, 0.0) * 0.20 * bend;
            let bow = if up && folds {
                Vec3::Y * -0.16 * (t * 3.1).sin()
            } else {
                bow
            };
            let thick = (0.62 * round).lerp(0.90 * head, t);
            let thin = (0.55 * round).min(0.9 * head) * (1.0 - 0.28 * t);
            line.push((base.lerp(nape, t) + bow, thick.lerp(thin, slim), 1.0));
        }
        for (x, y, r) in [
            (0.0, 0.0, 0.94 - 0.10 * slim),
            (0.45, 0.10, 1.0),
            (0.95, 0.08, 0.86),
            (1.35, -0.02, 0.52),
            (1.50, -0.06, 0.12),
        ] {
            line.push((nape + Vec3::new(x, y, 0.0) * head, r * head, 1.0));
        }
        let spine: Vec<Rib> = line
            .iter()
            .map(|(p, r, deep)| (p.x, p.y, 0.0, *r, r * deep, r * deep, 0.0))
            .collect();
        let sides = if crunched { (7, 4) } else { (12, 6) };
        let coat = |k: usize, s: f32| {
            let below = smooth(0.30, -0.20, s);
            let body = shape.back.lerp(shape.belly, below);
            let tint = body.lerp(shape.face, smooth(6.0, 7.6, k as f32));
            (Hide::Feathers, tint, 0.0)
        };
        b.mantle(&spine, (0.20, 0.80), sides.0, coat);
        b.mantle(&spine, (-0.20, 0.20), sides.1, coat);
        b.trunk(&spine);
        // ---- Beak and eyes.
        let front = nape + Vec3::new(1.28, -0.02, 0.0) * head;
        let [far, deep, hook, flat] = shape.beak;
        let beak = [
            (front, deep),
            (
                front + Vec3::new(0.45 * far, -0.02 * far, 0.0),
                deep * (0.80 + 0.15 * hook),
            ),
            (
                front + Vec3::new(0.85 * far, (-0.05 - 0.22 * hook) * far, 0.0),
                deep * (0.42 + 0.1 * hook + 0.2 * flat),
            ),
            (
                front + Vec3::new((1.0 - 0.10 * hook) * far, (-0.08 - 0.62 * hook) * far, 0.0),
                0.0,
            ),
        ];
        b.tube(&beak, 6, Hide::Horn, (shape.horn, shape.horn * 0.75));
        b.bone(Part::Trunk, &beak[..3]);
        let lower = [
            (front - Vec3::Y * deep * 0.55, deep * 0.6),
            (
                front + Vec3::new(0.62 * far, -0.6 * deep - 0.03 * far, 0.0),
                deep * 0.3,
            ),
            (
                front + Vec3::new(0.80 * far, -0.6 * deep - 0.05 * far, 0.0),
                0.0,
            ),
        ];
        b.tube(&lower, 5, Hide::Horn, (shape.horn * 0.7, shape.horn * 0.6));
        for side in [-1.0f32, 1.0] {
            let at = nape + Vec3::new(0.86, 0.22, 0.0) * head;
            let out = if of == Bird::Owl {
                Vec3::new(0.86, 0.02, 0.50 * side)
            } else {
                Vec3::new(0.34, 0.16, 0.93 * side)
            }
            .normalize();
            let eye = at + out * head * 0.86 - Vec3::X * 0.10 * head;
            if shape.hunts {
                b.hunting_eye(
                    (eye, out),
                    0.30 * head,
                    shape.iris,
                    (shape.face * 0.5, DARK),
                );
            } else {
                let owl = of == Bird::Owl;
                let large = if owl { 0.27 } else { 0.21 };
                let eye = if owl { eye - out * 0.16 * head } else { eye };
                b.bead((eye, out), large * head, shape.iris, shape.face * 0.4);
            }
        }
        // ---- Tail.
        let root = set(-0.40, 0.02);
        let back = set(-1.40, -0.02) - root;
        let [length, broad] = shape.tail;
        let fan = broad * if up { 0.20 } else { 0.05 };
        let many = if crunched { 5 } else { 7 };
        for n in 0..many {
            let f = n as f32 - 0.5 * (many - 1) as f32;
            b.feather(
                root + Vec3::new(0.0, -0.004 * f.abs(), 0.018 * f),
                (back.normalize() + Vec3::Z * fan * f).normalize(),
                set(0.0, 1.0) - set(0.0, 0.0) + Vec3::Z * 0.1 * f,
                (length * (1.0 - 0.03 * f.abs()), 0.045 + 0.10 * fan),
                (shape.back, shape.back.lerp(shape.tips, 0.7)),
            );
        }
        // ---- Wings and legs.
        for side in 0..2 {
            b.fowl_wing(
                &shape,
                &perch,
                side,
                (span / long, area / (span * long)),
                set(0.30, 0.45 * round),
                round,
            );
            b.fowl_leg(
                &shape,
                up,
                side,
                set(-0.04, -0.55 * round),
                (hip, back.normalize()),
            );
        }
        let b = b.weathered(0.0).sized(long);
        let b = if up { b } else { b.grounded() };
        b.under(pull)
    }

    /// A wing, laid out along the joints that the roc's has, but as long and
    /// as broad as was measured; shut, it lies along the flank.
    fn fowl_wing(
        &mut self,
        shape: &Shape,
        perch: &Perch,
        side: usize,
        (span, chord): (f32, f32),
        shoulder: Vec3,
        round: f32,
    ) {
        let s = if side == 0 { -1.0f32 } else { 1.0 };
        let still = Held::at(super::Moment::Flies(Wings::STILL), 1);
        let whole = still.arm[4].z + 0.55;
        let mut held = match perch {
            Perch::Flies(w) => Held::at(super::Moment::Flies(*w), side),
            Perch::Stands => still,
        };
        // So many of its own lengths to one of the roc's.
        let k = (0.5 * span) / whole;
        let broad = chord / (0.60 * k);
        let shut = *perch == Perch::Stands;
        if shut {
            held.open = 0.0;
            held.bend = 0.0;
        }
        let from = held.arm[0];
        let root = Vec3::new(shoulder.x, shoulder.y, 0.62 * round * s);
        let put = |p: Vec3| {
            let q = (p - from) * k;
            root + Vec3::new(q.x, q.y, q.z * s)
        };
        let dir = |v: Vec3| Vec3::new(v.x, v.y, v.z * s);
        let end: f32 = ARM.iter().sum();
        let knuckles = end - ARM[3];
        let open = held.open;
        let cover = |far: f32| {
            let spread = broad * (0.40 - 0.24 * smooth(knuckles * 0.7, end, far));
            0.20 * broad.min(1.4) + (spread - 0.20 * broad.min(1.4)) * open
        };
        // Shut, it is laid over the flank: how far back, how far down, how far
        // off the skin; its end lies along the rump and over the tail.
        let (sin, cos) = shape.pitch.sin_cos();
        let flank = |back: f32, down: f32, off: f32| {
            let x = 0.36 - back;
            let y = round * (0.62 - down);
            let full = 1.0 - 0.75 * smooth(0.30, 0.95, back);
            let over = (y / round / full.max(0.3)).clamp(-0.95, 0.95);
            let z = 1.05 * round * full * (1.0 - over * over).sqrt() + off;
            let y = y + 0.30 * round * smooth(0.45, 1.1, back);
            shoulder
                - Vec3::new(
                    0.30 * cos - 0.45 * round * sin,
                    0.30 * sin + 0.45 * round * cos,
                    0.0,
                )
                + Vec3::new(x * cos - y * sin, x * sin + y * cos, z * s)
        };
        let aft = flank(1.0, 0.5, 0.0) - flank(0.7, 0.5, 0.0);
        let out = Vec3::new(0.0, 0.25, s);
        let grid = if self.crunched { (2, 7) } else { (4, 14) };
        for (above, inkling) in [
            (1.0f32, shape.wing),
            (-0.6, shape.wing.lerp(shape.belly, 0.6)),
        ] {
            self.sheet(grid, Hide::Feathers, |u, v| {
                let far = v * end;
                let (at, _, trail, up) = along(&held, far);
                let thin = 1.0 - 0.95 * smooth(knuckles, end, far);
                let behind = (-0.05 + (0.05 + cover(far)) * u) * thin;
                let high = (0.020 + 0.045 * (3.1 * u.powf(0.7)).sin()) * thin * above;
                let there = if shut {
                    // Rounded in front, narrowing to the back.
                    let wide = (1.30 * (3.1 * (0.10 + 0.72 * v)).sin()).max(0.10);
                    flank(
                        0.90 * v - 0.02,
                        0.10 + wide * u * 0.95 + 0.38 * v * v,
                        0.022 + 0.012 * above,
                    )
                } else {
                    put(at + trail * behind + up * high)
                };
                (
                    there,
                    inkling.lerp(shape.tips, 0.8 * smooth(knuckles * 0.9, end, far)),
                )
            });
        }
        let at = |n: usize| put(held.arm[n]);
        let bones = [
            (at(0), 0.055),
            (at(1), 0.045),
            (at(2), 0.034),
            (at(3), 0.022),
        ]
        .map(|(p, r)| (p, r * k.min(1.0)));
        self.bone(Part::Limb(4 + side as u8), &bones);
        let (many, ends) = if self.crunched { (7, 6) } else { (10, 9) };
        for n in 0..many {
            let own = lot(n + 20 * side, 131);
            let far = 0.10 + (knuckles - 0.12) * n as f32 / (many - 1) as f32;
            let (p, bone, trail, up) = along(&held, far);
            let lean = 0.25 * (1.0 - open);
            let way = trail * (1.0 - lean) + bone * lean * if open < 0.5 { 0.0 } else { 1.0 };
            let t = n as f32 / (many - 1) as f32;
            let (root, way, up) = if shut {
                (
                    flank(0.16 + 0.42 * t, 1.12 - 0.50 * t, 0.026 + 0.004 * t),
                    aft,
                    out,
                )
            } else {
                (
                    put(p + trail * cover(far) * 0.55 + up * 0.012),
                    dir(way),
                    dir(up),
                )
            };
            self.bent_feather(
                held.bend * 0.35,
                root,
                way.normalize(),
                up.normalize(),
                (
                    0.46 * broad * k * (0.9 + 0.2 * own) * (0.70 + 0.30 * open),
                    0.17 * k * broad.min(1.3) * (0.62 + 0.38 * open),
                ),
                (shape.wing, shape.wing.lerp(shape.tips, 0.35 + 0.3 * own)),
            );
        }
        for n in 0..ends {
            let f = n as f32 / (ends - 1) as f32;
            let far = knuckles + ARM[3] * (0.01 + 0.99 * f);
            let (p, bone, trail, up) = along(&held, far);
            let turn = (0.20 + 1.20 * f) * open + 1.45 * (1.0 - open);
            // A point: the last are the longest; fingers: all nearly alike.
            let long =
                0.58 + (0.20 * f) * (1.0 - shape.fingers) + 0.16 * shape.fingers * (3.1 * f).sin();
            let way = trail * turn.cos() + bone * turn.sin() + up * 0.10 * f * open * shape.fingers;
            let (root, way, up) = if shut {
                (
                    flank(0.42 + 0.05 * f, 0.92 - 0.12 * f, 0.032 + 0.003 * f),
                    aft,
                    out,
                )
            } else {
                (put(p + up * 0.010), dir(way), dir(up))
            };
            self.bent_feather(
                held.bend * (0.4 + 0.6 * f),
                root,
                way.normalize(),
                up.normalize(),
                (
                    long * k * (0.8 + 0.2 * broad.min(1.3)),
                    (0.115 - 0.055 * shape.fingers) * k * broad.min(1.3) * (0.55 + 0.45 * open),
                ),
                (shape.wing.lerp(shape.tips, 0.5), shape.tips),
            );
        }
    }

    fn fowl_leg(
        &mut self,
        shape: &Shape,
        up: bool,
        side: usize,
        root: Vec3,
        (hip, back): (Vec3, Vec3),
    ) {
        let s = if side == 0 { -1.0f32 } else { 1.0 };
        let long = shape.legs;
        let from = root + Vec3::Z * 0.10 * s;
        let trails = long > 0.6;
        let (knee, heel, foot) = if up {
            // Drawn up into the feathers, or, if they are long, out behind.
            let out = if trails { 1.0 } else { 0.45 };
            let a = from + back * 0.22 * out - Vec3::Y * 0.04;
            let b = a + back * 0.55 * long * out;
            (a, b, b + back * 0.50 * long * out)
        } else {
            let foot = Vec3::new(hip.x + 0.10, 0.02, 0.12 * s);
            let heel = foot + Vec3::new(-0.10, 0.52 * long, 0.0);
            (
                from.lerp(heel, 0.45) + Vec3::X * 0.12 * long.min(0.7),
                heel,
                foot,
            )
        };
        let limb = Part::Limb(side as u8);
        let thigh = [(from, 0.10), (knee, 0.070), (knee.lerp(heel, 0.6), 0.024)];
        self.tube(&thigh, 5, Hide::Feathers, (shape.belly, shape.belly * 0.8));
        self.bone(limb, &thigh);
        let shin = [(knee.lerp(heel, 0.5), 0.020), (heel, 0.022), (foot, 0.018)];
        self.tube(&shin, 4, Hide::Cracks, (shape.shins, shape.shins * 0.8));
        self.bone(limb, &shin);
        let grip = if shape.hunts { 1.35 } else { 1.0 };
        let mut toes = Vec::new();
        for (turn, far) in [(-0.55f32, 0.15), (0.0, 0.18), (0.55, 0.15), (3.1, 0.10)] {
            let flat = Vec3::new(turn.cos(), 0.0, turn.sin() * s);
            let way = if up {
                (back - Vec3::Y * 0.5 + flat * 0.25).normalize()
            } else {
                flat
            };
            let tip = foot + way * far * grip;
            self.tube(
                &[(foot, 0.016), (tip, 0.010)],
                4,
                Hide::Cracks,
                (shape.shins, shape.shins * 0.7),
            );
            if !up {
                self.bone(limb, &[(foot, 0.016), (tip, 0.010)]);
            }
            let sharp = if shape.hunts { 0.075 } else { 0.035 };
            self.claw(tip, way, -Vec3::Y * 0.5, 0.009 * grip, sharp);
            toes.push(tip);
        }
        if shape.web {
            for pair in [[0usize, 1], [1, 2]] {
                let [a, c] = pair.map(|n| toes[n]);
                self.sheet((1, 1), Hide::Cracks, |u, v| {
                    (foot.lerp(a.lerp(c, u), 0.12 + 0.80 * v), shape.shins * 0.8)
                });
            }
        }
    }

    /// The skin of a bird: painted with its wings spread, worn at all times.
    pub fn fowl_skin(of: Bird, crunched: bool, pull: Pull) -> Skin {
        let long = 0.36 * (of.measured()[0] as f32).powf(0.34);
        Self::fowl(of, crunched, pull, Perch::Flies(Wings::STILL)).painted(Paint {
            side: 160,
            plates: 0.050 * long,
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
            assert!(low.abs() < 0.01 && flies.triangles.len() / 3 < 1500);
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
