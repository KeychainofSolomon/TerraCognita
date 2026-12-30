//! Folds: what the pushes of the plates have made of the land's rock.
//!
//! `drift/grain.rs` has written down for the whole world which way each piece
//! of land was pushed together, how hard, and what of an older push another way
//! is left in it. Here that becomes folds: long waves in the rock that lie
//! across the push, side by side, each rising, running on for some tens of
//! kilometres and dying out while the next takes over. All that hangs on them
//! asks this one place: the ridges of ranges, the bands of hard rock that come
//! up in them, and the cracks that open along and across them.

use crate::field::Field;
use crate::noise::gradient;
use crate::seed::{Subsystem, derive};
use crate::terrain::Planet;
use glam::DVec3;
use std::f64::consts::TAU;

/// What the atlas says of how the land of a place was pushed. Each with its slope.
#[derive(Clone, Copy, Debug)]
pub struct Grain {
    /// Kilometres across the folds of the last push, and the metres of rock
    /// that it piled up.
    pub across: Field,
    pub folded: Field,
    /// The same of a push once before, another way.
    pub once: Field,
    pub crossed: Field,
    /// Million years since rock was last piled up here.
    pub rest: f64,
    /// From 0 to 1: how much of the land lies under sheets of old lava.
    pub traps: Field,
}

/// Kilometres from fold to fold: of the last push and of the one before.
const APART: [f64; 2] = [12.5, 19.0];

/// The folds of a place.
#[derive(Clone, Copy, Debug)]
pub struct Folds {
    /// From 0 to 1: how much of the land's shape is theirs.
    pub much: Field,
    /// From 0 in the troughs to 1 on the crests, sharp above and wide below.
    pub ridge: Field,
    /// From -1 to 1, evenly: how the beds rise and sink.
    pub beds: Field,
}

impl Folds {
    const NONE: Self = Self {
        much: Field {
            value: 0.0,
            slope: DVec3::ZERO,
        },
        ridge: Field {
            value: 0.5,
            slope: DVec3::ZERO,
        },
        beds: Field {
            value: 0.0,
            slope: DVec3::ZERO,
        },
    };
}

/// The cosine of so many turns.
fn wave(turns: Field) -> Field {
    let (s, c) = (libm::sin(TAU * turns.value), libm::cos(TAU * turns.value));
    Field {
        value: c,
        slope: turns.slope * (-TAU * s),
    }
}

/// How much of the folds is worth working out for a push of so many metres.
fn strong(folded: Field) -> Field {
    folded.smoothstep(350.0, 2600.0)
}

impl Planet {
    /// How the land of a place was pushed; nothing on a moon.
    pub fn grain(&self, direction: DVec3) -> Option<Grain> {
        self.atlas().map(|a| a.grain(direction))
    }

    /// The folds of a place, from what the atlas says of it.
    pub(crate) fn folds(&self, direction: DVec3, grain: &Grain) -> Folds {
        // (What lies under sheets of lava does not show.)
        let bare = grain.traps * -1.0 + 1.0;
        let last = self.set_of_folds(direction, 0, grain.across, strong(grain.folded) * bare);
        let first = strong(grain.crossed) * bare * 0.7;
        let first = self.set_of_folds(direction, 1, grain.once, first);
        match (last, first) {
            (None, None) => Folds::NONE,
            (Some(one), None) | (None, Some(one)) => one,
            // Folded twice: domes and basins where the two cross.
            (Some(a), Some(b)) => {
                let all = a.much + b.much * (a.much * -1.0 + 1.0);
                let share = b.much.value / (a.much.value + b.much.value);
                let mixed = |a: Field, b: Field| a * (1.0 - share) + b * share;
                Folds {
                    much: all,
                    ridge: mixed(a.ridge, b.ridge),
                    beds: mixed(a.beds, b.beds),
                }
            }
        }
    }

    /// The way of the last push at a place, along the ground, and from 0 to 1
    /// how much all that breaks or stands there keeps to it; and the kilometres
    /// across the folds.
    pub(crate) fn push(&self, direction: DVec3) -> Option<(DVec3, f64, Field)> {
        let grain = self.grain(direction)?;
        let sure = grain.across.slope.length() * 1000.0 / self.radius;
        let much = strong(grain.folded).value * crate::plates::smooth(0.10, 0.42, sure);
        let way = grain
            .across
            .slope
            .reject_from(direction)
            .normalize_or_zero();
        Some((way, much, grain.across))
    }

    /// From 1 where mountains rise now to 0 where they rose long ago or never.
    pub(crate) fn youth(&self, direction: DVec3) -> f64 {
        self.grain(direction)
            .map_or(0.0, |g| libm::exp(-g.rest / 60.0))
    }

    fn set_of_folds(
        &self,
        direction: DVec3,
        set: usize,
        across: Field,
        much: Field,
    ) -> Option<Folds> {
        if much.value < 0.01 {
            return None;
        }
        // Where pushes from two sides met, the way across them is not sure,
        // and there are no folds to speak of.
        let sure = across.slope.length() * 1000.0 / self.radius;
        let sure = crate::plates::smooth(0.10, 0.42, sure);
        if sure <= 0.0 {
            return None;
        }
        let noise = |km: f64, k: u64| {
            let often = self.radius / (km * 1000.0);
            let seed = derive(self.seed, Subsystem::Folds, 10 * set as u64 + k);
            let mut n = gradient(direction * often, seed);
            n.slope *= often;
            n
        };
        // They swing a little, and each dies out somewhere: there its
        // neighbours are half a fold out of step.
        let turns = across * (1.0 / APART[set]) + noise(74.0, 0) * 1.1 + noise(21.0, 1) * 0.24;
        let runs = noise(52.0, 2).smoothstep(-0.42, 0.10) * 0.75 + 0.25;
        let (one, two) = (wave(turns), wave(turns * 2.0 + noise(33.0, 3) * 0.9 + 0.3));
        let beds = one * 0.8 + two * 0.2;
        let up = (one * 0.62 + two * 0.38) * runs * 0.5 + 0.5;
        Some(Folds {
            much: much * sure,
            // (Sharp above: what was soft in the troughs is gone.)
            ridge: up * up * 0.75 + up * 0.25,
            beds: beds * (runs * 0.6 + 0.4),
        })
    }
}
