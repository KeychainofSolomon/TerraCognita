//! The condor: a jackdaw's cold eye and silver nape on a vulturine parrot.
//! It stands hunched, its wings shut, the red of its belly half covered by
//! them. What stands off the body is modelled: beak, ruff, the long feathers
//! of wing and tail; the rows of the breast are painted.

use super::body::Part;
use super::motion::Limb;
use super::parts::Dab;
use super::{Beast, DARK, Hide, Rib, lot, smooth};
use glam::Vec3;

const BLACK: Vec3 = Vec3::new(0.021, 0.020, 0.024);
const WING: Vec3 = Vec3::new(0.021, 0.021, 0.042);
const SHEEN: Vec3 = Vec3::new(0.040, 0.038, 0.080);
const BLOOD: Vec3 = Vec3::new(0.088, 0.011, 0.010);
const SILVER: Vec3 = Vec3::new(0.115, 0.119, 0.130);
const FACE: Vec3 = Vec3::new(0.036, 0.036, 0.041);
const FOOT: Vec3 = Vec3::new(0.082, 0.080, 0.076);

/// From the rump, up the breast, to the root of the beak.
pub(super) const SPINE: [Rib; 17] = [
    (-0.520, 0.500, 0.0, 0.010, 0.010, 0.010, 0.0),
    (-0.470, 0.515, 0.0, 0.075, 0.052, 0.050, 0.0),
    (-0.370, 0.550, 0.0, 0.140, 0.100, 0.100, 0.0),
    (-0.240, 0.605, 0.0, 0.196, 0.140, 0.165, 0.0),
    (-0.100, 0.675, 0.0, 0.234, 0.166, 0.215, 0.0),
    (0.040, 0.755, 0.0, 0.252, 0.182, 0.240, 0.0),
    (0.170, 0.848, 0.0, 0.250, 0.192, 0.240, 0.0),
    (0.275, 0.945, 0.0, 0.226, 0.188, 0.212, 0.0),
    (0.350, 1.030, 0.0, 0.186, 0.164, 0.176, 0.0),
    (0.412, 1.090, 0.0, 0.146, 0.136, 0.140, 0.0),
    (0.474, 1.136, 0.0, 0.118, 0.112, 0.110, 0.0),
    (0.540, 1.160, 0.0, 0.104, 0.090, 0.092, 0.0),
    (0.605, 1.168, 0.0, 0.100, 0.074, 0.086, 0.20),
    (0.665, 1.162, 0.0, 0.090, 0.060, 0.078, 0.35),
    (0.715, 1.150, 0.0, 0.070, 0.048, 0.066, 0.25),
    (0.750, 1.140, 0.0, 0.042, 0.030, 0.040, 0.0),
    (0.760, 1.136, 0.0, 0.004, 0.004, 0.004, 0.0),
];
/// Where the ruff ends and the bare face begins.
const NAPE: f32 = 10.2;

impl Beast {
    /// The condor, in metres, perched, its beak towards x.
    pub(super) fn condor_made(crunched: bool, shuts: f32) -> Self {
        let mut b = Self {
            crunched,
            shuts,
            ..Self::default()
        };
        let sides = if crunched { (12, 5) } else { (18, 8) };
        let ink = |k: usize, s: f32| {
            let k = k as f32;
            let front = smooth(0.35, -0.25, s);
            let red = smooth(5.6, 4.2, k) * front;
            let tint = BLACK.lerp(BLOOD, red);
            let tint = tint.lerp(SILVER * 0.85, smooth(8.6, 9.6, k) * (1.0 - 0.55 * front));
            let tint = tint.lerp(FACE, smooth(NAPE, NAPE + 1.0, k));
            let hide = if k > NAPE {
                Hide::Cracks
            } else {
                Hide::Feathers
            };
            (hide, tint, 0.0)
        };
        b.mantle(&SPINE, (0.16, 0.84), sides.0, ink);
        b.mantle(&SPINE, (-0.16, 0.16), sides.1, ink);
        b.trunk(&SPINE);
        // The beak: deep, black, hooked well past the lower one, and open.
        let beak = [
            (Vec3::new(0.690, 1.150, 0.0), 0.064),
            (Vec3::new(0.755, 1.146, 0.0), 0.062),
            (Vec3::new(0.820, 1.124, 0.0), 0.053),
            (Vec3::new(0.872, 1.078, 0.0), 0.038),
            (Vec3::new(0.892, 1.016, 0.0), 0.020),
            (Vec3::new(0.872, 0.950, 0.0), 0.0),
        ];
        b.tube(&beak, 8, Hide::Horn, (DARK * 1.1, DARK * 0.6));
        b.bone(Part::Trunk, &beak[..5]);
        let lower = [
            (Vec3::new(0.640, 1.098, 0.0), 0.048),
            (Vec3::new(0.725, 1.050, 0.0), 0.042),
            (Vec3::new(0.785, 1.016, 0.0), 0.028),
            (Vec3::new(0.815, 1.010, 0.0), 0.0),
        ];
        b.limb_is(Limb::Jaw);
        b.tube(&lower, 7, Hide::Horn, (DARK * 1.0, DARK * 0.6));
        b.limb_is(Limb::Trunk);
        b.bone(Part::Trunk, &lower[..3]);
        // The jaw it sits in: skin that runs from the throat to the horn, so
        // that the lower beak grows out of the head and does not hang on it.
        let jaw = [
            (Vec3::new(0.505, 1.110, 0.0), 0.060),
            (Vec3::new(0.575, 1.122, 0.0), 0.084),
            (Vec3::new(0.640, 1.102, 0.0), 0.068),
            (Vec3::new(0.690, 1.074, 0.0), 0.050),
            (Vec3::new(0.722, 1.054, 0.0), 0.036),
        ];
        b.tube(&jaw, 9, Hide::Cracks, (BLACK * 1.3, FACE));
        b.bone(Part::Trunk, &jaw);
        // The mouth within, and the tongue.
        b.tube(
            &[
                (Vec3::new(0.660, 1.106, 0.0), 0.046),
                (Vec3::new(0.735, 1.080, 0.0), 0.030),
                (Vec3::new(0.775, 1.058, 0.0), 0.016),
                (Vec3::new(0.798, 1.050, 0.0), 0.0),
            ],
            6,
            Hide::Globe,
            (BLOOD * 0.25, BLOOD * 0.9),
        );
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            // The corner of the gape.
            b.lips(&[
                (at(0.735, 1.086, 0.046), 0.004),
                (at(0.690, 1.092, 0.062), 0.008),
                (at(0.645, 1.098, 0.078), 0.008),
                (at(0.612, 1.106, 0.086), 0.003),
            ]);
            let on = |k: f32, turn: f32, high: f32| {
                let (p, out) = Self::on_skin(&SPINE, k, 0.5 + s * turn);
                (p + out * high, out)
            };
            let (eye, out) = on(13.0, 0.200, -0.003);
            b.bead(
                (eye, out + Vec3::X * 0.18),
                0.0180,
                Vec3::new(0.150, 0.142, 0.112),
                BLOOD * 0.45,
            );
            // The ridge of a bird that hunts: one straight edge of bone,
            // from the back of the skull down to the beak, over the eye and
            // across the top of it.
            b.tube(
                &[
                    (on(11.7, 0.125, -0.006).0, 0.005),
                    (on(12.5, 0.142, 0.004).0, 0.016),
                    (on(13.1, 0.158, 0.010).0, 0.018),
                    (on(13.6, 0.178, 0.008).0, 0.013),
                    (on(14.1, 0.200, -0.002).0, 0.004),
                ],
                5,
                Hide::Cracks,
                (FACE * 0.42, FACE * 0.42),
            );
            // Raw skin behind the eye.
            b.dabs.push(Dab {
                at: on(12.35, 0.215, 0.0).0,
                half: 0.034,
                ink: BLOOD * 0.75,
            });
            b.hole(
                at(0.748, 1.176, 0.048),
                at(0.2, 0.5, 0.9).normalize(),
                0.010,
            );
            b.shut_wing(s);
            b.limb_of(true, s);
            b.perching_leg(s);
            b.limb_is(Limb::Trunk);
        }
        b.ruff();
        // The tail: long and stiff, shut.
        for n in 0..5 {
            let f = n as f32 - 2.0;
            b.feather(
                Vec3::new(-0.430, 0.548 - 0.006 * f.abs(), 0.026 * f),
                Vec3::new(-0.88, -0.46, 0.075 * f).normalize(),
                Vec3::new(-0.46, 0.88, 0.10 * f),
                (0.45 - 0.022 * f.abs(), 0.040),
                (WING, SHEEN * 0.8),
            );
        }
        b.grounded().weathered(0.22).trimmed()
    }

    /// Two rows of loose, hackled feathers round the neck, that stand off it.
    fn ruff(&mut self) {
        for (row, (k, many, long)) in [(8.6, 14, 0.185), (9.5, 13, 0.160)].into_iter().enumerate() {
            for n in 0..many {
                let own = lot(20 * row + n, 91);
                let turn = (n as f32 + 0.5 * row as f32 + 0.3 * own) / many as f32;
                let (root, out) = Self::on_skin(&SPINE, k, turn);
                let back = (turn - 0.5).abs();
                let tint = SILVER * (0.62 + 0.55 * own) * (1.0 - 0.40 * smooth(0.25, 0.5, back));
                let way = (Vec3::new(-0.62, -0.42, 0.0) + out * 0.85).normalize();
                self.feather(
                    root - out * 0.012,
                    way,
                    out,
                    (long * (0.8 + 0.4 * own), 0.030),
                    (tint * 0.45, tint),
                );
            }
        }
    }

    /// A shut wing: the arm of it a shell on the flank, then the feathers it
    /// carries, row over row, the longest crossing over the tail.
    fn shut_wing(&mut self, s: f32) {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
        // Its middle, half its width, and how far it stands out.
        let line = [
            (at(0.330, 1.045, 0.150), 0.050),
            (at(0.330, 1.085, 0.285), 0.110),
            (at(0.190, 0.985, 0.372), 0.170),
            (at(0.010, 0.850, 0.392), 0.180),
            (at(-0.170, 0.715, 0.352), 0.135),
            (at(-0.330, 0.605, 0.290), 0.065),
        ];
        let on = |v: f32| {
            let v = v * (line.len() - 1) as f32;
            let k = (v as usize).min(line.len() - 2);
            let t = v - k as f32;
            let (a, b) = (line[k], line[k + 1]);
            (a.0.lerp(b.0, t), a.1 + (b.1 - a.1) * t)
        };
        let over = at(-0.45, 0.70, -0.62).normalize();
        let under = at(0.40, -0.88, 0.02).normalize();
        let grid = if self.crunched { (6, 5) } else { (10, 9) };
        self.sheet(grid, Hide::Feathers, |u, v| {
            let (mid, half) = on(v);
            let side = 2.0 * u - 1.0;
            let way = if side > 0.0 { over } else { under };
            let p = mid + way * side.abs() * half + Vec3::Z * s * 0.030 * (1.0 - side * side);
            (p, WING.lerp(SHEEN, 0.75 * smooth(-0.5, 0.9, side)))
        });
        let rods: Vec<(Vec3, f32)> = line[1..5]
            .iter()
            .map(|(p, half)| (*p - Vec3::Z * s * 0.035, half * 0.42))
            .collect();
        self.bone(Part::Trunk, &rods);
        let out = at(0.10, 0.18, 0.97);
        // The red that shows from under it.
        for n in 0..5 {
            let (mid, half) = on(0.30 + 0.115 * n as f32);
            self.feather(
                mid + under * half * 0.80 - Vec3::Z * s * 0.012,
                at(-0.60, -0.80, -0.02).normalize(),
                out,
                (0.150, 0.044),
                (BLOOD * 1.3, BLOOD * 0.8),
            );
        }
        // Coverts, then the long fingers.
        for n in 0..6 {
            let own = lot(n, 92);
            let (mid, half) = on(0.26 + 0.115 * n as f32);
            self.feather(
                mid + under * half * 0.55 + Vec3::Z * s * 0.020,
                at(-0.76, -0.64, 0.02).normalize(),
                out,
                (0.210 + 0.03 * own, 0.050),
                (WING, SHEEN * (0.6 + 0.4 * own)),
            );
        }
        for n in 0..6 {
            let f = n as f32 / 5.0;
            let (mid, half) = on(0.50 + 0.44 * f);
            self.feather(
                mid + under * half * (0.30 - 0.5 * f) + Vec3::Z * s * 0.012,
                at(-0.72 - 0.16 * f, -0.68 + 0.28 * f, 0.14 - 0.26 * f).normalize(),
                out,
                (0.47 - 0.05 * f, 0.036),
                (WING * 0.9, BLACK * 0.8),
            );
        }
    }

    fn perching_leg(&mut self, s: f32) {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
        let limb = Part::Limb(u8::from(s > 0.0));
        // Trousers of feathers, red like the belly.
        let thigh = [
            (at(0.000, 0.700, 0.090), 0.110),
            (at(0.090, 0.585, 0.135), 0.128),
            (at(0.102, 0.480, 0.150), 0.104),
            (at(0.050, 0.385, 0.150), 0.066),
            (at(0.002, 0.322, 0.148), 0.032),
        ];
        self.tube(&thigh, 9, Hide::Feathers, (BLOOD, BLOOD * 0.55));
        self.bone(limb, &thigh);
        for n in 0..7 {
            let turn = std::f32::consts::TAU * n as f32 / 7.0;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            self.feather(
                at(0.062, 0.425, 0.150) + out * 0.070,
                (out * 0.14 + Vec3::new(-0.38, -1.0, 0.0)).normalize(),
                out,
                (0.125 + 0.03 * lot(n, 93), 0.032),
                (BLOOD * 0.8, BLOOD * 0.45),
            );
        }
        let shank = [
            (at(0.016, 0.345, 0.149), 0.030),
            (at(-0.014, 0.298, 0.148), 0.035),
            (at(0.030, 0.170, 0.150), 0.026),
            (at(0.076, 0.062, 0.152), 0.033),
            (at(0.086, 0.034, 0.153), 0.026),
        ];
        self.plated(&shank, 7, 5.0, (FOOT, FOOT * 0.8));
        self.bone(limb, &shank);
        let foot = at(0.078, 0.036, 0.152);
        for (turn, long) in [
            (-0.50, 0.135),
            (0.02, 0.160),
            (0.55, 0.135),
            (3.05, 0.100f32),
        ] {
            let turn: f32 = turn * s;
            let way = Vec3::new(turn.cos(), 0.0, turn.sin());
            let toe = [
                (foot, 0.032),
                (foot + way * long * 0.5 + Vec3::Y * 0.014, 0.028),
                (foot + way * long - Vec3::Y * 0.010, 0.023),
            ];
            self.plated(&toe, 6, 6.0, (FOOT * 0.9, FOOT * 0.7));
            self.bone(limb, &toe);
            self.claw(toe[2].0 + Vec3::Y * 0.004, way, Vec3::Y * 0.9, 0.021, 0.120);
        }
    }
}
