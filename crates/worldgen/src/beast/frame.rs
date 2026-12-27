//! The bones of the designed beasts that are not people. One layout serves
//! them all: a back of six bones from hips to head, a jaw, two ears, a tail
//! of six, and four limbs of four, of which the front pair may be legs, arms
//! or wings. A beast says where its joints lie in the body it has; a pose
//! says where its feet stand and how its back is bent, and the rest follows
//! from the length of the bones.
//!
//! A pose that says nothing is the beast as it was built.

use super::motion::{Bone, Limb, joint, turned};
use super::{Beast, Part, smooth};
use glam::{Quat, Vec3};

pub const HIPS: usize = 0;
pub const CHEST: usize = 3;
pub const NECK: usize = 4;
pub const HEAD: usize = 5;
pub const JAW: usize = 6;
pub const EAR: usize = 7;
pub const TAIL: usize = 9;
pub const TAILS: usize = 6;
/// The hind pair and then the front pair, the one at negative z first.
pub const LIMB: usize = TAIL + TAILS;
pub const BONES: usize = LIMB + 16;

/// Where the joints of a beast lie.
pub(super) struct Joints {
    /// From the hips to the end of the snout.
    pub(super) back: [Vec3; 7],
    pub(super) jaw: (Vec3, Vec3),
    /// On the side of positive z.
    pub(super) ear: (Vec3, Vec3),
    /// From its root to its tip, and how thick it is there.
    pub(super) tail: [(Vec3, f32); TAILS + 1],
    /// Hind and front on each side: hip, knee, hock, ball and toe-tip.
    pub(super) limbs: [[Vec3; 5]; 4],
    /// How far ahead of its even place each foot was built.
    pub(super) step: [f32; 4],
    pub(super) winged: bool,
    /// Whether its two legs are made to go both at once.
    pub(super) hops: bool,
    /// Whether it has hands that close round something.
    pub(super) hands: bool,
}

/// A row of wing skin: it is stretched from the bones to the line between
/// flank and wing tip, whatever these do, so that it folds with them.
#[derive(Clone, Copy, Debug)]
struct Taut {
    /// The corner on the bones. The two after it hang between it and the rim.
    corner: usize,
    wing: usize,
    /// How far along that line, how far it is drawn in from it, and what is
    /// left over.
    along: f32,
    drawn: f32,
    off: Vec3,
}

/// Three bones a corner hangs on, and how much on each.
type Hang = ([u8; 3], [f32; 3]);

#[derive(Clone, Debug)]
pub struct Frame {
    pub from: [Vec3; BONES],
    pub to: [Vec3; BONES],
    pub(super) thick: [f32; TAILS + 1],
    /// From each joint of the back down to the belly under it.
    pub(super) girth: [f32; 6],
    /// From each joint of the back to the lowest of the trunk under it; and
    /// how far the trunk goes out to a side.
    pub(super) under: [f32; 6],
    pub(super) aside: f32,
    /// The outermost corners about every bone, all ways, and how they hang.
    hull: Vec<(Vec3, Hang)>,
    /// How far to its own side each eye looks, from straight ahead.
    pub eyes: f32,
    /// Which joints keep how far apart, for `heft.rs`.
    pub(super) ties: Vec<(usize, usize, f32, bool)>,
    /// What it weighs and how strong it is, by its own shape.
    pub brawn: super::brawn::Brawn,
    step: [f32; 4],
    pub winged: bool,
    pub hops: bool,
    pub hands: bool,
    /// Whether it has a tail to speak of.
    pub tailed: bool,
    /// Corners of small legs, the limb they go with, and how much.
    oars: Vec<(usize, usize, f32)>,
    /// Which way each knee goes at rest, and out of which face each wing
    /// bone looks up.
    poles: [Vec3; 4],
    face: [Vec3; 2],
    /// Three bones and their shares, for every corner.
    pub hangs: Vec<Hang>,
    /// Where wing skin leaves the flank.
    flank: [Vec3; 2],
    taut: Vec<Taut>,
    /// Corners of cloth, that lies on the ground and not in it.
    cloth: Vec<usize>,
    /// How far each corner of a lid goes to shut the eye.
    lids: Vec<(usize, Vec3)>,
}

/// Where a foot is to be, or a hand.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reach {
    /// From its even place under the body, in metres.
    pub ball: Vec3,
    /// How far the heel is lifted over the ball, and the toes, in radians.
    pub heel: f32,
    pub toes: f32,
    /// How far it is turned towards positive z.
    pub yaw: f32,
    /// How far the knee goes out to its own side.
    pub out: f32,
    /// 0 stands on the ground; 1 goes with the body.
    pub held: f32,
}

/// Which way each bone of a wing goes, and its upper face, as told for the
/// side of positive z and against the chest.
#[derive(Clone, Copy, Debug)]
pub struct Wing {
    pub ways: [Vec3; 4],
    pub face: Vec3,
    /// Where its wrist holds on to something, and how much it does. Then all
    /// its ways are told against the ground, not the chest.
    pub grasp: (Vec3, f32),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// The hips, from where they are at rest.
    pub at: Vec3,
    /// Forward, towards positive z, and leaning that way, for each bone of
    /// the back.
    pub bend: [f32; 6],
    pub turn: [f32; 6],
    pub lean: [f32; 6],
    pub jaw: f32,
    /// Laid back, and turned out, for each ear.
    pub ears: [(f32, f32); 2],
    pub tail_lift: [f32; TAILS],
    pub tail_turn: [f32; TAILS],
    /// How little the tail minds the pitch of the hips: 1 is not at all.
    pub tail_level: f32,
    pub limbs: [Reach; 4],
    pub wings: [Option<Wing>; 2],
    pub shut: f32,
    /// How far it is one ball that rolls, whose tail does not mind the ground.
    pub balled: f32,
    /// How far the hips are turned about the back that rises from them.
    pub twist: f32,
}

impl Pose {
    pub fn to(&self, b: &Pose, t: f32) -> Pose {
        fn all<const N: usize>(a: &[f32; N], b: &[f32; N], t: f32) -> [f32; N] {
            std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
        }
        let one = |a: f32, b: f32| a + (b - a) * t;
        Pose {
            at: self.at.lerp(b.at, t),
            bend: all(&self.bend, &b.bend, t),
            turn: all(&self.turn, &b.turn, t),
            lean: all(&self.lean, &b.lean, t),
            jaw: one(self.jaw, b.jaw),
            ears: std::array::from_fn(|k| {
                let (a, b) = (self.ears[k], b.ears[k]);
                (one(a.0, b.0), one(a.1, b.1))
            }),
            tail_lift: all(&self.tail_lift, &b.tail_lift, t),
            tail_turn: all(&self.tail_turn, &b.tail_turn, t),
            tail_level: one(self.tail_level, b.tail_level),
            limbs: std::array::from_fn(|k| {
                let (a, b) = (&self.limbs[k], &b.limbs[k]);
                Reach {
                    ball: a.ball.lerp(b.ball, t),
                    heel: one(a.heel, b.heel),
                    toes: one(a.toes, b.toes),
                    yaw: one(a.yaw, b.yaw),
                    out: one(a.out, b.out),
                    held: one(a.held, b.held),
                }
            }),
            wings: std::array::from_fn(|k| match (self.wings[k], b.wings[k]) {
                (Some(a), Some(b)) => Some(a.to(&b, t)),
                (a, b) => {
                    if t < 0.5 {
                        a
                    } else {
                        b
                    }
                }
            }),
            shut: one(self.shut, b.shut),
            balled: one(self.balled, b.balled),
            twist: one(self.twist, b.twist),
        }
    }

    /// Of poses at set times, the one at `t`: from each to the next, gently.
    pub fn among(keys: &[(f32, Pose)], t: f32) -> Pose {
        let k = keys.partition_point(|k| k.0 <= t);
        if k == 0 {
            return keys[0].1;
        }
        if k == keys.len() {
            return keys[k - 1].1;
        }
        let (a, b) = (&keys[k - 1], &keys[k]);
        a.1.to(&b.1, smooth(a.0, b.0, t))
    }
}

impl Wing {
    pub fn to(&self, b: &Wing, t: f32) -> Wing {
        let way = |a: Vec3, b: Vec3| a.lerp(b, t).normalize_or(b);
        Wing {
            ways: std::array::from_fn(|k| way(self.ways[k], b.ways[k])),
            face: way(self.face, b.face),
            grasp: (
                if self.grasp.1 > 0.0 {
                    self.grasp.0
                } else {
                    b.grasp.0
                },
                self.grasp.1 + (b.grasp.1 - self.grasp.1) * t,
            ),
        }
    }
}

impl Frame {
    /// Square metres of its two wings spread, trunk and all, and metres from
    /// tip to tip.
    pub(super) fn wings(&self) -> (f32, f32) {
        let arm: f32 = (LIMB + 12..LIMB + 16).map(|b| self.long(b)).sum();
        let root = self.from[LIMB + 12];
        let span = 2.0 * (arm * 0.92 + root.z.abs());
        (0.75 * span * root.distance(self.flank[1]), span)
    }

    /// The corners of wing skin that hang on no bone.
    pub(super) fn skin(&self) -> Vec<usize> {
        let hang = |t: &Taut| [t.corner + 1, t.corner + 2];
        self.taut.iter().flat_map(hang).collect()
    }

    pub(super) fn new(j: &Joints) -> Self {
        let (mut from, mut to) = ([Vec3::ZERO; BONES], [Vec3::ZERO; BONES]);
        for k in 0..=HEAD {
            (from[k], to[k]) = (j.back[k], j.back[k + 1]);
        }
        (from[JAW], to[JAW]) = j.jaw;
        for (k, s) in [-1.0, 1.0].into_iter().enumerate() {
            let side = Vec3::new(1.0, 1.0, s);
            (from[EAR + k], to[EAR + k]) = (j.ear.0 * side, j.ear.1 * side);
        }
        for k in 0..TAILS {
            (from[TAIL + k], to[TAIL + k]) = (j.tail[k].0, j.tail[k + 1].0);
        }
        for (k, limb) in j.limbs.iter().enumerate() {
            for n in 0..4 {
                (from[LIMB + 4 * k + n], to[LIMB + 4 * k + n]) = (limb[n], limb[n + 1]);
            }
        }
        let poles = j.limbs.map(|l| {
            let line = (l[2] - l[0]).normalize();
            let off = l[1] - l[0];
            (off - line * off.dot(line)).normalize_or(Vec3::X)
        });
        // Out of the plane of arm and finger, the side that looks up.
        let face = [2, 3].map(|k: usize| {
            let l = &j.limbs[k];
            let n = (l[4] - l[0]).cross(l[2] - l[1]).normalize_or(Vec3::Y);
            if n.y < 0.0 { -n } else { n }
        });
        Self {
            from,
            to,
            thick: j.tail.map(|t| t.1),
            girth: [0.0; 6],
            under: [0.0; 6],
            aside: 0.0,
            hull: Vec::new(),
            eyes: 0.0,
            ties: Vec::new(),
            brawn: super::brawn::Brawn::default(),
            step: j.step,
            winged: j.winged,
            hops: j.hops,
            hands: j.hands,
            tailed: j.tail[0].0.distance(j.tail[TAILS].0) > 0.15,
            oars: Vec::new(),
            poles,
            face,
            hangs: Vec::new(),
            flank: [Vec3::ZERO; 2],
            taut: Vec::new(),
            lids: Vec::new(),
            cloth: Vec::new(),
        }
    }

    /// The middle of all it weighs, when the bones stand so.
    pub(super) fn middle(&self, bones: &[Bone; BONES]) -> Vec3 {
        let at = |k: usize| bones[k].at + bones[k].turn * (self.to[k] - self.from[k]) * 0.5;
        let on = &self.brawn.on;
        (0..BONES).map(|k| at(k) * on[k]).sum::<Vec3>() / self.brawn.mass.max(1e-6)
    }

    /// How low its hide comes, of the bones that are asked for.
    pub(super) fn lowest(&self, bones: &[Bone; BONES], of: impl Fn(usize) -> bool) -> f32 {
        let put = |k: usize, p: Vec3| bones[k].at + bones[k].turn * (p - self.from[k]);
        let hide = self.hull.iter().filter(|h| of(h.1.0[0] as usize));
        hide.map(|(p, (on, much))| {
            let each = on.iter().zip(much);
            each.map(|(k, much)| put(*k as usize, *p).y * much).sum()
        })
        .fold(f32::MAX, f32::min)
    }

    pub fn long(&self, bone: usize) -> f32 {
        self.from[bone].distance(self.to[bone])
    }

    /// Where a foot stands when the beast stands evenly.
    pub fn even(&self, limb: usize) -> Vec3 {
        self.from[LIMB + 4 * limb + 3] - Vec3::X * self.step[limb]
    }

    /// The pose it was built in.
    pub fn at_rest(&self) -> Pose {
        Pose {
            limbs: self.step.map(|x| Reach {
                ball: Vec3::X * x,
                ..Reach::default()
            }),
            ..Pose::default()
        }
    }

    /// Hangs a corner on the bones that are near it.
    fn hang_on(&mut self, limb: Limb, p: Vec3) {
        let near = |bones: &mut dyn Iterator<Item = usize>, hard: i32| -> Vec<(usize, f32)> {
            bones
                .map(|k| {
                    let (a, b) = (self.from[k], self.to[k]);
                    let t = (p - a).dot(b - a) / (b - a).length_squared().max(1e-9);
                    let far = p.distance(a.lerp(b, t.clamp(0.0, 1.0)));
                    (k, 1.0 / (far + 0.015).powi(hard))
                })
                .collect()
        };
        let (skull, snout) = (self.from[HEAD], self.to[HEAD]);
        let ahead = (p - skull).dot((snout - skull).normalize_or(Vec3::X));
        // Fins and ribs are of the trunk; crowns of the head.
        let limb = match limb {
            Limb::Worn(Part::Webs | Part::Trunk | Part::Breast | Part::Body) => Limb::Trunk,
            Limb::Worn(Part::Crown) => Limb::Head,
            limb => limb,
        };
        // A breast may lie ahead of a skull that is held down, and is not of
        // it for that.
        let of_it = |k: usize| near(&mut std::iter::once(k), 1)[0].1;
        let skull_s = ahead > 0.02 && (0..HEAD).all(|k| of_it(HEAD) > of_it(k));
        let mut on = match limb {
            Limb::Head => vec![(HEAD, 1.0)],
            Limb::Trunk if skull_s => vec![(HEAD, 1.0)],
            Limb::Jaw => vec![(JAW, 1.0)],
            Limb::Ear(k) => vec![(EAR + k, 1.0)],
            Limb::Leg(k) | Limb::Foot(k) => {
                let from = LIMB + 4 * k;
                near(&mut (from..from + 4), 7)
            }
            Limb::Arm(k) | Limb::Hand(k) => {
                let from = LIMB + 8 + 4 * k;
                near(&mut (from..from + 4), 7)
            }
            // Cloth lies over trunk and limbs, and goes with whatever is near.
            Limb::Worn(Part::Skirt | Part::Sash) => {
                let legs = (0..2).flat_map(|k| [LIMB + 4 * k, LIMB + 4 * k + 1]);
                near(&mut (0..CHEST).chain(legs), 4)
            }
            Limb::Worn(_) => {
                let limbs = (0..4).flat_map(|k| [LIMB + 4 * k, LIMB + 4 * k + 1]);
                near(&mut (0..=NECK).chain(limbs), 4)
            }
            _ if !self.tailed => near(&mut (0..=HEAD), 5),
            _ => near(&mut (0..=HEAD).chain(TAIL..TAIL + TAILS), 5),
        };
        on.sort_by(|a, b| b.1.total_cmp(&a.1));
        on.resize(3, (HIPS, 0.0));
        let all: f32 = on.iter().map(|w| w.1).sum();
        self.hangs.push((
            std::array::from_fn(|k| on[k].0 as u8),
            std::array::from_fn(|k| on[k].1 / all),
        ));
    }

    /// Stands the bones into a pose.
    pub fn stand(&self, pose: &Pose) -> [Bone; BONES] {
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
            at: self.from[HIPS] + pose.at,
            turn: twist(HIPS) * Quat::from_rotation_y(pose.twist),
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
        for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let (back, aside) = pose.ears[k];
            out[EAR + k] = Bone {
                at: put(out[HEAD], self.from[HEAD], self.from[EAR + k]),
                turn: out[HEAD].turn
                    * Quat::from_rotation_y(-s * aside)
                    * Quat::from_rotation_z(back),
            };
        }
        self.trail(pose, &mut out);
        for k in 0..4 {
            match pose.wings[k % 2] {
                Some(wing) if self.winged && k >= 2 => self.spread(k, &wing, &mut out),
                _ if self.winged && k >= 2 => self.carried(k, &mut out),
                _ => self.tread(k, &pose.limbs[k], &mut out),
            }
        }
        out
    }

    /// The tail goes on from the hips and does not go into the ground.
    fn trail(&self, pose: &Pose, out: &mut [Bone; BONES]) {
        let hips = out[HIPS];
        let mut at = hips.at + hips.turn * (self.from[TAIL] - self.from[HIPS]);
        let level = Quat::from_rotation_y(-pose.turn[HIPS]);
        let root = hips.turn.slerp(level, pose.tail_level);
        let (mut turn, mut lift) = (0.0, 0.0);
        for k in 0..TAILS {
            let bone = TAIL + k;
            let rest = self.to[bone] - self.from[bone];
            turn += pose.tail_turn[k];
            lift += pose.tail_lift[k];
            let d = root * Quat::from_rotation_y(turn) * Quat::from_rotation_z(-lift) * rest;
            let long = self.long(bone);
            let mut to = at + d.normalize_or(Vec3::NEG_X) * long;
            let least = self.thick[k + 1] * 0.96 - 9.0 * pose.balled;
            if to.y < least {
                let down = (least - at.y).clamp(-long * 0.96, long * 0.96);
                let flat = Vec3::new(d.x, 0.0, d.z).normalize_or(Vec3::NEG_X);
                to = at + flat * (long * long - down * down).sqrt() + Vec3::Y * down;
            }
            let side = |d: Vec3| Vec3::new(d.z, 0.0, -d.x).normalize_or(Vec3::Z);
            out[bone] = Bone {
                at,
                turn: if pose.balled > 0.0 {
                    turned((rest, side(rest)), (to - at, root * side(rest)))
                } else {
                    turned((rest, side(rest)), (to - at, side(to - at)))
                },
            };
            at = to;
        }
    }

    /// What a limb grows from: hips or breast, or, where the hind legs of
    /// what has no waist stand far back, the bone of the tail above them.
    pub(super) fn root(&self, k: usize) -> usize {
        if k >= 2 {
            return CHEST;
        }
        let hip = self.from[LIMB + 4 * k].x;
        let over = |b: &usize| self.to[*b].x <= hip && hip < self.from[*b].x;
        (TAIL + 1..TAIL + TAILS).find(over).unwrap_or(HIPS)
    }

    /// A leg, or an arm: its foot is where it is to be, and the knee goes
    /// where the length of the bones lets it.
    fn tread(&self, k: usize, reach: &Reach, out: &mut [Bone; BONES]) {
        let s = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
        let on = self.root(k);
        let body = out[on];
        let put = |p: Vec3| body.at + body.turn * (p - self.from[on]);
        let [thigh, shank, meta, toes] = [0, 1, 2, 3].map(|n| LIMB + 4 * k + n);
        let hip = put(self.from[thigh]);
        let goal = self.even(k) + reach.ball;
        let ball = goal.lerp(put(goal), reach.held);
        let with = Quat::IDENTITY.slerp(body.turn, reach.held);
        let foot = with * Quat::from_rotation_y(-reach.yaw);
        // A hand that hangs does not hang into the ground, nor its fingers.
        let tip = ball.y + (foot * (self.to[toes] - self.from[toes])).y;
        let deep = (0.03 - tip).max(0.05 - ball.y).max(0.0);
        let ball = ball + Vec3::Y * deep * reach.held;
        let raised = foot * Quat::from_rotation_z(-reach.heel);
        let up = raised * (self.from[meta] - self.from[toes]);
        let pole = foot * self.poles[k] + foot * Vec3::Z * (reach.out * s);
        let long = (self.long(thigh), self.long(shank));
        // What does not stand on anything is never drawn out quite straight.
        let most = (long.0 + long.1) * (1.0 - 0.05 * (4.0 * reach.held).min(1.0));
        let on = hip + (ball + up - hip).clamp_length_max(most);
        let (knee, hock) = joint(hip, on, long, pole);
        let hinge = |line: Vec3, pole: Vec3| line.cross(pole);
        let rest = hinge(self.from[meta] - self.from[thigh], self.poles[k]);
        let now = hinge(hock - hip, pole);
        let of = |b: usize| self.to[b] - self.from[b];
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
            turn: raised,
        };
        out[toes] = Bone {
            at: hock - up,
            turn: foot * Quat::from_rotation_z(reach.toes),
        };
    }

    /// A wing as it was built.
    fn carried(&self, k: usize, out: &mut [Bone; BONES]) {
        let body = out[CHEST];
        let first = LIMB + 4 * k;
        for (bone, from) in out[first..first + 4].iter_mut().zip(&self.from[first..]) {
            *bone = Bone {
                at: body.at + body.turn * (*from - self.from[CHEST]),
                turn: body.turn,
            };
        }
    }

    /// A wing whose bones each go their own way.
    fn spread(&self, k: usize, wing: &Wing, out: &mut [Bone; BONES]) {
        let side = Vec3::new(1.0, 1.0, if k.is_multiple_of(2) { -1.0 } else { 1.0 });
        let body = out[CHEST];
        let first = LIMB + 4 * k;
        let mut at = body.at + body.turn * (self.from[first] - self.from[CHEST]);
        let (on, held) = wing.grasp;
        let against = body.turn.slerp(Quat::IDENTITY, held);
        let mut ways = wing.ways.map(|w| against * (w * side));
        if held > 0.0 {
            // Over an elbow that stands out from what it holds on to.
            let long = (self.long(first), self.long(first + 1));
            let pole = Vec3::new(-0.35, 0.75, 0.60) * side;
            let (elbow, wrist) = joint(at, on, long, pole);
            let arm = [
                (elbow - at).normalize_or_zero(),
                (wrist - elbow).normalize_or_zero(),
            ];
            for (way, arm) in ways.iter_mut().zip(arm) {
                *way = way.lerp(arm, held).normalize_or(arm);
            }
        }
        for (n, way) in ways.into_iter().enumerate() {
            let bone = first + n;
            let rest = self.to[bone] - self.from[bone];
            let face = against * (wing.face * side);
            out[bone] = Bone {
                at,
                turn: turned((rest, self.face[k - 2]), (way, face)),
            };
            at += way * rest.length();
        }
    }

    /// Where every corner of the beast goes, with its eyes so far shut.
    pub fn bent(&self, corners: &[super::Corner], bones: &[Bone; BONES], shut: f32) -> Vec<Vec3> {
        let mut own: Vec<Vec3> = corners.iter().map(|c| c.at).collect();
        for (n, by) in &self.lids {
            own[*n] += *by * shut;
        }
        let put = |k: usize, p: Vec3| bones[k].at + bones[k].turn * (p - self.from[k]);
        let mut out: Vec<Vec3> = own
            .iter()
            .zip(&self.hangs)
            .map(|(p, (on, much))| {
                (0..3)
                    .filter(|k| much[*k] > 0.0)
                    .map(|k| put(on[k] as usize, *p) * much[k])
                    .sum()
            })
            .collect();
        for (n, limb, much) in &self.oars {
            // As far as the foot it goes with is from where that stands.
            let toe = LIMB + 4 * limb + 3;
            let body = bones[HIPS].at + bones[HIPS].turn * (self.from[toe] - self.from[HIPS]);
            out[*n] += (bones[toe].at - body) * *much;
        }
        for n in &self.cloth {
            out[*n].y = out[*n].y.max(0.01);
        }
        for t in &self.taut {
            let last = LIMB + 4 * (t.wing + 2) + 3;
            let (flank, tip) = (put(HIPS, self.flank[t.wing]), put(last, self.to[last]));
            let wide = flank.distance(tip) / self.flank[t.wing].distance(self.to[last]);
            let lead = out[t.corner];
            let line = flank.lerp(tip, t.along);
            let rim = line.lerp(lead, t.drawn) + bones[HIPS].turn * t.off * wide.min(1.0);
            out[t.corner + 1] = lead.lerp(rim, 0.5);
            out[t.corner + 2] = rim;
        }
        out
    }
}

impl Beast {
    /// Lays bones into it. `shut` is the same beast with its eyes shut.
    pub(super) fn framed(mut self, joints: &Joints, shut: &Beast) -> Self {
        let mut frame = Frame::new(joints);
        let mut limbs = self.limbs.iter().peekable();
        let mut limb = Limb::Trunk;
        for (n, c) in self.corners.iter().enumerate() {
            while let Some((_, next)) = limbs.next_if(|l| l.0 <= n) {
                limb = *next;
            }
            if matches!(limb, Limb::Worn(Part::Skirt | Part::Sash)) {
                frame.cloth.push(n);
            }
            frame.hang_on(limb, c.at);
        }
        for (n, (a, b)) in self.corners.iter().zip(&shut.corners).enumerate() {
            if a.at.distance(b.at) > 1e-6 {
                frame.lids.push((n, b.at - a.at));
            }
        }
        for (which, limb, root) in &self.oars {
            for n in which.clone() {
                let much = (1.0 - (self.corners[n].at.y + self.low) / root).clamp(0.0, 1.0);
                frame.oars.push((n, *limb, much));
            }
        }
        for (wing, from) in self.skins.iter().enumerate() {
            let last = LIMB + 4 * (wing + 2) + 3;
            let tip = frame.to[last];
            let flank = self.corners[from.start + 2].at;
            frame.flank[wing] = flank;
            for corner in from.clone().step_by(3) {
                let (lead, rim) = (self.corners[corner].at, self.corners[corner + 2].at);
                let along = (rim - flank).dot(tip - flank) / (tip - flank).length_squared();
                let along = along.clamp(0.0, 1.0);
                let line = flank.lerp(tip, along);
                let to = lead - line;
                let drawn = ((rim - line).dot(to) / to.length_squared().max(1e-6)).clamp(0.0, 0.9);
                frame.taut.push(Taut {
                    corner,
                    wing,
                    along,
                    drawn,
                    off: rim - line.lerp(lead, drawn),
                });
            }
        }
        // How thick the trunk is under each joint of the back: most of what
        // hangs on it is no further below it than that.
        for k in 0..6 {
            let mut below: Vec<f32> = (self.corners.iter().zip(&frame.hangs))
                .filter(|(_, (on, much))| on[0] as usize == k && much[0] > 0.4)
                .map(|(c, _)| frame.from[k].y.max(frame.to[k].y) - c.at.y)
                .filter(|d| *d > 0.0)
                .collect();
            below.sort_by(f32::total_cmp);
            frame.girth[k] = below.get(below.len() * 7 / 10).copied().unwrap_or(0.08);
        }
        // And the lowest of it, for when it lies down.
        for (c, (on, much)) in self.corners.iter().zip(&frame.hangs) {
            let k = on[0] as usize;
            if k < HEAD && much[0] > 0.5 {
                frame.under[k] = frame.under[k].max(frame.from[k].y - c.at.y);
                if k < NECK {
                    frame.aside = frame.aside.max(c.at.z.abs());
                }
            }
        }
        for bone in 0..BONES {
            let own: Vec<(Vec3, Hang)> = (self.corners.iter().zip(&frame.hangs))
                .filter(|(_, (on, _))| on[0] as usize == bone)
                .map(|(c, hangs)| (c.at, *hangs))
                .collect();
            for n in 0..26 {
                let n = if n < 13 { n } else { n + 1 };
                let way = Vec3::new((n % 3) as f32, (n / 3 % 3) as f32, (n / 9) as f32) - 1.0;
                let far = |p: &(Vec3, _)| p.0.dot(way);
                if let Some(p) = own.iter().max_by(|a, b| far(a).total_cmp(&far(b)))
                    && !frame.hull.contains(p)
                {
                    frame.hull.push(*p);
                }
            }
        }
        // Where the balls of its eyes look, on the side of positive z.
        let looks: Vec3 = self
            .triangles
            .chunks_exact(3)
            .map(|t| [0, 1, 2].map(|k| &self.corners[t[k] as usize]))
            .filter(|t| {
                t.iter().all(|c| {
                    matches!(c.hide, super::Hide::Eye | super::Hide::Globe) && c.at.z > 0.0
                })
            })
            .map(|[a, b, c]| {
                let n = (b.at - a.at).cross(c.at - a.at);
                if n.z < 0.0 { -n } else { n }
            })
            .sum();
        frame.eyes = looks.z.atan2(looks.x).max(0.0);
        frame.ties = super::heft::ties(&frame);
        frame.brawn = super::brawn::Brawn::of(&self, &frame);
        self.frame = Some(frame);
        self
    }

    /// The floor of a mouth that can be opened, between the rims of its
    /// lower jaw, as `shut_jaw` tells them.
    fn mouth(&mut self, rows: &[(f32, f32, f32, f32)], ink: Vec3) {
        let mut last: Vec<u32> = Vec::new();
        for (x, y, wide, deep) in rows {
            let row = [-1.0f32, 0.0, 1.0].map(|s| {
                let down = if s == 0.0 { 0.45 * deep } else { 0.004 };
                let tint = if s == 0.0 { ink } else { ink * 0.5 };
                self.bare(Vec3::new(*x, y - down, wide * 0.98 * s), tint)
            });
            if !last.is_empty() {
                self.join(&last, &row);
            }
            last = row.to_vec();
        }
    }

    /// The jaw of a mouth that opens: `shut_jaw`, and what is in it.
    pub(super) fn opening_jaw(
        &mut self,
        rows: &[(f32, f32, f32, f32)],
        hide: super::Hide,
        ink: (Vec3, Vec3),
        within: Vec3,
    ) {
        self.limb_is(Limb::Jaw);
        self.shut_jaw(rows, hide, ink);
        self.mouth(rows, within);
        self.limb_is(Limb::Head);
    }
}
