//! A leaf as numbers that a line of plants inherits.
//!
//! A [`Leaf`] is a short list of numbers within bounds. [`Leaf::child`] hands
//! them on with small changes: sizes slide by a share, shares shift by a
//! step, counts jump by one. [`Leaf::worth`] reckons from the same numbers
//! what the leaf is good for and what it costs; nothing is marked as good
//! for anything. [`Leaf::draw`] draws a spray of such leaves on a twig, as a
//! picture of the make of the leaf texture in `flora.rs`.
//!
//! Built after the way the sea's limbs descend, so that the labs agree: see
//! `docs/life.md`.

use crate::seed::mix;
use std::f32::consts::{PI, TAU};

/// The most a size may change from parent to child, as a share.
pub const SLIDE: f32 = 0.06;
/// The most a share (from 0 to 1) may change from parent to child.
pub const SHIFT: f32 = 0.04;

/// One kind of leaf, and how it sits on its twig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaf {
    // ---- outline
    /// Metres from where it joins the twig to its tip.
    pub long: f32,
    /// How many times as long as it is wide.
    pub narrow: f32,
    /// Where along its length it is widest, from 0 (the base) to 1 (the tip).
    pub widest: f32,
    /// From 0, a round tip, to 1, a drawn-out point.
    pub tip: f32,
    /// From 0, a wedge, to 1, a broad base.
    pub base: f32,
    /// What share of its length is stalk.
    pub stalk: f32,
    // ---- edge
    /// How deep its teeth are, as a share of its half-width.
    pub teeth: f32,
    /// Teeth on each side.
    pub fine: u8,
    /// Lobes on each side.
    pub lobes: u8,
    /// How deep the bays between lobes go, from 0 to 1.
    pub cleft: f32,
    /// How wavy its edge is, from 0 to 1.
    pub wavy: f32,
    // ---- division
    /// Pairs of leaflets. None: a whole leaf.
    pub leaflets: u8,
    /// From 0, leaflets along a rib, to 1, leaflets from one point.
    pub palm: f32,
    // ---- body
    /// From 0, thin as paper, to 1, fat.
    pub thick: f32,
    /// From 0, limp, to 1, stiff.
    pub stiff: f32,
    /// Curled along its length: below 0 downward, above 0 upward.
    pub curl: f32,
    /// Folded along its rib, from 0 (flat) to 1.
    pub fold: f32,
    // ---- surface
    pub gloss: f32,
    pub hair: f32,
    pub wax: f32,
    // ---- veins
    /// From 0, veins that run along the leaf, to 1, veins like a feather.
    pub veins: f32,
    /// How strongly they show.
    pub ribs: f32,
    // ---- arms
    /// A spine at its tip, from 0 to 1.
    pub spine: f32,
    /// Spines along its edge, from 0 to 1.
    pub barbs: f32,
    // ---- on the twig
    /// Leaves on one spray.
    pub many: u8,
    /// Leaves at one joint: 1, by turns left and right; 2, in pairs; more, in rings.
    pub rank: u8,
    /// How far they stand out from the twig, from 0 (along it) to 1 (square to it).
    pub out: f32,
    /// How much they hang, from 0 to 1.
    pub droop: f32,
}

/// What a leaf is good for and what it costs, reckoned from its numbers.
#[derive(Clone, Copy, Debug)]
pub struct Worth {
    /// Square metres of green on one leaf.
    pub area: f32,
    /// How much light it takes for its area, about 1. Thin leaves take
    /// most; fat, waxed and hairy ones less.
    pub takes: f32,
    /// How much water it loses for its area, about 1. Broad thin leaves
    /// lose most; small, narrow, fat, waxed, hairy or folded ones least.
    pub thirst: f32,
    /// How well it stands frost, from 0 to 1.
    pub hardy: f32,
    /// How well it is guarded from being eaten, from 0 to 1.
    pub guard: f32,
    /// What it costs to make, for its area, about 1.
    pub cost: f32,
}

impl Leaf {
    /// The first leaf: a scale on a stalk, a millimetre or two long.
    pub const FIRST: Self = Self {
        long: 0.002,
        narrow: 2.5,
        widest: 0.4,
        tip: 0.4,
        base: 0.6,
        stalk: 0.0,
        teeth: 0.0,
        fine: 0,
        lobes: 0,
        cleft: 0.0,
        wavy: 0.0,
        leaflets: 0,
        palm: 0.0,
        thick: 0.3,
        stiff: 0.4,
        curl: 0.0,
        fold: 0.0,
        gloss: 0.0,
        hair: 0.0,
        wax: 0.0,
        veins: 0.0,
        ribs: 0.2,
        spine: 0.0,
        barbs: 0.0,
        many: 14,
        rank: 1,
        out: 0.5,
        droop: 0.0,
    };

    /// A child's leaf: its parent's, a little changed. `roll` gives numbers
    /// from 0 to 1.
    pub fn child(&self, roll: &mut dyn FnMut() -> f32) -> Self {
        let mut c = *self;
        // Each number moves in about half of all children.
        let mut slide = |v: f32, low: f32, high: f32| {
            if roll() < 0.5 {
                (v * (1.0 - SLIDE + 2.0 * SLIDE * roll())).clamp(low, high)
            } else {
                v
            }
        };
        c.long = slide(c.long, 0.001, 3.0);
        c.narrow = slide(c.narrow, 0.7, 60.0);
        let mut shift = |v: f32, low: f32, high: f32| {
            if roll() < 0.4 {
                (v + (2.0 * roll() - 1.0) * SHIFT).clamp(low, high)
            } else {
                v
            }
        };
        c.widest = shift(c.widest, 0.15, 0.85);
        c.tip = shift(c.tip, 0.0, 1.0);
        c.base = shift(c.base, 0.0, 1.0);
        c.stalk = shift(c.stalk, 0.0, 0.5);
        c.teeth = shift(c.teeth, 0.0, 0.35);
        c.cleft = shift(c.cleft, 0.0, 0.92);
        c.wavy = shift(c.wavy, 0.0, 1.0);
        c.palm = shift(c.palm, 0.0, 1.0);
        c.thick = shift(c.thick, 0.0, 1.0);
        c.stiff = shift(c.stiff, 0.0, 1.0);
        c.curl = shift(c.curl, -1.0, 1.0);
        c.fold = shift(c.fold, 0.0, 1.0);
        c.gloss = shift(c.gloss, 0.0, 1.0);
        c.hair = shift(c.hair, 0.0, 1.0);
        c.wax = shift(c.wax, 0.0, 1.0);
        c.veins = shift(c.veins, 0.0, 1.0);
        c.ribs = shift(c.ribs, 0.0, 1.0);
        c.spine = shift(c.spine, 0.0, 1.0);
        c.barbs = shift(c.barbs, 0.0, 1.0);
        c.out = shift(c.out, 0.05, 1.0);
        c.droop = shift(c.droop, 0.0, 1.0);
        // Counts jump by one, now and then.
        let mut jump = |v: u8, low: u8, high: u8, how_often: f32| {
            let lot = roll();
            if lot < how_often * 0.5 {
                v.saturating_sub(1).max(low)
            } else if lot < how_often {
                (v + 1).min(high)
            } else {
                v
            }
        };
        c.fine = jump(c.fine, 0, 30, 0.10);
        c.lobes = jump(c.lobes, 0, 6, 0.04);
        c.leaflets = jump(c.leaflets, 0, 20, 0.04);
        c.many = jump(c.many, 1, 40, 0.10);
        c.rank = jump(c.rank, 1, 5, 0.02);
        // Teeth need an edge to stand on and lobes a bay to part them; a
        // count without its depth is not seen, and is kept.
        c
    }

    /// How unlike two leaves are, in steps a child could take: about one
    /// for each slide, shift or jump between them.
    pub fn apart(&self, o: &Self) -> f32 {
        let shares = [
            (self.widest, o.widest),
            (self.tip, o.tip),
            (self.base, o.base),
            (self.stalk, o.stalk),
            (self.teeth, o.teeth),
            (self.cleft, o.cleft),
            (self.wavy, o.wavy),
            (self.palm, o.palm),
            (self.thick, o.thick),
            (self.stiff, o.stiff),
            (self.curl, o.curl),
            (self.fold, o.fold),
            (self.gloss, o.gloss),
            (self.hair, o.hair),
            (self.wax, o.wax),
            (self.veins, o.veins),
            (self.ribs, o.ribs),
            (self.spine, o.spine),
            (self.barbs, o.barbs),
            (self.out, o.out),
            (self.droop, o.droop),
        ];
        let counts = [
            (self.fine, o.fine),
            (self.lobes, o.lobes),
            (self.leaflets, o.leaflets),
            (self.many, o.many),
            (self.rank, o.rank),
        ];
        (self.long / o.long).ln().abs() / SLIDE
            + (self.narrow / o.narrow).ln().abs() / SLIDE
            + shares
                .iter()
                .map(|(a, b)| (a - b).abs() / SHIFT)
                .sum::<f32>()
            + counts
                .iter()
                .map(|(a, b)| f32::from(a.abs_diff(*b)))
                .sum::<f32>()
    }

    /// The greatest single change between two leaves, in steps: 1 is the
    /// most a child may differ from its parent in any one number.
    pub fn greatest_step(&self, o: &Self) -> f32 {
        // A slide down by the full share is a little more, in doublings,
        // than a slide up by it: that is the measure.
        let full = -(1.0 - SLIDE).ln();
        let mut most = ((self.long / o.long).ln().abs() / full)
            .max((self.narrow / o.narrow).ln().abs() / full);
        for (a, b) in [
            (self.widest, o.widest),
            (self.tip, o.tip),
            (self.base, o.base),
            (self.stalk, o.stalk),
            (self.teeth, o.teeth),
            (self.cleft, o.cleft),
            (self.wavy, o.wavy),
            (self.palm, o.palm),
            (self.thick, o.thick),
            (self.stiff, o.stiff),
            (self.curl, o.curl),
            (self.fold, o.fold),
            (self.gloss, o.gloss),
            (self.hair, o.hair),
            (self.wax, o.wax),
            (self.veins, o.veins),
            (self.ribs, o.ribs),
            (self.spine, o.spine),
            (self.barbs, o.barbs),
            (self.out, o.out),
            (self.droop, o.droop),
        ] {
            most = most.max((a - b).abs() / SHIFT);
        }
        for (a, b) in [
            (self.fine, o.fine),
            (self.lobes, o.lobes),
            (self.leaflets, o.leaflets),
            (self.many, o.many),
            (self.rank, o.rank),
        ] {
            most = most.max(f32::from(a.abs_diff(b)));
        }
        most
    }

    /// How much of the box around it a leaf fills: less for deep bays,
    /// teeth, a long stalk, and leaflets with gaps between them.
    fn filled(&self) -> f32 {
        let whole = 0.68
            * (1.0 - 0.45 * self.cleft * f32::from(self.lobes.min(1)))
            * (1.0 - 0.5 * self.teeth)
            * (1.0 - self.stalk);
        if self.leaflets == 0 {
            whole
        } else {
            whole * 0.55
        }
    }

    /// What it is good for, by rules of thumb from its numbers.
    pub fn worth(&self) -> Worth {
        let wide = self.long / self.narrow;
        let area = self.long * wide * self.filled();
        // A leaf sheds heat by its edge: the smaller the stretch of blade
        // the air must cross, the cooler it runs and the less it must
        // sweat. Leaflets, lobes and narrowness all shorten that stretch.
        let across = (wide / (1.0 + f32::from(self.leaflets)) * (1.0 - 0.5 * self.cleft)).max(1e-4);
        let broad = (across / 0.04).min(4.0).sqrt();
        let coat = 1.0 - 0.35 * self.wax - 0.25 * self.hair - 0.2 * self.fold;
        Worth {
            area,
            takes: (1.0 - 0.35 * self.thick) * (1.0 - 0.12 * self.wax) * (1.0 - 0.15 * self.hair),
            thirst: (0.35 + 0.65 * broad) * (1.0 - 0.55 * self.thick) * coat,
            hardy: (0.25 + 0.45 * self.thick + 0.3 * self.stiff + 0.2 * (1.0 - broad / 2.0))
                .clamp(0.0, 1.0),
            guard: (0.6 * self.barbs
                + 0.3 * self.spine
                + 0.25 * self.thick * self.stiff
                + 0.15 * self.hair)
                .clamp(0.0, 1.0),
            cost: 1.0
                + 0.9 * self.thick
                + 0.3 * self.stiff
                + 0.25 * self.wax
                + 0.2 * self.hair
                + 0.4 * self.barbs
                + 0.15 * self.spine,
        }
    }

    /// In a few words, what a leaf is like.
    pub fn describe(&self) -> String {
        let size = if self.long >= 0.1 {
            format!("{:.0} cm", self.long * 100.0)
        } else if self.long >= 0.01 {
            format!("{:.1} cm", self.long * 100.0)
        } else {
            format!("{:.0} mm", self.long * 1000.0)
        };
        let mut words: Vec<String> = Vec::new();
        words.push(
            match self.narrow {
                n if n > 14.0 => "needles",
                n if n > 6.0 => "narrow leaves",
                n if n < 1.3 => "round leaves",
                _ => "leaves",
            }
            .into(),
        );
        if self.leaflets > 0 {
            words.push(format!(
                "of {} pairs of leaflets{}",
                self.leaflets,
                if self.palm > 0.6 {
                    " from one point"
                } else {
                    ""
                }
            ));
        }
        if self.lobes > 0 && self.cleft > 0.2 {
            words.push("lobed".into());
        }
        if self.fine > 2 && self.teeth > 0.06 {
            words.push("toothed".into());
        }
        if self.barbs > 0.3 {
            words.push("spined".into());
        }
        for (much, word) in [
            (self.thick, "fat"),
            (self.wax, "waxed"),
            (self.hair, "hairy"),
            (self.gloss, "glossy"),
            (self.droop, "hanging"),
        ] {
            if much > 0.6 {
                words.push(word.into());
            }
        }
        format!("{}, {size}", words.join(", "))
    }

    /// Half the width of a whole leaf at a place along it, as a share of
    /// its greatest half-width. `along` runs from 0 at the base to 1.
    fn half_width(&self, along: f32) -> f32 {
        if !(0.0..=1.0).contains(&along) {
            return 0.0;
        }
        // The stalk.
        if along < self.stalk {
            return 0.05;
        }
        let t = (along - self.stalk) / (1.0 - self.stalk).max(1e-3);
        let peak = self.widest;
        let mut w = if t < peak {
            // A wedge rises straight; a broad base swells at once.
            (t / peak).max(0.0).powf(1.0 - 0.7 * self.base)
        } else {
            // A round tip falls late; a drawn-out one early and long.
            ((1.0 - t) / (1.0 - peak))
                .max(0.0)
                .powf(0.45 + 1.5 * self.tip)
        };
        if self.lobes > 0 {
            let wave = 0.5 + 0.5 * (TAU * t * f32::from(self.lobes) + PI).cos();
            w *= 1.0 - self.cleft * wave.powf(1.5);
        }
        if self.fine > 0 {
            let saw = (t * f32::from(self.fine)).fract();
            w *= 1.0 - self.teeth * saw;
        }
        w * (1.0 + 0.07 * self.wavy * (t * 23.0).sin())
    }

    /// How light a spot of a whole leaf is, from its veins, its fold and
    /// its coat. `across` runs from -1 at one edge to 1 at the other.
    fn shade(&self, along: f32, across: f32) -> f32 {
        let mut light = 0.74 + 0.22 * along;
        // The rib, and veins off it: along the leaf, or like a feather.
        let rib = across.abs() < 0.07;
        let side = (along * 9.0 - across.abs() * 2.2).fract() < 0.13;
        let lined = (across.abs() * 3.5).fract() < 0.16;
        let vein = rib || if self.veins > 0.5 { side } else { lined };
        if vein {
            light *= 1.0 - (0.12 + 0.4 * self.ribs) * if rib { 1.0 } else { 0.6 };
        }
        // Folded along its rib, one half lies in shadow.
        if across < 0.0 {
            light *= 1.0 - 0.3 * self.fold;
        }
        // A fat leaf is round, and dark towards its edge.
        light *= 1.0 - 0.25 * self.thick * across.abs().powi(2);
        // Wax and hair pale it; gloss lays a light band along it.
        light += 0.12 * self.wax + 0.08 * self.hair;
        if (across - 0.35).abs() < 0.12 {
            light += 0.22 * self.gloss;
        }
        light.clamp(0.2, 1.0)
    }

    /// Draws a spray: a twig from the foot of the picture with its leaves,
    /// `side` pixels square, as red, green, blue (how light) and how solid.
    /// The picture's top row is the far end of the twig. `spray` is how
    /// long the spray is in metres, so that a leaf has its true size
    /// against it; `seed` only places the leaves.
    /// How the leaves of one twig are laid, for leaves so long against the
    /// twig's own card: how many are shown, at how many joints, and how far
    /// up the twig runs.
    fn laid(&self, own: f32) -> (usize, usize, f32) {
        // A twig is as long as its card allows, and bears leaves all the
        // way along: what a line inherits is how closely they are set,
        // not how many there are. So a long twig of small leaves is full.
        let long = (1.0 - own * 0.5).clamp(0.3, 0.92);
        let shown = ((long / own * self.set()).round() as usize).clamp(1, 48);
        let joints = shown.div_ceil(usize::from(self.rank.clamp(1, 3))).max(1);
        let top = if shown == 1 { 0.08 } else { long };
        (shown, joints, top)
    }

    /// How closely leaves are set along a twig: how many to a stretch of
    /// twig as long as one leaf.
    pub fn set(&self) -> f32 {
        0.5 + 0.25 * f32::from(self.many)
    }

    /// How many leaves a spray of this size bears, as a number that
    /// slides: by how many twigs it has, how long they are against a leaf,
    /// and how closely the leaves are set. What the lab reckons with.
    pub fn leaves_borne(&self, spray: f32) -> f32 {
        let size = (self.long / spray.max(1e-3)).clamp(0.07, 0.92);
        // The first twig, and the others at about half its length each.
        let twig = (1.0 + 0.45 * (self.twigs_borne(spray) - 1.0)) * 0.8 / size;
        (twig * self.set()).max(1.0)
    }

    /// How many twigs a spray of this size bears, as a number that slides:
    /// one where a leaf is a third as long as the spray or more, and more
    /// the smaller the leaf is against it. This is what the lab reckons
    /// with; the picture draws the nearest whole number of them.
    pub fn twigs_borne(&self, spray: f32) -> f32 {
        let size = (self.long / spray.max(1e-3)).clamp(0.07, 0.92);
        (0.33 / size).powf(1.5).clamp(1.0, 19.0)
    }

    /// The twigs of a spray: the first from the card's foot, the next up
    /// to six along it by turns left and right, and the rest in pairs on
    /// those.
    fn twigs(&self, spray: f32) -> Vec<Sprig> {
        let size = (self.long / spray.max(1e-3)).clamp(0.07, 0.92);
        let mut all = vec![Sprig {
            foot: (0.5, 0.0),
            lean: 0.0,
            scale: 1.0,
        }];
        let more = self.twigs_borne(spray).round() as usize - 1;
        let on = |all: &mut Vec<Sprig>, parent: usize, n: usize, of: usize| {
            let p = all[parent];
            let top = self.laid((size / p.scale).min(0.92)).2;
            let far = 0.32 + 0.55 * (n as f32 + 0.5) / of as f32;
            let turn = if n.is_multiple_of(2) { -1.0 } else { 1.0 };
            let (sn, cs) = p.lean.sin_cos();
            let along = top * far * p.scale;
            all.push(Sprig {
                foot: (p.foot.0 + along * sn, p.foot.1 + along * cs),
                lean: p.lean + turn * (0.95 - 0.35 * far),
                scale: p.scale * 0.55,
            });
        };
        let first = more.min(6);
        for n in 0..first {
            on(&mut all, 0, n, first);
        }
        for n in 0..more - first {
            on(&mut all, 1 + n / 2, n % 2, 2);
        }
        all
    }

    pub fn draw(&self, side: usize, spray: f32, seed: u64) -> Vec<u8> {
        // The spray is drawn whole on a sheet five times as wide and
        // high as its card, with the card in the middle, and fitted into
        // the card afterwards. Nothing is ever cut off at the card's edge:
        // a leaf cut off is a square.
        let big = side * 5;
        let mut shade = vec![0.0f32; big * big];
        let mut dice = seed;
        let mut roll = || {
            dice = mix(dice.wrapping_add(0x9e37_79b9_7f4a_7c15));
            (dice >> 40) as f32 / (1u64 << 24) as f32
        };
        // One whole leaf (or leaflet), from `foot` to `tip`, so wide.
        let blade = |foot: (f32, f32),
                     tip: (f32, f32),
                     wide: f32,
                     light: f32,
                     leaf: &Leaf,
                     shade: &mut [f32]| {
            let (dx, dy) = (tip.0 - foot.0, tip.1 - foot.1);
            let long = (dx * dx + dy * dy).sqrt().max(1e-4);
            // A spine carries the tip on.
            let reach = 1.0 + 0.18 * leaf.spine;
            let (x0, x1) = (
                foot.0.min(tip.0) - wide - 0.02,
                foot.0.max(tip.0) + wide + 0.02,
            );
            let (y0, y1) = (
                foot.1.min(tip.1) - wide - 0.02,
                foot.1.max(tip.1) + wide + 0.02,
            );
            let px = |v: f32| {
                (((v + 2.0) / 5.0 * big as f32) as isize).clamp(0, big as isize - 1) as usize
            };
            for y in px(y0)..=px(y1) {
                for x in px(x0)..=px(x1) {
                    let (qx, qy) = (
                        (x as f32 + 0.5) / big as f32 * 5.0 - 2.0 - foot.0,
                        (y as f32 + 0.5) / big as f32 * 5.0 - 2.0 - foot.1,
                    );
                    let along = (qx * dx + qy * dy) / (long * long);
                    let off = (qx * dy - qy * dx) / long;
                    let half = wide * leaf.half_width(along);
                    let on_spine =
                        along > 1.0 && along < reach && off.abs() < 0.012 * (reach - along) / 0.18;
                    // Barbs: short points beyond the edge at every tooth.
                    let barb = leaf.barbs > 0.2
                        && leaf.fine > 0
                        && (along * f32::from(leaf.fine)).fract() < 0.18
                        && off.abs() < half + wide * 0.22 * leaf.barbs
                        && (0.0..=1.0).contains(&along);
                    if !(off.abs() <= half.max(0.75 / side as f32) && (0.0..=1.0).contains(&along))
                        && !on_spine
                        && !barb
                    {
                        continue;
                    }
                    let across = if half > 1e-4 {
                        (off / half).clamp(-1.0, 1.0)
                    } else {
                        0.0
                    };
                    let lit = if on_spine || (barb && off.abs() > half) {
                        0.95
                    } else {
                        leaf.shade(along, across)
                    };
                    // The picture's top row is the far end of the card.
                    let at = (big - 1 - y) * big + x;
                    shade[at] = shade[at].max(light * lit);
                }
            }
        };
        // How long a leaf is against the spray it sits on.
        let size = (self.long / spray.max(1e-3)).clamp(0.07, 0.92);
        let rank = usize::from(self.rank.clamp(1, 3));
        let twig = Leaf {
            stalk: 0.0,
            lobes: 0,
            fine: 0,
            spine: 0.0,
            barbs: 0.0,
            ribs: 0.0,
            fold: 0.0,
            ..Leaf::FIRST
        };
        // A leaf made of leaflets is drawn as its rib and its leaflets.
        let whole = |foot: (f32, f32), tip: (f32, f32), light: f32, shade: &mut [f32]| {
            let (dx, dy) = (tip.0 - foot.0, tip.1 - foot.1);
            let long = (dx * dx + dy * dy).sqrt();
            let wide = long / self.narrow * 0.5;
            if self.leaflets == 0 {
                blade(foot, tip, wide, light, self, shade);
                return;
            }
            let pairs = usize::from(self.leaflets);
            let one = Leaf {
                stalk: 0.0,
                ..*self
            };
            // Where the leaflets start: after the stalk.
            let from = (foot.0 + dx * self.stalk, foot.1 + dy * self.stalk);
            blade(
                foot,
                if self.palm > 0.6 { from } else { tip },
                0.006,
                light * 0.6,
                &twig,
                shade,
            );
            let (ux, uy) = (dx / long, dy / long);
            for k in 0..pairs {
                for turn in [-1.0f32, 1.0] {
                    let f = (k as f32 + 0.5) / pairs as f32;
                    // Along a rib, or all from one point and spread as a fan.
                    let (at, angle, reach) = if self.palm > 0.6 {
                        (
                            from,
                            turn * (0.25 + 1.2 * f),
                            (1.0 - self.stalk) * long * (1.0 - 0.3 * f),
                        )
                    } else {
                        (
                            (
                                from.0 + dx * (1.0 - self.stalk) * f,
                                from.1 + dy * (1.0 - self.stalk) * f,
                            ),
                            turn * (0.5 + 0.9 * self.out),
                            wide * 2.2 * (1.0 - 0.5 * (2.0 * f - 1.0).abs()),
                        )
                    };
                    let (s, c) = angle.sin_cos();
                    let dir = (ux * c - uy * s, ux * s + uy * c);
                    let to = (at.0 + dir.0 * reach, at.1 + dir.1 * reach);
                    blade(
                        at,
                        to,
                        reach / self.narrow.clamp(2.0, 8.0) * 0.5,
                        light,
                        &one,
                        shade,
                    );
                }
            }
            if self.palm > 0.6 {
                // One in the middle.
                blade(
                    from,
                    tip,
                    (1.0 - self.stalk) * long / self.narrow.clamp(2.0, 8.0) * 0.5,
                    light,
                    &one,
                    shade,
                );
            }
        };
        // A spray is a twig and the twigs it bears. Small leaves need many
        // twigs to fill a spray; a large leaf fills it from one.
        for sprig in self.twigs(spray) {
            let own = (size / sprig.scale).min(0.92);
            let (shown, joints, top) = self.laid(own);
            let (sn, cs) = sprig.lean.sin_cos();
            // From the twig's own card to the sheet.
            let place = |p: (f32, f32)| {
                let (x, y) = ((p.0 - 0.5) * sprig.scale, p.1 * sprig.scale);
                (
                    sprig.foot.0 + x * cs + y * sn,
                    sprig.foot.1 - x * sn + y * cs,
                )
            };
            blade(
                place((0.5, 0.0)),
                place((0.5, top)),
                0.012 * sprig.scale.sqrt(),
                0.5,
                &twig,
                &mut shade,
            );
            for joint in 0..joints {
                let up = if joints == 1 {
                    0.0
                } else {
                    joint as f32 / (joints - 1) as f32
                };
                // The foot of a twig is bare: its leaves begin a fifth of
                // the way up, so that a spray joins its stem by a stalk and
                // not by its whole width.
                let at = (0.5, top * (0.22 + 0.78 * up));
                for n in 0..rank {
                    // By turns left and right; in pairs; in rings, seen from the side.
                    let turn = match (rank, n) {
                        (1, _) => {
                            if joint % 2 == 0 {
                                -1.0
                            } else {
                                1.0
                            }
                        }
                        (_, 0) => -1.0,
                        (_, 1) => 1.0,
                        _ => 0.0,
                    };
                    // Towards the tip of the twig the leaves stand closer to it.
                    let stand =
                        (0.15 + 1.35 * self.out) * (1.0 - 0.35 * up) * turn + (roll() - 0.5) * 0.25;
                    let reach = own * (1.0 - 0.25 * up) * (0.85 + 0.3 * roll());
                    let hang = self.droop * reach * (0.5 + 0.5 * turn.abs());
                    let to = (
                        at.0 + reach * stand.sin(),
                        at.1 + reach * stand.cos() - hang,
                    );
                    whole(place(at), place(to), 0.78 + 0.22 * roll(), &mut shade);
                }
            }
            if shown == 1 || rank == 1 {
                // The last leaf ends the twig.
                whole(place((0.5, top)), place((0.5, top + own)), 0.95, &mut shade);
            }
        }
        // How far the spray reaches, on the sheet: to either side of the
        // twig, upward, and below the twig's foot.
        let at = |x: usize, y: usize| {
            (
                (x as f32 + 0.5) / big as f32 * 5.0 - 2.0,
                ((big - 1 - y) as f32 + 0.5) / big as f32 * 5.0 - 2.0,
            )
        };
        let (mut aside, mut high, mut low) = (0.0f32, 0.0f32, 0.0f32);
        for y in 0..big {
            for x in 0..big {
                if shade[y * big + x] > 0.0 {
                    let (px, py) = at(x, y);
                    aside = aside.max((px - 0.5).abs());
                    high = high.max(py);
                    low = low.min(py);
                }
            }
        }
        // Fitted into the card with a margin, the twig's foot at the middle
        // of its lower edge. Made smaller where it must be, never larger.
        let margin = 2.5 / side as f32;
        let one = 1.5 / big as f32;
        let fit = ((0.5 - margin) / (aside + one).max(1e-3))
            .min((1.0 - 2.0 * margin) / (high - low + one).max(1e-3))
            .min(1.0);
        // Leaves that hang below the foot hang from a twig that goes on:
        // the twig runs down to the card's edge, and only the twig.
        let low = low - margin / fit;
        blade((0.5, low), (0.5, 0.0), 0.012, 0.5, &twig, &mut shade);
        let whole = shade;
        let mut shade = vec![0.0f32; side * side];
        for row in 0..side {
            for col in 0..side {
                // The patch of the sheet this spot of the card shows.
                let sheet = |c: f32, r: f32| {
                    let x = 0.5 + (c / side as f32 - 0.5) / fit;
                    let y = low + (1.0 - r / side as f32) / fit;
                    (
                        ((x + 2.0) / 5.0 * big as f32).floor() as isize,
                        (big as f32 - (y + 2.0) / 5.0 * big as f32).floor() as isize,
                    )
                };
                let (x0, y0) = sheet(col as f32, row as f32);
                let (x1, y1) = sheet(col as f32 + 1.0, row as f32 + 1.0);
                let mut most = 0.0f32;
                for y in y0.min(y1)..=y0.max(y1) {
                    for x in x0.min(x1)..=x0.max(x1) {
                        if x >= 0 && y >= 0 && x < big as isize && y < big as isize {
                            most = most.max(whole[y as usize * big + x as usize]);
                        }
                    }
                }
                shade[row * side + col] = most;
            }
        }
        // The card's edge stays clear, but for the twig's foot.
        for k in 0..side {
            shade[k] = 0.0;
            shade[k * side] = 0.0;
            shade[k * side + side - 1] = 0.0;
            if k.abs_diff(side / 2) > 2 {
                shade[(side - 1) * side + k] = 0.0;
            }
        }
        keep_what_hangs_together(&mut shade, side);
        let mut out = Vec::with_capacity(side * side * 4);
        for v in shade {
            let grey = (v.clamp(0.0, 1.0) * 255.0) as u8;
            out.extend([grey, grey, grey, if v > 0.0 { 255 } else { 0 }]);
        }
        out
    }
}

/// One twig of a spray: where its foot is on the sheet, how far it leans
/// from upright, and how large it is against the first.
#[derive(Clone, Copy, Debug)]
struct Sprig {
    foot: (f32, f32),
    lean: f32,
    scale: f32,
}

/// Nothing in a picture of a spray may float free: every solid spot must
/// reach the foot of the twig through solid spots, touching by a side or a
/// corner. What does not is taken out. `shade` holds rows from the far end
/// down to the foot.
fn keep_what_hangs_together(shade: &mut [f32], side: usize) -> usize {
    let mut reached = vec![false; side * side];
    // The foot of the twig: the middle of the last row, and a little either way.
    let mut open: Vec<usize> = (side / 2 - 2..=side / 2 + 2)
        .map(|x| (side - 1) * side + x)
        .filter(|at| shade[*at] > 0.0)
        .collect();
    for at in &open {
        reached[*at] = true;
    }
    while let Some(at) = open.pop() {
        let (x, y) = ((at % side) as isize, (at / side) as isize);
        for (dx, dy) in [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= side as isize || ny >= side as isize {
                continue;
            }
            let next = ny as usize * side + nx as usize;
            if shade[next] > 0.0 && !reached[next] {
                reached[next] = true;
                open.push(next);
            }
        }
    }
    let mut taken = 0;
    for (spot, held) in shade.iter_mut().zip(reached) {
        if *spot > 0.0 && !held {
            *spot = 0.0;
            taken += 1;
        }
    }
    taken
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dice(seed: u64) -> impl FnMut() -> f32 {
        let mut d = seed;
        move || {
            d = mix(d.wrapping_add(0x9e37_79b9_7f4a_7c15));
            (d >> 40) as f32 / (1u64 << 24) as f32
        }
    }

    #[test]
    fn a_child_is_a_small_step_from_its_parent() {
        let mut roll = dice(5);
        let mut leaf = Leaf::FIRST;
        for _ in 0..5000 {
            let child = leaf.child(&mut roll);
            assert!(
                child.greatest_step(&leaf) <= 1.0001,
                "{child:?} from {leaf:?}"
            );
            leaf = child;
        }
    }

    #[test]
    fn leaves_wander_far_and_every_one_can_be_drawn() {
        let mut most = (0.0f32, 0.0f32, 0u8, 0u8);
        for seed in 0..40 {
            let mut roll = dice(seed);
            let mut leaf = Leaf::FIRST;
            for _ in 0..1500 {
                leaf = leaf.child(&mut roll);
            }
            let picture = leaf.draw(48, leaf.long * 4.0, seed);
            let solid = picture.chunks_exact(4).filter(|p| p[3] > 0).count();
            assert!(solid > 20, "nothing drawn of {leaf:?}");
            let w = leaf.worth();
            assert!(w.area > 0.0 && w.thirst > 0.0 && w.takes > 0.0 && w.cost >= 1.0);
            most = (
                most.0.max(leaf.long),
                most.1.max(leaf.narrow),
                most.2.max(leaf.leaflets),
                most.3.max(leaf.lobes),
            );
        }
        println!(
            "after 1,500 children, over 40 lines: longest {:.3} m, narrowest {:.0} to 1, most leaflets {}, most lobes {}",
            most.0, most.1, most.2, most.3
        );
        assert!(most.0 > 0.01 && most.2 >= 1);
    }

    /// No spot of any picture floats free of its twig, and the drawing
    /// needs little mending to make that so.
    #[test]
    fn no_pixel_floats_free() {
        let (mut solid, mut again) = (0usize, 0usize);
        for seed in 0..60 {
            let mut roll = dice(seed);
            let mut leaf = Leaf::FIRST;
            for step in 0..3000 {
                leaf = leaf.child(&mut roll);
                if step % 500 != 499 {
                    continue;
                }
                for side in [32usize, 64, 96] {
                    for spray in [1.5, 4.0, 12.0] {
                        let picture = leaf.draw(side, leaf.long * spray, seed);
                        let mut shade: Vec<f32> =
                            picture.chunks_exact(4).map(|p| f32::from(p[3])).collect();
                        solid += shade.iter().filter(|s| **s > 0.0).count();
                        // Asked a second time, nothing more may come away.
                        let loose = keep_what_hangs_together(&mut shade, side);
                        assert_eq!(loose, 0, "{loose} spots float free of {leaf:?}");
                        again += 1;
                    }
                }
            }
        }
        println!("{again} pictures, {solid} solid spots, none floating free");
        assert!(solid / again > 40, "pictures nearly empty");
    }

    /// For looking at: a sheet of sprays, a row to a leaf, each drawn on
    /// sprays from as small as itself to many times its length. Written to
    /// the file named by `TC_SHEET`, as a plain picture.
    #[test]
    #[ignore = "writes a picture to look at"]
    fn a_sheet_of_sprays() {
        let Ok(path) = std::env::var("TC_SHEET") else {
            return;
        };
        const SIDE: usize = 96;
        let sprays = [0.6f32, 1.2, 2.5, 5.0, 10.0, 20.0];
        let rows = 8;
        let (w, h) = (SIDE * sprays.len(), SIDE * rows);
        let mut sheet = vec![18u8; w * h * 3];
        for row in 0..rows {
            let mut roll = dice(row as u64 + 3);
            let mut leaf = Leaf::FIRST;
            for _ in 0..600 + 500 * row {
                leaf = leaf.child(&mut roll);
            }
            for (col, by) in sprays.iter().enumerate() {
                let picture = leaf.draw(SIDE, leaf.long * by, row as u64);
                for y in 0..SIDE {
                    for x in 0..SIDE {
                        let p = &picture[(y * SIDE + x) * 4..][..4];
                        let edge = x == 0 || y == 0;
                        let at = ((row * SIDE + y) * w + col * SIDE + x) * 3;
                        let grey = f32::from(p[0]) / 255.0;
                        sheet[at..at + 3].copy_from_slice(&if p[3] > 0 {
                            [
                                (60.0 * grey) as u8,
                                (40.0 + 180.0 * grey) as u8,
                                (40.0 * grey) as u8,
                            ]
                        } else if edge {
                            [50, 50, 50]
                        } else {
                            [18, 18, 18]
                        });
                    }
                }
            }
        }
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        out.extend(sheet);
        std::fs::write(path, out).expect("the sheet is written");
    }

    /// No leaf is cut off at the edge of its card: a leaf cut off is a
    /// square. Whatever the leaf and however large against its spray, the
    /// picture leaves the card's edge clear, but for the twig's foot; and
    /// it does not fill the card.
    #[test]
    fn no_picture_is_cut_off_at_its_card() {
        let (mut seen, mut fullest) = (0usize, 0.0f32);
        for seed in 0..60 {
            let mut roll = dice(seed);
            let mut leaf = Leaf::FIRST;
            for step in 0..3000 {
                leaf = leaf.child(&mut roll);
                if step % 500 != 499 {
                    continue;
                }
                for side in [32usize, 64, 96] {
                    // A spray far smaller than its leaf, as large, and far larger.
                    for spray in [0.1, 0.5, 1.2, 4.0] {
                        let picture = leaf.draw(side, leaf.long * spray, seed);
                        let solid = |x: usize, y: usize| picture[(y * side + x) * 4 + 3] > 0;
                        for k in 0..side {
                            assert!(!solid(k, 0), "the top edge, of {leaf:?}");
                            assert!(!solid(0, k), "the left edge, of {leaf:?}");
                            assert!(!solid(side - 1, k), "the right edge, of {leaf:?}");
                            let foot = k.abs_diff(side / 2) <= side / 8;
                            assert!(
                                foot || !solid(k, side - 1),
                                "the lower edge beside the foot, of {leaf:?}"
                            );
                        }
                        let filled = picture.chunks_exact(4).filter(|p| p[3] > 0).count() as f32
                            / (side * side) as f32;
                        fullest = fullest.max(filled);
                        seen += 1;
                    }
                }
            }
        }
        println!("{seen} pictures, none cut off; the fullest fills {fullest:.2} of its card");
        assert!(fullest < 0.8, "a picture fills its card: {fullest}");
    }

    #[test]
    fn a_fat_waxed_needle_thirsts_less_than_a_broad_thin_leaf() {
        let broad = Leaf {
            long: 0.2,
            narrow: 1.5,
            thick: 0.05,
            ..Leaf::FIRST
        };
        let needle = Leaf {
            long: 0.03,
            narrow: 25.0,
            thick: 0.8,
            wax: 0.8,
            stiff: 0.9,
            ..Leaf::FIRST
        };
        let (b, n) = (broad.worth(), needle.worth());
        assert!(n.thirst < 0.5 * b.thirst);
        assert!(n.hardy > b.hardy);
        assert!(n.takes < b.takes);
        assert!(n.cost > b.cost);
    }
}
