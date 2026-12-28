//! Skeletons for the bodies that were made without one: five hybrids, the
//! people and the lizard people. Each says only where its joints lie in the
//! body it has. How heavy it is, how strong, how far a joint gives and how
//! it goes then follow as they do for all others.

use super::frame::{Joints, TAILS};
use super::human::Human;
use super::motion::{self, Limb};
use super::upright::Upright;
use super::{Beast, Rib};
use glam::Vec3;
use std::array::from_fn;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A place on a spine, and how thick it is there.
fn cut(spine: &[Rib], at: f32) -> (Vec3, f32) {
    let k = (at as usize).min(spine.len() - 2);
    let (a, b, t) = (&spine[k], &spine[k + 1], at - k as f32);
    let mid = v(a.0, a.1, a.2).lerp(v(b.0, b.1, b.2), t);
    (mid, a.5 + (b.5 - a.5) * t)
}

/// A limb and its mirror.
fn pair(limb: [Vec3; 5]) -> [[Vec3; 5]; 2] {
    [-1.0f32, 1.0].map(|s| limb.map(|p| p * v(1.0, 1.0, s)))
}

/// Joints along a spine that goes from the tip of the tail to the snout.
struct Laid<'a> {
    spine: &'a [Rib],
    back: [f32; 7],
    tail: [f32; TAILS + 1],
    jaw: (Vec3, Vec3),
    ear: (Vec3, Vec3),
    hind: [Vec3; 5],
    fore: [Vec3; 5],
}

impl Laid<'_> {
    fn joints(self) -> Joints {
        let [a, b] = pair(self.hind);
        let [c, d] = pair(self.fore);
        Joints {
            back: self.back.map(|k| cut(self.spine, k).0),
            jaw: self.jaw,
            ear: self.ear,
            tail: self.tail.map(|k| cut(self.spine, k)),
            limbs: [a, b, c, d],
            step: [0.0; 4],
            winged: false,
            hops: false,
            hands: false,
        }
    }
}

/// Limbs that are in the body and are not seen: shut wings, mostly.
fn hidden(at: Vec3) -> [Vec3; 5] {
    from_fn(|k| at + v(0.02, -0.02, 0.0) * k as f32)
}

impl Joints {
    /// The same, lower by so much and so much larger.
    fn set(mut self, low: f32, size: f32) -> Self {
        let set = |p: &mut Vec3| *p = (*p - Vec3::Y * low) * size;
        self.back.iter_mut().for_each(set);
        for p in [
            &mut self.jaw.0,
            &mut self.jaw.1,
            &mut self.ear.0,
            &mut self.ear.1,
        ] {
            set(p);
        }
        for (p, thick) in &mut self.tail {
            set(p);
            *thick *= size;
        }
        self.limbs.iter_mut().flatten().for_each(set);
        self.step.iter_mut().for_each(|s| *s *= size);
        self
    }
}

impl Beast {
    /// Made twice, with its eyes open and shut, and laid on its bones.
    fn boned(make: impl Fn(f32) -> Beast, joints: Joints) -> Self {
        let (open, shut) = (make(0.0), make(1.0));
        let joints = joints.set(open.low, 1.0);
        open.framed(&joints, &shut)
    }

    pub fn cliff_squatter(crunched: bool) -> Self {
        let joints = Laid {
            spine: &super::squatter::SPINE,
            back: [8.2, 9.85, 11.4, 13.0, 14.4, 15.6, 23.0],
            tail: [7.5, 6.3, 5.1, 3.9, 2.7, 1.5, 0.1],
            jaw: (v(0.270, 0.215, 0.0), v(0.600, 0.200, 0.0)),
            ear: (v(0.30, 0.36, 0.10), v(0.28, 0.39, 0.10)),
            hind: [
                v(-0.330, 0.128, 0.155),
                v(-0.150, 0.188, 0.430),
                v(-0.290, 0.070, 0.465),
                v(-0.350, 0.034, 0.475),
                v(-0.390, 0.020, 0.570),
            ],
            fore: [
                v(0.170, 0.210, 0.215),
                v(0.150, 0.222, 0.450),
                v(0.270, 0.080, 0.468),
                v(0.315, 0.036, 0.448),
                v(0.405, 0.020, 0.476),
            ],
        };
        Self::boned(|shut| Self::squatter_made(crunched, shut), joints.joints())
    }

    pub fn bog_horse(crunched: bool) -> Self {
        let joints = Laid {
            spine: &super::bog::SPINE,
            back: [9.3, 11.0, 13.0, 14.6, 16.4, 20.4, 27.6],
            tail: [8.4, 7.0, 6.0, 5.0, 4.0, 2.6, 0.2],
            jaw: (v(1.060, 1.300, 0.0), v(1.525, 0.985, 0.0)),
            ear: (v(0.98, 1.54, 0.08), v(0.96, 1.58, 0.09)),
            hind: [
                v(-0.800, 1.120, 0.140),
                v(-0.690, 0.790, 0.250),
                v(-0.870, 0.530, 0.248),
                v(-0.765, 0.066, 0.246),
                v(-0.620, 0.024, 0.246),
            ],
            fore: [
                v(0.345, 1.130, 0.180),
                v(0.415, 0.560, 0.248),
                v(0.405, 0.180, 0.244),
                v(0.440, 0.060, 0.244),
                v(0.585, 0.024, 0.244),
            ],
        };
        Self::boned(|shut| Self::bog_made(crunched, shut), joints.joints())
    }

    pub fn condor(crunched: bool) -> Self {
        let [c, d] = pair(hidden(v(0.23, 0.95, 0.12)));
        let [a, b] = pair([
            v(0.030, 0.670, 0.100),
            v(0.105, 0.500, 0.148),
            v(-0.014, 0.298, 0.148),
            v(0.080, 0.038, 0.152),
            v(0.236, 0.026, 0.153),
        ]);
        let tail = |k: f32| v(-0.430, 0.548, 0.0) + v(-0.395, -0.205, 0.0) * k / TAILS as f32;
        let joints = Joints {
            back: [1.9, 3.6, 5.2, 6.7, 8.2, 10.6, 15.6].map(|k| cut(&super::condor::SPINE, k).0),
            jaw: (v(0.600, 1.112, 0.0), v(0.815, 1.010, 0.0)),
            ear: (v(0.56, 1.20, 0.07), v(0.54, 1.22, 0.07)),
            tail: from_fn(|k| (tail(k as f32), 0.018)),
            limbs: [a, b, c, d],
            step: [0.0; 4],
            winged: false,
            hops: true,
            hands: false,
        };
        Self::boned(|shut| Self::condor_made(crunched, shut), joints)
    }

    pub fn silverleap(crunched: bool) -> Self {
        let joints = Laid {
            spine: &super::silverleap::SPINE,
            back: [7.6, 8.8, 10.2, 11.7, 13.4, 15.6, 24.0],
            tail: [6.9, 5.8, 4.7, 3.6, 2.4, 1.3, 0.1],
            jaw: (v(0.760, 1.540, 0.0), v(1.100, 1.420, 0.0)),
            ear: (v(0.800, 1.800, 0.100), v(0.750, 2.120, 0.190)),
            hind: [
                v(-0.460, 0.730, 0.220),
                v(-0.060, 0.410, 0.327),
                v(-0.550, 0.100, 0.312),
                v(-0.060, 0.050, 0.330),
                v(0.160, 0.030, 0.334),
            ],
            fore: [
                v(0.330, 1.400, 0.380),
                v(0.370, 0.780, 0.585),
                v(0.650, 0.150, 0.500),
                v(0.700, 0.072, 0.496),
                v(0.772, 0.030, 0.495),
            ],
        };
        Self::boned(
            |shut| Self::silverleap_made(crunched, shut),
            joints.joints(),
        )
    }

    /// Walking, or rolled up as it was drawn so; rolled it has no bones.
    pub fn rollback(crunched: bool, rolled: bool) -> Self {
        if rolled {
            return Self::rollback_made(crunched, true, 0.0);
        }
        // The bones run along the middle of the shell, so that it can close.
        let on = |t: f32| super::rollback::line(t, false).0;
        let [a, b] = pair([
            v(-0.410, 0.185, 0.130),
            v(-0.420, 0.165, 0.210),
            v(-0.440, 0.075, 0.245),
            v(-0.422, 0.014, 0.230),
            v(-0.380, 0.008, 0.245),
        ]);
        let [c, d] = pair([
            v(0.260, 0.215, 0.130),
            v(0.330, 0.165, 0.235),
            v(0.410, 0.075, 0.245),
            v(0.450, 0.046, 0.235),
            v(0.570, 0.020, 0.250),
        ]);
        let joints = Joints {
            back: [0.42f32, 0.50, 0.58, 0.66, 0.74, 0.82, 0.985].map(on),
            jaw: (v(0.50, 0.17, 0.0), v(0.70, 0.08, 0.0)),
            ear: (v(0.455, 0.190, 0.105), v(0.400, 0.165, 0.250)),
            tail: [0.40f32, 0.34, 0.28, 0.22, 0.16, 0.10, 0.02].map(|t| (on(t), 0.10)),
            limbs: [a, b, c, d],
            step: [0.0; 4],
            winged: false,
            hops: false,
            hands: false,
        };
        Self::boned(|shut| Self::rollback_made(crunched, false, shut), joints)
    }

    /// A person, on their bones. They are as strong as the body under the
    /// clothes, and weigh what people weigh.
    pub fn boned_human(kind: &Human) -> Self {
        let size = kind.size();
        let [shoulder, elbow, wrist, knuckles] = kind.arm_joints();
        let [hip, knee, ankle] = kind.leg_joints();
        let [a, b] = pair([
            hip,
            knee,
            ankle,
            v(ankle.x + 0.110, 0.024, ankle.z + 0.004),
            v(ankle.x + 0.180, 0.012, ankle.z + 0.006),
        ]);
        let [c, d] = pair([
            shoulder,
            elbow,
            wrist,
            knuckles,
            knuckles + (knuckles - wrist),
        ]);
        let joints = Joints {
            back: [
                v(-0.020, 0.950, 0.0),
                v(-0.018, 1.080, 0.0),
                v(-0.026, 1.210, 0.0),
                v(-0.034, 1.330, 0.0),
                v(-0.026, 1.470, 0.0),
                v(-0.002, 1.575, 0.0),
                v(0.012, 1.740, 0.0),
            ],
            jaw: (v(0.020, 1.600, 0.0), v(0.085, 1.560, 0.0)),
            ear: (v(0.0, 1.64, 0.07), v(-0.01, 1.66, 0.08)),
            tail: from_fn(|k| (v(-0.09 - 0.004 * k as f32, 0.93, 0.0), 0.01)),
            limbs: [a, b, c, d],
            step: [0.0; 4],
            winged: false,
            hops: false,
            hands: true,
        }
        .set(0.0, size);
        let own = Beast::person(kind, 0.0).framed(&joints, &Beast::person(kind, 1.0));
        let bare = Beast::unclad(kind);
        let bare = {
            let same = bare.clone();
            bare.framed(&joints, &same)
        };
        let mut own = own;
        if let (Some(frame), Some(bare)) = (&mut own.frame, bare.frame) {
            frame.brawn = bare.brawn.weighing(kind.weight());
        }
        own
    }

    /// One of the lizard people. Its clothes go on hanging as they did, on
    /// the bones it had (`motion.rs`); all else is as it is for the others.
    pub fn boned_upright(kind: &Upright, crunched: bool) -> Self {
        let open = Beast::upright(kind, crunched);
        let shut = Beast::upright(&Upright { shut: 1.0, ..*kind }, crunched);
        let rig = open.rig.as_ref().expect("it has bones");
        let limb = |from: usize| -> [Vec3; 5] {
            from_fn(|k| {
                if k < 4 {
                    rig.from[from + k]
                } else {
                    rig.to[from + 3]
                }
            })
        };
        let (legs, arms) = (motion::LEG, motion::UPPER_ARM);
        let feet = [legs + 3, legs + 7].map(|k| rig.from[k].x);
        let mid = 0.5 * (feet[0] + feet[1]);
        let head = rig.from[motion::HEAD];
        let joints = Joints {
            back: from_fn(|k| {
                if k < 6 {
                    rig.from[k]
                } else {
                    rig.to[motion::HEAD]
                }
            }),
            jaw: (rig.from[motion::JAW], rig.to[motion::JAW]),
            ear: (head + v(0.02, 0.06, 0.08), head + v(0.0, 0.08, 0.10)),
            tail: from_fn(|k| (rig.from[motion::TAIL + k], rig.tail[k])),
            limbs: [limb(legs), limb(legs + 4), limb(arms), limb(arms + 4)],
            step: [feet[0] - mid, feet[1] - mid, 0.0, 0.0],
            winged: false,
            hops: false,
            hands: true,
        };
        open.framed(&joints, &shut)
    }

    pub(super) fn limb_of(&mut self, hind: bool, s: f32) {
        let side = usize::from(s > 0.0);
        self.limb_is(if hind {
            Limb::Leg(side)
        } else {
            Limb::Arm(side)
        });
    }
}
