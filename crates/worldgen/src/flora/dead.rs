//! Dead wood: the pieces that falls, tangles and stumps are put together of.
//!
//! No two fallen trees are alike, so none is one shape. A wood's dead wood is
//! a handful of pieces, each of a state of decay and each in three forms
//! (lying flat, propped on something, bowed or broken another way), and what
//! lies at a place is several of them laid together by `deadwood.rs`: a
//! trunk with the stump it broke from, limbs across it, a second trunk over
//! the first. Every piece comes at its own length and its own turn.
//!
//! **Decay,** from the day it fell:
//! - *fresh:* bark, stubs of limbs that prop it off the ground, twigs still on;
//! - *mossed:* settled, the stubs gone short, moss over its upper side;
//! - *crumbling:* broken into lengths with gaps between, sunk in and flattened;
//! - *a mound:* of a stump only the heap is left, under moss.
//!
//! And a trunk or a standing stem may be *hollow*: the heart rots first. Where
//! a fire went through, what is left is *charred*: black stems that stand
//! for years, and black trunks.
//!
//! All of it is wood to touch (`trunks.rs`), stiff, and one can stand on what
//! is thick enough (`deadwood.rs`).

use super::{Dead, Dice, Kind, PROPPED, Picture, Shape};
use glam::Vec3;
use std::f32::consts::TAU;

/// Moss, darker and lighter.
const MOSS: [[f32; 3]; 2] = [[0.034, 0.072, 0.020], [0.050, 0.100, 0.028]];
/// The inside of rotten wood, and the earth a root plate tore out.
const HEART: [f32; 3] = [0.030, 0.024, 0.018];
const EARTH: [f32; 3] = [0.060, 0.045, 0.032];

/// How far a lying piece has gone.
struct Decay {
    /// Of its upper side, how much is under moss.
    moss: f32,
    /// How high its middle lies, in its own thickness: 1 on the ground.
    rests: f32,
    /// How much of its height is left.
    flat: f32,
    stubs: usize,
    twigs: bool,
}

impl Decay {
    fn of(dead: Dead) -> Self {
        match dead {
            Dead::Mossed | Dead::Great | Dead::MossedBranch => Self {
                moss: 0.62,
                rests: 0.62,
                flat: 0.94,
                stubs: 2,
                twigs: false,
            },
            Dead::Crumbling => Self {
                moss: 0.85,
                rests: 0.34,
                flat: 0.62,
                stubs: 0,
                twigs: false,
            },
            Dead::Hollow => Self {
                moss: 0.45,
                rests: 0.70,
                flat: 0.90,
                stubs: 1,
                twigs: false,
            },
            Dead::CharredTrunk => Self {
                moss: 0.0,
                rests: 0.80,
                flat: 1.0,
                stubs: 2,
                twigs: false,
            },
            _ => Self {
                moss: 0.0,
                rests: 0.92,
                flat: 1.0,
                stubs: 4,
                twigs: true,
            },
        }
    }
}

/// How much a piece is lifted, in its own lengths, against what the drawing
/// code sinks every plant into uneven ground (`plant_point` in planet.wgsl).
fn lift(kind: &Kind) -> f32 {
    (0.25 / (kind.tallest * 0.7)).min(0.06)
}

impl Shape {
    /// A limb with moss on its upper side, pressed flat by so much. The moss
    /// ends raggedly: ring by ring it reaches further round or less far.
    fn mossy(&mut self, places: &[(Vec3, f32)], sides: u16, moss: f32, flat: f32, dice: &mut Dice) {
        let first = self.corners.len();
        self.limb(places, sides);
        let ring = usize::from(sides) + 1;
        for (k, (middle, thick)) in places.iter().enumerate() {
            let reaches = moss + dice.between(-0.22, 0.22);
            let green = MOSS[usize::from(dice.roll() < 0.5)];
            for corner in &mut self.corners[first + k * ring..first + (k + 1) * ring] {
                let over = (corner.at[1] - middle.y) / thick.max(1.0e-6);
                corner.at[1] = middle.y + (corner.at[1] - middle.y) * flat;
                if moss > 0.0 && over > 1.0 - 2.0 * reaches {
                    corner.tint = green;
                }
            }
        }
    }

    /// A broken end: a short point of splinters.
    fn broken(&mut self, at: Vec3, out: Vec3, thick: f32, sides: u16, dice: &mut Dice) {
        let aside = out.any_orthonormal_vector() * thick * dice.between(-0.5, 0.5);
        self.stem(
            at,
            at + out * thick * dice.between(0.3, 1.1) + aside,
            (thick, 0.0),
            sides,
            0.0,
        );
    }

    /// A skin between two rings of corners that faces the axis they go round,
    /// or away from it.
    fn skin_between(&mut self, low: &[u16], high: &[u16], axis: (Vec3, Vec3), inward: bool) {
        let middle = (axis.0 + axis.1) * 0.5;
        for n in 0..low.len() - 1 {
            for [a, b, c] in [
                [low[n], low[n + 1], high[n + 1]],
                [low[n], high[n + 1], high[n]],
            ] {
                let at = |i: u16| Vec3::from(self.corners[usize::from(i)].at);
                let face = (at(a) + at(b) + at(c)) / 3.0;
                // (A point on the far side of what it is to face.)
                let behind = if inward {
                    face + (face - middle)
                } else {
                    middle
                };
                self.triangle(a, b, c, behind);
            }
        }
    }

    /// Scales and shifts a lying shape to be one unit long, from end to end.
    fn lie_one_unit_long(&mut self) {
        let ends = self.corners.iter().map(|c| c.at[0]);
        let (low, high) = (
            ends.clone().fold(f32::MAX, f32::min),
            ends.fold(f32::MIN, f32::max),
        );
        let (by, middle) = (1.0 / (high - low), 0.5 * (high + low));
        for c in &mut self.corners {
            c.at = [(c.at[0] - middle) * by, c.at[1] * by, c.at[2] * by];
        }
        for (at, thick) in self.deck.iter_mut().flatten() {
            *at = Vec3::new((at.x - middle) * by, at.y * by, at.z * by);
            *thick *= by;
        }
    }
}

/// The line that a lying piece follows: its middle and its thickness at so
/// many places from butt to top. The first form lies flat; the second is
/// propped at its top end, on whatever it fell across; the third at its butt.
fn lies(kind: &Kind, variant: usize, many: usize, dice: &mut Dice) -> Vec<(Vec3, f32)> {
    let thick = 0.5 / kind.slender;
    let decay = Decay::of(kind.dead);
    let thin = matches!(kind.dead, Dead::Branch | Dead::MossedBranch);
    let low = lift(kind) + thick * decay.rests;
    let props = !matches!(kind.dead, Dead::Crumbling | Dead::Hollow);
    let (butt, top) = match variant {
        1 if props => (low, low + PROPPED[0]),
        2 if props => (low + PROPPED[1], low),
        _ => (low, low),
    };
    // (A limb is crooked: it grew towards the light, round its neighbours.)
    let wanders = if thin { 0.045 } else { 0.7 * thick };
    let sag = dice.between(-0.5, 0.2) * if butt == top { thick * 0.3 } else { 0.03 };
    (0..many)
        .map(|k| {
            let t = k as f32 / (many - 1) as f32;
            let ends = if k == 0 || k == many - 1 { 0.0 } else { 1.0 };
            let humps = if thin {
                dice.between(0.0, 0.03) * ends
            } else {
                0.0
            };
            let at = Vec3::new(
                t - 0.5,
                butt + (top - butt) * t + sag * 4.0 * t * (1.0 - t) + humps,
                dice.between(-1.0, 1.0) * wanders * ends,
            );
            // Thickest at the butt; a limb thins faster than a trunk.
            let taper = 1.0 - if thin { 0.65 } else { 0.36 } * t;
            (at, thick * taper * dice.between(0.92, 1.08))
        })
        .collect()
}

/// A stub of a limb on a lying piece: up or aside, or down to the ground,
/// where it props the trunk.
fn stub(shape: &mut Shape, line: &[(Vec3, f32)], down: bool, dice: &mut Dice) {
    let k = 1 + (dice.roll() * (line.len() - 2) as f32) as usize;
    let (at, thick) = line[k.min(line.len() - 2)];
    let turn = dice.between(0.0, TAU);
    let way = if down {
        Vec3::new(dice.between(-0.4, 0.4), -1.0, dice.between(-0.7, 0.7))
    } else {
        Vec3::new(dice.between(-0.5, 0.5), turn.sin().abs() + 0.2, turn.cos())
    }
    .normalize();
    let long = if down {
        // (To the ground, and a hand into it.)
        (at.y + 0.004) / -way.y
    } else {
        thick * dice.between(1.4, 4.5)
    };
    shape.stem(
        at + way * thick * 0.5,
        at + way * long,
        (thick * dice.between(0.30, 0.45), 0.0),
        4,
        0.0,
    );
}

/// A trunk or a limb that lies, sound or under moss.
fn whole(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let decay = Decay::of(kind.dead);
    let thin = matches!(kind.dead, Dead::Branch | Dead::MossedBranch);
    let mut line = lies(kind, variant, if thin { 5 } else { 6 }, dice);
    let sides = if thin { 5 } else { 7 };
    if kind.dead == Dead::Great {
        // It went over with its roots: the butt flares into them.
        line[0].1 *= 1.45;
        line[1].1 *= 1.12;
    }
    let mut full = Shape::wooden(kind);
    full.mossy(&line, sides, decay.moss, decay.flat, dice);
    let (butt, top) = (line[0], line[line.len() - 1]);
    full.broken(top.0, Vec3::X, top.1, sides, dice);
    if kind.dead == Dead::Great {
        roots(&mut full, butt.0, butt.1, dice);
    } else {
        full.broken(butt.0, -Vec3::X, butt.1, sides, dice);
    }
    for k in 0..decay.stubs {
        // Two of a fresh one's stubs stand on the ground and carry it.
        stub(&mut full, &line, decay.twigs && k < 2, dice);
    }
    if thin {
        // A fork or two: what it was a limb for.
        for _ in 0..1 + usize::from(dice.roll() < 0.6) {
            let (at, thick) = line[2 + usize::from(dice.roll() < 0.5)];
            let way = Vec3::new(0.7, dice.between(0.0, 0.5), dice.between(-1.0, 1.0)).normalize();
            let end = at + way * dice.between(0.18, 0.34);
            full.mossy(
                &[
                    (at, thick * 0.7),
                    ((at + end) * 0.5 + Vec3::Y * thick, thick * 0.5),
                    (Vec3::new(end.x, end.y.max(lift(kind)), end.z), thick * 0.25),
                ],
                4,
                decay.moss,
                1.0,
                dice,
            );
        }
    }
    if decay.twigs {
        full.tint = kind.foliage;
        let at = line[line.len() - 2].0;
        full.card(
            at + Vec3::Y * top.1,
            Vec3::X * 0.32,
            Vec3::Z * top.1 * 5.0,
            Picture::Twiggy,
            3.0,
            dice,
        );
    }
    (full.deck, full.flat) = (vec![line.clone()], decay.flat);
    full.lie_one_unit_long();

    let mut simple = Shape::wooden(kind);
    let ends = [line[0], line[line.len() / 2], top];
    simple.mossy(&ends, 4, decay.moss, decay.flat, dice);
    // (What carries it, so that it does not hang in the air from afar.)
    let middle = ends[1].0;
    simple.stem(
        middle,
        Vec3::new(middle.x, -0.004, middle.z),
        (ends[1].1 * 0.5, 0.0),
        3,
        0.0,
    );
    simple.lie_one_unit_long();
    (full, simple)
}

/// The roots of a tree that went over, standing in the air round its butt,
/// with the earth that they tore out.
fn roots(shape: &mut Shape, at: Vec3, thick: f32, dice: &mut Dice) {
    let many = 6 + (dice.roll() * 3.0) as usize;
    for k in 0..many {
        let turn = TAU * (k as f32 + dice.between(-0.3, 0.3)) / many as f32;
        let out = Vec3::new(dice.between(-0.35, 0.05), turn.sin(), turn.cos()).normalize();
        let long = thick * dice.between(1.8, 3.4);
        // (None goes on under the ground.)
        let end = at + out * long;
        let end = Vec3::new(end.x, end.y.max(-0.004), end.z);
        shape.stem(
            at + out * thick * 0.6,
            end,
            (thick * dice.between(0.28, 0.42), 0.0),
            4,
            0.0,
        );
    }
    let bark = std::mem::replace(&mut shape.tint, EARTH);
    shape.stem(
        at + Vec3::X * thick * 0.2,
        at - Vec3::X * thick * 0.5,
        (thick * 1.5, 0.0),
        6,
        0.0,
    );
    shape.tint = bark;
}

/// A trunk far gone: lengths of it with gaps between, low and flat.
fn crumbling(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let decay = Decay::of(kind.dead);
    let line = lies(kind, 0, 7, dice);
    let mut full = Shape::wooden(kind);
    // Where it has come apart: once, twice, or it is only its ends.
    let lengths: &[(usize, usize)] = match variant {
        0 => &[(0, 3), (4, 6)],
        1 => &[(0, 2), (3, 4), (5, 6)],
        _ => &[(0, 4), (5, 6)],
    };
    for &(from, to) in lengths {
        // (Each length has settled its own way.)
        let dips = dice.between(-0.3, 0.1) * line[from].1;
        let piece: Vec<(Vec3, f32)> = (line[from..=to].iter())
            .map(|(at, thick)| (*at + Vec3::Y * dips, *thick))
            .collect();
        full.mossy(&piece, 6, decay.moss, decay.flat, dice);
        full.deck.push(piece.clone());
        let (a, b) = (piece[0], piece[piece.len() - 1]);
        let rot = std::mem::replace(&mut full.tint, HEART);
        full.broken(a.0, -Vec3::X, a.1 * decay.flat, 6, dice);
        full.broken(b.0, Vec3::X, b.1 * decay.flat, 6, dice);
        full.tint = rot;
    }
    full.flat = decay.flat;
    full.lie_one_unit_long();
    let mut simple = Shape::wooden(kind);
    simple.mossy(
        &[line[0], line[3], line[6]],
        4,
        decay.moss,
        decay.flat,
        dice,
    );
    simple.lie_one_unit_long();
    (full, simple)
}

/// A trunk whose heart has rotted out: a pipe that one can look through,
/// and that something can live in.
fn hollow(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let decay = Decay::of(kind.dead);
    let line = lies(kind, 0, 4, dice);
    const SIDES: u16 = 7;
    let mut full = Shape::wooden(kind);
    let first = full.corners.len();
    full.mossy(&line, SIDES, decay.moss, decay.flat, dice);
    let ring = usize::from(SIDES) + 1;
    // Its wall is a quarter of its thickness; thinner where it has gone
    // furthest, which is a different end on each.
    let wall = |k: usize| match (variant, k) {
        (1, 0) | (2, 3) => 0.86,
        _ => 0.74,
    };
    let outer: Vec<Vec<u16>> = (0..line.len())
        .map(|k| (0..ring).map(|n| (first + k * ring + n) as u16).collect())
        .collect();
    let bark = std::mem::replace(&mut full.tint, HEART);
    let inner: Vec<Vec<u16>> = (line.iter().enumerate())
        .map(|(k, (middle, _))| {
            (outer[k].iter())
                .map(|&o| {
                    let at = Vec3::from(full.corners[usize::from(o)].at);
                    let part = full.corners[usize::from(o)].part;
                    full.corner(*middle + (at - *middle) * wall(k), part)
                })
                .collect()
        })
        .collect();
    for k in 0..line.len() - 1 {
        full.skin_between(&inner[k], &inner[k + 1], (line[k].0, line[k + 1].0), true);
    }
    full.tint = bark;
    // Its ends: the rim between bark and heart.
    for (k, out) in [(0, -Vec3::X), (line.len() - 1, Vec3::X)] {
        let middle = line[k].0;
        full.skin_between(&outer[k], &inner[k], (middle - out, middle - out), false);
    }
    for _ in 0..decay.stubs {
        stub(&mut full, &line, false, dice);
    }
    (full.deck, full.flat) = (vec![line.clone()], decay.flat);
    full.lie_one_unit_long();
    let mut simple = Shape::wooden(kind);
    simple.mossy(&[line[0], line[3]], 5, decay.moss, decay.flat, dice);
    simple.lie_one_unit_long();
    (full, simple)
}

/// The roots of a tree that the wind laid over, with the earth in them: a
/// plate on its edge. Its measure is its width; the trunk lay along its
/// third axis.
fn plate(kind: &Kind, dice: &mut Dice) -> (Shape, Shape) {
    let mut full = Shape::wooden(kind);
    let heart = Vec3::new(0.0, 0.30, 0.0);
    let many = 9;
    for k in 0..many {
        // (More above than below: below they are still in the ground.)
        let turn = TAU * (k as f32 + dice.between(-0.3, 0.3)) / many as f32;
        let (x, y) = (turn.cos() * 0.5, turn.sin() * dice.between(0.38, 0.52));
        let end = heart + Vec3::new(x, y, dice.between(-0.10, 0.10));
        let end = Vec3::new(end.x, end.y.max(-0.01), end.z);
        full.stem(heart, end, (dice.between(0.045, 0.075), 0.0), 4, 0.0);
    }
    // Both ends of the widest reach out all the way.
    for x in [-0.5, 0.5] {
        full.stem(heart, Vec3::new(x, 0.04, 0.0), (0.06, 0.0), 4, 0.0);
    }
    let mut simple = full.clone();
    simple.triangles.truncate(3 * 44);
    let bark = std::mem::replace(&mut full.tint, EARTH);
    let clod = [
        (heart - Vec3::Z * 0.11, 0.10),
        (heart - Vec3::Z * 0.04, 0.34),
        (heart + Vec3::Z * 0.05, 0.30),
        (heart + Vec3::Z * 0.10, 0.08),
    ];
    full.limb(&clod, 7);
    simple.tint = EARTH;
    simple.limb(&[clod[1], clod[2]], 5);
    full.tint = bark;
    // The stump of its trunk, on the side it fell to.
    full.stem(
        heart + Vec3::Z * 0.08,
        heart + Vec3::new(0.0, -0.05, 0.32),
        (0.13, 0.11),
        6,
        0.0,
    );
    (full, simple)
}

/// The mouth of a hollow in a living trunk: dark within, and round it the lip
/// of bark that the tree has grown. It is set against the trunk by
/// `deadwood.rs`, its back in the wood. Its measure is its width.
fn niche(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let low = lift(kind);
    // Each is of its own height, and leans its own way.
    let tall = [1.5, 2.1, 1.1][variant % 3] * dice.between(0.9, 1.1);
    let leans = dice.between(-0.12, 0.12);
    let arch: Vec<Vec3> = (0..=6)
        .map(|k| {
            let turn = std::f32::consts::PI * k as f32 / 6.0;
            let high = turn.sin();
            Vec3::new(
                -0.5 * turn.cos() + leans * high,
                low + tall * high.powf(0.8),
                0.02,
            )
        })
        .collect();
    let mut full = Shape::wooden(kind);
    let lip: Vec<(Vec3, f32)> = arch.iter().map(|at| (*at, 0.07)).collect();
    full.limb(&lip, 4);
    let mut simple = full.clone();
    // The dark: from the lip back into the tree.
    full.tint = HEART;
    let part = full.skin.part(0.07);
    let heart = full.corner(Vec3::new(leans * 0.5, low + 0.45 * tall, -0.10), part);
    let rim: Vec<u16> = arch.iter().map(|at| full.corner(*at, part)).collect();
    for pair in rim.windows(2) {
        // (Seen from before the tree.)
        full.triangle(
            pair[0],
            pair[1],
            heart,
            Vec3::new(0.0, low + 0.4 * tall, -1.0),
        );
    }
    full.triangle(
        rim[0],
        rim[6],
        heart,
        Vec3::new(0.0, low + 0.4 * tall, -1.0),
    );
    full.lie_one_unit_long();
    simple.lie_one_unit_long();
    (full, simple)
}

/// What lies: the full shape and the simple one.
pub(super) fn lying(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    match kind.dead {
        Dead::Crumbling => crumbling(kind, variant, dice),
        Dead::Hollow => hollow(kind, variant, dice),
        Dead::RootPlate => plate(kind, dice),
        Dead::Niche => niche(kind, variant, dice),
        _ => whole(kind, variant, dice),
    }
}

/// A stem that still stands, broken off: a tall one with a torn top, or a
/// stump with its roots showing.
fn stump(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let thick = 0.5 / kind.slender;
    let tall = kind.slender > 3.0;
    let moss = if kind.dead == Dead::MossedStump {
        0.75
    } else {
        0.0
    };
    let leans = Vec3::new(dice.between(-1.0, 1.0), 0.0, dice.between(-1.0, 1.0))
        * if tall { 0.07 } else { 0.03 };
    let top = if tall { 0.86 } else { 0.78 };
    let line = [
        (Vec3::new(0.0, -0.10, 0.0), thick * 1.40),
        (leans * 0.1 + Vec3::Y * 0.10, thick * 1.08),
        (leans * 0.5 + Vec3::Y * 0.5 * top, thick),
        (
            leans + Vec3::Y * top,
            thick * if tall { 0.82 } else { 0.94 },
        ),
    ];
    const SIDES: u16 = 7;
    let mut full = Shape::wooden(kind);
    full.limb(&line, SIDES);
    // Where it broke: a low point, and splinters that stand above it.
    let bark = std::mem::replace(&mut full.tint, if moss > 0.0 { MOSS[1] } else { HEART });
    let (at, wide) = line[3];
    full.stem(at, at + Vec3::Y * 0.02, (wide, 0.0), SIDES, 0.0);
    full.tint = bark;
    for k in 0..2 + variant {
        let turn = TAU * (k as f32 + dice.roll()) / (2 + variant) as f32;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin()) * wide * 0.62;
        let high = if k == 0 {
            1.0
        } else {
            dice.between(0.90, 0.99)
        };
        full.stem(
            at + out - Vec3::Y * 0.03,
            Vec3::new(at.x + out.x * 1.1, high, at.z + out.z * 1.1),
            (wide * 0.40, 0.0),
            4,
            0.0,
        );
    }
    // Its roots, where they leave it.
    if moss > 0.0 {
        full.tint = MOSS[0];
    }
    for k in 0..if tall { 3 } else { 5 } {
        let turn = TAU * (k as f32 + dice.between(-0.3, 0.3)) / if tall { 3.0 } else { 5.0 };
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        full.stem(
            out * thick * 0.8 + Vec3::Y * 0.16,
            out * thick * dice.between(2.0, 3.0) - Vec3::Y * 0.02,
            (thick * 0.42, 0.0),
            4,
            0.0,
        );
    }
    full.tint = bark;
    if tall {
        for _ in 0..variant + 1 {
            let high = dice.between(0.35, 0.75);
            let turn = dice.between(0.0, TAU);
            let out = Vec3::new(turn.cos(), dice.between(0.1, 0.6), turn.sin()).normalize();
            let from = leans * high + Vec3::Y * high * top;
            full.stem(
                from + out * thick * 0.6,
                from + out * thick * dice.between(2.0, 4.5),
                (thick * 0.32, 0.0),
                4,
                0.0,
            );
        }
    }
    (full.deck, full.flat) = (vec![line.to_vec()], 1.0);
    let mut simple = Shape::wooden(kind);
    simple.limb(&[line[0], line[2], line[3]], 5);
    simple.stem(at, Vec3::new(at.x, 1.0, at.z), (wide, 0.0), 5, 0.0);
    (full, simple)
}

/// What is left of a stump after a lifetime: a heap under moss.
fn mound(kind: &Kind, dice: &mut Dice) -> (Shape, Shape) {
    let wide = 0.5 / kind.slender;
    let mut jog =
        |much: f32| Vec3::new(dice.between(-1.0, 1.0), 0.0, dice.between(-1.0, 1.0)) * much;
    let line = [
        (Vec3::new(0.0, -0.04, 0.0), wide),
        (jog(0.05) + Vec3::Y * 0.36, wide * 0.84),
        (jog(0.16) + Vec3::Y * 0.74, wide * 0.50),
    ];
    let mut full = Shape::wooden(kind);
    full.tint = MOSS[0];
    full.limb(&line, 7);
    full.tint = MOSS[1];
    let (at, thick) = line[2];
    full.stem(
        at,
        Vec3::new(at.x * 1.3, 1.0, at.z * 1.3),
        (thick, 0.0),
        7,
        0.0,
    );
    // What of the wood still looks out.
    full.tint = kind.bark;
    full.stem(
        line[1].0 + Vec3::X * line[1].1 * 0.6,
        line[1].0 + Vec3::new(line[1].1 * 1.15, 0.22, 0.05),
        (wide * 0.22, 0.0),
        4,
        0.0,
    );
    full.deck = vec![vec![line[0], line[1], line[2], (Vec3::Y * 0.9, wide * 0.2)]];
    full.flat = 1.0;
    let mut simple = Shape::wooden(kind);
    simple.tint = MOSS[0];
    simple.stem(line[0].0, Vec3::Y, (wide, 0.0), 6, 0.0);
    (full, simple)
}

/// A standing stem that is all shell: open down one side, where one can
/// step in, and torn at the top.
fn shell(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let thick = 0.5 / kind.slender;
    // Eight sides round; so many of them stand.
    const ROUND: usize = 8;
    let stands = [6, 5, 6][variant % 3];
    let levels = [-0.10f32, 0.30, 0.66, 0.92];
    let mut full = Shape::wooden(kind);
    let around = full.skin.around(thick);
    let part = full.skin.part(thick);
    let skin = |shape: &mut Shape, share: f32, tint: [f32; 3]| {
        shape.tint = tint;
        let rings: Vec<Vec<u16>> = (levels.iter().enumerate())
            .map(|(k, level)| {
                let wide = thick * [1.40, 1.05, 0.95, 0.88][k] * share;
                (0..=stands)
                    .map(|n| {
                        let turn = TAU * n as f32 / ROUND as f32;
                        // (Torn at the top: each side ends at its own height.)
                        let high = if k == 3 {
                            level + 0.08 * ((n * 5 + variant * 3) % 4) as f32 / 3.0
                        } else {
                            *level
                        };
                        let at = Vec3::new(turn.cos() * wide, high, turn.sin() * wide);
                        let corner = shape.corner(at, part);
                        let made = shape.corners.last_mut().expect("made just now");
                        made.on_card = [turn / TAU * around, high * 3.0];
                        corner
                    })
                    .collect()
            })
            .collect();
        rings
    };
    let outer = skin(&mut full, 1.0, kind.bark);
    let inner = skin(&mut full, 0.72, HEART);
    for k in 0..levels.len() - 1 {
        let axis = (Vec3::Y * levels[k], Vec3::Y * levels[k + 1]);
        full.skin_between(&outer[k], &outer[k + 1], axis, false);
        full.skin_between(&inner[k], &inner[k + 1], axis, true);
        // The two edges of the opening, from bark to heart.
        for n in [0, stands] {
            let jamb = [outer[k][n], outer[k + 1][n], inner[k + 1][n], inner[k][n]];
            let at = |i: u16| Vec3::from(full.corners[usize::from(i)].at);
            let within = (at(outer[k][stands / 2]) + at(inner[k][stands / 2])) * 0.5;
            full.triangle(jamb[0], jamb[1], jamb[2], within);
            full.triangle(jamb[0], jamb[2], jamb[3], within);
        }
    }
    // Its torn rim.
    let last = levels.len() - 1;
    full.skin_between(&outer[last], &inner[last], (Vec3::ZERO, Vec3::ZERO), false);
    full.tint = kind.bark;
    for k in 0..3 {
        let turn = TAU * (k as f32 * 2.0 + 0.5 + dice.between(-0.3, 0.3)) / ROUND as f32;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        full.stem(
            out * thick + Vec3::Y * 0.10,
            out * thick * dice.between(2.2, 3.2) - Vec3::Y * 0.02,
            (thick * 0.36, 0.0),
            4,
            0.0,
        );
    }
    let top = full.corners.iter().map(|c| c.at[1]).fold(0.0, f32::max);
    let mut simple = Shape::wooden(kind);
    simple.limb(
        &[
            (Vec3::Y * levels[0], thick * 1.4),
            (Vec3::Y * levels[1], thick),
            (Vec3::Y * top, thick * 0.88),
        ],
        6,
    );
    (full, simple)
}

/// What stands: the full shape and the simple one.
pub(super) fn standing(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    match kind.dead {
        Dead::Mound => mound(kind, dice),
        Dead::HollowSnag => shell(kind, variant, dice),
        _ => stump(kind, variant, dice),
    }
}
