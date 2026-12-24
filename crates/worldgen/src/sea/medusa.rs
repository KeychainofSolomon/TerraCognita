//! Jellyfish and their kin, and how they branch into others.
//!
//! What drifts is freed of almost everything that shapes other bodies: it
//! need not stand, hardly needs to be strong, and can be almost any size.
//! So this is where the sea's strangest forms are. Living ones are the
//! starting points ([`Medusa`] of the rows in `dwellers.rs`): bells, boxes,
//! bags; gas floats with a sail; colonies whose members have become bells,
//! mouths and fishing lines on one long stem; comb jellies.
//!
//! [`exotics`] lets lines descend from them. A step changes few things, by
//! shares and not by amounts, and holds to what holds for real ones:
//!
//! - **Large bells are flat.** Only a small bell can jet: thrust grows more
//!   slowly than the water it has to move. Above about a tenth of a metre
//!   bells row, and are wide and low. See `flattest`.
//! - **Fours.** Arms, lobes and tentacles come in fours; a line doubles or
//!   halves them.
//! - **What is there is repeated.** A polyp makes jellyfish as a stack of
//!   discs that come loose one by one. A line whose discs stay together is a
//!   tower. A line whose buds stay on the stem is a chain.
//! - **Growing goes together.** What gets larger gets longer arms as well.
//! - **Giants are rare,** and live deep, where food is thin and much of it
//!   must be reached.
//! - **Colour follows depth:** clear or white near the light; red and near
//!   black below, where no red light falls and red is as good as invisible.

use super::body::{AFLOAT, BELL, Inks, Lay, Maker, TRAIL, around, blend};
use super::dwellers::{BASE, DWELLERS, Dweller, Form, Glow, Size, Way};
use super::skins::Skin;
use crate::biome::Cover;
use crate::seed::mix;
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Bell,
    /// A bell with four flat sides and its lines at the corners.
    Box,
    /// A bell deeper than wide that can close: it swallows.
    Bag,
    /// A gas float on the surface with a sail, its colony hanging below.
    Float,
    /// A disc on the surface with a sail.
    Sailor,
    /// A colony on a long stem, swimming bells ahead.
    Chain,
    /// A comb jelly: eight rows of beating combs, no sting, two lines.
    Comb,
}

/// Where the tentacles are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    Rim,
    /// In eight bunches under the bell.
    Bunches,
}

#[derive(Clone, Copy, Debug)]
pub struct Medusa {
    pub plan: Plan,
    /// Metres across the bell or the float.
    pub across: f32,
    /// Height of the bell against its width.
    pub fine: f32,
    /// How far the rim turns out and up, from 0 to 1.
    pub flare: f32,
    /// A knob or cone on top, as a share of the bell's height.
    pub crown: f32,
    /// Lobes of the rim, and how deep they are cut.
    pub lobes: u8,
    pub cut: f32,
    /// Bells one under the other.
    pub tiers: u8,
    pub tentacles: u8,
    pub seat: Seat,
    /// Their length and that of the mouth arms, in widths of the bell.
    pub long: f32,
    pub arms: u8,
    pub arm_long: f32,
    /// Width of an arm against that of the bell.
    pub arm_wide: f32,
    /// Members of a colony.
    pub members: u8,
    /// How far its stem winds.
    pub winds: f32,
}

pub const MEDUSA: Medusa = Medusa {
    plan: Plan::Bell,
    across: 0.3,
    fine: 0.45,
    flare: 0.1,
    crown: 0.0,
    lobes: 8,
    cut: 0.05,
    tiers: 1,
    tentacles: 32,
    seat: Seat::Rim,
    long: 1.0,
    arms: 4,
    arm_long: 0.8,
    arm_wide: 0.20,
    members: 0,
    winds: 0.0,
};

/// The highest a bell can be against its width and still swim.
pub fn flattest(across: f32) -> f32 {
    0.42 + 0.10 / across.max(0.05)
}

impl Medusa {
    /// Metres from its top to the end of its longest part.
    pub fn tall(&self) -> f32 {
        let below = match self.plan {
            Plan::Chain => return self.across * self.long,
            Plan::Comb => 0.0f32,
            _ => self
                .long
                .max(if self.arms > 0 { self.arm_long } else { 0.0 }),
        };
        self.across * (self.fine * (1.0 + 0.72 * f32::from(self.tiers - 1)) + below)
    }

    pub fn on_the_surface(&self) -> bool {
        matches!(self.plan, Plan::Float | Plan::Sailor)
    }
}

/// A line that hangs, from `from`, so long, wavering.
fn line(m: &mut Maker, from: Vec3, long: f32, thick: f32, sway: f32, ink: Inks) {
    // Water hardly bends what is short.
    let a = around(m.dice.roll()) * sway.min(long * 0.09);
    if m.plain {
        m.tube(
            &[(from, thick * 1.6), (from - Vec3::Y * long + a, thick)],
            3,
            TRAIL,
            ink,
        );
        return;
    }
    m.tube(
        &[
            (from, thick),
            (from - Vec3::Y * long * 0.33 + a, thick),
            (from - Vec3::Y * long * 0.70 - a * 0.7, thick * 0.8),
            (from - Vec3::Y * long + a * 0.4, thick * 0.4),
        ],
        3,
        TRAIL,
        ink,
    );
}

/// One bell with its rim at `rim`, half as wide as `half` and so high.
#[allow(clippy::too_many_arguments)]
fn bell(
    m: &mut Maker,
    k: &Medusa,
    rim: f32,
    half: f32,
    high: f32,
    at: Vec3,
    sides: usize,
    ink: Inks,
) {
    let steps = match (m.plain, k.tiers) {
        (true, 1) => 4,
        (true, _) => 2,
        _ => 7,
    };
    let mut rows = Vec::new();
    // Under the rim a little inwards, so that it looks thick.
    rows.push((half * 0.80, rim + high * 0.12));
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = t * PI * 0.5;
        let mut r = a
            .cos()
            .max(0.02)
            .powf(if k.plan == Plan::Box { 0.45 } else { 0.85 });
        let mut y = a.sin();
        if k.plan == Plan::Bag {
            // Widest in the middle and drawn together below.
            r = (0.55 + 0.9 * (t * PI * 0.92).sin()).min(1.0) * (1.0 - t.powi(6));
            y = t;
        }
        // The rim turns out and up.
        let out = k.flare * (1.0 - t).powi(4);
        r *= 1.0 + 0.35 * out;
        y += 0.40 * out;
        // The knob on top.
        y += k.crown * (t * 1.02).powi(9);
        rows.push((half * r, rim + high * y / (1.0 + k.crown)));
    }
    let (lobes, cut) = (f32::from(k.lobes), k.cut);
    let square = if k.plan == Plan::Box { 0.10 } else { 0.0 };
    m.turned(&rows, sides, BELL, at, Lay::Rays(4.0), ink, |turn, t| {
        1.0 + cut * (1.0 - t).powi(2) * (turn * TAU * lobes).cos()
            - square * (turn * TAU * 4.0).cos()
    });
}

pub(super) fn grow(m: &mut Maker, k: &Medusa, d: &Dweller, body: [f32; 3]) {
    let tall = k.tall();
    let unit = 1.0 / tall;
    let half = 0.5 * k.across * unit;
    let ink = (d.tip, body);
    let bare = Skin::Plain.usual();
    let sides = if m.plain { 8 } else { 20 };
    let fishing = (0.0045 * k.across.powf(0.75)).max(0.0008) * unit;
    match k.plan {
        Plan::Bell | Plan::Box | Plan::Bag => {
            let high = k.fine * k.across * unit;
            let mut rim = 1.0 - high;
            let tiers = u32::from(k.tiers);
            for tier in 0..tiers {
                // From the top down; each a little smaller.
                let share = 1.0 - 0.10 * tier as f32;
                let sides = match (tiers, m.plain) {
                    (1, _) => sides,
                    (_, true) => 6,
                    _ => 14,
                };
                if tier == 0 || !m.plain || tier < 3 {
                    bell(
                        m,
                        k,
                        rim,
                        half * share,
                        high * share,
                        Vec3::ZERO,
                        sides,
                        ink,
                    );
                }
                if tier + 1 < tiers {
                    rim -= high * 0.72;
                }
            }
            m.wear(d.frill, d.frill_traits);
            let arms = usize::from(k.arms);
            let shown = if m.plain { arms.min(4) } else { arms };
            for n in 0..shown {
                let side = around((n as f32 + 0.5) / shown as f32);
                let long = k.arm_long * k.across * unit * m.dice.between(0.85, 1.0);
                let sway = around(m.dice.roll()) * half * 0.22;
                let wide = k.arm_wide * k.across * unit * 0.5;
                let from = side * half * 0.24 + Vec3::Y * (rim + high * 0.30);
                let steps = if m.plain { 3 } else { 6 };
                let places: Vec<(Vec3, f32)> = (0..=steps)
                    .map(|i| {
                        let t = i as f32 / steps as f32;
                        let wave = sway * (t * 7.0 + n as f32).sin() * t.sqrt();
                        let w = wide * (0.45 + 0.75 * (t * PI).sin()) * (1.0 - 0.6 * t * t);
                        (from - Vec3::Y * long * t + wave + side * half * 0.10 * t, w)
                    })
                    .collect();
                m.ribbon(&places, side.cross(Vec3::Y), TRAIL, (d.tip, body));
            }
            m.wear(Skin::Plain, bare);
            let lines = usize::from(k.tentacles);
            // A tower has spent its triangles on its storeys.
            let lines = if tiers > 2 { lines.min(32) } else { lines };
            let lines = if m.plain {
                (lines / 5).clamp(lines.min(4), 9)
            } else {
                lines
            };
            for n in 0..lines {
                let t = (n as f32 + 0.5 * m.dice.roll()) / lines as f32;
                let (turn, out) = match k.seat {
                    _ if k.plan == Plan::Box => (
                        (t * 4.0).floor() / 4.0 + 0.125 + 0.02 * (t * 4.0).fract(),
                        0.86,
                    ),
                    Seat::Rim => (t, 0.95),
                    Seat::Bunches => (
                        (t * 8.0).floor() / 8.0 + 0.055 * (t * 8.0).fract(),
                        0.58 + 0.2 * m.dice.roll(),
                    ),
                };
                let from = around(turn) * half * out + Vec3::Y * (rim + high * 0.03);
                let long = k.long * k.across * unit * m.dice.between(0.6, 1.0);
                line(
                    m,
                    from,
                    long.min(from.y + 0.02),
                    fishing,
                    half * 0.25,
                    (body, d.tip),
                );
            }
        }
        Plan::Comb => {
            let high = k.fine * k.across * unit;
            let rows: Vec<(f32, f32)> = (0..=if m.plain { 4 } else { 8 })
                .map(|i| {
                    let t = i as f32 / if m.plain { 4.0 } else { 8.0 };
                    let r = (t * PI).sin().powf(0.62).max(0.02);
                    (half * r * (1.15 - 0.35 * t), high * t)
                })
                .collect();
            m.turned(
                &rows,
                sides,
                BELL,
                Vec3::ZERO,
                Lay::Rays(4.0),
                (body, body),
                |turn, _| 1.0 + 0.07 * (turn * TAU * 8.0).cos(),
            );
            // The combs, on eight lines from pole to pole.
            m.wear(Skin::Rings, Skin::Rings.usual());
            for n in 0..8 {
                let side = around(n as f32 / 8.0);
                let steps = if m.plain { 3 } else { 6 };
                let places: Vec<(Vec3, f32)> = (0..=steps)
                    .map(|i| {
                        let t = 0.14 + 0.74 * i as f32 / steps as f32;
                        let r = (t * PI).sin().powf(0.62) * (1.15 - 0.35 * t) * 1.09;
                        (side * half * r + Vec3::Y * high * t, half * 0.055)
                    })
                    .collect();
                m.ribbon(&places, side.cross(Vec3::Y), BELL, (d.tip, d.tip));
            }
        }
        Plan::Float | Plan::Sailor => {
            // The gas float lies along x; its crest catches the wind.
            let sail = k.plan == Plan::Sailor;
            let high = k.fine * k.across * unit;
            let level = 1.0 - high * if sail { 0.9 } else { 0.62 };
            if sail {
                m.turned(
                    &[
                        (half * 0.96, level - high * 0.06),
                        (half, level),
                        (0.01, level + high * 0.12),
                    ],
                    sides,
                    AFLOAT,
                    Vec3::ZERO,
                    Lay::Rays(4.0),
                    (d.tip, body),
                    |turn, _| 1.0 - 0.28 * (turn * TAU).sin().abs(),
                );
            } else {
                let steps = if m.plain { 5 } else { 10 };
                let places: Vec<(Vec3, f32)> = (0..=steps)
                    .map(|i| {
                        let t = i as f32 / steps as f32;
                        let r = (t * PI).sin().max(0.0).powf(0.6) * (0.75 + 0.5 * t);
                        let end = i == 0 || i == steps;
                        (
                            Vec3::new(
                                (t * 2.0 - 1.0) * half,
                                level + 0.10 * high * (t * PI).sin(),
                                0.0,
                            ),
                            if end { 0.0 } else { high * 0.36 * r },
                        )
                    })
                    .collect();
                m.tube(&places, if m.plain { 5 } else { 9 }, AFLOAT, (d.tip, body));
            }
            let steps = if m.plain { 4 } else { 9 };
            let mut last: Option<(u16, u16)> = None;
            let own = m.dice.roll();
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let x = (t * 2.0 - 1.0) * half * 0.88;
                let crest = level
                    + high
                        * (0.30 + 0.62 * (t * PI).sin().max(0.0).sqrt() + 0.04 * (t * 40.0).sin());
                let a = m.point(
                    Vec3::new(x, level + high * 0.12, 0.0),
                    AFLOAT,
                    false,
                    own,
                    body,
                    (t, 0.0),
                );
                let b = m.point(Vec3::new(x, crest, 0.0), AFLOAT, true, own, d.tip, (t, 1.0));
                if let Some((e, f)) = last {
                    m.quad(e, a, b, f);
                }
                last = Some((a, b));
            }
            // Mouths and buds in a fringe, and fishing lines far down.
            m.wear(d.frill, d.frill_traits);
            let fringe = if m.plain { 3 } else { 9 };
            for n in 0..fringe {
                let x = ((n as f32 + 0.5) / fringe as f32 * 2.0 - 1.0) * half * 0.8;
                let z = (m.dice.roll() - 0.5) * half * 0.35;
                let long = k.arm_long * k.across * unit * m.dice.between(0.6, 1.0);
                let from = Vec3::new(x, level - high * 0.12, z);
                let across = around(m.dice.roll());
                m.ribbon(
                    &[
                        (from, half * 0.10),
                        (from - Vec3::Y * long * 0.5, half * 0.13),
                        (from - Vec3::Y * long, half * 0.03),
                    ],
                    across,
                    TRAIL,
                    (d.tip, blend(d.tip, body, 0.5)),
                );
            }
            m.wear(Skin::Rings, Skin::Rings.usual());
            let lines = usize::from(k.tentacles);
            for n in 0..if m.plain { lines / 3 } else { lines } {
                let x = (m.dice.roll() * 2.0 - 1.0) * half * 0.75;
                let from = Vec3::new(x, level - high * 0.1, (n % 3) as f32 * half * 0.1);
                let long = k.long * k.across * unit * m.dice.between(0.45, 1.0);
                line(
                    m,
                    from,
                    long.min(from.y),
                    fishing * 1.6,
                    half * 0.7,
                    (d.tip, blend(d.tip, body, 0.3)),
                );
            }
        }
        Plan::Chain => {
            let winds = k.winds;
            let stem = |t: f32| {
                let a = t * TAU * (1.0 + 2.5 * winds);
                let r = (0.02 + 0.10 * winds) * (t * 3.0).min(1.0);
                Vec3::new(a.cos() * r, 1.0 - t, a.sin() * r)
            };
            let steps = if m.plain { 8 } else { 22 };
            let places: Vec<(Vec3, f32)> = (0..=steps)
                .map(|i| (stem(i as f32 / steps as f32), fishing * 2.2))
                .collect();
            m.tube(&places, 3, AFLOAT, (d.tip, body));
            // Swimming bells ahead, two and two.
            let ahead = if m.plain { 2 } else { 6 };
            for n in 0..ahead {
                let t = 0.012 + n as f32 * half * 1.1;
                let side = around(n as f32 * 0.5 + 0.1) * half * 0.55;
                let at = stem(t.min(0.3));
                m.wear(d.skin, d.traits);
                m.turned(
                    &[
                        (half * 0.34, -half * 0.45),
                        (half * 0.52, 0.0),
                        (half * 0.40, half * 0.5),
                        (0.001, half * 0.72),
                    ],
                    if m.plain { 4 } else { 7 },
                    BELL,
                    at + side,
                    Lay::Rays(4.0),
                    (body, body),
                    |_, _| 1.0,
                );
            }
            // Then member after member: a leaf, a mouth, a line.
            let members = usize::from(k.members);
            let shown = if m.plain { members / 3 } else { members };
            for n in 0..shown {
                let t = 0.05
                    + ahead as f32 * half * 0.9
                    + (0.93 - ahead as f32 * half * 0.9) * n as f32 / shown as f32;
                let at = stem(t.min(1.0));
                let side = around(n as f32 * 0.381_966);
                let size = half * 0.62 * (1.0 - 0.35 * t);
                m.wear(d.frill, d.frill_traits);
                m.ribbon(
                    &[
                        (at, size * 0.2),
                        (at + side * size + Vec3::Y * size * 0.35, size * 0.42),
                        (at + side * size * 1.5 - Vec3::Y * size * 0.5, size * 0.08),
                    ],
                    side.cross(Vec3::Y),
                    TRAIL,
                    (body, d.tip),
                );
                m.wear(Skin::Plain, bare);
                let hang = size * m.dice.between(1.2, 3.5);
                let tip = at + side * size * 0.8 - Vec3::Y * hang;
                m.tube(
                    &[(at, fishing * 1.4), (tip, fishing * 0.7)],
                    3,
                    TRAIL,
                    (body, d.tip),
                );
            }
        }
    }
}

struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = mix(self.0.wrapping_add(0x9e37_79b9_7f4a_7c15));
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.roll() * n as f32) as usize).min(n - 1)
    }
    /// A factor near one, as often above as below.
    fn near_one(&mut self, by: f32) -> f32 {
        libm::expf((self.roll() * 2.0 - 1.0) * by)
    }
}

/// One step of descent: a child of `from`. The evolution lab uses it too.
pub fn child(from: &Medusa, roll: &mut dyn FnMut() -> f32) -> Medusa {
    child_at(from, roll, 1.0)
}

/// The same at a pace: at 1 a child stands as far from its parent as one
/// living kind from the next; at a fifth, as a variant within a kind. The
/// lab slides its lines by such small steps.
pub fn child_at(from: &Medusa, roll: &mut dyn FnMut() -> f32, pace: f32) -> Medusa {
    let mut near = |by: f32| libm::expf((roll() * 2.0 - 1.0) * by * pace);
    let mut k = *from;
    // Size, and what goes with it.
    let size = near(0.28);
    k.across *= size;
    k.long *= size.powf(0.35) * near(0.30);
    k.arm_long *= size.powf(0.35) * near(0.30);
    k.arm_wide *= near(0.18);
    k.fine *= near(0.16);
    k.flare = (k.flare + (near(0.2) - 1.0)).clamp(0.0, 1.0);
    k.crown = (k.crown + 0.8 * (near(0.2) - 1.0)).clamp(0.0, 0.9);
    k.cut = (k.cut * near(0.35)).clamp(0.01, 0.28);
    k.winds = (k.winds + 0.7 * (near(0.2) - 1.0)).clamp(0.0, 1.0);
    // Counts double or halve; seldom.
    let double = |n: u8, least: u8, most: u8, lot: f32| {
        if lot < 0.10 * pace && n <= most / 2 {
            n * 2
        } else if lot > 1.0 - 0.10 * pace && n / 2 >= least {
            n / 2
        } else {
            n
        }
    };
    k.lobes = double(k.lobes, 4, 32, roll());
    k.tentacles = double(k.tentacles, 4, 64, roll());
    k.arms = double(k.arms, 4, 8, roll());
    k.members = double(k.members, 6, 26, roll());
    if k.plan == Plan::Bell {
        // Discs that stay together.
        let lot = roll();
        if lot < 0.07 * pace {
            k.tiers = (k.tiers + 1).min(5);
        } else if lot > 1.0 - 0.05 * pace {
            k.tiers = (k.tiers - 1).max(1);
        }
        if roll() < 0.018 * pace && k.across > 0.3 {
            k.plan = Plan::Bag;
            k.fine = 1.1;
        }
        if roll() < 0.06 * pace {
            k.seat = if k.seat == Seat::Rim {
                Seat::Bunches
            } else {
                Seat::Rim
            };
        }
    }
    k.within_bounds()
}

impl Medusa {
    /// Brings every number back to what a living body allows.
    pub fn within_bounds(mut self) -> Self {
        self.across = self.across.clamp(0.02, 9.0);
        self.fine = match self.plan {
            Plan::Bag => self.fine.clamp(0.7, 1.5),
            // Boxes jet and row at once, and stay a little higher.
            Plan::Box => self.fine.clamp(0.3, 1.25 * flattest(self.across)),
            Plan::Comb => self.fine.clamp(0.8, 2.2),
            _ => self.fine.clamp(0.14, flattest(self.across)),
        };
        // A line longer than some forty metres is not known of any.
        let longest = 40.0 / self.across;
        self.long = self.long.clamp(0.1, longest.min(90.0));
        self.arm_long = self.arm_long.clamp(0.15, longest.min(12.0));
        self.arm_wide = self.arm_wide.clamp(0.04, 0.55);
        self
    }
}

/// How many lines of exotic jellies there are to choose from. Each world has
/// some of them: see [`lives_in`].
const LINES: usize = 26;

fn grown_line(k: usize) -> Dweller {
    let mut dice = Dice(mix(0x6a65_6c6c_7900 + k as u64));
    let parents: Vec<&Dweller> = DWELLERS.iter().filter(|d| d.medusa.is_some()).collect();
    let parent = parents[(k * 5 + dice.below(3)) % parents.len()];
    let mut m = parent.medusa.expect("a jelly");
    let steps = 5 + dice.below(9);
    for _ in 0..steps {
        let mut roll = || dice.roll();
        m = child(&m, &mut roll);
    }
    // Now and then a line goes on growing.
    let giant = k % 9 == 4 && !m.on_the_surface() && m.plan != Plan::Comb;
    if giant {
        m.across = (m.across * 2.5).clamp(2.5, 9.0);
        m.long = m.long.min(26.0 / m.across);
        m.arm_long = m.arm_long.min(18.0 / m.across).max(1.5);
        m = m.within_bounds();
    }
    // How deep: near its parent, giants far below.
    let mut depth = parent.depth;
    let shift = dice.near_one(0.9);
    if giant {
        depth = [250.0, 500.0, 5000.0, 7000.0];
    } else if !m.on_the_surface() {
        depth = depth.map(|d| (d * shift).min(7000.0));
        depth[0] = depth[0].max(0.8);
        depth[1] = depth[1].max(depth[0] * 1.5);
        depth[2] = depth[2].max(depth[1] * 2.0);
        depth[3] = depth[3].max(depth[2] * 1.3);
    }
    let dark = ((depth[1].max(1.0).log10() - 1.6) / 1.1).clamp(0.0, 1.0);
    let hue = dice.roll();
    let clear = [
        0.34 + 0.16 * (hue * TAU).cos(),
        0.36 + 0.10 * (hue * TAU + 2.1).cos(),
        0.42 + 0.14 * (hue * TAU + 4.2).cos(),
    ];
    let red = [
        0.36 + 0.10 * hue,
        0.035 + 0.05 * dice.roll(),
        0.04 + 0.07 * dice.roll(),
    ];
    let body = blend(clear, red, dark);
    let other = blend(body, [0.10, 0.03, 0.10], 0.35);
    let light = if depth[1] < 60.0 {
        [0.12, 0.62, 0.36]
    } else {
        [0.10, 0.44, 0.92]
    };
    let tip = if dice.roll() < 0.6 {
        light
    } else {
        blend(body, [0.60, 0.45, 0.30], 0.6)
    };
    // Named after what strikes one first.
    let first = match m {
        _ if giant && m.plan == Plan::Chain => "endless",
        _ if giant => "leviathan",
        Medusa { tiers: 3.., .. } => "pagoda",
        Medusa { tiers: 2, .. } => "twin",
        Medusa { crown: c, .. } if c > 0.45 => "crowned",
        Medusa { flare: f, .. } if f > 0.6 => "saucer",
        Medusa { arm_wide: w, .. } if w > 0.32 => "veiled",
        Medusa { long: l, .. } if l > 8.0 => "weeping",
        Medusa { cut: c, .. } if c > 0.12 => "petal",
        _ if dark > 0.7 => "ember",
        _ => "pale",
    };
    let second = match m.plan {
        Plan::Bell => ["bell", "lantern", "drifter"][k % 3],
        Plan::Box => "casket",
        Plan::Bag => "shroud",
        Plan::Float => "galleon",
        Plan::Sailor => "sailor",
        Plan::Chain => "chain",
        Plan::Comb => "prism",
    };
    // Kinds live as long as the program does.
    let name: &'static str = Box::leak(format!("{first} {second}").into_boxed_str());
    let after: &'static str =
        Box::leak(format!("none; descends from {}", parent.after).into_boxed_str());
    let homes: &'static [(Cover, f32)] = if giant {
        &[(Cover::SeaFloor, 0.05)]
    } else {
        &[(Cover::SeaFloor, 0.45)]
    };
    Dweller {
        name,
        after,
        homes,
        warmth: parent.warmth,
        food: parent.food,
        depth,
        size: Size::Swims,
        tallest: m.tall(),
        form: Form::Jelly,
        colours: [body, other, blend(body, clear, 0.3)],
        tip,
        skin: if m.plan == Plan::Bag {
            Skin::Net
        } else {
            Skin::Bell
        },
        traits: if m.plan == Plan::Bag {
            Skin::Net.usual()
        } else {
            Skin::Bell.usual()
        },
        frill: parent.frill,
        frill_traits: parent.frill_traits,
        glow: match dice.below(5) {
            0 => Glow::Ring,
            1 => Glow::Wave,
            2 => Glow::Points,
            3 if depth[1] > 100.0 => Glow::Steady,
            _ => Glow::None,
        },
        way: Way::Hunt,
        medusa: Some(m),
        ..BASE
    }
}

/// Jellies that no sea on Earth has.
pub fn exotics() -> &'static [Dweller] {
    static ALL: LazyLock<Vec<Dweller>> = LazyLock::new(|| {
        let mut all: Vec<Dweller> = Vec::new();
        for k in 0..LINES {
            let mut d = grown_line(k);
            // No two of one name.
            let same = all.iter().filter(|o| o.name.ends_with(d.name)).count();
            if same > 0 {
                let which = ["lesser", "great", "northern", "southern", "black"][(same - 1).min(4)];
                d.name = Box::leak(format!("{which} {}", d.name).into_boxed_str());
            }
            all.push(d);
        }
        all
    });
    &ALL
}

/// Whether a line of exotics, by its number, has come to live in a world.
pub fn lives_in(world: u64, line: usize) -> bool {
    mix(world ^ mix(line as u64 + 77)) % 5 < 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_branch_far_and_keep_to_the_rules() {
        let all = exotics();
        let mut plans = std::collections::HashSet::new();
        for d in all {
            let m = d.medusa.expect("a jelly");
            println!(
                "{}: {:?}, {:.2} m across, {:.1} m in all, fine {:.2}, {} tiers, {} lines, {} arms, from {:.0} m, {:?}; {}",
                d.name,
                m.plan,
                m.across,
                d.tallest,
                m.fine,
                m.tiers,
                m.tentacles,
                m.arms,
                d.depth[1],
                d.glow,
                d.after
            );
            plans.insert(m.plan as u8);
            if m.plan == Plan::Bell {
                assert!(m.fine <= flattest(m.across) + 1.0e-3, "{}", d.name);
            }
            assert!(d.tallest < 60.0 && m.lobes % 4 == 0);
        }
        assert!(plans.len() >= 5, "{} plans", plans.len());
        let giants = all
            .iter()
            .filter(|d| d.medusa.is_some_and(|m| m.across >= 2.5))
            .count();
        assert!((1..=5).contains(&giants), "{giants} giants");
        for world in 1..40 {
            let n = (0..all.len()).filter(|k| lives_in(world, *k)).count();
            assert!((3..=18).contains(&n), "world {world} has {n}");
        }
    }
}
