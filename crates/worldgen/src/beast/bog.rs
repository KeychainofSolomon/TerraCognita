//! The bog horse: a cob that never quite left the water. All of a horse in
//! how it is put together, and all of a salamander in what lies over that:
//! wet and bare and black, with two uneven rows of yellow spots, a mouth
//! that is shut and too wide, and gills where the mane would be.

use super::body::Part;
use super::motion::Limb;
use super::parts::Dab;
use super::{Beast, DARK, Hide, Rib, lot, smooth};
use glam::Vec3;

const BLACK: Vec3 = Vec3::new(0.019, 0.018, 0.022);
const BELLY: Vec3 = Vec3::new(0.062, 0.056, 0.071);
const YELLOW: Vec3 = Vec3::new(0.400, 0.275, 0.030);
const ORANGE: Vec3 = Vec3::new(0.235, 0.088, 0.013);
const RAW: Vec3 = Vec3::new(0.300, 0.225, 0.200);
const FRINGE: Vec3 = Vec3::new(0.300, 0.290, 0.250);
const GILL: Vec3 = Vec3::new(0.060, 0.016, 0.022);

/// From the tip of the tail, on the ground, to the muzzle.
pub(super) const SPINE: [Rib; 29] = [
    (-1.900, 0.030, 0.060, 0.008, 0.010, 0.010, 0.0),
    (-1.780, 0.055, 0.050, 0.036, 0.055, 0.036, 0.0),
    (-1.610, 0.085, 0.030, 0.056, 0.080, 0.056, 0.0),
    (-1.440, 0.165, 0.010, 0.074, 0.096, 0.076, 0.0),
    (-1.310, 0.310, 0.000, 0.090, 0.110, 0.092, 0.0),
    (-1.225, 0.510, 0.000, 0.104, 0.120, 0.104, 0.0),
    (-1.165, 0.730, 0.000, 0.122, 0.130, 0.122, 0.0),
    (-1.095, 0.940, 0.000, 0.160, 0.150, 0.160, 0.0),
    (-0.990, 1.110, 0.000, 0.230, 0.200, 0.220, 0.0),
    (-0.850, 1.195, 0.000, 0.330, 0.268, 0.330, 0.0),
    (-0.660, 1.210, 0.000, 0.372, 0.290, 0.420, 0.0),
    (-0.430, 1.190, 0.000, 0.376, 0.262, 0.470, 0.0),
    (-0.180, 1.170, 0.000, 0.384, 0.250, 0.490, 0.0),
    (0.070, 1.170, 0.000, 0.376, 0.270, 0.475, 0.0),
    (0.265, 1.190, 0.000, 0.356, 0.325, 0.440, 0.0),
    (0.410, 1.250, 0.000, 0.320, 0.345, 0.405, 0.0),
    (0.525, 1.360, 0.000, 0.266, 0.310, 0.360, 0.0),
    (0.620, 1.500, 0.000, 0.222, 0.262, 0.310, 0.0),
    (0.710, 1.640, 0.000, 0.190, 0.215, 0.262, 0.0),
    (0.810, 1.760, 0.000, 0.168, 0.170, 0.210, 0.0),
    (0.920, 1.835, 0.000, 0.158, 0.130, 0.160, 0.0),
    (1.030, 1.840, 0.000, 0.170, 0.112, 0.085, 0.10),
    (1.130, 1.788, 0.000, 0.184, 0.112, 0.035, 0.25),
    (1.225, 1.714, 0.000, 0.184, 0.106, 0.028, 0.32),
    (1.315, 1.634, 0.000, 0.177, 0.096, 0.026, 0.34),
    (1.395, 1.560, 0.000, 0.162, 0.082, 0.024, 0.30),
    (1.455, 1.500, 0.000, 0.132, 0.062, 0.020, 0.20),
    (1.490, 1.462, 0.000, 0.080, 0.036, 0.016, 0.0),
    (1.500, 1.450, 0.000, 0.004, 0.004, 0.004, 0.0),
];

impl Beast {
    /// The bog horse, in metres, standing, its head towards x.
    pub(super) fn bog_made(crunched: bool, shuts: f32) -> Self {
        let mut b = Self {
            crunched,
            shuts,
            ..Self::default()
        };
        let sides = if crunched { (12, 4) } else { (18, 7) };
        b.mantle(&SPINE, (0.16, 0.84), sides.0, |_, s| {
            (
                Hide::Wet,
                BLACK.lerp(BELLY, 0.45 * smooth(0.1, -0.7, s)),
                0.0,
            )
        });
        // Its belly is ribbed, as if it had been folded wet.
        b.mantle(&SPINE, (-0.16, 0.16), sides.1, |k, _| {
            let shows = smooth(6.0, 9.0, k as f32);
            (Hide::Bands, BLACK.lerp(BELLY, 0.35 + 0.65 * shows), 0.0)
        });
        b.trunk(&SPINE);
        b.opening_jaw(
            &[
                (0.920, 1.700, 0.135, 0.110),
                (1.020, 1.738, 0.168, 0.190),
                (1.120, 1.742, 0.182, 0.215),
                (1.215, 1.680, 0.181, 0.190),
                (1.302, 1.604, 0.174, 0.158),
                (1.382, 1.532, 0.158, 0.124),
                (1.440, 1.476, 0.128, 0.088),
                (1.476, 1.442, 0.076, 0.046),
            ],
            Hide::Bands,
            (BLACK * 1.6, BELLY * 1.2),
            RAW * 0.6,
        );
        b.limb_is(Limb::Trunk);
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            // Shut, level, and going on for too long.
            b.lips(&[
                (at(1.499, 1.446, 0.004), 0.008),
                (at(1.486, 1.460, 0.083), 0.010),
                (at(1.450, 1.495, 0.137), 0.011),
                (at(1.390, 1.553, 0.168), 0.011),
                (at(1.310, 1.628, 0.183), 0.011),
                (at(1.220, 1.707, 0.190), 0.011),
                (at(1.125, 1.772, 0.189), 0.010),
                (at(1.050, 1.792, 0.176), 0.003),
            ]);
            // Eyes as black as the rest, that stand out of the skull.
            let eye = at(1.112, 1.878, 0.138);
            b.tube(
                &[
                    (at(1.060, 1.826, 0.100), 0.076),
                    (at(1.082, 1.866, 0.116), 0.068),
                    (at(1.078, 1.908, 0.114), 0.032),
                ],
                9,
                Hide::Wet,
                (BLACK, BLACK * 1.2),
            );
            b.globe(
                (eye, at(0.42, 0.22, 0.88), at(-0.30, 1.0, -0.2)),
                0.056,
                Vec3::new(0.012, 0.009, 0.009),
                (0.75, 0.75),
                (0.04, BLACK * 1.5),
            );
            b.hole(
                at(1.452, 1.548, 0.058),
                at(0.8, 0.5, 0.45).normalize(),
                0.013,
            );
            b.bog_spots(s);
            for (n, (line, fall)) in Self::cob_legs(s).into_iter().enumerate() {
                b.limb_of(n == 1, s);
                b.cob_leg(s, n as u8, &line, fall);
            }
            b.limb_is(Limb::Trunk);
            // Gills for a mane: three great plumes behind the jaw, smaller
            // ones up the crest.
            for n in 0..3 {
                let f = n as f32;
                let (root, out) =
                    Self::on_skin(&SPINE, 20.4 - 0.80 * f, 0.5 + s * (0.13 + 0.045 * f));
                let way = (out * 0.62 + at(-0.55, 0.42 - 0.34 * f, 0.10)).normalize();
                b.plume(root, way, 0.36 - 0.02 * f, 10 * n);
            }
            for n in 0..4 {
                let (root, out) = Self::on_skin(&SPINE, 19.6 - 0.95 * n as f32, 0.5 + s * 0.030);
                let way = (out * 0.55 + at(-0.60, 0.05, 0.62)).normalize();
                b.plume(root, way, 0.27 - 0.018 * n as f32, 40 + 10 * n);
            }
        }
        // The blaze: raw, as where a skin has been off.
        for n in 0..8 {
            let t = n as f32 / 7.0;
            let (p, _) = Self::on_skin(&SPINE, 21.2 + 5.2 * t, 0.5 + 0.012 * (lot(n, 101) - 0.5));
            b.dabs.push(Dab {
                at: p,
                half: 0.054 + 0.026 * lot(n, 102),
                ink: RAW * (0.80 + 0.3 * lot(n, 103)),
            });
        }
        // A pale fringe at the end of the tail, trodden and wet.
        for n in 0..14 {
            let own = lot(n, 104);
            let k = 0.4 + 3.4 * n as f32 / 13.0;
            let s = if n % 2 == 0 { 1.0 } else { -1.0 };
            let (root, out) = Self::on_skin(&SPINE, k, 0.5 + s * (0.06 + 0.16 * own));
            let way = (Vec3::new(-0.85, -0.05, 0.0) + out * 0.42).normalize();
            b.lock(
                root - out * 0.01,
                way,
                Vec3::new(0.0, -0.22 - 0.08 * k, 0.0),
                Vec3::new(0.02, 0.05, s * 0.055),
                0.22 + 0.10 * own,
                (FRINGE * 0.45, FRINGE * 0.9),
            );
        }
        b.grounded().weathered(0.45).trimmed()
    }

    /// Yellow, in two rows that do not keep step, and orange on the head.
    fn bog_spots(&mut self, s: f32) {
        for n in 0..15 {
            let which = n + if s > 0.0 { 50 } else { 0 };
            let k = 1.6 + 1.27 * n as f32 + 0.7 * lot(which, 105);
            let turn = 0.5 + s * (0.075 + 0.055 * lot(which, 106));
            let (at, _) = Self::on_skin(&SPINE, k, turn);
            let body = SPINE[k as usize].3;
            self.dabs.push(Dab {
                at,
                half: (0.030 + 0.085 * body + 0.030 * lot(which, 107)) * 1.15,
                ink: YELLOW.lerp(ORANGE, smooth(15.0, 20.0, k)),
            });
        }
        for (n, (x, y, z)) in [
            (0.880, 1.600, 0.150),
            (0.960, 1.880, 0.120),
            (0.990, 1.720, 0.165),
            (0.300, 1.330, 0.330),
            (-0.660, 1.220, 0.370),
            (-0.300, 0.980, 0.380),
        ]
        .into_iter()
        .enumerate()
        {
            self.dabs.push(Dab {
                at: Vec3::new(x, y, z * s),
                half: 0.040 + 0.030 * lot(n + if s > 0.0 { 9 } else { 0 }, 108),
                ink: if x > 1.0 { ORANGE } else { YELLOW },
            });
        }
    }

    /// The lines of a cob's legs on one side, fore and hind, each with where
    /// its fringe begins.
    fn cob_legs(s: f32) -> [([(Vec3, f32); 7], f32); 2] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
        [
            (
                [
                    (at(0.330, 1.230, 0.120), 0.110),
                    (at(0.385, 0.960, 0.262), 0.172),
                    (at(0.400, 0.690, 0.255), 0.108),
                    (at(0.420, 0.500, 0.246), 0.098),
                    (at(0.405, 0.300, 0.244), 0.074),
                    (at(0.405, 0.160, 0.244), 0.080),
                    (at(0.440, 0.066, 0.244), 0.088),
                ],
                0.42,
            ),
            (
                [
                    (at(-0.800, 1.220, 0.100), 0.120),
                    (at(-0.660, 0.950, 0.245), 0.225),
                    (at(-0.720, 0.680, 0.250), 0.132),
                    (at(-0.870, 0.530, 0.248), 0.100),
                    (at(-0.830, 0.320, 0.246), 0.078),
                    (at(-0.800, 0.170, 0.246), 0.082),
                    (at(-0.755, 0.066, 0.246), 0.090),
                ],
                0.44,
            ),
        ]
    }

    fn cob_leg(&mut self, s: f32, which: u8, line: &[(Vec3, f32); 7], fall: f32) {
        let sides = if self.crunched { 9 } else { 14 };
        let from = self.corners.len();
        self.tube(line, sides, Hide::Wet, (BLACK, BLACK));
        for c in &mut self.corners[from..] {
            c.tint = c
                .tint
                .lerp(FRINGE * 0.55, smooth(fall + 0.10, fall - 0.12, c.at.y));
        }
        let limb = Part::Limb(2 * which + u8::from(s > 0.0));
        self.bone(limb, line);
        // No hoof: four broad blunt toes.
        let foot = line[6].0;
        for toe in 0..4 {
            let turn = (toe as f32 - 1.5) * 0.52;
            let way = Vec3::new(turn.cos(), 0.0, turn.sin());
            let line = [
                (foot - Vec3::Y * 0.012 + way * 0.030, 0.046),
                (foot + way * 0.100 - Vec3::Y * 0.024, 0.040),
                (foot + way * 0.150 - Vec3::Y * 0.040, 0.026),
                (foot + way * 0.166 - Vec3::Y * 0.044, 0.004),
            ];
            self.tube(&line, 6, Hide::Wet, (BLACK * 1.6, BELLY * 1.1));
            self.bone(limb, &line[..3]);
        }
        // White fringes from the knee and the hock down, over the toes: few
        // and ragged, matted at their ends.
        for (row, (high, many, long)) in [(fall + 0.02, 10, 0.30), (fall - 0.15, 11, 0.27)]
            .into_iter()
            .enumerate()
        {
            // Where on the leg that is.
            let k = line.windows(2).rposition(|w| w[0].0.y >= high).unwrap_or(4);
            let (a, b) = (line[k], line[k + 1]);
            let t = ((a.0.y - high) / (a.0.y - b.0.y)).clamp(0.0, 1.0);
            let (mid, half) = (a.0.lerp(b.0, t), a.1 + (b.1 - a.1) * t);
            for n in 0..many {
                let own = lot(20 * row + n + 40 * which as usize, 109);
                let turn = std::f32::consts::TAU * (n as f32 + 0.5 * row as f32) / many as f32;
                let out = Vec3::new(-turn.cos(), 0.0, turn.sin());
                // Longest behind.
                let long = long * (0.72 + 0.34 * own + 0.20 * turn.cos());
                self.lock(
                    mid + out * half * 0.86,
                    (out * 0.34 - Vec3::Y).normalize(),
                    out * 0.16 + Vec3::new(-0.05, 0.02, 0.0),
                    Vec3::new(out.z, 0.0, -out.x) * 0.088,
                    long,
                    (FRINGE * (0.55 + 0.2 * own), FRINGE * (0.80 + 0.35 * own)),
                );
            }
        }
    }

    /// One gill: a bent stalk with soft barbs on both sides of it.
    fn plume(&mut self, root: Vec3, way: Vec3, long: f32, which: usize) {
        let fall = |t: f32| root + way * long * t - Vec3::Y * long * 0.42 * t * t;
        self.tube(
            &[
                (fall(-0.06), 0.022),
                (fall(0.35), 0.016),
                (fall(0.70), 0.010),
                (fall(1.0), 0.0),
            ],
            4,
            Hide::Wet,
            (BLACK * 1.4, GILL),
        );
        let aside = way.cross(Vec3::Y).normalize_or(Vec3::X);
        for n in 0..4 {
            let t = 0.24 + 0.21 * n as f32;
            for s in [-1.0f32, 1.0] {
                let own = lot(which + 2 * n + usize::from(s > 0.0), 110);
                let out = (aside * s * 0.8 + way * 0.65 - Vec3::Y * 0.20).normalize();
                self.lock(
                    fall(t),
                    out,
                    Vec3::new(0.0, -0.45, 0.0),
                    way * 0.050,
                    long * (0.44 - 0.055 * n as f32) * (0.8 + 0.4 * own),
                    (DARK * 1.2, GILL * (0.7 + 0.6 * own)),
                );
            }
        }
    }
}
