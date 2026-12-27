//! The upright monitor: a great lizard that has come to stand and to use its
//! hands. The head is a lizard's and nothing of a person's: long, level and
//! shut, with an eye on either side, on a neck as thick as itself. A person's
//! are the shoulders, the arms and the grip. It is heavy, stands bent
//! forward over its own weight, and the tail holds the balance. It wears
//! nothing yet.

use super::{Beast, DARK, Hide, MUD, Part, Rib, smooth};
use glam::Vec3;

const BACK: Vec3 = Vec3::new(0.013, 0.016, 0.012);
const SKIN: Vec3 = Vec3::new(0.062, 0.062, 0.034);
const PALE: Vec3 = Vec3::new(0.255, 0.205, 0.105);
const RUST: Vec3 = Vec3::new(0.190, 0.052, 0.020);

/// One line from the tip of the tail over the ground, up through the hips
/// and the bent back, and forward again into neck and snout.
const SPINE: [Rib; 31] = [
    (-2.050, 0.026, 0.0, 0.008, 0.008, 0.008, 0.0),
    (-1.820, 0.042, 0.0, 0.036, 0.040, 0.034, 0.0),
    (-1.520, 0.064, 0.0, 0.056, 0.064, 0.054, 0.0),
    (-1.220, 0.108, 0.0, 0.077, 0.090, 0.076, 0.0),
    (-0.940, 0.215, 0.0, 0.100, 0.115, 0.098, 0.0),
    (-0.700, 0.390, 0.0, 0.126, 0.138, 0.122, 0.0),
    (-0.500, 0.590, 0.0, 0.156, 0.156, 0.142, 0.0),
    (-0.340, 0.785, 0.0, 0.192, 0.170, 0.160, 0.0),
    (-0.220, 0.950, 0.0, 0.228, 0.172, 0.178, 0.0),
    (-0.125, 1.095, 0.0, 0.226, 0.156, 0.186, 0.0),
    (-0.055, 1.225, 0.0, 0.206, 0.146, 0.186, 0.0),
    (0.005, 1.350, 0.0, 0.228, 0.166, 0.194, 0.0),
    (0.065, 1.470, 0.0, 0.284, 0.200, 0.212, 0.0),
    (0.132, 1.585, 0.0, 0.336, 0.226, 0.220, 0.0),
    (0.212, 1.690, 0.0, 0.350, 0.216, 0.216, 0.0),
    (0.300, 1.772, 0.0, 0.320, 0.204, 0.214, 0.000),
    (0.390, 1.832, 0.0, 0.262, 0.182, 0.208, 0.000),
    (0.478, 1.874, 0.0, 0.216, 0.160, 0.200, 0.000),
    (0.560, 1.902, 0.0, 0.190, 0.144, 0.188, 0.100),
    (0.630, 1.916, 0.0, 0.184, 0.134, 0.156, 0.300),
    (0.700, 1.920, 0.0, 0.196, 0.124, 0.098, 0.600),
    (0.775, 1.916, 0.0, 0.186, 0.120, 0.050, 0.900),
    (0.850, 1.908, 0.0, 0.154, 0.114, 0.042, 1.000),
    (0.925, 1.896, 0.0, 0.128, 0.098, 0.040, 1.000),
    (1.000, 1.882, 0.0, 0.114, 0.085, 0.040, 0.900),
    (1.075, 1.868, 0.0, 0.108, 0.080, 0.040, 0.800),
    (1.140, 1.856, 0.0, 0.100, 0.073, 0.040, 0.700),
    (1.190, 1.846, 0.0, 0.078, 0.056, 0.036, 0.500),
    (1.215, 1.841, 0.0, 0.044, 0.032, 0.026, 0.200),
    (1.216, 1.841, 0.0, 0.022, 0.016, 0.013, 0.000),
    (1.218, 1.841, 0.0, 0.006, 0.004, 0.004, 0.000),
];
/// Where the neck begins, and the skull.
const NECK: usize = 16;
const SKULL: usize = 20;

impl Beast {
    /// A limb through its places, in plates.
    pub(super) fn plated(
        &mut self,
        places: &[(Vec3, f32)],
        sides: usize,
        fine: f32,
        ink: (Vec3, Vec3),
    ) {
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
        self.shut_jaw(&rows, Hide::Cracks, (SKIN, PALE));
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
            self.lips(&lip);
            // A few teeth that no lip covers.
            for (x, y, z, long) in [
                (1.120, 1.824, 0.098, 0.036),
                (0.970, 1.851, 0.119, 0.024),
                (0.880, 1.865, 0.140, 0.040),
            ] {
                self.fang(Vec3::new(x, y, z * s), long);
            }
            // The eye, dull red, under a hard brow.
            let mid = Vec3::new(0.868, 1.943, s * 0.119);
            let red = Vec3::new(0.21, 0.013, 0.008);
            self.sunk_eye(mid, 0.031, s, red, BACK * 1.5);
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

    /// The upright monitor, in metres, standing on the ground, its head
    /// towards x.
    pub(super) fn upright_monitor(crunched: bool) -> Self {
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        let sides = if crunched { (8, 4) } else { (14, 6) };
        // Back and flanks in plates, the belly in bands.
        b.mantle(&SPINE, (0.16, 0.84), sides.0, |k, s| {
            let top = smooth(-0.2, 0.85, s);
            let base = SKIN.lerp(BACK, top);
            // The skull is worn paler than the rest, the throat rusty; the
            // tail and the back have dark saddles.
            if k >= SKULL {
                let ridge = smooth(0.60, 0.80, s) * smooth(0.98, 0.85, s);
                let under = 1.0 - ((s - 0.34).abs() / 0.28).min(1.0);
                let tint = base.lerp(PALE, 0.50 + 0.40 * ridge) * (1.0 - 0.60 * under);
                return (Hide::Cracks, tint, 0.0);
            }
            let saddle = if k % 3 == 0 { 0.45 } else { 1.0 };
            let neck = smooth(NECK as f32 - 2.0, SKULL as f32, k as f32);
            let tint = base.lerp(RUST, 0.45 * neck * (1.0 - top));
            (Hide::Cracks, tint * (1.0 - (1.0 - saddle) * top), 0.0)
        });
        let belly = |k: usize, s: f32| {
            let shade = if (10..13).contains(&k) { 0.62 } else { 0.92 };
            let neck = smooth(NECK as f32 - 2.0, SKULL as f32, k as f32);
            let tint = SKIN.lerp(PALE, smooth(-0.45, -0.9, s));
            (Hide::Bands, tint.lerp(RUST, 0.35 * neck) * shade, 0.0)
        };
        b.mantle(&SPINE, (-0.16, 0.16), sides.1, belly);
        b.trunk(&SPINE);
        b.muzzle();
        b.keel(&SPINE, 2..SKULL, 0.11, BACK * 1.5);
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            // The legs of a thing that walks on its toes: thigh forward,
            // shank back, foot forward again. One foot leads.
            let step = 0.10 * s;
            let side = u8::from(s > 0.0);
            let leg = [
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
            ];
            b.plated(&leg, 9, 2.8, (SKIN, SKIN * 0.72));
            b.bone(Part::Limb(2 + side), &leg);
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
                let toe = [(root, 0.040), (mid, 0.040), (end, 0.028)];
                b.plated(&toe, 7, 4.0, (SKIN * 0.75, BACK * 1.7));
                b.bone(Part::Limb(2 + side), &toe);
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
            let from = b.corners.len();
            let shoulder = at(0.165, 1.630, 0.352);
            let arm = [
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
            ];
            b.plated(&arm, 15, 3.4, (SKIN, SKIN * 1.30));
            b.bone(Part::Limb(side), &arm);
            // Dark behind and above, as the back is, and paler before and
            // within, by degrees.
            let bones = [at(0.205, 1.745, 0.230), shoulder, elbow, fore, wrist];
            for c in &mut b.corners[from..] {
                let near = bones
                    .windows(2)
                    .map(|w| {
                        let t = (c.at - w[0]).dot(w[1] - w[0]) / (w[1] - w[0]).length_squared();
                        c.at - w[0].lerp(w[1], t.clamp(0.0, 1.0))
                    })
                    .min_by(|a, b| a.length().total_cmp(&b.length()))
                    .expect("a bone");
                let out = near.normalize_or(Vec3::Y);
                let behind = smooth(-0.35, 0.95, -0.85 * out.x + 0.45 * out.y + 0.15 * out.z * s);
                let high = 0.70 + 0.30 * smooth(1.0, 1.45, c.at.y);
                c.tint = c.tint.lerp(BACK, 0.94 * behind * high);
            }
            let along = if up {
                let along = at(0.30, -0.90, -0.42).normalize();
                let palm = at(-0.80, -0.30, -0.60);
                let palm = (palm - along * palm.dot(along)).normalize();
                b.grip(wrist, along, palm.cross(along) * s, palm, 0.50);
                along
            } else {
                let along = at(0.34, -0.94, -0.04).normalize();
                let palm = at(-0.30, -0.10, -0.95);
                let palm = (palm - along * palm.dot(along)).normalize();
                b.grip(wrist, along, palm.cross(along) * s, palm, 0.34);
                along
            };
            // The hand is one rod, as far as its bent fingers.
            b.bone(
                Part::Limb(side),
                &[(wrist, 0.047), (wrist + along * 0.26, 0.050)],
            );
        }
        for c in &mut b.corners {
            if c.hide != Hide::Bare {
                c.tint = c.tint.lerp(MUD * 0.8, 0.55 * smooth(0.28, 0.0, c.at.y));
            }
        }
        b.trimmed()
    }
}
