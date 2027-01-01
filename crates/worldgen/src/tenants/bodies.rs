//! What the small ones look like: a few dozen faces each, by the measure of the
//! living, in metres, their heads towards x and their backs up. They are seen from
//! a man's height at the nearest, so what counts is the outline and how the
//! parts of the body stand off from each other.

use super::Small;
use glam::Vec3;
use std::f32::consts::TAU;

/// One face: its corners, its colour, and how much light goes through it.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub at: [Vec3; 3],
    pub ink: Vec3,
    pub thin: f32,
}

#[derive(Default)]
struct Body(Vec<Face>);

const fn ink(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b)
}

impl Body {
    fn face(&mut self, at: [Vec3; 3], ink: Vec3, thin: f32) {
        self.0.push(Face { at, ink, thin });
    }

    /// Rings along a line: where each is, half its width and half its height.
    /// Closed to a point at both ends. `tint` says the colour of each stretch,
    /// and of its underside.
    fn loaf(
        &mut self,
        rings: &[(Vec3, f32, f32)],
        sides: usize,
        tint: &dyn Fn(usize, f32) -> Vec3,
    ) {
        let at = |k: usize, n: usize| {
            let (mid, wide, high) = rings[k];
            let (s, c) = (TAU * n as f32 / sides as f32 + 0.3).sin_cos();
            // Rings stand across the way that the line runs there.
            let on = (rings[(k + 1).min(rings.len() - 1)].0 - rings[k.saturating_sub(1)].0)
                .normalize_or(Vec3::X);
            let up = (Vec3::Y - on * on.y).normalize_or(Vec3::X);
            mid + up * s * high + on.cross(up) * c * wide
        };
        for k in 0..rings.len() - 1 {
            for n in 0..sides {
                let (a, b, c, d) = (at(k, n), at(k, n + 1), at(k + 1, n), at(k + 1, n + 1));
                let back = (TAU * (n as f32 + 0.5) / sides as f32 + 0.3).sin();
                let ink = tint(k, back);
                if rings[k].1 > 0.0 {
                    self.face([a, c, b], ink, 0.0);
                }
                if rings[k + 1].1 > 0.0 {
                    self.face([b, c, d], ink, 0.0);
                }
            }
        }
    }

    /// A thin limb: a strip with a fold in it, so that it is seen from all sides.
    fn limb(&mut self, line: &[Vec3], half: f32, ink: Vec3) {
        for w in line.windows(2) {
            let on = (w[1] - w[0]).normalize_or(Vec3::X);
            let a = on.any_orthonormal_vector() * half;
            let b = on.cross(a);
            self.face([w[0] + a, w[0] - a, w[1]], ink, 0.0);
            self.face([w[0] + b, w[0] - b, w[1]], ink, 0.0);
        }
    }

    /// Six legs that stand out from the breast: to the knee up, and down to the
    /// ground. `stride` moves the first, the third and the middle of the other side
    /// on, and the others back.
    fn six(&mut self, breast: Vec3, long: f32, stride: f32, half: f32, ink: Vec3) {
        for n in 0..6 {
            let side = if n % 2 == 0 { -1.0f32 } else { 1.0 };
            let pair = (n / 2) as f32 - 1.0;
            let on = if (n / 2 + n) % 2 == 0 {
                stride
            } else {
                -stride
            };
            let from = breast + Vec3::new(-0.10 * long * pair, 0.0, 0.05 * long * side);
            let foot = Vec3::new(
                breast.x - 0.62 * long * pair + on * long,
                0.0,
                0.72 * long * side,
            );
            let knee = from.lerp(foot, 0.5) + Vec3::Y * 0.40 * long;
            self.limb(&[from, knee, foot], half, ink);
        }
    }
}

/// A wood ant, a centimetre long: dark head and hind part, a red breast.
fn ant(stride: f32) -> Body {
    let (dark, red) = (ink(0.016, 0.011, 0.010), ink(0.085, 0.026, 0.012));
    let mut b = Body::default();
    let y = 0.0024;
    let v = |x: f32, up: f32| Vec3::new(x, y + up, 0.0);
    // Head, breast and hind part, with a waist between.
    b.loaf(
        &[
            (v(0.0058, 0.0), 0.0, 0.0),
            (v(0.0046, 0.0002), 0.0011, 0.0009),
            (v(0.0031, 0.0002), 0.0, 0.0),
        ],
        5,
        &|_, _| dark,
    );
    b.loaf(
        &[
            (v(0.0032, 0.0), 0.0, 0.0),
            (v(0.0016, 0.0003), 0.0007, 0.0008),
            (v(-0.0012, -0.0001), 0.0, 0.0),
        ],
        5,
        &|_, _| red,
    );
    b.loaf(
        &[
            (v(-0.0010, -0.0001), 0.0, 0.0),
            (v(-0.0030, 0.0005), 0.0014, 0.0013),
            (v(-0.0056, 0.0), 0.0, 0.0),
        ],
        6,
        &|_, _| dark,
    );
    b.six(v(0.0012, -0.0002), 0.0052, stride, 0.00022, dark);
    for s in [-1.0f32, 1.0] {
        let root = v(0.0054, 0.0004) + Vec3::Z * 0.0005 * s;
        let bend = root + Vec3::new(0.0012, 0.0010, 0.0016 * s);
        b.limb(
            &[root, bend, bend + Vec3::new(0.0018, -0.0012, 0.0004 * s)],
            0.00016,
            dark,
        );
    }
    b
}

/// A termite: pale, soft, without a waist. A soldier's head is a third of it,
/// dark, with jaws.
fn termite(soldier: bool) -> Body {
    let (pale, head) = if soldier {
        (ink(0.300, 0.220, 0.120), ink(0.110, 0.045, 0.016))
    } else {
        (ink(0.420, 0.340, 0.210), ink(0.300, 0.200, 0.095))
    };
    let mut b = Body::default();
    let by = if soldier { 1.45 } else { 1.0 };
    let v = |x: f32, up: f32| Vec3::new(x, 0.0016 + up, 0.0) * by;
    b.loaf(
        &[
            (v(0.0016, 0.0), 0.0, 0.0),
            (v(0.0002, 0.0), 0.0007 * by, 0.0006 * by),
            (v(-0.0024, 0.0002), 0.0012 * by, 0.0010 * by),
            (v(-0.0044, 0.0), 0.0, 0.0),
        ],
        6,
        // (Banded, and what it has eaten shows through.)
        &|k, _| if k == 1 { pale * 0.75 } else { pale },
    );
    let wide = if soldier { 0.0011 } else { 0.0008 } * by;
    let long = if soldier { 0.0026 } else { 0.0014 };
    b.loaf(
        &[
            (v(0.0014 + long, 0.0002), 0.0, 0.0),
            (v(0.0014 + 0.55 * long, 0.0002), wide, 0.8 * wide),
            (v(0.0012, 0.0), 0.0, 0.0),
        ],
        6,
        &|_, _| head,
    );
    if soldier {
        for s in [-1.0f32, 1.0] {
            let root = v(0.0036, 0.0) + Vec3::Z * 0.0007 * s;
            let tip = v(0.0062, 0.0) + Vec3::Z * 0.0002 * s;
            b.limb(
                &[root, root.lerp(tip, 0.6) + Vec3::Z * 0.0005 * s, tip],
                0.0003,
                head * 0.4,
            );
        }
    }
    b.six(
        v(0.0002, -0.0002),
        0.0034 * by,
        0.10,
        0.00020 * by,
        pale * 0.8,
    );
    b
}

/// A bee, with wings up or down.
fn bee(up: bool) -> Body {
    let (brown, amber, fur) = (
        ink(0.030, 0.018, 0.010),
        ink(0.340, 0.150, 0.025),
        ink(0.170, 0.095, 0.035),
    );
    let mut b = Body::default();
    let v = |x: f32, y: f32| Vec3::new(x, 0.0034 + y, 0.0);
    b.loaf(
        &[
            (v(0.0074, -0.0004), 0.0, 0.0),
            (v(0.0060, 0.0), 0.0018, 0.0018),
            (v(0.0046, 0.0), 0.0, 0.0),
        ],
        5,
        &|_, _| brown,
    );
    b.loaf(
        &[
            (v(0.0050, 0.0), 0.0, 0.0),
            (v(0.0028, 0.0005), 0.0023, 0.0023),
            (v(0.0004, 0.0), 0.0, 0.0),
        ],
        6,
        &|_, _| fur,
    );
    // Its hind part in bands.
    b.loaf(
        &[
            (v(0.0006, 0.0), 0.0, 0.0),
            (v(-0.0012, 0.0002), 0.0022, 0.0021),
            (v(-0.0030, 0.0), 0.0024, 0.0022),
            (v(-0.0048, -0.0005), 0.0018, 0.0016),
            (v(-0.0072, -0.0012), 0.0, 0.0),
        ],
        6,
        &|k, _| if k % 2 == 0 { amber } else { brown },
    );
    let wing = ink(0.240, 0.230, 0.210);
    let high = if up { 0.0060 } else { -0.0012 };
    for s in [-1.0f32, 1.0] {
        let root = v(0.0030, 0.0022) + Vec3::Z * 0.0010 * s;
        let tip = root + Vec3::new(-0.0012, high, 0.0082 * s);
        let back = root + Vec3::new(-0.0044, 0.6 * high, 0.0058 * s);
        b.face([root, tip, back], wing, 0.8);
        b.face(
            [root, back, root + Vec3::new(-0.0032, 0.0, 0.0006 * s)],
            wing,
            0.8,
        );
        b.limb(
            &[
                v(0.0020, -0.0016),
                v(-0.0006, -0.0040) + Vec3::Z * 0.0016 * s,
            ],
            0.0004,
            brown,
        );
    }
    b
}

/// An egg, lying, a metre long: blunt behind, and freckled as those of cliff birds
/// are.
fn egg() -> Body {
    let (pale, dun, dark) = (
        ink(0.560, 0.490, 0.370),
        ink(0.430, 0.350, 0.245),
        ink(0.150, 0.085, 0.050),
    );
    let mut b = Body::default();
    let rings: Vec<(Vec3, f32, f32)> = (0..=20)
        .map(|k| {
            let x = -(std::f32::consts::PI * k as f32 / 20.0).cos();
            // (Three quarters as wide as it is long.)
            let wide = 0.375 * (1.0 - x * x).max(0.0).sqrt() * (1.0 - 0.13 * x);
            (Vec3::new(0.5 * x, 0.0, 0.0), wide, wide)
        })
        .collect();
    b.loaf(&rings, 20, &|along, back| {
        // (Each of its facets its own: by the ring it is in, and how high it lies.)
        let facet = along as u64 ^ (((back + 2.0) * 900.0) as u64) << 8;
        let spot = crate::seed::mix(facet) % 100;
        if spot < 8 {
            dark
        } else if spot < 34 {
            dun
        } else {
            pale
        }
    });
    b
}

/// A mole: a roll of black velvet with a pink snout, and hands like spades that
/// stand out at its sides. No ears are seen, and hardly an eye.
fn mole() -> Body {
    let (fur, belly, pink) = (
        ink(0.021, 0.019, 0.020),
        ink(0.034, 0.029, 0.027),
        ink(0.420, 0.185, 0.150),
    );
    let mut b = Body::default();
    let v = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    b.loaf(
        &[
            (v(-0.074, 0.000), 0.0, 0.0),
            (v(-0.062, 0.000), 0.019, 0.017),
            (v(-0.030, 0.002), 0.028, 0.026),
            (v(0.005, 0.002), 0.029, 0.026),
            (v(0.034, 0.000), 0.023, 0.020),
            (v(0.052, -0.004), 0.012, 0.011),
            (v(0.064, -0.007), 0.0056, 0.0052),
        ],
        8,
        &|_, back| if back < -0.4 { belly } else { fur },
    );
    // The snout, bare, and longer than one would think.
    b.loaf(
        &[
            (v(0.063, -0.007), 0.0054, 0.0050),
            (v(0.073, -0.007), 0.0042, 0.0040),
            (v(0.077, -0.006), 0.0046, 0.0044),
            (v(0.079, -0.006), 0.0, 0.0),
        ],
        6,
        &|_, _| pink,
    );
    for s in [-1.0f32, 1.0] {
        // A hand: a broad palm turned outward, five claws on its edge.
        let wrist = Vec3::new(0.030, -0.004, 0.021 * s);
        let palm = wrist + Vec3::new(0.012, 0.000, 0.014 * s);
        let up = Vec3::new(0.0, 0.011, 0.002 * s);
        let on = Vec3::new(0.013, 0.0, 0.006 * s);
        for (from, to) in [(-1.0f32, 0.0f32), (0.0, 1.0)] {
            b.face([wrist, palm + up * from, palm + up * to], pink * 0.85, 0.0);
        }
        for k in 0..5 {
            let t = k as f32 / 2.0 - 1.0;
            let (p, q) = (palm + up * (t - 0.2), palm + up * (t + 0.2));
            b.face(
                [p, q, (p + q) * 0.5 + on * (1.0 - 0.25 * t * t)],
                pink * 1.15,
                0.0,
            );
        }
        // The hind foot, small.
        b.limb(
            &[
                v(-0.045, -0.010) + Vec3::Z * 0.022 * s,
                v(-0.052, -0.020) + Vec3::Z * 0.032 * s,
            ],
            0.004,
            pink * 0.8,
        );
    }
    b.limb(&[v(-0.070, 0.0), v(-0.094, 0.010)], 0.0035, belly);
    b
}

/// The faces of one.
pub fn faces(of: Small) -> Vec<Face> {
    match of {
        Small::Ant => ant(0.16),
        Small::AntSteps => ant(-0.16),
        Small::Termite => termite(false),
        Small::Soldier => termite(true),
        Small::Bee => bee(true),
        Small::BeeBeats => bee(false),
        Small::Mole => mole(),
        Small::Egg => egg(),
    }
    .0
}
