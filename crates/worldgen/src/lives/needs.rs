//! What a creature needs and can do, reckoned from its weight, its blood and
//! the pull of its world. The rules are those found across hundreds of
//! kinds; where one is a choice, it says so.

use super::guild::{Food, Guild};
use super::table::{Blood, Creature, Defence, Hours, Life};
use crate::gravity::{EARTH, Pull};

#[derive(Clone, Copy, Debug)]
pub struct Needs {
    pub mass: f64,
    /// Kilojoules in a day, when it is as warm as it likes to be.
    pub energy: f64,
    /// Kilograms of its own food in a day, and what it must drink besides.
    pub food: f64,
    pub drink: f64,
    /// Hours it sleeps, and hours it takes to find and eat its day's food.
    pub sleep: f64,
    pub feeding: f64,
    /// Days it lives on what it has on it.
    pub stores: f64,
    /// Metres a second: at a walk, at its fastest, and in the air.
    pub walk: f64,
    pub run: f64,
    pub flies: Option<f64>,
    /// Seconds it keeps up its fastest.
    pub sprint: f64,
    /// Square kilometres that one, or one band, ranges over.
    pub range: f64,
    /// Metres off at which one that it fears makes it move.
    pub startles: f64,
}

impl Needs {
    pub fn of(creature: Creature, pull: Pull) -> Self {
        let life = creature.life();
        let mass = creature.mass(pull);
        // Energy a day of free animals, from grams (Nagy, Girard and Brown,
        // 1999).
        let grams = mass * 1000.0;
        let energy = match life.blood {
            Blood::Mammal => 4.82 * grams.powf(0.734),
            Blood::Bird => 10.5 * grams.powf(0.681),
            Blood::Cold => 0.196 * grams.powf(0.889),
        };
        let (mut worth, mut wet) = (0.0, 0.0);
        for (food, share) in life.eats {
            let (kj, water) = food.worth();
            worth += share * kj;
            wet += share * water;
        }
        let food = energy / worth;
        // Water turned over in a day goes with energy, about a litre for each
        // 4 megajoules; what is not in its food it drinks. (Rule of thumb.)
        let drink = (energy / 4000.0 - food * wet).max(0.0);
        let flight = creature.flight(pull);
        // The fastest of all runners of a weight, in km/h (Hirt and others,
        // 2017): middling ones are fastest, the largest have no time to get up
        // to it. Legs swing faster where more pulls.
        let harder = (pull.get() / EARTH).cbrt();
        let best = 25.5 * mass.powf(0.26) * (1.0 - (-22.0 * mass.powf(-0.6)).exp()) / 3.6;
        let long = 0.24 * mass.cbrt() / 1.0;
        Self {
            mass,
            energy,
            food,
            drink,
            sleep: match (life.blood, life.guild) {
                // Those who eat grass and leaves have no time for it.
                (_, Guild::Grazer | Guild::Browser) => 5.5,
                (Blood::Cold, _) => 13.0,
                (_, Guild::Apex | Guild::Hunter | Guild::Scavenger) => 11.0,
                _ => 9.0,
            },
            feeding: match life.guild {
                Guild::Grazer | Guild::Browser => 7.5,
                Guild::Gleaner => 5.5,
                Guild::Opportunist | Guild::Fisher => 4.5,
                Guild::Scavenger | Guild::Hunter | Guild::Apex => 2.5,
            },
            stores: 2.6 * mass.powf(0.25) * if life.blood == Blood::Cold { 4.0 } else { 1.0 },
            // As fast as a leg of that length swings by itself.
            walk: 0.42 * (pull.get() * long).sqrt(),
            run: best * life.legs * harder,
            flies: flight.map(|f| f.cruises),
            sprint: 14.0 * mass.powf(0.12) * life.lasts,
            range: Self::ranges(life, mass),
            startles: match life.defence[0] {
                Defence::Flees => 60.0 * mass.powf(0.12),
                Defence::Mobs | Defence::Bluffs => 40.0 * mass.powf(0.08),
                Defence::Hides | Defence::Rolls | Defence::Poison => 9.0,
                Defence::Charges => 22.0,
            },
        }
    }

    /// Hunters need more ground than those who eat what grows, and the more so
    /// the heavier they are; whoever flies has more of it within reach.
    /// (Rounded from the many curves there are, which differ by tenfold.)
    fn ranges(life: &Life, mass: f64) -> f64 {
        let ground = match life.guild {
            Guild::Grazer | Guild::Browser => 0.02 * mass,
            Guild::Gleaner | Guild::Opportunist => 0.06 * mass,
            Guild::Fisher | Guild::Hunter => 0.5 * mass.powf(1.1),
            Guild::Scavenger | Guild::Apex => 1.4 * mass.powf(1.1),
        };
        let flies = if life.blood == Blood::Bird { 6.0 } else { 1.0 };
        let slow = if life.blood == Blood::Cold { 0.3 } else { 1.0 };
        ground * flies * slow * life.company.many().sqrt()
    }

    /// How lively it is at a body warmth, from 0 to 1: those with cold blood
    /// are half as quick for every ten degrees less, and stiff below ten.
    pub fn lively(blood: Blood, warmth: f64) -> f64 {
        match blood {
            Blood::Cold => (2f64.powf((warmth - 33.0) / 10.0)
                * ((warmth - 6.0) / 8.0).clamp(0.0, 1.0))
            .min(1.0),
            _ => 1.0,
        }
    }

    /// The warmth of a body with cold blood some hours later, in air of a
    /// warmth and with so many degrees from the sun: the larger, the slower.
    pub fn warms(body: f64, mass: f64, air: f64, sun: f64, hours: f64) -> f64 {
        let slow = 0.35 * mass.powf(0.36);
        let body = body + (air + sun - body) * (hours / slow).min(1.0);
        // The very large hold the warmth that they make.
        let own = (mass / 5000.0).min(1.0) * 9.0;
        body.max(air + own * 0.6)
    }

    /// Whether this is an hour of its day.
    pub fn awake(hours: Hours, hour: f64) -> bool {
        match hours {
            Hours::Day => (6.0..19.5).contains(&hour),
            Hours::Night => !(6.5..18.5).contains(&hour),
            Hours::Dusk => (4.0..10.5).contains(&hour) || (15.0..22.5).contains(&hour),
        }
    }
}

/// Whether one goes for the other, and how much it wants to, from 0 to 1. It
/// must be of a guild that kills, the other of a fit weight, and what guards
/// it must not be more than it can deal with.
pub fn takes(hunter: Creature, prey: Creature, pull: Pull) -> f64 {
    let (a, b) = (hunter.life(), prey.life());
    let share = a
        .eats
        .iter()
        .find(|e| e.0 == Food::Prey)
        .map_or(0.0, |e| e.1);
    if share == 0.0 || a.name == b.name || (hunter.armed() && prey.armed()) {
        return 0.0;
    }
    let (heavy, light) = (hunter.mass(pull), prey.mass(pull));
    let (least, mut most) = a.guild.prey(heavy, a.company.many());
    // People have the means for what teeth cannot do.
    let people = hunter.armed();
    if hunter == Creature::Human {
        most *= 4.0;
    }
    if light < least * heavy || light > most * heavy {
        return 0.0;
    }
    if b.defence[0] == Defence::Rolls && !people && !matches!(hunter, Creature::Beast(_)) {
        return 0.0;
    }
    // What flies is out of reach of what does not, unless it can throw.
    let up = prey.flies() && !hunter.flies();
    // In the air the small turn inside the circles of the large.
    if prey.flies() && hunter.flies() && light < heavy / 25.0 {
        return 0.0;
    }
    let mut wish = share.sqrt();
    if up {
        wish *= if people { 0.5 } else { 0.0 };
    }
    if b.defence.contains(&Defence::Poison) {
        wish *= 0.15;
    }
    if b.defence[0] == Defence::Charges {
        wish *= 0.3;
    }
    wish
}
