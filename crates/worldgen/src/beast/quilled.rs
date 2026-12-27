//! The quilled hound: a cave hyena and a small beaked dinosaur that went on
//! two legs and bore bristles. The hyena's are the high shoulders and the
//! back that falls away behind them, the neck, the round ears, the fur and
//! its stripes. The dinosaur's are the beak, the tail that carries on the
//! line of the back, the hind legs, bare and scaled from the knee, and the
//! crest of quills from the brow to the tail.

use super::{Beast, DARK, Hide, Look, MUD, Rib, lot, marks, smooth};
use glam::Vec3;

const BACK: Vec3 = Vec3::new(0.092, 0.055, 0.024);
const TAWNY: Vec3 = Vec3::new(0.250, 0.142, 0.050);
const CREAM: Vec3 = Vec3::new(0.330, 0.245, 0.135);
const SOOT: Vec3 = Vec3::new(0.020, 0.015, 0.013);
const SHANK: Vec3 = Vec3::new(0.290, 0.165, 0.030);
const RED: Vec3 = Vec3::new(0.235, 0.030, 0.020);
const GUM: Vec3 = Vec3::new(0.105, 0.020, 0.018);

/// From the tip of the tail to the hook of the beak.
const SPINE: [Rib; 29] = [
    (-2.560, 0.770, 0.170, 0.006, 0.006, 0.006, 0.0),
    (-2.330, 0.670, 0.135, 0.026, 0.028, 0.026, 0.0),
    (-2.060, 0.595, 0.090, 0.039, 0.043, 0.039, 0.0),
    (-1.780, 0.565, 0.050, 0.054, 0.060, 0.054, 0.0),
    (-1.500, 0.575, 0.020, 0.073, 0.082, 0.075, 0.0),
    (-1.240, 0.620, 0.005, 0.098, 0.108, 0.102, 0.0),
    (-1.010, 0.685, 0.000, 0.126, 0.132, 0.130, 0.0),
    (-0.800, 0.745, 0.000, 0.155, 0.150, 0.158, 0.0),
    (-0.590, 0.790, 0.000, 0.176, 0.160, 0.176, 0.0),
    (-0.370, 0.825, 0.000, 0.176, 0.160, 0.168, 0.0),
    (-0.130, 0.865, 0.000, 0.180, 0.168, 0.176, 0.0),
    (0.110, 0.905, 0.000, 0.200, 0.190, 0.222, 0.0),
    (0.320, 0.940, 0.000, 0.216, 0.226, 0.262, 0.0),
    (0.490, 0.965, 0.000, 0.206, 0.250, 0.262, 0.0),
    (0.640, 0.985, 0.000, 0.178, 0.228, 0.232, 0.0),
    (0.790, 0.995, 0.000, 0.156, 0.186, 0.196, 0.0),
    (0.930, 0.990, 0.000, 0.146, 0.158, 0.172, 0.0),
    (1.050, 0.975, 0.000, 0.152, 0.146, 0.140, 0.1),
    (1.150, 0.955, 0.000, 0.170, 0.140, 0.085, 0.4),
    (1.245, 0.930, 0.000, 0.172, 0.140, 0.050, 0.800),
    (1.313, 0.900, 0.000, 0.146, 0.127, 0.040, 1.000),
    (1.378, 0.870, 0.000, 0.128, 0.106, 0.036, 0.900),
    (1.446, 0.843, 0.000, 0.107, 0.092, 0.036, 0.700),
    (1.511, 0.818, 0.000, 0.098, 0.097, 0.036, 0.500),
    (1.545, 0.806, 0.000, 0.106, 0.116, 0.038, 0.300),
    (1.591, 0.788, 0.000, 0.084, 0.101, 0.040, 0.100),
    (1.627, 0.762, 0.000, 0.055, 0.070, 0.040, 0.000),
    (1.646, 0.712, 0.000, 0.024, 0.032, 0.028, 0.000),
    (1.642, 0.652, 0.000, 0.003, 0.003, 0.003, 0.000),
];
const SHOULDERS: usize = 13;
const NECK: usize = 15;
const SKULL: usize = 18;
const EYE: usize = 20;
const BEAK: usize = 24;

/// The lower jaw, hung open, from its hinge to its tip.
const JAW: [Rib; 8] = [
    (1.080, 0.880, 0.000, 0.120, 0.030, 0.080, 0.0),
    (1.170, 0.830, 0.000, 0.154, 0.026, 0.105, 0.000),
    (1.264, 0.765, 0.000, 0.134, 0.022, 0.089, 0.000),
    (1.340, 0.708, 0.000, 0.099, 0.020, 0.076, 0.000),
    (1.416, 0.662, 0.000, 0.081, 0.018, 0.068, 0.000),
    (1.477, 0.632, 0.000, 0.073, 0.018, 0.059, 0.000),
    (1.534, 0.616, 0.000, 0.048, 0.020, 0.046, 0.000),
    (1.570, 0.622, 0.000, 0.004, 0.004, 0.005, 0.000),
];

impl Beast {
    /// The marks on the hide of the quilled hound: see `marks`. They were
    /// laid down while it was small and thin, so they are stripes.
    pub fn quilled_marks(seed: u64) -> Vec<f32> {
        marks(&SPINE, 0.42, seed)
    }

    /// The crest: quills down the spine, longest over the shoulders, and
    /// once more where the tail begins.
    fn crest(&mut self) {
        let long_at = |x: f32| {
            let mane = smooth(-0.35, 0.45, x) * smooth(1.32, 0.80, x);
            let fan = smooth(-1.75, -1.15, x) * smooth(-0.55, -0.98, x);
            0.060 + 0.185 * mane + 0.235 * fan
        };
        for k in 1..EYE {
            let (a, along, _, up) = Self::rib(&SPINE, k);
            let (b, _, aside, next) = Self::rib(&SPINE, k + 1);
            let many = (a.distance(b) / 0.033).round() as usize;
            for n in 0..many {
                let own = |salt: u64| lot(16 * k + n, salt);
                let t = (n as f32 + 0.8 * own(71)) / many as f32;
                let reach = SPINE[k].4 + (SPINE[k + 1].4 - SPINE[k].4) * t;
                let half = SPINE[k].3 + (SPINE[k + 1].3 - SPINE[k].3) * t;
                let out = up.lerp(next, t).normalize();
                // Every other one stands left, every other right.
                let off = [-0.16, 0.13, 0.0][(n + k) % 3] + 0.08 * (own(72) - 0.5);
                let root = a.lerp(b, t) + out * (reach * 0.95 - 0.008) + aside * half * off;
                let long = long_at(root.x) * (0.62 + 0.62 * own(73));
                let lean = 0.95 + 0.55 * own(74);
                let way = (out - along * lean + aside * off * 1.1).normalize();
                let pale = if own(75) > 0.86 { TAWNY } else { SOOT * 1.1 };
                self.quill(
                    root,
                    way,
                    long,
                    0.010 + 0.045 * long,
                    Hide::Horn,
                    (SOOT, pale),
                );
            }
        }
    }

    /// Locks of fur that hang out of the line of the body.
    fn locks(&mut self) {
        for s in [-1.0f32, 1.0] {
            // The ruff, down the side of the neck and behind the jaw: broad
            // locks, laid over each other.
            for n in 0..21 {
                let own = |salt: u64| lot(n, salt) - 0.5;
                let (row, t) = (n / 7, (n % 7) as f32 / 6.0);
                let x = 0.84 + 0.11 * row as f32 + 0.03 * own(81);
                let (s1, c1) = (0.75 - 2.10 * t + 0.14 * own(82)).sin_cos();
                let k = SPINE.iter().rposition(|r| r.0 <= x).unwrap_or(NECK);
                let r = SPINE[k];
                let reach = if s1 > 0.0 { r.4 } else { r.5 };
                let root = Vec3::new(x, r.1 + s1 * reach * 0.93, c1 * r.3 * 0.93 * s);
                let way = Vec3::new(-0.97, 0.14 * s1 - 0.22, 0.20 * c1 * s).normalize();
                let long = 0.170 + 0.05 * own(83);
                let tint = (BACK * 0.75).lerp(TAWNY * 0.85, smooth(0.5, -0.5, s1));
                let tint = tint.lerp(CREAM, 0.7 * smooth(0.0, -0.9, s1));
                self.quill(
                    root,
                    way,
                    long,
                    0.052,
                    Hide::Fur,
                    (tint * 0.80, tint * 1.10),
                );
            }
        }
    }

    /// The open mouth: the lower jaw, the skin of its corners, the tongue and
    /// the teeth; and eyes, ears and nose.
    fn snarl(&mut self, sides: (usize, usize)) {
        self.mantle(&JAW, (-0.27, 0.27), sides.0, |k, s| {
            if k >= 5 {
                return (Hide::Horn, DARK * 2.4, 0.0);
            }
            let tint = TAWNY.lerp(CREAM, smooth(0.0, -0.8, s));
            let tint = tint.lerp(RED, 0.45 * smooth(3.0, 0.0, k as f32));
            (Hide::Fur, tint, 0.0)
        });
        self.mantle(&JAW, (0.27, 0.73), sides.1, |_, _| (Hide::Bare, GUM, 0.0));
        self.limb(
            &[
                (Vec3::new(1.130, 0.862, 0.0), 0.030),
                (Vec3::new(1.256, 0.800, 0.0), 0.040),
                (Vec3::new(1.348, 0.742, 0.0), 0.034),
                (Vec3::new(1.424, 0.712, 0.0), 0.024),
                (Vec3::new(1.462, 0.712, 0.0), 0.0),
            ],
            6,
            Hide::Bare,
            (RED * 0.5, RED * 1.05),
            None,
        );
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            // The skin between the jaws, folded back where they meet.
            let over = [
                (1.110, 0.880, 0.140),
                (1.230, 0.900, 0.144),
                (1.298, 0.876, 0.118),
            ];
            let fold = [
                (1.100, 0.865, 0.136),
                (1.170, 0.858, 0.122),
                (1.215, 0.838, 0.098),
            ];
            let under = [
                (1.110, 0.850, 0.128),
                (1.200, 0.808, 0.130),
                (1.268, 0.768, 0.116),
            ];
            let [over, fold, under] = [(over, 1.0), (fold, 0.45), (under, 1.0)]
                .map(|(row, by)| row.map(|(x, y, z)| self.bare(at(x, y, z), GUM * by)));
            self.join(&over, &fold);
            self.join(&fold, &under);
            // A tusk above and one below that passes before it, and small
            // shearing teeth behind.
            for (x, y, z, long) in [
                (1.484, 0.796, 0.070, 0.105),
                (1.424, 0.822, 0.076, 0.040),
                (1.382, 0.840, 0.086, 0.052),
                (1.336, 0.860, 0.104, 0.060),
                (1.291, 0.880, 0.122, 0.044),
            ] {
                self.fang(at(x, y, z), long);
            }
            for (x, y, z, long) in [
                (1.503, 0.634, 0.050, 0.085),
                (1.416, 0.668, 0.064, 0.036),
                (1.363, 0.702, 0.074, 0.044),
                (1.310, 0.738, 0.092, 0.046),
            ] {
                self.fang(at(x, y, z), -long);
            }
            let look = Look {
                iris: Vec3::new(0.330, 0.170, 0.012),
                wide: 0.56,
                sallow: 0.0,
                lids: SOOT * 1.1,
            };
            self.sunk_eye(at(1.316, 0.938, 0.117), 0.031, s, 0.0, look);
            self.tube(
                &[
                    (at(1.392, 0.912, 0.094), 0.006),
                    (at(1.350, 0.958, 0.114), 0.020),
                    (at(1.292, 0.984, 0.132), 0.025),
                    (at(1.190, 0.992, 0.146), 0.004),
                ],
                9,
                Hide::Fur,
                (SOOT * 0.8, SOOT * 0.8),
            );
            let nose = at(1.566, 0.832, 0.054);
            self.tube(
                &[(nose, 0.012), (nose + at(0.004, 0.003, 0.010), 0.007)],
                5,
                Hide::Bare,
                (DARK * 0.6, DARK * 0.2),
            );
            // Round ears, laid half back.
            let root = at(1.120, 1.055, 0.108);
            self.ear(
                root,
                root + at(-0.075, 0.150, 0.085),
                [0.034, 0.062, 0.066, 0.046, 0.012],
                Vec3::X * -0.70,
                (BACK * 1.2, GUM * 0.9),
            );
        }
    }

    /// The quilled hound, in metres, standing on the ground in mid-stride,
    /// its head towards x.
    pub fn quilled_hound(crunched: bool) -> Self {
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        let sides = if crunched { (8, 4) } else { (14, 6) };
        b.mantle(&SPINE, (0.16, 0.84), sides.0, |k, s| {
            let top = smooth(-0.55, 0.80, s);
            let base = TAWNY.lerp(BACK, top);
            if k >= BEAK {
                return (Hide::Horn, DARK * 2.6, 0.0);
            }
            if k >= SKULL {
                // A dark mask down the nose and round the eye, and a red
                // brow, as birds have.
                let mask = smooth(EYE as f32 - 1.0, BEAK as f32, k as f32);
                let brow = 1.0 - (k as f32 - EYE as f32).abs() / 2.0;
                let brow = brow.max(0.0) * smooth(-0.05, 0.40, s) * smooth(1.05, 0.90, s);
                let tint = base.lerp(SOOT * 1.3, 0.80 * mask).lerp(RED, 0.85 * brow);
                return (Hide::Fur, tint, 0.0);
            }
            // Fur wears thin along the tail, down to the scales.
            let hide = if k < 5 { Hide::Beads } else { Hide::Fur };
            let shows = if k >= NECK { 0.25 } else { 0.75 + 0.25 * top };
            (hide, base, shows)
        });
        b.mantle(&SPINE, (-0.16, 0.16), sides.1, |k, s| {
            if k >= BEAK {
                return (Hide::Horn, DARK * 1.6, 0.0);
            }
            if k > SKULL {
                return (Hide::Bare, GUM, 0.0);
            }
            let tint = TAWNY.lerp(CREAM, smooth(-0.45, -0.95, s));
            // The bare throat is red.
            let throat = smooth(SHOULDERS as f32, SKULL as f32, k as f32);
            let hide = if k < 5 { Hide::Bands } else { Hide::Fur };
            (hide, tint.lerp(RED, 0.60 * throat), 0.10)
        });
        b.snarl(sides);
        b.crest();
        b.locks();
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            // The fore legs are a hyena's: long, straight, dark at the paw.
            // One reaches out and the other bears.
            let step = 0.15 * s;
            let paw = at(0.470 + step, 0.050, 0.180);
            let from = b.corners.len();
            b.limb(
                &[
                    (at(0.440, 1.050, 0.090), 0.050),
                    (at(0.450, 0.960, 0.130), 0.130),
                    (at(0.440, 0.850, 0.160), 0.132),
                    (at(0.390 + 0.2 * step, 0.740, 0.176), 0.100),
                    (at(0.350 + 0.4 * step, 0.630, 0.184), 0.078),
                    (at(0.390 + 0.6 * step, 0.500, 0.184), 0.066),
                    (at(0.430 + 0.8 * step, 0.340, 0.180), 0.048),
                    (at(0.440 + 0.9 * step, 0.240, 0.178), 0.052),
                    (at(0.436 + step, 0.140, 0.178), 0.046),
                    (at(0.452 + step, 0.072, 0.179), 0.054),
                    (paw + Vec3::X * 0.045, 0.044),
                ],
                10,
                Hide::Fur,
                (TAWNY, TAWNY * 0.9),
                Some((0.10, 0.34)),
            );
            for c in &mut b.corners[from..] {
                c.tint = c.tint.lerp(SOOT, 0.88 * smooth(0.42, 0.12, c.at.y));
                c.tint = c.tint.lerp(BACK * 0.62, 0.95 * smooth(0.56, 0.90, c.at.y));
                c.on_marks[2] *= smooth(1.0, 0.80, c.at.y);
            }
            for n in 0..4 {
                let turn = (n as f32 / 3.0 - 0.5) * 0.95 + 0.06 * s;
                let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                let root = paw + out * 0.030 - Vec3::Y * 0.010;
                let end = root + out * 0.082 - Vec3::Y * 0.012;
                b.limb(
                    &[
                        (root, 0.030),
                        (root.lerp(end, 0.6) + Vec3::Y * 0.010, 0.032),
                        (end, 0.022),
                    ],
                    8,
                    Hide::Fur,
                    (SOOT * 1.2, SOOT * 1.1),
                    None,
                );
                b.claw(end, out, Vec3::NEG_Y, 0.014, 0.050);
            }
            // The hind legs are the dinosaur's: a great thigh, a bare shank,
            // and three long toes with a short one behind.
            let step = -0.17 * s;
            let from = b.corners.len();
            let toes = at(-0.420 + step, 0.052, 0.200);
            b.limb(
                &[
                    (at(-0.560, 0.930, 0.070), 0.050),
                    (at(-0.560, 0.860, 0.110), 0.150),
                    (at(-0.520 + 0.1 * step, 0.760, 0.150), 0.186),
                    (at(-0.440 + 0.3 * step, 0.650, 0.180), 0.160),
                    (at(-0.350 + 0.5 * step, 0.555, 0.200), 0.110),
                    (at(-0.380 + 0.7 * step, 0.470, 0.206), 0.084),
                    (at(-0.480 + 0.85 * step, 0.370, 0.206), 0.062),
                    (at(-0.570 + step, 0.285, 0.204), 0.046),
                    (at(-0.590 + step, 0.235, 0.202), 0.050),
                    (at(-0.540 + step, 0.160, 0.200), 0.038),
                    (toes, 0.048),
                ],
                10,
                Hide::Fur,
                (TAWNY * 0.95, TAWNY),
                Some((0.14, 0.40)),
            );
            for c in &mut b.corners[from..] {
                let bare = smooth(0.50, 0.36, c.at.y);
                c.tint = c.tint.lerp(SHANK, bare);
                c.tint = c.tint.lerp(BACK * 0.62, 0.95 * smooth(0.50, 0.80, c.at.y));
                c.on_marks[2] *= 1.0 - bare;
                if c.at.y < 0.43 {
                    c.hide = Hide::Bosses;
                }
            }
            for (turn, long) in [
                (-0.46f32, 0.150f32),
                (0.0, 0.195),
                (0.46, 0.160),
                (2.85, 0.070),
            ] {
                let turn = turn * s + 0.05 * s;
                let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                let root = toes + out * 0.022;
                let end = root + out * long - Vec3::Y * 0.024;
                b.limb(
                    &[
                        (root, 0.034),
                        (root.lerp(end, 0.50) + Vec3::Y * 0.016, 0.031),
                        (end, 0.024),
                    ],
                    8,
                    Hide::Bands,
                    (SHANK, SHANK * 0.85),
                    None,
                );
                b.claw(end, out, Vec3::NEG_Y, 0.021, 0.085);
            }
        }
        for c in &mut b.corners {
            if c.hide != Hide::Bare {
                c.tint = c.tint.lerp(MUD, 0.45 * smooth(0.16, 0.0, c.at.y));
            }
        }
        b.trimmed()
    }
}
