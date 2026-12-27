//! Water under the ground.
//!
//! Some of the rain sinks in. It fills the pores of the rock up to a level,
//! the water table, and creeps from where that stands high to where it
//! stands low, for thousands of years, until it comes out: into a river, a
//! lake or the sea. So rain that fell on far mountains stands under a
//! desert where it never rains.
//!
//! Worked out once for the world, on the cells of the sand's ledger
//! (`sands.rs`). In each cell what comes in, from above and from its
//! neighbours, goes out again; and nowhere does it stand higher than the
//! lowest ground, for there it runs out. (Flow after Darcy, in a sheet, after
//! Dupuit: the steeper the table and the more open the rock, the more flows.)
//!
//! What it leaves out: that the table rises and falls with the years, and
//! water shut in between two tight layers.

use crate::rock::Kind;

/// Square metres a year that pass a metre's width of rock for each metre in
/// a metre that the table falls: sandstone some hundreds of metres thick.
const PASSES: f64 = 1.1e5;
/// Metres of rain a year where the climate's rain is one, and the share of
/// it that sinks past the roots. Below a certain rain none does: what little
/// falls is drunk or dries before it is deep.
const RAINS: f64 = 2.5;
const SINKS: f64 = 0.12;
const NONE_BELOW: f64 = 0.16;

/// How freely water passes a rock, against sandstone.
pub fn passes(kind: Kind) -> f64 {
    match kind {
        Kind::Sandstone => 1.0,
        Kind::Limestone => 1.6,
        Kind::Basalt => 0.4,
        Kind::Mudstone => 0.08,
        Kind::Granite => 0.04,
    }
}

/// Metres over the sea at which water stands in limestone that has caves in
/// it, `far` metres from the lowest ground near by. Open ways carry it off as
/// a drain does: it stands hardly higher than the valley it comes out in, a
/// few metres in a kilometre. So the deepest caves there are lie in wet
/// mountains with deep valleys beside them, and not where water stands high.
pub fn in_open_rock(lowest: f64, far: f64) -> f64 {
    lowest.max(0.0) + 0.006 * far
}

/// A cell of the ground.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ground {
    /// Metres above the sea on the whole; and of the lowest places in it,
    /// where water comes out. Below nought it is sea.
    pub height: f64,
    pub lowest: f64,
    /// The climate's rain, from 0 to 1, and how freely its rock lets water
    /// pass.
    pub rain: f64,
    pub passes: f64,
    pub beside: [u32; 4],
}

/// How high the water table stands in each cell, in metres above the sea.
/// `wide`: metres across a cell.
///
/// Water creeps by its weight: the harder the world pulls the sooner it runs
/// off, and the lower it stands.
pub fn table(cells: &[Ground], wide: f64, pull: crate::gravity::Pull) -> Vec<f64> {
    let top = |c: &Ground| {
        if c.height < 0.0 {
            0.0
        } else {
            c.lowest.max(0.0)
        }
    };
    let mut stands: Vec<f64> = cells.iter().map(top).collect();
    let sinks: Vec<f64> = cells
        .iter()
        .map(|c| {
            let rain = (c.rain - NONE_BELOW).max(0.0);
            RAINS * SINKS * rain * rain * wide * wide / (PASSES * pull.against_earth())
        })
        .collect();
    for _ in 0..1500 {
        let mut most = 0.0f64;
        for (k, c) in cells.iter().enumerate() {
            if c.height < 0.0 {
                continue;
            }
            let (mut sum, mut all) = (sinks[k], 0.0);
            for n in c.beside {
                let n = n as usize;
                // Of two rocks in a row the tighter one decides.
                let other = if cells[n].height < 0.0 {
                    c.passes
                } else {
                    cells[n].passes
                };
                let both = 2.0 * c.passes * other / (c.passes + other).max(1.0e-9);
                sum += both * stands[n];
                all += both;
            }
            let level = (sum / all.max(1.0e-9)).min(top(c));
            let next = stands[k] + 1.6 * (level - stands[k]);
            let next = next.min(top(c));
            most = most.max((next - stands[k]).abs());
            stands[k] = next;
        }
        if most < 0.05 {
            break;
        }
    }
    stands
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A strip of land between two seas: hills with rain on the left, dry
    /// land of one height on the right.
    fn strip(rain: f64) -> Vec<Ground> {
        let n = 40usize;
        (0..n)
            .map(|k| {
                let sea = k == 0 || k == n - 1;
                Ground {
                    height: if sea { -100.0 } else { 300.0 },
                    lowest: if sea { -100.0 } else { 260.0 },
                    rain: if k < 12 { rain } else { 0.02 },
                    passes: 1.0,
                    beside: [k.saturating_sub(1), (k + 1).min(n - 1), k, k].map(|i| i as u32),
                }
            })
            .collect()
    }

    #[test]
    fn rain_on_hills_stands_under_the_dry_land_beside_them() {
        let (wet, dry) = (
            table(&strip(0.7), 40_000.0, crate::gravity::Pull::EARTH),
            table(&strip(0.02), 40_000.0, crate::gravity::Pull::EARTH),
        );
        println!(
            "{:.0} m and {:.0} m; without the hills' rain {:.0} m",
            wet[6], wet[20], dry[20]
        );
        // Full where it rains, and falling from there towards the far sea.
        assert!((wet[6] - 260.0).abs() < 1.0);
        assert!(wet[14] > wet[20] && wet[20] > wet[30] && wet[30] > 0.0);
        assert!(wet[20] > dry[20] + 30.0);
        // Nowhere over the lowest ground.
        assert!(wet.iter().all(|h| *h <= 260.0));
    }
}
