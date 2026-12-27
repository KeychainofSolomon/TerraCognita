//! What a man of the upright ones wears on his head, if he wears no hood.
//! There are fourteen, all built from the same few things: a band over the
//! skull behind the brows, and rays, leaves, coins, stones and sheets of
//! metal on it. Of what metal it is, but for the first two, is his own.

use super::robe::{COPPER, Cloth, GLASS, GOLD, PLAIN, SILVER, Weave, YARNS, across};
use super::upright::Upright;
use super::wear::Work;
use super::{BONE, Beast, Corner, Hide, Part, lot};
use glam::Vec3;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Headdress {
    /// Gold: tall rays, long and short in turn, and red stones.
    Rays,
    /// Silver: a low arch that bears a moon, and coins at the temples.
    Moon,
    /// A great disc with rays all round it.
    Sun,
    /// A fan of plumes with eyes.
    Plumes,
    /// Two horns in sleeves of metal, and a disc between.
    Horns,
    /// A serpent that rears up before the brow.
    Serpent,
    /// A wreath of leaves and berries.
    Laurel,
    /// A net of chains with a coin at every knot.
    Net,
    /// The ribbed shell of a scallop.
    Shell,
    /// A wall with merlons, as of a town.
    Tower,
    /// Branches of red coral.
    Coral,
    /// Striped cloth wound round and round, a brooch and one plume.
    Turban,
    /// The fangs of something larger, on a black band.
    Fangs,
    /// A flower of enamel, half open.
    Lotus,
}

impl Headdress {
    pub const ALL: [Headdress; 14] = [
        Headdress::Rays,
        Headdress::Moon,
        Headdress::Sun,
        Headdress::Plumes,
        Headdress::Horns,
        Headdress::Serpent,
        Headdress::Laurel,
        Headdress::Net,
        Headdress::Shell,
        Headdress::Tower,
        Headdress::Coral,
        Headdress::Turban,
        Headdress::Fangs,
        Headdress::Lotus,
    ];
}

/// How far round the skull a band goes on each side.
const HALF: f32 = 1.30;
const TURQUOISE: Vec3 = Vec3::new(0.030, 0.190, 0.180);

fn arc(many: usize, half: f32, at: impl Fn(f32) -> Vec3) -> Vec<Vec3> {
    (0..=many)
        .map(|n| at((n as f32 / many as f32 * 2.0 - 1.0) * half))
        .collect()
}

impl Beast {
    /// A sheet of metal through rows of places.
    pub(super) fn metal(&mut self, rows: &[Vec<Vec3>], ink: Vec3) {
        let from = self.corners.len();
        self.cloth(Cloth::Plain, rows, |_, _, _| (ink, PLAIN));
        let many = rows[0].len();
        let widest = rows.iter().map(|r| across(r)).fold(0.0, f32::max);
        for (k, c) in self.corners[from..].iter_mut().enumerate() {
            let along = (k % many) as f32 / (many - 1) as f32 * widest;
            let up = (k / many) as f32 / (rows.len() - 1) as f32;
            c.hide = Hide::Metal;
            c.on_marks = [along, up, Work::Band as usize as f32];
        }
    }

    /// A ray: three faces to a point.
    fn ray(&mut self, root: Vec3, way: Vec3, long: f32, half: f32, ink: Vec3) {
        let from = self.corners.len();
        self.quill(root, way, long, half, Hide::Metal, (ink, ink));
        for (k, c) in self.corners[from..].iter_mut().enumerate() {
            let (x, y) = [(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)][k % 3];
            c.on_marks = [x, y, Work::Ray as usize as f32];
        }
    }

    /// A wire or a short chain from place to place.
    pub(super) fn wire(&mut self, from: Vec3, to: Vec3, ink: Vec3) {
        let way = to - from;
        let long = way.length().max(1e-4);
        self.ray(from, way / long, long, 0.005, ink);
    }

    /// A leaf, a petal or a plume, keeled along its middle. `out` is where
    /// its upper side looks, `bend` how far it curls towards that.
    #[allow(clippy::too_many_arguments)]
    fn leaf(
        &mut self,
        work: Work,
        root: Vec3,
        way: Vec3,
        out: Vec3,
        (long, half): (f32, f32),
        bend: f32,
        ink: Vec3,
    ) {
        let aside = way.cross(out).normalize_or(Vec3::Z);
        let rows: [(f32, f32); 4] = [(0.0, 0.20), (0.38, 0.92), (0.74, 0.80), (1.0, 0.0)];
        let mut last: Option<[u32; 3]> = None;
        for (t, wide) in rows {
            let mid = root + way * long * t + out * bend * long * t * t;
            let row = [-1.0f32, 0.0, 1.0].map(|x| {
                let keel = if x == 0.0 { half * 0.22 } else { 0.0 };
                self.point(Corner {
                    at: mid + aside * x * half * wide - out * keel * wide,
                    tint: ink,
                    hide: Hide::Metal,
                    on_hide: [x * half, t * long],
                    on_marks: [x, t, work as usize as f32],
                })
            });
            if let Some(l) = last {
                self.join(&l, &row);
            }
            last = Some(row);
        }
    }

    pub(super) fn crown(&mut self, kind: &Upright, weave: &Weave) {
        self.begin(Part::Crown);
        let skull = |cut: f32, turn: f32, off: f32| Self::on_skull(kind, cut, turn, off);
        // What stands on the band stands up, and spreads a little.
        let stands = |turn: f32| {
            let (_, out) = skull(20.3, turn, 0.0);
            (Vec3::new(0.10, 1.0, 0.0) + out * 0.45).normalize()
        };
        let on_band = |turn: f32| skull(20.3, turn, 0.026).0;
        let own = |k: usize| lot(k, (kind.own & 0xffff) ^ (77 << 20));
        let metal = match kind.headdress {
            Headdress::Rays => GOLD,
            Headdress::Moon => SILVER,
            _ => [GOLD, SILVER, COPPER][(own(1) * 2.99) as usize],
        };
        // Silver sets off gold, and gold everything else.
        let other = if metal == GOLD { SILVER } else { GOLD };
        let glass = [GLASS, TURQUOISE, Vec3::new(0.030, 0.060, 0.260)][(own(2) * 2.99) as usize];
        let glass = if kind.headdress == Headdress::Rays {
            GLASS
        } else {
            glass
        };
        // Where the thing before the brow lies.
        let (front, out) = skull(20.62, 0.0, 0.034);
        let front_out = (out + Vec3::X * 1.1).normalize();

        if !matches!(
            kind.headdress,
            Headdress::Net | Headdress::Turban | Headdress::Fangs
        ) {
            let band = [(20.02, 0.018), (20.30, 0.034), (20.62, 0.018)]
                .map(|(cut, off)| arc(8, HALF, |turn| skull(cut, turn, off).0));
            self.metal(&band, metal);
        }
        let up = Vec3::new(0.10, 1.0, 0.0).normalize();
        match kind.headdress {
            Headdress::Rays => {
                // Long and short in turn, the longest in the middle.
                for n in 0..11 {
                    let turn = (n as f32 / 5.0 - 1.0) * 1.10;
                    let (high, half) = if n % 2 == 1 {
                        (0.225, 0.0175)
                    } else {
                        (0.120, 0.0125)
                    };
                    let high = high * (1.0 - 0.42 * (turn / 1.10).powi(2));
                    self.ray(on_band(turn), stands(turn), high, half, metal);
                }
                for (turn, half) in [(-0.55, 0.021), (0.55, 0.021)] {
                    let (mid, out) = skull(20.62, turn, 0.036);
                    self.stone(mid, (out + Vec3::X * 0.8).normalize(), half, metal, glass);
                }
                self.stone(front, front_out, 0.040, metal, glass);
            }
            Headdress::Moon => {
                let high = |turn: f32| 0.020 + 0.075 * (1.0 - (turn / HALF).powi(2));
                let rise = [0.0, 0.55, 1.0].map(|t| {
                    arc(10, HALF, |turn| {
                        skull(20.3, turn, 0.022).0 + stands(turn) * high(turn) * t
                    })
                });
                self.metal(&rise, metal);
                // On it the moon, lying on its back: from horn to horn, by
                // way of below.
                let mid = on_band(0.0) + stands(0.0) * (high(0.0) + 0.075);
                let rim = |reach: f32, lift: f32, pull: f32| -> Vec<Vec3> {
                    (0..=8)
                        .map(|n| {
                            let t = n as f32 / 4.0 - 1.0;
                            let (s, c) = (t * 2.25).sin_cos();
                            let at = |reach: f32, lift: f32| {
                                mid + up * (lift - c * reach) + Vec3::Z * s * reach
                            };
                            at(0.095, 0.0).lerp(at(reach, lift), pull * (1.0 - t.powi(4)))
                        })
                        .collect()
                };
                self.metal(
                    &[rim(0.066, 0.030, 0.0), rim(0.066, 0.030, 1.0)],
                    metal * 1.15,
                );
                for n in 0..5 {
                    let turn = (n as f32 / 2.0 - 1.0) * 0.86;
                    let mid = on_band(turn) + stands(turn) * high(turn) * 0.52;
                    let half = [0.018, 0.023, 0.031, 0.023, 0.018][n];
                    self.coin(mid + Vec3::X * 0.010, Vec3::X, half, other);
                }
                // And coins on chains from its ends, before the temples.
                for s in [-1.0f32, 1.0] {
                    for (n, long) in [0.075f32, 0.120, 0.085].into_iter().enumerate() {
                        let (from, _) = skull(20.15 + 0.42 * n as f32, 1.12 * s, 0.030);
                        let from = from + Vec3::Z * s * 0.018;
                        let to = from - Vec3::Y * long;
                        self.wire(from, to, metal);
                        let out = Vec3::new(0.25, 0.0, s).normalize();
                        self.coin(to - Vec3::Y * 0.014, out, 0.020, other);
                    }
                }
            }
            Headdress::Sun => {
                let half = 0.090 + 0.025 * own(3);
                let mid = on_band(0.0) + up * (half + 0.055);
                self.coin(mid + Vec3::X * 0.012, Vec3::X, half, metal);
                self.stone(mid + Vec3::X * 0.030, Vec3::X, half * 0.34, other, glass);
                let many = 12 + 2 * (own(4) * 3.0) as usize;
                for n in 0..many {
                    let (s, c) = (n as f32 / many as f32 * TAU).sin_cos();
                    let way = up * c + Vec3::Z * s;
                    let long = if n % 2 == 0 { 0.095 } else { 0.055 };
                    self.ray(mid + way * half * 0.86, way, long, 0.015, metal);
                }
            }
            Headdress::Plumes => {
                let many = 7 + 2 * (own(3) * 1.99) as usize;
                for n in 0..many {
                    let f = n as f32 / (many - 1) as f32 * 2.0 - 1.0;
                    let way = (up * (0.95 * f).cos() + Vec3::Z * (0.95 * f).sin()).normalize();
                    let root = on_band(0.62 * f) + Vec3::X * 0.012 * (n % 2) as f32;
                    let long = 0.330 - 0.110 * f * f;
                    let k = (own(5) * 5.0) as usize + n % 2 * (1 + (own(6) * 3.99) as usize);
                    let ink = YARNS[k % 5] * 0.95;
                    let size = (long, 0.040);
                    self.leaf(Work::Plume, root, way, Vec3::NEG_X, size, 0.16, ink);
                }
                self.stone(front, front_out, 0.036, metal, glass);
            }
            Headdress::Horns => {
                let curl = 0.6 + 0.5 * own(3);
                for s in [-1.0f32, 1.0] {
                    let root = on_band(0.62 * s);
                    // Out, up, and in again.
                    let places: Vec<(Vec3, f32)> = (0..=7)
                        .map(|n| {
                            let t = n as f32 / 7.0;
                            let aside = 0.150 * (t * 3.0).sin() * (1.0 - 0.25 * t);
                            let high = 0.300 * t - 0.030 * (1.0 - t) * t;
                            let at =
                                root + Vec3::new(-0.05 * t, high, s * aside * (0.6 + curl * 0.6));
                            (at, 0.030 * (1.0 - t).powf(0.7))
                        })
                        .collect();
                    self.limb(&places, 7, Hide::Horn, (BONE * 0.45, BONE * 1.0), None);
                    let cap: Vec<Vec<Vec3>> = [(0.0f32, 0.042f32), (0.5, 0.036), (1.0, 0.038)]
                        .into_iter()
                        .map(|(t, half)| {
                            let mid = places[0].0.lerp(places[1].0, t);
                            (0..=6)
                                .map(|n| {
                                    let (s, c) = (n as f32 / 6.0 * TAU).sin_cos();
                                    mid + Vec3::new(c, 0.0, s) * half
                                })
                                .collect()
                        })
                        .collect();
                    self.metal(&cap, metal);
                }
                let mid = on_band(0.0) + up * 0.095;
                self.coin(mid, Vec3::X, 0.066, metal);
                self.stone(mid + Vec3::X * 0.012, Vec3::X, 0.026, other, glass);
            }
            Headdress::Serpent => {
                // It lies along the band and rears up before the brow.
                let base = front - Vec3::Y * 0.004;
                let places: Vec<(Vec3, f32)> = [
                    (-0.150, -0.005, 0.110, 0.006),
                    (-0.120, 0.016, 0.050, 0.013),
                    (-0.080, 0.024, -0.030, 0.017),
                    (-0.030, 0.028, -0.030, 0.018),
                    (0.010, 0.030, 0.015, 0.018),
                    (0.015, 0.080, 0.010, 0.019),
                    (-0.012, 0.135, 0.000, 0.019),
                    (-0.012, 0.185, 0.000, 0.017),
                    (0.022, 0.216, 0.000, 0.021),
                    (0.062, 0.212, 0.000, 0.013),
                    (0.078, 0.208, 0.000, 0.0),
                ]
                .map(|(x, y, z, half)| (base + Vec3::new(x, y, z), half))
                .to_vec();
                let from = self.corners.len();
                self.limb(&places, 6, Hide::Metal, (metal, metal), None);
                for c in &mut self.corners[from..] {
                    c.on_marks = [c.on_hide[1], c.on_hide[0], Work::Band as usize as f32];
                }
                // Its hood, and stones for eyes.
                let neck = base + Vec3::new(0.004, 0.075, 0.0);
                self.leaf(
                    Work::Leaf,
                    neck,
                    up,
                    Vec3::NEG_X,
                    (0.140, 0.056),
                    0.02,
                    metal,
                );
                for s in [-1.0f32, 1.0] {
                    let eye = base + Vec3::new(0.034, 0.222, 0.017 * s);
                    let out = Vec3::new(0.3, 0.2, s).normalize();
                    self.stone(eye, out, 0.009, other, GLASS);
                }
            }
            Headdress::Laurel => {
                let many = 7 + (own(3) * 2.99) as usize;
                for s in [-1.0f32, 1.0] {
                    for n in 0..many {
                        let t = n as f32 / many as f32;
                        let turn = s * HALF * (1.0 - t);
                        let (root, out) = skull(20.3, turn, 0.024);
                        // Along the band, to the middle, by turns before and
                        // behind it.
                        let on = skull(20.3, turn - s * 0.12, 0.024).0 - root;
                        let lean = if n % 2 == 0 { 0.55 } else { -0.45 };
                        let way = on.normalize_or(up) + up * 0.55 + Vec3::X * lean;
                        let size = (0.098 + 0.02 * own(10 + n), 0.022);
                        self.leaf(Work::Leaf, root, way.normalize(), out, size, 0.12, metal);
                        if n % 3 == 1 {
                            self.boss_berry(root + out * 0.020, out, glass);
                        }
                    }
                }
            }
            Headdress::Net => {
                let on = |cut: f32, turn: f32| skull(cut, turn, 0.016);
                const CUTS: [f32; 4] = [19.9, 20.6, 21.3, 22.0];
                let turns = [-1.05f32, -0.52, 0.0, 0.52, 1.05];
                for (k, cut) in CUTS.into_iter().enumerate() {
                    for (n, turn) in turns.into_iter().enumerate() {
                        let shift = if k % 2 == 1 { 0.26 } else { 0.0 };
                        let turn = turn + shift;
                        let (at, out) = on(cut, turn);
                        if turn < 1.25 {
                            let half = if k == 3 && n == 2 { 0.026 } else { 0.017 };
                            let look = (out + Vec3::X * 0.5).normalize();
                            self.coin(at + out * 0.004, look, half, metal);
                        }
                        if k < 3 {
                            // Two chains from each knot to the next row.
                            for side in [-0.26f32, 0.26] {
                                let to = turn + side;
                                if to.abs() < 1.2 {
                                    let (to, _) = on(CUTS[k + 1], to);
                                    self.wire(at, to, metal * 0.8);
                                }
                            }
                        }
                    }
                }
                let (drop, out) = skull(22.0, 0.0, 0.030);
                self.stone(drop, (out + Vec3::X).normalize(), 0.030, metal, glass);
                for s in [-1.0f32, 1.0] {
                    let from = skull(20.2, 1.15 * s, 0.024).0;
                    let to = from - Vec3::Y * 0.13 + Vec3::Z * 0.02 * s;
                    self.wire(from, to, metal);
                    self.stone(to, Vec3::new(0.3, 0.0, s).normalize(), 0.024, metal, glass);
                }
            }
            Headdress::Shell => {
                const RIBS: usize = 18;
                let high = 0.215 + 0.04 * own(3);
                let rows: Vec<Vec<Vec3>> = [0.0f32, 0.35, 0.75, 1.0]
                    .into_iter()
                    .map(|t| {
                        arc(RIBS, 1.0, |f| {
                            let k = ((f + 1.0) * 0.5 * RIBS as f32).round() as i32;
                            // Ribbed, and scalloped at its rim.
                            let rib = if k % 2 == 0 { 1.0 } else { -1.0 };
                            let turn = f * 1.25;
                            let way = up * turn.cos() + Vec3::Z * turn.sin();
                            let long = high * (1.0 - 0.18 * f * f) + 0.012 * rib;
                            let root = on_band(0.36 * f);
                            root + way * long * t + Vec3::X * (0.010 * rib * t - 0.07 * t * t)
                        })
                    })
                    .collect();
                self.metal(&rows, metal.lerp(BONE, 0.45));
                self.stone(front, front_out, 0.034, metal, BONE * 1.3);
            }
            Headdress::Tower => {
                // Low and high in turn, square.
                let high = 0.075 + 0.03 * own(3);
                const PARTS: usize = 22;
                let wall = |t: f32| {
                    (0..=PARTS)
                        .map(|n| {
                            // Two places for each step, one before and one
                            // after it.
                            let f = (n.div_ceil(2) * 2) as f32 / PARTS as f32 * 2.0 - 1.0;
                            let tall = if n / 2 % 2 == 0 { high } else { high + 0.052 };
                            on_band(f * 1.12) + stands(f * 1.12) * tall * t
                        })
                        .collect::<Vec<_>>()
                };
                self.metal(&[wall(0.0), wall(0.5), wall(1.0)], metal);
                for n in 0..3 {
                    let turn = (n as f32 - 1.0) * 0.55;
                    let mid = on_band(turn) + stands(turn) * high * 0.55;
                    let out = Vec3::new(1.0, 0.0, 0.5 * turn).normalize();
                    self.stone(mid + out * 0.014, out, 0.024, other, glass);
                }
            }
            Headdress::Coral => {
                let red = [GLASS * 0.8, Vec3::new(0.260, 0.060, 0.030), BONE * 0.9]
                    [(own(3) * 2.99) as usize];
                for n in 0..7 {
                    let f = n as f32 / 3.0 - 1.0;
                    let way = stands(f * 1.05);
                    let root = on_band(f * 1.05);
                    let long = 0.130 + 0.090 * own(20 + n) + 0.05 * (1.0 - f * f);
                    let bent = Vec3::new(0.3 * (own(30 + n) - 0.5), 0.0, 0.5 * (own(40 + n) - 0.5));
                    let at = |t: f32| root + (way + bent * t) * long * t;
                    let stem = [(at(0.0), 0.017), (at(0.5), 0.013), (at(1.0), 0.005)];
                    self.limb(&stem, 6, Hide::Horn, (red * 0.7, red * 1.2), None);
                    for (t, s) in [(0.38, -1.0f32), (0.62, 1.0)] {
                        let side = Vec3::new(0.25 * s, 0.75, 0.80 * s).normalize();
                        let twig = [(at(t), 0.011), (at(t) + side * long * 0.42, 0.004)];
                        self.limb(&twig, 6, Hide::Horn, (red * 0.8, red * 1.25), None);
                    }
                }
                self.stone(front, front_out, 0.032, metal, BONE * 1.3);
            }
            Headdress::Turban => {
                // Each turn of it is a roll, and lies over the one before.
                let broad = weave.wide();
                for (n, (from, to, off)) in [
                    (19.35f32, 20.25f32, 0.070f32),
                    (19.85, 20.75, 0.088),
                    (20.35, 21.15, 0.066),
                ]
                .into_iter()
                .enumerate()
                {
                    let tilt = [0.22, -0.20, 0.10][n];
                    let roll: Vec<Vec<Vec3>> = (0..=4)
                        .map(|k| {
                            let t = k as f32 / 4.0;
                            let puff = (t * std::f32::consts::PI).sin();
                            arc(12, 1.62, |turn| {
                                let cut = from + (to - from) * t + tilt * turn;
                                skull(cut, turn, 0.008 + off * puff).0
                            })
                        })
                        .collect();
                    self.cloth(Cloth::Plain, &roll, |k, _, _| {
                        (weave.dye, broad * k as f32 / 4.0 * 0.999)
                    });
                }
                let (mid, out) = skull(20.75, 0.0, 0.100);
                let look = (out * 0.6 + Vec3::X).normalize();
                let way = Vec3::new(-0.12, 1.0, 0.10).normalize();
                let ink = YARNS[(own(4) * 4.99) as usize];
                let size = (0.270, 0.044);
                self.leaf(Work::Plume, mid, way, Vec3::NEG_X, size, 0.22, ink);
                self.stone(mid + look * 0.010, look, 0.040, metal, glass);
            }
            Headdress::Fangs => {
                let band = [(19.95, 0.016), (20.30, 0.026), (20.65, 0.016)]
                    .map(|(cut, off)| arc(8, 1.45, |turn| skull(cut, turn, off).0));
                let black = Vec3::new(0.020, 0.015, 0.012);
                self.cloth(Cloth::Plain, &band, |_, _, _| (black, PLAIN));
                for n in 0..9 {
                    let f = n as f32 / 4.0 - 1.0;
                    let long = 0.165 - 0.075 * f * f + if n % 2 == 0 { 0.0 } else { -0.045 };
                    let root = on_band(f * 1.15);
                    let way = stands(f * 1.15);
                    let bow = Vec3::X * long * 0.28;
                    let fang = [
                        (root - way * 0.010, 0.017),
                        (root + way * long * 0.5 + bow * 0.8, 0.013),
                        (root + way * long + bow * 0.4, 0.0),
                    ];
                    self.limb(&fang, 6, Hide::Horn, (BONE * 0.7, BONE * 1.35), None);
                    let (knot, out) = skull(20.62, f * 1.15, 0.026);
                    self.coin(knot, (out + Vec3::X).normalize(), 0.013, metal);
                }
            }
            Headdress::Lotus => {
                let ink = [
                    Vec3::new(0.300, 0.075, 0.130),
                    Vec3::new(0.230, 0.215, 0.180),
                    Vec3::new(0.050, 0.110, 0.260),
                ][(own(3) * 2.99) as usize];
                let heart = on_band(0.0) + up * 0.020;
                for (many, open, long, tone) in [
                    (9usize, 1.35f32, 0.135f32, 0.75f32),
                    (7, 0.92, 0.170, 1.0),
                    (5, 0.48, 0.185, 1.25),
                ] {
                    for n in 0..many {
                        let f = n as f32 / (many - 1) as f32 * 2.0 - 1.0;
                        let turn = f * open;
                        let way = up * turn.cos() + Vec3::Z * turn.sin();
                        let root = heart + Vec3::X * 0.018 * (1.3 - open);
                        let size = (long, 0.036);
                        self.leaf(Work::Leaf, root, way, Vec3::X, size, 0.14, ink * tone);
                    }
                }
                self.stone(heart + Vec3::X * 0.040, Vec3::X, 0.034, metal, glass);
            }
        }
    }

    fn boss_berry(&mut self, at: Vec3, out: Vec3, ink: Vec3) {
        self.stone(at, (out + Vec3::X * 0.4).normalize(), 0.013, ink * 0.5, ink);
    }
}
