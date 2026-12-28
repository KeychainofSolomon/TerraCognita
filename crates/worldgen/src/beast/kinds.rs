//! Every form a beast can be shown in, and the one gate by which any of them
//! is made: for the pull of the world it lives in.
//!
//! Which animals there are is told in `acts.rs`: those that walk the world on
//! bones of their own. To them come the two that have none yet, the horned
//! beast and the roc, and what is a form of one and no animal of its own: the
//! rollback shut to a ball, the roc on the wing.
//!
//! A body of one shape bears less the larger it is, and less the more it is
//! pulled: what it weighs goes by the cube of its size, what holds it up by
//! the square. Half of that is met by its size and half by its limbs. Where
//! half as much pulls, a beast is a quarter larger and its limbs are a fifth
//! thinner for it, and its bones bear just what they bear here:
//!
//! - size: the cube root of (Earth's pull / its own);
//! - limbs, for that size: the cube root of (its own / Earth's).

use super::acts::Kind;
use super::body::Part;
use super::roc::Moment;
use super::wings::Wings;
use super::{Beast, Paint, Skin};
use crate::gravity::{EARTH, Pull};
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Of(Kind),
    Horned,
    /// The rollback, shut to a ball.
    Rolled,
    Roc,
    /// The same, on the wing.
    RocAloft,
}

impl Shape {
    /// All that are drawn with few faces: people have more, and a rule of
    /// their own.
    pub const ALL: [Self; 14] = [
        Self::Horned,
        Self::Of(Kind::BurrowLeopard),
        Self::Of(Kind::CrocLeaper),
        Self::Of(Kind::Cragwing),
        Self::Of(Kind::CliffSquatter),
        Self::Of(Kind::Rollback),
        Self::Rolled,
        Self::Of(Kind::Condor),
        Self::Of(Kind::BogHorse),
        Self::Of(Kind::Silverleap),
        Self::Of(Kind::LizardMan),
        Self::Of(Kind::LizardWoman),
        Self::Roc,
        Self::RocAloft,
    ];
    /// Those that have a solid body of rods. The others have the flesh on
    /// their bones for it (`frame.rs`, `bump.rs`).
    pub const SOLID: [Self; 9] = [
        Self::Horned,
        Self::Of(Kind::CliffSquatter),
        Self::Of(Kind::Rollback),
        Self::Rolled,
        Self::Of(Kind::Condor),
        Self::Of(Kind::BogHorse),
        Self::Of(Kind::Silverleap),
        Self::Roc,
        Self::RocAloft,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Horned => "horned",
            Self::Rolled => "rolled",
            Self::Roc => "roc",
            Self::RocAloft => "aloft",
            Self::Of(kind) => match kind {
                Kind::BurrowLeopard => "leopard",
                Kind::CrocLeaper => "leaper",
                Kind::Cragwing => "cragwing",
                Kind::CliffSquatter => "squatter",
                Kind::Rollback => "rollback",
                Kind::Condor => "condor",
                Kind::BogHorse => "bog",
                Kind::Silverleap => "silverleap",
                Kind::LizardMan => "lizard-man",
                Kind::LizardWoman => "lizard-woman",
                Kind::Man => "man",
                Kind::Woman => "woman",
            },
        }
    }

    /// Its body: of few, large faces if `crunched`.
    pub fn grown(self, crunched: bool, pull: Pull) -> Beast {
        match self {
            Self::Horned => Beast::horned_monitor(crunched),
            Self::Rolled => Beast::rollback(crunched, true),
            Self::Roc => Beast::roc(crunched, Moment::Stands).grounded(),
            Self::RocAloft => Beast::roc(crunched, Moment::Flies(Wings::STILL)),
            Self::Of(kind) => kind.made(crunched),
        }
        .under(pull)
    }

    /// Whether it stands on the ground, as it is shown.
    pub fn stands(self) -> bool {
        self != Self::RocAloft
    }

    /// The roc at any moment: its faces are those of [`Shape::Roc`] at all
    /// times, and so is its skin.
    pub fn roc_at(crunched: bool, pull: Pull, moment: Moment) -> Beast {
        Beast::roc(crunched, moment).under(pull)
    }

    /// How its skin is laid on: dots each way, how wide a scale is, and how
    /// much finer its face is. The one place where that is told.
    pub fn brush(self) -> (usize, f32, f32) {
        match self {
            Self::Horned => (512, 0.120, 2.0),
            Self::Rolled => (256, 0.046, 1.0),
            Self::Roc | Self::RocAloft => (512, 0.064, 1.0),
            Self::Of(kind) => match kind {
                Kind::BurrowLeopard | Kind::CrocLeaper | Kind::Cragwing => (384, 0.044, 1.8),
                Kind::CliffSquatter => (256, 0.048, 1.0),
                Kind::Rollback => (256, 0.046, 1.0),
                Kind::BogHorse | Kind::Silverleap => (256, 0.056, 1.0),
                Kind::Condor => (256, 0.050, 1.0),
                Kind::LizardMan | Kind::LizardWoman => (384, 0.050, 1.0),
                Kind::Man | Kind::Woman => (512, 0.024, 4.6),
            },
        }
    }

    /// Its body with its skin painted on.
    pub fn painted(self, beast: &Beast) -> Skin {
        let (side, plates, face) = self.brush();
        // The roc is painted with its wings spread, where all of it is seen.
        let spread = matches!(self, Self::Roc | Self::RocAloft)
            .then(|| Beast::roc(beast.crunched, Moment::Flies(Wings::STILL)));
        let beast = spread.as_ref().unwrap_or(beast);
        let marks = match self {
            Self::Horned => Some((Beast::horned_marks(1), Vec3::new(0.012, 0.009, 0.007))),
            Self::Of(Kind::BurrowLeopard) => {
                Some((Beast::rosettes(5), Vec3::new(0.013, 0.009, 0.008)))
            }
            _ => None,
        };
        beast.painted(Paint {
            clean: 0.0,
            mixes: matches!(
                self,
                Self::Roc
                    | Self::RocAloft
                    | Self::Rolled
                    | Self::Of(
                        Kind::CliffSquatter | Kind::Rollback | Kind::BogHorse | Kind::Silverleap
                    )
            ),
            side,
            plates,
            face,
            marks: marks.as_ref().map(|(m, ink)| (&m[..], *ink)),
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
        for kind in Shape::SOLID {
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
