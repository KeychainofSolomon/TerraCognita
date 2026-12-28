//! One row for each creature: what it was designed to be. What follows from
//! its weight and its guild is not written here but reckoned (`needs.rs`).
//!
//! The beasts are crosses, and each has its habits from what it was made of.
//! The birds are after living kinds, with the weight, span and wing that were
//! measured on those.

use super::guild::Food::{self, *};
use super::guild::Guild;
use crate::beast::acts::Kind;
use crate::beast::{Flight, Shape};
use crate::gravity::Pull;
use crate::sea::senses::Senses;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Creature {
    /// One of those that walk the world on bones of their own.
    Beast(Kind),
    /// The two that have none yet.
    Horned,
    Roc,
    Bird(Bird),
    Human,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bird {
    Starling,
    Jackdaw,
    Kestrel,
    Goshawk,
    Owl,
    Gull,
    Mallard,
    Heron,
    Goose,
    Eagle,
    Condor,
}

/// Kilograms, metres from tip to tip, square metres of wing.
pub type Measures = [f64; 3];

impl Bird {
    pub const ALL: [Self; 11] = [
        Self::Starling,
        Self::Jackdaw,
        Self::Kestrel,
        Self::Goshawk,
        Self::Owl,
        Self::Gull,
        Self::Mallard,
        Self::Heron,
        Self::Goose,
        Self::Eagle,
        Self::Condor,
    ];

    /// As measured on the living bird each is after. From Pennycuick and
    /// others, 2013, table 1; but jackdaw, owl and condor are round figures
    /// from common handbooks and were not looked up.
    pub fn measured(self) -> Measures {
        match self {
            Self::Starling => [0.085, 0.384, 0.0251],
            Self::Jackdaw => [0.24, 0.68, 0.062],
            Self::Kestrel => [0.229, 0.771, 0.0791],
            Self::Goshawk => [0.754, 1.05, 0.177],
            Self::Owl => [0.48, 0.98, 0.16],
            Self::Gull => [0.705, 1.35, 0.200],
            Self::Mallard => [1.14, 0.89, 0.107],
            Self::Heron => [1.21, 1.60, 0.358],
            Self::Goose => [3.65, 1.60, 0.333],
            Self::Eagle => [4.00, 2.19, 0.713],
            Self::Condor => [11.0, 3.0, 1.05],
        }
    }

    /// Its body in the air. On other worlds it is grown for their pull as the
    /// beasts are: larger where less pulls.
    pub fn flight(self, pull: Pull, air: f64) -> Flight {
        let [mass, span, area] = self.measured();
        let size = f64::from(crate::beast::built_for(pull).0);
        Flight::of(
            mass * size.powi(3),
            span * size,
            area * size * size,
            pull,
            air,
        )
    }
}

/// Whether it makes its own warmth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blood {
    Mammal,
    Bird,
    /// Warmed by sun and ground: it eats little and is slow in the cold.
    Cold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hours {
    Day,
    Night,
    /// Morning and evening.
    Dusk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Company {
    Alone,
    Pair,
    /// So many together, as a rule.
    Band(u8),
}

impl Company {
    pub fn many(self) -> f64 {
        match self {
            Self::Alone => 1.0,
            Self::Pair => 2.0,
            Self::Band(n) => f64::from(n),
        }
    }
}

/// What it does about one that would eat it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Defence {
    /// Runs, or flies.
    Flees,
    /// Sits still and trusts its colour, and flees at the last moment.
    Hides,
    /// Shuts itself up in its armour.
    Rolls,
    /// Makes itself large and comes a few steps, before it flees.
    Bluffs,
    /// Goes at it.
    Charges,
    /// Its skin is poison, and says so.
    Poison,
    /// All of them go at it together.
    Mobs,
}

/// How it comes by what it kills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hunt {
    /// It kills nothing with bones.
    None,
    /// Lies still until something comes by.
    Ambush,
    /// Goes up unseen, against the wind.
    Stalk,
    /// Goes after it until it can run no more.
    Outlast,
    /// Comes down on it out of the air.
    Stoop,
}

/// Where it goes to sleep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    Burrow,
    Cliff,
    Tree,
    /// In the open, some of them awake.
    Open,
    Water,
    Camp,
}

#[derive(Clone, Copy, Debug)]
pub struct Life {
    pub creature: Creature,
    pub name: &'static str,
    /// What it was made of, or the living kind it is after.
    pub after: &'static str,
    pub guild: Guild,
    /// Its food, and how much of what it eats is that. They add up to 1.
    pub eats: &'static [(Food, f64)],
    pub blood: Blood,
    pub hours: Hours,
    pub company: Company,
    /// The first is what it does; the second, if that does not help.
    pub defence: [Defence; 2],
    pub hunts: Hunt,
    pub rests: Rest,
    /// Young at a time, and months that they are looked after.
    pub young: (u8, u8),
    /// Of the full circle, how much it sees at once; and how much of that
    /// with both eyes. Those who are hunted see behind them, those who hunt
    /// see how far it is.
    pub sees: (f64, f64),
    /// The six doors, and how things feel to it.
    pub senses: Senses,
    /// Its skin must be wetted every so many hours, if it must.
    pub dries: Option<f64>,
    /// How well it runs for its weight: 1 is an antelope's legs.
    pub legs: f64,
    /// How long it can run, against others of its weight.
    pub lasts: f64,
    /// How much of a blow its hide keeps off, from 0 to 1.
    pub hide: f64,
}

const fn senses(eye: f32, ear: f32, nose: f32, mind: f32, kin: f32) -> Senses {
    Senses {
        keen: [eye, ear, nose, 0.5, 0.5, mind],
        feels: [0.8, -1.0, kin, 0.0],
    }
}

use Defence as D;

/// Everything that walks or flies.
pub const LIVES: &[Life] = &[
    Life {
        creature: Creature::Horned,
        name: "horned beast",
        after: "rhinoceros, Komodo dragon",
        guild: Guild::Browser,
        eats: &[(Leaves, 0.65), (Grass, 0.33), (Carrion, 0.02)],
        blood: Blood::Cold,
        hours: Hours::Day,
        company: Company::Alone,
        defence: [D::Charges, D::Charges],
        hunts: Hunt::None,
        rests: Rest::Open,
        young: (12, 0),
        sees: (0.75, 0.10),
        senses: senses(0.3, 0.7, 1.0, 0.4, -0.2),
        dries: None,
        legs: 0.50,
        lasts: 0.7,
        hide: 0.70,
    },
    Life {
        creature: Creature::Beast(Kind::LizardMan),
        name: "lizardfolk",
        after: "monitor lizard, human",
        guild: Guild::Hunter,
        eats: &[(Prey, 0.40), (Fish, 0.35), (Small, 0.10), (Carrion, 0.15)],
        blood: Blood::Cold,
        hours: Hours::Day,
        company: Company::Band(5),
        defence: [D::Bluffs, D::Charges],
        hunts: Hunt::Ambush,
        rests: Rest::Camp,
        young: (6, 24),
        sees: (0.65, 0.22),
        senses: senses(0.7, 0.4, 1.0, 0.9, 0.6),
        dries: None,
        legs: 0.55,
        lasts: 0.6,
        hide: 0.35,
    },
    Life {
        creature: Creature::Beast(Kind::CliffSquatter),
        name: "cliff squatter",
        after: "day gecko, tokay gecko, toad",
        guild: Guild::Gleaner,
        eats: &[(Crawlers, 0.70), (Small, 0.22), (Fruit, 0.08)],
        blood: Blood::Cold,
        hours: Hours::Night,
        company: Company::Alone,
        defence: [D::Hides, D::Poison],
        hunts: Hunt::Ambush,
        rests: Rest::Cliff,
        young: (2, 0),
        sees: (0.85, 0.15),
        senses: senses(0.9, 0.6, 0.3, 0.2, -0.3),
        dries: None,
        legs: 0.45,
        lasts: 0.5,
        hide: 0.15,
    },
    Life {
        creature: Creature::Beast(Kind::Rollback),
        name: "rollback",
        after: "three-banded armadillo, trilobite",
        guild: Guild::Gleaner,
        eats: &[(Crawlers, 0.62), (Roots, 0.28), (Carrion, 0.10)],
        blood: Blood::Mammal,
        hours: Hours::Dusk,
        company: Company::Pair,
        defence: [D::Rolls, D::Rolls],
        hunts: Hunt::None,
        rests: Rest::Burrow,
        young: (4, 3),
        sees: (0.95, 0.05),
        senses: senses(0.4, 0.5, 0.9, 0.3, 0.2),
        dries: None,
        legs: 0.40,
        lasts: 0.8,
        hide: 0.90,
    },
    Life {
        creature: Creature::Beast(Kind::BogHorse),
        name: "bog horse",
        after: "feathered cob, spotted salamander",
        guild: Guild::Grazer,
        eats: &[(Weed, 0.70), (Grass, 0.28), (Crawlers, 0.02)],
        blood: Blood::Cold,
        hours: Hours::Dusk,
        company: Company::Band(6),
        defence: [D::Poison, D::Flees],
        hunts: Hunt::None,
        rests: Rest::Water,
        young: (30, 0),
        sees: (0.95, 0.15),
        senses: senses(0.6, 0.6, 0.7, 0.4, 0.5),
        dries: Some(9.0),
        legs: 0.62,
        lasts: 1.0,
        hide: 0.20,
    },
    Life {
        creature: Creature::Beast(Kind::Silverleap),
        name: "silverleap",
        after: "red-necked wallaby, gorilla",
        guild: Guild::Browser,
        eats: &[(Leaves, 0.62), (Grass, 0.18), (Fruit, 0.20)],
        blood: Blood::Mammal,
        hours: Hours::Day,
        company: Company::Band(9),
        defence: [D::Bluffs, D::Flees],
        hunts: Hunt::None,
        rests: Rest::Tree,
        young: (1, 30),
        sees: (0.80, 0.25),
        senses: senses(0.8, 0.9, 0.6, 0.8, 0.8),
        dries: None,
        legs: 0.75,
        lasts: 1.2,
        hide: 0.25,
    },
    Life {
        creature: Creature::Beast(Kind::BurrowLeopard),
        name: "burrow leopard",
        after: "wombat, leopard",
        guild: Guild::Hunter,
        eats: &[(Prey, 0.72), (Small, 0.18), (Carrion, 0.10)],
        blood: Blood::Mammal,
        hours: Hours::Night,
        company: Company::Alone,
        defence: [D::Charges, D::Hides],
        hunts: Hunt::Stalk,
        rests: Rest::Burrow,
        young: (2, 18),
        sees: (0.70, 0.35),
        senses: senses(1.0, 0.9, 0.8, 0.6, 0.0),
        dries: None,
        legs: 0.55,
        lasts: 0.8,
        hide: 0.35,
    },
    Life {
        creature: Creature::Beast(Kind::CrocLeaper),
        name: "croc leaper",
        after: "crocodile, kangaroo",
        guild: Guild::Opportunist,
        eats: &[
            (Grass, 0.45),
            (Small, 0.25),
            (Carrion, 0.20),
            (Crawlers, 0.10),
        ],
        blood: Blood::Cold,
        hours: Hours::Dusk,
        company: Company::Band(3),
        defence: [D::Charges, D::Flees],
        hunts: Hunt::Ambush,
        rests: Rest::Open,
        young: (8, 6),
        sees: (0.85, 0.20),
        senses: senses(0.8, 0.7, 0.8, 0.4, 0.2),
        dries: None,
        legs: 0.75,
        lasts: 1.0,
        hide: 0.50,
    },
    Life {
        creature: Creature::Beast(Kind::Cragwing),
        name: "cragwing",
        after: "nuthatch",
        guild: Guild::Gleaner,
        eats: &[(Crawlers, 0.80), (Fruit, 0.20)],
        blood: Blood::Bird,
        hours: Hours::Day,
        company: Company::Band(5),
        defence: [D::Flees, D::Bluffs],
        hunts: Hunt::None,
        rests: Rest::Cliff,
        young: (5, 2),
        sees: (0.90, 0.15),
        senses: senses(0.9, 0.8, 0.2, 0.6, 0.3),
        dries: None,
        legs: 0.40,
        lasts: 0.8,
        hide: 0.10,
    },
    Life {
        creature: Creature::Roc,
        name: "roc",
        after: "jackdaw, vulturine parrot, Quetzalcoatlus",
        guild: Guild::Scavenger,
        eats: &[(Carrion, 0.78), (Prey, 0.17), (Fruit, 0.05)],
        blood: Blood::Bird,
        hours: Hours::Day,
        company: Company::Pair,
        defence: [D::Charges, D::Flees],
        hunts: Hunt::Stoop,
        rests: Rest::Cliff,
        young: (1, 14),
        sees: (0.80, 0.15),
        senses: senses(1.0, 0.5, 0.6, 0.9, 0.3),
        dries: None,
        legs: 0.30,
        lasts: 0.6,
        hide: 0.20,
    },
    Life {
        creature: Creature::Human,
        name: "human",
        after: "human",
        guild: Guild::Opportunist,
        eats: &[
            (Prey, 0.25),
            (Small, 0.08),
            (Fish, 0.12),
            (Roots, 0.27),
            (Fruit, 0.24),
            (Crawlers, 0.02),
            (Carrion, 0.02),
        ],
        blood: Blood::Mammal,
        hours: Hours::Day,
        company: Company::Band(8),
        defence: [D::Bluffs, D::Mobs],
        hunts: Hunt::Outlast,
        rests: Rest::Camp,
        young: (1, 180),
        sees: (0.55, 0.32),
        senses: senses(0.8, 0.7, 0.2, 1.0, 0.8),
        dries: None,
        legs: 0.55,
        lasts: 6.0,
        hide: 0.00,
    },
    bird(
        Bird::Starling,
        "starling",
        Guild::Gleaner,
        &[(Crawlers, 0.70), (Fruit, 0.30)],
        Hours::Day,
        Company::Band(40),
        [D::Flees, D::Mobs],
        Hunt::None,
        Rest::Tree,
        (5, 1),
        (0.88, 0.10),
        senses(0.8, 0.6, 0.1, 0.4, 0.9),
    ),
    bird(
        Bird::Jackdaw,
        "jackdaw",
        Guild::Opportunist,
        &[
            (Crawlers, 0.45),
            (Fruit, 0.25),
            (Carrion, 0.18),
            (Roots, 0.12),
        ],
        Hours::Day,
        Company::Band(20),
        [D::Mobs, D::Flees],
        Hunt::None,
        Rest::Cliff,
        (4, 2),
        (0.85, 0.12),
        senses(0.9, 0.7, 0.2, 0.9, 0.9),
    ),
    bird(
        Bird::Kestrel,
        "kestrel",
        Guild::Hunter,
        &[(Small, 0.80), (Crawlers, 0.20)],
        Hours::Day,
        Company::Pair,
        [D::Flees, D::Flees],
        Hunt::Stoop,
        Rest::Cliff,
        (4, 2),
        (0.60, 0.25),
        senses(1.0, 0.6, 0.0, 0.5, 0.1),
    ),
    bird(
        Bird::Goshawk,
        "goshawk",
        Guild::Hunter,
        &[(Prey, 0.65), (Small, 0.35)],
        Hours::Day,
        Company::Alone,
        [D::Flees, D::Flees],
        Hunt::Ambush,
        Rest::Tree,
        (3, 3),
        (0.60, 0.28),
        senses(1.0, 0.7, 0.0, 0.6, -0.4),
    ),
    bird(
        Bird::Owl,
        "tawny owl",
        Guild::Hunter,
        &[(Small, 0.85), (Crawlers, 0.10), (Prey, 0.05)],
        Hours::Night,
        Company::Pair,
        [D::Hides, D::Flees],
        Hunt::Ambush,
        Rest::Tree,
        (3, 3),
        (0.55, 0.20),
        senses(0.9, 1.0, 0.0, 0.5, 0.0),
    ),
    bird(
        Bird::Gull,
        "herring gull",
        Guild::Opportunist,
        &[
            (Fish, 0.40),
            (Crawlers, 0.30),
            (Carrion, 0.25),
            (Small, 0.05),
        ],
        Hours::Day,
        Company::Band(25),
        [D::Mobs, D::Flees],
        Hunt::None,
        Rest::Cliff,
        (3, 2),
        (0.85, 0.12),
        senses(0.9, 0.6, 0.3, 0.7, 0.7),
    ),
    bird(
        Bird::Mallard,
        "mallard",
        Guild::Grazer,
        &[(Weed, 0.60), (Grass, 0.15), (Crawlers, 0.25)],
        Hours::Dusk,
        Company::Band(12),
        [D::Flees, D::Flees],
        Hunt::None,
        Rest::Water,
        (9, 2),
        (1.00, 0.06),
        senses(0.8, 0.6, 0.2, 0.3, 0.7),
    ),
    bird(
        Bird::Heron,
        "grey heron",
        Guild::Fisher,
        &[(Fish, 0.75), (Small, 0.20), (Crawlers, 0.05)],
        Hours::Dusk,
        Company::Alone,
        [D::Flees, D::Flees],
        Hunt::Ambush,
        Rest::Tree,
        (4, 2),
        (0.85, 0.15),
        senses(0.9, 0.5, 0.1, 0.4, -0.2),
    ),
    bird(
        Bird::Goose,
        "greylag goose",
        Guild::Grazer,
        &[(Grass, 0.75), (Roots, 0.15), (Weed, 0.10)],
        Hours::Day,
        Company::Band(30),
        [D::Flees, D::Bluffs],
        Hunt::None,
        Rest::Water,
        (5, 10),
        (0.95, 0.08),
        senses(0.9, 0.8, 0.2, 0.7, 0.9),
    ),
    bird(
        Bird::Eagle,
        "white-tailed eagle",
        Guild::Apex,
        &[(Fish, 0.45), (Prey, 0.30), (Carrion, 0.25)],
        Hours::Day,
        Company::Pair,
        [D::Flees, D::Flees],
        Hunt::Stoop,
        Rest::Tree,
        (2, 5),
        (0.60, 0.25),
        senses(1.0, 0.5, 0.0, 0.6, -0.2),
    ),
    bird(
        Bird::Condor,
        "condor",
        Guild::Scavenger,
        &[(Carrion, 1.0)],
        Hours::Day,
        Company::Band(6),
        [D::Flees, D::Flees],
        Hunt::None,
        Rest::Cliff,
        (1, 14),
        (0.75, 0.18),
        senses(1.0, 0.3, 0.5, 0.7, 0.4),
    ),
];

#[allow(clippy::too_many_arguments)]
const fn bird(
    which: Bird,
    name: &'static str,
    guild: Guild,
    eats: &'static [(Food, f64)],
    hours: Hours,
    company: Company,
    defence: [Defence; 2],
    hunts: Hunt,
    rests: Rest,
    young: (u8, u8),
    sees: (f64, f64),
    senses: Senses,
) -> Life {
    Life {
        creature: Creature::Bird(which),
        name,
        after: name,
        guild,
        eats,
        blood: Blood::Bird,
        hours,
        company,
        defence,
        hunts,
        rests,
        young,
        sees,
        senses,
        dries: None,
        legs: 0.25,
        lasts: 1.0,
        hide: 0.05,
    }
}

impl Creature {
    pub fn life(self) -> &'static Life {
        // He and she live alike; and the condor that walks is the one that
        // flies.
        let one = match self {
            Self::Beast(Kind::LizardWoman) => Self::Beast(Kind::LizardMan),
            Self::Beast(Kind::Man | Kind::Woman) => Self::Human,
            Self::Beast(Kind::Condor) => Self::Bird(Bird::Condor),
            other => other,
        };
        LIVES
            .iter()
            .find(|l| l.creature == one)
            .expect("a creature without a life: see lives/table.rs")
    }

    /// Whether it has wings that carry it.
    pub fn flies(self) -> bool {
        matches!(self, Self::Bird(_) | Self::Roc)
    }

    /// Whether it makes and carries weapons.
    pub fn armed(self) -> bool {
        matches!(
            self,
            Self::Human
                | Self::Beast(Kind::Man | Kind::Woman | Kind::LizardMan | Kind::LizardWoman)
        )
    }

    /// How it flies, if it does.
    pub fn flight(self, pull: Pull) -> Option<Flight> {
        match self {
            Self::Bird(b) => Some(b.flight(pull, 1.2)),
            Self::Roc => Some(Shape::RocAloft.grown(true, pull).flight(pull, 1.2)),
            _ => None,
        }
    }

    /// Kilograms, grown for that pull: of a beast, what it is made of and
    /// moves by; of a bird, what was measured.
    pub fn mass(self, pull: Pull) -> f64 {
        static KNOWN: OnceLock<Mutex<HashMap<(Creature, u64), f64>>> = OnceLock::new();
        let known = KNOWN.get_or_init(Mutex::default);
        let key = (self, pull.get().to_bits());
        if let Some(m) = known.lock().expect("no one else failed").get(&key) {
            return *m;
        }
        let mass = match self {
            // A body is as heavy as water, but for its lungs.
            Self::Horned => 950.0 * Shape::Horned.grown(true, pull).bulk(),
            // What its bones and muscles come to, on Earth; and a body grown
            // for another pull is larger or smaller every way.
            Self::Beast(k) => {
                let made = k.made(true).frame.expect("it walks on bones");
                f64::from(made.brawn.mass) * f64::from(crate::beast::built_for(pull).0).powi(3)
            }
            Self::Human => 68.0 * f64::from(crate::beast::built_for(pull).0).powi(3),
            _ => self.flight(pull).expect("it flies").mass,
        };
        known.lock().expect("no one else failed").insert(key, mass);
        mass
    }
}
