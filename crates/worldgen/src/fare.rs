//! What a living thing is to one who meets it: eats it, touches it, or
//! breathes the air around it.
//!
//! A line carries its chemistry as a few numbers that descend ([`Chem`]).
//! Everything else here is reckoned from those and from the body, by
//! formula, when it is asked for ([`Fare::of`]): what a mouthful gives,
//! what eating does, what touching does, what its dust in the air does.
//! Nothing is kept for a kind beyond the inherited numbers.
//!
//! **Not known until met.** A thing says nothing of what it is until one
//! has met it, and then only by the way it was met: what touching it does
//! is learnt by touching, not by eating. [`Known`] is what one walker has
//! learnt.
//!
//! Chemistry is not free. Poison and sting cost to make and guard against
//! what eats; see [`Chem::toll`] and [`Chem::guards`]. So a line keeps
//! them where it is eaten and loses them where it is not. Why living
//! things are poisonous is less settled than it seems, most of all for
//! fungi; see `docs/research/fungi.md`.

use crate::flora::{Build, Kind, Storey};
use crate::seed::mix;
use std::collections::BTreeMap;

/// The most a number here changes from parent to child.
const STEP: f32 = 0.04;

/// What a line carries in its flesh. All from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chem {
    /// Poison in the flesh.
    pub poison: f32,
    /// How the poison acts: at 0 at once and on the gut, which warns; at 1
    /// late and on what cannot be mended, which gives no warning.
    pub late: f32,
    /// What it does to skin: stinging hairs, sap that burns.
    pub sting: f32,
}

impl Chem {
    pub const NONE: Self = Self {
        poison: 0.0,
        late: 0.3,
        sting: 0.0,
    };

    /// A child's chemistry: its parent's, a little changed.
    pub fn child(&self, roll: &mut dyn FnMut() -> f32) -> Self {
        let mut shift = |v: f32| {
            if roll() < 0.4 {
                (v + (2.0 * roll() - 1.0) * STEP).clamp(0.0, 1.0)
            } else {
                v
            }
        };
        Self {
            poison: shift(self.poison),
            late: shift(self.late),
            sting: shift(self.sting),
        }
    }

    /// How far two chemistries are apart, in steps a child could take.
    pub fn apart(&self, other: &Self) -> f32 {
        ((self.poison - other.poison).abs()
            + (self.late - other.late).abs()
            + (self.sting - other.sting).abs())
            / STEP
    }

    /// The greatest step between two, against the most a child may take.
    pub fn greatest_step(&self, other: &Self) -> f32 {
        (self.poison - other.poison)
            .abs()
            .max((self.late - other.late).abs())
            .max((self.sting - other.sting).abs())
            / STEP
    }

    /// What it costs to make: the share of what the body earns that goes
    /// into it and not into growth. (Defence is paid for out of growth:
    /// well supported between kinds; the shares are rules of thumb. See
    /// `docs/research/fungi.md`.)
    pub fn toll(&self) -> f32 {
        (0.25 * self.poison + 0.15 * self.sting).min(0.6)
    }

    /// How much it keeps off what would eat it, from 0 to 1. The first of
    /// it does most: a little poison turns away most mouths, and no
    /// amount turns away all.
    pub fn guards(&self) -> f32 {
        1.0 - (-3.0 * (self.poison + 0.5 * self.sting)).exp()
    }

    /// A stand-in for a kind made by hand, which has no descent: drawn
    /// for each world from its seed. Most things are harmless; some are
    /// not, and which ones differs from world to world.
    pub fn drawn(world: u64, kind: &str) -> Self {
        let mut h = mix(world ^ 0xfa2e_0000);
        for b in kind.bytes() {
            h = mix(h ^ u64::from(b));
        }
        let mut next = || {
            h = mix(h);
            (h >> 40) as f32 / (1u64 << 24) as f32
        };
        // Skewed: a high power of a throw is mostly small. About one kind
        // in four sickens or worse, one in eight is poisonous, one in
        // twenty deadly; about one in eight stings.
        let (a, b, c) = (next(), next(), next());
        Self {
            poison: a.powi(6),
            late: b,
            sting: c.powi(12),
        }
    }
}

/// What of a body bears on eating it and breathing by it. From 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flesh {
    /// How soft it is: thin leaves and soft caps against wood and leather.
    pub soft: f32,
    /// Stores laid up in it: seed, fruit, a swollen root.
    pub rich: f32,
    /// How much dust it casts on the air: spores, or pollen for the wind.
    pub dust: f32,
}

impl Flesh {
    /// Of a kind made by hand, read off what the grower is told. A
    /// stand-in, as [`Chem::drawn`] is.
    pub fn of_kind(kind: &Kind) -> Self {
        let fungus = kind.build == Build::Cap;
        let soft = match kind.storey {
            _ if fungus => 0.7,
            Storey::Giant | Storey::Canopy => 0.25,
            Storey::Under => 0.35,
            Storey::Brush => 0.5,
            _ => 0.8,
        };
        Self {
            soft,
            rich: if fungus { 0.0 } else { 0.5 * kind.bloom.1 },
            dust: if fungus {
                0.6
            } else if kind.bloom.1 > 0.0 {
                0.15
            } else {
                0.4
            },
        }
    }
}

/// What a thing is to one who meets it. All from 0 to 1. Reckoned when
/// asked; see [`Fare::of`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fare {
    /// What a mouthful gives.
    pub food: f32,
    /// What eating it does, and how late.
    pub poison: f32,
    pub late: f32,
    /// What touching it does.
    pub touch: f32,
    /// What the air around it does.
    pub air: f32,
    /// How strongly it smells and tastes of what is in it. Not a signal
    /// it makes: strong chemistry smells. (Among mushrooms the poisonous
    /// are not the more colourful, but more often have a smell of their
    /// own; see `docs/research/fungi.md`.)
    pub smell: f32,
}

impl Fare {
    pub fn of(flesh: &Flesh, chem: &Chem) -> Self {
        Self {
            // Soft flesh gives much, wood little; stores give most.
            food: (0.08 + 0.42 * flesh.soft + 0.6 * flesh.rich).clamp(0.0, 1.0),
            poison: chem.poison,
            late: chem.late,
            touch: chem.sting,
            // Dust harms by what is in it; a great deal of harmless dust
            // is still dust.
            air: (flesh.dust * (0.2 + 0.8 * chem.poison)).clamp(0.0, 1.0),
            smell: (0.7 * chem.poison + 0.3 * chem.sting).clamp(0.0, 1.0),
        }
    }

    /// Of a kind made by hand, in one world.
    pub fn of_kind(world: u64, kind: &Kind) -> Self {
        Self::of(&Flesh::of_kind(kind), &Chem::drawn(world, kind.name))
    }

    /// As food, in words: what is learnt by eating it.
    pub fn eaten(&self) -> String {
        let food = if self.food < 0.15 {
            "nothing in it"
        } else if self.food < 0.4 {
            "barely nourishing"
        } else if self.food < 0.7 {
            "nourishing"
        } else {
            "very nourishing"
        };
        let harm = if self.poison < 0.15 {
            return food.into();
        } else if self.poison < 0.45 {
            "it sickens"
        } else if self.poison < 0.75 {
            "poisonous"
        } else {
            "deadly"
        };
        let when = if self.late > 0.6 {
            ", and only felt late"
        } else {
            ""
        };
        format!("{food}, but {harm}{when}")
    }

    /// To the touch, in words.
    pub fn touched(&self) -> &'static str {
        if self.touch < 0.2 {
            "harmless to touch"
        } else if self.touch < 0.6 {
            "it stings"
        } else {
            "it burns the skin"
        }
    }

    /// The air around it, in words.
    pub fn breathed(&self) -> &'static str {
        if self.air < 0.2 {
            "its air is clean"
        } else if self.air < 0.5 {
            "its dust catches the breath"
        } else {
            "its dust is poison to breathe"
        }
    }
}

/// A way of meeting a thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Eaten = 1,
    Touched = 2,
    Breathed = 4,
}

/// Which kind is meant: its kingdom, as the labs number them (0 plants, 1
/// fungi; the sea's are the ocean line's to number), and its number
/// there: in a world its place in that kingdom's list of kinds, in a lab
/// its id.
pub type Who = (u8, u32);

/// What one walker has learnt of the kinds of a world, each by the ways
/// they were met. For all kingdoms, land and sea.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Known(BTreeMap<Who, u8>);

impl Known {
    /// Marks a kind as met in one way. True if that was new.
    pub fn learn(&mut self, kind: Who, way: Way) -> bool {
        let had = self.0.entry(kind).or_insert(0);
        let new = *had & way as u8 == 0;
        *had |= way as u8;
        new
    }

    pub fn knows(&self, kind: Who, way: Way) -> bool {
        self.0.get(&kind).is_some_and(|k| k & way as u8 != 0)
    }

    /// What is known of a kind, in words: each of the three ways, or
    /// that it has not been tried. `fare` is asked for only what is known.
    pub fn tells(&self, kind: Who, fare: impl FnOnce() -> Fare) -> [String; 3] {
        if self.0.get(&kind).is_none_or(|k| *k == 0) {
            return [
                "not eaten yet".into(),
                "not touched yet".into(),
                "not stood by yet".into(),
            ];
        }
        let f = fare();
        [
            if self.knows(kind, Way::Eaten) {
                f.eaten()
            } else {
                "not eaten yet".into()
            },
            if self.knows(kind, Way::Touched) {
                f.touched().into()
            } else {
                "not touched yet".into()
            },
            if self.knows(kind, Way::Breathed) {
                f.breathed().into()
            } else {
                "not stood by yet".into()
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flora::KINDS;

    #[test]
    fn a_thing_says_nothing_until_it_is_met_and_then_only_by_that_way() {
        let fare = Fare::of(
            &Flesh {
                soft: 0.8,
                rich: 0.0,
                dust: 0.9,
            },
            &Chem {
                poison: 0.9,
                late: 0.9,
                sting: 0.7,
            },
        );
        let mut known = Known::default();
        let mut asked = 0;
        let told = known.tells((1, 7), || {
            asked += 1;
            fare
        });
        assert_eq!(asked, 0, "reckoned before anything was met");
        assert!(told.iter().all(|t| t.starts_with("not ")));
        assert!(known.learn((1, 7), Way::Touched));
        assert!(!known.learn((1, 7), Way::Touched));
        let told = known.tells((1, 7), || fare);
        assert_eq!(told[1], "it burns the skin");
        assert!(told[0].starts_with("not ") && told[2].starts_with("not "));
        known.learn((1, 7), Way::Eaten);
        known.learn((1, 7), Way::Breathed);
        let told = known.tells((1, 7), || fare);
        assert_eq!(told[0], "nourishing, but deadly, and only felt late");
        assert_eq!(told[2], "its dust is poison to breathe");
        // Another kind is still unknown, and so is the kind of the same
        // number in another kingdom.
        assert!(known.tells((0, 7), || fare)[0].starts_with("not "));
        assert!(known.tells((1, 8), || fare)[0].starts_with("not "));
    }

    #[test]
    fn chemistry_descends_by_small_steps() {
        let mut h = 5u64;
        let mut roll = || {
            h = mix(h);
            (h >> 40) as f32 / (1u64 << 24) as f32
        };
        let mut c = Chem::NONE;
        let mut furthest = 0.0f32;
        for _ in 0..4000 {
            let next = c.child(&mut roll);
            assert!(next.greatest_step(&c) <= 1.0001);
            furthest = furthest.max(next.poison).max(next.sting);
            c = next;
        }
        assert!(furthest > 0.3, "chemistry never wanders: {furthest}");
    }

    #[test]
    fn poison_costs_and_guards() {
        let none = Chem::NONE;
        let much = Chem {
            poison: 0.8,
            late: 0.3,
            sting: 0.5,
        };
        assert_eq!(none.toll(), 0.0);
        assert_eq!(none.guards(), 0.0);
        assert!(much.toll() > 0.0 && much.guards() > 0.9);
        // The first of it does most.
        let little = Chem {
            poison: 0.1,
            ..Chem::NONE
        };
        assert!(little.guards() > 2.0 * little.toll());
    }

    #[test]
    fn the_kinds_of_a_world_differ_and_worlds_differ() {
        let of = |world| -> Vec<Fare> { KINDS.iter().map(|k| Fare::of_kind(world, k)).collect() };
        let (a, b) = (of(1), of(2));
        assert_eq!(a, of(1));
        assert_ne!(a, b);
        let harmful = |f: &Vec<Fare>| f.iter().filter(|f| f.poison >= 0.15).count();
        // Most things are harmless, and some are not.
        assert!(
            harmful(&a) > 3 && harmful(&a) < KINDS.len() / 2,
            "{}",
            harmful(&a)
        );
        let differ = a
            .iter()
            .zip(&b)
            .filter(|(p, q)| (p.poison >= 0.15) != (q.poison >= 0.15))
            .count();
        assert!(differ > 3, "what is safe in one world is safe in the next");
    }
}
