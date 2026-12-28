//! What one sees of oneself: two forearms, two hands, and what they hold.
//! Where they are is not posed here but comes from the fight (`lives/fight.rs`):
//! the hand that is seen is the hand that strikes.
//!
//! Told from between the shoulders: x on, y up, z to the right. The hand is
//! built round what it grips: `a` is the way the handle runs, `n` the way the
//! forearm points across it, `b` the back of the hand.

use super::parts::Dab;
use super::roc::motion::bends;
use super::{Beast, DARK, Hide, Paint, Skin, lot, smooth};
use crate::lives::arms::Arm;
use crate::lives::fight::{Fighter, Phase, Way};
use crate::lives::table::Creature;
use glam::{FloatExt, Vec3};

/// Where the eyes are, from between the shoulders, for a grown human.
pub const EYES: Vec3 = Vec3::new(0.07, 0.20, 0.0);

const WOOD: Vec3 = Vec3::new(0.070, 0.044, 0.024);
const PALE_WOOD: Vec3 = Vec3::new(0.125, 0.085, 0.048);
const FLINT: Vec3 = Vec3::new(0.052, 0.055, 0.060);
const STONE: Vec3 = Vec3::new(0.075, 0.074, 0.068);
const SINEW: Vec3 = Vec3::new(0.140, 0.100, 0.058);
const LEATHER: Vec3 = Vec3::new(0.046, 0.027, 0.016);

/// The skin of an arm.
struct Flesh {
    back: Vec3,
    palm: Vec3,
    nail: Vec3,
    hide: Hide,
    /// Whether it has claws, and is that much larger.
    claws: bool,
    size: f32,
}

impl Flesh {
    fn of(f: &Fighter) -> Self {
        let size = f.size() as f32;
        if f.creature == Creature::Human {
            Self {
                back: Vec3::new(0.105, 0.056, 0.035),
                palm: Vec3::new(0.128, 0.068, 0.045),
                nail: Vec3::new(0.115, 0.075, 0.048),
                hide: Hide::Palm,
                claws: false,
                size,
            }
        } else {
            Self {
                back: Vec3::new(0.046, 0.054, 0.034),
                palm: Vec3::new(0.115, 0.105, 0.070),
                nail: DARK,
                hide: Hide::Beads,
                claws: true,
                size,
            }
        }
    }
}

/// How a hand lies on what it holds.
#[derive(Clone, Copy)]
struct Grip {
    at: Vec3,
    a: Vec3,
    n: Vec3,
    b: Vec3,
    /// How thick the handle is.
    r: f32,
}

impl Grip {
    /// `side` is 1 for the right hand and -1 for the left.
    fn new(at: Vec3, along: Vec3, forearm: Vec3, r: f32, side: f32) -> Self {
        let a = along.normalize_or(Vec3::Y);
        let across = forearm - a * forearm.dot(a);
        // Where the arm runs along with the handle, the fist stands on it.
        let n = (across + Vec3::new(0.10, -0.22, 0.0).reject_from(a) * (1.0 - across.length()))
            .normalize_or(a.any_orthonormal_vector());
        Self {
            at,
            a,
            n,
            b: n.cross(a) * side,
            r,
        }
    }
}

/// The hollow of a hand that is shut round nothing.
const EMPTY: f32 = 0.004;

/// Which way the hollow of an empty fist runs: thumbs up and inwards, so
/// that the knuckles lie before the eyes.
fn fist_lies(ahead: Vec3, side: f32) -> Vec3 {
    let up = Vec3::Y.reject_from(ahead).normalize_or(Vec3::Y);
    (up * 0.55 + Vec3::NEG_Z * side)
        .reject_from(ahead)
        .normalize_or(up)
}

impl Beast {
    /// A hand shut round a handle, and the arm it is on, to the shoulder.
    fn fist(&mut self, flesh: &Flesh, g: &Grip, shoulder: Vec3, side: f32) {
        let z = flesh.size;
        let (a, n, b) = (g.a, g.n, g.b);
        let round = |turn: f32, out: f32, along: f32| {
            let (s, c) = turn.to_radians().sin_cos();
            g.at + (b * c + n * s) * (g.r + out) + a * along
        };
        let wrist = g.at - n * (0.074 * z) + b * (0.010 * z) - a * (0.012 * z);
        // ---- The palm: from the wrist to the knuckles, over the handle.
        self.slab(
            &[
                (wrist, a, b, 0.027 * z, 0.020 * z),
                (
                    g.at - n * 0.045 * z + b * (0.5 * g.r + 0.010 * z),
                    a,
                    b,
                    0.036 * z,
                    0.019 * z,
                ),
                (
                    g.at - n * 0.010 * z + b * (g.r + 0.012 * z),
                    a,
                    b,
                    0.043 * z,
                    0.015 * z,
                ),
                (
                    g.at + n * 0.022 * z + b * (g.r + 0.010 * z),
                    a,
                    b,
                    0.041 * z,
                    0.012 * z,
                ),
            ],
            flesh.hide,
            (flesh.back * 0.95, flesh.back),
        );
        // ---- The fingers, over the front of the handle and back to the palm.
        let fingers = if flesh.claws { 3 } else { 4 };
        for k in 0..fingers {
            let f = k as f32 / (fingers - 1) as f32;
            let along = (0.034 - 0.068 * f) * z;
            // The middle ones are the longest, the last is thin.
            let long = [0.94, 1.0, 0.96, 0.82][k.min(3)];
            let r = [0.0098, 0.0100, 0.0094, 0.0082][k.min(3)]
                * z
                * if flesh.claws { 1.35 } else { 1.0 };
            let joints = [
                (round(48.0, 0.012 * z, along), r * 1.10),
                (round(92.0 * long, 0.011 * z, along * 0.99), r * 1.18),
                (round(140.0 * long, 0.009 * z, along * 0.97), r),
                (round(186.0 * long, 0.008 * z, along * 0.95), r * 1.02),
                (round(224.0 * long, 0.006 * z, along * 0.94), r * 0.80),
                (round(236.0 * long, 0.005 * z, along * 0.94), 0.0),
            ];
            self.tube(&joints, 6, flesh.hide, (flesh.back, flesh.palm));
            // Knuckles, dark in the creases.
            self.wart(
                joints[1].0 + n * r * 0.55,
                n,
                r * 0.7,
                r * 0.35,
                flesh.back * 0.82,
            );
            self.dabs.push(Dab {
                at: joints[2].0 + n * r * 0.6,
                half: r * 0.9,
                ink: flesh.back * 0.55,
            });
            let (end, before) = (joints[4].0, joints[3].0);
            if flesh.claws {
                self.claw(end, (end - before).normalize(), b, r * 0.75, 0.034 * z);
            } else {
                let out = (end - g.at).reject_from(a).normalize_or(n);
                self.slab(
                    &[
                        (
                            before.lerp(end, 0.55) + out * r * 0.78,
                            a,
                            out,
                            r * 0.62,
                            r * 0.16,
                        ),
                        (end + out * r * 0.62, a, out, r * 0.52, r * 0.14),
                    ],
                    Hide::Bare,
                    (flesh.nail, flesh.nail * 0.8),
                );
            }
        }
        // Flesh fills what the handle does not; in an empty fist all of it.
        let full = if g.r < 1.5 * EMPTY * z {
            (0.015, 0.045)
        } else {
            (0.007, 0.034)
        };
        self.slab(
            &[
                (
                    g.at - a * 0.034 * z,
                    n,
                    b,
                    g.r + full.0 * z,
                    g.r + full.0 * z,
                ),
                (
                    g.at + a * 0.036 * z,
                    n,
                    b,
                    g.r + full.0 * z,
                    g.r + full.0 * z,
                ),
                (
                    g.at + a * full.1 * z,
                    n,
                    b,
                    0.6 * g.r + 0.6 * full.0 * z,
                    0.6 * g.r + 0.6 * full.0 * z,
                ),
            ],
            flesh.hide,
            (flesh.palm, flesh.back * 1.25),
        );
        // ---- The thumb, from the ball of the hand over the first finger.
        let t = 0.0115 * z * if flesh.claws { 1.2 } else { 1.0 };
        let thumb = [
            (
                wrist + a * 0.012 * z + n * 0.012 * z - b * 0.004 * z,
                t * 1.5,
            ),
            (
                g.at - n * (0.6 * g.r + 0.022 * z) - b * (0.4 * g.r + 0.006 * z) + a * 0.030 * z,
                t * 1.45,
            ),
            (round(218.0, 0.012 * z, 0.049 * z), t * 1.08),
            (round(172.0, 0.014 * z, 0.046 * z), t),
            (round(138.0, 0.016 * z, 0.036 * z), t * 0.85),
            (round(128.0, 0.016 * z, 0.033 * z), 0.0),
        ];
        self.tube(&thumb, 6, flesh.hide, (flesh.back * 0.95, flesh.palm));
        if flesh.claws {
            let way = (thumb[4].0 - thumb[3].0).normalize();
            self.claw(thumb[4].0, way, n, t * 0.7, 0.030 * z);
        }
        // ---- The arm. Its elbow hangs down and out.
        let elbow = bends(
            shoulder,
            wrist,
            0.30 * z,
            0.265 * z,
            Vec3::new(-0.25, -0.85, 0.55 * side),
        );
        let fore = (wrist - elbow).normalize_or(n);
        let flat = b
            .reject_from(fore)
            .normalize_or(fore.any_orthonormal_vector());
        let broad = fore.cross(flat);
        let at = |t: f32| elbow.lerp(wrist, t);
        self.slab(
            &[
                (at(-0.04), broad, flat, 0.043 * z, 0.040 * z),
                (at(0.14), broad, flat, 0.049 * z, 0.045 * z),
                (at(0.38), broad, flat, 0.044 * z, 0.040 * z),
                (at(0.68), broad, flat, 0.033 * z, 0.028 * z),
                (at(0.90), broad, flat, 0.028 * z, 0.021 * z),
                (
                    wrist,
                    a.lerp(broad * a.dot(broad).signum(), 0.5)
                        .normalize_or(broad),
                    b,
                    0.0285 * z,
                    0.0212 * z,
                ),
                // On into the palm, so that no gap opens where it bends.
                (
                    wrist.lerp(g.at - n * 0.045 * z + b * (0.5 * g.r + 0.010 * z), 0.75),
                    a,
                    b,
                    0.0345 * z,
                    0.0200 * z,
                ),
            ],
            flesh.hide,
            (flesh.back * 0.92, flesh.back),
        );
        self.slab(
            &[
                (shoulder, broad, flat, 0.056 * z, 0.056 * z),
                (shoulder.lerp(elbow, 0.5), broad, flat, 0.052 * z, 0.050 * z),
                (
                    shoulder.lerp(elbow, 1.02),
                    broad,
                    flat,
                    0.043 * z,
                    0.041 * z,
                ),
            ],
            flesh.hide,
            (flesh.back * 0.85, flesh.back * 0.92),
        );
        // Veins and scars, dirt in the skin; on a lizard, spines on the arm.
        for k in 0..14 {
            let own = lot(k + if side > 0.0 { 30 } else { 0 }, 141);
            let p = at(0.10 + 0.85 * lot(k, 142))
                + (flat * (own - 0.35) + broad * (lot(k, 143) - 0.5)) * 0.07 * z;
            let ink = [flesh.back * 0.55, flesh.back * 0.70, flesh.palm * 0.8][k % 3];
            self.dabs.push(Dab {
                at: p,
                half: (0.006 + 0.012 * own) * z,
                ink,
            });
            if flesh.claws && k < 7 {
                let p = at(0.12 + 0.11 * k as f32) + flat * (0.040 - 0.002 * k as f32) * z;
                self.wart(p, flat, 0.007 * z, 0.010 * z, flesh.back * 0.6);
            }
        }
        if !flesh.claws {
            // A strip of leather round the wrist.
            for k in 0..3 {
                let p = at(0.80 + 0.045 * k as f32);
                let tilt = broad * 0.12 * (k as f32 - 1.0) + fore;
                let up = flat.reject_from(tilt.normalize()).normalize();
                self.slab(
                    &[
                        (p, broad, up, 0.0335 * z, 0.0268 * z),
                        (p + fore * 0.0125 * z, broad, up, 0.0330 * z, 0.0262 * z),
                    ],
                    Hide::Cracks,
                    (LEATHER * 1.2, LEATHER),
                );
            }
        }
    }

    /// Something bound round a shaft.
    fn lashed(&mut self, from: Vec3, way: Vec3, r: f32, turns: usize) {
        let aside = way.any_orthonormal_vector();
        let up = way.cross(aside);
        for k in 0..turns {
            let p = from + way * 0.008 * k as f32 * (r / 0.014).max(1.0);
            let r = r * (1.0 + 0.10 * lot(k, 151));
            self.slab(
                &[(p, aside, up, r, r), (p + way * 0.0064, aside, up, r, r)],
                Hide::Cracks,
                (SINEW * (0.7 + 0.5 * lot(k, 152)), SINEW * 0.8),
            );
        }
    }

    /// A blade knapped out of flint, its flats to both sides of `edge`.
    fn flint(&mut self, root: Vec3, way: Vec3, edge: Vec3, long: f32, wide: f32) {
        let up = way.cross(edge);
        let cut = |t: f32, w: f32, k: usize| {
            // Struck off flake by flake: no edge of it is straight.
            let off = (lot(k, 153) - 0.5) * 0.16 * wide;
            (
                root + way * long * t + edge * off,
                edge,
                up,
                w * wide,
                0.20 * wide * w.min(0.9),
            )
        };
        self.slab(
            &[
                cut(-0.12, 0.55, 0),
                cut(0.05, 0.86, 1),
                cut(0.24, 1.0, 2),
                cut(0.45, 0.90, 3),
                cut(0.66, 0.70, 4),
                cut(0.85, 0.40, 5),
                cut(1.0, 0.03, 6),
            ],
            Hide::Horn,
            (FLINT, FLINT * 1.5),
        );
    }

    /// What is held: `at` the hand, `a` along it to its working end, `edge`
    /// the way it is to cut.
    fn weapon(&mut self, f: &Fighter, at: Vec3, a: Vec3, edge: Vec3, drawn: f32, other: Vec3) {
        let make = f.make();
        let (z, long, behind) = (f.size() as f32, make.long as f32, make.behind as f32);
        let edge = edge.reject_from(a).normalize_or(a.any_orthonormal_vector());
        let p = |t: f32| at + a * t;
        match f.arm {
            Arm::Bare => {}
            Arm::Knife => {
                self.tube(
                    &[
                        (p(-behind), 0.013 * z),
                        (p(-0.4 * behind), 0.0150 * z),
                        (p(0.04 * z), 0.0135 * z),
                        (p(0.055 * z), 0.011 * z),
                    ],
                    7,
                    Hide::Cracks,
                    (WOOD, WOOD * 1.2),
                );
                self.flint(p(0.055 * z), a, edge, long - 0.055 * z, 0.026 * z);
                self.lashed(p(0.034 * z), a, 0.0165 * z, 4);
            }
            Arm::Club => {
                // A root: thin where it is held, and all knots at its end.
                let bow = edge * 0.012 * z;
                self.tube(
                    &[
                        (p(-behind), 0.019 * z),
                        (p(-0.6 * behind), 0.0165 * z),
                        (p(0.08 * long), 0.0165 * z),
                        (p(0.35 * long) + bow, 0.0215 * z),
                        (p(0.60 * long) + bow, 0.031 * z),
                        (p(0.76 * long), 0.047 * z),
                        (p(0.90 * long), 0.050 * z),
                        (p(0.985 * long), 0.034 * z),
                        (p(long), 0.0),
                    ],
                    8,
                    Hide::Cracks,
                    (WOOD, WOOD * 0.75),
                );
                let side = a.cross(edge);
                for k in 0..11 {
                    let (s, c) = (k as f32 * 2.4).sin_cos();
                    let out = edge * c + side * s;
                    let t = 0.62 + 0.34 * lot(k, 154);
                    let r = 0.031.lerp(0.050, smooth(0.6, 0.78, t)) * z;
                    self.wart(
                        p(t * long) + out * r * 0.92,
                        out,
                        0.014 * z,
                        (0.008 + 0.012 * lot(k, 155)) * z,
                        WOOD * [0.55, 1.3, 0.8][k % 3],
                    );
                }
            }
            Arm::Axe => {
                self.tube(
                    &[
                        (p(-behind), 0.018 * z),
                        (p(-0.5 * behind), 0.0155 * z),
                        (p(0.45 * long) - edge * 0.010 * z, 0.0165 * z),
                        (p(0.92 * long), 0.021 * z),
                        (p(1.06 * long), 0.017 * z),
                        (p(1.07 * long), 0.0),
                    ],
                    7,
                    Hide::Cracks,
                    (PALE_WOOD * 0.7, PALE_WOOD * 0.5),
                );
                // The stone lies across, let into the wood; ground to an edge.
                let head = p(0.90 * long);
                let side = a.cross(edge);
                self.slab(
                    &[
                        (head - edge * 0.070 * z, a, side, 0.020 * z, 0.020 * z),
                        (head - edge * 0.045 * z, a, side, 0.030 * z, 0.026 * z),
                        (head + edge * 0.020 * z, a, side, 0.034 * z, 0.026 * z),
                        (head + edge * 0.070 * z, a, side, 0.043 * z, 0.016 * z),
                        (head + edge * 0.098 * z, a, side, 0.047 * z, 0.002 * z),
                    ],
                    Hide::Horn,
                    (STONE * 0.8, STONE * 1.35),
                );
                self.lashed(head - a * 0.052 * z, a, 0.0235 * z, 3);
                self.lashed(head + a * 0.034 * z, a, 0.0220 * z, 3);
                for s in [-1.0f32, 1.0] {
                    // Crossed over the stone.
                    let from = head - a * 0.040 * z + (edge * 0.012 * s + side * 0.027) * z;
                    let to = head + a * 0.040 * z + (edge * -0.012 * s + side * 0.027) * z;
                    self.tube(
                        &[
                            (from, 0.0045 * z),
                            (from.lerp(to, 0.5) + side * 0.004 * z, 0.005 * z),
                            (to, 0.0045 * z),
                        ],
                        4,
                        Hide::Cracks,
                        (SINEW, SINEW * 0.7),
                    );
                }
            }
            Arm::Spear | Arm::Javelin => {
                let first = self.corners.len();
                self.shaft(f, at, a, edge);
                self.leaves(first, at, f.arm == Arm::Javelin && f.loosed());
            }
            Arm::Sling => {
                // Two cords and a stone in a patch of leather, hanging.
                let stone = at + (a * 0.25 + Vec3::NEG_Y).normalize() * 0.44 * z;
                for s in [-1.0f32, 1.0] {
                    let aside = edge * 0.012 * s * z;
                    self.tube(
                        &[
                            (at, 0.0040 * z),
                            (at.lerp(stone, 0.5) + aside, 0.0036 * z),
                            (stone + aside * 1.8, 0.0045 * z),
                        ],
                        4,
                        Hide::Cracks,
                        (SINEW, SINEW * 0.7),
                    );
                }
                let side = a.cross(edge);
                self.slab(
                    &[
                        (
                            stone - side * 0.030 * z,
                            edge,
                            Vec3::Y,
                            0.012 * z,
                            0.006 * z,
                        ),
                        (stone, edge, Vec3::Y, 0.027 * z, 0.020 * z),
                        (
                            stone + side * 0.030 * z,
                            edge,
                            Vec3::Y,
                            0.012 * z,
                            0.006 * z,
                        ),
                    ],
                    Hide::Cracks,
                    (LEATHER, LEATHER * 1.5),
                );
                let first = self.corners.len();
                self.pebble(stone + Vec3::Y * 0.014 * z, side, edge, z);
                self.leaves(first, at, f.loosed());
            }
            Arm::Bow => {
                // `at` is the grip of the stave and `other` where the string
                // is held; drawn, its ends come back.
                let on = (at - other).normalize_or(Vec3::X);
                let half = 0.66 * z;
                let back = |t: f32| on * (-(0.10 + 0.16 * drawn) * t * t + 0.02) * z;
                let stave: Vec<(Vec3, f32)> = [-1.0f32, -0.7, -0.35, 0.0, 0.35, 0.7, 1.0]
                    .map(|t| {
                        (
                            at + a * half * t * (1.0 - 0.10 * drawn) + back(t),
                            (0.0165 - 0.0095 * t.abs()) * z,
                        )
                    })
                    .to_vec();
                self.tube(
                    &stave,
                    6,
                    Hide::Cracks,
                    (PALE_WOOD * 0.55, PALE_WOOD * 0.55),
                );
                self.lashed(at - a * 0.045 * z, a, 0.0185 * z, 3);
                let nock = if drawn > 0.02 {
                    other
                } else {
                    at - on * 0.10 * z
                };
                for end in [stave[0].0, stave[6].0] {
                    self.tube(
                        &[(end, 0.0022 * z), (nock, 0.0022 * z)],
                        4,
                        Hide::Cracks,
                        (SINEW, SINEW),
                    );
                }
                // The arrow, on the string; gone, it is a mere point.
                let first = self.corners.len();
                self.arrow(nock, on, a, z);
                self.leaves(first, nock, f.loosed());
            }
        }
    }

    /// A spear or a javelin, held at `at`.
    fn shaft(&mut self, f: &Fighter, at: Vec3, a: Vec3, edge: Vec3) {
        let make = f.make();
        let (z, long, behind) = (f.size() as f32, make.long as f32, make.behind as f32);
        let p = |t: f32| at + a * t;

        let thin = if f.arm == Arm::Spear { 0.0150 } else { 0.0118 } * z;
        let sag = Vec3::NEG_Y * 0.006 * z;
        self.tube(
            &[
                (p(-behind), 0.0),
                (p(-behind + 0.05 * z), thin * 0.72),
                (p(-0.5 * behind), thin * 0.95),
                (p(0.0), thin),
                (p(0.45 * long) + sag, thin * 0.98),
                (p(long - 0.17 * z), thin * 0.84),
                (p(long - 0.12 * z), thin * 0.75),
            ],
            7,
            Hide::Cracks,
            (PALE_WOOD * 0.6, PALE_WOOD * 0.85),
        );
        if f.arm == Arm::Spear {
            self.flint(p(long - 0.135 * z), a, edge, 0.135 * z, 0.023 * z);
            self.lashed(p(long - 0.175 * z), a, thin * 1.12, 6);
        } else {
            // Its end hardened in the fire.
            self.tube(
                &[
                    (p(long - 0.13 * z), thin * 0.80),
                    (p(long - 0.06 * z), thin * 0.55),
                    (p(long), 0.0),
                ],
                6,
                Hide::Cracks,
                (WOOD * 0.45, DARK * 0.5),
            );
            self.lashed(p(-0.05 * z), a, thin * 1.15, 3);
        }
    }

    fn arrow(&mut self, nock: Vec3, on: Vec3, up: Vec3, z: f32) {
        let tip = nock + on * 0.74 * z;
        self.tube(
            &[(nock, 0.0040 * z), (tip, 0.0036 * z)],
            5,
            Hide::Cracks,
            (PALE_WOOD, PALE_WOOD * 0.8),
        );
        self.flint(tip, on, up, 0.040 * z, 0.0095 * z);
        for k in 0..3 {
            let (s, c) = (k as f32 * 2.09).sin_cos();
            let out = up * c + on.cross(up) * s;
            self.feather(
                nock + on * 0.095 * z + out * 0.006 * z,
                -on,
                on.cross(out),
                (0.080 * z, 0.0075 * z),
                (Vec3::new(0.10, 0.09, 0.08), DARK),
            );
        }
    }

    fn pebble(&mut self, at: Vec3, along: Vec3, wide: Vec3, z: f32) {
        let up = wide.cross(along);
        self.slab(
            &[
                (at - along * 0.018 * z, wide, up, 0.010 * z, 0.010 * z),
                (at, wide, up, 0.018 * z, 0.017 * z),
                (at + along * 0.018 * z, wide, up, 0.009 * z, 0.009 * z),
            ],
            Hide::Horn,
            (STONE, STONE * 0.8),
        );
    }

    /// What was thrown is no longer held: all its corners from the `first` on
    /// shrink into the hand, so that the faces stay the same ones.
    fn leaves(&mut self, first: usize, hand: Vec3, gone: bool) {
        if gone {
            for c in &mut self.corners[first..] {
                c.at = hand;
            }
        }
    }

    /// What this one throws, by itself, as it flies: its point at nought and
    /// ahead along x. None for what stays in the hand.
    pub fn missile(f: &Fighter) -> Option<Self> {
        let mut b = Self::default();
        let z = f.size() as f32;
        match f.arm {
            Arm::Javelin => {
                let long = f.make().long as f32;
                b.shaft(f, Vec3::NEG_X * long, Vec3::X, Vec3::Y);
            }
            Arm::Bow => b.arrow(Vec3::NEG_X * 0.78 * z, Vec3::X, Vec3::Y, z),
            Arm::Sling => b.pebble(Vec3::NEG_X * 0.010 * z, Vec3::X, Vec3::Z, z),
            _ => return None,
        }
        Some(b)
    }

    /// The skin of it.
    pub fn missile_skin(f: &Fighter) -> Option<Skin> {
        let side = 128;
        Self::missile(f).map(|b| {
            b.painted(Paint {
                side,
                clean: 0.0,
                face: 1.0,
                mixes: true,
                plates: 0.012 * f.size() as f32,
                marks: None,
            })
        })
    }

    /// Both arms of one who fights, with what they hold, as they are now. Its
    /// faces are the same ones at all times for one arm and one weapon.
    pub fn hands(f: &Fighter) -> Self {
        let mut b = Self { ..Self::default() };
        let flesh = Flesh::of(f);
        let z = flesh.size;
        let shoulders = [-1.0f32, 1.0].map(|s| Vec3::new(-0.02, -0.03, 0.19 * s) * z);
        let (hand, points) = f.holds();
        let thick = match f.arm {
            Arm::Bare => EMPTY,
            Arm::Sling => 0.008,
            Arm::Spear => 0.0150,
            Arm::Javelin => 0.0118,
            Arm::Bow => 0.0185,
            _ => 0.0165,
        } * z;
        let fore = |hand: Vec3, side: usize| {
            let from =
                shoulders[side] + Vec3::new(0.10, -0.26, if side == 0 { -0.06 } else { 0.06 }) * z;
            (hand - from).normalize()
        };
        if f.arm == Arm::Bow {
            // The left holds it out, the right draws.
            let drawn = match f.phase {
                Phase::Draws { held, .. } => f.drawn(held).min(1.0) as f32,
                _ => 0.0,
            };
            let left = Vec3::new(0.50, -0.10, -0.06) * z + Vec3::new(0.10, 0.08, 0.02) * z * drawn;
            let up = Vec3::new(0.06, 0.96 - 0.05 * drawn, 0.28 * (1.0 - 0.6 * drawn)).normalize();
            let right = left.lerp(Vec3::new(0.06, 0.02, 0.13) * z, 0.30 + 0.70 * drawn)
                - Vec3::Y * 0.03 * z * (1.0 - drawn);
            b.weapon(f, left, up, Vec3::X, drawn, right);
            let g = Grip::new(left, up, fore(left, 0), thick, -1.0);
            b.fist(&flesh, &g, shoulders[0], -1.0);
            let g = Grip::new(right, up, fore(right, 1), 0.004 * z, 1.0);
            b.fist(&flesh, &g, shoulders[1], 1.0);
            return b;
        }
        // Bare fists stand upright; what is thrust turns over.
        let along = if f.arm == Arm::Bare {
            let ahead = fore(hand, 1);
            fist_lies(ahead, 1.0)
        } else {
            points
        };
        let way = match f.phase {
            Phase::Draws { way, .. } | Phase::Swings { way, .. } | Phase::Recovers { way, .. } => {
                way
            }
            _ => Way::Over,
        };
        let edge = match way {
            Way::Left => Vec3::Z,
            Way::Right => Vec3::NEG_Z,
            Way::Over => Vec3::new(0.5, -0.85, 0.0),
            Way::Thrust => Vec3::Y,
        };
        b.weapon(f, hand, along, edge, 0.0, hand);
        let g = Grip::new(hand, along, fore(hand, 1), thick, 1.0);
        b.fist(&flesh, &g, shoulders[1], 1.0);
        // The other hand: on the shaft before the first, or up before the
        // breast, ready.
        let two = f.make().hands == 2;
        let (left, along) = if two {
            (hand + points * 0.40 * z, points)
        } else {
            let guards = matches!(f.phase, Phase::Guards { .. });
            let swings = match f.phase {
                Phase::Swings { at, .. } => smooth(0.0, 0.6, at as f32),
                Phase::Recovers { left, of, .. } => (left / of) as f32,
                _ => 0.0,
            };
            // It goes back as the other goes out.
            let at = Vec3::new(
                0.38 - 0.14 * swings,
                if guards { 0.07 } else { 0.01 },
                -0.23 - 0.03 * swings,
            );
            (at * z, fist_lies(fore(at * z, 0), -1.0))
        };
        let r = if two { thick } else { EMPTY * z };
        let g = Grip::new(left, along, fore(left, 0), r, -1.0);
        b.fist(&flesh, &g, shoulders[0], -1.0);
        b
    }

    /// The skin of these hands and of what they hold: painted once, worn in
    /// every pose.
    pub fn hands_skin(f: &Fighter) -> Skin {
        let at_rest = Fighter::new(f.creature, f.arm, f.pull);
        Self::hands(&at_rest).painted(Paint {
            side: 256,
            clean: 0.0,
            face: 1.0,
            mixes: true,
            plates: 0.012 * f.size() as f32,
            marks: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::beast::acts::Kind;
    use crate::gravity::Pull;

    /// The same faces from the first to the last of every blow and guard, for
    /// everyone and every weapon; the hand never leaves what it holds, and
    /// nothing jumps.
    #[test]
    fn hands_move_and_keep_their_faces() {
        for who in [Creature::Human, Creature::Beast(Kind::LizardMan)] {
            for arm in Arm::ALL {
                let mut f = Fighter::new(who, arm, Pull::EARTH);
                let still = Beast::hands(&f);
                let mut faces = still.triangles.len() / 3;
                for way in Way::ALL {
                    f.draw(way);
                    let mut last = f.holds().0;
                    let mut t = 0.0;
                    loop {
                        f.step(1.0 / 240.0);
                        t += 1.0 / 240.0;
                        if t > 1.2 {
                            f.release();
                        }
                        let now = Beast::hands(&f);
                        assert_eq!(now.triangles, still.triangles);
                        assert!(now.corners.iter().all(|c| c.at.is_finite()));
                        let hand = f.holds().0;
                        assert!(
                            hand.distance(last) < 0.16,
                            "{arm:?} {way:?}: {}",
                            hand.distance(last)
                        );
                        last = hand;
                        if t > 1.3 && f.phase == Phase::Ready {
                            break;
                        }
                        assert!(t < 5.0);
                    }
                }
                faces = faces.max(1);
                println!("{} with {arm:?}: {faces} faces", who.life().name);
                assert!(faces < 2400);
            }
        }
    }
}
