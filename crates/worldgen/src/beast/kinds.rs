//! Every beast there is, and the one gate by which any of them is made: for
//! the pull of the world it lives in. Its makers are not to be had otherwise,
//! so none can be forgotten.
//!
//! A body of one shape bears less the larger it is, and less the more it is
//! pulled: what it weighs goes by the cube of its size, what holds it up by
//! the square. Half of that is met by its size and half by its limbs. Where
//! half as much pulls, a beast is a quarter larger and its limbs are a fifth
//! thinner for it, and its bones bear just what they bear here:
//!
//! - size: the cube root of (Earth's pull / its own);
//! - limbs, for that size: the cube root of (its own / Earth's).

use super::roc::Moment;
use super::wings::Wings;
use super::{Beast, Paint, Part, Skin};
use crate::gravity::{EARTH, Pull};
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Horned,
    Upright,
    Squatter,
    Rollback,
    /// The same, shut to a ball.
    Rolled,
    Roc,
    /// The same, on the wing.
    RocAloft,
    BogHorse,
    Silverleap,
}

impl Kind {
    pub const ALL: [Self; 9] = [
        Self::Horned,
        Self::Upright,
        Self::Squatter,
        Self::Rollback,
        Self::Rolled,
        Self::Roc,
        Self::RocAloft,
        Self::BogHorse,
        Self::Silverleap,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Horned => "horned",
            Self::Upright => "upright",
            Self::Squatter => "squatter",
            Self::Rollback => "rollback",
            Self::Rolled => "rolled",
            Self::Roc => "roc",
            Self::RocAloft => "aloft",
            Self::BogHorse => "bog",
            Self::Silverleap => "silverleap",
        }
    }

    /// Its body: of few, large faces if `crunched`.
    pub fn grown(self, crunched: bool, pull: Pull) -> Beast {
        match self {
            Self::Horned => Beast::horned_monitor(crunched),
            Self::Upright => Beast::upright_monitor(crunched),
            Self::Squatter => Beast::cliff_squatter(crunched),
            Self::Rollback => Beast::rollback(crunched, false),
            Self::Rolled => Beast::rollback(crunched, true),
            Self::Roc => Beast::roc(crunched, Moment::Stands).grounded(),
            Self::RocAloft => Beast::roc(crunched, Moment::Flies(Wings::STILL)),
            Self::BogHorse => Beast::bog_horse(crunched),
            Self::Silverleap => Beast::silverleap(crunched),
        }
        .under(pull)
    }

    /// Whether it stands on the ground, as it is shown.
    pub fn stands(self) -> bool {
        self != Self::RocAloft
    }

    /// The roc at any moment: its faces are those of [`Kind::Roc`] at all
    /// times, and so is its skin.
    pub fn roc_at(crunched: bool, pull: Pull, moment: Moment) -> Beast {
        Beast::roc(crunched, moment).under(pull)
    }

    /// Its body with its skin painted on.
    pub fn painted(self, beast: &Beast) -> Skin {
        let (side, plates) = match self {
            Self::Horned => (512, 0.120),
            Self::Upright => (256, 0.050),
            Self::Squatter => (256, 0.048),
            Self::Rollback | Self::Rolled => (256, 0.046),
            Self::Roc | Self::RocAloft => (512, 0.064),
            Self::BogHorse => (256, 0.056),
            Self::Silverleap => (256, 0.056),
        };
        // The roc is painted with its wings spread, where all of it is seen.
        let spread = matches!(self, Self::Roc | Self::RocAloft)
            .then(|| Beast::roc(beast.crunched, Moment::Flies(Wings::STILL)));
        let beast = spread.as_ref().unwrap_or(beast);
        let marks = (self == Self::Horned).then(|| Beast::horned_marks(1));
        beast.painted(Paint {
            clean: 0.0,
            side,
            plates,
            marks: marks
                .as_deref()
                .map(|m| (m, Vec3::new(0.012, 0.009, 0.007))),
        })
    }
}

/// How large a beast is where so much pulls, and how thick its limbs are for
/// that size, against what they are on Earth.
pub fn built_for(pull: Pull) -> (f32, f32) {
    let less = (EARTH / pull.get().max(0.05)).cbrt() as f32;
    (less.clamp(0.6, 2.2), (1.0 / less).clamp(0.45, 1.7))
}

impl Beast {
    /// The same beast, born where so much pulls.
    pub(super) fn under(mut self, pull: Pull) -> Self {
        let (size, stout) = built_for(pull);
        if (size - 1.0).abs() < 1.0e-4 {
            return self;
        }
        for c in &mut self.corners {
            // Off the middle of the limb that it is the skin of.
            let nearest = self
                .solid
                .iter()
                .map(|r| (r, r.nearest(c.at)))
                .min_by(|a, b| {
                    let off = |v: &(Vec3, f32)| v.0.distance(c.at) - v.1;
                    off(&a.1).total_cmp(&off(&b.1))
                });
            if let Some((rod, (on, _))) = nearest
                && matches!(rod.part, Part::Limb(_))
            {
                c.at = on + (c.at - on) * stout;
            }
        }
        for r in &mut self.solid {
            if matches!(r.part, Part::Limb(_)) {
                r.half = r.half.map(|h| h * stout);
            }
        }
        let stood = self.corners.iter().map(|c| c.at.y).fold(f32::MAX, f32::min) < 0.10;
        self = self.sized(size);
        // What stood still stands; what flies is left where it is.
        if stood { self.grounded() } else { self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How tall it stands, and how thick its thinnest limb is for that.
    fn measured(b: &Beast) -> (f32, f32) {
        let high = b.corners.iter().map(|c| c.at.y).fold(f32::MIN, f32::max);
        let thin = b
            .solid
            .iter()
            .filter(|r| r.part != Part::Trunk)
            .map(|r| r.half[0].max(r.half[1]))
            .fold(f32::MAX, f32::min);
        (high, thin / high)
    }

    #[test]
    fn every_kind_is_built_for_the_pull_of_its_world() {
        for kind in Kind::ALL {
            let [moon, home, heavy] =
                [1.6, EARTH, 2.0 * EARTH].map(|g| measured(&kind.grown(true, Pull(g))));
            assert!(moon.0 > home.0 * 1.3 && home.0 > heavy.0 * 1.1, "{kind:?}");
            if home.1 < 1.0 {
                assert!(moon.1 < home.1 && home.1 < heavy.1, "{kind:?}");
            }
        }
    }

    /// What its limbs bear, for how thick they are, is the same everywhere.
    #[test]
    fn its_bones_bear_no_more_elsewhere() {
        for g in [3.7, EARTH, 14.0] {
            let (size, stout) = built_for(Pull(g));
            let weight = f64::from(size).powi(3) * g / EARTH;
            let bone = (f64::from(size) * f64::from(stout)).powi(2);
            assert!((weight / bone - 1.0).abs() < 1.0e-3, "{g}");
        }
    }
}
