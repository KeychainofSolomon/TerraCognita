//! The silverleap: a gorilla before, a wallaby behind. It goes on its
//! knuckles, and its folded hind legs, as large as its arms, are always
//! ready; its tail lies on the ground as a fifth leg. The coat is painted;
//! only on its forearms, its crest and its shoulders does it hang.

use super::body::Part;
use super::motion::Limb;
use super::parts::Dab;
use super::{Beast, Hide, Rib, lot, smooth};
use glam::Vec3;

const COAL: Vec3 = Vec3::new(0.030, 0.029, 0.029);
const SILVER: Vec3 = Vec3::new(0.098, 0.096, 0.090);
const RUST: Vec3 = Vec3::new(0.052, 0.027, 0.016);
const PALE: Vec3 = Vec3::new(0.078, 0.070, 0.058);
const SKIN: Vec3 = Vec3::new(0.019, 0.017, 0.018);

const SCAB: Vec3 = Vec3::new(0.060, 0.024, 0.018);

/// From the tip of the tail, on the ground, to the muzzle.
pub(super) const SPINE: [Rib; 25] = [
    (-1.620, 0.024, 0.0, 0.010, 0.012, 0.012, 0.0),
    (-1.520, 0.040, 0.0, 0.042, 0.042, 0.036, 0.0),
    (-1.340, 0.058, 0.0, 0.064, 0.064, 0.054, 0.0),
    (-1.150, 0.088, 0.0, 0.084, 0.082, 0.072, 0.0),
    (-0.980, 0.160, 0.0, 0.104, 0.100, 0.094, 0.0),
    (-0.840, 0.290, 0.0, 0.130, 0.122, 0.120, 0.0),
    (-0.730, 0.460, 0.0, 0.172, 0.160, 0.160, 0.0),
    (-0.610, 0.640, 0.0, 0.225, 0.212, 0.205, 0.0),
    (-0.450, 0.810, 0.0, 0.250, 0.236, 0.230, 0.0),
    (-0.260, 0.950, 0.0, 0.246, 0.228, 0.232, 0.0),
    (-0.060, 1.080, 0.0, 0.305, 0.250, 0.290, 0.0),
    (0.130, 1.215, 0.0, 0.415, 0.290, 0.370, 0.0),
    (0.300, 1.335, 0.0, 0.480, 0.310, 0.400, 0.0),
    (0.440, 1.435, 0.0, 0.440, 0.295, 0.350, 0.0),
    (0.550, 1.510, 0.0, 0.320, 0.265, 0.280, 0.0),
    (0.640, 1.570, 0.0, 0.225, 0.250, 0.225, 0.0),
    (0.720, 1.605, 0.0, 0.180, 0.262, 0.160, 0.0),
    (0.800, 1.612, 0.0, 0.166, 0.262, 0.070, 0.0),
    (0.880, 1.600, 0.0, 0.156, 0.205, 0.034, 0.15),
    (0.950, 1.576, 0.000, 0.132, 0.128, 0.026, 0.250),
    (0.997, 1.544, 0.000, 0.108, 0.090, 0.024, 0.250),
    (1.041, 1.509, 0.000, 0.095, 0.072, 0.022, 0.200),
    (1.078, 1.479, 0.000, 0.081, 0.056, 0.020, 0.150),
    (1.103, 1.459, 0.000, 0.053, 0.038, 0.014, 0.000),
    (1.112, 1.453, 0.000, 0.004, 0.004, 0.004, 0.000),
];
const FACE: f32 = 18.0;

impl Beast {
    /// The silverleap, in metres, on its knuckles, its head towards x.
    pub(super) fn silverleap_made(crunched: bool, shuts: f32) -> Self {
        let mut b = Self {
            crunched,
            shuts,
            ..Self::default()
        };
        let sides = if crunched { (12, 4) } else { (18, 7) };
        let coat = |k: usize, s: f32| {
            let k = k as f32;
            let top = smooth(0.35, 0.85, s);
            let saddle = smooth(6.4, 8.0, k) * smooth(12.2, 10.4, k) * top;
            let mane = smooth(10.6, 12.6, k) * smooth(17.4, 15.6, k);
            let tint = COAL
                .lerp(SILVER, 0.92 * saddle)
                .lerp(RUST, 0.90 * mane)
                .lerp(PALE, 0.45 * smooth(-0.50, -0.9, s) * smooth(5.0, 7.0, k));
            let face = smooth(FACE - 0.6, FACE + 1.0, k);
            let hide = if k > FACE { Hide::Cracks } else { Hide::Coat };
            (hide, tint.lerp(SKIN, face), 0.0)
        };
        b.mantle(&SPINE, (0.16, 0.84), sides.0, coat);
        b.mantle(&SPINE, (-0.16, 0.16), sides.1, |k, s| {
            let tint = coat(k, s).1;
            let shows = smooth(5.0, 7.5, k as f32) * smooth(15.5, 13.0, k as f32);
            (Hide::Coat, tint.lerp(PALE, 0.60 * shows), 0.0)
        });
        b.trunk(&SPINE);
        b.opening_jaw(
            &[
                (0.700, 1.510, 0.150, 0.095),
                (0.790, 1.534, 0.166, 0.150),
                (0.880, 1.552, 0.154, 0.150),
                (0.960, 1.540, 0.124, 0.122),
                (1.010, 1.508, 0.103, 0.082),
                (1.053, 1.478, 0.088, 0.062),
                (1.087, 1.455, 0.064, 0.040),
                (1.100, 1.446, 0.026, 0.018),
            ],
            Hide::Cracks,
            (SKIN * 1.3, SKIN * 1.1),
            Vec3::new(0.060, 0.014, 0.012),
        );
        b.limb_is(Limb::Trunk);
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            b.lips(&[
                (at(1.108, 1.450, 0.004), 0.006),
                (at(1.094, 1.460, 0.057), 0.007),
                (at(1.059, 1.482, 0.086), 0.008),
                (at(1.010, 1.516, 0.105), 0.008),
                (at(0.960, 1.548, 0.127), 0.007),
                (at(0.905, 1.556, 0.140), 0.003),
            ]);
            // An ape's eyes: small, near each other, looking ahead, dark
            // amber with no white, in the shadow of one heavy ridge.
            let on = |k: f32, turn: f32, high: f32| {
                let (p, out) = Self::on_skin(&SPINE, k, 0.5 + s * turn);
                p + out * high
            };
            b.globe(
                (
                    on(19.15, 0.103, -0.006),
                    at(0.88, 0.05, 0.40),
                    at(0.0, 1.0, 0.10),
                ),
                0.021,
                Vec3::new(0.150, 0.066, 0.016),
                (0.50, 0.50),
                (0.36, SKIN * 1.2),
            );
            // The ridge lies on the skull and goes from side to side.
            b.tube(
                &[
                    (on(18.82, -0.01, 0.008), 0.024),
                    (on(18.80, 0.050, 0.013), 0.029),
                    (on(18.80, 0.100, 0.014), 0.030),
                    (on(18.78, 0.155, 0.008), 0.023),
                    (on(18.90, 0.215, -0.006), 0.006),
                ],
                6,
                Hide::Cracks,
                (SKIN * 1.3, SKIN * 1.5),
            );
            // The pouch below, and the cheekbone it runs into.
            b.tube(
                &[
                    (on(19.60, 0.045, -0.004), 0.004),
                    (on(19.62, 0.085, 0.000), 0.010),
                    (on(19.55, 0.135, 0.001), 0.013),
                    (on(19.20, 0.190, -0.002), 0.004),
                ],
                5,
                Hide::Cracks,
                (SKIN * 1.2, SKIN * 1.6),
            );
            b.hole(
                at(1.094, 1.496, 0.028),
                at(0.8, 0.3, 0.5).normalize(),
                0.012,
            );
            // Tall ears that stand.
            b.limb_is(Limb::Ear(usize::from(s > 0.0)));
            b.ear(
                at(0.800, 1.800, 0.100),
                at(0.750, 2.120, 0.190),
                [0.040, 0.076, 0.084, 0.052, 0.0],
                Vec3::new(-0.70, 0.05, 0.0),
                (COAL * 1.1, PALE * 0.55),
            );
            b.limb_of(false, s);
            b.knuckle_arm(s);
            b.limb_of(true, s);
            b.leaping_leg(s);
            b.limb_is(Limb::Trunk);
        }
        // The crest over the skull and down the nape.
        for n in 0..16 {
            let own = lot(n, 121);
            let (root, out) = Self::on_skin(
                &SPINE,
                18.0 - 0.42 * n as f32,
                0.5 + 0.035 * (lot(n, 122) - 0.5),
            );
            let tint = COAL.lerp(RUST, smooth(4.0, 9.0, n as f32));
            b.lock(
                root - out * 0.012,
                (out * 0.55 + Vec3::new(-0.80, 0.10, 0.25 * (own - 0.5))).normalize(),
                Vec3::new(-0.1, -0.35, 0.0),
                Vec3::new(0.030, 0.050, 0.020 * (own - 0.5)),
                0.13 + 0.07 * own,
                (tint * 0.6, tint * 1.25),
            );
        }
        // Old fights and mange: bare scabbed skin, and scars across it.
        for n in 0..26 {
            let (k, turn) = (5.0 + 10.5 * lot(n, 125), 0.5 + 0.9 * (lot(n, 126) - 0.5));
            let ink = [SKIN * 1.6, RUST * 0.7, PALE * 0.9, SCAB][n % 4];
            b.dabs.push(Dab {
                at: Self::on_skin(&SPINE, k, turn).0,
                half: 0.030 + 0.060 * lot(n, 127),
                ink,
            });
        }
        for n in 0..30 {
            let (k, turn) = (7.0 + 7.0 * lot(n, 128), 0.5 + 0.5 * (lot(n, 129) - 0.5));
            let (p, out) = Self::on_skin(&SPINE, k, turn);
            let half = 0.014 + 0.016 * lot(n, 130);
            b.wart(
                p,
                out,
                half,
                half * 0.6,
                if n % 3 == 0 { SCAB } else { SKIN * 1.8 },
            );
        }
        b.grounded().weathered(0.3).trimmed()
    }

    fn knuckle_arm(&mut self, s: f32) {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
        let limb = Part::Limb(u8::from(s > 0.0));
        let sides = if self.crunched { 10 } else { 15 };
        let arm = [
            (at(0.300, 1.520, 0.230), 0.110),
            (at(0.350, 1.360, 0.420), 0.225),
            (at(0.420, 1.130, 0.535), 0.208),
            (at(0.400, 0.930, 0.575), 0.166),
            (at(0.370, 0.780, 0.585), 0.136),
            (at(0.460, 0.610, 0.575), 0.160),
            (at(0.570, 0.390, 0.545), 0.128),
            (at(0.630, 0.230, 0.510), 0.092),
            (at(0.660, 0.130, 0.500), 0.076),
        ];
        let from = self.corners.len();
        self.tube(&arm, sides, Hide::Coat, (RUST * 0.9, COAL));
        for c in &mut self.corners[from..] {
            c.tint = RUST.lerp(COAL, smooth(1.15, 0.85, c.at.y));
        }
        self.bone(limb, &arm);
        // The hand is shut, and stands on the backs of its fingers.
        let palm = [
            (at(0.655, 0.150, 0.500), 0.070),
            (at(0.690, 0.095, 0.497), 0.078),
            (at(0.720, 0.062, 0.495), 0.052),
        ];
        self.plated(&palm, 8, 4.0, (SKIN * 1.6, SKIN * 1.3));
        self.bone(limb, &palm);
        for n in 0..4 {
            let f = n as f32 - 1.5;
            let z = 0.495 + 0.036 * f;
            self.tube(
                &[
                    (at(0.725, 0.100, z), 0.026),
                    (at(0.772, 0.060, z), 0.027),
                    (at(0.755, 0.024, z), 0.023),
                    (at(0.690, 0.020, z), 0.017),
                ],
                5,
                Hide::Cracks,
                (SKIN * 1.9, SKIN * 1.3),
            );
            self.claw(
                at(0.700, 0.026, z + 0.004 * f),
                at(-0.95, 0.10, 0.0).normalize(),
                Vec3::Y * 0.10,
                0.013,
                0.075,
            );
        }
        // The thumb, hooked, off the ground.
        self.claw(
            at(0.700, 0.120, 0.430),
            at(0.55, -0.35, -0.6).normalize(),
            Vec3::Y,
            0.022,
            0.095,
        );
        // Long hair on the forearm, that falls outward and back.
        for n in 0..15 {
            let own = lot(n + if s > 0.0 { 30 } else { 0 }, 123);
            let t = n as f32 / 14.0;
            let v = 4.0 + 3.0 * t;
            let k = (v as usize).min(6);
            let (a, b) = (arm[k], arm[k + 1]);
            let (mid, half) = (
                a.0.lerp(b.0, v - k as f32),
                a.1 + (b.1 - a.1) * (v - k as f32),
            );
            let turn = 2.0 * (own - 0.5) + if n % 2 == 0 { 0.55 } else { -0.45 };
            let out = at(-turn.cos() * 0.9, 0.0, turn.sin() + 0.35).normalize();
            self.lock(
                mid + out * half * 0.88,
                (out * 0.45 + Vec3::new(-0.10, -0.90, 0.0)).normalize(),
                out * 0.05 - Vec3::Y * 0.05,
                Vec3::new(out.z, 0.0, -out.x) * 0.085,
                0.20 + 0.10 * own,
                (COAL * 0.6, COAL * (1.2 + 0.7 * own)),
            );
        }
        // And a mantle of it over the shoulder.
        for n in 0..18 {
            let own = lot(n + if s > 0.0 { 30 } else { 0 }, 124);
            let turn = (n as f32 / 17.0 - 0.5) * 3.0;
            // Rooted in the round of the upper arm, and combed down along it.
            let v = 1.05 + 0.28 * (n * 2 % 5) as f32;
            let k = v as usize;
            let (a, b) = (arm[k], arm[k + 1]);
            let (mid, half) = (
                a.0.lerp(b.0, v - k as f32),
                a.1 + (b.1 - a.1) * (v - k as f32),
            );
            let down = (b.0 - a.0).normalize();
            let out = at(turn.sin(), 0.0, turn.cos());
            let out = (out - down * out.dot(down)).normalize();
            self.lock(
                mid + out * half * 0.90,
                (down + out * 0.22).normalize(),
                -Vec3::Y * 0.08 - out * 0.06,
                Vec3::new(out.z, 0.0, -out.x) * 0.058,
                0.20 + 0.09 * own,
                (RUST * 0.7, RUST * (0.9 + 0.6 * own)),
            );
        }
    }

    fn leaping_leg(&mut self, s: f32) {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
        let limb = Part::Limb(2 + u8::from(s > 0.0));
        let sides = if self.crunched { 10 } else { 15 };
        // Folded: thigh forward, shank back, heel off the ground behind.
        let leg = [
            (at(-0.560, 0.760, 0.130), 0.170),
            (at(-0.430, 0.690, 0.235), 0.245),
            (at(-0.240, 0.580, 0.300), 0.235),
            (at(-0.080, 0.460, 0.325), 0.165),
            (at(-0.060, 0.370, 0.328), 0.118),
            (at(-0.220, 0.280, 0.322), 0.100),
            (at(-0.430, 0.185, 0.315), 0.072),
            (at(-0.540, 0.110, 0.312), 0.062),
        ];
        let from = self.corners.len();
        self.tube(&leg, sides, Hide::Coat, (COAL * 0.9, COAL * 0.8));
        for c in &mut self.corners[from..] {
            let rump = smooth(0.76, 0.95, c.at.y) * smooth(-0.15, -0.40, c.at.x);
            c.tint = c.tint.lerp(SILVER, 0.55 * rump);
        }
        self.bone(limb, &leg);
        // A foot as long as the shank, flat to the ground.
        let foot = [
            (at(-0.565, 0.090, 0.312), 0.046),
            (at(-0.470, 0.056, 0.314), 0.056),
            (at(-0.250, 0.048, 0.322), 0.056),
            (at(-0.060, 0.050, 0.330), 0.054),
            (at(0.050, 0.038, 0.334), 0.040),
        ];
        self.plated(&foot, 8, 4.0, (SKIN * 1.8, SKIN * 1.4));
        self.bone(limb, &foot);
        for (z, long, half) in [
            (0.0f32, 0.150, 0.030),
            (0.052, 0.090, 0.021),
            (-0.046, 0.070, 0.017),
        ] {
            let root = at(0.020 - z.abs(), 0.036, 0.334 + z);
            let way = at(1.0, -0.06, 1.6 * z).normalize();
            let toe = [(root, half * 1.15), (root + way * long, half * 0.85)];
            self.plated(&toe, 6, 6.0, (SKIN * 1.6, SKIN * 1.2));
            self.bone(limb, &toe);
            self.claw(toe[1].0, way, Vec3::Y * 0.6, half * 0.7, long * 0.75);
        }
    }
}
