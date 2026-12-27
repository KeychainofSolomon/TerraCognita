//! The guilds: ways of making a living. Ecologists sort animals so, by how
//! they get their food and not by whom they descend from. The words in
//! brackets are theirs.

/// How a creature gets its food.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Guild {
    /// Kills what is large and is hunted by nothing (apex predator).
    Apex,
    /// Hunts, and has to look over its shoulder (mesopredator).
    Hunter,
    /// Takes what is dead already (scavenger).
    Scavenger,
    /// Takes what there is (omnivore, opportunist).
    Opportunist,
    /// Picks up small things that crawl (invertivore, insectivore).
    Gleaner,
    /// Takes its prey out of the water (piscivore).
    Fisher,
    /// Eats what grows on the ground or in the water (grazer).
    Grazer,
    /// Eats leaves and twigs (browser).
    Browser,
}

impl Guild {
    pub const ALL: [Self; 8] = [
        Self::Apex,
        Self::Hunter,
        Self::Scavenger,
        Self::Opportunist,
        Self::Gleaner,
        Self::Fisher,
        Self::Grazer,
        Self::Browser,
    ];

    /// What ecologists call it.
    pub fn term(self) -> &'static str {
        match self {
            Self::Apex => "apex predator",
            Self::Hunter => "mesopredator",
            Self::Scavenger => "scavenger",
            Self::Opportunist => "omnivore",
            Self::Gleaner => "invertivore",
            Self::Fisher => "piscivore",
            Self::Grazer => "grazer",
            Self::Browser => "browser",
        }
    }

    /// Whether it kills animals with bones for a living.
    pub fn kills(self) -> bool {
        matches!(self, Self::Apex | Self::Hunter | Self::Opportunist)
    }

    /// The smallest and the largest prey that one of so many kilograms goes
    /// for, in its own weights. Below some twenty kilograms a hunter can live
    /// on small things, above it must take large ones (Carbone and others,
    /// 1999); those who hunt together take more than one alone can hold.
    pub fn prey(self, mass: f64, band: f64) -> (f64, f64) {
        let together = band.sqrt();
        match self {
            Self::Apex | Self::Hunter if mass > 21.0 => (0.05, 1.3 * together),
            Self::Apex | Self::Hunter => (0.005, 0.8 * together),
            Self::Opportunist => (0.001, 0.6 * together),
            Self::Scavenger => (0.001, 0.35),
            _ => (0.0, 0.0),
        }
    }
}

/// What there is to eat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Food {
    Grass,
    Leaves,
    /// What grows in fresh water.
    Weed,
    Fruit,
    Roots,
    /// Insects, worms, snails.
    Crawlers,
    /// Mice, frogs, small lizards: they are in no table yet and are counted
    /// by the hectare.
    Small,
    Fish,
    Carrion,
    /// What it kills: one of the table.
    Prey,
}

impl Food {
    pub const ALL: [Self; 10] = [
        Self::Grass,
        Self::Leaves,
        Self::Weed,
        Self::Fruit,
        Self::Roots,
        Self::Crawlers,
        Self::Small,
        Self::Fish,
        Self::Carrion,
        Self::Prey,
    ];

    /// Kilojoules that a kilogram of it, fresh, gives to one who can digest
    /// it; and how much of it is water. Rounded from common tables.
    pub fn worth(self) -> (f64, f64) {
        match self {
            Self::Grass => (2300.0, 0.70),
            Self::Leaves => (2600.0, 0.65),
            Self::Weed => (1300.0, 0.90),
            Self::Fruit => (2400.0, 0.80),
            Self::Roots => (3000.0, 0.72),
            Self::Crawlers => (5200.0, 0.68),
            Self::Small | Self::Prey => (5800.0, 0.68),
            Self::Fish => (4600.0, 0.75),
            Self::Carrion => (5000.0, 0.65),
        }
    }

    /// Kilograms of it on a hectare of good ground at one time that a mouth
    /// could take. Choices, by rough orders.
    pub fn stands(self) -> f64 {
        match self {
            Self::Grass => 1500.0,
            Self::Leaves => 900.0,
            Self::Weed => 2500.0,
            Self::Fruit => 30.0,
            Self::Roots => 250.0,
            Self::Crawlers => 40.0,
            Self::Small => 3.0,
            Self::Fish => 60.0,
            Self::Carrion | Self::Prey => 0.0,
        }
    }

    pub fn grows(self) -> bool {
        matches!(
            self,
            Self::Grass | Self::Leaves | Self::Weed | Self::Fruit | Self::Roots
        )
    }

    pub fn in_water(self) -> bool {
        matches!(self, Self::Weed | Self::Fish)
    }
}
