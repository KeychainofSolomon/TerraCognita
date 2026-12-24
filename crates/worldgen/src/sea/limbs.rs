//! Limbs: what a body moves, holds and feels with, and how one kind of limb
//! comes from another. See `docs/research/aquatic-life.md`.
//!
//! Nothing here is steered. [`child`] changes a limb a little, by chance,
//! and only in ways a body could build from what it has: a joint needs
//! something hard to hinge on, fingers need a wrist, and so on. What a limb
//! is good for follows from its numbers ([`Limb::uses`]) and what it costs
//! from its stuff ([`Limb::cost`]). Selection is the lab's.
//!
//! Life on Earth found five ways to make a limb, each from something else
//! that was already there:
//!
//! A limb is a shaft, and what it ends in is a thing of its own with its own
//! descent: a [`Hand`] of fingers, a [`Claw`], the rays of a fin. The fins on
//! a body's back, belly and tail are their own things too: [`Fin`].
//!
//! - **Fold.** A fold of skin along the body, stiffened by rays: a fin. A
//!   fleshy base with rods inside it: a lobe fin. Joints in the base, a
//!   wrist, and fingers that were first made under water, more than five of
//!   them; the web is lost last. Fishes, and all that walked out after them.
//! - **Stump.** A soft stumpy leg with a claw, a pair to every ring of the
//!   body. Its skin hardens into rings, the rings hinge: a jointed leg.
//!   Velvet worms have the first, crabs and all insects the second.
//! - **Flap.** A flap on each side of every ring of the body, rowed in
//!   waves, with bristles or gills on it. Two rows of flaps grown together
//!   are one way the two-branched leg of a crab came about.
//! - **Water foot.** A blind tube blown up with water, hundreds of them,
//!   each with a sucker. Sea stars and urchins. It cannot carry weight in
//!   air, which is why nothing of this kind ever left the sea.
//! - **Arm.** Muscle against muscle, with no skeleton at all: an arm that
//!   bends anywhere. Squids and octopuses made theirs from a snail's foot;
//!   an elephant's trunk and a tail that grips are the same thing on a
//!   body that has bones elsewhere.

use glam::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Fold,
    Stump,
    Flap,
    WaterFoot,
    Arm,
}

/// Fingers. They are made in a limb that already has a wrist, inside the
/// blade of a fin, more than five at first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    pub fingers: u8,
    /// Bones in a finger.
    pub joints: u8,
    /// Its length against the whole limb's.
    pub long: f32,
    /// From free fingers, 0, to one blade, 1.
    pub web: f32,
    /// How many fingers stand against the rest, so that the hand closes
    /// like tongs: none; one, a thumb; two, as a koala has; or half of
    /// them, as a chameleon's and a parrot's foot are split.
    pub against: u8,
    /// A knob of the wrist grown out into a false thumb, as a panda's.
    pub spur: bool,
    pub claw: Option<Claw>,
}

/// What a finger or a stump ends in, of horn. It is its own thing: narrow and
/// hooked it holds and tears, broad and blunt it is a nail or a hoof.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Claw {
    /// Against the limb's length.
    pub long: f32,
    /// From straight, 0, to a hook, 1.
    pub hook: f32,
    /// From a needle, 0, to a hoof, 1.
    pub broad: f32,
}

/// What a limb ends in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tip {
    Bare,
    /// A blade on so many rays.
    Rays(u8),
    Hand(Hand),
    Claw(Claw),
    /// Two fingers of the shaft itself that close on each other.
    Pincer,
    Sucker,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limb {
    pub way: Way,
    /// Pairs along the body.
    pub pairs: u8,
    /// Its length against the body's.
    pub long: f32,
    /// Its thickness against its length.
    pub stout: f32,
    /// Pieces that hinge on each other: 1 has no joint.
    pub pieces: u8,
    /// From soft, 0, to a hard skeleton, 1.
    pub stiff: f32,
    /// From sticking out sideways, 0, to standing under the body, 1.
    pub under: f32,
    /// 2: every limb has a second branch, as a gill over a leg.
    pub branches: u8,
    pub tip: Tip,
}

/// What a limb is good for, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Uses {
    /// Rowing or steering in open water.
    pub swim: f32,
    /// Moving over the floor under water, where water carries the weight.
    pub crawl: f32,
    /// Carrying the body in air.
    pub walk: f32,
    pub grasp: f32,
}

impl Limb {
    /// The simplest limb of each way: what it starts as.
    pub const fn first(way: Way) -> Self {
        let base = Limb {
            way,
            pairs: 1,
            long: 0.15,
            stout: 0.10,
            pieces: 1,
            stiff: 0.0,
            under: 0.0,
            branches: 1,
            tip: Tip::Bare,
        };
        match way {
            // A ridge of skin with a few rays in it.
            Way::Fold => Limb {
                tip: Tip::Rays(6),
                stout: 0.05,
                ..base
            },
            Way::Stump => Limb {
                pairs: 8,
                long: 0.10,
                stout: 0.30,
                under: 0.5,
                ..base
            },
            Way::Flap => Limb {
                pairs: 10,
                long: 0.12,
                tip: Tip::Rays(0),
                stout: 0.04,
                ..base
            },
            Way::WaterFoot => Limb {
                pairs: 30,
                long: 0.05,
                stout: 0.15,
                under: 1.0,
                tip: Tip::Sucker,
                ..base
            },
            Way::Arm => Limb {
                pairs: 4,
                long: 0.4,
                stout: 0.10,
                ..base
            },
        }
    }

    fn can_hinge(&self) -> bool {
        matches!(self.way, Way::Fold | Way::Stump) && self.stiff > 0.4
    }

    /// How much of its end is one blade, and on how many rods.
    fn blade(&self) -> (f32, f32) {
        match self.tip {
            Tip::Rays(n) => (1.0, f32::from(n)),
            Tip::Hand(h) => (
                h.web,
                f32::from(h.fingers) * (0.5 + 0.25 * f32::from(h.joints)).min(1.6),
            ),
            _ => (0.0, 0.0),
        }
    }

    pub fn uses(&self) -> Uses {
        let pairs = f32::from(self.pairs);
        let (web, rods) = self.blade();
        let jointed = (f32::from(self.pieces) - 1.0).min(3.0) / 3.0;
        // A blade pushes water by its area; it must not fold.
        let hold = (rods / 8.0)
            .min(1.0)
            .max(self.stiff)
            .max(if self.way == Way::Flap { 0.5 } else { 0.0 });
        let many = (pairs / 6.0).min(1.0).sqrt();
        let swim = (web
            * self.long
            * (0.3 + 0.7 * hold)
            * 3.2
            * (0.5 + 0.5 * many)
            * (1.0 - 0.5 * self.under))
            .min(1.0);
        // On the floor a body weighs little: holding on and stepping count.
        let claw_grip = |c: Claw| 0.5 + 0.4 * c.hook * (1.0 - 0.5 * c.broad);
        let grip = match self.tip {
            Tip::Sucker => 1.0,
            Tip::Pincer => 0.7,
            Tip::Claw(c) => claw_grip(c),
            // Fingers bend to the ground, even inside a web.
            Tip::Hand(h) => h.claw.map_or(
                0.42 + 0.2 * (1.0 - h.web) * (f32::from(h.fingers) / 5.0).min(1.0),
                claw_grip,
            ),
            Tip::Rays(_) | Tip::Bare => 0.3,
        };
        let reach = (self.long * 4.0).min(1.0);
        // Something hard inside lets a limb push off the ground.
        let push = match self.way {
            Way::Fold | Way::Stump | Way::Flap => 0.55 + 0.45 * self.stiff,
            _ => 1.0,
        };
        let crawl = (grip
            * push
            * (0.35 + 0.65 * many)
            * (0.4 + 0.6 * reach)
            * (0.5 + 0.5 * (self.stout * 4.0).min(1.0)))
        .min(1.0);
        // In air the limb is a column and a lever. A tube of water buckles;
        // muscle alone sags.
        let column = match self.way {
            Way::WaterFoot => 0.05,
            Way::Arm => 0.15,
            _ => self.stiff,
        };
        let foot = match self.tip {
            // Thin rays buckle under a load.
            Tip::Rays(_) => 0.3,
            // A broad claw is a hoof: it stands well.
            Tip::Hand(h) => (1.0 - 0.6 * h.web) * (1.0 + 0.15 * h.claw.map_or(0.0, |c| c.broad)),
            Tip::Claw(c) => 1.0 + 0.15 * c.broad,
            _ => 1.0,
        };
        let walk = (column
            * (0.25 + 0.75 * jointed)
            * (0.35 + 0.65 * self.under)
            * foot
            * (self.stout * 5.0).min(1.0)
            * (0.4 + 0.6 * reach))
            .min(1.0);
        let hand = match self.tip {
            Tip::Pincer => 0.9,
            Tip::Sucker => 0.6,
            Tip::Hand(h) => {
                let fine = 0.25
                    + 0.2 * f32::from(h.joints.min(3)) / 3.0
                    + 0.3 * jointed
                    + match h.against {
                        0 => 0.0,
                        // One against the rest pinches finely; more against
                        // more clamps hard and less finely.
                        1 => 0.25,
                        _ => 0.18,
                    }
                    + if h.spur { 0.12 } else { 0.0 }
                    // Long, many-jointed fingers hook on without any thumb.
                    + if h.long > 0.4 && h.joints >= 3 { 0.08 } else { 0.0 };
                // A hoof holds nothing.
                (1.0 - h.web)
                    * (f32::from(h.fingers) / 5.0).min(1.0)
                    * fine
                    * (1.0 - 0.7 * h.claw.map_or(0.0, |c| c.broad))
            }
            Tip::Claw(c) => 0.3 * c.hook,
            _ => 0.0,
        };
        // An arm that bends anywhere wraps what it holds.
        let wraps = if self.way == Way::Arm {
            (0.5 + 0.5 * reach) * if self.tip == Tip::Sucker { 1.0 } else { 0.6 }
        } else {
            0.0
        };
        Uses {
            swim,
            crawl,
            walk,
            grasp: hand.max(wraps),
        }
    }

    /// What it costs to build and to drag along.
    pub fn cost(&self) -> f32 {
        let (web, _) = self.blade();
        let one = self.long
            * (self.stout + 0.15 * web)
            * (1.0 + 2.0 * self.stiff)
            * f32::from(self.branches);
        let end = match self.tip {
            Tip::Hand(h) => {
                0.003 * f32::from(h.fingers) * (1.0 + 0.3 * f32::from(h.joints))
                    + h.claw.map_or(0.0, |c| 0.03 * c.long)
            }
            Tip::Rays(n) => 0.003 * f32::from(n),
            Tip::Claw(c) => 0.03 * c.long,
            _ => 0.0,
        };
        0.9 * one * f32::from(self.pairs).sqrt() + 0.01 * f32::from(self.pieces) + end
    }

    /// In words.
    pub fn describe(&self) -> String {
        let (web, _) = self.blade();
        let what = match (self.way, self.tip) {
            (Way::Fold, Tip::Rays(_)) if self.stout < 0.12 => "ray fins",
            (Way::Fold, Tip::Rays(_)) if self.pieces >= 2 => "jointed lobe fins",
            (Way::Fold, Tip::Rays(_)) => "lobe fins",
            (Way::Fold, _) if web > 0.6 => "flippers",
            (Way::Fold, _) if self.under > 0.6 => "legs",
            (Way::Fold, _) => "sprawling legs",
            (Way::Stump, _) if self.pieces >= 3 => "jointed legs",
            (Way::Stump, _) => "stump legs",
            (Way::Flap, _) => "rowing flaps",
            (Way::WaterFoot, _) => "water feet",
            (Way::Arm, _) => "arms",
        };
        let claw = |c: Claw| match c {
            c if c.broad > 0.65 => "hooves",
            c if c.broad > 0.4 => "nails",
            c if c.hook > 0.6 => "hooked claws",
            _ => "claws",
        };
        let end = match self.tip {
            Tip::Hand(h) => format!(
                ", {} {}fingers{}{}",
                h.fingers,
                if h.web > 0.6 { "webbed " } else { "" },
                match (h.against, h.spur) {
                    (0, false) => "",
                    (0, true) => ", a false thumb at the wrist",
                    (1, _) => ", one a thumb",
                    (2, _) => ", two against the rest",
                    _ => ", split like tongs",
                },
                h.claw.map_or(String::new(), |c| format!(", {}", claw(c)))
            ),
            Tip::Rays(n) if n > 0 => format!(" on {n} rays"),
            Tip::Claw(c) => format!(" with {}", claw(c)),
            Tip::Pincer => " with pincers".into(),
            Tip::Sucker => " with suckers".into(),
            _ => String::new(),
        };
        let two = if self.branches > 1 {
            ", two-branched"
        } else {
            ""
        };
        format!("{} pairs of {what}{end}{two}", self.pairs)
    }

    /// One limb as lines, for drawing and for the grower: from, to, and half
    /// its width there, in lengths of the body. It starts at the origin; x
    /// runs out from the body and y up. And the corners of its web. All of
    /// it straight and edged: bone, horn and stretched skin, nothing rounded.
    pub fn bones(&self) -> (Vec<(Vec2, Vec2, f32)>, Vec<Vec2>) {
        let mut lines = Vec::new();
        let mut web = Vec::new();
        // The share of its length that is shaft.
        let shaft = match self.tip {
            Tip::Rays(_) => {
                (0.15 + 0.3 * (self.stout * 4.0).min(1.0) + 0.1 * f32::from(self.pieces - 1))
                    .min(0.7)
            }
            Tip::Hand(h) => 1.0 - h.long.clamp(0.1, 0.6),
            _ => 1.0,
        };
        let pieces = usize::from(self.pieces.max(1));
        let mut at = Vec2::ZERO;
        let mut turn = -1.35 * self.under;
        let wide = 0.5 * self.stout * self.long;
        for k in 0..pieces {
            let share = (0.5f32).powi(k as i32) / (2.0 - (0.5f32).powi(pieces as i32 - 1));
            if k > 0 {
                turn += if k % 2 == 1 { -0.9 } else { 0.7 }
                    * (0.3 + 0.7 * self.under)
                    * if self.stiff > 0.4 { 1.0 } else { 0.3 };
            }
            let to = at + Vec2::from_angle(turn) * self.long * shaft * share;
            lines.push((at, to, wide * (1.0 - 0.25 * k as f32).max(0.3)));
            at = to;
        }
        let rest = self.long * (1.0 - shaft);
        let thin = (wide * 0.22).max(0.004 * self.long);
        let horn = |lines: &mut Vec<(Vec2, Vec2, f32)>, from: Vec2, way: f32, c: Claw, by: f32| {
            let long = self.long * c.long * by;
            let mid = from + Vec2::from_angle(way) * long * 0.6;
            lines.push((from, mid, thin * (0.6 + 2.2 * c.broad)));
            lines.push((
                mid,
                mid + Vec2::from_angle(way - 1.4 * c.hook) * long * 0.5,
                thin * (0.3 + 1.8 * c.broad),
            ));
        };
        match self.tip {
            Tip::Rays(n) => {
                web.push(at);
                for r in 0..usize::from(n) {
                    let t = if n > 1 {
                        r as f32 / f32::from(n - 1) - 0.5
                    } else {
                        0.0
                    };
                    let to = at + Vec2::from_angle(turn + t * 1.1) * rest * (1.0 - 0.5 * t * t);
                    lines.push((at, to, thin));
                    web.push(to);
                }
                if n == 0 {
                    // A flap has no rays: its edge is its frame.
                    for corner in [
                        at + Vec2::new(0.0, 0.35 * self.long),
                        at + Vec2::new(0.3 * self.long, -0.1 * self.long),
                        at + Vec2::new(0.0, -0.35 * self.long),
                    ] {
                        lines.push((at, corner, thin));
                        web.push(corner);
                    }
                }
            }
            Tip::Hand(h) => {
                web.push(at);
                let n = usize::from(h.fingers);
                let spread = 0.5 + 0.6 * h.web + 0.08 * n as f32;
                for f in 0..n {
                    let t = if n > 1 {
                        f as f32 / (n - 1) as f32 - 0.5
                    } else {
                        0.0
                    };
                    // A thumb stands away from the rest.
                    let apart = if f < usize::from(h.against) {
                        -0.9
                    } else {
                        0.0
                    };
                    let mut way = turn + t * spread + apart;
                    let mut from = at;
                    let joints = usize::from(h.joints.max(1));
                    for j in 0..joints {
                        let to = from
                            + Vec2::from_angle(way) * rest * (1.0 - 0.4 * t * t) / joints as f32;
                        lines.push((from, to, thin * (1.0 - 0.15 * j as f32).max(0.5)));
                        from = to;
                        // Free fingers curl; those in a blade lie straight.
                        way -= 0.25 * (1.0 - h.web);
                    }
                    if h.web > 0.3 {
                        web.push(from);
                    }
                    if let Some(c) = h.claw {
                        horn(&mut lines, from, way, c, 1.0);
                    }
                }
                if h.spur {
                    lines.push((
                        at,
                        at + Vec2::from_angle(turn - 1.2) * rest * 0.4,
                        thin * 1.6,
                    ));
                }
            }
            Tip::Claw(c) => {
                horn(&mut lines, at, turn - 0.3, c, 1.0);
                horn(&mut lines, at, turn + 0.4, c, 0.8);
            }
            Tip::Pincer => {
                for (way, bend) in [(-0.45, 0.5), (0.45, -0.5)] {
                    let mid = at + Vec2::from_angle(turn + way) * self.long * 0.12;
                    lines.push((at, mid, wide * 0.5));
                    lines.push((
                        mid,
                        mid + Vec2::from_angle(turn + way + bend * 2.0) * self.long * 0.10,
                        wide * 0.3,
                    ));
                }
            }
            Tip::Sucker => lines.push((
                at - Vec2::from_angle(turn + 1.57) * wide * 1.8,
                at + Vec2::from_angle(turn + 1.57) * wide * 1.8,
                wide * 0.5,
            )),
            Tip::Bare => {}
        }
        if self.branches > 1 {
            // The upper branch: a gill, a feathered blade.
            let up = Vec2::from_angle(0.5) * self.long * 0.6;
            lines.push((Vec2::ZERO, up, wide * 0.5));
            web.extend([Vec2::ZERO, up, up + Vec2::new(0.0, -0.3 * self.long)]);
        }
        (lines, web)
    }
}

fn claw_child(c: Claw, roll: &mut dyn FnMut() -> f32) -> Claw {
    let mut step = |v: f32, by: f32, low: f32| (v + (roll() - 0.5) * 2.0 * by).clamp(low, 1.0);
    Claw {
        long: step(c.long, 0.02, 0.03).min(0.4),
        hook: step(c.hook, 0.07, 0.0),
        broad: step(c.broad, 0.07, 0.0),
    }
}

const FIRST_CLAW: Claw = Claw {
    long: 0.06,
    hook: 0.3,
    broad: 0.25,
};

/// A child's limb. `roll` gives numbers from 0 to 1. The shaft changes, and
/// what it ends in changes by itself.
pub fn child(p: &Limb, roll: &mut dyn FnMut() -> f32) -> Limb {
    let mut c = *p;
    let mut slide = |v: f32, by: f32, low: f32, high: f32| {
        (v * ((roll() - 0.5) * 2.0 * by).exp()).clamp(low, high)
    };
    c.long = slide(
        c.long,
        0.12,
        0.02,
        if c.way == Way::Arm { 3.0 } else { 0.9 },
    );
    c.stout = slide(c.stout, 0.12, 0.02, 0.5);
    let mut step = |v: f32, by: f32| (v + (roll() - 0.5) * 2.0 * by).clamp(0.0, 1.0);
    // Water feet and arms have nothing hard in them, and never get it.
    if matches!(c.way, Way::Fold | Way::Stump | Way::Flap) {
        c.stiff = step(c.stiff, 0.07);
    }
    c.under = step(c.under, 0.07);
    // The shaft's counts jump.
    let lot = roll();
    if lot < 0.06 {
        // A joint: only where something hard can hinge. One at a time.
        if c.can_hinge() && c.pieces < 4 {
            c.pieces += 1;
        }
    } else if lot < 0.09 {
        c.pieces = (c.pieces - 1).max(1);
    } else if lot < 0.15 {
        // Pairs: what is repeated along a body is easily repeated once more
        // or once less. Limbs from a fold hang on girdles and come in few.
        let (least, most) = match c.way {
            Way::Fold => (1, 4),
            Way::Arm => (2, 45),
            Way::WaterFoot => (5, 200),
            _ => (3, 60),
        };
        let by = if c.pairs > 12 { 3 } else { 1 };
        c.pairs = if roll() < 0.5 {
            c.pairs.saturating_sub(by)
        } else {
            c.pairs.saturating_add(by)
        }
        .clamp(least, most);
    } else if lot < 0.16 && c.way == Way::Flap && c.stiff > 0.3 {
        // Two rows of flaps grow together into one row of two-branched legs.
        c.way = Way::Stump;
        c.branches = 2;
        c.tip = Tip::Bare;
    } else if lot < 0.17 && c.way == Way::Stump {
        c.branches = 3 - c.branches.clamp(1, 2);
    }
    // Joints outlast the hardness that made them, as the bones in a flipper
    // do; they go only when the limb turns soft altogether.
    if c.pieces >= 2 && c.stiff < 0.15 {
        c.pieces = 1;
    }
    // What it ends in.
    let lot = roll();
    c.tip = match c.tip {
        Tip::Rays(n) if c.way == Way::Fold => {
            if lot < 0.04 && c.pieces >= 3 {
                // Fingers: made beyond a wrist, inside the blade, where the
                // rays were. Six to eight of them at first.
                Tip::Hand(Hand {
                    fingers: 6 + (roll() * 2.99) as u8,
                    joints: 2,
                    long: 0.3,
                    web: 1.0,
                    against: 0,
                    spur: false,
                    claw: None,
                })
            } else if lot < 0.12 {
                Tip::Rays(if roll() < 0.5 {
                    n.saturating_sub(1).max(3)
                } else {
                    (n + 1).min(14)
                })
            } else {
                Tip::Rays(n)
            }
        }
        Tip::Hand(mut h) => {
            h.against = h.against.min(h.fingers / 2);
            h.web = (h.web + (roll() - 0.5) * 0.16).clamp(0.0, 1.0);
            h.long = (h.long * ((roll() - 0.5) * 0.2).exp()).clamp(0.1, 0.6);
            if lot < 0.03 {
                // Fingers are lost one at a time, and almost never regained.
                h.fingers = (h.fingers - 1).max(1);
            } else if lot < 0.035 {
                h.fingers = (h.fingers + 1).min(8);
            } else if lot < 0.07 {
                // More bones in a finger: far more in a flipper than a
                // walking hand could use.
                let most = if h.web > 0.7 { 9 } else { 4 };
                h.joints = if roll() < 0.5 {
                    h.joints.saturating_sub(1).max(1)
                } else {
                    (h.joints + 1).min(most)
                };
            } else if lot < 0.08 && h.fingers >= 3 && h.web < 0.3 {
                // Fingers turn to stand against the others, one at a time,
                // up to half the hand; or turn back.
                h.against = if roll() < 0.6 {
                    (h.against + 1).min(h.fingers / 2)
                } else {
                    h.against.saturating_sub(1)
                };
            } else if lot < 0.085 && c.pieces >= 3 {
                h.spur = !h.spur;
            } else if lot < 0.12 && h.claw.is_none() && h.web < 0.5 {
                h.claw = Some(FIRST_CLAW);
            } else if lot < 0.125 {
                h.claw = None;
            }
            h.claw = h.claw.map(|k| claw_child(k, roll));
            Tip::Hand(h)
        }
        Tip::Claw(k) if lot < 0.02 && c.way == Way::Stump && c.pieces >= 3 => {
            let _ = k;
            Tip::Pincer
        }
        Tip::Claw(k) => Tip::Claw(claw_child(k, roll)),
        Tip::Bare if lot < 0.05 && c.way == Way::Stump => Tip::Claw(FIRST_CLAW),
        Tip::Bare if lot < 0.05 && c.way == Way::Arm => Tip::Sucker,
        // Some squids have turned their suckers into hooks.
        Tip::Sucker if lot < 0.01 && c.way == Way::Arm => Tip::Claw(Claw {
            hook: 0.8,
            ..FIRST_CLAW
        }),
        Tip::Pincer if lot < 0.01 => Tip::Claw(FIRST_CLAW),
        other => other,
    };
    c
}

/// Where a fin sits that is no limb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    Back,
    Tail,
    Belly,
}

/// A fin on the middle line of a body. Its own thing: a body has them or
/// not, whatever its limbs are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fin {
    pub seat: Seat,
    pub rays: u8,
    /// Its length along the body, against the body's.
    pub long: f32,
    /// Its height against the body's length.
    pub high: f32,
    /// A tail's shape, from a round paddle, 0, to a crescent moon, 1.
    pub fork: f32,
    /// Rays turned into spines, at its front.
    pub spines: u8,
}

impl Fin {
    pub const fn first(seat: Seat) -> Self {
        Fin {
            seat,
            rays: 8,
            long: 0.3,
            high: 0.04,
            fork: 0.0,
            spines: 0,
        }
    }

    /// How well a tail drives a body: at a sprint and a turn, and at a long
    /// steady pace. A tall narrow crescent wastes least at a steady pace,
    /// and sharks, tunas, the fish-lizards of old and whales each came to
    /// it by themselves; a broad round tail shoves most water at once.
    pub fn drive(&self) -> (f32, f32) {
        let area = (self.long * self.high * 12.0).min(1.0);
        let slim = (self.high / self.long.max(0.02)).min(3.0) / 3.0;
        (
            area * (1.0 - 0.6 * self.fork),
            (0.3 + 0.7 * self.fork) * (0.3 + 0.7 * slim) * (0.4 + 0.6 * area),
        )
    }
}

pub fn fin_child(p: &Fin, roll: &mut dyn FnMut() -> f32) -> Fin {
    let mut c = *p;
    c.long = (c.long * ((roll() - 0.5) * 0.2).exp()).clamp(0.02, 0.9);
    c.high = (c.high * ((roll() - 0.5) * 0.2).exp()).clamp(0.01, 0.5);
    if c.seat == Seat::Tail {
        c.fork = (c.fork + (roll() - 0.5) * 0.12).clamp(0.0, 1.0);
    }
    let lot = roll();
    if lot < 0.06 {
        c.rays = c.rays.saturating_sub(1).max(2);
    } else if lot < 0.12 {
        c.rays = (c.rays + 1).min(60);
    } else if lot < 0.14 && c.seat != Seat::Tail {
        // A ray hardens into a spine, or a spine is lost.
        c.spines = if roll() < 0.6 {
            (c.spines + 1).min(c.rays)
        } else {
            c.spines.saturating_sub(1)
        };
    }
    c
}

/// Lets a limb descend where some uses count: of each kind's children the
/// one that earns most stays. For trying the model out; the lab has its own
/// selection. `weights`: swim, crawl, walk, grasp.
pub fn descend(
    from: &Limb,
    weights: [f32; 4],
    generations: usize,
    roll: &mut dyn FnMut() -> f32,
) -> Limb {
    let worth = |l: &Limb| {
        let u = l.uses();
        weights[0] * u.swim + weights[1] * u.crawl + weights[2] * u.walk + weights[3] * u.grasp
            - l.cost()
    };
    let mut now = *from;
    for _ in 0..generations {
        let mut best = now;
        for _ in 0..6 {
            let c = child(&now, roll);
            if worth(&c) > worth(&best) {
                best = c;
            }
        }
        now = best;
    }
    now
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::mix;

    fn dice(seed: u64) -> impl FnMut() -> f32 {
        let mut state = seed;
        move || {
            state = mix(state.wrapping_add(0x9e37_79b9_7f4a_7c15));
            (state >> 40) as f32 / (1u64 << 24) as f32
        }
    }

    /// A fin under selection for walking becomes a leg, in the order the
    /// rocks show: something hard, then joints, then fingers, which are made
    /// under a web and come free of it last. No step is skipped.
    #[test]
    fn fins_become_legs_in_order() {
        let (mut legs, mut many_fingered) = (0, 0);
        for seed in 0..40 {
            let mut roll = dice(seed);
            let mut l = Limb::first(Way::Fold);
            let (mut had_wrist, mut first_hand) = (false, None);
            // First the floor of the shallows, then the shore, then land.
            for round in 0..900 {
                let counts = match round {
                    0..200 => [0.3, 1.2, 0.0, 0.0],
                    200..500 => [0.0, 0.7, 1.2, 0.0],
                    _ => [0.0, 0.3, 2.0, 0.3],
                };
                let before = l;
                l = descend(&l, counts, 1, &mut roll);
                if l.pieces > before.pieces {
                    assert!(before.stiff > 0.4, "a joint in something soft: {before:?}");
                }
                had_wrist |= l.pieces >= 3;
                if let (Tip::Hand(h), Tip::Rays(_)) = (l.tip, before.tip) {
                    assert!(had_wrist && h.web == 1.0 && h.claw.is_none(), "{l:?}");
                    first_hand = Some(h.fingers);
                }
            }
            if seed < 4 {
                println!("{} (walk {:.2})", l.describe(), l.uses().walk);
            }
            legs += usize::from(l.uses().walk > 0.5);
            many_fingered += usize::from(first_hand.is_some_and(|n| n > 5));
        }
        println!("{legs} of 40 lines walk; {many_fingered} began with more than five fingers");
        assert!(legs >= 30);
    }

    /// Nothing leaps: a child is its parent with a little changed. And from
    /// fin to leg takes many kinds one after another, not a few.
    #[test]
    fn no_child_leaps_and_legs_take_long() {
        let mut roll = dice(3);
        let mut l = Limb::first(Way::Fold);
        let (mut kinds, mut walked_at) = (0, None);
        for round in 0..3000 {
            let counts = if round < 600 {
                [0.3, 1.2, 0.0, 0.0]
            } else {
                [0.0, 0.6, 1.6, 0.1]
            };
            let c = descend(&l, counts, 1, &mut roll);
            assert!(
                c.pieces.abs_diff(l.pieces) <= 1 || c.stiff < 0.15,
                "{l:?} -> {c:?}"
            );
            assert!((c.long / l.long).ln().abs() < 0.13 && (c.stiff - l.stiff).abs() < 0.08);
            if let (Tip::Hand(a), Tip::Hand(b)) = (l.tip, c.tip) {
                assert!(a.fingers.abs_diff(b.fingers) <= 1 && (a.web - b.web).abs() <= 0.081);
            }
            kinds += usize::from(c != l);
            l = c;
            if walked_at.is_none() && l.uses().walk > 0.5 {
                walked_at = Some(kinds);
            }
        }
        println!(
            "from the first fold to a leg that carries: {walked_at:?} kinds, one after another"
        );
        assert!(walked_at.is_some_and(|n| n > 40));
    }

    /// Water feet and arms never carry a body in air, whatever is selected;
    /// stump legs do. A leg sent back to sea becomes a blade again but keeps
    /// its fingers inside it: a flipper is no fin. And a tail under steady
    /// swimming becomes a crescent.
    #[test]
    fn each_way_has_its_limits() {
        let mut roll = dice(9);
        for (way, walks) in [
            (Way::WaterFoot, false),
            (Way::Arm, false),
            (Way::Stump, true),
            (Way::Flap, true),
        ] {
            let l = descend(&Limb::first(way), [0.0, 0.5, 2.0, 0.0], 900, &mut roll);
            println!("{way:?} -> {}: walk {:.2}", l.describe(), l.uses().walk);
            assert_eq!(l.uses().walk > 0.4, walks, "{l:?}");
        }
        let leg = descend(
            &Limb::first(Way::Fold),
            [0.0, 0.6, 1.6, 0.0],
            1500,
            &mut roll,
        );
        let flipper = descend(&leg, [2.0, 0.0, 0.0, 0.0], 900, &mut roll);
        println!("{} -> {}", leg.describe(), flipper.describe());
        let Tip::Hand(h) = flipper.tip else {
            panic!("{flipper:?}")
        };
        assert!(h.web > 0.6 && flipper.uses().swim > leg.uses().swim);
        let arm = descend(&Limb::first(Way::Arm), [0.2, 0.3, 0.0, 1.5], 400, &mut roll);
        assert!(arm.uses().grasp > 0.8 && arm.pieces == 1, "{arm:?}");
        let mut tail = Fin::first(Seat::Tail);
        for _ in 0..600 {
            let c = fin_child(&tail, &mut roll);
            if c.drive().1 - 0.3 * c.long * c.high > tail.drive().1 - 0.3 * tail.long * tail.high {
                tail = c;
            }
        }
        println!("a tail for the long haul: {tail:?}");
        assert!(tail.fork > 0.7);
    }
}
