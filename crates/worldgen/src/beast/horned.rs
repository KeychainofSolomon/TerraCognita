//! The horned beast: a rhinoceros and a Komodo dragon. It is squat: a short
//! deep trunk carried clear of the ground on thick bent legs, with a hump
//! over the shoulders and folds in its hide that part it into shields. The
//! tail and the feet are a lizard's. The skull is a rhinoceros's, heavy and
//! hung low, with a lizard's long shut lips and small eyes.

use super::body::Part;
use super::{BONE, Beast, DARK, Hide, Look, MUD, Rib, marks, smooth};
use glam::Vec3;
use std::f32::consts::TAU;

const BACK: Vec3 = Vec3::new(0.050, 0.044, 0.029);
const FLANK: Vec3 = Vec3::new(0.105, 0.082, 0.045);
const BELLY: Vec3 = Vec3::new(0.225, 0.165, 0.085);
const THROAT: Vec3 = Vec3::new(0.150, 0.055, 0.026);

/// From the tip of the tail to the nose.
const SPINE: [Rib; 39] = [
    (-4.950, 0.050, 0.560, 0.012, 0.012, 0.012, 0.000),
    (-4.550, 0.070, 0.630, 0.050, 0.060, 0.050, 0.000),
    (-4.100, 0.100, 0.530, 0.090, 0.105, 0.085, 0.000),
    (-3.650, 0.150, 0.290, 0.135, 0.155, 0.125, 0.000),
    (-3.200, 0.225, 0.030, 0.185, 0.210, 0.175, 0.000),
    (-2.770, 0.335, -0.130, 0.240, 0.265, 0.235, 0.000),
    (-2.370, 0.465, -0.160, 0.305, 0.325, 0.305, 0.000),
    (-2.020, 0.595, -0.110, 0.375, 0.380, 0.375, 0.000),
    (-1.760, 0.700, -0.050, 0.445, 0.420, 0.425, 0.000),
    (-1.650, 0.730, -0.040, 0.420, 0.390, 0.400, 0.000),
    (-1.550, 0.765, -0.030, 0.535, 0.470, 0.465, 0.000),
    (-1.270, 0.805, 0.000, 0.625, 0.510, 0.485, 0.000),
    (-0.960, 0.820, 0.020, 0.650, 0.495, 0.495, 0.000),
    (-0.720, 0.820, 0.030, 0.640, 0.475, 0.500, 0.000),
    (-0.640, 0.815, 0.030, 0.580, 0.420, 0.475, 0.000),
    (-0.550, 0.810, 0.030, 0.655, 0.465, 0.515, 0.000),
    (-0.200, 0.795, 0.020, 0.695, 0.465, 0.525, 0.000),
    (0.150, 0.800, 0.010, 0.690, 0.485, 0.515, 0.000),
    (0.420, 0.820, 0.000, 0.650, 0.505, 0.505, 0.000),
    (0.510, 0.830, 0.000, 0.580, 0.470, 0.470, 0.000),
    (0.600, 0.850, 0.000, 0.660, 0.560, 0.490, 0.000),
    (0.850, 0.880, 0.000, 0.655, 0.630, 0.490, 0.000),
    (1.100, 0.880, 0.000, 0.600, 0.610, 0.470, 0.000),
    (1.220, 0.860, 0.000, 0.505, 0.500, 0.425, 0.000),
    (1.310, 0.850, 0.000, 0.545, 0.510, 0.450, 0.000),
    (1.500, 0.810, 0.000, 0.500, 0.440, 0.445, 0.000),
    (1.590, 0.790, 0.000, 0.430, 0.375, 0.395, 0.000),
    (1.670, 0.770, 0.000, 0.465, 0.390, 0.415, 0.000),
    (1.800, 0.740, 0.000, 0.415, 0.340, 0.330, 0.200),
    (1.920, 0.710, 0.000, 0.395, 0.315, 0.200, 0.500),
    (2.060, 0.675, 0.000, 0.380, 0.305, 0.085, 0.800),
    (2.220, 0.632, 0.000, 0.325, 0.280, 0.060, 1.000),
    (2.380, 0.590, 0.000, 0.262, 0.222, 0.055, 1.000),
    (2.540, 0.555, 0.000, 0.242, 0.220, 0.055, 0.900),
    (2.700, 0.523, 0.000, 0.250, 0.238, 0.060, 0.800),
    (2.840, 0.492, 0.000, 0.230, 0.195, 0.065, 0.700),
    (2.930, 0.467, 0.000, 0.170, 0.125, 0.060, 0.500),
    (2.965, 0.452, 0.000, 0.085, 0.062, 0.040, 0.200),
    (2.970, 0.450, 0.000, 0.030, 0.022, 0.014, 0.000),
];
/// Cuts that lie in a fold.
const FOLDS: [usize; 5] = [9, 14, 19, 23, 26];
/// The shields over hips and shoulders, the neck, and the skull.
const HIPS: std::ops::RangeInclusive<usize> = 10..=13;
const SHOULDERS: std::ops::RangeInclusive<usize> = 20..=22;
const NECK: usize = 23;
const SKULL: usize = 29;

impl Beast {
    /// The marks on the hide of the horned beast: see `marks`.
    pub fn horned_marks(seed: u64) -> Vec<f32> {
        marks(&SPINE, 1.0, seed)
    }

    /// A leg: out from the body as a lizard's, and as thick as a
    /// rhinoceros's, with a fold at each joint, five toes and their claws.
    fn pillar(&mut self, joints: [Vec3; 4], half: [f32; 4], sign: f32) {
        // Swollen between the joints, waisted at them.
        let mut places = Vec::new();
        for k in 0..3 {
            let (a, b) = (joints[k], joints[k + 1]);
            for n in 0..4 {
                let t = n as f32 / 4.0;
                let thick = half[k] + (half[k + 1] - half[k]) * t;
                let waist = if n == 0 && k > 0 { 0.90 } else { 1.0 };
                let swell = 1.0 + 0.10 * (t * TAU * 0.5).sin();
                // It grows out of the trunk: its root is small, and inside.
                let root = if k == 0 {
                    [0.30, 0.72, 0.96, 1.0][n]
                } else {
                    1.0
                };
                places.push((a.lerp(b, t), thick * waist * swell * root));
            }
        }
        places.push((joints[3], half[3]));
        // The knee is rounded off, not broken.
        for k in [4, 8] {
            let mid = (places[k - 1].0 + places[k + 1].0) * 0.5;
            places[k].0 = places[k].0.lerp(mid, 0.45);
        }
        let limb = 2 * u8::from(joints[0].x < 0.0) + u8::from(joints[0].z > 0.0);
        self.bone(Part::Limb(limb), &places);
        // The legs wear the rings of the tail: they are as thin.
        let marked = Some((0.18, 0.34));
        // Few sides, but every row: its muscle is in the rows.
        let crunched = std::mem::take(&mut self.crunched);
        let sides = if crunched { 7 } else { 11 };
        // As dark as the flank it grows out of, and darker down.
        let from = self.corners.len();
        let ink = (FLANK * 0.62, BACK * 0.95);
        self.marked_tube(&places, sides, Hide::Cracks, ink, marked);
        self.crunched = crunched;
        let hip = joints[0].y;
        for c in &mut self.corners[from..] {
            // The outer side takes the light, the inner lies in shadow.
            let out = smooth(0.35, 0.95, c.at.z.abs()) * smooth(hip * 0.2, hip, c.at.y);
            c.tint *= 0.72 + 0.34 * out;
        }
        let foot = Vec3::new(joints[3].x, 0.0, joints[3].z);
        let wide = half[3];
        for n in 0..5 {
            let f = n as f32 / 4.0 - 0.5;
            let turn = f * 1.9 + 0.30 * sign;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let root = foot + Vec3::new(0.0, 0.075, 0.0) + out * wide * 0.55;
            let long = 0.25 - 0.10 * f.abs();
            let knuckle = root + out * long * 0.6 + Vec3::Y * 0.025;
            let end = root + out * long - Vec3::Y * 0.015;
            let toe = [(root, 0.078), (knuckle, 0.080), (end, 0.054)];
            self.tube(&toe, 6, Hide::Beads, (BACK * 0.95, BACK * 0.8));
            self.bone(Part::Limb(limb), &toe);
            self.tube(
                &[
                    (end - out * 0.02, 0.046),
                    (end + out * 0.09 + Vec3::Y * 0.014, 0.030),
                    (end + out * 0.16 - Vec3::Y * 0.055, 0.0),
                ],
                5,
                Hide::Horn,
                (BONE * 0.7, DARK),
            );
        }
    }

    fn skull(&mut self) {
        // The lower jaw: deep, and heavy at its hinge.
        let rows = [
            (1.86, 0.690, 0.350, 0.340),
            (1.98, 0.678, 0.381, 0.351),
            (2.10, 0.640, 0.360, 0.285),
            (2.24, 0.588, 0.308, 0.211),
            (2.40, 0.531, 0.248, 0.155),
            (2.56, 0.496, 0.229, 0.140),
            (2.72, 0.460, 0.234, 0.132),
            (2.85, 0.427, 0.200, 0.105),
            (2.92, 0.410, 0.120, 0.065),
            (2.945, 0.404, 0.030, 0.020),
        ];
        self.shut_jaw(&rows, Hide::Beads, (FLANK, BELLY));
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            self.lips(&[
                (at(2.968, 0.420, 0.010), 0.010),
                (at(2.905, 0.413, 0.166), 0.014),
                (at(2.720, 0.462, 0.244), 0.014),
                (at(2.550, 0.499, 0.236), 0.014),
                (at(2.400, 0.534, 0.255), 0.014),
                (at(2.230, 0.574, 0.316), 0.014),
                (at(2.080, 0.606, 0.372), 0.012),
                (at(1.950, 0.640, 0.392), 0.003),
            ]);
            // Few teeth show, and they are short.
            for (x, y, z, long) in [
                (2.800, 0.440, 0.226, 0.085),
                (2.470, 0.516, 0.242, 0.050),
                (2.330, 0.550, 0.276, 0.095),
                (2.190, 0.584, 0.332, 0.050),
            ] {
                self.fang(at(x, y, z), long);
            }
            let look = Look {
                iris: Vec3::new(0.260, 0.095, 0.012),
                wide: 0.56,
                sallow: 0.0,
                lids: BACK * 1.1,
            };
            self.sunk_eye(at(2.262, 0.694, 0.254), 0.056, s, 0.0, look);
            // Over it a roll of thick hide, which is all its brow.
            self.tube(
                &[
                    (at(2.400, 0.668, 0.222), 0.014),
                    (at(2.325, 0.722, 0.252), 0.036),
                    (at(2.220, 0.768, 0.282), 0.046),
                    (at(2.090, 0.792, 0.300), 0.040),
                    (at(1.930, 0.780, 0.290), 0.006),
                ],
                9,
                Hide::Cracks,
                (BACK * 0.50, BACK * 0.62),
            );
            let nose = at(2.850, 0.520, 0.212);
            self.tube(
                &[(nose, 0.034), (nose + at(0.010, 0.004, 0.026), 0.022)],
                6,
                Hide::Bare,
                (DARK * 0.8, DARK * 0.25),
            );
            // Ears turned to what is before it.
            let root = at(1.830, 1.000, 0.235);
            self.ear(
                root,
                root + at(-0.100, 0.215, 0.090),
                [0.040, 0.072, 0.066, 0.036, 0.006],
                Vec3::X * -0.70,
                (FLANK * 0.80, THROAT * 0.35),
            );
        }
        // One great horn on the broad end of the nose, and the stump of a
        // second behind it.
        self.horn(Vec3::new(2.720, 0.705, 0.0), 0.72, 0.78, 0.140);
        self.horn(Vec3::new(2.470, 0.750, 0.0), 1.10, 0.25, 0.098);
    }

    /// The horned beast, in metres, standing on the ground in mid-stride,
    /// its head towards x.
    pub(super) fn horned_monitor(crunched: bool) -> Self {
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        let sides = if crunched { (8, 4) } else { (14, 6) };
        let fold = |k: usize| if FOLDS.contains(&k) { 0.30 } else { 1.0 };
        b.mantle(&SPINE, (0.16, 0.84), sides.0, |k, s| {
            let top = smooth(-0.25, 0.80, s);
            let base = FLANK.lerp(BACK, top);
            if k >= SKULL {
                // Worn paler on the ridges, dark where the eye lies.
                let ridge = smooth(0.60, 0.80, s) * smooth(0.98, 0.85, s);
                let under = 1.0 - ((s - 0.34).abs() / 0.28).min(1.0);
                let tint = base.lerp(BELLY, 0.18 + 0.30 * ridge) * (1.0 - 0.55 * under);
                return (Hide::Beads, tint, 0.0);
            }
            let hide = if HIPS.contains(&k) || SHOULDERS.contains(&k) {
                Hide::Bosses
            } else if (10..NECK).contains(&k) {
                Hide::Cracks
            } else {
                Hide::Beads
            };
            let shows = if k >= NECK { 0.45 } else { 0.45 + 0.55 * top };
            (hide, base * fold(k), shows)
        });
        b.mantle(&SPINE, (-0.16, 0.16), sides.1, |k, s| {
            let throat = smooth(NECK as f32 - 1.0, NECK as f32 + 3.0, k as f32);
            let tint = FLANK.lerp(BELLY, smooth(-0.45, -0.9, s));
            let tint = tint.lerp(THROAT, 0.65 * throat);
            (Hide::Bands, tint * fold(k), 0.15)
        });
        b.trunk(&SPINE);
        b.skull();
        b.keel(&SPINE, 2..NECK + 4, 0.075, BACK * 1.3);
        for s in [-1.0f32, 1.0] {
            // A lizard sets down the feet that lie across from each other
            // together: one fore foot leads and the hind foot of its side
            // trails.
            let step = 0.14 * s;
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            // Out at the elbow and down: legs that carry.
            b.pillar(
                [
                    at(0.95, 0.88, 0.28),
                    at(0.80 + 0.5 * step, 0.54, 0.80),
                    at(0.92 + step, 0.24, 0.80),
                    at(0.98 + step, 0.06, 0.82),
                ],
                [0.370, 0.270, 0.185, 0.205],
                s,
            );
            b.pillar(
                [
                    at(-1.20, 0.86, 0.28),
                    at(-0.94 - 0.5 * step, 0.55, 0.80),
                    at(-1.18 - step, 0.24, 0.80),
                    at(-1.12 - step, 0.06, 0.82),
                ],
                [0.430, 0.315, 0.195, 0.212],
                s,
            );
        }
        // What goes near the ground is caked with it.
        for c in &mut b.corners {
            if c.hide != Hide::Bare {
                c.tint = c.tint.lerp(MUD, 0.60 * smooth(0.36, 0.02, c.at.y));
            }
        }
        b.trimmed()
    }
}
