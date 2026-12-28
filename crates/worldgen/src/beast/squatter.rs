//! The cliff squatter: a toad's bulk on a gecko's feet. It clings to bare
//! rock, over an edge or under one, and passes for a lump of it: slate and
//! lilac, studded, its mouth shut in a sour line. What is green on it, a
//! gecko's green, is where it does not show: throat and inner legs.

use super::body::Part;
use super::motion::Limb;
use super::parts::Dab;
use super::{Beast, DARK, Hide, Rib, lot, smooth};
use glam::Vec3;

const BACK: Vec3 = Vec3::new(0.017, 0.017, 0.021);
const SLATE: Vec3 = Vec3::new(0.052, 0.053, 0.063);
const PALE: Vec3 = Vec3::new(0.120, 0.118, 0.098);
const GREEN: Vec3 = Vec3::new(0.016, 0.105, 0.014);
const RUST: Vec3 = Vec3::new(0.110, 0.026, 0.009);
const YELLOW: Vec3 = Vec3::new(0.115, 0.086, 0.026);

/// From the tip of the tail, laid round to one side, to the snout.
pub(super) const SPINE: [Rib; 24] = [
    (-0.930, 0.022, 0.560, 0.005, 0.005, 0.005, 0.0),
    (-0.985, 0.030, 0.450, 0.018, 0.018, 0.018, 0.0),
    (-0.990, 0.038, 0.330, 0.030, 0.030, 0.028, 0.0),
    (-0.950, 0.046, 0.215, 0.042, 0.041, 0.038, 0.0),
    (-0.870, 0.054, 0.120, 0.055, 0.052, 0.046, 0.0),
    (-0.760, 0.062, 0.050, 0.068, 0.062, 0.054, 0.0),
    (-0.640, 0.070, 0.012, 0.080, 0.072, 0.060, 0.0),
    (-0.530, 0.080, 0.000, 0.092, 0.080, 0.066, 0.0),
    (-0.440, 0.106, 0.000, 0.142, 0.104, 0.090, 0.0),
    (-0.350, 0.132, 0.000, 0.216, 0.138, 0.114, 0.0),
    (-0.250, 0.156, 0.000, 0.290, 0.180, 0.138, 0.0),
    (-0.140, 0.176, 0.000, 0.336, 0.206, 0.158, 0.0),
    (-0.020, 0.196, 0.000, 0.354, 0.214, 0.172, 0.0),
    (0.095, 0.212, 0.000, 0.342, 0.208, 0.176, 0.0),
    (0.190, 0.228, 0.000, 0.310, 0.192, 0.168, 0.0),
    (0.265, 0.244, 0.000, 0.288, 0.176, 0.140, 0.10),
    (0.330, 0.256, 0.000, 0.288, 0.162, 0.070, 0.25),
    (0.395, 0.262, 0.000, 0.288, 0.152, 0.026, 0.45),
    (0.455, 0.262, 0.000, 0.280, 0.140, 0.022, 0.55),
    (0.510, 0.256, 0.000, 0.258, 0.116, 0.022, 0.50),
    (0.556, 0.248, 0.000, 0.222, 0.086, 0.022, 0.40),
    (0.588, 0.240, 0.000, 0.164, 0.058, 0.020, 0.25),
    (0.604, 0.234, 0.000, 0.086, 0.030, 0.014, 0.0),
    (0.608, 0.232, 0.000, 0.004, 0.004, 0.004, 0.0),
];
const HIPS: usize = 8;
const SKULL: usize = 16;

impl Beast {
    /// The cliff squatter, in metres, its belly on the rock, its head
    /// towards x.
    pub(super) fn squatter_made(crunched: bool, shuts: f32) -> Self {
        let mut b = Self {
            crunched,
            shuts,
            ..Self::default()
        };
        let sides = if crunched { (12, 4) } else { (18, 6) };
        b.mantle(&SPINE, (0.17, 0.83), sides.0, |k, s| {
            let top = smooth(-0.3, 0.9, s);
            let mut tint = SLATE.lerp(BACK, 0.62 * top);
            if k >= SKULL {
                tint = tint.lerp(PALE, 0.42 * smooth(0.9, 0.0, s));
            }
            if k < HIPS {
                // The tail is ringed, and goes to rust at its end.
                let ring = if k % 2 == 0 { 0.42 } else { 1.25 };
                tint = tint.lerp(RUST * 0.8, smooth(4.0, 0.0, k as f32)) * ring;
            }
            (Hide::Beads, tint, 0.0)
        });
        b.mantle(&SPINE, (-0.17, 0.17), sides.1, |k, _| {
            let throat = smooth(12.0, 14.5, k as f32) * smooth(18.5, 16.5, k as f32);
            (Hide::Beads, PALE.lerp(GREEN, throat), 0.0)
        });
        b.trunk(&SPINE);
        // The jaw is as broad as the head, and its corners hang.
        b.opening_jaw(
            &[
                (0.245, 0.166, 0.262, 0.080),
                (0.325, 0.184, 0.286, 0.124),
                (0.395, 0.208, 0.286, 0.136),
                (0.455, 0.224, 0.278, 0.126),
                (0.510, 0.229, 0.256, 0.104),
                (0.556, 0.227, 0.220, 0.076),
                (0.586, 0.222, 0.162, 0.048),
                (0.601, 0.218, 0.080, 0.022),
            ],
            Hide::Beads,
            (GREEN * 0.9, PALE * 0.6),
            RUST * 0.7,
        );
        b.limb_is(Limb::Trunk);
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            b.lips(&[
                (at(0.608, 0.226, 0.004), 0.008),
                (at(0.590, 0.229, 0.168), 0.010),
                (at(0.558, 0.234, 0.227), 0.011),
                (at(0.510, 0.234, 0.257), 0.011),
                (at(0.452, 0.226, 0.277), 0.011),
                (at(0.396, 0.206, 0.281), 0.011),
                (at(0.352, 0.176, 0.276), 0.004),
            ]);
            // The eye stands out over the skull, copper, under a brow that
            // scowls: lowest towards the snout.
            let eye = at(0.476, 0.366, 0.166);
            b.tube(
                &[
                    (at(0.440, 0.320, 0.140), 0.078),
                    (at(0.450, 0.356, 0.146), 0.070),
                    (at(0.446, 0.394, 0.142), 0.040),
                ],
                9,
                Hide::Beads,
                (SLATE, BACK * 1.3),
            );
            b.globe(
                (eye, at(0.72, 0.12, 0.62), at(-0.42, 1.0, 0.25)),
                0.056,
                Vec3::new(0.170, 0.080, 0.020),
                (0.55, 0.20),
                (0.12, BACK * 1.9),
            );
            b.hole(
                at(0.578, 0.288, 0.050),
                at(0.7, 0.6, 0.3).normalize(),
                0.009,
            );
            // The swelling behind the eye that toads keep their poison in.
            b.tube(
                &[
                    (at(0.365, 0.326, 0.180), 0.020),
                    (at(0.295, 0.332, 0.202), 0.046),
                    (at(0.195, 0.334, 0.210), 0.044),
                    (at(0.115, 0.340, 0.206), 0.010),
                ],
                7,
                Hide::Beads,
                (SLATE * 1.15, SLATE * 0.8),
            );
            // Red from the eye to the nostril, and on the small of the back.
            for n in 0..5 {
                let t = n as f32 / 4.0;
                b.dabs.push(Dab {
                    at: at(0.520, 0.320, 0.190).lerp(at(0.584, 0.272, 0.090), t),
                    half: 0.024 - 0.008 * t,
                    ink: RUST,
                });
            }
            for (n, turn) in [(9.3, 0.060), (10.4, 0.085), (11.6, 0.060), (12.6, 0.095)] {
                let (p, _) = Self::on_skin(&SPINE, n, 0.5 + turn * s);
                b.dabs.push(Dab {
                    at: p,
                    half: 0.036,
                    ink: RUST * 0.9,
                });
            }
            b.squat_legs(s);
        }
        // Studs in rough rows, none where the last one stands; every fourth
        // is rust, the rest are black or as the skin.
        for row in 0..6 {
            let turn = 0.045 + 0.047 * row as f32;
            for n in 0..8 {
                let own = 20 * row + n;
                let k = 8.4 + 0.96 * (n as f32 + 0.5 * (row % 2) as f32) + 0.4 * lot(own, 71);
                for s in [-1.0f32, 1.0] {
                    let which = own + if s > 0.0 { 200 } else { 0 };
                    if lot(which, 72) < 0.22 || k > 15.6 {
                        continue;
                    }
                    let (p, out) =
                        Self::on_skin(&SPINE, k, 0.5 + s * (turn + 0.012 * lot(which, 73)));
                    let tint = match (lot(which, 74) * 8.0) as usize {
                        0 | 1 => RUST * 0.8,
                        2..=4 => DARK * 1.2,
                        _ => SLATE * 1.2,
                    };
                    let half = 0.013 + 0.013 * lot(which, 75);
                    b.wart(p, out, half, half * 0.50, tint);
                }
            }
        }
        b.keel(&SPINE, 3..SKULL, 0.034, BACK * 1.6);
        b.grounded().weathered(0.1).trimmed()
    }

    fn squat_legs(&mut self, s: f32) {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
        let limbs = [
            // Elbows out and up, hands turned in: a toad's arm.
            (
                0,
                vec![
                    (at(0.170, 0.210, 0.215), 0.070),
                    (at(0.160, 0.228, 0.305), 0.094),
                    (at(0.150, 0.236, 0.385), 0.084),
                    (at(0.150, 0.222, 0.450), 0.070),
                    (at(0.205, 0.160, 0.480), 0.070),
                    (at(0.270, 0.080, 0.468), 0.056),
                    (at(0.315, 0.036, 0.448), 0.042),
                ],
                0.10f32,
            ),
            (
                1,
                vec![
                    (at(-0.330, 0.128, 0.155), 0.052),
                    (at(-0.290, 0.152, 0.245), 0.084),
                    (at(-0.215, 0.176, 0.345), 0.084),
                    (at(-0.150, 0.188, 0.430), 0.062),
                    (at(-0.200, 0.146, 0.470), 0.058),
                    (at(-0.290, 0.070, 0.465), 0.044),
                    (at(-0.350, 0.034, 0.475), 0.034),
                ],
                0.62,
            ),
        ];
        for (n, line, turned) in limbs {
            self.limb_of(n == 1, s);
            let from = self.corners.len();
            self.plated(&line, 11, 2.6, (SLATE * 1.05, SLATE * 0.95));
            let limb = Part::Limb(2 * n + u8::from(s > 0.0));
            self.bone(limb, &line);
            // Green on the inside, slate without.
            let bones: Vec<Vec3> = line.iter().map(|p| p.0).collect();
            for c in &mut self.corners[from..] {
                let near = bones
                    .windows(2)
                    .map(|w| {
                        let t = (c.at - w[0]).dot(w[1] - w[0]) / (w[1] - w[0]).length_squared();
                        c.at - w[0].lerp(w[1], t.clamp(0.0, 1.0))
                    })
                    .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
                    .unwrap_or(Vec3::Y);
                let up = near.normalize_or(Vec3::Y).y;
                c.tint = c.tint.lerp(GREEN * 0.9, smooth(-0.15, -0.8, up));
                c.tint = c.tint.lerp(BACK, 0.55 * smooth(0.2, 0.9, up));
            }
            // Toes spread like a hand on the rock, each with its pad.
            let foot = line[line.len() - 1].0;
            for toe in 0..5 {
                let f = toe as f32 / 4.0 - 0.5;
                let turn = (std::f32::consts::TAU * turned * 0.5 + f * 2.5) * s;
                let way = Vec3::new(turn.cos(), 0.0, turn.sin());
                let long = 0.098 - 0.030 * (2.0 * f).abs();
                let root = foot + way * 0.018 - Vec3::Y * 0.004;
                let mid = root + way * long * 0.55 + Vec3::Y * 0.010;
                let end = root + way * long - Vec3::Y * 0.018;
                let line = [(root, 0.021), (mid, 0.016), (end, 0.013)];
                self.plated(&line, 6, 6.0, (SLATE * 0.8, YELLOW * 0.8));
                self.pad(end - way * 0.012, way, Vec3::Y, 0.027, YELLOW);
            }
        }
        self.limb_is(Limb::Trunk);
    }
}
