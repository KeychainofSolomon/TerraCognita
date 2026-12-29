//! Rifts: where a continent is pulled apart, and where it once was.
//!
//! How wide a rift is follows from how long and how fast it has been pulled.
//! Two plates part fastest far from the point they turn about and not at all
//! near it, so a rift is wide at one end and runs out at the other, as a zip
//! does. How it looks goes by how far it is open:
//!
//! - at first a shallow trough between low shoulders;
//! - then a deep valley with a flat floor, steep walls and high shoulders,
//!   where lava comes up (East Africa);
//! - at last a floor so thin that it lies under the sea (the Red Sea).
//!
//! No rift runs in one line. It is a row of basins, some hundreds of
//! kilometres long each, set off against one another; and each has its high
//! wall on one side, now on this one, now on that.
//!
//! Many give up before the sea comes in. What stays is a long low way through
//! the land, half filled with what washed in.
//!
//! Numbers with sources: `docs/research/how-plates-move.md`.

use crate::noise;
use crate::plates::{bump, smooth};
use glam::DVec3;

/// Kilometres that a continent can be pulled apart before the sea floor
/// tears open between the halves.
const WIDEST: f64 = 150.0;
/// The share of that which the youngest rift has behind it.
const YOUNGEST: f64 = 0.15;
/// Kilometres that a basin lies to one side of the edge or the other.
const SET_OFF: f64 = 26.0;
/// Metres that the higher shoulder stands over the land.
const SHOULDER: f64 = 1400.0;
/// Metres that the warm ground under a rift lifts the land around it, and the
/// kilometres to where that ends.
const SWELL: (f64, f64) = (550.0, 420.0);
/// Kilometres over which a shoulder sinks back to the land behind it.
const BEHIND: f64 = 150.0;
/// Kilometres that the wall between floor and shoulder takes.
const WALL: f64 = 16.0;

/// What a rift adds to a place.
#[derive(Clone, Copy, Debug, Default)]
pub struct Torn {
    /// Metres.
    pub height: f64,
    /// From 0 to 1: how much of a shoulder it is.
    pub shoulder: f64,
    /// From 0 to 1: how readily lava comes up.
    pub lava: f64,
}

/// Kilometres that two plates have parted at a place. `began`, from 0 to 1,
/// is how much of its life as a rift the edge has behind it where it opens
/// fastest; both speeds in metres per year.
pub fn opened(began: f64, here: f64, fastest: f64) -> f64 {
    let share = (here / fastest.max(1e-9)).clamp(0.0, 1.0);
    WIDEST * (YOUNGEST + (1.0 - YOUNGEST) * began) * share
}

/// The basin that a stretch of an edge belongs to, from -1 to 1. It passes
/// through 0 where one basin ends and the next, on the other side, begins:
/// at once for the floor, slowly (`ease`) for the land beside it.
fn basin(foot: DVec3, ease: f64, seed: u64) -> f64 {
    let n = noise::value(foot * 24.0, seed ^ 41);
    smooth(-ease, ease, n) * 2.0 - 1.0
}

/// What a living rift does to a place. `foot`: the point of the plates' edge
/// nearest to it, so that all that lies beside one stretch goes with it.
/// `across`: kilometres from that edge, above zero on one plate and below it
/// on the other.
pub fn living(foot: DVec3, across: f64, open: f64, seed: u64) -> Torn {
    let side = basin(foot, 0.10, seed);
    let off = across - SET_OFF * side - 7.0 * noise::value(foot * 95.0, seed ^ 42);
    // Floor and shoulders come with the pulling, the depth in three steps.
    let depth = smooth(0.0, 12.0, open)
        * (300.0 + 800.0 * smooth(10.0, 55.0, open) + 700.0 * smooth(75.0, 125.0, open));
    let up = SHOULDER * smooth(4.0, 50.0, open) * (1.0 - 0.4 * smooth(85.0, 140.0, open));
    let half = 14.0 + 0.42 * open;
    // Where two basins meet the floor is higher: a bridge of land.
    let whole = 0.45 + 0.55 * side.abs();
    let high = 0.62 + 0.38 * basin(foot, 0.45, seed) * off.signum() * smooth(0.0, half, off.abs());
    let past = off.abs() - half;
    let wall = smooth(-WALL, 0.0, past);
    let shoulder = wall * high * bump(past.max(0.0), 0.0, BEHIND);
    Torn {
        height: SWELL.0 * smooth(6.0, 45.0, open) * bump(across, 0.0, SWELL.1) + up * shoulder
            - depth * whole * (1.0 - wall),
        shoulder: shoulder * smooth(4.0, 50.0, open),
        lava: smooth(8.0, 40.0, open) * bump(off, 0.0, half + 60.0),
    }
}

/// What is left of a rift that gave up, `away` kilometres from its middle.
/// `width` from 0 to 1.
pub fn dead(away: f64, width: f64) -> f64 {
    let half = 25.0 + 40.0 * width;
    140.0 * bump(away - half, 30.0, 70.0) - 330.0 * bump(away, 0.0, half + 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rift_opens_like_a_zip() {
        let widths: Vec<f64> = (0..=10)
            .map(|i| opened(0.5, 0.004 * f64::from(i), 0.04))
            .collect();
        assert_eq!(widths[0], 0.0);
        assert!(widths.windows(2).all(|w| w[1] > w[0]));
        assert!(widths[10] <= WIDEST);
        // An older one is wider at the same speed.
        assert!(opened(0.9, 0.02, 0.04) > opened(0.1, 0.02, 0.04));
    }

    #[test]
    fn a_rift_that_has_not_opened_does_nothing_and_none_reaches_far() {
        let p = DVec3::new(0.6, 0.0, 0.8);
        for i in -100..=100 {
            let across = f64::from(i) * 5.0;
            let shut = living(p, across, 0.0, 7);
            assert!(shut.height.abs() < 1e-9 && shut.lava == 0.0, "{shut:?}");
            for open in [10.0, 60.0, WIDEST] {
                let here = living(p, across, open, 7);
                assert!(here.height.abs() < 2000.0, "{here:?}");
                if across.abs() > SWELL.1 {
                    assert_eq!(here.height, 0.0);
                }
            }
        }
    }
}
