//! What the men of the upright ones wear. There are six garbs, and all are of
//! the same few parts: a long skirt that is open behind for the tail, a short
//! mantle or a cloak to the ground, wide sleeves, a sash with a fringe,
//! strands and plates on the breast. Three have a hood, under which the frill
//! lies shut, and a veil that hangs from the snout; with the others he shows
//! his frill and wears a headdress (`crown.rs`).
//!
//! Which dyes, which stripes in which order, and how large the figures are,
//! is each man's own. How it is painted is in `wear.rs`.

use super::fit::Fit;
use super::flesh::{Site, Stuff};
use super::upright::{SPINE, Upright};
use super::wear::Work;
use super::{BONE, Beast, Corner, Dice, Hide, Part, Rib, angular, smooth};
use crate::seed::mix;
use glam::Vec3;
use std::f32::consts::TAU;

const BLACK: Vec3 = Vec3::new(0.014, 0.012, 0.016);
pub(super) const SILVER: Vec3 = Vec3::new(0.300, 0.295, 0.275);
pub(super) const GOLD: Vec3 = Vec3::new(0.380, 0.215, 0.040);
pub(super) const COPPER: Vec3 = Vec3::new(0.310, 0.125, 0.055);
pub(super) const GLASS: Vec3 = Vec3::new(0.260, 0.020, 0.040);
const MADDER: Vec3 = Vec3::new(0.190, 0.017, 0.015);
const LEAF: Vec3 = Vec3::new(0.018, 0.075, 0.040);
const SAFFRON: Vec3 = Vec3::new(0.260, 0.125, 0.014);
const LINEN: Vec3 = Vec3::new(0.225, 0.195, 0.145);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Garb {
    /// Dyed in the piece, with striped borders, a black sash and beads.
    Striped,
    /// Red and black patchwork, a hood, a veil of beads, a grey woven sash.
    Pieced,
    /// A black cloak to the ground, stitched red at its edges, a hood and a
    /// veil of coins.
    Stitched,
    /// All black, a wound ring on the hood, and strands with green and red
    /// tassels.
    Tasselled,
    /// Saffron and rust, with small mirrors sewn on.
    Mirrored,
    /// Three flounces, tied and dyed in rings, under a pale mantle.
    Tiered,
}

impl Garb {
    pub const ALL: [Garb; 6] = [
        Garb::Striped,
        Garb::Pieced,
        Garb::Stitched,
        Garb::Tasselled,
        Garb::Mirrored,
        Garb::Tiered,
    ];

    /// Whether it is a cloak that lies over the shoulders, open before.
    fn cloaked(self) -> bool {
        matches!(self, Garb::Stitched | Garb::Tasselled)
    }

    /// Whether it has a hood, so that frill and headdress are not seen.
    pub fn hooded(self) -> bool {
        matches!(self, Garb::Pieced | Garb::Stitched | Garb::Tasselled)
    }
}

/// What is worked into a cloth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cloth {
    Plain = 0,
    Pieced = 1,
    Stitched = 2,
    Beaded = 3,
    Coins = 4,
    Woven = 5,
    Mirrors = 6,
    Rings = 7,
}

/// A cloth is told by where its places across begin.
const APART: f32 = 100.0;

impl Cloth {
    /// Which a place across is of, and that place.
    pub(super) fn of(across: f32) -> (Self, f32) {
        const ALL: [Cloth; 8] = [
            Cloth::Plain,
            Cloth::Pieced,
            Cloth::Stitched,
            Cloth::Beaded,
            Cloth::Coins,
            Cloth::Woven,
            Cloth::Mirrors,
            Cloth::Rings,
        ];
        let k = ((across + 0.5 * APART) / APART).floor().clamp(0.0, 7.0);
        (ALL[k as usize], across - k * APART)
    }
}

/// What robes are dyed: violet, plum, night blue, madder, and iron grey.
const DYES: [Vec3; 5] = [
    Vec3::new(0.052, 0.036, 0.101),
    Vec3::new(0.070, 0.021, 0.049),
    Vec3::new(0.020, 0.030, 0.075),
    Vec3::new(0.087, 0.020, 0.015),
    Vec3::new(0.041, 0.038, 0.044),
];
/// The yarns of the borders: ochre, rose, white, blue and pale blue.
pub(super) const YARNS: [Vec3; 5] = [
    Vec3::new(0.252, 0.126, 0.016),
    Vec3::new(0.204, 0.033, 0.075),
    Vec3::new(0.210, 0.189, 0.153),
    Vec3::new(0.018, 0.048, 0.150),
    Vec3::new(0.084, 0.156, 0.204),
];

/// The cloth of one man.
#[derive(Clone, Copy, Debug)]
pub(super) struct Weave {
    pub(super) dye: Vec3,
    /// What figures are worked in: a dark one, a strong one, another, and a
    /// pale one.
    pub(super) inks: [Vec3; 4],
    /// How large they are, against the common.
    pub(super) size: f32,
    /// Stripe by stripe, out from the edge: where each ends, in metres, and
    /// its colour.
    stripes: [(f32, Vec3); 7],
}

impl Weave {
    pub(super) fn new(garb: Garb, own: u64) -> Self {
        let mut dice = Dice(mix(own ^ 0x00c1_07e5));
        let pick = dice.roll();
        let tone = 0.85 + 0.30 * dice.roll();
        let of = |all: &[Vec3]| all[(pick * all.len() as f32) as usize % all.len()] * tone;
        // The ground, the inks, and the yarns of the border; some garbs have
        // their border in a fixed order, and only its widths are his own.
        let (dye, inks, yarns): (Vec3, [Vec3; 4], &[Vec3]) = match garb {
            Garb::Striped => (of(&DYES), [BLACK, MADDER, LEAF, LINEN], &YARNS),
            Garb::Pieced => {
                let red = of(&[MADDER, MADDER * 0.8 + SAFFRON * 0.25, YARNS[1] * 0.8]);
                (BLACK * 1.5, [BLACK, red, LEAF, SAFFRON], &[MADDER, BLACK])
            }
            Garb::Stitched => {
                let red = of(&[MADDER, MADDER + SAFFRON * 0.35, YARNS[1] * 0.9]);
                let trim: &[Vec3] = &[SAFFRON, BLACK, MADDER];
                (BLACK * 1.3, [BLACK, red, LEAF, SAFFRON * 1.1], trim)
            }
            Garb::Tasselled => {
                let trim: &[Vec3] = &[LINEN, BLACK];
                (BLACK * 1.2, [BLACK, MADDER * 1.2, LEAF * 1.7, LINEN], trim)
            }
            Garb::Mirrored => {
                let ground = of(&[SAFFRON * 0.62, COPPER * 0.42, MADDER * 0.62, LEAF * 0.9]);
                (ground, [BLACK, YARNS[1], YARNS[3], SAFFRON * 1.2], &YARNS)
            }
            Garb::Tiered => {
                let ground = of(&[DYES[2] * 1.1, DYES[0], LEAF * 0.75, DYES[3] * 0.9]);
                let trim: &[Vec3] = &[LINEN, DYES[2], LINEN, YARNS[0]];
                (ground, [BLACK, MADDER, LEAF, LINEN], trim)
            }
        };
        let free = yarns.len() == YARNS.len();
        let bold = match garb {
            Garb::Pieced => 2.1,
            Garb::Tasselled => 0.55,
            _ => 1.0,
        };
        let (mut far, mut last) = (0.0, 9);
        let stripes = std::array::from_fn(|n| {
            let mut k = (dice.roll() * 5.0) as usize % 5;
            // Never the same twice running.
            if k == last {
                k = (k + 1 + (dice.roll() * 3.99) as usize) % 5;
            }
            last = k;
            far += (0.014 + 0.024 * dice.roll()) * bold;
            (far, yarns[if free { k } else { n % yarns.len() }])
        });
        Self {
            dye,
            inks,
            size: 0.80 + 0.45 * dice.roll(),
            stripes,
        }
    }

    /// How wide the border is.
    pub(super) fn wide(&self) -> f32 {
        self.stripes[6].0
    }

    /// The border so far in from its edge, if that is border: the colour of
    /// the stripe, which it is, and how far across that, from 0 to 1.
    pub(super) fn stripe(&self, far: f32) -> Option<(Vec3, usize, f32)> {
        let k = self.stripes.iter().position(|(end, _)| far < *end)?;
        let from = if k == 0 { 0.0 } else { self.stripes[k - 1].0 };
        let (end, yarn) = self.stripes[k];
        (far >= 0.0).then(|| (yarn, k, (far - from) / (end - from)))
    }
}

/// How much wider than the body all is cut: with this much hardly any skin
/// comes through on the heaviest (`examples/fitting.rs`).
const EASE: f32 = 0.010;
/// Not in the border.
pub(super) const PLAIN: f32 = 9.0;

/// How a skirt falls. Going down: how high, its middle, its half-widths
/// forward and aside, how far round it goes from before, and how deep its
/// folds are.
const FALL: [(f32, f32, f32, f32, f32, f32); 6] = [
    (1.250, -0.030, 0.215, 0.215, 0.470, 0.00),
    (1.060, -0.070, 0.300, 0.320, 0.440, 0.03),
    (0.860, -0.045, 0.375, 0.400, 0.415, 0.05),
    (0.640, -0.010, 0.430, 0.435, 0.400, 0.07),
    (0.430, 0.010, 0.455, 0.465, 0.395, 0.09),
    (0.235, 0.015, 0.485, 0.500, 0.390, 0.10),
];

/// How far round a skirt goes so many rows down.
fn round_at(k: f32) -> f32 {
    let i = (k as usize).min(FALL.len() - 2);
    FALL[i].4 + (FALL[i + 1].4 - FALL[i].4) * (k - i as f32)
}

/// 0 looks forward and down the belly, a quarter to the side.
fn on_trunk(spine: &[Rib], cut: f32, turn: f32, off: f32) -> Vec3 {
    let (s, c) = (turn * TAU).sin_cos();
    let (at, _, out) = Beast::on(spine, cut, (s, -c));
    // Looser or closer, all of it.
    at + out * off
}

impl Beast {
    /// A place on what hangs from the waist: so many rows down, so far round
    /// from before, on the back of a fold or in it.
    fn hung(spine: &[Rib], fit: Fit, k: f32, turn: f32, deep: f32) -> Vec3 {
        let slack = fit.slack + EASE;
        // It comes out from under the sash.
        let waist = on_trunk(spine, 10.2, turn, 0.026 + slack);
        let i = (k as usize).min(FALL.len() - 2);
        let t = k - i as f32;
        let (a, b) = (FALL[i], FALL[i + 1]);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let (s, c) = (turn * TAU).sin_cos();
        let fold = 1.0 - deep * mix(a.5, b.5);
        let at = Vec3::new(
            mix(a.1, b.1) + (mix(a.2, b.2) + slack) * c * fold,
            mix(a.0, b.0) + fit.hem * k / 5.0,
            (mix(a.3, b.3) + slack) * s * fold,
        );
        waist.lerp(at, k.min(1.0))
    }

    /// What the women wear: a sash, a long cloth before, and a flap over each
    /// hip, so that tail and fin are free. It is of the same six garbs.
    pub(super) fn loincloth(
        &mut self,
        kind: &Upright,
        garb: Garb,
        weave: &Weave,
        spine: &[Rib],
        strong: f32,
    ) {
        let [_, red, green, pale] = weave.inks;
        // Her thighs are thicker than his.
        let fit = Fit {
            slack: kind.fit.slack + 0.020 + 0.022 * strong.max(0.0),
            ..kind.fit
        };
        let waist =
            |cut: f32, turn: f32, off: f32| on_trunk(spine, cut, turn, off + kind.fit.slack + EASE);
        // A panel between two turns, from the sash to so many rows down.
        let panel = |from: f32, to: f32, low: f32, off: f32, many: usize| -> Vec<Vec<Vec3>> {
            (0..=5)
                .map(|r| {
                    let k = 0.10 + (low - 0.10) * r as f32 / 5.0;
                    (0..=many)
                        .map(|n| {
                            let turn = from + (to - from) * n as f32 / many as f32;
                            let fold = if n % 2 == 0 { -0.45 } else { 0.45 };
                            let at = Self::hung(spine, fit, k, turn, fold);
                            let out = Vec3::new(at.x + 0.04, 0.0, at.z).normalize_or(Vec3::X);
                            at + out * off
                        })
                        .collect()
                })
                .collect()
        };
        let made = match garb {
            Garb::Pieced => Cloth::Pieced,
            Garb::Stitched => Cloth::Stitched,
            Garb::Mirrored => Cloth::Mirrors,
            Garb::Tiered => Cloth::Rings,
            _ => Cloth::Plain,
        };
        let shade = |n: usize| if n.is_multiple_of(2) { 1.0 } else { 0.68 };
        self.begin(Part::Skirt);
        // Over the hips, longer behind.
        let low = if garb == Garb::Tiered { 1.55 } else { 2.05 };
        for s in [-1.0f32, 1.0] {
            let flap = panel(0.150 * s, 0.425 * s, low, 0.0, 8);
            self.cloth(made, &flap, |_, n, fall| {
                (weave.dye * shade(n), (fall - 0.012) * 1.6)
            });
            if garb == Garb::Tiered {
                let flap = panel(0.150 * s, 0.425 * s, 0.95, 0.022, 8);
                self.cloth(made, &flap, |_, n, fall| {
                    (weave.dye * 1.4 * shade(n), (fall - 0.012) * 1.6)
                });
            }
            if garb == Garb::Pieced {
                self.fringe(&flap[5], 0.085, BLACK * 4.0);
            }
        }
        // Before, one over another.
        let sheets: &[(f32, f32, f32)] = match garb {
            Garb::Tasselled => &[(0.062, 3.70, 0.016)],
            Garb::Tiered => &[
                (0.092, 3.45, 0.012),
                (0.084, 2.45, 0.030),
                (0.076, 1.45, 0.048),
            ],
            _ => &[(0.088, 3.55, 0.014)],
        };
        let mut hem = Vec::new();
        for (n, (wide, low, off)) in sheets.iter().enumerate() {
            let sheet = panel(-wide, *wide, *low, *off, 6);
            let tone = 1.0 + 0.25 * n as f32;
            self.cloth(made, &sheet, |_, n, fall| {
                (weave.dye * tone * shade(n), (fall - 0.012) * 1.5)
            });
            if n == 0 {
                hem = sheet[5].clone();
            }
        }
        match garb {
            Garb::Striped | Garb::Mirrored | Garb::Tiered => {
                self.fringe(&hem, 0.060, YARNS[0] * 0.8);
            }
            Garb::Pieced => self.fringe(&hem, 0.170, BLACK * 4.0),
            Garb::Stitched => {
                for (n, at) in hem.iter().enumerate() {
                    let to = *at - Vec3::Y * if n % 2 == 0 { 0.030 } else { 0.055 };
                    self.wire(*at, to, SILVER * 0.7);
                    self.coin(to - Vec3::Y * 0.014, Vec3::X, 0.019, SILVER);
                }
            }
            Garb::Tasselled => {
                for (at, ink) in [(hem[0], green), (hem[3], red), (hem[6], green)] {
                    self.tassel(at - Vec3::Y * 0.006, 0.110, ink);
                }
            }
        }

        self.begin(Part::Sash);
        const ROUND: usize = 12;
        let (cloth, belt) = match garb {
            Garb::Pieced => (Cloth::Woven, pale),
            Garb::Stitched | Garb::Mirrored => (Cloth::Plain, red * 0.8),
            Garb::Tiered => (Cloth::Plain, SAFFRON * 0.55),
            _ => (Cloth::Plain, BLACK),
        };
        let wound = [
            (10.85, 0.024),
            (10.50, 0.044),
            (10.05, 0.046),
            (9.65, 0.030),
        ]
        .map(|(cut, off)| -> Vec<Vec3> {
            (0..=ROUND)
                .map(|n| waist(cut, n as f32 / ROUND as f32, off))
                .collect()
        });
        self.cloth(cloth, &wound, |k, _, _| {
            (belt * [1.0, 1.5, 0.7, 1.0][k], PLAIN)
        });
        // Beads that hang in loops from hip to hip, and a clasp.
        let loops: &[Vec3] = match garb {
            Garb::Striped => &[GLASS, SAFFRON],
            Garb::Pieced => &[LINEN],
            Garb::Stitched => &[MADDER, SAFFRON],
            Garb::Tasselled => &[LINEN, GLASS],
            Garb::Mirrored => &[SAFFRON, GLASS],
            Garb::Tiered => &[LINEN, YARNS[4]],
        };
        for (n, ink) in loops.iter().enumerate() {
            let places: Vec<Vec3> = (0..=10)
                .map(|k| {
                    let t = k as f32 / 5.0 - 1.0;
                    let low = 0.62 + 0.38 * n as f32;
                    let down = 0.05 + low * (1.0 - t * t);
                    let turn = 0.165 * t;
                    let at = Self::hung(spine, fit, down, turn, -0.45);
                    let out = Vec3::new(at.x + 0.04, 0.0, at.z).normalize_or(Vec3::X);
                    at + out * (0.012 + 0.006 * n as f32 + 0.034 * (1.0 - t * t))
                })
                .collect();
            self.strand(&places, 0.0125, *ink);
        }
        let metal = if matches!(garb, Garb::Mirrored | Garb::Tiered) {
            GOLD
        } else {
            SILVER
        };
        for (turn, half) in [(-0.085f32, 0.026f32), (0.0, 0.046), (0.085, 0.026)] {
            let mid = waist(10.27, turn, 0.066);
            let out = (mid - waist(10.27, turn, 0.0)).normalize_or(Vec3::X);
            if turn == 0.0 {
                self.stone(mid, out, half, metal, GLASS);
            } else {
                self.coin(mid, out, half, metal);
            }
        }
        if garb == Garb::Tasselled {
            // And tassels on her hips.
            for s in [-1.0f32, 1.0] {
                for (turn, down, ink) in [(0.135, 1.5, red), (0.165, 1.0, green)] {
                    let at = |k: f32| {
                        let at = Self::hung(spine, fit, k, turn * s, -0.45);
                        at + Vec3::new(at.x, 0.0, at.z).normalize_or(Vec3::X) * 0.030
                    };
                    self.strand(&[at(0.1), at(down * 0.5), at(down)], 0.013, pale);
                    self.tassel(at(down), 0.130, ink);
                }
            }
        }
    }

    /// A sheet of cloth through rows of places, from above down. `edge` says
    /// for a row and a place in it, and how far that is from the last row,
    /// how it is tinted and how far into the border it lies.
    pub(super) fn cloth(
        &mut self,
        cloth: Cloth,
        rows: &[Vec<Vec3>],
        edge: impl Fn(usize, usize, f32) -> (Vec3, f32),
    ) {
        let many = rows[0].len();
        // How far each place is from the hem, along the cloth.
        let mut fall = vec![vec![0.0f32; many]; rows.len()];
        for k in (0..rows.len() - 1).rev() {
            for n in 0..many {
                fall[k][n] = fall[k + 1][n] + rows[k][n].distance(rows[k + 1][n]);
            }
        }
        let widest = rows.iter().map(|r| across(r)).fold(0.0, f32::max);
        let mut last: Vec<u32> = Vec::new();
        for (k, row) in rows.iter().enumerate() {
            let ring: Vec<u32> = row
                .iter()
                .enumerate()
                .map(|(n, at)| {
                    let (tint, border) = edge(k, n, fall[k][n]);
                    let u = n as f32 / (many - 1) as f32 * widest;
                    let told = u + cloth as usize as f32 * APART;
                    self.point(Corner {
                        at: *at,
                        tint,
                        hide: Hide::Cloth,
                        on_hide: [u, -fall[k][n]],
                        on_marks: [border, told, fall[k][n]],
                    })
                })
                .collect();
            if !last.is_empty() {
                self.join(&last, &ring);
            }
            last = ring;
        }
    }

    /// A lock of yarn, or a lappet of cloth.
    fn yarn(&mut self, root: Vec3, way: Vec3, long: f32, half: f32, tint: Vec3) {
        let from = self.corners.len();
        self.quill(root, way, long, half, Hide::Cloth, (tint, tint * 0.8));
        for c in &mut self.corners[from..] {
            c.on_marks = [PLAIN, c.on_hide[0], c.on_hide[1]];
        }
    }

    /// A fringe under an edge of cloth.
    fn fringe(&mut self, edge: &[Vec3], long: f32, tint: Vec3) {
        for (n, pair) in edge.windows(2).enumerate() {
            for t in [0.25, 0.75] {
                let root = pair[0].lerp(pair[1], t) + Vec3::Y * 0.006;
                let way = Vec3::new(0.05, -1.0, 0.06 * (t - 0.5)).normalize();
                let long = long * if n % 2 == 0 { 1.0 } else { 0.88 };
                self.yarn(root, way, long, 0.012, tint);
            }
        }
    }

    /// A tassel: a bead, a neck, and a skirt of yarn.
    fn tassel(&mut self, at: Vec3, long: f32, tint: Vec3) {
        self.coin(at, Vec3::X, 0.017, SILVER);
        for n in 0..5 {
            let (s, c) = (n as f32 / 5.0 * TAU).sin_cos();
            let out = Vec3::new(c, 0.0, s);
            let root = at - Vec3::Y * 0.012 + out * 0.010;
            let way = (Vec3::NEG_Y + out * 0.16).normalize();
            self.yarn(root, way, long, 0.015, tint * (0.85 + 0.3 * (n % 2) as f32));
        }
    }

    /// A strand of beads.
    pub(super) fn strand(&mut self, places: &[Vec3], half: f32, tint: Vec3) {
        let knots: Vec<(Vec3, f32)> = places.iter().map(|at| (*at, half)).collect();
        let from = self.corners.len();
        self.limb(&knots, 6, Hide::Metal, (tint, tint), None);
        let mut way = vec![0.0f32];
        for p in places.windows(2) {
            way.push(way[way.len() - 1] + p[0].distance(p[1]));
        }
        let sides = (self.corners.len() - from) / places.len();
        for (k, c) in self.corners[from..].iter_mut().enumerate() {
            let along = way[(k / sides).min(way.len() - 1)];
            let round = (k % sides) as f32 / (sides - 1) as f32;
            c.on_marks = [along, round, Work::Beads as usize as f32];
        }
    }

    /// A flat piece of `sides` corners, `half` as wide and as high, on whose
    /// middle it is a little raised.
    fn boss(
        &mut self,
        work: Work,
        mid: Vec3,
        out: Vec3,
        half: (f32, f32),
        sides: usize,
        ink: Vec3,
    ) {
        let aside = Vec3::Y.cross(out).normalize_or(Vec3::Z);
        let up = out.cross(aside);
        let mut on = |x: f32, y: f32, lift: f32| {
            self.point(Corner {
                at: mid + aside * x * half.0 + up * y * half.1 + out * lift,
                tint: ink,
                hide: Hide::Metal,
                on_hide: [x * half.0, y * half.1],
                on_marks: [x, y, work as usize as f32],
            })
        };
        let middle = on(0.0, 0.0, half.0 * 0.15);
        let rim: Vec<u32> = (0..sides)
            .map(|n| {
                let turn = (n as f32 + 0.5) / sides as f32 * TAU;
                let (s, c) = turn.sin_cos();
                // A square one reaches into its corners.
                let far = if sides == 4 {
                    std::f32::consts::SQRT_2
                } else {
                    1.0
                };
                on(c * far, s * far, 0.0)
            })
            .collect();
        for n in 0..sides {
            self.triangles
                .extend([rim[n], rim[(n + 1) % sides], middle]);
        }
    }

    pub(super) fn coin(&mut self, mid: Vec3, out: Vec3, half: f32, ink: Vec3) {
        self.boss(Work::Coin, mid, out, (half, half), 7, ink);
    }

    pub(super) fn plate(&mut self, mid: Vec3, out: Vec3, half: (f32, f32), ink: Vec3) {
        self.boss(Work::Plate, mid, out, half, 4, ink);
    }

    /// A stone in a rim of metal.
    pub(super) fn stone(&mut self, mid: Vec3, out: Vec3, half: f32, metal: Vec3, glass: Vec3) {
        self.boss(Work::Coin, mid, out, (half, half * 1.1), 7, metal);
        let up = mid + out * half * 0.24;
        self.boss(Work::Stone, up, out, (half * 0.70, half * 0.78), 7, glass);
    }

    /// A wide sleeve from the elbow to before the wrist, open at the hand and
    /// hanging down there; and cuffs of silver, if his garb has them.
    pub(super) fn sleeve(&mut self, kind: &Upright, garb: Garb, weave: &Weave, bones: [Vec3; 4]) {
        const SIDES: usize = 9;
        self.begin(Part::Sleeves);
        let [shoulder, elbow, fore, wrist] = bones;
        let more = kind.fit.sleeve;
        // Cut to the arm that is in it.
        let stuff = Stuff::of(kind);
        let (upper_arm, forearm) = (stuff.room(0.135, Site::Arm), stuff.room(0.086, Site::Arm));
        let along = (wrist - elbow).normalize();
        // Round a bone that runs `along`.
        let round = |along: Vec3, mid: Vec3, half: f32, hang: f32| -> Vec<Vec3> {
            let side = along.cross(Vec3::Y).normalize_or(Vec3::Z);
            let other = side.cross(along);
            (0..=SIDES)
                .map(|n| {
                    let (s, c) = (n as f32 / SIDES as f32 * TAU).sin_cos();
                    let low = (-s).max(0.0);
                    mid + (side * c + other * s) * half - Vec3::Y * hang * low * low
                })
                .collect()
        };
        let ring = |mid: Vec3, half: f32, hang: f32| round(along, mid, half, hang);
        let end = fore.lerp(wrist, 0.72);
        let mut rows = vec![
            ring(elbow - along * 0.03, 0.106 + forearm + more, 0.0),
            ring(elbow.lerp(fore, 0.7), 0.120 + forearm + more, 0.02),
            ring(fore.lerp(end, 0.6), 0.128 + 0.6 * forearm + more, 0.07),
            ring(end, 0.142 + more, 0.15),
        ];
        if garb.cloaked() {
            // A cloak is open before: under it the sleeve goes all the way up.
            // Between the two bones it turns by degrees.
            let upper = (elbow - shoulder).normalize();
            rows[0] = round(
                upper.lerp(along, 0.5).normalize(),
                elbow,
                0.112 + forearm + more,
                0.0,
            );
            for (t, half) in [(0.62, 0.118), (0.28, 0.150), (-0.06, 0.168)] {
                let mid = shoulder.lerp(elbow, t);
                rows.insert(0, round(upper, mid, half + upper_arm + more, 0.0));
            }
        }
        let cloth = match garb {
            Garb::Mirrored => Cloth::Mirrors,
            Garb::Tiered => Cloth::Rings,
            _ => Cloth::Plain,
        };
        self.cloth(cloth, &rows, |_, _, fall| (weave.dye, fall));
        if garb.hooded() {
            let way = (wrist - fore).normalize();
            for t in [-0.030, 0.012] {
                let mid = wrist + way * t;
                let rows = [
                    ring(mid - way * 0.016, 0.058, 0.0),
                    ring(mid, 0.066, 0.0),
                    ring(mid + way * 0.016, 0.058, 0.0),
                ];
                self.metal(&rows, SILVER);
            }
        }
    }

    /// Everything but the sleeves. `wider` is how much further out than the
    /// common one's his shoulders are.
    pub(super) fn robe(
        &mut self,
        kind: &Upright,
        garb: Garb,
        weave: &Weave,
        spine: &[Rib],
        wider: f32,
    ) {
        let Fit { slack, .. } = kind.fit;
        let slack = slack + EASE;
        // Cut to the arms and thighs that are in it.
        let stuff = Stuff::of(kind);
        let (arms, legs) = (stuff.room(0.144, Site::Arm), stuff.room(0.156, Site::Hips));
        let wide = |more: f32| Fit {
            slack: kind.fit.slack + more,
            ..kind.fit
        };
        let dye = weave.dye;
        let [_, red, green, pale] = weave.inks;
        let pleat = |n: usize| if n.is_multiple_of(2) { 1.0 } else { 0.62 };
        let body = |cut: f32, turn: f32, off: f32| {
            // 0 looks forward and down the belly, a quarter to the side.
            let (s, c) = (turn * TAU).sin_cos();
            let (at, _, out) = Self::on(spine, cut, (s, -c));
            // Looser or closer, all of it.
            at + out * (off + slack)
        };

        self.begin(Part::Trunk);
        // The robe on the trunk, from the sash up under the mantle.
        const ROUND: usize = 12;
        let ring = |cut: f32, off: f32| -> Vec<Vec3> {
            (0..=ROUND)
                .map(|n| body(cut, n as f32 / ROUND as f32, off))
                .collect()
        };
        let trunk = [15.2, 13.8, 12.4, 11.2, 10.2].map(|cut| ring(cut, 0.022));
        let breast = match garb {
            Garb::Stitched => Cloth::Stitched,
            Garb::Mirrored => Cloth::Mirrors,
            _ => Cloth::Plain,
        };
        self.cloth(breast, &trunk, |_, n, _| {
            (dye * (0.6 + 0.4 * pleat(n)), PLAIN)
        });

        self.begin(Part::Skirt);
        // Its skirt, round the legs from one flank of the tail to the other.
        const FOLDS: usize = 22;
        let skirt = |k: f32, turn: f32, deep: f32| Self::hung(spine, wide(legs), k, turn, deep);
        // Down to `to`, standing off by `off` at its hem.
        let flounce = |from: f32, to: f32, off: f32, rows: usize| -> Vec<Vec<Vec3>> {
            (0..=rows)
                .map(|r| {
                    let t = r as f32 / rows as f32;
                    let k = from + (to - from) * t;
                    (0..=FOLDS)
                        .map(|n| {
                            let turn = (n as f32 / FOLDS as f32 * 2.0 - 1.0) * round_at(k);
                            let at = skirt(k, turn, if n % 2 == 0 { -1.0 } else { 1.0 });
                            let out = Vec3::new(at.x + 0.03, 0.0, at.z).normalize_or(Vec3::X);
                            at + out * off * t
                        })
                        .collect()
                })
                .collect()
        };
        let made = match garb {
            Garb::Pieced => Cloth::Pieced,
            Garb::Stitched => Cloth::Stitched,
            Garb::Mirrored => Cloth::Mirrors,
            Garb::Tiered => Cloth::Rings,
            _ => Cloth::Plain,
        };
        // Its border runs a little above the hem, and is narrow.
        let above = 0.05;
        let bordered = !matches!(garb, Garb::Pieced | Garb::Tasselled);
        let rows = flounce(0.0, 5.0, 0.0, 5);
        self.cloth(made, &rows, |k, n, fall| {
            let deep = 1.0 - 0.5 * smooth(0.0, 2.0, k as f32) * (1.0 - pleat(n));
            let border = if bordered {
                (fall - above) * 2.2
            } else {
                PLAIN
            };
            (dye * deep, border)
        });
        if garb == Garb::Tiered {
            for (to, off, tone) in [(3.35, 0.060, 1.25), (1.75, 0.085, 1.5)] {
                let rows = flounce(0.0, to, off, 3);
                self.cloth(made, &rows, |k, n, fall| {
                    let deep = 1.0 - 0.45 * (k as f32 / 3.0) * (1.0 - pleat(n));
                    (dye * deep * tone, (fall - 0.012) * 2.2)
                });
            }
        }

        self.begin(Part::Sash);
        // The sash, wound about the waist, and its two ends.
        let (sash, belt) = match garb {
            Garb::Pieced => (Cloth::Woven, pale),
            Garb::Stitched | Garb::Mirrored => (Cloth::Plain, red * 0.8),
            Garb::Tiered => (Cloth::Plain, SAFFRON * 0.55),
            _ => (Cloth::Plain, BLACK),
        };
        let wound = [(11.0, 0.028), (10.55, 0.048), (10.0, 0.048), (9.55, 0.028)];
        let wound = wound.map(|(cut, off)| ring(cut, off));
        self.cloth(sash, &wound, |k, _, _| {
            (belt * [1.0, 1.5, 0.7, 1.0][k], PLAIN)
        });
        let hang = |turn: f32, wide: f32, to: f32, off: f32| -> Vec<Vec<Vec3>> {
            (0..=5)
                .map(|k| {
                    let k = 0.15 + (to - 0.15) * k as f32 / 5.0;
                    [-0.5, 0.0, 0.5]
                        .map(|n| {
                            let at = skirt(k, turn + n * wide, -1.0);
                            at + Vec3::new(at.x + 0.05, 0.0, at.z).normalize_or(Vec3::X) * off
                        })
                        .to_vec()
                })
                .collect()
        };
        let broad = weave.wide() * 0.999;
        match garb {
            Garb::Tasselled => {}
            Garb::Pieced => {
                for (turn, to, off) in [(0.050, 3.6, 0.030), (-0.055, 2.8, 0.040)] {
                    let end = hang(turn, 0.100, to, off);
                    self.cloth(Cloth::Woven, &end, |_, _, _| (dye, PLAIN));
                    self.fringe(&end[5], 0.190, BLACK * 4.0);
                }
            }
            _ => {
                // The long end is all border: its stripes run down it.
                let flat = if garb == Garb::Tiered { 0.095 } else { 0.022 };
                let long = hang(0.035, 0.075, 4.35, flat);
                self.cloth(Cloth::Plain, &long, |_, n, _| (dye, broad * n as f32 / 2.0));
                let short = hang(-0.040, 0.080, 2.55, flat + 0.012);
                self.cloth(Cloth::Plain, &short, |_, _, _| (belt * 1.3, PLAIN));
                self.fringe(&short[5], 0.085, belt * 1.5);
                self.fringe(&long[5], 0.055, YARNS[0] * 0.8);
            }
        }

        self.begin(Part::Mantle);
        // The mantle, over both shoulders: it lies close round the neck, on
        // the shoulders, and falls from there past the elbows.
        let mantle = |turn: f32, k: usize| {
            let (s, c) = (turn * TAU).sin_cos();
            let side = s.abs().powf(0.85);
            let (cut, off) = [(16.3, 0.030), (15.0, 0.050), (13.7, 0.062), (12.4, 0.070)][k];
            // Lower behind than before.
            let back = [0.0, 0.2, 0.7, 1.7][k] * (-c).max(0.0);
            let near = body(cut - back, turn, off);
            if k == 0 {
                return near;
            }
            // Round the shoulder, before it and behind.
            let (x, y, z, round) = [
                (0.190, 1.855, 0.400, 0.135),
                (0.125, 1.610, 0.585, 0.150),
                (0.060, 1.130, 0.645, 0.130),
            ][k - 1];
            let far = Vec3::new(
                x + c * (round + slack + 1.3 * arms),
                y + slack + 0.8 * arms,
                (z + wider + slack + 0.8 * arms) * s.signum(),
            );
            // Between the two it hangs in folds.
            let fold = (turn * TAU * 10.0).cos() * [0.0, 0.010, 0.026][k - 1];
            near.lerp(far, side) + Vec3::new(c, 0.0, s) * fold
        };
        if garb.cloaked() {
            self.cloak(wide(1.5 * arms.max(legs)), weave, garb, &mantle);
        } else {
            const HANG: usize = 20;
            let rows: Vec<Vec<Vec3>> = (0..4)
                .map(|k| {
                    (0..=HANG)
                        .map(|n| mantle(n as f32 / HANG as f32, k))
                        .collect()
                })
                .collect();
            let (cloth, ink) = match garb {
                Garb::Mirrored => (Cloth::Mirrors, dye * 1.25),
                Garb::Tiered => (Cloth::Plain, LINEN * 0.62),
                _ => (Cloth::Plain, dye * 1.12),
            };
            self.cloth(cloth, &rows, |k, n, fall| {
                let deep = if k > 1 { 0.55 + 0.45 * pleat(n) } else { 1.0 };
                (ink * deep, fall)
            });
        }

        self.begin(Part::Breast);
        // What lies on the breast.
        let loop_of = |low: f32, wide: f32, off: f32| -> Vec<Vec3> {
            (0..=12)
                .map(|k| {
                    let t = k as f32 / 12.0 * 2.0 - 1.0;
                    body(low + (15.9 - low) * t.abs().powf(1.9), t * wide, off)
                })
                .collect()
        };
        let beads = match garb {
            Garb::Mirrored => [pale, red, YARNS[3] * 1.4],
            Garb::Tiered => [LINEN, YARNS[4], red],
            _ => [GLASS, BONE * 0.8, SAFFRON],
        };
        if !garb.hooded() {
            for (n, ink) in beads.into_iter().enumerate() {
                let n = n as f32;
                let places = loop_of(13.1 - 0.85 * n, 0.120 + 0.012 * n, 0.085 + 0.004 * n);
                self.strand(&places, 0.0125, ink);
            }
            let metal = if garb == Garb::Mirrored { GOLD } else { SILVER };
            for (cut, turn, half) in [
                (14.3, -0.060, (0.036, 0.048)),
                (14.3, 0.060, (0.036, 0.048)),
                (12.9, 0.0, (0.044, 0.060)),
            ] {
                let mid = body(cut, turn, 0.108);
                let out = (mid - body(cut, turn, 0.0)).normalize();
                self.plate(mid, out, half, metal);
            }
            self.crown(kind, weave);
        } else {
            self.hood(kind, garb, weave);
        }
        self.begin(Part::Breast);
        if garb == Garb::Tasselled {
            // Strands that hang down before him, with tassels on them.
            for s in [-1.0f32, 1.0] {
                for (turn, to, first) in [(0.055, 9.6, green), (0.095, 11.4, red)] {
                    let places: Vec<Vec3> = (0..=6)
                        .map(|k| {
                            let cut = 15.6 + (to - 15.6) * k as f32 / 6.0;
                            body(cut, turn * s, 0.110)
                        })
                        .collect();
                    self.strand(&places, 0.014, pale);
                    let other = if first == green { red } else { green };
                    self.tassel(places[3] + Vec3::X * 0.022, 0.100, other);
                    self.tassel(places[6], 0.140, first);
                }
            }
        }
    }

    /// A cloak from the shoulders to the ground, open before, with its border
    /// along the opening and the hem.
    fn cloak(&mut self, fit: Fit, weave: &Weave, garb: Garb, mantle: &dyn Fn(f32, usize) -> Vec3) {
        // How high, its middle, how far forward and aside it reaches, where
        // it opens before, and how far round it goes behind.
        const FALL: [(f32, f32, f32, f32, f32, f32); 7] = [
            (0.0, 0.0, 0.0, 0.0, 0.040, 0.500),
            (0.0, 0.0, 0.0, 0.0, 0.070, 0.500),
            (0.0, 0.0, 0.0, 0.0, 0.110, 0.500),
            (1.130, 0.010, 0.400, 0.640, 0.150, 0.490),
            (0.800, -0.020, 0.500, 0.625, 0.165, 0.440),
            (0.460, -0.010, 0.560, 0.625, 0.165, 0.415),
            (0.120, 0.000, 0.610, 0.650, 0.160, 0.400),
        ];
        const MANY: usize = 11;
        for side in [-1.0f32, 1.0] {
            let rows: Vec<Vec<Vec3>> = FALL
                .iter()
                .enumerate()
                .map(|(k, r)| {
                    (0..=MANY)
                        .map(|n| {
                            let turn = r.4 + (r.5 - r.4) * n as f32 / MANY as f32;
                            if k < 3 {
                                return mantle(turn * side, k);
                            }
                            let (s, c) = (turn * side * TAU).sin_cos();
                            let deep = 0.020 + 0.016 * (k - 3) as f32;
                            let fold = 1.0 + if n % 2 == 0 { deep } else { -deep };
                            Vec3::new(
                                r.1 + (r.2 + fit.slack + EASE) * c * fold,
                                r.0 + fit.hem * (k as f32 - 3.0) / 3.0,
                                (r.3 + fit.slack + EASE) * s * fold,
                            )
                        })
                        .collect()
                })
                .collect();
            let lines: Vec<f32> = rows.iter().map(|r| across(r)).collect();
            self.cloth(Cloth::Plain, &rows, |k, n, fall| {
                // In from the opening, or up from the hem.
                let open = lines[k] * n as f32 / MANY as f32;
                let deep = if n % 2 == 0 { 1.0 } else { 0.7 };
                (weave.dye * deep, (fall - 0.03).max(0.0).min(open))
            });
            if garb == Garb::Stitched {
                // At the hands, where the opening is held.
                let at = rows[3][0] + Vec3::X * 0.015;
                self.tassel(at, 0.150, SAFFRON * 0.9 + MADDER * 0.4);
            }
        }
    }

    /// The hood over head and neck, with its border round the face; and the
    /// veil, which hangs from the bridge of the snout before the eyes.
    fn hood(&mut self, kind: &Upright, garb: Garb, weave: &Weave) {
        self.begin(Part::Hood);
        let hang = kind.hang();
        let more = kind.fit.hood;
        let neck = Stuff::of(kind).room(0.216, Site::Neck);
        const MANY: usize = 16;
        let ink = match garb {
            Garb::Pieced => weave.inks[1] * 0.75,
            _ => weave.dye,
        };
        // From behind to the face: which cut of the skull or neck, how far
        // off it, and how far its sides hang down.
        let rows: Vec<Vec<Vec3>> = [
            (15.7, 0.130, 0.30),
            (17.0, 0.105, 0.34),
            (18.6, 0.075, 0.37),
            (20.0, 0.062, 0.40),
            (21.35, 0.048, 0.43),
        ]
        .into_iter()
        .map(|(cut, off, low)| {
            (0..=MANY)
                .map(|n| {
                    let a = n as f32 / MANY as f32 * 2.0 - 1.0;
                    let turn = (a.abs() / 0.62).min(1.0) * 1.60 * a.signum();
                    let (s, c) = turn.sin_cos();
                    let (at, _, out) = Self::on(&SPINE, cut, (s, c));
                    let off = off + neck * smooth(20.0, 17.5, cut);
                    let fall = ((a.abs() - 0.62) / 0.38).max(0.0);
                    let fold = if n % 2 == 0 { 0.012 } else { -0.012 } * fall;
                    at + out * (off + more) + hang - Vec3::Y * low * fall
                        + Vec3::new(
                            -0.05 * fall,
                            0.0,
                            a.signum() * ((0.03 + more) * fall + fold),
                        )
                })
                .collect()
        })
        .collect();
        self.cloth(Cloth::Plain, &rows, |_, n, fall| {
            (ink * if n % 2 == 0 { 1.0 } else { 0.8 }, fall)
        });
        let brow = &rows[4];

        self.begin(Part::Veil);
        // The veil: over the snout, and down on both sides of it and before.
        let made = match garb {
            Garb::Pieced => Cloth::Beaded,
            Garb::Stitched => Cloth::Coins,
            _ => Cloth::Plain,
        };
        const WIDE: usize = 14;
        // How high each row is, and how far out from the bridge.
        let low = if garb == Garb::Tasselled { 1.42 } else { 1.30 };
        let veil: Vec<Vec<Vec3>> = [
            (9.0, 0.30),
            (1.915, 1.0),
            (1.76, 1.10),
            (1.56, 1.14),
            (low, 1.20),
        ]
        .into_iter()
        .enumerate()
        .map(|(k, (high, out))| {
            (0..=WIDE)
                .map(|n| {
                    let a = (n as f32 / WIDE as f32 * 2.0 - 1.0) * TAU * 0.25;
                    let long = 0.325 * a.cos().max(0.0).powf(0.7);
                    let x = 0.935 + long * if k == 0 { 0.92 } else { 1.0 };
                    let z = (0.158 + more) * a.sin() * out;
                    // On the bridge it follows the snout down.
                    let y = match k {
                        0 => 2.026 - 0.36 * (x - 0.935),
                        1 => high - 0.12 * (x - 0.935),
                        _ => high,
                    };
                    let fold = if n % 2 == 0 { 0.006 } else { -0.006 } * k as f32;
                    Vec3::new(x - 0.022 * k as f32 + fold, y, z) + hang
                })
                .collect()
        })
        .collect();
        let trim = garb == Garb::Tasselled;
        self.cloth(made, &veil, |_, n, fall| {
            let deep = if n % 2 == 0 { 1.0 } else { 0.78 };
            let border = if trim { fall } else { PLAIN };
            (weave.dye * deep, border)
        });
        // Its upper edge, on both sides under the eye.
        match garb {
            Garb::Pieced => self.fringe(&veil[4], 0.070, weave.inks[1]),
            Garb::Stitched => {
                for (n, at) in veil[4].iter().enumerate() {
                    let long = if n % 2 == 0 { 0.030 } else { 0.055 };
                    let mid = *at - Vec3::Y * long;
                    let out = Vec3::new(at.x - 0.9, 0.0, at.z * 2.0).normalize_or(Vec3::X);
                    self.wire(*at, mid, SILVER * 0.7);
                    self.coin(mid - Vec3::Y * 0.014, out, 0.017, SILVER);
                }
            }
            _ => {}
        }
        self.begin(Part::Hood);
        // What lies on the brow, along the edge of the hood.
        let top = &brow[MANY / 2 - 4..=MANY / 2 + 4];
        match garb {
            Garb::Tasselled => {
                // A thick ring wound of black and white.
                let places: Vec<(Vec3, f32)> = (0..=18)
                    .map(|n| {
                        let turn = (n as f32 / 9.0 - 1.0) * 1.75;
                        let (s, c) = turn.sin_cos();
                        let (at, _, out) = Self::on(&SPINE, 20.1, (s, c));
                        (at + out * 0.080 + hang, 0.030)
                    })
                    .collect();
                let from = self.corners.len();
                self.limb(&places, 8, Hide::Cloth, (BLACK, BLACK), None);
                let sides = (self.corners.len() - from) / places.len();
                for (k, c) in self.corners[from..].iter_mut().enumerate() {
                    if k / sides % 3 == 1 {
                        c.tint = LINEN * 1.1;
                    }
                    c.on_marks = [PLAIN, c.on_hide[0] * 0.2, c.on_hide[1]];
                }
            }
            _ => {
                for (n, at) in top.iter().enumerate() {
                    let out = Vec3::new(1.0, 0.55, at.z * 2.5).normalize();
                    let half = if n == 4 { 0.027 } else { 0.018 };
                    let at = *at + Vec3::X * 0.012 - Vec3::Y * 0.004;
                    if n == 4 {
                        self.stone(at, out, half, SILVER, GLASS);
                    } else {
                        self.coin(at, out, half, SILVER);
                    }
                }
            }
        }
    }

    /// A place on the skull, by its cut and by how far round from its top,
    /// and off it; and the way out there.
    pub(super) fn on_skull(kind: &Upright, cut: f32, turn: f32, off: f32) -> (Vec3, Vec3) {
        let (s, c) = turn.sin_cos();
        let (at, _, out) = Self::on(&SPINE, cut, (s, c));
        // The skull is not round: flat above, with a ridge on each side.
        let (mid, _, _) = Self::on(&SPINE, cut, (0.0, 0.0));
        let at = mid + (at - mid) * (1.0 + 0.62 * (angular(c) - 1.0));
        (at + out * off + kind.hang(), out)
    }
}

pub(super) fn across(row: &[Vec3]) -> f32 {
    row.windows(2).map(|p| p[0].distance(p[1])).sum()
}
