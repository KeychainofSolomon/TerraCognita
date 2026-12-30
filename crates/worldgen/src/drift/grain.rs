//! The grain of the land: which way it was pushed together.
//!
//! Where plates press on each other the rock is folded, and the folds lie
//! across the push: long ridges, all one way, as in the Appalachians, the
//! Zagros or the Jura. Every push is written down in the rock that it
//! folded and goes with it, also the ones from before the one continent
//! broke. Where rock is folded again another way much later, the first
//! folds are kept beside the new ones, which then cross them.
//!
//! What the terrain needs is a number whose lines run along the folds: the
//! kilometres from fold to fold. It is worked out here, once for a world:
//! the number that grows as nearly as can be by one kilometre for each that
//! one goes the way of the push. Its slope, anywhere, is the way of the push;
//! waves in it are folds that bend with their range and never meet a seam.

use super::KM;
use super::grid::{COUNT, Grid};
use glam::DVec3;

/// A push, as it is kept in the rock of a plate: its way in the plate's own
/// frame, as long as the metres that it piled up.
pub type Kept = [i16; 3];

pub fn keep(v: DVec3) -> Kept {
    v.to_array()
        .map(|x| x.round().clamp(-32_000.0, 32_000.0) as i16)
}

pub fn of(kept: Kept) -> DVec3 {
    DVec3::from_array(kept.map(f64::from))
}

/// Metres of rock piled up from which on a fold is worth remembering.
const COUNTS: f64 = 400.0;
/// Million years of rest after which a new push makes new folds.
const RESTED: f32 = 25.0;
/// How nearly the same way (as a cosine) goes on with the folds there are.
const SAME: f64 = 0.80;

/// Writes down a push. `rested` is how long ago the last one was.
pub fn write(last: &mut Kept, first: &mut Kept, push: DVec3, rested: f32) {
    let old = of(*last);
    let (much, along) = (old.length(), old.dot(push));
    if much > COUNTS && rested > RESTED && along.abs() < SAME * much * push.length() {
        if much > 0.5 * of(*first).length() {
            *first = *last;
        }
        *last = keep(push);
        return;
    }
    // (Folds do not know from which of two sides they were pushed.)
    *last = keep(if along < 0.0 { old - push } else { old + push });
}

/// The kilometres across the folds, and the metres that were piled up in them.
pub fn across(pushes: &[DVec3]) -> (Vec<f32>, Vec<f32>) {
    let grid = Grid::get();
    let much: Vec<f32> = pushes.iter().map(|p| p.length() as f32).collect();
    // Evened out first: rock is piled up here and there by chance.
    let mut ways = [0, 1, 2].map(|k| pushes.iter().map(|p| p[k] as f32).collect::<Vec<f32>>());
    for w in &mut ways {
        grid.even_out(w, 4);
    }
    let way = |c: usize| {
        let v = DVec3::new(ways[0][c].into(), ways[1][c].into(), ways[2][c].into());
        let v = v - grid.at[c] * v.dot(grid.at[c]);
        let long = v.length();
        // How sure it is of its way.
        (v / long.max(1.0), (long / 600.0).min(1.0))
    };
    let ways: Vec<(DVec3, f64)> = (0..COUNT).map(way).collect();
    // From each cell to each beside it: how much more it should be there,
    // and how much that counts.
    let steps: Vec<[(f64, f64); 4]> = (0..COUNT)
        .map(|c| {
            grid.beside[c].map(|o| {
                let (a, b) = (ways[c], ways[o as usize]);
                let by = (grid.at[o as usize] - grid.at[c]) * KM;
                let (p, q) = (a.0.dot(by) * a.1, b.0.dot(by) * b.1);
                let sure = a.1 + b.1;
                ((p + q) / sure.max(1.0e-6), 0.003 + sure * sure)
            })
        })
        .collect();
    let mut lies = vec![0.0f64; COUNT];
    for round in 0..240 {
        let turn = if round < 200 { 1.8 } else { 1.0 };
        for c in 0..COUNT {
            let (mut sum, mut all) = (0.0, 0.0);
            for (o, (more, counts)) in grid.beside[c].iter().zip(steps[c]) {
                sum += counts * (lies[*o as usize] - more);
                all += counts;
            }
            lies[c] += turn * (sum / all - lies[c]);
        }
    }
    (lies.iter().map(|l| *l as f32).collect(), much)
}
