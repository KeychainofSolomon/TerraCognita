//! Which bird a nest belongs to. Told in one place, so that whoever draws the
//! birds and whoever lets them be heard speak of the same ones.
//!
//! Reeds in the shallows of a pond: geese on the larger nests and on some of the
//! others, mallards on the rest. Sticks over the sea: gulls. Sticks in the
//! mountains: an eagle on a great nest, a kestrel on a small one. In a lair: the roc.

use crate::flora::Home;
use crate::homes::Piece;
use crate::lives::table::{Bird, Creature};
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use crate::walls::Wall;
use glam::DVec3;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Nester {
    Bird(Bird),
    Roc,
}

impl Nester {
    /// All that live in nests.
    pub const ALL: [Self; 6] = [
        Self::Bird(Bird::Gull),
        Self::Bird(Bird::Eagle),
        Self::Bird(Bird::Kestrel),
        Self::Bird(Bird::Goose),
        Self::Bird(Bird::Mallard),
        Self::Roc,
    ];

    pub fn creature(self) -> Creature {
        match self {
            Self::Bird(b) => Creature::Bird(b),
            Self::Roc => Creature::Roc,
        }
    }

    pub fn name(self) -> &'static str {
        self.creature().life().name
    }

    /// Those that nest on ponds and swim there.
    pub fn swims(self) -> bool {
        matches!(self, Self::Bird(Bird::Goose | Bird::Mallard))
    }

    /// Metres within which somebody on foot is too close to it. Choices.
    pub fn shy(self) -> f64 {
        match self {
            Self::Bird(Bird::Eagle) => 30.0,
            Self::Bird(Bird::Kestrel) => 16.0,
            Self::Bird(Bird::Gull) => 7.0,
            Self::Bird(_) => 5.0,
            Self::Roc => 14.0,
        }
    }
}

/// A home's own number, by where it is: the same from wherever it is asked.
pub fn number(planet: &Planet, at: DVec3) -> u64 {
    let spot = (at * 4.0).round();
    derive(planet.seed, Subsystem::Beasts, 1)
        ^ mix((spot.x as i64 as u64) ^ mix((spot.y as i64 as u64) ^ mix(spot.z as i64 as u64)))
}

/// The bird that a piece belongs to, if it is a nest; and the wall that it is on, if
/// it is on one.
pub fn of(planet: &Planet, piece: &Piece) -> Option<(Nester, Option<Arc<Wall>>)> {
    let at = piece.to * (planet.radius + piece.high);
    match piece.home {
        Home::ReedNest => {
            let own = mix(number(planet, at) ^ mix(10));
            let some = (own >> 11) as f64 / (1u64 << 53) as f64;
            let goose = piece.tall > 0.52 || some < 0.35;
            let bird = if goose { Bird::Goose } else { Bird::Mallard };
            Some((Nester::Bird(bird), None))
        }
        Home::StickNest => {
            let wall = (planet.cliffs_near(piece.to, 260.0).into_iter())
                .min_by(|a, b| a.middle().distance(at).total_cmp(&b.middle().distance(at)))?;
            let nester = if planet
                .lair_nest(&wall)
                .is_some_and(|(nest, _)| nest.distance(at) < 3.0)
            {
                Nester::Roc
            } else if wall.shore {
                Nester::Bird(Bird::Gull)
            } else if piece.tall > 0.55 {
                Nester::Bird(Bird::Eagle)
            } else {
                Nester::Bird(Bird::Kestrel)
            };
            Some((nester, Some(wall)))
        }
        _ => None,
    }
}
