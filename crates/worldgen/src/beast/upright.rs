//! The upright monitor: a great lizard that has come to stand and to use its
//! hands. The head is a lizard's and nothing of a person's: long, level and
//! shut, with an eye on either side, on a neck as thick as itself. A person's
//! are the shoulders, the arms and the grip. It is heavy, stands bent
//! forward over its own weight, and the tail holds the balance. It wears
//! nothing yet.

use super::{BONE, Beast, Corner, DARK, Hide, MUD, angular, smooth};
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

const BACK: Vec3 = Vec3::new(0.013, 0.016, 0.012);
const SKIN: Vec3 = Vec3::new(0.062, 0.062, 0.034);
const PALE: Vec3 = Vec3::new(0.255, 0.205, 0.105);
const RUST: Vec3 = Vec3::new(0.190, 0.052, 0.020);

/// A cut across the spine: how far forward and how high its middle lies,
/// half its width, how far it reaches to the back and to the belly, and how
/// angular it is.
type Rib = (f32, f32, f32, f32, f32, f32);

/// One line from the tip of the tail over the ground, up through the hips
/// and the bent back, and forward again into neck and snout.
const SPINE: [Rib; 31] = [
    (-2.050, 0.026, 0.008, 0.008, 0.008, 0.0),
    (-1.820, 0.042, 0.036, 0.040, 0.034, 0.0),
    (-1.520, 0.064, 0.056, 0.064, 0.054, 0.0),
    (-1.220, 0.108, 0.077, 0.090, 0.076, 0.0),
    (-0.940, 0.215, 0.100, 0.115, 0.098, 0.0),
    (-0.700, 0.390, 0.126, 0.138, 0.122, 0.0),
    (-0.500, 0.590, 0.156, 0.156, 0.142, 0.0),
    (-0.340, 0.785, 0.192, 0.170, 0.160, 0.0),
    (-0.220, 0.950, 0.228, 0.172, 0.178, 0.0),
    (-0.125, 1.095, 0.226, 0.156, 0.186, 0.0),
    (-0.055, 1.225, 0.206, 0.146, 0.186, 0.0),
    (0.005, 1.350, 0.228, 0.166, 0.194, 0.0),
    (0.065, 1.470, 0.284, 0.200, 0.212, 0.0),
    (0.132, 1.585, 0.336, 0.226, 0.220, 0.0),
    (0.212, 1.690, 0.350, 0.216, 0.216, 0.0),
    (0.300, 1.772, 0.320, 0.204, 0.214, 0.000),
    (0.390, 1.832, 0.262, 0.182, 0.208, 0.000),
    (0.478, 1.874, 0.216, 0.160, 0.200, 0.000),
    (0.560, 1.902, 0.190, 0.144, 0.188, 0.100),
    (0.630, 1.916, 0.184, 0.134, 0.156, 0.300),
    (0.700, 1.920, 0.196, 0.124, 0.098, 0.600),
    (0.775, 1.916, 0.186, 0.120, 0.050, 0.900),
    (0.850, 1.908, 0.154, 0.114, 0.042, 1.000),
    (0.925, 1.896, 0.128, 0.098, 0.040, 1.000),
    (1.000, 1.882, 0.114, 0.085, 0.040, 0.900),
    (1.075, 1.868, 0.108, 0.080, 0.040, 0.800),
    (1.140, 1.856, 0.100, 0.073, 0.040, 0.700),
    (1.190, 1.846, 0.078, 0.056, 0.036, 0.500),
    (1.215, 1.841, 0.044, 0.032, 0.026, 0.200),
    (1.216, 1.841, 0.022, 0.016, 0.013, 0.000),
    (1.218, 1.841, 0.006, 0.004, 0.004, 0.000),
];
/// Where the neck begins, and the skull.
const NECK: usize = 16;
const SKULL: usize = 20;

impl Beast {
    /// Where a cut of the spine lies: its middle, the way along, aside, up.
    fn rib(k: usize) -> (Vec3, Vec3, Vec3, Vec3) {
        let at = |k: usize| Vec3::new(SPINE[k].0, SPINE[k].1, 0.0);
        let along = (at((k + 1).min(SPINE.len() - 1)) - at(k.saturating_sub(1))).normalize();
        let aside = along.cross(Vec3::Y).normalize();
        (at(k), along, aside, aside.cross(along))
    }

    /// The skin over the spine between two turns about it, the belly being
    /// at 0 and 1 and the back at a half.
    fn mantle(
        &mut self,
        turns: (f32, f32),
        sides: usize,
        hide: Hide,
        fine: f32,
        ink: impl Fn(usize, f32) -> Vec3,
    ) {
        let mut last: Vec<u32> = Vec::new();
        let mut far = 0.0;
        for (k, r) in SPINE.iter().enumerate() {
            let (mid, _, aside, up) = Self::rib(k);
            if k > 0 {
                far += mid.distance(Self::rib(k - 1).0);
            }
            // The hide is finer where it is thin, and finest on the head.
            let ring: Vec<u32> = (0..=sides)
                .map(|n| {
                    let round = turns.0 + (turns.1 - turns.0) * n as f32 / sides as f32;
                    let (s, c) = ((round - 0.25) * TAU).sin_cos();
                    let bulge = 1.0 + r.5 * (angular(s) - 1.0);
                    let reach = if s > 0.0 { r.3 } else { r.4 };
                    self.point(Corner {
                        at: mid + (aside * c * r.2 + up * s * reach) * bulge,
                        tint: ink(k, s),
                        hide,
                        on_hide: [
                            (round - 0.5) * TAU * (0.35 + 0.65 * r.2 / 0.35) * 0.35 * fine
                                / hide.covers(),
                            far * fine / hide.covers(),
                        ],
                        on_marks: [0.0; 3],
                    })
                })
                .collect();
            if !last.is_empty() {
                self.join(&last, &ring);
            }
            last = ring;
        }
    }

    /// A limb through its places, in plates.
    fn plated(&mut self, places: &[(Vec3, f32)], sides: usize, fine: f32, ink: (Vec3, Vec3)) {
        let from = self.corners.len();
        // Few sides, but every place: the muscle is in the places.
        let crunched = std::mem::take(&mut self.crunched);
        let sides = if crunched { sides * 2 / 3 } else { sides };
        self.tube(places, sides, Hide::Cracks, ink);
        self.crunched = crunched;
        for c in &mut self.corners[from..] {
            c.on_hide = c.on_hide.map(|v| v * fine);
        }
    }

    /// A claw at the end of a finger or a toe.
    fn claw(&mut self, root: Vec3, way: Vec3, down: Vec3, half: f32, long: f32) {
        self.tube(
            &[
                (root - way * half, half),
                (root + way * long * 0.5 - down * long * 0.06, half * 0.72),
                (root + way * long + down * long * 0.30, 0.0),
            ],
            5,
            Hide::Horn,
            (BONE * 0.42, DARK * 0.7),
        );
    }

    /// A hand: broad in the palm, with four fingers and a thumb, thick at the
    /// knuckles. `along` is where the fingers point, `across` goes from the
    /// little finger to the first, `palm` is where it faces.
    fn grip(&mut self, wrist: Vec3, along: Vec3, across: Vec3, palm: Vec3, curl: f32) {
        let knuckles = wrist + along * 0.120;
        self.plated(
            &[
                (wrist - along * 0.02, 0.046),
                (wrist + along * 0.055, 0.062),
                (knuckles, 0.056),
            ],
            9,
            5.0,
            (SKIN * 0.95, SKIN * 0.80),
        );
        let mut finger = |root: Vec3, way: Vec3, long: f32, half: f32| {
            let one = root + way * long * 0.46;
            let bent = (way + palm * curl).normalize();
            let two = one + bent * long * 0.34;
            let more = (bent + palm * curl).normalize();
            let three = two + more * long * 0.20;
            self.plated(
                &[
                    (root, half * 0.95),
                    (root.lerp(one, 0.55), half * 0.86),
                    (one, half * 1.10),
                    (two, half * 0.92),
                    (three, half * 0.70),
                ],
                6,
                6.0,
                (SKIN * 0.80, BACK * 1.5),
            );
            self.claw(three, more, palm, half * 0.72, 0.075);
        };
        for n in 0..4 {
            let f = n as f32 / 3.0 - 0.5;
            let long = 0.225 - 0.055 * (f - 0.12).abs();
            let way = (along + across * f * 0.42).normalize();
            finger(
                knuckles - along * 0.030 + across * f * 0.094,
                way,
                long,
                0.0215,
            );
        }
        let way = (along * 0.70 + across * 0.75 + palm * 0.35).normalize();
        finger(wrist + along * 0.035 + across * 0.048, way, 0.130, 0.0235);
    }

    fn muzzle(&mut self) {
        // The lower jaw lies shut under the upper, a little narrower.
        let rows = [
            (0.600, 1.840, 0.150, 0.120),
            (0.690, 1.858, 0.184, 0.142),
            (0.770, 1.868, 0.178, 0.124),
            (0.850, 1.868, 0.146, 0.098),
            (0.935, 1.858, 0.120, 0.076),
            (1.030, 1.840, 0.105, 0.064),
            (1.110, 1.822, 0.096, 0.056),
            (1.170, 1.810, 0.072, 0.040),
            (1.196, 1.806, 0.024, 0.014),
        ];
        let sides = if self.crunched { 6 } else { 10 };
        let mut last: Vec<u32> = Vec::new();
        for (x, y, wide, deep) in rows {
            let ring: Vec<u32> = (0..=sides)
                .map(|n| {
                    let round = n as f32 / sides as f32;
                    // From one rim under the chin to the other.
                    let (s, c) = (round * TAU * 0.5).sin_cos();
                    let tint = SKIN.lerp(PALE, 0.75 * s) * (0.55 + 0.45 * (1.0 - s * 0.5));
                    self.point(Corner {
                        at: Vec3::new(x, y - s * deep, c * wide),
                        tint,
                        hide: Hide::Cracks,
                        on_hide: [round * 0.9, x * 4.4],
                        on_marks: [0.0; 3],
                    })
                })
                .collect();
            if !last.is_empty() {
                self.join(&last, &ring);
            }
            last = ring;
        }
        for s in [-1.0f32, 1.0] {
            // The line of the mouth, long, and turned up behind.
            let lip: Vec<(Vec3, f32)> = [
                (1.214, 1.816, 0.006, 0.007),
                (1.165, 1.815, 0.09, 0.0095),
                (1.045, 1.834, 0.11, 0.0095),
                (0.935, 1.856, 0.123, 0.0095),
                (0.85, 1.867, 0.15, 0.0095),
                (0.775, 1.872, 0.182, 0.009),
                (0.695, 1.892, 0.196, 0.002),
            ]
            .map(|(x, y, z, half)| (Vec3::new(x, y, z * s), half))
            .to_vec();
            let crunched = std::mem::take(&mut self.crunched);
            self.tube(&lip, 4, Hide::Bare, (DARK * 0.35, DARK * 0.35));
            self.crunched = crunched;
            // A few teeth that no lip covers.
            for (x, y, z, long) in [
                (1.120, 1.824, 0.098, 0.036),
                (0.970, 1.851, 0.119, 0.024),
                (0.880, 1.865, 0.140, 0.040),
            ] {
                self.tube(
                    &[
                        (Vec3::new(x, y, z * s), 0.0085),
                        (Vec3::new(x - 0.008, y - long, z * s * 1.01), 0.0),
                    ],
                    4,
                    Hide::Bare,
                    (BONE * 0.8, BONE * 1.2),
                );
            }
            // The eye, dull red, under a hard brow.
            let from = self.corners.len();
            let mid = Vec3::new(0.868, 1.943, s * 0.119);
            self.eye(mid, 0.031, s, 0.0);
            let turn = Quat::from_rotation_y(s * 0.28);
            for c in &mut self.corners[from..] {
                c.at = mid + turn * (c.at - mid);
                if c.hide == Hide::Bare {
                    c.tint *= Vec3::new(0.34, 0.05, 0.28);
                } else {
                    c.tint = BACK * 1.5;
                }
            }
            self.tube(
                &[
                    (Vec3::new(0.962, 1.958, s * 0.090), 0.009),
                    (Vec3::new(0.896, 1.984, s * 0.112), 0.020),
                    (Vec3::new(0.815, 2.002, s * 0.138), 0.021),
                    (Vec3::new(0.670, 2.012, s * 0.168), 0.0),
                ],
                5,
                Hide::Horn,
                (SKIN, BACK * 1.8),
            );
            let nose = Vec3::new(1.150, 1.886, s * 0.086);
            self.tube(
                &[
                    (nose, 0.012),
                    (nose + Vec3::new(0.0, 0.0, s * 0.012), 0.008),
                ],
                5,
                Hide::Bare,
                (DARK * 0.8, DARK * 0.2),
            );
            // The ear: a hole behind the jaw.
            let ear = Vec3::new(0.655, 1.930, s * 0.168);
            self.tube(
                &[(ear, 0.024), (ear + Vec3::Z * s * 0.026, 0.017)],
                6,
                Hide::Bare,
                (DARK * 0.6, DARK * 0.2),
            );
            // Plates that end the skull, laid over each other and swept back.
            for (x, y, z, long, lift, half) in [
                (0.690, 2.010, 0.110, 0.140, 0.026, 0.034),
                (0.665, 1.972, 0.160, 0.160, 0.006, 0.036),
                (0.650, 1.895, 0.176, 0.140, -0.024, 0.034),
                (0.560, 1.990, 0.125, 0.130, 0.020, 0.034),
                (0.530, 1.930, 0.172, 0.130, -0.006, 0.034),
            ] {
                let root = Vec3::new(x, y, z * s);
                let tip = root + Vec3::new(-long, lift, s * 0.050);
                self.tube(
                    &[(root, half), (root.lerp(tip, 0.5), half * 0.75), (tip, 0.0)],
                    5,
                    Hide::Horn,
                    (SKIN * 0.9, BACK * 1.6),
                );
            }
        }
    }

    /// Keeled scutes down the neck, the back and the tail.
    fn keel(&mut self) {
        for k in 2..SKULL {
            let (a, along, _, up) = Self::rib(k);
            let (b, _, _, over) = Self::rib(k + 1);
            for n in 0..2 {
                let t = n as f32 * 0.5;
                let out = up.lerp(over, t).normalize();
                let reach = SPINE[k].3 + (SPINE[k + 1].3 - SPINE[k].3) * t;
                let wide = SPINE[k].2;
                let foot = a.lerp(b, t) + out * (reach - 0.004);
                let size = 0.020 + 0.11 * wide;
                self.scute(foot, along, size * 1.5, size * 0.75, size, BACK * 1.5);
            }
        }
    }

    /// The upright monitor, in metres, standing on the ground, its head
    /// towards x.
    pub fn upright_monitor(crunched: bool) -> Self {
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        let sides = if crunched { (8, 4) } else { (14, 6) };
        // Back and flanks in plates, the belly in bands.
        b.mantle((0.16, 0.84), sides.0, Hide::Cracks, 3.1, |k, s| {
            let top = smooth(-0.2, 0.85, s);
            let base = SKIN.lerp(BACK, top);
            // The skull is worn paler than the rest, the throat rusty; the
            // tail and the back have dark saddles.
            if k >= SKULL {
                let ridge = smooth(0.60, 0.80, s) * smooth(0.98, 0.85, s);
                let under = 1.0 - ((s - 0.34).abs() / 0.28).min(1.0);
                return base.lerp(PALE, 0.50 + 0.40 * ridge) * (1.0 - 0.60 * under);
            }
            let saddle = if k % 3 == 0 { 0.45 } else { 1.0 };
            let neck = smooth(NECK as f32 - 2.0, SKULL as f32, k as f32);
            base.lerp(RUST, 0.45 * neck * (1.0 - top)) * (1.0 - (1.0 - saddle) * top)
        });
        let belly = |k: usize, s: f32| {
            let shade = if (10..13).contains(&k) { 0.62 } else { 0.92 };
            let neck = smooth(NECK as f32 - 2.0, SKULL as f32, k as f32);
            SKIN.lerp(PALE, smooth(-0.45, -0.9, s))
                .lerp(RUST, 0.35 * neck)
                * shade
        };
        b.mantle((-0.16, 0.16), sides.1, Hide::Bands, 2.0, belly);
        b.muzzle();
        b.keel();
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            // The legs of a thing that walks on its toes: thigh forward,
            // shank back, foot forward again. One foot leads.
            let step = 0.10 * s;
            b.plated(
                &[
                    (at(-0.170, 1.075, 0.120), 0.030),
                    (at(-0.155, 1.030, 0.145), 0.110),
                    (at(-0.110, 0.950, 0.172), 0.156),
                    (at(-0.040 + 0.2 * step, 0.850, 0.195), 0.162),
                    (at(0.080 + 0.5 * step, 0.725, 0.222), 0.128),
                    (at(0.145 + 0.7 * step, 0.640, 0.232), 0.098),
                    (at(0.105 + 0.8 * step, 0.560, 0.234), 0.096),
                    (at(0.015 + 0.9 * step, 0.460, 0.236), 0.084),
                    (at(-0.095 + step, 0.345, 0.238), 0.056),
                    (at(-0.135 + step, 0.285, 0.240), 0.058),
                    (at(-0.090 + step, 0.190, 0.244), 0.050),
                    (at(-0.010 + step, 0.085, 0.250), 0.064),
                    (at(0.040 + step, 0.055, 0.254), 0.058),
                ],
                9,
                2.8,
                (SKIN, SKIN * 0.72),
            );
            for (turn, long) in [
                (-0.50f32, 0.175f32),
                (0.0, 0.215),
                (0.50, 0.185),
                (2.75, 0.080),
            ] {
                let turn = turn * s + 0.10 * s;
                let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                let root = at(0.010 + step, 0.050, 0.252) + out * 0.030;
                let mid = root + out * long * 0.55 + Vec3::Y * 0.012;
                let end = root + out * long - Vec3::Y * 0.012;
                b.plated(
                    &[(root, 0.040), (mid, 0.040), (end, 0.028)],
                    7,
                    4.0,
                    (SKIN * 0.75, BACK * 1.7),
                );
                b.claw(end, out, Vec3::NEG_Y, 0.025, 0.085);
            }
            // The arms hang forward from heavy shoulders, one lower, one with
            // its hand let fall before the belly.
            let up = s < 0.0;
            let (elbow, fore, wrist) = if up {
                (
                    at(0.055, 1.215, 0.520),
                    at(0.200, 1.120, 0.485),
                    at(0.385, 1.045, 0.330),
                )
            } else {
                (
                    at(0.030, 1.215, 0.490),
                    at(0.115, 1.085, 0.500),
                    at(0.265, 0.900, 0.455),
                )
            };
            let shoulder = at(0.165, 1.630, 0.352);
            b.plated(
                &[
                    (at(0.215, 1.755, 0.170), 0.040),
                    (at(0.205, 1.745, 0.230), 0.100),
                    (at(0.190, 1.715, 0.300), 0.138),
                    (shoulder, 0.144),
                    (shoulder.lerp(elbow, 0.30), 0.112),
                    (shoulder.lerp(elbow, 0.60), 0.092),
                    (shoulder.lerp(elbow, 0.88), 0.072),
                    (elbow, 0.074),
                    (elbow.lerp(fore, 0.60), 0.086),
                    (fore, 0.082),
                    (fore.lerp(wrist, 0.60), 0.060),
                    (wrist, 0.047),
                ],
                12,
                3.4,
                (SKIN * 0.90, SKIN * 1.60),
            );
            if up {
                let along = at(0.30, -0.90, -0.42).normalize();
                let palm = at(-0.80, -0.30, -0.60);
                let palm = (palm - along * palm.dot(along)).normalize();
                b.grip(wrist, along, palm.cross(along) * s, palm, 0.50);
            } else {
                let along = at(0.34, -0.94, -0.04).normalize();
                let palm = at(-0.30, -0.10, -0.95);
                let palm = (palm - along * palm.dot(along)).normalize();
                b.grip(wrist, along, palm.cross(along) * s, palm, 0.34);
            }
        }
        for c in &mut b.corners {
            if c.hide != Hide::Bare {
                c.tint = c.tint.lerp(MUD * 0.8, 0.55 * smooth(0.28, 0.0, c.at.y));
            }
        }
        b.trimmed()
    }
}
