//! The bog horse: a cob that drowned and did not stop. It carries its head
//! low, as what is heavy and old does. Its hide is a salamander's, wet and
//! lumped, blotched a sick yellow; its ribs show; its mane has rotted to
//! rags, with gills hanging in it. Its mouth goes back too far, and sags.

use super::body::Part;
use super::motion::Limb;
use super::parts::Dab;
use super::{Beast, DARK, Hide, Rib, lot, smooth};
use glam::Vec3;

const BLACK: Vec3 = Vec3::new(0.026, 0.025, 0.026);
const BELLY: Vec3 = Vec3::new(0.060, 0.054, 0.056);
const YELLOW: Vec3 = Vec3::new(0.210, 0.152, 0.040);
const ORANGE: Vec3 = Vec3::new(0.120, 0.050, 0.018);
const RAW: Vec3 = Vec3::new(0.120, 0.078, 0.064);
const FRINGE: Vec3 = Vec3::new(0.120, 0.110, 0.084);
const GILL: Vec3 = Vec3::new(0.052, 0.018, 0.018);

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
    (-0.850, 1.200, 0.000, 0.300, 0.290, 0.330, 0.0),
    (-0.680, 1.215, 0.000, 0.352, 0.300, 0.410, 0.0),
    (-0.440, 1.180, 0.000, 0.336, 0.232, 0.420, 0.0),
    (-0.180, 1.150, 0.000, 0.352, 0.212, 0.450, 0.0),
    (0.070, 1.155, 0.000, 0.362, 0.244, 0.460, 0.0),
    (0.265, 1.190, 0.000, 0.350, 0.322, 0.440, 0.0),
    (0.410, 1.240, 0.000, 0.310, 0.350, 0.405, 0.0),
    (0.545, 1.300, 0.000, 0.246, 0.300, 0.350, 0.0),
    (0.675, 1.360, 0.000, 0.200, 0.240, 0.300, 0.0),
    (0.800, 1.412, 0.000, 0.168, 0.196, 0.250, 0.0),
    (0.915, 1.446, 0.000, 0.146, 0.160, 0.200, 0.0),
    (1.020, 1.456, 0.000, 0.140, 0.132, 0.160, 0.0),
    (1.115, 1.436, 0.000, 0.150, 0.116, 0.085, 0.20),
    (1.200, 1.384, 0.000, 0.152, 0.106, 0.040, 0.45),
    (1.285, 1.312, 0.000, 0.138, 0.096, 0.028, 0.50),
    (1.365, 1.232, 0.000, 0.120, 0.086, 0.026, 0.45),
    (1.440, 1.154, 0.000, 0.108, 0.078, 0.024, 0.40),
    (1.505, 1.086, 0.000, 0.104, 0.068, 0.022, 0.35),
    (1.550, 1.036, 0.000, 0.084, 0.046, 0.018, 0.20),
    (1.572, 1.010, 0.000, 0.004, 0.004, 0.004, 0.0),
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
        b.mantle(&SPINE, (0.16, 0.84), sides.0, |k, s| {
            // Its ribs show on its flanks.
            let ribs = (11..=14).contains(&k) && s < 0.42;
            let hide = if ribs { Hide::Bands } else { Hide::Beads };
            let low = 0.55 * smooth(0.2, -0.7, s);
            (hide, BLACK.lerp(BELLY, low), 0.0)
        });
        b.mantle(&SPINE, (-0.16, 0.16), sides.1, |k, _| {
            let shows = smooth(6.0, 9.0, k as f32);
            (Hide::Bands, BLACK.lerp(BELLY, 0.35 + 0.55 * shows), 0.0)
        });
        b.trunk(&SPINE);
        b.opening_jaw(
            &[
                (0.990, 1.330, 0.120, 0.090),
                (1.080, 1.372, 0.146, 0.165),
                (1.170, 1.358, 0.153, 0.190),
                (1.258, 1.294, 0.140, 0.158),
                (1.340, 1.216, 0.122, 0.128),
                (1.418, 1.136, 0.108, 0.104),
                (1.486, 1.066, 0.103, 0.086),
                (1.532, 1.018, 0.080, 0.050),
            ],
            Hide::Bands,
            (BLACK * 1.6, BELLY * 1.2),
            RAW * 0.6,
        );
        b.limb_is(Limb::Trunk);
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            // Shut, going on for too long, and hanging at its corners.
            b.lips(&[
                (at(1.568, 1.004, 0.004), 0.008),
                (at(1.544, 1.024, 0.078), 0.010),
                (at(1.496, 1.074, 0.101), 0.010),
                (at(1.426, 1.146, 0.107), 0.010),
                (at(1.350, 1.226, 0.120), 0.010),
                (at(1.268, 1.302, 0.138), 0.010),
                (at(1.206, 1.330, 0.148), 0.009),
                (at(1.180, 1.286, 0.146), 0.003),
            ]);
            // Small eyes, dull, far back in their sockets under a ridge.
            let on = |k: f32, turn: f32, high: f32| {
                let (p, out) = Self::on_skin(&SPINE, k, 0.5 + s * turn);
                (p + out * high, out)
            };
            let (eye, out) = on(22.35, 0.175, -0.012);
            b.globe(
                (eye, out + at(0.30, -0.10, 0.10), at(0.55, 0.80, 0.0)),
                0.030,
                Vec3::new(0.070, 0.056, 0.030),
                (0.50, 0.24),
                (0.34, BLACK * 0.9),
            );
            b.tube(
                &[
                    (on(21.4, 0.090, -0.006).0, 0.006),
                    (on(22.0, 0.120, 0.004).0, 0.024),
                    (on(22.6, 0.128, 0.006).0, 0.026),
                    (on(23.3, 0.140, -0.002).0, 0.014),
                    (on(24.2, 0.150, -0.008).0, 0.004),
                ],
                6,
                Hide::Beads,
                (BLACK * 1.1, BLACK * 0.8),
            );
            // A horse's nostrils, slack.
            b.hole(
                at(1.520, 1.108, 0.050),
                at(0.7, 0.5, 0.6).normalize(),
                0.017,
            );
            b.bog_spots(s);
            for (n, (line, fall)) in Self::cob_legs(s).into_iter().enumerate() {
                b.limb_of(n == 1, s);
                b.cob_leg(s, n as u8, &line, fall);
            }
            b.limb_is(Limb::Trunk);
            // Gills behind the jaw, that hang as what is out of its water.
            for n in 0..3 {
                let f = n as f32;
                let (root, out) =
                    Self::on_skin(&SPINE, 20.3 - 0.75 * f, 0.5 + s * (0.17 + 0.035 * f));
                let way = (out * 0.70 + at(-0.55, -0.10 - 0.20 * f, 0.0)).normalize();
                b.plume(root, way, 0.34 - 0.03 * f, 10 * n);
            }
            // The mane, in wet rags down one side more than the other.
            for n in 0..15 {
                let which = n + if s > 0.0 { 40 } else { 0 };
                let own = lot(which, 111);
                let (root, out) = Self::on_skin(&SPINE, 21.2 - 0.42 * n as f32, 0.5 + s * 0.022);
                b.lock(
                    root - out * 0.014,
                    (out * 0.34 + at(-0.10, -0.12, 0.72)).normalize(),
                    Vec3::new(-0.10, -1.05, 0.0),
                    Vec3::new(0.052, 0.012, 0.0),
                    (0.17 + 0.13 * own) * if s > 0.0 { 1.25 } else { 0.85 },
                    (DARK * 0.9, BLACK.lerp(FRINGE, 0.25 + 0.30 * own)),
                );
            }
        }
        // Raw skin down the face, where a blaze would be: not all of it.
        for n in 0..7 {
            let t = n as f32 / 6.0;
            let turn = 0.5 + 0.05 * (lot(n, 101) - 0.5);
            b.dabs.push(Dab {
                at: Self::on_skin(&SPINE, 23.0 + 4.2 * t, turn).0,
                half: 0.018 + 0.030 * lot(n, 102),
                ink: RAW * (0.60 + 0.5 * lot(n, 103)),
            });
        }
        // Warts along the back and the neck, and sores.
        for n in 0..70 {
            let k = 6.5 + 14.5 * lot(n, 112);
            let (p, out) = Self::on_skin(&SPINE, k, 0.5 + 0.46 * (lot(n, 113) - 0.5));
            let half = 0.015 + 0.020 * lot(n, 114);
            let ink = [BLACK * 1.5, YELLOW * 0.7, DARK, ORANGE * 0.9][n % 4];
            b.wart(p, out, half, half * 0.6, ink);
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

    /// Blotches, not spots: they run into each other, fade, and break off,
    /// thick along the back and lost on the flanks.
    fn bog_spots(&mut self, s: f32) {
        for n in 0..34 {
            let which = n + if s > 0.0 { 50 } else { 0 };
            let k = 1.6 + 19.5 * lot(which, 105);
            let turn = 0.05 + 0.20 * lot(which, 106).powi(2);
            let faded = (0.45 + 0.75 * lot(which, 108)) * (1.0 - 1.8 * (turn - 0.05));
            self.dabs.push(Dab {
                at: Self::on_skin(&SPINE, k, 0.5 + s * turn).0,
                half: (0.014 + 0.17 * SPINE[k as usize].3) * (0.35 + 0.90 * lot(which, 107)),
                ink: BLACK.lerp(YELLOW.lerp(ORANGE, smooth(14.0, 20.0, k)), faded.min(1.0)),
            });
        }
    }

    /// The lines of a cob's legs on one side, fore and hind, each with where
    /// its fringe begins.
    fn cob_legs(s: f32) -> [([(Vec3, f32); 8], f32); 2] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
        [
            (
                [
                    (at(0.300, 1.350, 0.120), 0.150),
                    (at(0.345, 1.120, 0.158), 0.180),
                    (at(0.385, 0.880, 0.186), 0.154),
                    (at(0.395, 0.690, 0.232), 0.106),
                    (at(0.420, 0.500, 0.246), 0.098),
                    (at(0.405, 0.300, 0.244), 0.074),
                    (at(0.405, 0.160, 0.244), 0.080),
                    (at(0.440, 0.066, 0.244), 0.088),
                ],
                0.42,
            ),
            (
                [
                    (at(-0.790, 1.380, 0.100), 0.160),
                    (at(-0.725, 1.130, 0.142), 0.220),
                    (at(-0.660, 0.860, 0.184), 0.186),
                    (at(-0.725, 0.680, 0.238), 0.122),
                    (at(-0.870, 0.530, 0.248), 0.100),
                    (at(-0.830, 0.320, 0.246), 0.078),
                    (at(-0.800, 0.170, 0.246), 0.082),
                    (at(-0.755, 0.066, 0.246), 0.090),
                ],
                0.44,
            ),
        ]
    }

    fn cob_leg(&mut self, s: f32, which: u8, line: &[(Vec3, f32); 8], fall: f32) {
        let sides = if self.crunched { 9 } else { 14 };
        let from = self.corners.len();
        self.tube(line, sides, Hide::Cracks, (BLACK * 0.7, BLACK * 0.8));
        for c in &mut self.corners[from..] {
            c.tint = c.tint.lerp(
                FRINGE * 0.55,
                0.6 * smooth(fall + 0.10, fall - 0.12, c.at.y),
            );
        }
        let limb = Part::Limb(2 * which + u8::from(s > 0.0));
        self.bone(limb, line);
        // No hoof: four broad blunt toes.
        let foot = line[7].0;
        for toe in 0..4 {
            let turn = (toe as f32 - 1.5) * 0.52;
            let way = Vec3::new(turn.cos(), 0.0, turn.sin());
            let line = [
                (foot - Vec3::Y * 0.012 + way * 0.030, 0.046),
                (foot + way * 0.100 - Vec3::Y * 0.024, 0.040),
                (foot + way * 0.150 - Vec3::Y * 0.040, 0.026),
                (foot + way * 0.166 - Vec3::Y * 0.044, 0.004),
            ];
            self.tube(&line, 6, Hide::Cracks, (BLACK * 1.5, BELLY * 0.9));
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
                    (FRINGE * (0.30 + 0.2 * own), FRINGE * (0.55 + 0.55 * own)),
                );
            }
        }
    }

    /// One gill: a bent stalk with soft barbs on both sides of it.
    fn plume(&mut self, root: Vec3, way: Vec3, long: f32, which: usize) {
        let fall = |t: f32| root + way * long * t - Vec3::Y * long * 0.80 * t * t;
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
                    Vec3::new(0.0, -0.85, 0.0),
                    way * 0.036,
                    long * (0.44 - 0.055 * n as f32) * (0.8 + 0.4 * own),
                    (DARK * 1.2, GILL * (0.7 + 0.6 * own)),
                );
            }
        }
    }
}
