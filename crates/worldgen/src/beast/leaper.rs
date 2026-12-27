//! The croc leaper: a kangaroo that went the way of a crocodile, or the other
//! way round. The kangaroo's are the stance, the thighs and the long feet,
//! the small arms, the ears, and the fur on belly, breast and leg. The
//! crocodile's are the jaws and all that is in them, eyes that sit on top of
//! the skull, the armour down the back, and the tail, which it stands on and
//! strikes with.

use super::frame::Joints;
use super::motion::Limb;
use super::{Beast, DARK, Hide, Look, MUD, Rib, lot, smooth};
use glam::Vec3;

const ARMOUR: Vec3 = Vec3::new(0.040, 0.042, 0.022);
const OLIVE: Vec3 = Vec3::new(0.105, 0.098, 0.044);
const RUST: Vec3 = Vec3::new(0.200, 0.106, 0.050);
const SAND: Vec3 = Vec3::new(0.430, 0.325, 0.185);
const GUM: Vec3 = Vec3::new(0.105, 0.024, 0.022);

/// From the tip of the tail, along the ground, up the back and out to the
/// end of the snout.
const SPINE: [Rib; 29] = [
    (-2.080, 0.034, 0.240, 0.008, 0.010, 0.010, 0.0),
    (-1.860, 0.058, 0.190, 0.030, 0.046, 0.040, 0.0),
    (-1.600, 0.078, 0.120, 0.052, 0.070, 0.062, 0.0),
    (-1.330, 0.100, 0.055, 0.080, 0.094, 0.086, 0.0),
    (-1.060, 0.138, 0.015, 0.112, 0.118, 0.116, 0.0),
    (-0.810, 0.230, 0.000, 0.146, 0.140, 0.146, 0.0),
    (-0.620, 0.385, 0.000, 0.178, 0.156, 0.170, 0.0),
    (-0.480, 0.570, 0.000, 0.212, 0.170, 0.196, 0.0),
    (-0.375, 0.750, 0.000, 0.240, 0.176, 0.220, 0.0),
    (-0.285, 0.915, 0.000, 0.246, 0.172, 0.232, 0.0),
    (-0.190, 1.075, 0.000, 0.232, 0.166, 0.226, 0.0),
    (-0.090, 1.225, 0.000, 0.214, 0.162, 0.212, 0.0),
    (0.010, 1.365, 0.000, 0.206, 0.162, 0.200, 0.0),
    (0.100, 1.490, 0.000, 0.190, 0.158, 0.180, 0.0),
    (0.175, 1.600, 0.000, 0.156, 0.138, 0.152, 0.0),
    (0.245, 1.700, 0.000, 0.132, 0.120, 0.130, 0.0),
    (0.325, 1.785, 0.000, 0.124, 0.110, 0.122, 0.1),
    (0.410, 1.840, 0.000, 0.136, 0.106, 0.110, 0.3),
    (0.500, 1.862, 0.000, 0.156, 0.102, 0.070, 0.6),
    (0.590, 1.860, 0.000, 0.158, 0.098, 0.044, 0.9),
    (0.680, 1.842, 0.000, 0.138, 0.076, 0.038, 1.0),
    (0.780, 1.820, 0.000, 0.106, 0.056, 0.036, 0.9),
    (0.900, 1.798, 0.000, 0.088, 0.048, 0.034, 0.8),
    (1.030, 1.778, 0.000, 0.082, 0.044, 0.034, 0.8),
    (1.150, 1.762, 0.000, 0.076, 0.044, 0.034, 0.7),
    (1.240, 1.752, 0.000, 0.084, 0.054, 0.036, 0.5),
    (1.300, 1.744, 0.000, 0.072, 0.048, 0.034, 0.3),
    (1.332, 1.738, 0.000, 0.036, 0.026, 0.022, 0.0),
    (1.338, 1.736, 0.000, 0.004, 0.004, 0.004, 0.0),
];
const HIPS: usize = 9;
const NECK: usize = 14;
const SKULL: usize = 18;

/// The lower jaw, a hand open: from its hinge to its tip.
const JAW: [Rib; 8] = [
    (0.420, 1.770, 0.000, 0.126, 0.030, 0.070, 0.0),
    (0.530, 1.755, 0.000, 0.150, 0.026, 0.078, 0.0),
    (0.660, 1.712, 0.000, 0.126, 0.020, 0.062, 0.0),
    (0.800, 1.664, 0.000, 0.094, 0.016, 0.048, 0.0),
    (0.950, 1.618, 0.000, 0.076, 0.014, 0.040, 0.0),
    (1.110, 1.576, 0.000, 0.068, 0.014, 0.036, 0.0),
    (1.220, 1.554, 0.000, 0.058, 0.016, 0.034, 0.0),
    (1.262, 1.552, 0.000, 0.006, 0.005, 0.006, 0.0),
];

fn on_jaw(x: f32) -> (f32, f32) {
    let k = JAW.partition_point(|r| r.0 <= x).clamp(1, JAW.len() - 1);
    let (a, b) = (&JAW[k - 1], &JAW[k]);
    let t = ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * t;
    (mix(a.1, b.1) + 0.5 * mix(a.4, b.4), mix(a.3, b.3))
}

fn on_snout(x: f32) -> (f32, f32) {
    let k = SPINE[SKULL..].partition_point(|r| r.0 <= x) + SKULL;
    let k = k.clamp(SKULL + 1, SPINE.len() - 1);
    let (a, b) = (&SPINE[k - 1], &SPINE[k]);
    let t = ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * t;
    (mix(a.1, b.1) - 0.8 * mix(a.5, b.5), mix(a.3, b.3))
}

/// Where its bones lie in it.
fn joints() -> Joints {
    let v = Vec3::new;
    let leg = |s: f32| {
        let step = 0.05 * s;
        [
            v(-0.220, 0.850, 0.205 * s),
            v(0.060 + 0.35 * step, 0.560, 0.276 * s),
            v(-0.420 + step, 0.110, 0.270 * s),
            v(0.080 + step, 0.050, 0.290 * s),
            v(0.290 + step, 0.036, 0.296 * s),
        ]
    };
    let arm = |s: f32| {
        let up = 0.05 * s;
        [
            v(0.118, 1.475, 0.155 * s),
            v(0.170, 1.215 + 0.5 * up, 0.242 * s),
            v(0.440, 1.235 + up, 0.200 * s),
            v(0.505, 1.231 + up, 0.200 * s),
            v(0.590, 1.180 + up, 0.200 * s),
        ]
    };
    Joints {
        back: [
            v(-0.430, 0.650, 0.0),
            v(-0.300, 0.890, 0.0),
            v(-0.130, 1.165, 0.0),
            v(0.055, 1.425, 0.0),
            v(0.245, 1.700, 0.0),
            v(0.430, 1.835, 0.0),
            v(1.330, 1.740, 0.0),
        ],
        jaw: (v(0.450, 1.780, 0.0), v(1.250, 1.556, 0.0)),
        ear: (v(0.415, 1.925, 0.090), v(0.310, 2.225, 0.175)),
        tail: [
            (v(-0.500, 0.540, 0.0), 0.190),
            (v(-0.730, 0.290, 0.0), 0.150),
            (v(-0.980, 0.160, 0.007), 0.120),
            (v(-1.260, 0.108, 0.040), 0.090),
            (v(-1.560, 0.081, 0.110), 0.066),
            (v(-1.840, 0.060, 0.186), 0.042),
            (v(-2.080, 0.034, 0.240), 0.012),
        ],
        limbs: [leg(-1.0), leg(1.0), arm(-1.0), arm(1.0)],
        step: [-0.05, 0.05, 0.0, 0.0],
        winged: false,
        hops: true,
        hands: false,
    }
}

impl Beast {
    /// The jaws, and what sits on the skull.
    fn crocodile(&mut self, sides: (usize, usize), shut: f32) {
        self.limb_is(Limb::Jaw);
        self.mantle(&JAW, (-0.27, 0.27), sides.0, |_, s| {
            let tint = OLIVE.lerp(SAND, smooth(0.1, -0.7, s));
            (Hide::Cracks, tint, 0.0)
        });
        self.mantle(&JAW, (0.27, 0.73), sides.1, |_, _| (Hide::Bare, GUM, 0.0));
        self.limb(
            &[
                (Vec3::new(0.520, 1.780, 0.0), 0.040),
                (Vec3::new(0.720, 1.712, 0.0), 0.046),
                (Vec3::new(0.930, 1.644, 0.0), 0.034),
                (Vec3::new(1.080, 1.600, 0.0), 0.0),
            ],
            6,
            Hide::Bare,
            (GUM * 1.2, GUM * 1.9),
            None,
        );
        self.limb_is(Limb::Head);
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            // Skin between the jaws where they meet.
            let over = [
                (0.450, 1.780, 0.128),
                (0.560, 1.812, 0.142),
                (0.640, 1.806, 0.130),
            ];
            let fold = [
                (0.440, 1.765, 0.124),
                (0.520, 1.780, 0.124),
                (0.575, 1.775, 0.108),
            ];
            let under = [
                (0.450, 1.770, 0.128),
                (0.550, 1.752, 0.140),
                (0.630, 1.728, 0.126),
            ];
            let [over, fold, under] = [(over, 0.9), (fold, 0.4), (under, 0.9)]
                .map(|(row, by)| row.map(|(x, y, z)| self.bare(at(x, y, z), GUM * by)));
            self.join(&over, &fold);
            self.join(&fold, &under);
            // Teeth of all lengths, above and below in each other's gaps.
            for n in 0..10 {
                let x = 0.690 + 0.063 * n as f32;
                let (y, wide) = on_snout(x);
                let long = 0.034 + 0.030 * lot(n, 151) + if n == 4 || n == 9 { 0.040 } else { 0.0 };
                self.fang(at(x, y, wide * 0.90), long);
            }
            self.limb_is(Limb::Jaw);
            for n in 0..9 {
                let x = 0.700 + 0.060 * n as f32;
                let (y, wide) = on_jaw(x);
                let long = 0.030 + 0.026 * lot(n, 152) + if n == 6 || n == 8 { 0.044 } else { 0.0 };
                self.fang(at(x, y, wide * 0.88), -long);
            }
            self.limb_is(Limb::Head);
            // Eyes on hills, to look out of the water with; it has kept them.
            self.limb(
                &[
                    (at(0.560, 1.930, 0.096), 0.030),
                    (at(0.606, 1.958, 0.100), 0.050),
                    (at(0.668, 1.948, 0.092), 0.040),
                    (at(0.716, 1.904, 0.078), 0.012),
                ],
                9,
                Hide::Cracks,
                (ARMOUR * 1.5, OLIVE),
                None,
            );
            let look = Look {
                iris: Vec3::new(0.330, 0.240, 0.016),
                wide: 0.80,
                sallow: 0.5,
                lids: ARMOUR * 1.2,
            };
            self.turned_eye(at(0.640, 1.944, 0.130), 0.031, s, (shut, 0.38), look);
            let nose = at(1.282, 1.796, 0.028);
            self.tube(
                &[(nose, 0.017), (nose + at(0.002, 0.012, 0.004), 0.010)],
                6,
                Hide::Bare,
                (DARK * 0.8, DARK * 0.15),
            );
            // A kangaroo's ears, and one of them has been bitten.
            let root = at(0.415, 1.925, 0.090);
            let long = if s > 0.0 { 1.0 } else { 0.86 };
            self.limb_is(Limb::Ear(usize::from(s > 0.0)));
            self.ear(
                root,
                root + at(-0.105, 0.300, 0.085) * long,
                [0.034, 0.064, 0.070, 0.044, 0.008],
                Vec3::X * -0.55,
                (RUST * 0.75, SAND * 0.55),
            );
            self.limb_is(Limb::Head);
        }
    }

    /// Keeled plates: two rows of high ones down the tail, that run together
    /// to one before its tip, and low ones over the back.
    fn armour(&mut self) {
        for k in 1..SKULL {
            let (a, along, aside, up) = Self::rib(&SPINE, k);
            let (b, _, _, next) = Self::rib(&SPINE, k + 1);
            let many = (a.distance(b) / 0.105).round().max(1.0) as usize;
            for n in 0..many {
                let own = |salt: u64| lot(8 * k + n, salt);
                let t = (n as f32 + 0.5) / many as f32;
                let at = k as f32 + t;
                let half = SPINE[k].3 + (SPINE[k + 1].3 - SPINE[k].3) * t;
                let reach = SPINE[k].4 + (SPINE[k + 1].4 - SPINE[k].4) * t;
                let up = up.lerp(next, t).normalize();
                let tail = smooth(9.0, 6.0, at);
                let rows: &[f32] = if at < 3.6 {
                    &[0.0]
                } else if at < HIPS as f32 {
                    &[-0.40, 0.40]
                } else if at < NECK as f32 {
                    &[-0.62, -0.22, 0.22, 0.62]
                } else {
                    &[-0.34, 0.34]
                };
                let high = 0.040 + 0.085 * tail * smooth(0.6, 3.0, at);
                for (row, off) in rows.iter().enumerate() {
                    let lift = (1.0 - off * off).sqrt();
                    let out = (up * lift + aside * *off).normalize();
                    let foot = a.lerp(b, t) + up * reach * lift * 0.97 + aside * half * off;
                    let by = 0.82 + 0.36 * own(161 + row as u64);
                    let tint = ARMOUR.lerp(OLIVE, 0.6 * own(165 + row as u64));
                    self.plate_up(foot, along, out, (0.060, 0.034, high * by), tint);
                }
            }
        }
    }

    /// One plate: a roof on four corners that leans back, on any slope.
    fn plate_up(&mut self, foot: Vec3, along: Vec3, out: Vec3, size: (f32, f32, f32), tint: Vec3) {
        let (long, wide, high) = size;
        let aside = along.cross(out).normalize_or(Vec3::Z);
        let sunk = foot - out * 0.022;
        let ring = [
            sunk + along * long,
            sunk + aside * wide,
            sunk - along * long,
            sunk - aside * wide,
        ];
        let top = foot + out * high - along * long * 0.7;
        for k in 0..4 {
            let own = 0.23 * k as f32;
            let worn = |b: &mut Self, at: Vec3, tint: Vec3, on_hide: [f32; 2]| {
                b.point(super::Corner {
                    at,
                    tint,
                    hide: Hide::Horn,
                    on_hide,
                    on_marks: [0.0; 3],
                })
            };
            let p = [
                worn(self, ring[(k + 1) % 4], tint * 0.75, [own, 0.0]),
                worn(self, ring[k], tint * 0.75, [own + 0.2, 0.0]),
                worn(self, top, tint * 2.2, [own + 0.1, 0.3]),
            ];
            self.triangles.extend(p);
        }
    }

    /// The croc leaper, in metres, standing on its feet and its tail, its
    /// head towards x.
    pub fn croc_leaper(crunched: bool) -> Self {
        Self::hopper(crunched, 0.0).framed(&joints(), &Self::hopper(crunched, 1.0))
    }

    fn hopper(crunched: bool, shut: f32) -> Self {
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        let sides = if crunched { (9, 5) } else { (15, 7) };
        // Scales above and behind, fur before and on the flank; between them
        // the edge is ragged.
        b.mantle(&SPINE, (0.18, 0.82), sides.0, |k, s| {
            let top = smooth(-0.35, 0.70, s);
            if k >= SKULL {
                return (Hide::Cracks, OLIVE.lerp(ARMOUR * 1.25, top), 0.0);
            }
            let tail = smooth(8.0, 5.0, k as f32);
            let fur = RUST.lerp(OLIVE, 0.35 * top);
            let scaled = OLIVE.lerp(ARMOUR, top);
            let much = smooth(0.05, 0.55, s + 0.18 * (lot(k, 171) - 0.5)).max(tail);
            let hide = if tail > 0.5 { Hide::Bosses } else { Hide::Fur };
            let band = if k % 2 == 0 { 0.70 } else { 1.0 };
            (
                hide,
                fur.lerp(scaled, much) * (1.0 - (1.0 - band) * tail),
                0.0,
            )
        });
        b.mantle(&SPINE, (-0.18, 0.18), sides.1, |k, s| {
            if k > SKULL {
                return (Hide::Bare, GUM * 0.8, 0.0);
            }
            let pale = SAND.lerp(RUST, smooth(-0.75, -0.35, s) * 0.8);
            if k < 7 {
                return (Hide::Bands, pale.lerp(OLIVE, 0.25), 0.0);
            }
            (Hide::Fur, pale, 0.0)
        });
        b.crocodile(sides, shut);
        b.limb_is(Limb::Trunk);
        b.armour();
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            let side = usize::from(s > 0.0);
            b.limb_is(Limb::Leg(side));
            // The hind legs are springs: a thigh as thick as the trunk, a long
            // shank, and a foot as long as that.
            let step = 0.05 * s;
            let heel = at(-0.430 + step, 0.092, 0.270);
            let ball = at(0.080 + step, 0.052, 0.290);
            let from = b.corners.len();
            b.limb(
                &[
                    (at(-0.330, 1.020, 0.120), 0.050),
                    (at(-0.300, 0.930, 0.170), 0.150),
                    (at(-0.200, 0.800, 0.225), 0.205),
                    (at(-0.060, 0.680, 0.258), 0.184),
                    (at(0.060 + 0.3 * step, 0.585, 0.274), 0.132),
                    (at(0.030 + 0.5 * step, 0.490, 0.278), 0.110),
                    (at(-0.110 + 0.7 * step, 0.370, 0.276), 0.090),
                    (at(-0.280 + 0.9 * step, 0.240, 0.272), 0.064),
                    (at(-0.405 + step, 0.145, 0.270), 0.054),
                    (heel, 0.058),
                ],
                12,
                Hide::Fur,
                (RUST, RUST * 0.9),
                None,
            );
            for c in &mut b.corners[from..] {
                let low = smooth(0.42, 0.22, c.at.y);
                c.tint = c.tint.lerp(OLIVE * 1.1, low);
                c.tint = c.tint.lerp(OLIVE, 0.6 * smooth(0.80, 1.0, c.at.y));
                let within = smooth(0.24, 0.10, c.at.z.abs()) * smooth(0.95, 0.70, c.at.y);
                c.tint = c.tint.lerp(SAND, 0.6 * within);
                if c.at.y < 0.30 {
                    c.hide = Hide::Bosses;
                }
            }
            b.limb(
                &[
                    (heel + Vec3::new(-0.020, 0.0, 0.0), 0.050),
                    (heel.lerp(ball, 0.25), 0.060),
                    (heel.lerp(ball, 0.60), 0.054),
                    (ball, 0.054),
                    (ball + Vec3::X * 0.050, 0.040),
                ],
                9,
                Hide::Bosses,
                (OLIVE, OLIVE * 0.9),
                None,
            );
            // One great toe, one beside it, and two small ones within.
            for (z, long, half, claw) in [
                (0.010f32, 0.180f32, 0.036f32, 0.125f32),
                (0.052, 0.115, 0.027, 0.075),
                (-0.040, 0.075, 0.018, 0.045),
            ] {
                let root = ball + at(0.020, -0.006, z);
                let out = at(1.0, 0.0, 1.2 * z).normalize();
                let end = root + out * long - Vec3::Y * 0.014;
                b.limb(
                    &[
                        (root, half),
                        (root.lerp(end, 0.55) + Vec3::Y * 0.010, half * 1.02),
                        (end, half * 0.72),
                    ],
                    8,
                    Hide::Bands,
                    (OLIVE * 0.95, ARMOUR * 1.4),
                    None,
                );
                b.claw(end, out, Vec3::NEG_Y, half * 0.66, claw);
            }
            b.limb_is(Limb::Arm(side));
            // The arms are small, held before the breast, and never still.
            let up = 0.05 * s;
            let wrist = at(0.440, 1.235 + up, 0.200);
            b.limb(
                &[
                    (at(0.090, 1.530, 0.110), 0.040),
                    (at(0.120, 1.470, 0.160), 0.086),
                    (at(0.140, 1.380, 0.200), 0.080),
                    (at(0.150, 1.280 + 0.3 * up, 0.232), 0.060),
                    (at(0.180, 1.200 + 0.6 * up, 0.244), 0.054),
                    (at(0.300, 1.205 + 0.8 * up, 0.226), 0.050),
                    (wrist, 0.034),
                    (wrist + Vec3::new(0.050, 0.0, 0.0), 0.038),
                ],
                10,
                Hide::Fur,
                (RUST, OLIVE * 1.1),
                None,
            );
            for n in 0..4 {
                let f = n as f32 / 3.0 - 0.5;
                let way = at(0.86, -0.32 - 0.10 * f, 0.62 * f).normalize();
                let root = wrist + Vec3::new(0.066, -0.004, 0.0) + at(0.0, 0.0, 0.046 * f);
                let end = root + way * 0.066;
                b.limb(
                    &[
                        (root, 0.015),
                        (root.lerp(end, 0.5) + Vec3::Y * 0.006, 0.0145),
                        (end, 0.011),
                    ],
                    6,
                    Hide::Bands,
                    (OLIVE, ARMOUR * 1.4),
                    None,
                );
                let way = (way + Vec3::NEG_Y * 0.55).normalize();
                b.claw(end, way, Vec3::new(-0.8, -0.6, 0.0), 0.0095, 0.062);
            }
        }
        b.limb_is(Limb::Trunk);
        // Fur on the breast hangs in locks, and hides where the arms begin.
        for n in 0..22 {
            let own = |salt: u64| lot(n, salt) - 0.5;
            let (row, t) = (n / 6, (n % 6) as f32 / 5.0 * 2.0 - 1.0);
            let cut = 14.6 - 0.75 * row as f32 + 0.25 * own(181);
            let aside = 0.72 * t + 0.12 * own(182);
            let to = (aside, -(1.0 - aside * aside).sqrt());
            let (root, along, out) = Self::on(&SPINE, cut, to);
            let way = (out * 0.42 - along).normalize();
            let tint = SAND.lerp(RUST, 0.7 * aside.abs());
            let long = 0.115 + 0.04 * own(183);
            let ink = (tint * 0.95, tint * 1.25);
            b.quill(root - out * 0.012, way, long, 0.040, Hide::Fur, ink);
        }
        for c in &mut b.corners {
            if c.hide != Hide::Bare {
                c.tint = c.tint.lerp(MUD, 0.50 * smooth(0.15, 0.0, c.at.y));
            }
        }
        b.trimmed()
    }
}
