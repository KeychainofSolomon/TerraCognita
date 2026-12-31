//! What beasts build: the shapes.
//!
//! Hills of ants, mounds of termites, the heaps a mole throws up, combs of
//! wild bees and the holes of those that live in trees, and nests: of reeds at
//! the water, of sticks on a crag. None is one shape: each is a piece in three forms, at its own size and turn, and
//! a place is several of them put together by `homes.rs`: a spire with its
//! turrets, a hill with its daughters, a run of heaps, a ledge of nests.
//!
//! All are stiff, and what is high enough stands in one's way; on a hill or
//! a mound one can stand (`trunks::Standing::floor`).

use super::{Dice, Home, Kind, Shape};
use glam::Vec3;
use std::f32::consts::TAU;

/// A heap that is round: so wide at so many heights, closed to a point.
/// Its middle wanders as it rises, by `leans`.
fn heap(shape: &mut Shape, rings: &[(f32, f32)], top: f32, leans: Vec3, sides: u16) {
    let line: Vec<(Vec3, f32)> = (rings.iter())
        .map(|&(high, wide)| (leans * high + Vec3::Y * high, wide))
        .collect();
    shape.limb(&line, sides);
    let (at, wide) = line[line.len() - 1];
    shape.stem(at, leans * top + Vec3::Y * top, (wide, 0.0), sides, 0.0);
    let mut deck = line;
    deck.push((leans * top + Vec3::Y * (top - 0.04), wide * 0.2));
    (shape.deck, shape.flat) = (vec![deck], 1.0);
}

fn lean(dice: &mut Dice, much: f32) -> Vec3 {
    Vec3::new(dice.between(-1.0, 1.0), 0.0, dice.between(-1.0, 1.0)) * much
}

/// A hill of ants: a dome of needles, steeper on the side of the sun.
fn ant_hill(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let wide = 0.5 / kind.slender;
    let steep: f32 = [1.0, 0.82, 1.15][variant % 3];
    let mut full = Shape::wooden(kind);
    let leans = lean(dice, 0.10);
    heap(
        &mut full,
        &[
            (-0.06, wide),
            (0.30, wide * 0.86 * steep.min(1.0)),
            (0.62, wide * 0.58 * steep),
            (0.86, wide * 0.28 * steep),
        ],
        1.0,
        leans,
        7,
    );
    let mut simple = Shape::wooden(kind);
    simple.stem(Vec3::Y * -0.06, Vec3::Y, (wide, 0.0), 6, 0.0);
    (full, simple)
}

/// A spire of termites: fluted, with ribs that end in points of their own.
fn spire(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let wide = 0.5 / kind.slender;
    let leans = lean(dice, 0.06);
    let mut full = Shape::wooden(kind);
    heap(
        &mut full,
        &[
            (-0.05, wide * 1.25),
            (0.18, wide),
            (0.45, wide * dice.between(0.72, 0.9)),
            (0.72, wide * dice.between(0.42, 0.6)),
            (0.88, wide * 0.3),
        ],
        1.0,
        leans,
        6,
    );
    // Its ribs: each a buttress with a point; one form has a second top.
    let ribs = 3 + variant;
    for k in 0..ribs {
        let turn = TAU * (k as f32 + dice.between(-0.25, 0.25)) / ribs as f32;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let high = if variant == 1 && k == 0 {
            0.93
        } else {
            dice.between(0.35, 0.78)
        };
        full.limb(
            &[
                (out * wide * 1.15 - Vec3::Y * 0.04, wide * 0.42),
                (out * wide * 0.85 + Vec3::Y * 0.5 * high, wide * 0.34),
                (out * wide * 0.6 + Vec3::Y * high * 0.9, wide * 0.2),
            ],
            4,
        );
        full.stem(
            out * wide * 0.6 + Vec3::Y * high * 0.9,
            out * wide * 0.55 + Vec3::Y * high,
            (wide * 0.2, 0.0),
            4,
            0.0,
        );
    }
    let mut simple = Shape::wooden(kind);
    simple.limb(
        &[
            (Vec3::Y * -0.05, wide * 1.25),
            (leans * 0.6 + Vec3::Y * 0.6, wide * 0.6),
        ],
        5,
    );
    simple.stem(
        leans * 0.6 + Vec3::Y * 0.6,
        leans + Vec3::Y,
        (wide * 0.6, 0.0),
        5,
        0.0,
    );
    (full, simple)
}

/// A low round mound: of termites where it is wet, and what a mole throws up.
fn dome(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let wide = 0.5 / kind.slender;
    let squat = [1.0, 0.9, 1.08][variant % 3];
    let mut full = Shape::wooden(kind);
    let sides = if kind.home == Home::MoleHill { 5 } else { 7 };
    heap(
        &mut full,
        &[
            (-0.08, wide),
            (0.40, wide * 0.80 * squat),
            (0.78, wide * 0.42 * squat),
        ],
        1.0,
        lean(dice, 0.12),
        sides,
    );
    let simple = full.clone();
    (full, simple)
}

/// How steeply the limb climbs that each form of a comb is made for, as metres
/// up to the metre along. A plant is turned but never tilted, so a comb has to
/// be built askew to hang along a limb that slopes.
const SLOPES: [f32; 3] = [0.10, 0.36, 0.68];
/// How deep a comb hangs, for half its width: wider than it is deep.
const DEEP: f32 = 1.15;

/// How far the edge of a comb hangs below its limb, at a place from one end
/// (-1) to the other (1): round, and fullest a little towards its lower end.
fn hangs(u: f32, slope: f32) -> f32 {
    let u = (u + 0.35 * slope * (1.0 - u * u)).clamp(-1.0, 1.0);
    DEEP * (1.0 - u.abs().powf(2.3)).max(0.0).powf(0.55)
}

/// Where a comb is fixed, in its own heights.
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    /// How steeply its upper edge climbs, along its own first way.
    pub slope: f32,
    /// Half the length of that edge, along the ground.
    pub half: f32,
    /// How high over its lowest point the middle of that edge is.
    pub high: f32,
}

/// That of each form.
pub fn hold(variant: usize) -> Hold {
    let slope = SLOPES[variant % 3];
    let low = (0..=40)
        .map(|k| {
            let u = k as f32 / 20.0 - 1.0;
            slope * u - hangs(u, slope)
        })
        .fold(0.0, f32::min);
    let whole = slope - low;
    Hold {
        slope,
        half: 1.0 / whole,
        high: -low / whole,
    }
}

/// The comb of bees that build in the open: one slab, edge up under a limb and
/// along it, round below, and covered with bees on both sides, so that hardly
/// any wax is seen. Its upper edge lies in the middle of the limb. The plant's
/// foot is its lowest point.
fn combs(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let hold = hold(variant);
    let slab = |across: usize, down: usize, dice: &mut Dice| {
        let mut shape = Shape::wooden(kind);
        let part = shape.skin.part(0.05);
        let bees = shape.tint;
        // Where the honey is, at the upper end, the bees sit thinner.
        let bare = [0.55, 0.25, 0.40][variant % 3];
        let place = |i: usize, j: usize, side: f32| {
            // (Closer together at the ends, where the edge turns up.)
            let u = -(std::f32::consts::PI * i as f32 / across as f32).cos();
            let v = j as f32 / down as f32;
            let thick = 0.095 * (1.0 - v.powi(4)).max(0.0).sqrt() * (1.0 - 0.75 * u.powi(6));
            let high = hold.high + hold.half * (hold.slope * u - hangs(u, hold.slope) * v);
            (
                u,
                v,
                Vec3::new(hold.half * u, high, side * thick * hold.half),
            )
        };
        let mut rows = Vec::new();
        for side in [1.0f32, -1.0] {
            let first = shape.corners.len() as u16;
            for i in 0..=across {
                for j in 0..=down {
                    let (u, v, at) = place(i, j, side);
                    let wax = (bare * (1.6 * (u - 0.35)).clamp(0.0, 1.0) * (1.0 - v)).min(0.6);
                    let speck = dice.between(0.75, 1.3);
                    shape.tint = std::array::from_fn(|c| {
                        bees[c] * speck * (1.0 - wax) + [0.42, 0.30, 0.13][c] * wax
                    });
                    shape.corner(at, part);
                }
            }
            rows.push(first);
        }
        let n = (down + 1) as u16;
        for (first, side) in rows.into_iter().zip([1.0f32, -1.0]) {
            for i in 0..across as u16 {
                for j in 0..down as u16 {
                    let a = first + i * n + j;
                    let inside = Vec3::from(shape.corners[usize::from(a)].at) - Vec3::Z * side;
                    shape.triangle(a, a + n, a + n + 1, inside);
                    shape.triangle(a, a + n + 1, a + 1, inside);
                }
            }
        }
        // (A coarse edge misses the lowest point by a little.)
        let low = shape.corners.iter().map(|c| c.at[1]).fold(1.0, f32::min);
        for c in &mut shape.corners {
            c.at[1] = 1.0 - (1.0 - c.at[1]) / (1.0 - low);
        }
        shape
    };
    (slab(10, 5, dice), slab(5, 2, dice))
}

/// The way in to bees that live in a hollow tree: a small dark hole in the
/// bark, its rim swollen where the tree grew over it, and bare wood about it,
/// worn smooth. Its back is to the trunk.
fn bee_hole(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    // A knot hole, round; a slit; one that leans.
    let (wide, tall, leans) =
        [(0.17, 0.21, 0.0), (0.08, 0.34, 0.03), (0.13, 0.25, 0.13)][variant % 3];
    let middle = Vec3::Y * 0.5;
    // (With the bare wood about it, it is one unit tall.)
    let size = 0.5 / (tall + 0.15);
    let around = |k: usize, grown: f32, out: f32| {
        let turn = TAU * k as f32 / 8.0;
        let (s, c) = turn.sin_cos();
        middle + Vec3::new((wide + grown) * c + leans * s, (tall + grown) * s, out) * size
    };
    let mut full = Shape::wooden(kind);
    let part = full.skin.part(0.05);
    let mut odd: Vec<f32> = (0..8).map(|_| dice.between(0.7, 1.25)).collect();
    (odd[2], odd[6]) = (1.0, 1.0);
    // From the bark, up over the rim, and down into the dark.
    let rings: Vec<Vec<u16>> = [
        (0.15, -0.09, 0.55),
        (0.08, 0.045, 1.0),
        (0.0, 0.035, 0.75),
        (-0.02, -0.01, 0.0),
    ]
    .iter()
    .map(|&(grown, out, light)| {
        (0..8)
            .map(|k| {
                full.tint = if light > 0.0 {
                    kind.bark.map(|c| c * light)
                } else {
                    [0.012, 0.008, 0.006]
                };
                full.corner(around(k, grown * odd[k], out), part)
            })
            .collect()
    })
    .collect();
    let within = middle - Vec3::Z * 0.6;
    for pair in rings.windows(2) {
        for k in 0..8 {
            let next = (k + 1) % 8;
            full.triangle(pair[0][k], pair[0][next], pair[1][next], within);
            full.triangle(pair[0][k], pair[1][next], pair[1][k], within);
        }
    }
    let heart = full.corner(middle - Vec3::Z * 0.01, part);
    let last = &rings[3];
    for k in 0..8 {
        full.triangle(last[k], last[(k + 1) % 8], heart, within);
    }
    let simple = full.clone();
    (full, simple)
}

/// A nest: a heap with a cup in its top, of reeds at the water or of sticks
/// on a rock, with what sticks out of it; and eggs in it, or none.
fn nest(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let wide = 0.5 / kind.slender;
    let sticks = kind.home == Home::StickNest;
    let mut full = Shape::wooden(kind);
    let line = [
        (Vec3::Y * -0.10, wide * 0.80),
        (Vec3::Y * 0.35, wide),
        (Vec3::Y * 0.80, wide * 0.92),
        (Vec3::Y * 0.98, wide * 0.70),
    ];
    full.limb(&line, 8);
    // The cup: from its rim down to its floor.
    full.stem(Vec3::Y * 0.98, Vec3::Y * 0.62, (wide * 0.70, 0.0), 8, 0.0);
    (full.deck, full.flat) = (vec![line[..3].to_vec()], 1.0);
    // What sticks out: more and longer on a nest of sticks.
    let many = if sticks { 7 + 2 * variant } else { 3 + variant };
    for _ in 0..many {
        let turn = dice.between(0.0, TAU);
        let out = Vec3::new(turn.cos(), dice.between(-0.1, 0.5), turn.sin()).normalize();
        let from = Vec3::Y * dice.between(0.3, 0.9) + out * wide * 0.8;
        let long = wide
            * if sticks {
                dice.between(0.4, 0.9)
            } else {
                dice.between(0.2, 0.5)
            };
        full.stem(from, from + out * long, (0.035, 0.0), 3, 0.0);
    }
    // Eggs: pale, two or three; one form is empty.
    if variant != 2 {
        let straw = std::mem::replace(&mut full.tint, [0.62, 0.60, 0.52]);
        for k in 0..2 + variant {
            let turn = TAU * k as f32 / 3.0 + dice.between(0.0, 1.0);
            let at = Vec3::new(turn.cos() * wide * 0.2, 0.72, turn.sin() * wide * 0.2);
            full.limb(
                &[
                    (at, 0.01),
                    (at + Vec3::Y * 0.07, wide * 0.11),
                    (at + Vec3::Y * 0.16, 0.01),
                ],
                5,
            );
        }
        full.tint = straw;
    }
    let mut simple = Shape::wooden(kind);
    simple.limb(&[line[0], line[1], (Vec3::Y, wide * 0.8)], 6);
    (full, simple)
}

/// What a beast built: the full shape and the simple one.
pub(super) fn built(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    match kind.home {
        Home::AntHill => ant_hill(kind, variant, dice),
        Home::Spire | Home::Turret => spire(kind, variant, dice),
        Home::Combs => combs(kind, variant, dice),
        Home::BeeHole => bee_hole(kind, variant, dice),
        Home::ReedNest | Home::StickNest => nest(kind, variant, dice),
        _ => dome(kind, variant, dice),
    }
}
