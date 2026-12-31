//! What beasts build: the shapes.
//!
//! Hills of ants, mounds of termites, the heaps a mole throws up, combs of
//! wild bees, and nests: of reeds at the water, of sticks on a crag. None is
//! one shape: each is a piece in three forms, at its own size and turn, and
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

/// Combs of wild bees: lobes that hang side by side from where they are
/// fixed. The plant's foot is their lowest point; they are fixed at the top,
/// and their back is to the trunk.
fn combs(kind: &Kind, variant: usize, dice: &mut Dice) -> (Shape, Shape) {
    let many = 3 + variant;
    let mut full = Shape::wooden(kind);
    let mut simple = Shape::wooden(kind);
    for k in 0..many {
        let x = (k as f32 - 0.5 * (many - 1) as f32) * 0.16;
        // The middle ones hang lowest.
        let long = (1.0 - 0.9 * (x / 0.5).powi(2)) * dice.between(0.8, 1.0);
        let top = Vec3::new(x, 1.0, 0.12);
        let lobe = [
            (top, 0.05),
            (top - Vec3::Y * 0.3 * long, 0.11),
            (top - Vec3::Y * 0.7 * long, 0.09),
        ];
        full.limb(&lobe, 4);
        full.stem(lobe[2].0, top - Vec3::Y * long, (0.09, 0.0), 4, 0.0);
        if k % 2 == 0 {
            simple.stem(top, top - Vec3::Y * long, (0.11, 0.0), 4, 0.0);
        }
    }
    // (The lowest reaches the foot.)
    for shape in [&mut full, &mut simple] {
        let low = shape.corners.iter().map(|c| c.at[1]).fold(1.0, f32::min);
        for c in &mut shape.corners {
            c.at[1] = (c.at[1] - low) / (1.0 - low);
        }
    }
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
        Home::ReedNest | Home::StickNest => nest(kind, variant, dice),
        _ => dome(kind, variant, dice),
    }
}
