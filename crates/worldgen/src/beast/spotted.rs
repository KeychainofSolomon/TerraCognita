//! The burrow leopard: a wombat with a leopard's coat, tail and temper. The
//! wombat's are the barrel of the body, carried low on short strong legs, the
//! blunt wide head, the bare nose, the digging claws, and the rump, hard as a
//! board, with which it shuts its burrow behind it. The leopard's are the
//! rosettes, the long tail, the shoulders, and what it has in its mouth.

use super::frame::Joints;
use super::motion::Limb;
use super::{ALONG, AROUND, Beast, DARK, Dice, Hide, Look, MUD, Rib, lengths, lot, smooth};
use crate::seed::mix;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

const BACK: Vec3 = Vec3::new(0.205, 0.116, 0.042);
const GOLD: Vec3 = Vec3::new(0.315, 0.196, 0.078);
const CREAM: Vec3 = Vec3::new(0.400, 0.325, 0.215);
const SOOT: Vec3 = Vec3::new(0.018, 0.014, 0.013);
const NOSE: Vec3 = Vec3::new(0.060, 0.036, 0.034);
const BOARD: Vec3 = Vec3::new(0.115, 0.074, 0.048);

/// From the tip of the tail to the nose.
const SPINE: [Rib; 28] = [
    (-1.760, 0.500, 0.230, 0.010, 0.010, 0.010, 0.0),
    (-1.690, 0.420, 0.215, 0.034, 0.034, 0.034, 0.0),
    (-1.570, 0.310, 0.170, 0.040, 0.040, 0.040, 0.0),
    (-1.400, 0.240, 0.110, 0.041, 0.041, 0.041, 0.0),
    (-1.210, 0.250, 0.055, 0.043, 0.043, 0.043, 0.0),
    (-1.040, 0.330, 0.015, 0.048, 0.048, 0.050, 0.0),
    (-0.910, 0.440, 0.000, 0.066, 0.060, 0.076, 0.0),
    (-0.830, 0.505, 0.000, 0.140, 0.110, 0.160, 0.2),
    (-0.750, 0.520, 0.000, 0.225, 0.180, 0.225, 0.4),
    (-0.610, 0.510, 0.000, 0.275, 0.220, 0.262, 0.2),
    (-0.420, 0.495, 0.000, 0.300, 0.232, 0.280, 0.0),
    (-0.200, 0.490, 0.000, 0.306, 0.228, 0.286, 0.0),
    (0.020, 0.495, 0.000, 0.300, 0.220, 0.274, 0.0),
    (0.220, 0.512, 0.000, 0.294, 0.228, 0.258, 0.0),
    (0.390, 0.535, 0.000, 0.276, 0.236, 0.244, 0.0),
    (0.530, 0.552, 0.000, 0.240, 0.206, 0.224, 0.0),
    (0.640, 0.562, 0.000, 0.214, 0.172, 0.196, 0.0),
    (0.740, 0.570, 0.000, 0.208, 0.160, 0.150, 0.1),
    (0.830, 0.570, 0.000, 0.212, 0.158, 0.088, 0.4),
    (0.910, 0.560, 0.000, 0.200, 0.146, 0.056, 0.7),
    (0.980, 0.545, 0.000, 0.172, 0.120, 0.044, 0.7),
    (1.040, 0.528, 0.000, 0.140, 0.092, 0.040, 0.4),
    (1.095, 0.514, 0.000, 0.126, 0.080, 0.044, 0.2),
    (1.150, 0.503, 0.000, 0.116, 0.074, 0.050, 0.0),
    (1.195, 0.494, 0.000, 0.094, 0.062, 0.050, 0.0),
    (1.225, 0.486, 0.000, 0.058, 0.044, 0.042, 0.0),
    (1.238, 0.480, 0.000, 0.024, 0.020, 0.022, 0.0),
    (1.241, 0.478, 0.000, 0.004, 0.004, 0.004, 0.0),
];
const MOUTH: Vec3 = Vec3::new(0.150, 0.036, 0.034);
const NECK: usize = 16;
const SKULL: usize = 18;
const MUZZLE: usize = 22;

/// Where its bones lie in it.
fn joints() -> Joints {
    let v = Vec3::new;
    let limb = |s: f32, step: f32, places: [(f32, f32, f32, f32); 5]| {
        places.map(|(x, much, y, z)| v(x + much * step * s, y, z * s))
    };
    let hind = [
        (-0.585, 0.0, 0.560, 0.175),
        (-0.440, 0.55, 0.300, 0.248),
        (-0.550, 1.0, 0.100, 0.260),
        (-0.440, 1.0, 0.046, 0.262),
        (-0.325, 1.0, 0.028, 0.262),
    ];
    let fore = [
        (0.375, 0.0, 0.620, 0.180),
        (0.345, 0.4, 0.350, 0.250),
        (0.432, 0.8, 0.145, 0.255),
        (0.500, 1.0, 0.044, 0.255),
        (0.600, 1.0, 0.026, 0.255),
    ];
    Joints {
        back: [
            v(-0.620, 0.520, 0.0),
            v(-0.340, 0.500, 0.0),
            v(-0.020, 0.500, 0.0),
            v(0.300, 0.530, 0.0),
            v(0.580, 0.560, 0.0),
            v(0.790, 0.575, 0.0),
            v(1.110, 0.515, 0.0),
        ],
        jaw: (v(0.830, 0.505, 0.0), v(1.090, 0.470, 0.0)),
        ear: (v(0.800, 0.680, 0.142), v(0.776, 0.764, 0.192)),
        tail: [
            (v(-0.830, 0.505, 0.0), 0.150),
            (v(-0.975, 0.385, 0.008), 0.060),
            (v(-1.125, 0.290, 0.035), 0.045),
            (v(-1.305, 0.245, 0.082), 0.042),
            (v(-1.485, 0.275, 0.140), 0.041),
            (v(-1.630, 0.360, 0.192), 0.037),
            (v(-1.760, 0.500, 0.230), 0.010),
        ],
        limbs: [
            limb(-1.0, -0.13, hind),
            limb(1.0, -0.13, hind),
            limb(-1.0, 0.10, fore),
            limb(1.0, 0.10, fore),
        ],
        step: [0.13, -0.13, -0.10, 0.10],
        winged: false,
        hops: false,
        hands: false,
    }
}

impl Beast {
    /// The rosettes, laid out as `marks` are: rings with a gap or two, dark
    /// within, that shrink to spots on neck and head, and run together into
    /// rings where the tail is thin.
    pub fn rosettes(seed: u64) -> Vec<f32> {
        let way = lengths(&SPINE);
        let whole = way[way.len() - 1];
        // One middle to every so much hide, each pushed off its place.
        let mut dice = Dice(mix(seed ^ 0x5007_7ed0));
        let mut spots: Vec<(Vec2, f32, f32)> = Vec::new();
        let round = 1.75f32;
        let step = 0.128f32;
        for j in 0..(whole / step) as i32 + 1 {
            for i in 0..(round / step) as i32 {
                let half = 0.5 * f32::from(u8::from(j % 2 == 0));
                let at = Vec2::new(
                    (i as f32 + half + 0.62 * (dice.roll() - 0.5)) * step,
                    (j as f32 + 0.62 * (dice.roll() - 0.5)) * step,
                );
                spots.push((at, 0.80 + 0.40 * dice.roll(), dice.roll() * TAU));
            }
        }
        let mut out = vec![0.0; AROUND * ALONG];
        for j in 0..ALONG {
            let v = (j as f32 + 0.5) / ALONG as f32 * whole;
            // How far along its spine that is.
            let k = way.partition_point(|w| *w < v).clamp(1, way.len() - 1);
            let t = (v - way[k - 1]) / (way[k] - way[k - 1]).max(1e-6);
            let cut = k as f32 - 1.0 + t;
            let head = smooth(NECK as f32 - 2.0, SKULL as f32, cut);
            let tail = smooth(6.5, 4.0, cut);
            for i in 0..AROUND {
                let u = (i as f32 + 0.5) / AROUND as f32;
                let at = Vec2::new(u * round, v);
                let mut much = 0.0f32;
                for (mid, by, gap) in &spots {
                    let mut d = at - *mid;
                    d.x -= round * (d.x / round).round();
                    if d.y.abs() > 0.12 || d.x.abs() > 0.12 {
                        continue;
                    }
                    let turn = d.y.atan2(d.x);
                    // Neither round nor whole.
                    let wave = 1.0 + 0.16 * (turn * 3.0 + gap).sin() + 0.10 * (turn * 2.0).cos();
                    let far = d.length() / (0.055 * by * wave);
                    let ring = smooth(0.40, 0.56, far) * smooth(1.16, 0.98, far);
                    let open = smooth(0.0, 0.30, (turn * 2.0 + gap).sin() + 0.93);
                    let within = 0.36 * smooth(0.70, 0.45, far);
                    let rose = (ring * open).max(within);
                    let solid = smooth(0.62, 0.44, far);
                    much = much.max(rose + (solid - rose) * head);
                }
                // The tail wears bands, open below, and a black tip.
                let bands = (v / 0.098 * TAU * 0.5).sin().abs();
                let band = smooth(0.62, 0.86, bands);
                let tip = smooth(1.9, 0.9, cut);
                much += (band.max(tip) - much) * tail;
                out[j * AROUND + i] = much;
            }
        }
        out
    }

    /// Its head: jaws, fangs, nose, whiskers, eyes and ears.
    fn cat(&mut self, shut: f32) {
        let jaw = [
            (0.780, 0.468, 0.180, 0.090),
            (0.860, 0.486, 0.182, 0.094),
            (0.930, 0.502, 0.164, 0.086),
            (1.000, 0.498, 0.136, 0.076),
            (1.070, 0.482, 0.114, 0.066),
            (1.130, 0.466, 0.098, 0.056),
            (1.175, 0.454, 0.070, 0.042),
            (1.198, 0.450, 0.018, 0.014),
        ];
        self.opening_jaw(&jaw, Hide::Fur, (GOLD * 0.85, CREAM), MOUTH);
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            let lip: Vec<(Vec3, f32)> = [
                (1.236, 0.462, 0.004, 0.008),
                (1.208, 0.450, 0.062, 0.010),
                (1.150, 0.458, 0.112, 0.011),
                (1.080, 0.474, 0.126, 0.011),
                (1.000, 0.494, 0.154, 0.011),
                (0.930, 0.510, 0.180, 0.009),
                (0.880, 0.526, 0.196, 0.002),
            ]
            .map(|(x, y, z, half)| (at(x, y, z), half))
            .to_vec();
            self.lips(&lip);
            // The fangs are a hunter's, though it could live on roots.
            self.fang(at(1.150, 0.466, 0.100), 0.108);
            self.fang(at(1.085, 0.478, 0.116), 0.034);
            self.limb_is(Limb::Jaw);
            self.fang(at(1.182, 0.452, 0.066), -0.052);
            self.limb_is(Limb::Head);
            // Pads that the whiskers stand in.
            self.limb(
                &[
                    (at(1.060, 0.512, 0.096), 0.024),
                    (at(1.120, 0.496, 0.094), 0.043),
                    (at(1.180, 0.484, 0.068), 0.044),
                    (at(1.222, 0.480, 0.030), 0.026),
                ],
                9,
                Hide::Fur,
                (CREAM * 0.95, CREAM),
                None,
            );
            for n in 0..5 {
                let own = |salt: u64| lot(n + 9 * usize::from(s > 0.0), salt) - 0.5;
                let root = at(1.110 + 0.022 * n as f32, 0.486 + 0.022 * own(91), 0.128);
                let way = at(-0.55 + 0.14 * n as f32, 0.10 + 0.55 * own(92), 1.0).normalize();
                self.quill(
                    root,
                    way,
                    0.175 + 0.05 * own(93),
                    0.0030,
                    Hide::Bare,
                    (CREAM * 0.9, CREAM * 1.1),
                );
            }
            let look = Look {
                iris: Vec3::new(0.300, 0.270, 0.030),
                wide: 0.74,
                sallow: 0.0,
                lids: SOOT * 1.3,
            };
            self.turned_eye(at(1.012, 0.606, 0.104), 0.031, s, (shut, 0.78), look);
            // A heavy brow.
            let brow = [
                (1.062, 0.592, 0.074, 0.006),
                (1.022, 0.632, 0.096, 0.017),
                (0.962, 0.650, 0.130, 0.020),
                (0.880, 0.650, 0.160, 0.003),
            ]
            .map(|(x, y, z, half)| (at(x, y, z), half));
            self.tube(&brow, 8, Hide::Fur, (BACK * 0.7, BACK * 0.7));
            let root = at(0.800, 0.690, 0.142);
            self.limb_is(Limb::Ear(usize::from(s > 0.0)));
            self.ear(
                root,
                root + at(-0.024, 0.074, 0.050),
                [0.050, 0.064, 0.060, 0.042, 0.014],
                Vec3::X * -0.60,
                (SOOT * 1.8, CREAM * 0.55),
            );
            self.limb_is(Limb::Head);
            // The ruff of an old male, back along the cheek.
            for n in 0..12 {
                let own = |salt: u64| lot(n, salt) - 0.5;
                let (row, t) = (n / 6, (n % 6) as f32 / 5.0);
                let (up, out) = (0.42 - 1.75 * t + 0.16 * own(94)).sin_cos();
                let x = 0.845 - 0.085 * row as f32 + 0.03 * own(95);
                let root = at(x, 0.560 + 0.150 * up, 0.196 * out.max(0.2));
                let way = at(-0.92, 0.22 * up - 0.12, 0.34 * out).normalize();
                let tint = GOLD.lerp(CREAM, smooth(0.2, -0.7, up));
                self.quill(
                    root,
                    way,
                    0.125 + 0.04 * own(96),
                    0.040,
                    Hide::Fur,
                    (tint * 0.78, tint * 1.08),
                );
            }
        }
        // The nose is a wombat's: broad, bare and wet.
        self.limb(
            &[
                (Vec3::new(1.180, 0.548, 0.0), 0.030),
                (Vec3::new(1.216, 0.532, 0.0), 0.046),
                (Vec3::new(1.244, 0.512, 0.0), 0.040),
                (Vec3::new(1.254, 0.492, 0.0), 0.016),
            ],
            9,
            Hide::Cracks,
            (NOSE, NOSE * 1.3),
            None,
        );
        for s in [-1.0f32, 1.0] {
            let hole = Vec3::new(1.262, 0.512, 0.019 * s);
            self.tube(
                &[(hole, 0.011), (hole + Vec3::X * 0.014, 0.007)],
                6,
                Hide::Bare,
                (DARK * 0.5, DARK * 0.1),
            );
        }
    }

    /// The burrow leopard, in metres, on the ground in mid-stride, its head
    /// towards x.
    pub fn burrow_leopard(crunched: bool) -> Self {
        Self::leopard(crunched, 0.0).framed(&joints(), &Self::leopard(crunched, 1.0))
    }

    fn leopard(crunched: bool, shut: f32) -> Self {
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        let sides = if crunched { (9, 4) } else { (15, 6) };
        b.mantle(&SPINE, (0.16, 0.84), sides.0, |k, s| {
            let top = smooth(-0.45, 0.85, s);
            let base = CREAM.lerp(GOLD, smooth(-0.70, -0.10, s)).lerp(BACK, top);
            if (7..=9).contains(&k) {
                // The board behind, where the hair is worn off.
                let bare = [0.95, 0.90, 0.30][k - 7] * smooth(-0.55, -0.10, s);
                let hide = if k < 9 { Hide::Cracks } else { Hide::Fur };
                return (hide, base.lerp(BOARD, bare), 1.0 - bare);
            }
            if k >= MUZZLE {
                return (Hide::Fur, base.lerp(CREAM * 0.8, 0.45), 0.0);
            }
            let shows = 1.0 - 0.55 * smooth(SKULL as f32, MUZZLE as f32 - 1.0, k as f32);
            (Hide::Fur, base, shows)
        });
        b.mantle(&SPINE, (-0.16, 0.16), sides.1, |k, s| {
            if k > SKULL {
                return (Hide::Bare, DARK * 0.6, 0.0);
            }
            let tint = GOLD.lerp(CREAM, smooth(-0.40, -0.90, s));
            (Hide::Fur, tint, 0.45)
        });
        b.cat(shut);
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            let side = usize::from(s > 0.0);
            b.limb_is(Limb::Arm(side));
            // Fore legs: shoulders like a leopard's on arms like a digger's.
            let step = 0.10 * s;
            let paw = at(0.480 + step, 0.052, 0.255);
            let from = b.corners.len();
            b.limb(
                &[
                    (at(0.330, 0.720, 0.110), 0.050),
                    (at(0.360, 0.650, 0.165), 0.120),
                    (at(0.385, 0.550, 0.212), 0.142),
                    (at(0.380 + 0.2 * step, 0.440, 0.238), 0.124),
                    (at(0.345 + 0.4 * step, 0.340, 0.250), 0.098),
                    (at(0.385 + 0.6 * step, 0.250, 0.254), 0.092),
                    (at(0.430 + 0.8 * step, 0.150, 0.255), 0.078),
                    (paw + Vec3::new(-0.020, 0.028, 0.0), 0.076),
                    (paw + Vec3::X * 0.050, 0.060),
                ],
                12,
                Hide::Fur,
                (GOLD, GOLD * 1.05),
                Some((0.52, 0.72)),
            );
            b.stained(from);
            b.digging(paw, s, 5, 0.105);
            b.limb_is(Limb::Leg(side));
            // Hind legs: short, and flat on the sole.
            let step = -0.13 * s;
            let sole = at(-0.470 + step, 0.050, 0.262);
            let from = b.corners.len();
            b.limb(
                &[
                    (at(-0.600, 0.650, 0.120), 0.050),
                    (at(-0.590, 0.570, 0.170), 0.140),
                    (at(-0.545 + 0.2 * step, 0.450, 0.214), 0.166),
                    (at(-0.470 + 0.5 * step, 0.330, 0.246), 0.136),
                    (at(-0.470 + 0.7 * step, 0.230, 0.258), 0.098),
                    (at(-0.540 + 0.95 * step, 0.140, 0.260), 0.076),
                    (at(-0.555 + step, 0.080, 0.261), 0.066),
                    (sole, 0.064),
                    (sole + Vec3::X * 0.080, 0.050),
                ],
                12,
                Hide::Fur,
                (GOLD, GOLD),
                Some((0.30, 0.50)),
            );
            b.stained(from);
            b.digging(sole + Vec3::X * 0.030, s, 4, 0.062);
        }
        // Blunt: both of them have short faces, and it has the shorter.
        for c in &mut b.corners {
            let past = (c.at.x - 0.88).max(0.0);
            c.at.x -= 0.36 * past;
            c.at.y += 0.030 * smooth(0.0, 0.30, past);
        }
        for c in &mut b.corners {
            if c.hide != Hide::Bare {
                c.tint = c.tint.lerp(MUD, 0.62 * smooth(0.16, 0.0, c.at.y));
            }
        }
        b.trimmed()
    }

    /// Legs are pale within and below, and lose their marks at the paw.
    fn stained(&mut self, from: usize) {
        for c in &mut self.corners[from..] {
            c.tint = c.tint.lerp(CREAM * 0.8, 0.5 * smooth(0.30, 0.10, c.at.y));
            c.tint = c.tint.lerp(BACK, 0.7 * smooth(0.45, 0.66, c.at.y));
            c.on_marks[2] = 0.95 * smooth(0.06, 0.16, c.at.y);
        }
    }

    /// Toes with claws to dig with.
    fn digging(&mut self, paw: Vec3, s: f32, many: usize, long: f32) {
        for n in 0..many {
            let turn = (n as f32 / (many - 1) as f32 - 0.5) * 1.15 + 0.08 * s;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let root = paw + out * 0.036 - Vec3::Y * 0.010;
            let end = root + out * 0.066 - Vec3::Y * 0.010;
            self.limb(
                &[
                    (root, 0.034),
                    (root.lerp(end, 0.6) + Vec3::Y * 0.008, 0.034),
                    (end, 0.024),
                ],
                8,
                Hide::Fur,
                (GOLD * 0.75, GOLD * 0.6),
                None,
            );
            self.claw(end, out, Vec3::NEG_Y, 0.016, long);
        }
    }
}
