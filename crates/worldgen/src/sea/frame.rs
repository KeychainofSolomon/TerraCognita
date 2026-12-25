//! The frame of a body: a few measures from which any body is grown, so that
//! a line of descent can arrive at shapes nobody drew.
//!
//! `dwellers.rs` holds some thirty builds, each drawn after living kinds. A
//! line could only step from one of them to the next. Here there are no
//! builds. A body is:
//!
//! - **a trunk**, swept along an axis: how long, how wide, where widest, how
//!   blunt its ends, how flat, how many corners across, in how many pieces,
//!   whether it lies or stands, whether its axis coils;
//! - **rings of outgrowths** on it: how many, where along the trunk, on how
//!   many of its pieces, how long and stout, jointed or not, round or flat,
//!   which way they point, feathered or not;
//! - **a symmetry**: none, two sides, or three and more around;
//! - **budding**: the whole repeats itself at its far end, smaller, so many
//!   times and so many deep, as a bush or in one plane.
//!
//! This is how bodies are described where their forms are reckoned and not
//! only listed. A coiled shell is three numbers (how fast the tube widens,
//! how far it stands from its axis, how far it is drawn out along it), and
//! most of the shells those numbers allow have never lived. A frond of the
//! earliest large beings is one branching rule applied to itself. Animals
//! with three sides have lived, and animals whose left and right halves are
//! shifted against each other; none do now. The sources are in
//! `docs/research/body-plans.md`.
//!
//! Every measure slides by small steps (`slide`), counts by one. A new ring
//! begins as a stub. What a body is called (`name`) is read off its
//! measures and is only a word. What a body is worth is reckoned from the
//! same measures (`worth`): how high it reaches, how much surface it has to
//! breathe and to catch with, how thick it is, how hard the waves pull at
//! its foot, how tall it may stand before it buckles under its own weight.
//!
//! The look is the project's: few corners, flat faces, hard joints. Nothing
//! is rounded off.

use super::body::{AFLOAT, BELL, MOUTH, Maker, TRAIL, blend, lip};
use super::dwellers::Dweller;
use super::skins::{Skin, Traits};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// Rings of outgrowths a body can have.
pub const RINGS: usize = 3;

/// One ring of outgrowths: tentacles, arms, legs, fins, blades, spines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    /// How many in each sector of the body; 0 for no ring. A body of two
    /// sides has two sectors, one of five has five, one without symmetry
    /// has one, all round.
    pub count: u8,
    /// Where along the trunk, from 0 at its foot or tail to 1 at its top or
    /// head.
    pub at: f32,
    /// On how many pieces of the trunk it repeats, towards the foot.
    pub over: u8,
    /// Length, as a share of the trunk's.
    pub long: f32,
    /// Half its width at the root, as a share of its own length.
    pub stout: f32,
    /// Joints: 1 is one straight piece.
    pub pieces: u8,
    /// 0 a rod, 1 a blade.
    pub flat: f32,
    /// -1 points to the foot or tail, 0 straight out, 1 to the top or head.
    pub lean: f32,
    /// How much each joint bends on from the last.
    pub curl: f32,
    /// On a body of two sides: -1 under it, 0 at its sides, 1 on its back.
    pub side: f32,
    /// Pairs of side twigs on each joint: plumes and feathers.
    pub feather: u8,
    /// How hard it is, from 0, soft flesh, to 1: horn, lime, glass. What
    /// is hard is laid down from its root outwards and never reshaped, so
    /// it is a cone, straight or curving by the same share all along its
    /// length, as a horn, a claw, a beak and a spine all are. It does not
    /// sway, and it is drawn with the look of stone.
    pub hard: f32,
}

impl Ring {
    pub const NONE: Ring = Ring {
        count: 0,
        at: 1.0,
        over: 1,
        long: 0.05,
        stout: 0.12,
        pieces: 1,
        flat: 0.0,
        lean: 0.6,
        curl: 0.0,
        side: 0.0,
        feather: 0,
        hard: 0.0,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Metres along the axis of the trunk.
    pub long: f32,
    /// Widest across, as a share of the length.
    pub girth: f32,
    /// How blunt the top or head is, and the foot or tail: 0 a point, 1 as
    /// wide as the widest.
    pub fore: f32,
    pub aft: f32,
    /// Where along it the widest lies.
    pub swell: f32,
    /// Height of a cut through it against its width: under 1 pressed flat,
    /// over 1 standing on edge.
    pub flat: f32,
    /// Corners of a cut through it.
    pub sides: u8,
    /// Pieces along it, and how deeply it is waisted between them.
    pub pieces: u8,
    pub pinch: f32,
    /// 0 lies, 1 stands. Below 0 it hangs, mouth down, which only what is
    /// afloat can do: at -1 a cup has become a bell.
    pub stands: f32,
    /// Turns its axis coils through, and how far the coil is drawn out
    /// sideways: 0 a flat spiral, 1 a corkscrew.
    pub coil: f32,
    pub rise: f32,
    /// 1 no symmetry, 2 two sides, 3 and more around.
    pub around: u8,
    pub rings: [Ring; RINGS],
    /// How many of itself it buds at its far end, how many deep, how far
    /// they lean apart, how much smaller each is, and whether they spread
    /// as a bush (0) or in one plane (1).
    pub buds: u8,
    pub orders: u8,
    pub spread: f32,
    pub shrink: f32,
    pub plane: f32,
    /// 0 solid, 1 a cup open at the top.
    pub hollow: f32,
    /// How much of it is hard: shell, plates, lime. From 0 to 1. Hard
    /// things do not sway.
    pub hard: f32,
    /// How keen its eyes are, from 0, none, to 1. Not a measure that
    /// slides here: the body's senses say it. Where eyes sit follows from
    /// the build.
    pub eye: f32,
    /// How wide its mouth is, from 0, none, to 1. Not a measure that
    /// slides here either: the body's way of living says it. Where the
    /// mouth lies follows from the build.
    pub mouth: f32,
    /// Whether it has a tail that drives: 0 or 1. An invention of the
    /// lab's, not a measure that slides.
    pub tail: f32,
}

/// What a line may do with its frame. A line's inventions widen this; what
/// lies outside is clamped away.
#[derive(Clone, Copy, Debug)]
pub struct Allow {
    pub rings: usize,
    /// Its outgrowths may be jointed, flat, feathered.
    pub jointed: bool,
    pub blades: bool,
    pub feathers: bool,
    /// It can lay down hard stuff: its outgrowths may harden.
    pub hard: bool,
    pub around: (u8, u8),
    pub stands: (f32, f32),
    pub pieces: u8,
    pub buds: u8,
    pub coil: f32,
    pub hollow: f32,
    /// The most it may be long, in metres, and slender (length over width).
    pub long: f32,
    pub slender: f32,
}

impl Allow {
    /// A crust on a rock: nothing but to spread and thicken.
    pub const CRUST: Allow = Allow {
        rings: 0,
        jointed: false,
        blades: false,
        feathers: false,
        hard: false,
        around: (1, 1),
        stands: (1.0, 1.0),
        pieces: 1,
        buds: 0,
        coil: 0.0,
        hollow: 0.0,
        long: 0.4,
        slender: 0.8,
    };
}

/// What a body is worth, read off its frame. Lengths in metres.
#[derive(Clone, Copy, Debug)]
pub struct Worth {
    /// How high it reaches above the ground.
    pub high: f32,
    /// As long as it is the longest way.
    pub extent: f32,
    /// Cubic metres of it, and square metres of its surface.
    pub bulk: f32,
    pub surface: f32,
    /// Bulk over surface: how far its inside is from the water. Thick
    /// bodies smother first.
    pub thick: f32,
    /// Square metres held out to catch what drifts, and to catch light.
    pub catches: f32,
    pub lit: f32,
    /// Metres of outgrowth to seize with, added up.
    pub reach: f32,
    /// Half the width of its foot, and how hard the water's pull turns it
    /// over: its side face times its height squared, over its foot cubed.
    pub foot: f32,
    pub lever: f32,
    /// How much of it stands: the height that must not buckle.
    pub stands: f32,
    /// Outgrowths under it, to walk on.
    pub legs: u32,
    /// Metres its hard points stand out from it, the longest; and their
    /// bulk, which is dearer than flesh.
    pub armed: f32,
    pub hard_bulk: f32,
}

/// From 0 to 1 without a corner.
fn ease_in(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Frame {
    /// A crust: a low mound of six corners, wider than high.
    pub const CRUST: Frame = Frame {
        long: 0.03,
        girth: 3.0,
        fore: 0.55,
        aft: 1.0,
        swell: 0.25,
        flat: 1.0,
        sides: 6,
        pieces: 1,
        pinch: 0.0,
        stands: 1.0,
        coil: 0.0,
        rise: 0.0,
        around: 1,
        rings: [Ring::NONE; RINGS],
        buds: 0,
        orders: 1,
        spread: 0.5,
        shrink: 0.7,
        plane: 0.0,
        hollow: 0.0,
        hard: 0.0,
        eye: 0.0,
        mouth: 0.0,
        tail: 0.0,
    };

    /// Half the width of the trunk at a place along it, as a share of the
    /// widest, without the waists. The ends round off as a skin does that
    /// is held taut from within: a blunt end is a dome, a fine one an
    /// egg's tip, and only an end of no width at all comes to a point.
    ///
    /// **No end is flat.** Nothing that grows ends in a cut face: a blunt
    /// end closes as a dome, over a stretch that goes with how wide the end
    /// is. The two exceptions are an end that is a mouth (a hollow body's
    /// top stays open) and a foot that stands on the ground.
    fn profile(&self, t: f32) -> f32 {
        let round = |u: f32| (1.0 - (1.0 - u.clamp(0.0, 1.0)).powi(2)).sqrt();
        let open = if t < self.swell {
            self.aft + (1.0 - self.aft) * round(t / self.swell.max(1e-3))
        } else {
            self.fore + (1.0 - self.fore) * round((1.0 - t) / (1.0 - self.swell).max(1e-3))
        };
        // How long the dome is, as a share of the trunk: nearly the end's
        // own half-width, the lesser way across, so that a blunt end is
        // half a ball and not a lid. A shallower dome on a body as wide as
        // it is long leaves a box.
        let dome = |blunt: f32| (0.45 * self.girth * self.flat.min(1.0) * blunt).clamp(0.03, 0.45);
        let closes = |from_end: f32, blunt: f32| round(from_end / dome(blunt));
        let top = if self.hollow > 0.3 {
            1.0
        } else {
            closes(1.0 - t, self.fore)
        };
        let foot = if self.stands > 0.6 {
            1.0
        } else {
            closes(t, self.aft)
        };
        let shaped = open * top * foot;
        // What stands on a foot wider than it is tall is a cap: widest
        // where it holds on, rounding over to its top, as a limpet, a crust
        // of coral or a drop on a table is. Not a box with a lid. The
        // wider against its height, the more wholly so. A hollow one is
        // the same cap cut off at its rim: a bowl.
        let squat = ((self.girth * self.flat.min(1.0) - 1.0) / 1.5).clamp(0.0, 1.0);
        if self.stands > 0.6 && squat > 0.0 {
            let up = t * if self.hollow > 0.3 { 0.75 } else { 1.0 };
            let cap = (1.0 - up * up).max(0.0).sqrt();
            return shaped + (cap - shaped) * squat;
        }
        shaped
    }

    /// Modules it is made of when it buds: itself, and each bud's buds.
    fn modules(&self) -> (f32, f32, f32) {
        // How many, and their lengths and their bulks added up, in units of
        // the first.
        let (mut n, mut long, mut bulk) = (1.0f32, 1.0f32, 1.0f32);
        if self.buds > 0 {
            let b = f32::from(self.buds);
            for k in 1..=i32::from(self.orders) {
                n += b.powi(k);
                long += self.shrink.powi(k) * self.spread.cos().max(0.2);
                bulk += (b * self.shrink * self.thins().powi(2)).powi(k);
            }
        }
        (n, long, bulk)
    }

    /// Outgrowths on one module, all rings together.
    fn limbs(&self) -> u32 {
        let sectors = u32::from(self.around.max(1));
        self.rings
            .iter()
            .map(|r| u32::from(r.count) * sectors * u32::from(r.over.clamp(1, self.pieces.max(1))))
            .sum()
    }

    /// What the body is worth. See [`Worth`].
    /// The angle each outgrowth of a ring has to itself around the trunk.
    /// What grows around a stem shares its girth: the more there are, the
    /// narrower each must be where it leaves, and none may lie in another.
    fn room(&self, r: &Ring) -> f32 {
        if self.around == 2 {
            // Pairs, fanned left and right.
            if r.count > 1 { 0.4 } else { PI }
        } else {
            // On a coil they share the outer half alone.
            let free = if self.coil > 0.3 { 0.45 * TAU } else { TAU };
            free / (f32::from(r.count.max(1)) * f32::from(self.around.max(1)))
        }
    }

    /// The most half a width an outgrowth may have at a share `t` of its
    /// length, on a trunk that reaches `trunk` that way: as wide as the
    /// arc it has, which grows as it leans away from the trunk.
    fn most_wide(&self, r: &Ring, trunk: f32, l: f32, t: f32) -> f32 {
        let away = (r.lean * 1.3).cos().max(0.0);
        0.48 * self.room(r) * (trunk + t * l * away)
    }

    pub fn worth(&self) -> Worth {
        // Hanging counts as standing for its measures: it is as tall.
        let stands = self.stands.abs();
        let half = 0.5 * self.girth * self.long;
        let (w, h) = (half, half * self.flat);
        let (n, longs, bulks) = self.modules();
        // The trunk as a spindle: about six tenths of the box around it.
        let fill = 0.35 + 0.3 * (self.fore + self.aft) * 0.5;
        let hollow = 1.0 - 0.6 * self.hollow;
        let trunk_bulk = PI * w * h * self.long * fill * hollow;
        let round = PI * (3.0 * (w + h) - ((3.0 * w + h) * (w + 3.0 * h)).sqrt());
        let trunk_surface = round * self.long * (0.6 + 0.4 * fill) * (1.0 + 0.8 * self.hollow)
            + PI * w * h * (self.fore + self.aft);
        let sectors = f32::from(self.around.max(1));
        let (mut limb_bulk, mut limb_surface) = (0.0, 0.0);
        let (mut catches, mut lit, mut reach, mut up, mut legs) = (0.0, 0.0, 0.0, 0.0f32, 0);
        let (mut armed, mut hard_bulk) = (0.0f32, 0.0);
        for r in self.rings.iter().filter(|r| r.count > 0) {
            let many = f32::from(r.count) * sectors * f32::from(r.over.clamp(1, self.pieces));
            let l = r.long * self.long;
            // As stout as its measure says, or as its neighbours leave it.
            let half = (r.stout * l).min(self.most_wide(r, w.max(h), l, 0.4));
            // A blade is as thick as a tenth of its width.
            let thin = 1.0 - 0.9 * r.flat;
            let own = many * PI * half * half * thin * l * 0.45;
            limb_bulk += own;
            hard_bulk += own * r.hard;
            if r.flat < 0.5 {
                armed = armed.max(l * ease_in(r.hard));
            }
            let face = 2.0 * half * l * 0.6;
            limb_surface += many * face * (2.0 + 1.1 * (1.0 - r.flat));
            let twigs = 1.0 + 0.9 * f32::from(r.feather);
            // Rods and plumes comb the water; blades take the light.
            // What is hard catches nothing: it is no arm any more.
            catches += many * face * twigs * (1.0 - 0.6 * r.flat) * (1.0 - r.hard);
            lit += many * face * r.flat;
            reach += many * l;
            if stands > 0.5 {
                up = up.max(l * r.lean.max(0.0) * (0.3 + 0.7 * r.at));
            } else if r.side < -0.3 && r.flat < 0.5 {
                legs += many as u32;
                up = up.max(l * 0.6 * (-r.side));
            }
        }
        let own_high = self.long * stands + 2.0 * h * (1.0 - stands);
        let coiled = 1.0 / (1.0 + 1.5 * self.coil);
        let high =
            (own_high * longs.max(1.0) * (stands + (1.0 - stands) / longs)) * coiled.max(0.35) + up;
        let lying = self.long * (1.0 - stands) * coiled;
        let bulk = trunk_bulk * bulks + limb_bulk * n;
        let surface = trunk_surface * n.min(bulks * 1.6) + limb_surface * n;
        // The top of a low wide thing lies open to the light.
        lit += PI * w * w * (0.3 + 0.7 * (1.0 - self.hollow)) * (1.0 + 0.5 * (n - 1.0).min(6.0));
        let foot = w.min(h) * self.aft.max(0.25) * (0.4 + 0.6 * stands) + w * (1.0 - stands);
        let side = 2.0 * w * high.max(1e-3) * (1.0 + 0.5 * (n - 1.0).min(8.0).sqrt());
        Worth {
            high,
            extent: high.max(lying).max(2.0 * w),
            bulk,
            surface,
            thick: bulk / surface.max(1e-9),
            catches,
            lit,
            reach,
            foot,
            lever: side * high * high / foot.powi(3).max(1e-9),
            stands: own_high * longs * stands,
            legs,
            armed,
            hard_bulk,
        }
    }

    /// Brings every measure back to what a body can be, and to what its
    /// line may do.
    pub fn within(mut self, a: &Allow) -> Self {
        self.long = self.long.clamp(0.005, a.long);
        self.fore = self.fore.clamp(0.0, 1.0);
        self.aft = self.aft.clamp(0.0, 1.0);
        self.swell = self.swell.clamp(0.1, 0.9);
        self.flat = self.flat.clamp(0.2, 2.0);
        self.sides = self.sides.clamp(4, 8);
        self.pieces = self.pieces.clamp(1, a.pieces.max(1));
        self.pinch = self.pinch.clamp(0.0, 0.7);
        self.stands = self.stands.clamp(a.stands.0, a.stands.1);
        // A body's axis is the way it grows. What lies is longer along
        // its axis than across it, and no taller than it is long: wider
        // than that, and it is a wheel lying on its rim, with its two flat
        // ends for sides. Only what stands may be a disc or a dome, and a
        // body may be the wider the nearer it is to standing.
        let upright = ((self.stands.abs() - 0.3) / 0.5).clamp(0.0, 1.0);
        self.girth = self
            .girth
            .clamp(1.0 / a.slender, (1.0 + 2.5 * upright).max(1.0 / a.slender));
        self.flat = self
            .flat
            .clamp(0.2, 2.0)
            .min((1.0 / self.girth).max(0.2) + 2.0 * upright);
        self.coil = self.coil.clamp(0.0, a.coil);
        self.rise = self.rise.clamp(0.0, 1.0);
        self.around = self.around.clamp(a.around.0, a.around.1);
        self.buds = self.buds.min(a.buds);
        self.orders = self.orders.clamp(1, 4);
        self.spread = self.spread.clamp(0.1, 1.4);
        self.shrink = self.shrink.clamp(0.45, 0.95);
        self.plane = self.plane.clamp(0.0, 1.0);
        self.hollow = self.hollow.clamp(0.0, a.hollow);
        self.hard = self.hard.clamp(0.0, 1.0);
        for (k, r) in self.rings.iter_mut().enumerate() {
            if k >= a.rings {
                r.count = 0;
            }
            // No more around it than can find room: forty to a whorl.
            r.count = r.count.min(8).min(40 / self.around.max(1));
            r.at = r.at.clamp(0.0, 1.0);
            r.over = r.over.clamp(1, self.pieces.min(12));
            r.long = r.long.clamp(0.03, 4.0);
            r.stout = r.stout.clamp(0.01, 0.3);
            r.pieces = r.pieces.clamp(1, if a.jointed { 5 } else { 1 });
            r.flat = r.flat.clamp(0.0, if a.blades { 1.0 } else { 0.3 });
            r.lean = r.lean.clamp(-1.0, 1.0);
            r.curl = r.curl.clamp(-1.0, 1.0);
            r.side = r.side.clamp(-1.0, 1.0);
            r.feather = r.feather.min(if a.feathers { 4 } else { 0 });
            r.hard = r.hard.clamp(0.0, if a.hard { 1.0 } else { 0.0 });
        }
        // Two rings do not grow from one place: the roots of one would
        // stand among the roots of the other and show as loose stubs. Each
        // keeps an eighth of the trunk from those before it.
        // Moving one may bring it near another, so this is done until
        // nothing moves; a ring that finds no room stays where it is.
        for _ in 0..8 {
            let was = self.rings;
            for k in 1..RINGS {
                if self.rings[k].count == 0 {
                    continue;
                }
                for j in 0..k {
                    let before = self.rings[j];
                    if before.count > 0 && (self.rings[k].at - before.at).abs() < 0.125 {
                        let to = before.at + 0.126;
                        self.rings[k].at = if to <= 1.0 { to } else { before.at - 0.126 };
                    }
                }
            }
            if was == self.rings {
                break;
            }
        }
        self
    }

    /// A variant: every measure a few parts in a hundred from this one's,
    /// a count one more or less. `by` is the most a measure changes, as a
    /// share. A new ring begins as one stub, of a new kind or of the kind of
    /// a ring the body already has.
    pub fn slide(&self, roll: &mut dyn FnMut() -> f32, by: f32, a: &Allow) -> Frame {
        let mut f = *self;
        fn share(roll: &mut dyn FnMut() -> f32, v: &mut f32, by: f32) {
            *v *= libm::expf((roll() * 2.0 - 1.0) * by);
        }
        fn step(roll: &mut dyn FnMut() -> f32, v: &mut f32, most: f32) {
            *v += (roll() * 2.0 - 1.0) * most;
        }
        // Counts go by one, and not often.
        fn count(roll: &mut dyn FnMut() -> f32, v: &mut u8, chance: f32) {
            let lot = roll();
            if lot < chance {
                *v = v.saturating_sub(1);
            } else if lot > 1.0 - chance {
                *v = v.saturating_add(1);
            }
        }
        // Steps are told for a slide of 6 in a hundred, and go with it.
        let pace = by / 0.06;
        share(roll, &mut f.long, by);
        share(roll, &mut f.girth, 0.7 * by);
        share(roll, &mut f.flat, 0.7 * by);
        step(roll, &mut f.fore, 0.03 * pace);
        step(roll, &mut f.aft, 0.03 * pace);
        step(roll, &mut f.swell, 0.03 * pace);
        step(roll, &mut f.pinch, 0.03 * pace);
        step(roll, &mut f.stands, 0.04 * pace);
        step(roll, &mut f.spread, 0.04 * pace);
        step(roll, &mut f.shrink, 0.02 * pace);
        step(roll, &mut f.plane, 0.05 * pace);
        step(roll, &mut f.hollow, 0.04 * pace);
        if a.coil > 0.0 {
            step(roll, &mut f.coil, 0.05 * pace);
            step(roll, &mut f.rise, 0.04 * pace);
        }
        count(roll, &mut f.sides, 0.02 * pace);
        count(roll, &mut f.pieces, 0.04 * pace);
        count(roll, &mut f.around, 0.015 * pace);
        // It gains no side that its whorls have no room for.
        if f.around > self.around
            && f.rings
                .iter()
                .any(|r| u32::from(r.count) * u32::from(f.around) > 40)
        {
            f.around = self.around;
        }
        count(roll, &mut f.buds, 0.012 * pace);
        count(roll, &mut f.orders, 0.02 * pace);
        for k in 0..RINGS.min(a.rings) {
            if f.rings[k].count == 0 {
                if roll() < 0.03 * pace {
                    // Half of the new rings are of the kind of one that is
                    // there, set a little further down: the same thing made
                    // twice, free to become two things. It too begins as
                    // one stub.
                    let from = f.rings.iter().find(|r| r.count > 0).copied();
                    let copies = roll() < 0.5;
                    let (place, side) = (roll(), roll() * 2.0 - 1.0);
                    f.rings[k] = match from {
                        Some(old) if copies => Ring {
                            count: 1,
                            at: (old.at - 0.15).max(0.0),
                            long: old.long.min(0.06),
                            over: 1,
                            ..old
                        },
                        _ => Ring {
                            count: 1,
                            at: if f.around == 2 { place } else { 1.0 },
                            side: if f.around == 2 { side } else { 0.0 },
                            ..Ring::NONE
                        },
                    };
                }
            } else {
                let r = &mut f.rings[k];
                share(roll, &mut r.long, by);
                share(roll, &mut r.stout, by);
                step(roll, &mut r.at, 0.03 * pace);
                step(roll, &mut r.flat, 0.05 * pace);
                step(roll, &mut r.lean, 0.05 * pace);
                step(roll, &mut r.curl, 0.05 * pace);
                step(roll, &mut r.side, 0.05 * pace);
                step(roll, &mut r.hard, 0.05 * pace);
                count(roll, &mut r.count, 0.04 * pace);
                if u32::from(r.count) * u32::from(f.around.max(1)) > 40 {
                    r.count -= 1;
                }
                count(roll, &mut r.over, 0.04 * pace);
                count(roll, &mut r.pieces, 0.02 * pace);
                count(roll, &mut r.feather, 0.02 * pace);
                r.over = r.over.max(1);
                r.pieces = r.pieces.max(1);
            }
        }
        f.within(a)
    }

    /// How far two frames are apart, in steps of sliding, about.
    pub fn apart(&self, o: &Frame, by: f32) -> f32 {
        let share = |a: f32, b: f32| (a.max(1e-4) / b.max(1e-4)).ln().abs() / by;
        let count = |a: u8, b: u8| 6.0 * f32::from(a.abs_diff(b));
        let mut far = share(self.long, o.long)
            + share(self.girth, o.girth)
            + share(self.flat, o.flat)
            + (self.stands - o.stands).abs() / 0.04
            + (self.coil - o.coil).abs() / 0.05
            + (self.hollow - o.hollow).abs() / 0.04
            + (self.fore - o.fore).abs() / 0.03
            + count(self.pieces, o.pieces)
            + count(self.around, o.around)
            + count(self.buds, o.buds)
            + count(self.sides, o.sides) * 0.3;
        for (r, s) in self.rings.iter().zip(&o.rings) {
            far += count(r.count, s.count);
            if r.count > 0 && s.count > 0 {
                far += share(r.long, s.long)
                    + (r.flat - s.flat).abs() / 0.05
                    + (r.lean - s.lean).abs() / 0.05
                    + (r.side - s.side).abs() / 0.05
                    + (r.hard - s.hard).abs() / 0.05
                    + count(r.over, s.over)
                    + count(r.pieces, s.pieces);
            }
        }
        far
    }

    /// What it is, in a few words, read off its measures. Only a name:
    /// nothing follows from it.
    pub fn name(&self) -> String {
        let limbs = self.limbs();
        let slender = 1.0 / self.girth;
        let number = |n: u32| match n {
            1 => "one".to_string(),
            2 => "two".into(),
            3 => "three".into(),
            4 => "four".into(),
            5 => "five".into(),
            6 => "six".into(),
            7 => "seven".into(),
            8 => "eight".into(),
            n => n.to_string(),
        };
        let trunk = if self.coil > 0.6 {
            if self.rise > 0.5 {
                "a corkscrew"
            } else {
                "a coil"
            }
        } else if self.stands < -0.5 && self.hollow > 0.3 {
            "a bell"
        } else if self.stands.abs() > 0.5 {
            match (slender, self.hollow > 0.45) {
                (s, _) if s < 0.5 => "a crust",
                (s, true) if s < 2.5 => "a cup",
                (_, true) => "a pipe",
                (s, _) if s < 1.6 => "a mound",
                (s, _) if s < 5.0 => "a column",
                _ => "a stalk",
            }
        } else {
            match (slender, self.flat) {
                (s, f) if s < 1.6 && f < 0.5 => "a disc",
                (s, _) if s < 1.6 => "a lump",
                (s, f) if s < 6.0 && f < 0.5 => "a slab",
                (s, _) if s < 6.0 => "a slug",
                (_, f) if f < 0.5 => "a ribbon",
                _ => "a worm",
            }
        };
        let mut said = trunk.to_string();
        if self.pieces > 2 {
            said += &format!(" of {} pieces", self.pieces);
        }
        if self.around >= 3 && limbs > 0 {
            said += &format!(", {}-sided", number(u32::from(self.around)));
        }
        for r in self.rings.iter().filter(|r| r.count > 0) {
            let many = u32::from(r.count) * u32::from(self.around.max(1)) * u32::from(r.over);
            let what = match (r.flat > 0.5, r.pieces > 1, r.feather > 0) {
                _ if r.hard > 0.5 && r.flat > 0.5 => "plates",
                _ if r.hard > 0.5 && r.pieces > 1 => "claws",
                _ if r.hard > 0.5 && r.stout > 0.12 => "horns",
                _ if r.hard > 0.5 => "spines",
                (true, _, _) if self.stands > 0.5 => "blades",
                (true, _, _) => "fins",
                (_, _, true) => "plumes",
                (_, true, _) if self.stands.abs() < 0.5 && r.side < -0.3 => "legs",
                (_, true, _) => "arms",
                _ if r.stout < 0.04 && r.long < 0.5 => "spines",
                _ if self.stands.abs() < 0.5 && r.side < -0.3 => "feet",
                _ => "tentacles",
            };
            let what = if many == 1 {
                what.trim_end_matches('s')
            } else {
                what
            };
            said += &format!(", {} {what}", number(many));
        }
        if self.buds > 0 {
            said += if self.plane > 0.6 {
                ", branching as a fan"
            } else {
                ", branching"
            };
        }
        said
    }
}

/// A place along a swept part: its middle, the way it runs there, its two
/// cross directions and its half width and half height.
#[derive(Clone, Copy)]
struct Row {
    t: f32,
    at: Vec3,
    along: Vec3,
    right: Vec3,
    up: Vec3,
    w: f32,
    h: f32,
}

/// One part of a body: a closed solid swept through its rows, every face
/// looking outwards. Trunks and outgrowths are both this; a blade is one
/// pressed flat, not a sheet, so that nothing of a body has a back to hide.
struct Solid {
    rows: Vec<Row>,
    sides: usize,
    /// Open at the top, with a wall that turns inwards: a cup.
    open: bool,
    limb: bool,
    /// Of horn, lime or glass.
    hard: bool,
    /// An eye, or the dark of a gullet: dark, and smooth.
    eye: bool,
    /// A lip or a jaw: where it goes, in metres, when the mouth opens.
    moves: Option<Vec3>,
}

/// The two directions across a part that runs `along`, the first as near
/// to `hint` as it can be. Always the same hand, so that all faces turn
/// the same way.
fn across(along: Vec3, hint: Vec3) -> (Vec3, Vec3) {
    let right = (hint - along * hint.dot(along)).normalize_or(along.any_orthonormal_vector());
    (right, along.cross(right))
}

/// The angle by which each leaf on a stem stands on from the last, where
/// none shades the one below it more than it must: 137.5 degrees.
const GOLDEN: f32 = 2.399_963;

/// How much of a body is drawn: less from afar, and less of what has too
/// many parts for its budget of triangles.
#[derive(Clone, Copy)]
struct Detail {
    sides: usize,
    limb_sides: usize,
    thin_rows: bool,
    feathers: bool,
    /// Every how manieth outgrowth is drawn.
    every: usize,
    orders: u8,
    limbs_on_all: bool,
    /// Eyes and mouths are small: from afar they are not drawn.
    eyes: bool,
}

struct Builder<'a> {
    f: &'a Frame,
    d: Detail,
    out: Vec<Solid>,
    drawn: usize,
}

impl Frame {
    /// Corners of a cut through the trunk as it is drawn: a body with a
    /// symmetry shows it. Five sides around give five corners, three give
    /// six, and a body of two sides has an even number.
    fn corners(&self) -> usize {
        // A cut of three or four corners is a crystal's: a living trunk is
        // round, and is drawn with at least five.
        match self.around {
            0 | 1 => usize::from(self.sides).max(6),
            2 => usize::from(self.sides / 2 * 2).max(6),
            3 | 4 => 2 * usize::from(self.around),
            n => usize::from(n).min(10),
        }
    }

    /// How much thinner a bud is than what it buds from. Where a stem
    /// parts, the cuts through its branches add up to about the cut
    /// through the stem; a single bud that carries on is a little thinner.
    ///
    /// And buds that leave one place must clear one another: each can be no
    /// wider than the gap that opens between them by the time they end,
    /// which is small where they spread little. So buds that stay close
    /// are slender, and do not lie in one another as blocks.
    fn thins(&self) -> f32 {
        if self.buds <= 1 {
            return 0.9;
        }
        let n = f32::from(self.buds);
        let gap = 1.8 * self.spread.sin().abs() * (PI / n).sin() / self.girth.max(1e-3);
        n.powf(-1.0 / 2.4).min(gap.max(0.12))
    }
}

impl Builder<'_> {
    /// The rows of one trunk, from `base` along `axis`: `long` and `wide`
    /// times the frame's own.
    fn trunk(&self, base: Vec3, axis: Vec3, hint: Vec3, long: f32, wide: f32) -> Vec<Row> {
        let f = self.f;
        let length = f.long * long;
        let half = 0.5 * f.girth * f.long * wide;
        let pieces = usize::from(f.pieces.max(1));
        // A waist is no deeper than a quarter of its piece's length:
        // deeper, a body of many short pieces is a saw, and not a body in
        // rings.
        let pinch = f
            .pinch
            .min(0.25 * (length / pieces as f32) / half.max(1e-6));
        // Where the rows lie, and how waisted each is: close together at
        // the ends, where it rounds off; at the waist and the belly of
        // every piece.
        let mut at: Vec<(f32, f32)> = Vec::new();
        if pieces == 1 {
            let mut ts = if self.d.thin_rows {
                vec![0.0, 0.1, 0.45, 0.85, 1.0]
            } else {
                vec![0.0, 0.04, 0.14, 0.32, 0.5, 0.68, 0.86, 0.96, 1.0]
            };
            ts.push(f.swell);
            ts.sort_by(f32::total_cmp);
            ts.dedup_by(|a, b| (*a - *b).abs() < 0.03);
            at.extend(ts.into_iter().map(|t| (t, 1.0)));
        } else {
            at.push((0.0, 1.0));
            at.push((0.3 / pieces as f32, 1.0));
            for k in 0..pieces {
                let (a, b) = (k as f32 / pieces as f32, (k + 1) as f32 / pieces as f32);
                if k > 0 {
                    at.push((a, 1.0 - pinch));
                }
                // Between a waist and a belly the outline swells as a
                // skin does, not as a wedge: no ledges, no zigzag.
                let blend = !self.d.thin_rows && pieces <= 8 && pinch > 0.05;
                if blend && k > 0 {
                    at.push((a + (b - a) * 0.22, 1.0 - 0.35 * pinch));
                }
                if !self.d.thin_rows || pieces < 6 {
                    at.push((a + (b - a) * 0.5, 1.0));
                }
                if blend && k + 1 < pieces {
                    at.push((a + (b - a) * 0.78, 1.0 - 0.35 * pinch));
                }
            }
            at.push((1.0 - 0.3 / pieces as f32, 1.0));
            at.push((1.0, 1.0));
        }
        if f.coil > 0.05 {
            // A coil needs a row for every eighth of a turn.
            let need = (f.coil * if self.d.thin_rows { 5.0 } else { 9.0 }) as usize + 4;
            if at.len() < need {
                at = (0..=need).map(|k| (k as f32 / need as f32, 1.0)).collect();
            }
        }
        // The axis: straight, or turning the faster the thinner the trunk
        // is there, so that a coil opens as it widens, as a shell's does.
        let widths: Vec<f32> = at.iter().map(|(t, _)| f.profile(*t).max(0.15)).collect();
        let all: f32 = (1..at.len())
            .map(|k| (at[k].0 - at[k - 1].0) / (0.5 * (widths[k] + widths[k - 1])))
            .sum::<f32>()
            .max(1e-6);
        let (right, _) = across(axis, hint);
        let mut rows = Vec::with_capacity(at.len());
        let (mut place, mut along, mut turned) = (base, axis, 0.0f32);
        for (k, (t, waist)) in at.iter().enumerate() {
            if k > 0 {
                let step = t - at[k - 1].0;
                if f.coil > 0.05 {
                    let by = f.coil * TAU * (step / (0.5 * (widths[k] + widths[k - 1]))) / all;
                    turned += by;
                    along = Quat::from_axis_angle(right, turned) * axis;
                    place += right * (f.rise * half * widths[k] * by * 0.5);
                }
                place += along * (step * length);
            }
            let w = half * f.profile(*t) * waist;
            rows.push(Row {
                t: *t,
                at: place,
                along,
                right,
                up: along.cross(right),
                w,
                h: w * f.flat,
            });
        }
        self.shell(&mut rows, axis, right, half);
        rows
    }

    /// A trunk coiled half a turn or more is wound as a shell is: the
    /// tube widens by the same share with every turn, and stands just so
    /// far from its axis that each turn lies against the one before. That
    /// is the one way a coil can grow at its mouth alone and keep its
    /// shape. How fast it widens is how pointed its hind end is; `rise`
    /// draws the old turns out to one side, from a flat spiral to a
    /// spire. Below half a turn the trunk is only bent; between half a
    /// turn and a whole one it passes from the one to the other.
    fn shell(&self, rows: &mut [Row], axis: Vec3, right: Vec3, half: f32) {
        let f = self.f;
        let share = ((f.coil - 0.5) / 0.5).clamp(0.0, 1.0);
        if share <= 0.0 || rows.len() < 3 {
            return;
        }
        let widens = 1.3 + 2.2 * (1.0 - f.aft.clamp(0.0, 1.0));
        let rate = widens.ln() / TAU;
        // How far the middle of the tube stands from the axis, in the
        // tube's own half-heights, for the turns to touch.
        let stands = (widens + 1.0) / (widens - 1.0);
        // It turns so that a row's `up` looks away from the axis: a shell
        // bears what it bears on its outside.
        let (end, up) = (f.coil * TAU, right.cross(axis));
        let tall = half * f.flat;
        let mouth = stands * tall;
        // Its tip stays where the trunk began, so that what buds from
        // another trunk still begins within it.
        let spiral = |t: f32| {
            let size = (rate * (t * end - end)).exp();
            // It sets out the way the trunk does, and turns the way a
            // bent trunk does, so that the one passes into the other.
            let (sin, cos) = (t * end - 0.25 * TAU).sin_cos();
            let (out, round) = (axis * cos + up * sin, axis * -sin + up * cos);
            let at = out * (mouth * size) + right * (1.2 * f.rise * mouth * (1.0 - size));
            (at, out, round, size)
        };
        let centre = rows[0].at - spiral(rows[0].t).0;
        for row in rows.iter_mut() {
            let (at, out, round, size) = spiral(row.t);
            let at = centre + at;
            let along = (round + out * rate - right * (1.2 * f.rise * rate)).normalize_or(round);
            // The mouth is closed over as any end is; the tip needs
            // nothing, it comes to a point by itself.
            let closed = (1.0 - ((row.t - 0.94) / 0.06).clamp(0.0, 1.0).powi(2)).sqrt();
            let w = half * size * closed.max(0.02);
            row.at = row.at.lerp(at, share);
            row.along = row.along.lerp(along, share).normalize_or(along);
            row.up = row.along.cross(right).normalize_or(out);
            row.w += (w - row.w) * share;
            row.h += (w * f.flat - row.h) * share;
        }
    }

    /// The trunk at a place along it.
    fn row_at(rows: &[Row], t: f32) -> Row {
        let t = t.clamp(0.0, 1.0);
        let k = rows
            .iter()
            .rposition(|r| r.t <= t)
            .unwrap_or(0)
            .min(rows.len() - 2);
        let (a, b) = (rows[k], rows[k + 1]);
        let part = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        Row {
            t,
            at: a.at.lerp(b.at, part),
            along: a.along.lerp(b.along, part).normalize_or(a.along),
            right: a.right,
            up: a.up.lerp(b.up, part).normalize_or(a.up),
            w: a.w + (b.w - a.w) * part,
            h: a.h + (b.h - a.h) * part,
        }
    }

    /// One outgrowth, rooted inside the trunk so that it cannot come loose
    /// from it: under the skin, and not at the middle, where the roots of
    /// a ring would cross one another and show through a hollow.
    fn limb(&mut self, r: &Ring, row: &Row, out: Vec3, long: f32, widens: f32) {
        let l = r.long * long;
        // No wider at its root than the trunk there, nor than the piece of
        // trunk it grows from: else it stands across its neighbours.
        let piece = long / f32::from(self.f.pieces.max(1));
        let half = (r.stout * l)
            .min(0.7 * row.w.max(row.h))
            .min(0.5 * piece)
            .max(0.004 * long);
        let blade = r.flat > 0.5;
        // It may not point into its own trunk. Where the trunk widens
        // towards the way it leans, it can lean only as far as clears that
        // slope: arms that droop from a narrow top stand off the shoulder
        // below them, and do not run through it.
        let lean = {
            let lean = r.lean * 1.3;
            let into = widens * lean.signum();
            if into > 0.0 {
                lean.signum() * lean.abs().min((0.8 / into).atan())
            } else {
                lean
            }
        };
        let mut way = (out * lean.cos() + row.along * lean.sin()).normalize_or(out);
        let hinge = out.cross(row.along).normalize_or(row.right);
        // What is jointed bends at its joints; what is soft bends all
        // along, drawn as three stretches.
        let joints = usize::from(r.pieces.max(1));
        let hard = r.hard > 0.5;
        // A hard rod in pieces: a tube that bends only between them, as a
        // crab's leg does. It is narrow at each joint.
        let knuckled = hard && !blade && joints > 1;
        // What is soft all through bends anywhere along it, as an arm of
        // an octopus does: where it curls, it is drawn in more stretches.
        let supple = !hard && !blade && joints == 1 && r.curl.abs() > 0.25;
        let steps = if joints > 1 {
            joints
        } else if supple && self.d.limb_sides > 3 {
            5
        } else {
            3
        };
        let bend = r.curl * 0.7 * joints as f32 / steps as f32;
        // A blade lies with its face to the light and its width around the
        // trunk; it is widest two fifths along. A rod thins to its tip.
        let hint = if blade { hinge } else { row.along };
        let thick = |t: f32| {
            if hard && !blade {
                // A cone: laid down from the root, each layer wider.
                half * (1.0 - t)
            } else if blade {
                half * (0.3 + 1.5 * (1.0 - ((t - 0.4) / 0.6).abs().powf(1.5)).max(0.0))
            } else {
                half * (1.0 - 0.85 * t).powf(0.8)
            }
        };
        let f = *self.f;
        // In a hollow body the wall is all there is to root in: the root
        // lies in the wall, and not in the hollow, where it would be seen.
        let (root, leaves) = if f.hollow > 0.3 {
            (0.86, 0.95)
        } else {
            (0.4, 0.75)
        };
        // How far the trunk truly reaches that way: its section is round,
        // not a box.
        let within = 1.0
            / ((out.dot(row.right) / row.w.max(1e-5)).powi(2)
                + (out.dot(row.up) / row.h.max(1e-5)).powi(2))
            .sqrt()
            .max(1e-5);
        let mut rows = Vec::with_capacity(steps + 2);
        let mut push = |t: f32, at: Vec3, way: Vec3, w: f32| {
            let (right, up) = across(way, hint);
            rows.push(Row {
                t,
                at,
                along: way,
                right,
                up,
                w,
                h: if blade { 0.14 * w } else { w },
            });
        };
        push(
            0.0,
            // Sunk a little towards the foot, so that it does not stand out
            // of a trunk that narrows above it.
            row.at + out * within * root - row.along * 0.5 * half,
            out,
            (0.6 * half).min(f.most_wide(r, 0.75 * within, l, 0.0)),
        );
        // It leaves the trunk at the trunk's skin, a little inside it: a
        // trunk has corners, and between them its skin lies further in.
        let mut at = row.at + out * within * leaves;
        // No outgrowth is wider than the room it has among its neighbours.
        let room = |t: f32, wide: f32| {
            wide.min(f.most_wide(r, 0.75 * within, l, t))
                .max(0.002 * long)
        };
        // Where it leaves the trunk it flares: a join fills in.
        push(0.02, at, way, room(0.0, 1.35 * thick(0.0)));
        let near = 0.4 / steps as f32;
        push(near, at + way * (near * l), way, room(near, thick(near)));
        for k in 1..=steps {
            if knuckled {
                let t = (k as f32 - 0.5) / steps as f32;
                push(
                    t,
                    at + way * (0.5 * l / steps as f32),
                    way,
                    room(t, thick(t)),
                );
            }
            at += way * (l / steps as f32);
            let t = k as f32 / steps as f32;
            let joint = if knuckled { 0.55 } else { 1.0 };
            push(
                t,
                at,
                way,
                if k == steps {
                    0.0
                } else {
                    room(t, thick(t)) * joint
                },
            );
            if self.d.feathers && r.feather > 0 && k < steps {
                let side = way.cross(out).normalize_or(hinge);
                for q in 0..usize::from(r.feather) {
                    let from = at - way * (l / steps as f32) * (q as f32 / f32::from(r.feather));
                    for sign in [-1.0f32, 1.0] {
                        let twig = (side * sign * 0.85 + way * 0.5).normalize();
                        let (right, up) = across(twig, way);
                        let small = |t: f32, at: Vec3, w: f32| Row {
                            t,
                            at,
                            along: twig,
                            right,
                            up,
                            w,
                            h: w,
                        };
                        self.out.push(Solid {
                            rows: vec![
                                small(0.0, from, 0.4 * room(t, thick(t))),
                                small(1.0, from + twig * (0.22 * l), 0.0),
                            ],
                            sides: 3,
                            open: false,
                            limb: true,
                            hard: false,
                            eye: false,
                            moves: None,
                        });
                    }
                }
            }
            // What has left the trunk does not grow back into it: where a
            // curl would carry the next stretch under the skin again, it
            // runs on straight instead.
            let bent = Quat::from_axis_angle(hinge, bend) * way;
            let off = |p: Vec3| {
                let from = p - row.at;
                (from - row.along * from.dot(row.along)).length()
            };
            let next = at + bent * (l / steps as f32);
            let beside = (next - row.at).dot(row.along).abs() < 1.5 * within + half;
            if !(beside && off(next) < (1.15 * within + half).min(off(at))) {
                way = bent;
            }
        }
        self.out.push(Solid {
            rows,
            // What is hard has few faces and sharp edges between them.
            sides: if blade {
                4
            } else if hard {
                3
            } else {
                self.d.limb_sides
            },
            open: false,
            limb: true,
            hard,
            eye: false,
            moves: None,
        });
    }

    /// Its eyes, where the build puts them: an eye sits on what meets the
    /// world. A body with two sides has a front, and a pair near it, up on
    /// its back. A round body has no front, and a ring of them near its
    /// top or around its rim. See `docs/research/eyes-and-mouths.md`.
    fn eyes(&mut self, rows: &[Row]) {
        let f = *self.f;
        let two = f.around == 2;
        let n = if two {
            2
        } else {
            usize::from(f.around.max(1)).clamp(4, 8)
        };
        let t = if f.hollow > 0.3 {
            0.97
        } else if two {
            0.86
        } else {
            0.8
        };
        let row = Self::row_at(rows, t);
        let back = if row.up.y >= 0.0 { row.up } else { -row.up };
        for k in 0..n {
            let out = if two {
                (row.right * if k == 0 { 0.8 } else { -0.8 } + back * 0.6).normalize_or(back)
            } else {
                let a = TAU * (k as f32 + 0.25) / n as f32;
                row.right * a.cos() + row.up * a.sin()
            };
            let within = 1.0
                / ((out.dot(row.right) / row.w.max(1e-5)).powi(2)
                    + (out.dot(row.up) / row.h.max(1e-5)).powi(2))
                .sqrt()
                .max(1e-5);
            // The keener, the larger: a keen eye is a wide one.
            let size = (row.w.max(row.h) * (0.08 + 0.14 * f.eye)).min(0.3 * within);
            let at = row.at + out * within * 0.9;
            let (right, up) = across(out, row.along);
            let ring = |t: f32, by: f32, w: f32| Row {
                t,
                at: at + out * (size * by),
                along: out,
                right,
                up,
                w,
                h: w,
            };
            self.out.push(Solid {
                rows: vec![ring(0.0, -0.4, size), ring(1.0, 0.7, 0.5 * size)],
                sides: 4,
                open: false,
                limb: true,
                hard: false,
                eye: true,
                moves: None,
            });
        }
    }

    /// Its tail: the hind end drawn out into a narrow stalk and then
    /// flattened into a blade that stands upright, as a fish's does, since
    /// the wave that drives it runs from side to side. It grows from within
    /// the hind end, so that it is one with the trunk.
    fn tail(&mut self, rows: &[Row]) {
        let f = *self.f;
        let (hind, tip) = (rows[0], rows[rows.len() - 1]);
        let root = Self::row_at(rows, 0.12);
        let mid = Self::row_at(rows, 0.5);
        let long = (tip.at - hind.at).length();
        // It runs on the way the hind quarter of the trunk runs, not the way
        // its very end happens to point: so that it is the body carried
        // on, and does not hang from it at an angle. And it stands upright
        // as the hind end does.
        let before = Self::row_at(rows, 0.3);
        let back = (hind.at - before.at).normalize_or(-hind.along);
        let up = if root.up.y >= 0.0 { root.up } else { -root.up };
        let up = (up - back * up.dot(back)).normalize_or(up);
        let side = up.cross(back).normalize_or(mid.right);
        let reach = |r: &Row, out: Vec3| {
            1.0 / ((out.dot(r.right) / r.w.max(1e-5)).powi(2)
                + (out.dot(r.up) / r.h.max(1e-5)).powi(2))
            .sqrt()
            .max(1e-5)
        };
        let (tall, wide) = (reach(&mid, up), reach(&mid, side));
        let fin = 0.28 * long;
        let row = |t: f32, at: Vec3, high: f32, thick: f32| Row {
            t,
            at,
            along: back,
            right: up,
            up: side,
            w: high,
            h: thick,
        };
        let solid = |rows: Vec<Row>| Solid {
            rows,
            sides: 4,
            open: false,
            limb: true,
            hard: false,
            eye: false,
            moves: None,
        };
        // From within the hind end, narrowing to a stalk, as the trunk
        // itself would if it ran on.
        let stalk = hind.at + back * (0.3 * fin);
        let mut rows = vec![
            row(
                0.0,
                root.at,
                0.85 * reach(&root, up),
                0.85 * reach(&root, side),
            ),
            row(
                0.15,
                hind.at,
                0.5 * reach(&root, up),
                0.5 * reach(&root, side),
            ),
            row(0.3, stalk, 0.28 * tall, 0.16 * wide),
        ];
        // What the blade is like goes with the body that drives it. A very
        // long body tapers away to a point, as an eel's does: it is all
        // tail. A body drawn fine behind has a narrow stalk and a tall
        // forked blade, as fast swimmers have. A blunt-ended one has a
        // broad round paddle. (Stand-ins: these follow the trunk's own
        // measures. A tail has no measures of its own yet.)
        let fork = ((0.75 - f.aft) / 0.35).clamp(0.0, 1.0);
        if f.girth < 0.3 {
            rows.push(row(
                0.7,
                hind.at + back * (0.9 * fin),
                0.4 * tall,
                0.05 * wide,
            ));
            rows.push(row(1.0, hind.at + back * (1.6 * fin), 0.0, 0.0));
            self.out.push(solid(rows));
        } else if fork > 0.4 {
            self.out.push(solid(rows));
            for way in [1.0f32, -1.0] {
                let out = up * way;
                self.out.push(solid(vec![
                    row(0.0, stalk - back * (0.1 * fin), 0.24 * tall, 0.14 * wide),
                    row(
                        0.5,
                        stalk + back * (0.4 * fin) + out * (0.45 * tall * fork),
                        0.36 * tall,
                        0.06 * wide,
                    ),
                    row(
                        1.0,
                        stalk + back * (0.95 * fin) + out * ((0.5 + 0.7 * fork) * tall),
                        0.0,
                        0.0,
                    ),
                ]));
            }
        } else {
            rows.push(row(
                0.7,
                hind.at + back * (0.7 * fin),
                0.85 * tall,
                0.06 * wide,
            ));
            rows.push(row(
                0.9,
                hind.at + back * (0.95 * fin),
                0.75 * tall,
                0.04 * wide,
            ));
            rows.push(row(
                1.0,
                hind.at + back * (1.1 * fin),
                0.3 * tall,
                0.03 * wide,
            ));
            self.out.push(solid(rows));
        }
    }

    /// Its mouth, where the build puts it: a mouth lies where food is met.
    /// What has two sides and lies has a fore end that goes first, and jaws
    /// there, an upper and a lower. What stands has its mouth on top, on a
    /// low cone, with lips around it that draw apart. A cup's opening is
    /// its mouth already; a bell's hangs under it; and what lies with no
    /// fore end has its mouth beneath it, on what it eats: none of those is
    /// drawn. See `docs/research/mouths-and-limbs.md`.
    ///
    /// Lips and jaws are wedges that meet in a point over the dark of the
    /// gullet, which shows when they part. The whole stands well within
    /// the end of the trunk, open or shut, and is rooted under its skin.
    fn mouth(&mut self, rows: &[Row]) {
        let f = *self.f;
        let jaws = f.around == 2 && f.stands < 0.5;
        if f.hollow > 0.3 || f.stands < -0.3 || (!jaws && f.stands < 0.5) {
            return;
        }
        let head = Self::row_at(rows, 0.85);
        let back = if head.up.y >= 0.0 { head.up } else { -head.up };
        let aside = back.cross(head.along).normalize_or(head.right);
        let reach = |r: &Row, out: Vec3| {
            1.0 / ((out.dot(r.right) / r.w.max(1e-5)).powi(2)
                + (out.dot(r.up) / r.h.max(1e-5)).powi(2))
            .sqrt()
            .max(1e-5)
        };
        // Half its width and half its height: a share of the head's, the
        // wider the mouth. On a round body both are the same.
        let share = 0.18 + 0.27 * f.mouth.clamp(0.0, 1.0);
        let (wide, high) = if jaws {
            (
                1.3 * share * reach(&head, aside),
                share * reach(&head, back),
            )
        } else {
            let least = share * head.w.min(head.h);
            (least, least)
        };
        if wide.min(high) < 1e-4 {
            return;
        }
        // Rooted where the trunk is wider than the mouth, under its skin.
        let foot = (0..=18)
            .map(|k| Self::row_at(rows, 1.0 - 0.01 * k as f32))
            .find(|r| r.w.min(r.h) >= 1.2 * wide.max(high))
            .unwrap_or(head);
        let tip = rows[rows.len() - 1];
        let at = if (tip.at - foot.at).length() < 1e-5 {
            foot.at - foot.along * (0.15 * high)
        } else {
            foot.at
        };
        // Jaws reach forward as a snout; lips on top make a low cone.
        let along = tip.along;
        let long = (tip.at - at).dot(along).max(0.0) + if jaws { 1.3 } else { 0.4 } * high;
        let ring = |centre: Vec3, right: Vec3, up: Vec3, w: f32, h: f32| Row {
            t: 0.0,
            at: centre,
            along,
            right,
            up,
            w,
            h,
        };
        let point = |centre: Vec3| Row {
            t: 1.0,
            ..ring(centre, aside, back, 0.0, 0.0)
        };
        // The gullet: dark, within the lips.
        self.out.push(Solid {
            rows: vec![
                ring(at, aside, back, 0.8 * wide, 0.8 * high),
                point(at + along * (0.8 * long)),
            ],
            sides: if jaws { 4 } else { 6 },
            open: false,
            limb: true,
            hard: false,
            eye: true,
            moves: None,
        });
        let n = if jaws {
            2
        } else if f.around < 3 {
            4
        } else {
            usize::from(f.around).min(5)
        };
        for k in 0..n {
            let (out, side) = if jaws {
                (if k == 0 { back } else { -back }, aside)
            } else {
                let a = TAU * (k as f32 + 0.5) / n as f32;
                (
                    aside * a.cos() + back * a.sin(),
                    back * a.cos() - aside * a.sin(),
                )
            };
            // A box of four corners at its root: from the middle of the
            // mouth outwards, and to both sides as far as its share goes.
            let (a, b) = if jaws {
                (0.5 * high, wide)
            } else {
                (0.5 * high, wide * (PI / n as f32).tan().min(1.0))
            };
            let size = (a * a + b * b).sqrt();
            // A lower jaw drops; the upper lifts a little.
            let by = if jaws && k == 0 { 0.35 } else { 1.0 };
            self.out.push(Solid {
                rows: vec![
                    ring(
                        at + out * a,
                        (out * a + side * b) / size,
                        (side * b - out * a) / size,
                        size,
                        size,
                    ),
                    point(at + along * long + out * (0.08 * high)),
                ],
                sides: 4,
                open: false,
                limb: true,
                hard: false,
                eye: false,
                moves: Some(out * (high * (0.45 + 0.35 * f.mouth) * by)),
            });
        }
    }

    fn limbs(&mut self, rows: &[Row], long: f32) {
        let f = *self.f;
        let sectors = usize::from(f.around.max(1));
        for r in f.rings.iter().filter(|r| r.count > 0) {
            let count = usize::from(r.count);
            for rep in 0..usize::from(r.over.clamp(1, f.pieces.max(1))) {
                let t = r.at - rep as f32 / f32::from(f.pieces.max(1));
                if t < -0.01 {
                    break;
                }
                // Not from the very end of a trunk that closes there: an
                // end is a dome, and narrows to nothing.
                let top = if f.hollow > 0.3 { 1.0 } else { 0.93 };
                let row = Self::row_at(rows, t.clamp(0.0, top));
                // How fast the trunk widens towards its fore end here, as
                // width gained for length gone.
                let (below, above) = (
                    Self::row_at(rows, (t - 0.06).clamp(0.0, 1.0)),
                    Self::row_at(rows, (t + 0.06).clamp(0.0, 1.0)),
                );
                let widens = (above.w.max(above.h) - below.w.max(below.h))
                    / (above.at - below.at).length().max(1e-6);
                // Its back and belly, whichever way the trunk was made.
                let back = if row.up.y >= 0.0 { row.up } else { -row.up };
                for s in 0..sectors {
                    for j in 0..count {
                        self.drawn += 1;
                        if !self.drawn.is_multiple_of(self.d.every) {
                            continue;
                        }
                        let out = if sectors == 2 {
                            // Pairs, left and right: under it, at its
                            // sides, or on its back.
                            let fan = (j as f32 - (count as f32 - 1.0) * 0.5) * 0.4;
                            let a = r.side * PI * 0.5 + fan;
                            row.right * (a.cos() * if s == 0 { 1.0 } else { -1.0 }) + back * a.sin()
                        } else {
                            // Whorls around; each whorl stands on from the
                            // one above by the golden angle.
                            let a = TAU * (s as f32 + (j as f32 + 0.5) / count as f32)
                                / sectors as f32
                                + rep as f32 * GOLDEN;
                            if f.coil > 0.3 {
                                // On a coil only the outer side is free:
                                // what pointed inwards would run through
                                // the next turn. A shell bears its spines
                                // on its outside.
                                let b = (a.rem_euclid(TAU) / TAU - 0.5) * PI * 0.9;
                                row.up * b.cos() + row.right * b.sin()
                            } else {
                                row.right * a.cos() + row.up * a.sin()
                            }
                        };
                        self.limb(r, &row, out.normalize_or(row.right), long, widens);
                    }
                }
            }
        }
    }

    fn module(&mut self, base: Vec3, axis: Vec3, hint: Vec3, long: f32, wide: f32, order: u8) {
        let f = *self.f;
        let rows = self.trunk(base, axis, hint, long, wide);
        let last = f.buds == 0 || order >= self.d.orders;
        if last || self.d.limbs_on_all {
            self.limbs(&rows, f.long * long);
        }
        // Sight that is still in the skin shows as nothing: an eye is
        // drawn from the cup onwards.
        if order == 0 && self.d.eyes && f.eye >= 0.15 {
            self.eyes(&rows);
        }
        if order == 0 && self.d.eyes && f.mouth > 0.0 {
            self.mouth(&rows);
        }
        // A tail is the hind end of a body that lies out straight and can
        // bend: not of a coil, nor of what is hard all through.
        if order == 0
            && f.tail > 0.0
            && f.around == 2
            && f.stands < 0.5
            && f.coil <= 0.3
            && f.hard <= 0.5
        {
            self.tail(&rows);
        }
        let end = rows[rows.len() - 1];
        // The widest place near the end: a bud is rooted within it.
        let root = Self::row_at(&rows, 0.85);
        self.out.push(Solid {
            rows,
            sides: self.d.sides,
            open: f.hollow > 0.3,
            limb: false,
            hard: f.hard > 0.5,
            eye: false,
            moves: None,
        });
        if last {
            return;
        }
        for b in 0..f.buds {
            let even = TAU * f32::from(b) / f32::from(f.buds) + f32::from(order) * GOLDEN;
            let flat = if b % 2 == 0 { 0.0 } else { PI };
            let turn = even + (flat - even) * f.plane;
            // One bud alone carries on, leaning to one side and the other.
            let lean = if f.buds == 1 {
                f.spread * 0.5 * if order.is_multiple_of(2) { 1.0 } else { -1.0 }
            } else {
                f.spread
            };
            let out = end.right * turn.cos() + end.up * turn.sin();
            let way = (end.along * lean.cos() + out * lean.sin()).normalize_or(end.along);
            self.module(
                root.at,
                way,
                end.right,
                long * f.shrink,
                wide * f.thins(),
                order + 1,
            );
        }
    }
}

/// Triangles of the parts as they will be drawn.
fn triangles(parts: &[Solid]) -> usize {
    parts
        .iter()
        .map(|p| {
            let ring = |r: &Row| r.w > 1e-6;
            let between: usize = p
                .rows
                .windows(2)
                .map(|r| match (ring(&r[0]), ring(&r[1])) {
                    (true, true) => 2 * p.sides,
                    (false, false) => 0,
                    _ => p.sides,
                })
                .sum();
            let foot = if ring(&p.rows[0]) { p.sides } else { 0 };
            let top = match (ring(&p.rows[p.rows.len() - 1]), p.open) {
                (true, true) => 3 * p.sides,
                (true, false) => p.sides,
                _ => 0,
            };
            between + foot + top
        })
        .sum()
}

/// The parts of a body, in metres, with the foot of its first trunk on the
/// origin: all of it if that fits into its budget of triangles, else with
/// less detail, the least telling taken away first.
fn build(f: &Frame, plain: bool) -> Vec<Solid> {
    // Near, a body may have two thousand faces: fifty such in view are a
    // hundred thousand, which is little. Far off, a fifth of that.
    let budget = if plain { 400 } else { 2000 };
    let bare = f
        .rings
        .iter()
        .map(|r| usize::from(r.count) * usize::from(r.over.max(1)))
        .sum::<usize>()
        * usize::from(f.around.max(1))
        <= 12;
    let mut d = Detail {
        sides: if plain {
            f.corners().min(5)
        } else if bare {
            // A trunk with little on it is all there is to see: it is
            // drawn with twice the corners, so that it is round and not
            // a cut stone.
            (2 * f.corners()).min(14)
        } else {
            f.corners()
        },
        limb_sides: if plain { 3 } else { 4 },
        thin_rows: plain,
        feathers: !plain,
        every: 1,
        orders: if f.buds > 0 {
            f.orders.min(if plain { 2 } else { 4 })
        } else {
            0
        },
        limbs_on_all: !plain,
        eyes: !plain,
    };
    let lean = f.stands.clamp(-1.0, 1.0) * PI * 0.5;
    for _ in 0..80 {
        let mut b = Builder {
            f,
            d,
            out: Vec::new(),
            drawn: 0,
        };
        b.module(
            Vec3::ZERO,
            Vec3::new(lean.cos(), lean.sin(), 0.0),
            Vec3::Z,
            1.0,
            1.0,
            0,
        );
        let had = b.drawn;
        if triangles(&b.out) <= budget {
            return clear(b.out);
        }
        if d.orders == 0 && d.sides <= 6 && d.every > had {
            if !d.eyes {
                return clear(b.out);
            }
            d.eyes = false;
            continue;
        }
        if d.feathers {
            d.feathers = false;
        } else if d.limb_sides > 3 {
            d.limb_sides = 3;
        } else if d.limbs_on_all && f.buds > 0 {
            d.limbs_on_all = false;
        } else if d.every < 3 && d.every <= had {
            // Fewer of its outgrowths before anything is taken from the
            // trunk: a body with a hundred legs drawn as forty is still
            // that body; drawn with four corners it is a box.
            d.every += 1;
        } else if !d.thin_rows {
            d.thin_rows = true;
        } else if d.orders > 1 && d.every >= 2 {
            d.orders -= 1;
        } else if d.sides > 6 && d.every >= 3 {
            d.sides -= 1;
        } else if d.every <= had {
            d.every += 1 + d.every / 2;
        } else {
            // Nothing grows out of it any more: fewer of its buds.
            d.orders = d.orders.saturating_sub(1);
        }
    }
    // What is left when nothing more can be taken away: the trunk alone.
    let mut b = Builder {
        f,
        d: Detail {
            every: usize::MAX,
            orders: 0,
            eyes: false,
            ..d
        },
        out: Vec::new(),
        drawn: 0,
    };
    b.module(
        Vec3::ZERO,
        Vec3::new(lean.cos(), lean.sin(), 0.0),
        Vec3::Z,
        1.0,
        1.0,
        0,
    );
    clear(b.out)
}

/// Grows the body of a frame into `m`: one unit tall, or one unit long if
/// it lies, standing on the origin, as all bodies of the sea are. Returns
/// how many metres that unit is.
pub(super) fn grow(
    m: &mut Maker,
    f: &Frame,
    d: &Dweller,
    body: [f32; 3],
    swims: bool,
    weed: bool,
) -> f32 {
    let parts = build(f, m.plain);
    // Its box, to set it on the ground and bring it to one unit.
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    for r in parts.iter().flat_map(|p| &p.rows) {
        let reach = (r.right * r.w).abs() + (r.up * r.h).abs();
        low = low.min(r.at - reach);
        high = high.max(r.at + reach);
    }
    let span = high - low;
    let extent = span.y.max(span.x).max(span.z).max(1e-4);
    let scale = 1.0 / extent;
    let shift = Vec3::new(0.5 * (low.x + high.x), low.y, 0.5 * (low.z + high.z));
    let to = |p: Vec3| (p - shift) * scale;
    let dark = body.map(|c| c * 0.5);
    let flesh = blend(d.tip, body, 0.4);
    // What it is made of, as the sea's drawing knows it: 0 hard, 1 weed
    // that bends from its foot, 2 soft; a bell and what trails from it, or
    // something hard afloat.
    let (hull_made, limb_made) = if swims {
        (if f.hard > 0.5 { AFLOAT } else { BELL }, TRAIL)
    } else if weed {
        (1.0, 1.0)
    } else {
        (if f.hard > 0.5 { 0.0 } else { 2.0 }, 2.0)
    };
    // A solid wears no surface with holes in it.
    let whole = |skin: Skin, traits: Traits| {
        if skin.holes() {
            (skin.whole(), skin.whole().usual())
        } else {
            (skin, traits)
        }
    };
    let (skin, traits) = whole(d.skin, d.traits);
    let worn = m.wear(skin, traits);
    // A trial: one skin over the trunk and all that is stout, in place of a
    // solid for each. See `meld`.
    let cell = extent / CELLS.load(std::sync::atomic::Ordering::Relaxed) as f32;
    let one_skin = ONE_SKIN.load(std::sync::atomic::Ordering::Relaxed) && !swims;
    let stout = |p: &Solid| {
        one_skin
            && !p.open
            && !p.eye
            && !p.hard
            && p.moves.is_none()
            && (!p.limb || p.rows.get(2).is_some_and(|r| r.w.min(r.h) >= 0.6 * cell))
    };
    let melded: Vec<&Solid> = parts.iter().filter(|p| stout(p)).collect();
    // What sits on the trunk stirs as the trunk does.
    let mut trunk = None;
    if !melded.is_empty() {
        trunk = Some(meld(
            m,
            &melded,
            (low, high),
            cell,
            hull_made,
            (blend(body, dark, 0.5), body),
            &to,
            scale,
        ));
    }
    for part in parts.iter().filter(|p| !p.limb && !stout(p)) {
        let own = sweep(
            m,
            part,
            hull_made,
            (blend(body, dark, 0.5), body),
            &to,
            scale,
            None,
        );
        trunk.get_or_insert(own);
    }
    m.wear(worn.0, worn.1);
    // What grows out of it wears the skin of blades, plumes and flesh.
    let before = m.wear(d.frill, d.frill_traits);
    // Horn, lime and glass are pale and dull beside the flesh they grow
    // from, and do not move.
    let stone = blend(d.tip, [0.42, 0.39, 0.31], 0.7);
    let point = stone.map(|c| c * 0.55);
    for part in parts.iter().filter(|p| p.limb && !stout(p)) {
        if part.eye || part.moves.is_some() {
            // An eye and a gullet are dark and smooth; lips and jaws are
            // bare flesh. All ride on the trunk.
            m.wear(Skin::ALL[0], Skin::ALL[0].usual());
            let (made, ink) = if part.eye {
                let dark = ([0.012, 0.012, 0.018], [0.07, 0.07, 0.10]);
                (if swims { AFLOAT } else { hull_made }, dark)
            } else if swims {
                (AFLOAT, (flesh, d.tip))
            } else if hull_made == 2.0 {
                (MOUTH, (flesh, d.tip))
            } else {
                // In a hard body the mouth does not move: it is drawn shut.
                (hull_made, (flesh, d.tip))
            };
            sweep(m, part, made, ink, &to, scale, trunk);
            continue;
        }
        // Nothing wears a surface with holes in it, a blade neither: a
        // hole as wide as the blade cuts it into pieces that hang in the
        // water by themselves.
        let (skin, traits) = whole(d.frill, d.frill_traits);
        m.wear(skin, traits);
        if part.hard {
            sweep(
                m,
                part,
                if swims { AFLOAT } else { 0.0 },
                (stone, point),
                &to,
                scale,
                None,
            );
        } else {
            sweep(m, part, limb_made, (flesh, d.tip), &to, scale, None);
        }
    }
    m.wear(before.0, before.1);
    extent
}

/// No outgrowth runs through a trunk, and none through a stouter one. This
/// is asked once of every outgrowth, in place of a rule for each way it can
/// happen.
///
/// Once it has left the trunk it grew from, an outgrowth that would pass
/// into a trunk again, its own or a bud's, is turned aside: the stretch
/// that would enter is moved out to the skin, and what follows moves with
/// it, so that it lies along the trunk as an arm laid on a body does. Only
/// where that does not free it does it end there, in a point. A cup's
/// hollow is not its flesh, and is left free.
///
/// Of two outgrowths that cross, the slighter gives way, and of two alike
/// the later: it ends where it would enter the other. Slender ones that
/// cross one another, as the arms of a crown do, are left alone.
fn clear(mut parts: Vec<Solid>) -> Vec<Solid> {
    let trunks: Vec<Vec<Row>> = parts
        .iter()
        .filter(|p| !p.limb && !p.open)
        .map(|p| p.rows.clone())
        .collect();
    let checked = |p: &Solid| p.limb && !p.eye && p.moves.is_none() && p.rows.len() > 4;
    let stout = |rows: &[Row]| rows[1].w.max(rows[1].h);
    for n in 0..parts.len() {
        if !checked(&parts[n]) {
            continue;
        }
        let girth = stout(&parts[n].rows);
        // The first three rows are its root, its flare and its first
        // stretch: those lie in and at the trunk as they should.
        let mut ends = None;
        for k in 3..parts[n].rows.len() {
            let deep = |r: &Row| 0.5 * r.w.max(r.h) + 0.15 * girth;
            for _ in 0..3 {
                let r = parts[n].rows[k];
                let Some((trunk, d)) = trunks
                    .iter()
                    .map(|t| (t, far_from(t, r.at)))
                    .find(|(_, d)| *d < -deep(&r))
                else {
                    break;
                };
                // Which way is out: where the measure rises fastest.
                let e = 0.25 * girth.max(1e-4);
                let out = Vec3::new(
                    far_from(trunk, r.at + Vec3::X * e) - far_from(trunk, r.at - Vec3::X * e),
                    far_from(trunk, r.at + Vec3::Y * e) - far_from(trunk, r.at - Vec3::Y * e),
                    far_from(trunk, r.at + Vec3::Z * e) - far_from(trunk, r.at - Vec3::Z * e),
                )
                .normalize_or_zero();
                let by = out * (-d - 0.5 * deep(&r));
                for later in &mut parts[n].rows[k..] {
                    later.at += by;
                }
            }
            let r = parts[n].rows[k];
            let in_trunk = trunks.iter().any(|t| far_from(t, r.at) < -deep(&r));
            // A stouter outgrowth, or one as stout that came before.
            let in_other = girth > 0.0
                && parts.iter().enumerate().any(|(o, other)| {
                    o != n
                        && checked(other)
                        && (stout(&other.rows) > 1.5 * girth
                            || (o < n && stout(&other.rows) > 0.75 * girth))
                        && stout(&other.rows) > 2.5 * r.w.max(r.h).max(0.2 * girth)
                        && far_from(&other.rows[2..], r.at) < -0.5 * r.w.max(r.h)
                });
            if in_trunk || in_other {
                ends = Some(k);
                break;
            }
        }
        if let Some(k) = ends {
            let part = &mut parts[n];
            part.rows.truncate(k);
            let last = part.rows.len() - 1;
            (part.rows[last].w, part.rows[last].h) = (0.0, 0.0);
        }
    }
    parts
}

/// A trial switch: whether bodies are grown with one skin. Off in the game.
pub static ONE_SKIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A trial: how many cells the longest side of a body is cut into.
pub static CELLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(16);

/// How far `p` is from the skin of a solid, in metres: below 0 inside it.
/// Each stretch between two rows is a cone with a cut that is an ellipse.
fn far_from(rows: &[Row], p: Vec3) -> f32 {
    let mut least = f32::MAX;
    for pair in rows.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let along = b.at - a.at;
        let t = ((p - a.at).dot(along) / along.length_squared().max(1e-12)).clamp(0.0, 1.0);
        let (w, h) = (a.w + (b.w - a.w) * t, a.h + (b.h - a.h) * t);
        let q = p - a.at.lerp(b.at, t);
        let lean = along.normalize_or(a.along);
        let off = q - lean * q.dot(lean);
        let (x, y) = (off.dot(a.right), off.dot(a.up));
        let thin = w.min(h).max(1e-5);
        // Across it, measured in the ellipse's own measure; along it, past
        // its ends, as it is.
        let across = ((x / w.max(1e-5)).powi(2) + (y / h.max(1e-5)).powi(2)).sqrt();
        // Past an end it is as far as it is past it; beside the stretch,
        // as far as it is from its side.
        let (side, past) = ((across - 1.0) * thin, q.dot(lean).abs());
        least = least.min(if past > 1e-6 { side.max(past) } else { side });
    }
    least
}

/// One skin over many solids: where they meet they run into one another,
/// and nothing of one shows through another. The space the body takes is
/// cut into cells; the skin has one corner in every cell it passes
/// through, and flat faces between them. So it is whole and closed, and
/// faceted by the size of a cell. Returns what the trunk's own stir is.
#[allow(clippy::too_many_arguments)]
fn meld(
    m: &mut Maker,
    parts: &[&Solid],
    span: (Vec3, Vec3),
    cell: f32,
    made: f32,
    ink: super::body::Inks,
    to: &dyn Fn(Vec3) -> Vec3,
    scale: f32,
) -> f32 {
    let own = m.dice.roll();
    let cover = m.covers();
    let low = span.0 - Vec3::splat(1.5 * cell);
    let size = ((span.1 - span.0) / cell + Vec3::splat(4.0)).ceil();
    let (nx, ny, nz) = (size.x as usize, size.y as usize, size.z as usize);
    let soft = 0.6 * cell;
    let value = |p: Vec3| {
        // The least, rounded where two are near: they join with a fillet.
        parts.iter().fold(f32::MAX, |d, part| {
            let e = far_from(&part.rows, p);
            let h = (0.5 + 0.5 * (e - d) / soft).clamp(0.0, 1.0);
            e + (d - e) * h - soft * h * (1.0 - h)
        })
    };
    let at = |i: usize, j: usize, k: usize| low + Vec3::new(i as f32, j as f32, k as f32) * cell;
    let index = |i: usize, j: usize, k: usize| (i * (ny + 1) + j) * (nz + 1) + k;
    let mut field = vec![0.0f32; (nx + 1) * (ny + 1) * (nz + 1)];
    for i in 0..=nx {
        for j in 0..=ny {
            for k in 0..=nz {
                field[index(i, j, k)] = value(at(i, j, k));
            }
        }
    }
    let (top, foot) = (span.1.y, span.0.y);
    let widest = (span.1.x - span.0.x).max(span.1.z - span.0.z) * 0.5 * scale;
    let times = if cover.0 > 0.0 {
        (TAU * widest / cover.0).round().max(1.0)
    } else {
        1.0
    };
    // One corner in every cell the skin passes through.
    let mut corner = vec![u16::MAX; nx * ny * nz];
    let cell_of = |i: usize, j: usize, k: usize| (i * ny + j) * nz + k;
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                let (mut sum, mut n) = (Vec3::ZERO, 0.0);
                for e in 0..12 {
                    let (a, b): ([usize; 3], [usize; 3]) = match e {
                        0..=3 => ([0, e & 1, e >> 1], [1, e & 1, e >> 1]),
                        4..=7 => ([e & 1, 0, (e >> 1) & 1], [e & 1, 1, (e >> 1) & 1]),
                        _ => ([e & 1, (e >> 1) & 1, 0], [e & 1, (e >> 1) & 1, 1]),
                    };
                    let (fa, fb) = (
                        field[index(i + a[0], j + a[1], k + a[2])],
                        field[index(i + b[0], j + b[1], k + b[2])],
                    );
                    if (fa < 0.0) != (fb < 0.0) {
                        let t = fa / (fa - fb);
                        sum += at(i + a[0], j + a[1], k + a[2])
                            .lerp(at(i + b[0], j + b[1], k + b[2]), t);
                        n += 1.0;
                    }
                }
                if n > 0.0 {
                    let p = sum / n;
                    let high = ((p.y - foot) / (top - foot).max(1e-5)).clamp(0.0, 1.0);
                    let round = p.z.atan2(p.x) / TAU + 0.5;
                    let v = if cover.1 > 0.0 {
                        own * 7.0 + (p.y - foot) * scale / cover.1
                    } else {
                        high
                    };
                    corner[cell_of(i, j, k)] = m.point(
                        to(p),
                        made,
                        high > 0.7,
                        own,
                        blend(ink.0, ink.1, high),
                        (round * times, v),
                    );
                }
            }
        }
    }
    // A face across every edge of the grid that the skin cuts.
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                let here = field[index(i, j, k)] < 0.0;
                for axis in 0..3 {
                    let (di, dj, dk) = [(1, 0, 0), (0, 1, 0), (0, 0, 1)][axis];
                    if (i + di > nx) || (j + dj > ny) || (k + dk > nz) {
                        continue;
                    }
                    if here == (field[index(i + di, j + dj, k + dk)] < 0.0) {
                        continue;
                    }
                    // The four cells around this edge.
                    let around: [(usize, usize, usize); 4] = match axis {
                        0 if j > 0 && k > 0 => {
                            [(i, j - 1, k - 1), (i, j, k - 1), (i, j, k), (i, j - 1, k)]
                        }
                        1 if i > 0 && k > 0 => {
                            [(i - 1, j, k - 1), (i - 1, j, k), (i, j, k), (i, j, k - 1)]
                        }
                        2 if i > 0 && j > 0 => {
                            [(i - 1, j - 1, k), (i, j - 1, k), (i, j, k), (i - 1, j, k)]
                        }
                        _ => continue,
                    };
                    if around.iter().any(|c| c.0 >= nx || c.1 >= ny || c.2 >= nz) {
                        continue;
                    }
                    let q = around.map(|c| corner[cell_of(c.0, c.1, c.2)]);
                    if q.contains(&u16::MAX) {
                        continue;
                    }
                    if here {
                        m.quad(q[0], q[1], q[2], q[3]);
                    } else {
                        m.quad(q[3], q[2], q[1], q[0]);
                    }
                }
            }
        }
    }
    own
}

/// One solid: rings of corners joined by flat faces, closed at both ends,
/// or open at the top with a wall that turns inwards. Seen from outside,
/// the corners of every face run against the clock.
fn sweep(
    m: &mut Maker,
    part: &Solid,
    made: f32,
    ink: super::body::Inks,
    to: &dyn Fn(Vec3) -> Vec3,
    scale: f32,
    rides: Option<f32>,
) -> f32 {
    let (rows, sides) = (&part.rows, part.sides);
    // What rides on the trunk stirs with it, and gives no light.
    let own = rides.unwrap_or_else(|| m.dice.roll());
    let lights = rides.is_none();
    let moves = part
        .moves
        .filter(|_| made == MOUTH)
        .map(|by| lip(by * scale));
    let cover = m.covers();
    let widest = rows.iter().map(|r| r.w.max(r.h)).fold(0.0, f32::max) * scale;
    let times = if cover.0 > 0.0 {
        (TAU * widest / cover.0).round().max(1.0)
    } else {
        1.0
    };
    let ring_of = |m: &mut Maker, r: &Row, shrink: f32, t: f32, v: f32| -> Vec<u16> {
        let tint = blend(ink.0, ink.1, t);
        let lit = lights && t > 0.7;
        if r.w * shrink <= 1e-6 {
            let on = moves.unwrap_or((0.5 * times, v));
            return vec![m.point(to(r.at), made, lit, own, tint, on)];
        }
        (0..=sides)
            .map(|n| {
                let round = n as f32 / sides as f32;
                let (s, c) = (TAU * round).sin_cos();
                let at = r.at + (r.right * (r.w * c) + r.up * (r.h * s)) * shrink;
                m.point(
                    to(at),
                    made,
                    lit,
                    own,
                    tint,
                    moves.unwrap_or((round * times, v)),
                )
            })
            .collect()
    };
    let mut far = 0.0;
    let mut last: Vec<u16> = Vec::new();
    for (k, r) in rows.iter().enumerate() {
        far += (r.at - rows[k.saturating_sub(1)].at).length() * scale;
        let v = if cover.1 > 0.0 {
            own * 7.0 + far / cover.1
        } else {
            r.t
        };
        if k == 0 {
            // The foot or tail is closed.
            last = ring_of(m, r, 0.0, r.t, v);
        }
        let ring = ring_of(m, r, 1.0, r.t, v);
        m.join(&last, &ring);
        last = ring;
    }
    let top = rows[rows.len() - 1];
    let v = if cover.1 > 0.0 {
        own * 7.0 + far / cover.1
    } else {
        1.0
    };
    if part.open {
        // The wall turns in and goes down to a floor.
        let down = Row {
            at: top.at - top.along * (0.5 * (top.at - rows[0].at).length()),
            ..top
        };
        let inner = ring_of(m, &top, 0.78, 1.0, v);
        m.join(&last, &inner);
        let floor = ring_of(m, &down, 0.0, 0.3, v);
        m.join(&inner, &floor);
    } else {
        let cap = ring_of(m, &top, 0.0, 1.0, v);
        m.join(&last, &cap);
    }
    own
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Allow = Allow {
        rings: 3,
        jointed: true,
        blades: true,
        feathers: true,
        hard: true,
        around: (1, 12),
        stands: (0.0, 1.0),
        pieces: 20,
        buds: 4,
        coil: 3.5,
        hollow: 1.0,
        long: 40.0,
        slender: 60.0,
    };

    fn dice(seed: u64) -> impl FnMut() -> f32 {
        let mut state = seed;
        move || {
            state = crate::seed::mix(state.wrapping_add(0x9e37_79b9_7f4a_7c15));
            (state >> 40) as f32 / (1u64 << 24) as f32
        }
    }

    /// A slide moves every measure a little and no count by more than one;
    /// a walk of many slides stays within what a body can be.
    #[test]
    fn slides_are_small_and_stay_within_bounds() {
        let mut roll = dice(7);
        let mut f = Frame::CRUST;
        let mut names = std::collections::BTreeSet::new();
        for step in 0..6000 {
            let next = f.slide(&mut roll, 0.06, &ALL);
            assert!((next.long / f.long).ln().abs() <= 0.0601, "{step}");
            assert!(next.around.abs_diff(f.around) <= 1 && next.pieces.abs_diff(f.pieces) <= 1);
            assert!(next.buds.abs_diff(f.buds) <= 1);
            for (a, b) in next.rings.iter().zip(&f.rings) {
                // A ring is born with one outgrowth, or as a copy of a ring.
                assert!(a.count.abs_diff(b.count) <= 1 || b.count == 0);
            }
            assert_eq!(next, next.within(&ALL));
            let w = next.worth();
            assert!(w.high.is_finite() && w.bulk > 0.0 && w.surface > 0.0 && w.thick > 0.0);
            names.insert(next.name());
            f = next;
        }
        println!(
            "a walk of 6,000 slides passed through {} kinds of body, such as:",
            names.len()
        );
        for name in names.iter().step_by(names.len() / 12 + 1) {
            println!("   {name}");
        }
        assert!(names.len() > 40);
        // A crust may only be a crust.
        let mut crust = Frame::CRUST;
        for _ in 0..500 {
            crust = crust.slide(&mut roll, 0.06, &Allow::CRUST);
        }
        assert!(crust.limbs() == 0 && crust.around == 1 && crust.buds == 0 && crust.stands == 1.0);
    }

    /// What a body is worth follows its measures the right way round.
    #[test]
    fn worth_follows_the_measures() {
        let stalk = Frame {
            long: 1.0,
            girth: 0.1,
            ..Frame::CRUST
        };
        let (a, b) = (Frame::CRUST.worth(), stalk.worth());
        assert!(b.high > 10.0 * a.high && b.lever > 100.0 * a.lever);
        // Plumes add surface faster than bulk: a plumed body is thinner.
        let mut plumed = stalk;
        plumed.rings[0] = Ring {
            count: 8,
            long: 0.4,
            stout: 0.03,
            feather: 3,
            ..Ring::NONE
        };
        let c = plumed.worth();
        assert!(c.thick < b.thick && c.catches > 0.0 && c.high > b.high);
        // A flat body is thinner than a round one of the same bulk.
        let flat = Frame { flat: 0.2, ..stalk };
        assert!(flat.worth().thick < b.thick);
    }

    /// Every part of a body is a closed solid whose faces look outwards,
    /// and none floats: an outgrowth begins in the middle of a trunk, a bud
    /// within the trunk it buds from.
    #[test]
    fn bodies_are_whole_and_closed() {
        let mut roll = dice(11);
        let mut f = Frame::CRUST;
        let (mut seen, mut most) = (0, 0);
        for step in 0..4000 {
            f = f.slide(&mut roll, 0.06, &ALL);
            if step % 40 != 0 {
                continue;
            }
            for plain in [false, true] {
                let parts = build(&f, plain);
                let trunks: Vec<&Solid> = parts.iter().filter(|p| !p.limb).collect();
                for (k, part) in parts.iter().enumerate() {
                    seen += 1;
                    // Its foot lies within another part, or it is the first trunk.
                    let foot = part.rows[0].at;
                    let others_hold = parts.iter().enumerate().any(|(j, s)| {
                        j != k
                            && s.rows.windows(2).any(|r| {
                                let (a, b) = (r[0], r[1]);
                                let along = b.at - a.at;
                                let t = ((foot - a.at).dot(along)
                                    / along.length_squared().max(1e-12))
                                .clamp(0.0, 1.0);
                                let wide = a.w.max(a.h).max(b.w.max(b.h)).max(1e-4);
                                (foot - (a.at + along * t)).length() <= wide * 1.01
                            })
                    });
                    assert!(
                        others_hold || std::ptr::eq(*trunks.first().expect("a trunk"), part),
                        "step {step}: a part of {} floats",
                        f.name()
                    );
                    // Closed and turned outwards: its faces enclose a
                    // volume that is not less than nothing.
                    let (rows, n) = (&part.rows, part.sides);
                    let corner = |r: &Row, k: usize| {
                        let a = TAU * k as f32 / n as f32;
                        r.at + r.right * (r.w * a.cos()) + r.up * (r.h * a.sin())
                    };
                    let (mut volume, mut size) = (0.0f64, 0.0f64);
                    let origin = rows[0].at;
                    let mut face = |a: Vec3, b: Vec3, c: Vec3| {
                        let v = f64::from((a - origin).dot((b - origin).cross(c - origin))) / 6.0;
                        volume += v;
                        size += v.abs();
                    };
                    for r in rows.windows(2) {
                        for k in 0..n {
                            let (a, b) = (corner(&r[0], k), corner(&r[0], k + 1));
                            let (c, d) = (corner(&r[1], k + 1), corner(&r[1], k));
                            face(a, b, c);
                            face(a, c, d);
                        }
                    }
                    for k in 0..n {
                        let (first, last) = (&rows[0], &rows[rows.len() - 1]);
                        face(first.at, corner(first, k + 1), corner(first, k));
                        face(corner(last, k), corner(last, k + 1), last.at);
                    }
                    // A part that curls back on itself may fold a little;
                    // one that is inside out would enclose less than
                    // nothing by all of its size.
                    assert!(
                        volume >= -0.2 * size - 1e-12,
                        "step {step}: a part of {} is inside out: {volume} of {size}",
                        f.name()
                    );
                }
                most = most.max(parts.len());
            }
        }
        println!(
            "{seen} parts of 200 bodies: all closed, turned outwards and held; the most in one body {most}"
        );
    }
}
