//! How the upright ones move. A skeleton is laid into the body they have; a
//! pose says where hips, feet and hands are and how the back is bent, and the
//! rest follows from that: knees and elbows from the length of the bones, the
//! tail from the ground it lies on. Every movement is a pose for every time,
//! by formula, so it can be asked for at any moment and in any order.
//!
//! Cloth hangs on the same bones, is pushed out of the limbs it lies on, and
//! where it would go into the ground it spreads over it.

use super::flesh::{Layer, Site, Stuff};
use super::soft::{SOFTS, Soft, softs};
use super::upright::Upright;
use super::{Beast, Part, Rib, smooth};
use crate::gravity::Pull;
use glam::{Mat3, Quat, Vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Walk,
    /// A lunge with claws and open jaws.
    Attack,
    /// Down on the ground, with the knees up.
    Sit,
    /// Curled up on the ground, tail round and eyes shut.
    Sleep,
    /// In half lotus, one foot on the other thigh and the hands in the lap.
    Meditate,
}

impl Move {
    pub const ALL: [Move; 5] = [
        Move::Walk,
        Move::Attack,
        Move::Sit,
        Move::Sleep,
        Move::Meditate,
    ];

    /// How long it takes in seconds, and from when on it goes round and
    /// round: before that he gets into it.
    pub fn time(self, female: bool) -> (f32, f32) {
        match (self, female) {
            (Move::Walk, false) => (1.16, 0.0),
            (Move::Walk, true) => (1.56, 0.0),
            (Move::Attack, false) => (1.50, 0.0),
            (Move::Attack, true) => (1.95, 0.0),
            (Move::Sit, _) => (2.2 + 4.8, 2.2),
            (Move::Sleep, _) => (4.2 + 6.0, 4.2),
            (Move::Meditate, _) => (3.4 + 7.0, 3.4),
        }
    }
}

/// The bones, by where they begin.
pub const HIPS: usize = 0;
const CHEST: usize = 2;
const SHOULDERS: usize = 3;
pub(super) const NECK: usize = 4;
pub(super) const HEAD: usize = 5;
pub(super) const JAW: usize = 6;
pub(super) const TAIL: usize = 7;
const TAILS: usize = 7;
pub(super) const LEG: usize = TAIL + TAILS;
const ARM: usize = LEG + 8;
pub(super) const UPPER_ARM: usize = ARM;
/// What hangs from the head and stays plumb.
const PLUMB: usize = ARM + 8;
pub const BONES: usize = PLUMB + 1;

/// What of the beast a corner is of, for the bones it hangs on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Limb {
    Trunk,
    Head,
    Jaw,
    /// 0 is the one at negative z, 1 the other.
    Leg(usize),
    Foot(usize),
    Arm(usize),
    Hand(usize),
    Ear(usize),
    Worn(Part),
}

/// How an arm lies at rest: its joints, and where hand and palm look.
#[derive(Clone, Copy, Debug)]
pub(super) struct ArmAtRest {
    pub(super) shoulder: Vec3,
    pub(super) elbow: Vec3,
    pub(super) wrist: Vec3,
    pub(super) along: Vec3,
    pub(super) palm: Vec3,
}

/// A rounded rod of flesh: where a body can be touched. The game may ask with
/// these what it stands in, whom it bumps into, and what its claws reach.
#[derive(Clone, Copy, Debug)]
pub struct Rod {
    pub bone: usize,
    pub from: Vec3,
    pub to: Vec3,
    /// How thick it is at both ends.
    pub thick: (f32, f32),
}

impl Rod {
    /// The nearest place on its core, and how thick it is there.
    pub(super) fn near(&self, p: Vec3) -> (Vec3, f32) {
        let d = self.to - self.from;
        let t = ((p - self.from).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
        (self.from + d * t, mix(self.thick.0, self.thick.1, t))
    }

    /// How deep something round lies in it: less than 0 is not at all.
    pub fn deep(&self, p: Vec3, half: f32) -> f32 {
        let (core, thick) = self.near(p);
        thick + half - p.distance(core)
    }

    /// Where that goes, if it may not lie in it: out, and rather that way.
    fn out_of(&self, p: Vec3, half: f32, rather: Vec3) -> Vec3 {
        let (core, thick) = self.near(p);
        let off = p - core;
        if off.length() >= thick + half {
            return p;
        }
        // The deeper, the more that way: it does not leap when it touches.
        let deep = 1.0 - off.length() / (thick + half);
        let out = (off + rather * thick * 2.0 * deep).normalize_or(rather);
        core + out * (thick + half)
    }
}

/// The skeleton at rest, and what of it every corner hangs on.
#[derive(Clone, Debug)]
pub struct Rig {
    /// Where each bone begins, and where it ends.
    pub from: [Vec3; BONES],
    pub to: [Vec3; BONES],
    arms: [ArmAtRest; 2],
    /// How thick the tail is at each of its joints.
    pub(super) tail: [f32; TAILS + 1],
    /// Four bones and their shares, for every corner.
    pub hangs: Vec<([u8; 4], [f32; 4])>,
    /// How much a corner is cloth that falls: 0 is not at all.
    pub falls: Vec<f32>,
    /// Flesh round the bones, which cloth cannot enter: from which bone's
    /// beginning, to its end, and how thick at both.
    pub flesh: Vec<(usize, f32, f32)>,
    /// The rest of it, which only its own hands meet: trunk, head, arms.
    core: Vec<(usize, f32, f32)>,
    /// Where its flesh sways.
    pub softs: [Soft; SOFTS],
    tall: f32,
}

/// A bone as it stands: where it begins, and how it is turned from rest.
#[derive(Clone, Copy, Debug)]
pub struct Bone {
    pub at: Vec3,
    pub turn: Quat,
}

#[derive(Clone, Copy, Debug)]
struct Leg {
    /// Where the ball of the foot stands.
    ball: Vec3,
    /// From there to the hock, and where the toes point.
    meta: Vec3,
    toes: Vec3,
    /// Where the knee goes.
    knee: Vec3,
}

#[derive(Clone, Copy, Debug)]
struct Arm {
    /// Where the wrist is, and whether that is told in the world (1) or goes
    /// with the chest (0), as if that were at rest.
    wrist: Vec3,
    held: f32,
    elbow: Vec3,
    along: Vec3,
    palm: Vec3,
    curl: f32,
}

/// Where everything is meant to be. Angles bend forward, turn towards
/// positive z, which is to its right, and lean that way too.
#[derive(Clone, Copy, Debug)]
struct Pose {
    hips: Vec3,
    /// Bend, turn and lean of the hips, then of each joint up to the head.
    bend: [f32; 6],
    turn: [f32; 6],
    lean: [f32; 6],
    jaw: f32,
    tail_turn: [f32; TAILS],
    tail_lift: f32,
    legs: [Leg; 2],
    arms: [Arm; 2],
    /// How far the frill is spread beyond how he wears it, from 0 to 1, and
    /// how far the eyes are shut.
    flare: f32,
    shut: f32,
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn ease(t: f32) -> f32 {
    smooth(0.0, 1.0, t)
}

fn way(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.lerp(b, t).normalize_or(b)
}

impl Pose {
    /// Between two poses. Only what is meant is mixed: the limbs find their
    /// way anew, and keep their length.
    fn to(&self, b: &Pose, t: f32) -> Pose {
        let all = |a: &[f32; 6], b: &[f32; 6]| std::array::from_fn(|k| mix(a[k], b[k], t));
        Pose {
            hips: self.hips.lerp(b.hips, t),
            bend: all(&self.bend, &b.bend),
            turn: all(&self.turn, &b.turn),
            lean: all(&self.lean, &b.lean),
            jaw: mix(self.jaw, b.jaw, t),
            tail_turn: std::array::from_fn(|k| mix(self.tail_turn[k], b.tail_turn[k], t)),
            tail_lift: mix(self.tail_lift, b.tail_lift, t),
            legs: std::array::from_fn(|k| {
                let (a, b) = (&self.legs[k], &b.legs[k]);
                Leg {
                    // A foot that is set elsewhere is lifted on the way.
                    ball: a.ball.lerp(b.ball, t)
                        + Vec3::Y * (t * PI).sin() * 0.16 * a.ball.distance(b.ball).min(1.0),
                    meta: way(a.meta, b.meta, t),
                    toes: way(a.toes, b.toes, t),
                    knee: way(a.knee, b.knee, t),
                }
            }),
            arms: std::array::from_fn(|k| {
                let (a, b) = (&self.arms[k], &b.arms[k]);
                Arm {
                    // Round the body, not through it.
                    wrist: a.wrist.lerp(b.wrist, t)
                        + Vec3::new(0.10, 0.0, b.elbow.z.signum() * 0.22)
                            * ((t * PI).sin() * (b.held - a.held).abs()),
                    held: mix(a.held, b.held, t),
                    elbow: way(a.elbow, b.elbow, t),
                    along: way(a.along, b.along, t),
                    palm: way(a.palm, b.palm, t),
                    curl: mix(a.curl, b.curl, t),
                }
            }),
            flare: mix(self.flare, b.flare, t),
            shut: mix(self.shut, b.shut, t),
        }
    }
}

/// How a bone is turned whose way at rest was `d` and whose hinge was `n`.
pub(super) fn turned(rest: (Vec3, Vec3), now: (Vec3, Vec3)) -> Quat {
    let frame = |(d, n): (Vec3, Vec3)| {
        let x = d.normalize_or(Vec3::X);
        let z = (n - x * n.dot(x)).normalize_or(x.any_orthonormal_vector());
        Mat3::from_cols(x, z.cross(x), z)
    };
    Quat::from_mat3(&(frame(now) * frame(rest).transpose())).normalize()
}

/// Where the joint between two bones goes, that begin at `a`, end at `b`, and
/// bend towards `pole`. And where they end, if they do not reach.
pub(super) fn joint(a: Vec3, b: Vec3, (one, two): (f32, f32), pole: Vec3) -> (Vec3, Vec3) {
    let to = b - a;
    let far = to
        .length()
        .clamp((one - two).abs() * 1.02 + 1e-3, (one + two) * 0.998);
    let d = to.normalize_or(Vec3::NEG_Y);
    let along = (one * one - two * two + far * far) / (2.0 * far);
    let off = (one * one - along * along).max(0.0).sqrt();
    let side = (pole - d * pole.dot(d)).normalize_or(d.any_orthonormal_vector());
    (a + d * along + side * off, a + d * far)
}

impl Rig {
    pub(super) fn new(kind: &Upright, spine: &[Rib], arms: [ArmAtRest; 2]) -> Self {
        let stuff = Stuff::of(kind);
        let thick = |half: f32, site: Site| stuff.limb(half, Some(site), Layer::Fat);
        let at = |cut: f32| {
            let k = (cut as usize).min(spine.len() - 2);
            let p = |k: usize| Vec3::new(spine[k].0, spine[k].1, 0.0);
            p(k).lerp(p(k + 1), cut - k as f32)
        };
        let (mut from, mut to) = ([Vec3::ZERO; BONES], [Vec3::ZERO; BONES]);
        let trunk = [8.45f32, 10.2, 12.2, 14.2, 17.2, 19.7, 28.0];
        for k in 0..6 {
            (from[k], to[k]) = (at(trunk[k]), at(trunk[k + 1]));
        }
        let hang = kind.hang();
        from[JAW] = Vec3::new(0.640, 1.868, 0.0) + hang;
        to[JAW] = Vec3::new(1.190, 1.800, 0.0) + hang;
        let tail = [7.7f32, 6.6, 5.5, 4.4, 3.3, 2.2, 1.1, 0.0];
        for k in 0..TAILS {
            (from[TAIL + k], to[TAIL + k]) = (at(tail[k]), at(tail[k + 1]));
        }
        for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let step = 0.10 * s;
            let hinge = [
                Vec3::new(-0.150, 1.000, 0.150 * s),
                Vec3::new(0.145 + 0.7 * step, 0.640, 0.232 * s),
                Vec3::new(-0.135 + step, 0.285, 0.240 * s),
                Vec3::new(0.000 + step, 0.070, 0.250 * s),
                Vec3::new(0.200 + step, 0.045, 0.254 * s),
            ];
            let b = arms[k];
            let palm = b.wrist + b.along * 0.105;
            let arm = [b.shoulder, b.elbow, b.wrist, palm, palm + b.along * 0.18];
            for n in 0..4 {
                (from[LEG + 4 * k + n], to[LEG + 4 * k + n]) = (hinge[n], hinge[n + 1]);
                (from[ARM + 4 * k + n], to[ARM + 4 * k + n]) = (arm[n], arm[n + 1]);
            }
        }
        from[PLUMB] = Vec3::new(1.00, 1.93, 0.0) + hang;
        to[PLUMB] = from[PLUMB] - Vec3::Y * 0.5;
        let mut flesh = vec![
            (HIPS, 0.175, 0.150),
            (TAIL, 0.150, 0.130),
            (TAIL + 1, 0.130, 0.110),
        ];
        for k in 0..2 {
            let leg = LEG + 4 * k;
            flesh.push((leg, thick(0.150, Site::Thigh), thick(0.100, Site::Thigh)));
            flesh.push((leg + 1, thick(0.098, Site::Thigh), 0.060));
            flesh.push((leg + 2, 0.058, 0.056));
            flesh.push((leg + 3, 0.055, 0.035));
        }
        // As thick as the ribs there, a little less across the back.
        let wide = |cut: f32| {
            let r = &spine[cut as usize];
            0.5 * (r.3 + r.5) * 0.92
        };
        let mut core: Vec<(usize, f32, f32)> = (0..HEAD)
            .map(|k| (k, wide(trunk[k]), wide(trunk[k + 1])))
            .collect();
        core.push((HEAD, 0.140, 0.060));
        for k in 0..2 {
            let arm = ARM + 4 * k;
            core.push((arm, thick(0.135, Site::Arm), thick(0.074, Site::Arm)));
            core.push((arm + 1, thick(0.080, Site::Arm), 0.046));
            core.push((arm + 2, 0.050, 0.045));
            core.push((arm + 3, 0.040, 0.022));
        }
        Self {
            softs: softs(kind, spine, arms.map(|a| a.shoulder)),
            from,
            to,
            arms,
            core,
            tail: tail.map(|cut| {
                let k = (cut as usize).min(spine.len() - 2);
                mix(spine[k].5, spine[k + 1].5, cut - k as f32)
            }),
            hangs: Vec::new(),
            falls: Vec::new(),
            flesh,
            tall: 1.0,
        }
    }

    /// How much a place hangs on each of some bones: the nearer, the more.
    fn near(&self, p: Vec3, bones: impl Iterator<Item = usize>, hard: i32) -> Vec<(usize, f32)> {
        bones
            .map(|k| {
                let (a, b) = (self.from[k], self.to[k]);
                let t = (p - a).dot(b - a) / (b - a).length_squared().max(1e-9);
                let far = p.distance(a.lerp(b, t.clamp(0.0, 1.0)));
                (k, 1.0 / (far + 0.015).powi(hard))
            })
            .collect()
    }

    /// Hangs a corner on the bones.
    pub(super) fn hang_on(&mut self, limb: Limb, p: Vec3) {
        let back = || (0..=HEAD).chain(TAIL..TAIL + TAILS);
        let snout = self.from[HEAD].x + 0.05;
        // What falls from the waist goes with both thighs, the more the lower
        // it is, and most with the one it lies over.
        let fallen = |rig: &Self, much: f32| {
            let low = smooth(1.18, 0.55, p.y) * much;
            let side = smooth(-0.24, 0.24, p.z);
            let mut on = rig.near(p, 0..=SHOULDERS, 4);
            let all: f32 = on.iter().map(|w| w.1).sum();
            on.iter_mut().for_each(|w| w.1 *= (1.0 - low) / all);
            on.push((LEG, low * (1.0 - side)));
            on.push((LEG + 4, low * side));
            on
        };
        let mut falls = 0.0;
        let mut on = match limb {
            Limb::Trunk if p.x > snout => vec![(HEAD, 1.0)],
            Limb::Trunk | Limb::Worn(Part::Trunk | Part::Breast | Part::Body) => {
                self.near(p, back(), 5)
            }
            Limb::Head | Limb::Ear(_) | Limb::Worn(Part::Crown) => vec![(HEAD, 1.0)],
            Limb::Jaw => vec![(JAW, 1.0)],
            Limb::Leg(k) => self.near(p, LEG + 4 * k..LEG + 4 * k + 3, 7),
            Limb::Foot(k) => self.near(p, LEG + 4 * k + 2..LEG + 4 * k + 4, 7),
            Limb::Arm(k) => self.near(p, ARM + 4 * k..ARM + 4 * k + 2, 7),
            Limb::Hand(k) => self.near(p, ARM + 4 * k + 2..ARM + 4 * k + 4, 9),
            Limb::Worn(Part::Webs) => {
                // The frill stands on the neck, right behind the head.
                if p.x > self.from[NECK].x - 0.02 && p.y > 1.3 {
                    vec![(NECK, 0.35), (HEAD, 0.65)]
                } else {
                    self.near(p, back(), 6)
                }
            }
            Limb::Worn(Part::Sleeves) => {
                let k = usize::from(p.z > 0.0);
                self.near(p, ARM + 4 * k..ARM + 4 * k + 2, 5)
            }
            Limb::Worn(Part::Skirt | Part::Sash) => {
                falls = smooth(1.16, 0.98, p.y);
                fallen(self, 0.80)
            }
            Limb::Worn(Part::Mantle) => {
                falls = smooth(1.05, 0.85, p.y);
                let mut on = fallen(self, 0.62);
                // Over the shoulder it goes a little with the arm.
                let out = 0.42 * smooth(0.26, 0.54, p.z.abs()) * smooth(0.95, 1.15, p.y);
                on.iter_mut().for_each(|w| w.1 *= 1.0 - out);
                on.push((ARM + 4 * usize::from(p.z > 0.0), out));
                on
            }
            Limb::Worn(Part::Hood) => {
                let mut on = self.near(p, SHOULDERS..=HEAD, 4);
                on.retain(|w| w.0 != SHOULDERS || p.x < self.from[NECK].x);
                on
            }
            Limb::Worn(Part::Veil) => {
                let top = self.from[PLUMB].y;
                let low = smooth(top - 0.02, top - 0.20, p.y);
                vec![(HEAD, 1.0 - low), (PLUMB, low)]
            }
        };
        on.sort_by(|a, b| b.1.total_cmp(&a.1));
        on.resize(4, (HIPS, 0.0));
        let all: f32 = on.iter().map(|w| w.1).sum();
        self.hangs.push((
            std::array::from_fn(|k| on[k].0 as u8),
            std::array::from_fn(|k| on[k].1 / all),
        ));
        self.falls.push(falls);
    }

    /// Everything larger by as much.
    pub(super) fn scaled(mut self, by: f32) -> Self {
        for p in self.from.iter_mut().chain(&mut self.to) {
            *p *= by;
        }
        for a in &mut self.arms {
            (a.shoulder, a.elbow, a.wrist) = (a.shoulder * by, a.elbow * by, a.wrist * by);
        }
        self.tail.iter_mut().for_each(|t| *t *= by);
        for f in self.flesh.iter_mut().chain(&mut self.core) {
            (f.1, f.2) = (f.1 * by, f.2 * by);
        }
        self.softs = self.softs.map(|s| s.scaled(by));
        self.tall = by;
        self
    }

    fn long(&self, bone: usize) -> f32 {
        self.from[bone].distance(self.to[bone])
    }

    fn rod(&self, bones: &[Bone; BONES], (bone, a, b): (usize, f32, f32)) -> Rod {
        let from = bones[bone].at;
        Rod {
            bone,
            from,
            to: from + bones[bone].turn * (self.to[bone] - self.from[bone]),
            thick: (a, b),
        }
    }

    /// All of its flesh as it stands, tail and claws and head: what it can be
    /// touched on, and touches with.
    pub fn rods(&self, bones: &[Bone; BONES]) -> Vec<Rod> {
        let tail = (2..TAILS).map(|k| (TAIL + k, self.tail[k], self.tail[k + 1]));
        let all = self.core.iter().chain(&self.flesh).copied().chain(tail);
        all.map(|f| self.rod(bones, f)).collect()
    }

    /// Stands the bones into a pose.
    fn stand(&self, pose: &Pose) -> [Bone; BONES] {
        let still = Bone {
            at: Vec3::ZERO,
            turn: Quat::IDENTITY,
        };
        let mut out = [still; BONES];
        let twist = |k: usize| {
            Quat::from_rotation_y(-pose.turn[k])
                * Quat::from_rotation_z(-pose.bend[k])
                * Quat::from_rotation_x(pose.lean[k])
        };
        out[HIPS] = Bone {
            at: pose.hips * self.tall,
            turn: twist(HIPS),
        };
        for k in 1..=HEAD {
            let last = out[k - 1];
            out[k] = Bone {
                at: last.at + last.turn * (self.from[k] - self.from[k - 1]),
                turn: last.turn * twist(k),
            };
        }
        let put = |on: Bone, from: Vec3, p: Vec3| on.at + on.turn * (p - from);
        out[JAW] = Bone {
            at: put(out[HEAD], self.from[HEAD], self.from[JAW]),
            turn: out[HEAD].turn * Quat::from_rotation_z(-pose.jaw),
        };
        // Plumb, but it looks where the head does.
        let ahead = out[HEAD].turn * Vec3::X;
        out[PLUMB] = Bone {
            at: put(out[HEAD], self.from[HEAD], self.from[PLUMB]),
            turn: Quat::from_rotation_y((-ahead.z).atan2(ahead.x)),
        };

        // The tail goes on from the hips, turned at every joint, and does not
        // go into the ground.
        let mut at = put(out[HIPS], self.from[HIPS], self.from[TAIL]);
        let mut turn = 0.0;
        for k in 0..TAILS {
            let bone = TAIL + k;
            let rest = self.to[bone] - self.from[bone];
            turn += pose.tail_turn[k];
            let lift = pose.tail_lift * (1.0 - k as f32 / TAILS as f32);
            let d = out[HIPS].turn * rest;
            let d = Quat::from_rotation_y(turn) * Quat::from_rotation_z(-lift) * d;
            let long = self.long(bone);
            let least = self.tail[k + 1] * 0.96;
            let mut to = at + d.normalize_or(Vec3::NEG_X) * long;
            if to.y < least {
                let down = (least - at.y).clamp(-long * 0.96, long * 0.96);
                let flat = Vec3::new(d.x, 0.0, d.z).normalize_or(Vec3::NEG_X);
                to = at + flat * (long * long - down * down).sqrt() + Vec3::Y * down;
            }
            let side = |d: Vec3| Vec3::new(d.z, 0.0, -d.x).normalize_or(Vec3::Z);
            out[bone] = Bone {
                at,
                turn: turned((rest, side(rest)), (to - at, side(to - at))),
            };
            at = to;
        }

        for k in 0..2 {
            let leg = &pose.legs[k];
            let [thigh, shank, meta, toes] = [0, 1, 2, 3].map(|n| LEG + 4 * k + n);
            let hip = put(out[HIPS], self.from[HIPS], self.from[thigh]);
            let up = leg.meta.normalize_or(Vec3::Y);
            let ball = leg.ball * self.tall + Vec3::Y * self.from[toes].y;
            let hock = ball + up * self.long(meta);
            let long = (self.long(thigh), self.long(shank));
            let (knee, hock) = joint(hip, hock, long, leg.knee);
            let hinge = |a: Vec3, b: Vec3, c: Vec3| (b - a).cross(c - b);
            let rest = hinge(self.from[thigh], self.from[shank], self.from[meta]);
            let now = hinge(hip, knee, hock);
            let of = |b: usize| self.to[b] - self.from[b];
            // The foot has a hinge of its own, across it.
            let across = |toes: Vec3, up: Vec3| up.cross(toes);
            // A foot laid flat along its shank has its hinge upright.
            let foot = across(leg.toes, up);
            let foot = if foot.length() < 0.35 {
                Vec3::Y.lerp(foot, foot.length() / 0.35)
            } else {
                foot
            };
            let flat = across(Vec3::X, self.from[meta] - self.from[toes]);
            let ball = hock - up * self.long(meta);
            out[thigh] = Bone {
                at: hip,
                turn: turned((of(thigh), rest), (knee - hip, now)),
            };
            out[shank] = Bone {
                at: knee,
                turn: turned((of(shank), rest), (hock - knee, now)),
            };
            out[meta] = Bone {
                at: hock,
                turn: turned((of(meta), flat), (ball - hock, foot)),
            };
            out[toes] = Bone {
                at: ball,
                turn: turned((Vec3::X, flat), (leg.toes, foot)),
            };
        }

        for k in 0..2 {
            let (arm, rest) = (&pose.arms[k], &self.arms[k]);
            let [upper, fore, hand, fingers] = [0, 1, 2, 3].map(|n| ARM + 4 * k + n);
            let chest = out[SHOULDERS];
            let on_chest = |p: Vec3| put(chest, self.from[SHOULDERS], p);
            let shoulder = on_chest(rest.shoulder);
            let goal =
                on_chest(rest.wrist + arm.wrist * self.tall).lerp(arm.wrist * self.tall, arm.held);
            let with = |d: Vec3| (chest.turn * d).lerp(d, arm.held).normalize_or(d);
            let long = (self.long(upper), self.long(fore));
            // Neither hand nor elbow goes into trunk or thighs: they are
            // pushed out, and the arm goes round.
            let own: Vec<Rod> = self
                .core
                .iter()
                .filter(|f| f.0 < SHOULDERS)
                .chain(self.flesh.iter().filter(|f| f.0 == LEG || f.0 == LEG + 4))
                .map(|f| self.rod(&out, *f))
                .collect();
            // Before the trunk, over a thigh.
            let clear = |p: Vec3, half: f32| {
                own.iter().fold(p, |p, r| {
                    let over = if r.bone < SHOULDERS {
                        chest.turn * Vec3::X * 0.6
                    } else {
                        Vec3::Y * 1.4
                    };
                    r.out_of(p, half, over)
                })
            };
            let goal = clear(clear(goal, 0.052), 0.052);
            let (elbow, wrist) = joint(shoulder, goal, long, with(arm.elbow));
            let pushed = clear(elbow, 0.060);
            let (elbow, wrist) = if pushed.distance(elbow) > 1e-4 {
                let line = (wrist - shoulder).normalize_or(Vec3::NEG_Y);
                let pole = pushed - shoulder;
                joint(shoulder, goal, long, pole - line * pole.dot(line))
            } else {
                (elbow, wrist)
            };
            let hinge = |a: Vec3, b: Vec3, c: Vec3| (b - a).cross(c - b);
            let was = hinge(rest.shoulder, rest.elbow, rest.wrist);
            let now = hinge(shoulder, elbow, wrist);
            let of = |b: usize| self.to[b] - self.from[b];
            out[upper] = Bone {
                at: shoulder,
                turn: turned((of(upper), was), (elbow - shoulder, now)),
            };
            out[fore] = Bone {
                at: elbow,
                turn: turned((of(fore), was), (wrist - elbow, now)),
            };
            let (along, palm) = (with(arm.along), with(arm.palm));
            let grip = turned((rest.along, rest.palm), (along, palm));
            out[hand] = Bone {
                at: wrist,
                turn: grip,
            };
            // Fingers close towards the palm.
            let axis = along.cross(palm).normalize_or(Vec3::Z);
            out[fingers] = Bone {
                at: put(out[hand], self.from[hand], self.from[fingers]),
                turn: Quat::from_axis_angle(axis, arm.curl) * grip,
            };
        }
        out
    }

    /// Where cloth settles that the bones have brought to `p`: out of the
    /// limbs, and spread over the ground.
    fn settled(&self, bones: &[Bone; BONES], p: Vec3, falls: f32) -> Vec3 {
        let mut p = p;
        let middle = bones[HIPS].at;
        if p.y < 0.012 {
            let out = Vec3::new(p.x - middle.x, 0.0, p.z).normalize_or(Vec3::X);
            // What is left of its length goes outward.
            p += out * (-p.y).min(0.6) * 0.45 * falls;
            p.y = 0.012;
        }
        // Low on the ground there is nothing left to hang from: what stuck out
        // sinks down onto whatever is under it.
        let sunk = smooth(0.70, 0.34, middle.y / self.from[HIPS].y) * falls;
        if sunk > 0.0 {
            let mut under = 0.012f32;
            for (bone, a, b) in &self.flesh {
                let from = bones[*bone].at;
                let to = from + bones[*bone].turn * (self.to[*bone] - self.from[*bone]);
                let (d, off) = (to - from, p - from);
                let flat = (d.x * d.x + d.z * d.z).max(1e-6);
                let t = ((off.x * d.x + off.z * d.z) / flat).clamp(0.0, 1.0);
                let core = from.lerp(to, t);
                let thick = mix(*a, *b, t) + 0.018;
                let aside = (p.x - core.x).hypot(p.z - core.z);
                if aside < thick {
                    under = under.max(core.y + (thick * thick - aside * aside).sqrt());
                }
            }
            p.y = mix(p.y, under.min(p.y.max(0.012)), 0.88 * sunk);
        }
        for _ in 0..2 {
            for (bone, a, b) in &self.flesh {
                let from = bones[*bone].at;
                let to = from + bones[*bone].turn * (self.to[*bone] - self.from[*bone]);
                let t = (p - from).dot(to - from) / (to - from).length_squared();
                let t = t.clamp(0.0, 1.0);
                let core = from.lerp(to, t);
                let thick = mix(*a, *b, t) + 0.018;
                let off = p - core;
                let far = off.length();
                if far < thick {
                    // Up rather than down: cloth lies on top.
                    let up = Vec3::Y * 0.25 * thick;
                    let out = (off + up).normalize_or(Vec3::Y);
                    p = p.lerp(core + out * thick, falls);
                }
            }
        }
        p.y = p.y.max(0.010);
        p
    }
}

/// The one that stands and does nothing. All others start from it.
fn standing(rig: &Rig, female: bool) -> Pose {
    let low = if female { 0.045 } else { 0.012 };
    Pose {
        hips: rig.from[HIPS] / rig.tall - Vec3::Y * low,
        bend: [0.0; 6],
        turn: [0.0; 6],
        lean: [0.0; 6],
        jaw: 0.0,
        tail_turn: [0.0; TAILS],
        tail_lift: 0.0,
        legs: [-1.0f32, 1.0].map(|s| {
            let wide = if female { 0.275 } else { 0.215 };
            Leg {
                ball: Vec3::new(0.03, 0.0, wide * s),
                meta: Vec3::new(-0.53, 0.85, 0.0).normalize(),
                toes: Vec3::new(1.0, 0.0, 0.16 * s).normalize(),
                knee: Vec3::new(1.0, 0.0, 0.25 * s).normalize(),
            }
        }),
        arms: std::array::from_fn(|k| {
            let (s, rest) = ([-1.0f32, 1.0][k], &rig.arms[k]);
            let line = (rest.wrist - rest.shoulder).normalize();
            let bend = rest.elbow - rest.shoulder;
            let wide = if female { 0.05 } else { 0.0 };
            Arm {
                wrist: Vec3::new(0.0, 0.0, wide * s),
                held: 0.0,
                elbow: (bend - line * bend.dot(line)).normalize_or(Vec3::NEG_X),
                along: rest.along,
                palm: rest.palm,
                curl: 0.0,
            }
        }),
        flare: 0.0,
        shut: 0.0,
    }
}

/// The ground sitter's: knees up and apart, arms laid on them.
fn sitting(rig: &Rig, female: bool) -> Pose {
    let base = standing(rig, female);
    let wide = if female { 1.22 } else { 1.0 };
    Pose {
        hips: Vec3::new(-0.16, 0.205, 0.0),
        bend: [-0.40, 0.10, 0.14, 0.08, 0.02, 0.10],
        legs: [-1.0f32, 1.0].map(|s| Leg {
            ball: Vec3::new(0.33, 0.0, 0.29 * s * wide),
            meta: Vec3::new(-0.80, 0.60, -0.04 * s).normalize(),
            toes: Vec3::new(1.0, 0.0, 0.34 * s).normalize(),
            knee: Vec3::new(0.35, 1.0, 0.40 * s * wide).normalize(),
        }),
        arms: [-1.0f32, 1.0].map(|s| Arm {
            wrist: Vec3::new(0.265, 0.575, 0.300 * s * wide),
            held: 1.0,
            elbow: Vec3::new(-0.6, -0.2, 0.9 * s).normalize(),
            along: Vec3::new(0.62, -0.74, -0.18 * s).normalize(),
            palm: Vec3::new(-0.72, -0.62, -0.10 * s).normalize(),
            curl: 0.25,
        }),
        ..base
    }
}

/// Curled up: the trunk along the ground and round, chin on the forearms,
/// tail laid round to meet them.
fn sleeping(rig: &Rig, female: bool) -> Pose {
    let base = standing(rig, female);
    Pose {
        hips: Vec3::new(-0.20, 0.215, 0.0),
        bend: [0.86, 0.06, 0.04, 0.16, 0.14, -0.62],
        turn: [0.0, 0.26, 0.28, 0.30, 0.34, 0.26],
        lean: [0.0, 0.0, 0.0, 0.0, 0.0, 0.10],
        tail_turn: [0.30, 0.42, 0.50, 0.52, 0.50, 0.46, 0.40],
        legs: [-1.0f32, 1.0].map(|s| Leg {
            ball: Vec3::new(if s > 0.0 { 0.10 } else { 0.02 }, 0.0, 0.34 * s),
            meta: Vec3::new(-0.96, 0.26, -0.10 * s).normalize(),
            toes: Vec3::new(1.0, 0.0, 0.10 * s).normalize(),
            knee: Vec3::new(0.70, 0.75, 0.55 * s).normalize(),
        }),
        arms: [
            Arm {
                wrist: Vec3::new(0.66, 0.055, 0.40),
                held: 1.0,
                elbow: Vec3::new(0.80, 0.35, -0.60).normalize(),
                along: Vec3::new(-0.10, -0.06, 1.0).normalize(),
                palm: Vec3::NEG_Y,
                curl: 0.35,
            },
            Arm {
                wrist: Vec3::new(0.36, 0.055, 0.66),
                held: 1.0,
                elbow: Vec3::new(-0.35, 0.30, 0.90).normalize(),
                along: Vec3::new(0.15, -0.06, 1.0).normalize(),
                palm: Vec3::NEG_Y,
                curl: 0.35,
            },
        ],
        shut: 1.0,
        ..base
    }
}

/// Half lotus: the left shank lies on the ground before him, the right foot on
/// the left thigh, its sole up; the hands lie in the lap, one on the other;
/// the back is straight.
fn half_lotus(rig: &Rig, female: bool) -> Pose {
    let base = standing(rig, female);
    let wide = if female { 1.06 } else { 1.0 };
    Pose {
        hips: Vec3::new(-0.12, 0.215, 0.0),
        bend: [-0.46, -0.02, -0.04, -0.06, 0.02, 0.50],
        legs: [
            // Under: hock before the middle, the foot beneath the other thigh.
            Leg {
                ball: Vec3::new(0.185, 0.000, 0.190),
                meta: Vec3::new(0.44, 0.02, -0.90).normalize(),
                toes: Vec3::new(-0.44, 0.10, 0.89).normalize(),
                knee: Vec3::new(0.45, 0.02, -1.0).normalize(),
            },
            // Over: up on the thigh, close to the belly.
            Leg {
                ball: Vec3::new(0.125, 0.245, -0.170),
                meta: Vec3::new(0.62, -0.32, 0.72).normalize(),
                toes: Vec3::new(-0.42, 0.12, -0.90).normalize(),
                knee: Vec3::new(0.45, 0.02, 1.0 * wide).normalize(),
            },
        ],
        arms: [-1.0f32, 1.0].map(|s| Arm {
            wrist: Vec3::new(0.150, if s < 0.0 { 0.435 } else { 0.405 }, 0.150 * s),
            held: 1.0,
            elbow: Vec3::new(-0.30, -0.35, 1.0 * s).normalize(),
            along: Vec3::new(0.42, -0.10, -0.90 * s).normalize(),
            palm: Vec3::new(-0.10, 1.0, 0.0).normalize(),
            curl: 0.30,
        }),
        shut: 0.80,
        ..base
    }
}

/// Halfway down: squatting, hands before him for balance.
fn squat(rig: &Rig, female: bool) -> Pose {
    let base = standing(rig, female);
    let mut pose = base;
    pose.hips = Vec3::new(-0.27, 0.62, 0.0);
    pose.bend = [0.34, 0.06, 0.06, 0.02, -0.10, -0.24];
    for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        pose.legs[k].ball.z = 0.27 * s;
        pose.legs[k].meta = Vec3::new(-0.72, 0.70, 0.0).normalize();
        pose.legs[k].knee = Vec3::new(1.0, 0.2, 0.55 * s).normalize();
        pose.arms[k].wrist += Vec3::new(0.10, 0.10, 0.06 * s);
    }
    pose
}

/// Walking, at a share of the round. She sets down more weight: slower,
/// longer on both feet, wider, swaying over the foot that bears, and with a
/// drop at every step.
fn walking(rig: &Rig, female: bool, t: f32) -> Pose {
    let mut pose = standing(rig, female);
    let (stride, bears, lift) = if female {
        (0.60, 0.67, 0.105)
    } else {
        (0.68, 0.60, 0.165)
    };
    let (sway, bob, roll, yaw, swing) = if female {
        (0.062, 0.020, 0.085, 0.13, 0.17)
    } else {
        (0.026, 0.020, 0.040, 0.10, 0.12)
    };
    let mid = bears * 0.5;
    let over = (TAU * (t - mid)).cos();
    let first = (TAU * t).cos();
    // Weight that comes down on each foot, and is caught.
    let land = |t: f32| {
        let t = t.rem_euclid(1.0);
        smooth(0.0, 0.07, t) * smooth(0.30, 0.09, t)
    };
    let drop = (land(t) + land(t + 0.5)) * if female { 0.040 } else { 0.010 };
    pose.hips += Vec3::new(
        0.0,
        bob * (2.0 * TAU * (t - mid)).cos() - bob - drop,
        sway * over,
    );
    pose.bend[HIPS] = if female { 0.10 } else { 0.03 };
    pose.bend[CHEST] = drop * 1.6;
    pose.bend[HEAD] = -pose.bend[HIPS] - drop * 1.2;
    pose.turn[HIPS] = -yaw * first;
    pose.turn[1] = yaw * first;
    pose.turn[CHEST] = 0.75 * yaw * first;
    pose.turn[SHOULDERS] = 0.35 * yaw * first;
    pose.turn[NECK] = -0.55 * yaw * first;
    pose.turn[HEAD] = -0.55 * yaw * first;
    pose.lean[HIPS] = -roll * over;
    pose.lean[1] = 0.8 * roll * over;
    pose.lean[CHEST] = roll * if female { 1.3 } else { 0.4 } * over;
    pose.lean[NECK] = -roll * if female { 0.7 } else { 0.1 } * over;
    pose.lean[HEAD] = -roll * if female { 0.4 } else { 0.1 } * over;
    for k in 0..TAILS {
        let much = if female { 0.075 } else { 0.090 };
        pose.tail_turn[k] = much * (TAU * t - 0.62 * k as f32 - 0.5).sin();
    }
    pose.tail_lift = if female { 0.02 } else { 0.10 };
    for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let f = (t + if s > 0.0 { 0.0 } else { 0.5 }).rem_euclid(1.0);
        let leg = &mut pose.legs[k];
        // From the plumb line: the hock behind the ball, then over it.
        let (x, y, tilt, curl) = if f < bears {
            let u = f / bears;
            let tilt = mix(0.72, 0.50, smooth(0.0, 0.5, u)) - 0.85 * smooth(0.55, 1.0, u);
            (stride * (0.5 - u), 0.0, tilt, 0.0)
        } else {
            let u = (f - bears) / (1.0 - bears);
            let tilt = mix(-0.35, 1.05, smooth(0.0, 0.45, u)) - 0.33 * smooth(0.55, 1.0, u);
            let high = lift * (u * PI).sin().powf(0.85) * (1.0 - 0.25 * u);
            let on = mix(u, ease(u), 0.75);
            (stride * (on - 0.5), high, tilt, (u * PI).sin())
        };
        leg.ball.x += x;
        leg.ball.y = y;
        leg.meta = Vec3::new(-tilt.sin(), tilt.cos(), 0.0);
        leg.toes = Vec3::new(1.0, -0.75 * curl, 0.12 * s).normalize();
        // Arms go against the legs.
        let arm = &mut pose.arms[k];
        arm.wrist += Vec3::new(-swing * s * first, 0.03 * (s * first).abs(), 0.0);
        arm.curl = 0.12;
    }
    pose
}

/// The attack: gathers itself, strikes, and comes back. He is quick, spreads
/// his frill and rakes with one hand; she brings both down with her weight.
fn attacking(rig: &Rig, female: bool, t: f32) -> Pose {
    let base = standing(rig, female);
    let (mut back, mut hit) = (base, base);
    back.hips += Vec3::new(-0.16, -0.12, 0.0);
    back.bend = [-0.20, -0.08, -0.10, -0.06, 0.10, 0.16];
    back.tail_lift = 0.24;
    back.jaw = 0.16;
    back.flare = 1.0;
    back.legs[0].ball.x -= 0.24;
    back.legs[1].ball.x += 0.12;
    hit.hips += Vec3::new(0.30, -0.20, 0.0);
    hit.bend = [0.32, 0.10, 0.10, 0.04, -0.16, -0.20];
    hit.jaw = 0.62;
    hit.flare = 1.0;
    hit.tail_lift = 0.30;
    hit.legs[0].ball.x -= 0.30;
    hit.legs[0].meta = Vec3::new(0.10, 1.0, 0.0).normalize();
    hit.legs[1].ball.x += 0.52;
    hit.legs[1].meta = Vec3::new(-0.62, 0.78, 0.0).normalize();
    let up = |s: f32, high: f32| Arm {
        wrist: Vec3::new(-0.02, high, 0.40 * s),
        held: 1.0,
        elbow: Vec3::new(-0.4, 0.1, 1.0 * s).normalize(),
        along: Vec3::new(0.10, 1.0, -0.15 * s).normalize(),
        palm: Vec3::new(1.0, -0.12, 0.0).normalize(),
        curl: -0.15,
    };
    let down = |s: f32, aside: f32| Arm {
        wrist: Vec3::new(0.92, 0.78, aside * s),
        held: 1.0,
        elbow: Vec3::new(-0.3, 0.35, 0.9 * s).normalize(),
        along: Vec3::new(0.66, -0.74, -0.12 * s).normalize(),
        palm: Vec3::new(-0.72, -0.66, 0.0).normalize(),
        curl: 0.50,
    };
    if female {
        back.arms = [up(-1.0, 1.98), up(1.0, 1.98)];
        hit.arms = [down(-1.0, 0.26), down(1.0, 0.26)];
        hit.hips.y -= 0.06;
    } else {
        // With his right, across; the left is held ready.
        back.arms[1] = up(1.0, 1.86);
        back.turn = [0.0, 0.14, 0.20, 0.18, -0.26, -0.20];
        back.arms[0].wrist = Vec3::new(0.16, 0.20, 0.05);
        hit.arms[1] = down(1.0, -0.10);
        hit.turn = [0.0, -0.18, -0.24, -0.20, 0.32, 0.24];
        hit.arms[0].wrist = Vec3::new(-0.20, 0.10, -0.08);
        for k in 0..TAILS {
            back.tail_turn[k] = 0.16;
            hit.tail_turn[k] = -0.20;
        }
    }
    let mut after = base.to(&hit, 0.55);
    after.jaw = 0.10;
    after.flare = 0.7;
    after.arms = base.arms;
    // Drawn back slowly, let go at once, held a moment.
    let [wound, struck, held] = if female {
        [0.42, 0.53, 0.65]
    } else {
        [0.34, 0.46, 0.56]
    };
    if t < wound {
        base.to(&back, ease(t / wound))
    } else if t < struck {
        let u = (t - wound) / (struck - wound);
        // Faster and faster until it lands.
        back.to(&hit, u.powf(1.35))
    } else if t < held {
        hit
    } else {
        let u = (t - held) / (1.0 - held);
        if u < 0.4 {
            hit.to(&after, ease(u / 0.4))
        } else {
            after.to(&base, ease((u - 0.4) / 0.6))
        }
    }
}

/// What a movement is at a time, in seconds from its beginning.
fn posed(rig: &Rig, what: Move, female: bool, seconds: f32) -> Pose {
    let (long, from) = what.time(female);
    let round = long - from;
    // Once he is in it, it goes round.
    let now = if seconds < from {
        seconds.max(0.0)
    } else {
        from + (seconds - from).rem_euclid(round)
    };
    let breath = |pose: &mut Pose, deep: f32| {
        // Nothing at the seam between getting there and staying.
        let on = ((now - from).max(0.0) / round * TAU).sin();
        pose.bend[1] -= 0.020 * deep * on;
        pose.bend[CHEST] -= 0.028 * deep * on;
        pose.bend[NECK] += 0.030 * deep * on;
        pose.hips.y += 0.002 * deep * on;
    };
    let base = standing(rig, female);
    match what {
        Move::Walk => walking(rig, female, now / long),
        Move::Attack => attacking(rig, female, now / long),
        Move::Sit => {
            let low = squat(rig, female);
            let mut pose = if now < 1.1 {
                base.to(&low, ease(now / 1.1))
            } else {
                low.to(&sitting(rig, female), ease((now - 1.1) / (from - 1.1)))
            };
            // Looks about, and the tip of the tail does not rest.
            let on = (now - from).max(0.0) / round * TAU;
            pose.turn[NECK] += 0.22 * on.sin();
            pose.turn[HEAD] += 0.20 * on.sin();
            for k in 3..TAILS {
                pose.tail_turn[k] +=
                    0.10 * ((2.0 * on - 0.7 * k as f32).sin() + (0.7 * k as f32).sin());
            }
            breath(&mut pose, 1.0);
            pose
        }
        Move::Sleep => {
            let (low, sat) = (squat(rig, female), sitting(rig, female));
            let mut pose = if now < 0.9 {
                base.to(&low, ease(now / 0.9))
            } else if now < 1.9 {
                low.to(&sat, ease(now - 0.9))
            } else {
                sat.to(&sleeping(rig, female), ease((now - 1.9) / (from - 1.9)))
            };
            breath(&mut pose, 1.7);
            pose
        }
        Move::Meditate => {
            let (low, sat) = (squat(rig, female), sitting(rig, female));
            let mut pose = if now < 0.9 {
                base.to(&low, ease(now / 0.9))
            } else if now < 1.8 {
                low.to(&sat, ease((now - 0.9) / 0.9))
            } else {
                sat.to(&half_lotus(rig, female), ease((now - 1.8) / (from - 1.8)))
            };
            breath(&mut pose, 0.8);
            pose
        }
    }
}

impl Rig {
    /// The bones in a movement at a time, in seconds; how far his frill is
    /// spread beyond how he wears it, and how far the eyes are shut.
    pub fn moved(&self, what: Move, female: bool, seconds: f32) -> ([Bone; BONES], f32, f32) {
        let pose = posed(self, what, female, seconds);
        (self.stand(&pose), pose.flare, pose.shut)
    }

    /// Where the corners go that lay at `rest`, when the soft places are off
    /// by so much.
    pub fn worn(&self, bones: &[Bone; BONES], sways: &[Vec3; SOFTS], rest: &[Vec3]) -> Vec<Vec3> {
        let place = |n: usize| {
            let (on, much) = &self.hangs[n];
            let p: Vec3 = (0..4)
                .filter(|k| much[*k] > 0.0)
                .map(|k| {
                    let bone = on[k] as usize;
                    let b = &bones[bone];
                    (b.at + b.turn * (rest[n] - self.from[bone])) * much[k]
                })
                .sum();
            let off = |(s, off): (&Soft, &Vec3)| *off * s.much(rest[n], &self.hangs[n]);
            let p = p + self.softs.iter().zip(sways).map(off).sum::<Vec3>();
            let p = if self.falls[n] > 0.0 {
                self.settled(bones, p, self.falls[n])
            } else {
                p
            };
            // Nothing goes into the ground.
            p.with_y(p.y.max(0.004))
        };
        (0..rest.len()).map(place).collect()
    }
}

impl Upright {
    /// It, in a movement, at a time in seconds, on Earth.
    pub fn moving(&self, what: Move, seconds: f32, crunched: bool) -> Beast {
        let rest = Beast::upright(self, crunched);
        let rig = rest.rig.as_ref().expect("an upright one has bones");
        let (bones, flare, shut) = rig.moved(what, self.female, seconds);
        let sways = rig.sways(what, self.female, seconds, Pull::EARTH);
        // Frill and lids are of another shape, on the same bones.
        let kind = Upright {
            frill: self.frill + (1.0 - self.frill) * flare,
            shut,
            ..*self
        };
        let mut b = Beast::upright(&kind, crunched);
        // Shut lids meet, and faces of no size there would be left out.
        b.triangles.clone_from(&rest.triangles);
        b.parts.clone_from(&rest.parts);
        let at: Vec<Vec3> = b.corners.iter().map(|c| c.at).collect();
        let at = b
            .rig
            .as_ref()
            .expect("the same bones")
            .worn(&bones, &sways, &at);
        for (c, at) in b.corners.iter_mut().zip(at) {
            c.at = at;
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Fin, Garb, Race};
    use super::*;

    fn all() -> impl Iterator<Item = (Upright, Move)> {
        let kinds = [
            (Race::Umber, false),
            (Race::Slate, true),
            (Race::Slate, false),
        ];
        kinds.into_iter().flat_map(|(race, female)| {
            let kind = Upright {
                garb: Some(if female { Garb::Tiered } else { Garb::Stitched }),
                fin: Fin::Sail,
                ..Upright::new(race, female)
            };
            Move::ALL.into_iter().map(move |what| (kind, what))
        })
    }

    /// Bones keep their length and hang together, at every moment.
    #[test]
    fn no_bone_is_stretched() {
        for (kind, what) in all() {
            let beast = Beast::upright(&kind, true);
            let rig = beast.rig.as_ref().expect("bones");
            let (long, _) = what.time(kind.female);
            for n in 0..60 {
                let (bones, _, _) = rig.moved(what, kind.female, long * n as f32 / 60.0);
                for chain in [
                    LEG..LEG + 4,
                    LEG + 4..LEG + 8,
                    ARM..ARM + 4,
                    ARM + 4..ARM + 8,
                    TAIL..TAIL + TAILS,
                ] {
                    for k in chain.start..chain.end - 1 {
                        let far = bones[k].at.distance(bones[k + 1].at);
                        assert!(
                            (far - rig.long(k)).abs() < 0.012,
                            "{what:?} {n}: bone {k} is {far}, not {}",
                            rig.long(k)
                        );
                    }
                }
            }
        }
    }

    /// What goes round comes back to where it began without a jump, and
    /// nothing jumps in between.
    #[test]
    fn nothing_jumps() {
        for (kind, what) in all() {
            let beast = Beast::upright(&kind, true);
            let rig = beast.rig.as_ref().expect("bones");
            let (long, from) = what.time(kind.female);
            let at = |t: f32| rig.moved(what, kind.female, t).0;
            let apart = |a: &[Bone; BONES], b: &[Bone; BONES]| {
                let far = a.iter().zip(b).map(|(a, b)| a.at.distance(b.at));
                far.fold(0.0, f32::max)
            };
            assert!(
                apart(&at(from), &at(long - 1e-3)) < 0.02,
                "{what:?} does not close"
            );
            // No more than so many metres in a second: a blow is quick, and
            // all else is not.
            let most = if what == Move::Attack { 20.0 } else { 7.0 };
            let step = 1.0 / 120.0;
            let mut worst = (0.0f32, 0.0f32);
            for n in 0..(long / step) as usize {
                let t = n as f32 * step;
                let far = apart(&at(t), &at(t + step)) / step;
                if far > worst.0 {
                    worst = (far, t);
                }
            }
            println!("{what:?}: {worst:?}");
            assert!(worst.0 < most, "{what:?}: {worst:?} metres a second");
        }
    }

    /// No hand goes into its own trunk, whatever it does.
    #[test]
    fn hands_stay_out() {
        for (kind, what) in all() {
            let beast = Beast::upright(&kind, true);
            let rig = beast.rig.as_ref().expect("bones");
            let (long, _) = what.time(kind.female);
            for n in 0..80 {
                let (bones, _, _) = rig.moved(what, kind.female, long * n as f32 / 80.0);
                for rod in rig.rods(&bones).iter().filter(|r| r.bone < SHOULDERS) {
                    for wrist in [ARM + 2, ARM + 6] {
                        let deep = rod.deep(bones[wrist].at, 0.04);
                        assert!(deep < 0.03, "{what:?} {n}: {deep} into {}", rod.bone);
                    }
                }
            }
        }
    }

    /// The feet that bear stand still under him while he walks over them, and
    /// nothing of him or his robe goes into the ground.
    #[test]
    fn feet_bear() {
        for female in [false, true] {
            let kind = Upright::new(Race::Umber, female);
            let beast = Beast::upright(&kind, true);
            let rig = beast.rig.as_ref().expect("bones");
            let (long, _) = Move::Walk.time(female);
            let ball = |t: f32| rig.moved(Move::Walk, female, t * long).0[LEG + 7].at;
            let pace = (ball(0.10).x - ball(0.40).x) / 0.30;
            for n in 1..10 {
                let (a, b) = (ball(0.05 * n as f32), ball(0.05 * n as f32 + 0.05));
                assert!((a.y - b.y).abs() < 0.004 && (a.x - b.x - pace * 0.05).abs() < 0.01);
            }
        }
        for (kind, what) in all() {
            let (long, from) = what.time(kind.female);
            for t in [0.3 * long, from, 0.8 * long] {
                let b = kind.moving(what, t, true);
                assert!(b.corners.iter().all(|c| c.at.is_finite() && c.at.y > 0.0));
            }
        }
    }
}
