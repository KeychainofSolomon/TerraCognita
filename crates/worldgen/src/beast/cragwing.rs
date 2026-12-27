//! The cragwing: a nuthatch as large as a dog, that a pteranodon looks out
//! of. The nuthatch's are the plump body without a neck to speak of, slate
//! above and rust below, the black stroke through the eye, the stub of a
//! tail, and feet that hold on to a wall of rock with the head down. The
//! pteranodon's are the crest, the bill, and wings of skin on one long
//! finger, with three small ones left over to climb with.

use super::frame::Joints;
use super::motion::Limb;
use super::{Beast, DARK, Hide, Look, MUD, Rib, lot, smooth};
use glam::Vec3;

const SLATE: Vec3 = Vec3::new(0.066, 0.092, 0.125);
const INK: Vec3 = Vec3::new(0.013, 0.014, 0.017);
const CHEEK: Vec3 = Vec3::new(0.420, 0.390, 0.330);
const BUFF: Vec3 = Vec3::new(0.350, 0.195, 0.080);
const CHESTNUT: Vec3 = Vec3::new(0.205, 0.068, 0.024);
const HORN: Vec3 = Vec3::new(0.085, 0.080, 0.074);
const LEG: Vec3 = Vec3::new(0.150, 0.104, 0.052);
const WING: (Vec3, Vec3) = (
    Vec3::new(0.150, 0.066, 0.040),
    Vec3::new(0.056, 0.036, 0.036),
);

/// From the tail to the tip of the bill.
const SPINE: [Rib; 23] = [
    (-0.700, 0.560, 0.000, 0.110, 0.010, 0.012, 0.0),
    (-0.610, 0.575, 0.000, 0.105, 0.016, 0.020, 0.0),
    (-0.510, 0.594, 0.000, 0.094, 0.036, 0.050, 0.0),
    (-0.410, 0.614, 0.000, 0.120, 0.080, 0.106, 0.0),
    (-0.290, 0.640, 0.000, 0.172, 0.130, 0.164, 0.0),
    (-0.150, 0.672, 0.000, 0.212, 0.164, 0.206, 0.0),
    (0.000, 0.710, 0.000, 0.228, 0.178, 0.224, 0.0),
    (0.140, 0.755, 0.000, 0.222, 0.176, 0.220, 0.0),
    (0.260, 0.810, 0.000, 0.202, 0.164, 0.200, 0.0),
    (0.360, 0.875, 0.000, 0.176, 0.150, 0.172, 0.0),
    (0.440, 0.945, 0.000, 0.158, 0.140, 0.146, 0.0),
    (0.510, 1.005, 0.000, 0.154, 0.134, 0.112, 0.1),
    (0.580, 1.040, 0.000, 0.146, 0.124, 0.066, 0.3),
    (0.650, 1.048, 0.000, 0.126, 0.104, 0.044, 0.5),
    (0.715, 1.038, 0.000, 0.094, 0.078, 0.034, 0.5),
    (0.770, 1.022, 0.000, 0.066, 0.058, 0.028, 0.3),
    (0.860, 0.996, 0.000, 0.050, 0.046, 0.022, 0.2),
    (0.990, 0.960, 0.000, 0.040, 0.038, 0.018, 0.2),
    (1.130, 0.922, 0.000, 0.031, 0.030, 0.014, 0.2),
    (1.270, 0.886, 0.000, 0.022, 0.022, 0.011, 0.1),
    (1.390, 0.856, 0.000, 0.013, 0.014, 0.008, 0.0),
    (1.460, 0.838, 0.000, 0.006, 0.007, 0.005, 0.0),
    (1.480, 0.832, 0.000, 0.002, 0.002, 0.002, 0.0),
];
const MOUTH: Vec3 = Vec3::new(0.150, 0.040, 0.034);
const SKULL: usize = 12;
const BILL: usize = 15;

/// Where its bones lie in it.
fn joints() -> Joints {
    let v = Vec3::new;
    let leg = |s: f32| {
        let step = 0.06 * s;
        [
            v(-0.070, 0.550, 0.140 * s),
            v(0.012 + 0.5 * step, 0.385, 0.170 * s),
            v(-0.135 + step, 0.165, 0.176 * s),
            v(-0.040 + step, 0.034, 0.175 * s),
            v(0.120 + step, 0.015, 0.178 * s),
        ]
    };
    let wing = |s: f32| {
        let up = 0.05 * s;
        [
            v(0.235, 0.865, 0.150 * s),
            v(0.010, 1.030 + 0.3 * up, 0.430 * s),
            v(0.250, 1.215 + 0.7 * up, 0.730 * s),
            v(0.130, 1.450 + up, 1.130 * s),
            v(-0.560, 1.650 + 0.8 * up, 1.840 * s),
        ]
    };
    Joints {
        back: [
            v(-0.330, 0.635, 0.0),
            v(-0.130, 0.680, 0.0),
            v(0.060, 0.730, 0.0),
            v(0.230, 0.800, 0.0),
            v(0.370, 0.890, 0.0),
            v(0.510, 1.005, 0.0),
            v(1.480, 0.832, 0.0),
        ],
        jaw: (v(0.590, 0.985, 0.0), v(1.370, 0.810, 0.0)),
        ear: (v(0.600, 1.100, 0.0), v(0.540, 1.200, 0.0)),
        tail: std::array::from_fn(|k| {
            let t = k as f32 / 6.0;
            (v(-0.440 - 0.380 * t, 0.610 - 0.060 * t, 0.0), 0.030)
        }),
        limbs: [leg(-1.0), leg(1.0), wing(-1.0), wing(1.0)],
        step: [-0.06, 0.06, 0.0, 0.0],
        winged: true,
        hops: true,
        hands: false,
    }
}

impl Beast {
    /// Bill, crest, eyes and the tufts at the root of the bill.
    fn crested(&mut self, shut: f32) {
        // The lower bill, a little open.
        self.opening_jaw(
            &[
                (0.560, 0.985, 0.136, 0.070),
                (0.640, 1.004, 0.112, 0.060),
                (0.710, 1.000, 0.080, 0.044),
                (0.760, 0.988, 0.058, 0.034),
                (0.860, 0.952, 0.044, 0.026),
                (1.000, 0.910, 0.034, 0.021),
                (1.150, 0.866, 0.025, 0.016),
                (1.290, 0.828, 0.015, 0.010),
                (1.370, 0.810, 0.003, 0.003),
            ],
            Hide::Horn,
            (HORN * 0.9, HORN * 1.5),
            MOUTH,
        );
        self.limb_is(Limb::Jaw);
        self.limb(
            &[
                (Vec3::new(0.760, 0.984, 0.0), 0.014),
                (Vec3::new(0.940, 0.936, 0.0), 0.012),
                (Vec3::new(1.080, 0.898, 0.0), 0.0),
            ],
            6,
            Hide::Bare,
            (Vec3::new(0.12, 0.03, 0.028), Vec3::new(0.22, 0.06, 0.05)),
            None,
        );
        self.limb_is(Limb::Head);
        // The crest: a blade of bone, thin as a hand on edge.
        let from = self.corners.len();
        self.limb(
            &[
                (Vec3::new(0.740, 1.062, 0.0), 0.026),
                (Vec3::new(0.620, 1.112, 0.0), 0.072),
                (Vec3::new(0.460, 1.232, 0.0), 0.086),
                (Vec3::new(0.300, 1.338, 0.0), 0.072),
                (Vec3::new(0.140, 1.436, 0.0), 0.046),
                (Vec3::new(0.010, 1.500, 0.0), 0.010),
            ],
            10,
            Hide::Horn,
            (HORN, CHESTNUT * 1.5),
            None,
        );
        for c in &mut self.corners[from..] {
            c.at.z *= 0.30;
            // Banded, and brightest at its end.
            let band = 0.5 + 0.5 * ((c.at.x - c.at.y) * 46.0).sin();
            c.tint = c.tint.lerp(INK * 2.0, 0.45 * band);
        }
        for s in [-1.0f32, 1.0] {
            self.limb_is(Limb::Head);
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            let look = Look {
                iris: Vec3::new(0.170, 0.050, 0.014),
                wide: 0.98,
                sallow: 0.0,
                lids: INK * 1.4,
            };
            let from = self.corners.len();
            self.turned_eye(at(0.662, 1.066, 0.112), 0.030, s, (shut, 0.14), look);
            for c in &mut self.corners[from..] {
                // Round of pupil, as birds are.
                c.on_marks[2] = 1.0;
            }
            self.tube(
                &[
                    (at(0.735, 1.076, 0.076), 0.004),
                    (at(0.690, 1.098, 0.102), 0.014),
                    (at(0.620, 1.104, 0.124), 0.015),
                    (at(0.540, 1.094, 0.142), 0.003),
                ],
                8,
                Hide::Plume,
                (CHEEK * 0.9, CHEEK * 0.8),
            );
            // Bristles over the nostrils.
            for n in 0..4 {
                let own = |salt: u64| lot(n, salt) - 0.5;
                let root = at(0.745, 1.040 + 0.016 * own(191), 0.050);
                let way = at(0.95, -0.10 + 0.25 * own(192), 0.22).normalize();
                self.quill(root, way, 0.085, 0.007, Hide::Plume, (INK * 1.5, INK * 2.5));
            }
            self.limb_is(Limb::Trunk);
            // Loose feathers behind the cheek and down the breast.
            for n in 0..14 {
                let own = |salt: u64| lot(n + 31, salt) - 0.5;
                let (row, t) = (n / 5, (n % 5) as f32 / 4.0);
                let cut = 11.2 - 1.15 * row as f32 + 0.3 * own(193);
                let turn = 0.35 - 1.65 * t + 0.2 * own(194);
                let to = (turn.cos() * s, turn.sin());
                let (root, along, out) = Self::on(&SPINE, cut, to);
                let way = (out * 0.36 - along).normalize();
                let low = smooth(0.1, -0.5, turn.sin());
                let high = smooth(0.25, 0.6, turn.sin());
                let tint = CHEEK
                    .lerp(BUFF, low * smooth(11.5, 9.5, cut))
                    .lerp(SLATE, high);
                self.quill(
                    root - out * 0.010,
                    way,
                    0.098 + 0.03 * own(195),
                    0.032,
                    Hide::Plume,
                    (tint * 0.78, tint * 1.1),
                );
            }
        }
    }

    /// A wing: arm, three fingers with claws, the fourth as long as all the
    /// rest, and the skin between it and the hip.
    fn wing(&mut self, s: f32) {
        self.limb_is(Limb::Arm(usize::from(s > 0.0)));
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
        // One a little higher than the other.
        let up = 0.05 * s;
        let shoulder = at(0.235, 0.865, 0.150);
        let elbow = at(0.010, 1.030 + 0.3 * up, 0.430);
        let wrist = at(0.250, 1.215 + 0.7 * up, 0.730);
        let one = at(0.130, 1.450 + up, 1.130);
        let two = at(-0.130, 1.600 + up, 1.500);
        let tip = at(-0.560, 1.650 + 0.8 * up, 1.840);
        self.limb(
            &[
                (at(0.225, 0.820, 0.080), 0.050),
                (shoulder, 0.092),
                (shoulder.lerp(elbow, 0.40), 0.078),
                (shoulder.lerp(elbow, 0.80), 0.052),
                (elbow, 0.048),
                (elbow.lerp(wrist, 0.25), 0.052),
                (elbow.lerp(wrist, 0.65), 0.038),
                (wrist, 0.036),
            ],
            10,
            Hide::Plume,
            (SLATE, SLATE * 0.85),
            Some((0.0, 1.0)),
        );
        self.limb(
            &[
                (wrist, 0.034),
                (wrist.lerp(one, 0.5), 0.023),
                (one, 0.027),
                (one.lerp(two, 0.5), 0.017),
                (two, 0.020),
                (two.lerp(tip, 0.5), 0.011),
                (tip, 0.003),
            ],
            8,
            Hide::Cracks,
            (LEG * 0.7, HORN * 0.9),
            None,
        );
        for n in 0..3 {
            let f = n as f32 - 1.0;
            let way = at(0.92, 0.10 - 0.22 * f, 0.30 + 0.12 * f).normalize();
            let root = wrist + at(0.015, -0.010 * f, 0.0);
            let end = root + way * 0.082;
            self.limb(
                &[(root, 0.016), (root.lerp(end, 0.5), 0.014), (end, 0.011)],
                6,
                Hide::Bands,
                (LEG, LEG * 0.8),
                None,
            );
            let down = (Vec3::NEG_Y + way * 0.2).normalize();
            self.claw(end, (way + down * 0.5).normalize(), down, 0.0105, 0.066);
        }
        // From the leading edge to the trailing one, which hangs from the
        // ankle to the end of the finger.
        let rays = [
            (shoulder + at(0.0, -0.030, 0.0), at(-0.300, 0.610, 0.150)),
            (shoulder.lerp(elbow, 0.55), at(-0.370, 0.660, 0.330)),
            (elbow, at(-0.440, 0.760, 0.540)),
            (elbow.lerp(wrist, 0.55), at(-0.470, 0.900, 0.780)),
            (wrist, at(-0.500, 1.060, 1.010)),
            (one, at(-0.545, 1.290, 1.310)),
            (two, at(-0.585, 1.490, 1.590)),
            (tip, tip + at(-0.020, -0.010, 0.006)),
        ];
        let from = self.corners.len();
        self.web(&rays, 0.13, Vec3::NEG_Y * 0.018, WING, false);
        self.skins.push(from..self.corners.len());
        // And a small one before the elbow.
        let fore = [
            (
                shoulder + at(0.030, 0.0, 0.0),
                shoulder + at(0.060, 0.010, 0.030),
            ),
            (
                shoulder.lerp(elbow, 0.6),
                at(0.255, 1.030 + 0.5 * up, 0.420),
            ),
            (elbow.lerp(wrist, 0.5), at(0.270, 1.140 + 0.6 * up, 0.600)),
            (wrist, wrist + at(0.006, 0.002, 0.0)),
        ];
        self.web(&fore, 0.05, Vec3::ZERO, (WING.0 * 0.9, WING.1), false);
        // Coverts lie over the root of the wing.
        for n in 0..9 {
            let own = |salt: u64| lot(n, salt) - 0.5;
            let t = n as f32 / 8.0;
            let root = shoulder.lerp(elbow, 0.12 + 0.95 * t) + Vec3::Y * 0.030;
            let way = at(-0.95, -0.22 + 0.1 * own(201), 0.16).normalize();
            let tint = SLATE * (0.9 + 0.3 * own(202));
            let long = 0.215 - 0.075 * t + 0.03 * own(203);
            self.quill(root, way, long, 0.036, Hide::Plume, (tint, tint * 0.62));
        }
    }

    /// The cragwing, in metres, on the ground with its wings half raised, its
    /// bill towards x.
    pub fn cragwing(crunched: bool) -> Self {
        Self::climber(crunched, 0.0).framed(&joints(), &Self::climber(crunched, 1.0))
    }

    fn climber(crunched: bool, shut: f32) -> Self {
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        let sides = if crunched { (9, 5) } else { (15, 7) };
        b.mantle(&SPINE, (0.18, 0.82), sides.0, |k, s| {
            if k >= BILL {
                return (Hide::Horn, HORN * (0.7 + 0.5 * smooth(0.9, 0.0, s)), 0.0);
            }
            // Slate over the crown and the back; a black stroke from the bill
            // through the eye to the shoulder; below that white, then rust.
            let head = smooth(8.5, 10.0, k as f32);
            let below = CHEEK.lerp(BUFF, 1.0 - head * 0.9);
            let tint = below.lerp(SLATE, smooth(-0.10, 0.25, s));
            let stroke =
                smooth(-0.30, -0.02, s) * smooth(0.40, 0.14, s) * smooth(6.5, 8.5, k as f32);
            let tail = smooth(3.0, 1.0, k as f32);
            (Hide::Plume, tint.lerp(INK, stroke.max(0.55 * tail)), 0.0)
        });
        b.mantle(&SPINE, (-0.18, 0.18), sides.1, |k, s| {
            if k >= SKULL {
                return (Hide::Bare, DARK * 0.8, 0.0);
            }
            let throat = smooth(8.0, 10.5, k as f32);
            let vent = smooth(6.5, 3.5, k as f32);
            let tint = BUFF.lerp(CHEEK, throat).lerp(CHESTNUT, vent);
            (Hide::Plume, tint * (0.92 + 0.1 * s.abs()), 0.0)
        });
        b.crested(shut);
        b.limb_is(Limb::Trunk);
        // Tail feathers: short, broad, with white corners.
        for n in 0..7 {
            let f = n as f32 / 6.0 * 2.0 - 1.0;
            let root = Vec3::new(-0.520, 0.612, 0.070 * f);
            let way = Vec3::new(-0.96, -0.16, 0.34 * f).normalize();
            let end = SLATE.lerp(CHEEK, 0.7 * smooth(0.55, 1.0, f.abs()));
            b.quill(
                root,
                way,
                0.300 - 0.04 * f.abs(),
                0.030,
                Hide::Plume,
                (INK * 2.5, end),
            );
        }
        for s in [-1.0f32, 1.0] {
            b.wing(s);
            b.limb_is(Limb::Leg(usize::from(s > 0.0)));
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            let step = 0.06 * s;
            let foot = at(-0.040 + step, 0.034, 0.175);
            b.limb(
                &[
                    (at(-0.120, 0.640, 0.080), 0.050),
                    (at(-0.090, 0.560, 0.130), 0.112),
                    (at(-0.020 + 0.3 * step, 0.450, 0.160), 0.092),
                    (at(0.010 + 0.5 * step, 0.370, 0.170), 0.058),
                ],
                10,
                Hide::Plume,
                (BUFF, CHESTNUT * 1.1),
                Some((0.0, 1.0)),
            );
            b.limb(
                &[
                    (at(0.012 + 0.5 * step, 0.390, 0.170), 0.034),
                    (at(-0.060 + 0.7 * step, 0.270, 0.174), 0.029),
                    (at(-0.135 + step, 0.165, 0.176), 0.031),
                    (at(-0.090 + step, 0.090, 0.176), 0.024),
                    (foot, 0.032),
                ],
                9,
                Hide::Bands,
                (LEG, LEG * 0.9),
                None,
            );
            for (turn, long, half) in [
                (-0.42f32, 0.125f32, 0.0175f32),
                (0.02, 0.165, 0.0190),
                (0.48, 0.130, 0.0175),
                (3.05, 0.135, 0.0205),
            ] {
                let turn = turn * s;
                let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                let root = foot + out * 0.016 - Vec3::Y * 0.006;
                let end = root + out * long - Vec3::Y * 0.014;
                b.limb(
                    &[
                        (root, half),
                        (root.lerp(end, 0.5) + Vec3::Y * 0.016, half * 0.95),
                        (end, half * 0.75),
                    ],
                    8,
                    Hide::Bands,
                    (LEG, LEG * 0.8),
                    None,
                );
                b.claw(end, out, Vec3::NEG_Y, half * 0.70, 0.074);
            }
        }
        for c in &mut b.corners {
            if c.hide != Hide::Bare {
                c.tint = c.tint.lerp(MUD, 0.40 * smooth(0.10, 0.0, c.at.y));
            }
        }
        b.trimmed()
    }
}

/// The paint of feathers: they lie over each other in rows, each half under
/// the two before it, pale at its edge, with a shaft down its middle. `on` is
/// where on the hide it lies, in metres.
pub(super) fn plume_of(tint: Vec3, on: (f32, f32), wide: f32) -> Vec3 {
    let long = wide * 1.15;
    let mut best = (f32::MAX, 0.0f32, 0.0f32, 0usize);
    // The one nearest its own end lies on top.
    let row = (on.1 / long).floor() as i32;
    for j in row - 1..=row + 1 {
        let shift = 0.5 * f32::from(u8::from(j.rem_euclid(2) == 0));
        let i = (on.0 / wide - shift).round();
        let u = on.0 / wide - shift - i;
        // From its end, which lies towards the tail, up to its root.
        let v = on.1 / long - j as f32;
        let edge = v + 1.35 * u * u;
        if v > -0.05 - 0.4 * u * u && edge > 0.0 && edge < best.0 {
            let own = (i as i64 * 31 + i64::from(j) * 17).rem_euclid(4096) as usize;
            best = (edge, u, v, own);
        }
    }
    let (edge, u, v, own) = best;
    if edge == f32::MAX {
        return tint * 0.4;
    }
    let rim = smooth(0.20, 0.04, edge);
    let shaft = smooth(0.05, 0.015, u.abs()) * smooth(0.9, 0.3, v);
    let barbs = 0.5 + 0.5 * ((v * 16.0 + u.abs() * 14.0) * 1.6).sin();
    let under = smooth(0.45, 1.05, v);
    let tone = 0.92 + 0.20 * (lot(own, 211) - 0.5) + 0.34 * rim + 0.20 * shaft - 0.50 * under
        + 0.08 * barbs;
    tint * tone.max(0.2)
}
