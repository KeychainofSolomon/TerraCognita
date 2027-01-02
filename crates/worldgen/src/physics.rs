//! The rest of physics, for the laws monitor.
//!
//! The owner, on 27 December 2026: "make sure to add all of physics in, it's
//! critical".
//!
//! `laws.rs` holds pull, wind, warmth and water. Here is what else a world of
//! this size goes by. The rule is the same: nobody is believed. A thing is
//! measured with the law changed, or let off with a reason, or it owes; and
//! whatever is not named here at all **owes by itself**, so that a new thing
//! is held to all of physics from its first day.

use crate::erosion;
use crate::flowing::Matter;
use crate::gravity::{EARTH, Pull};
use crate::laws::{Law, State};
use crate::sound;
use crate::steady;

/// What there is to say of a thing and one of these laws.
pub(crate) fn state(thing: &str, law: Law) -> State {
    use State::{Except, Measured};
    let pull = Pull(EARTH);
    let (soft, firm) = (0.2, 0.8);
    let runny = |silica: f64| {
        let lava = Matter::lava(silica);
        pull.runs(1.0, 0.1, lava.density, lava.stiffness(1400.0))
    };
    let wall = |hard: f64| steady::wall(60.0, 1.4, hard, 0.2, pull);
    let roof = |hard: f64| crate::caves::widest_roof(60.0, 12.0, hard, 0.4, pull);
    let soil = |sticks: f64, grip: f64, soaked: f64| {
        steady::cover(
            &steady::Cover {
                lean: 0.6,
                deep: 1.0,
                grip,
                sticks,
                roots: 0.0,
                soaked,
                laden: 0.0,
                trees: 0.0,
                wind: 3.0,
            },
            pull,
        )
    };
    let opens =
        |lime: f64, years: f64| erosion::water_opens(0.05, 0.1, 10.0, 0.6, lime, years, pull);
    let hole =
        |speed: f64, heavy: f64| crate::falls::dig(1.0e9, heavy, speed, 0.8, pull, false).width;
    match (law, thing) {
        // ---- Strength: what it takes to break a thing.
        (Law::Strength, "Cliffs and overhangs") => Measured(wall(0.4), wall(0.8)),
        (Law::Strength, "Caves") => Measured(roof(0.5), roof(0.8)),
        (Law::Strength, "Soil on a slope") => {
            Measured(soil(1000.0, 0.6, 0.3), soil(6000.0, 0.6, 0.3))
        }
        (Law::Strength, "Loose rocks") => {
            Measured(steady::tears(0.4, 0.2), steady::tears(0.8, 0.2))
        }
        (Law::Strength, "Mountains and open land") => {
            Measured(erosion::cuts(soft), erosion::cuts(firm))
        }
        (Law::Strength, "Lava") => Measured(
            crate::flowing::withstands(0.2),
            crate::flowing::withstands(1.0),
        ),
        (
            Law::Strength,
            "Rivers and creeks"
            | "Waves of the sea"
            | "Water under the ground"
            | "Water in caves"
            | "Rain and wet ground"
            | "Air and clouds"
            | "Ash and smoke",
        ) => Except("what flows has no strength to break"),

        // ---- Rubbing, and how steep a thing lies.
        (Law::Rest, "Soil on a slope") => Measured(soil(1000.0, 0.4, 0.3), soil(1000.0, 0.8, 0.3)),
        (Law::Rest, "Rivers and creeks") => Measured(
            crate::rivers::speed_of(80.0, 0.001, pull),
            crate::rivers::speed_of(80.0, 0.01, pull),
        ),
        (Law::Rest, "Lava") => Measured(runny(50.0), runny(70.0)),
        (Law::Rest, "Caves") => {
            // What has come down lies at rest, however much it is.
            Measured(erosion::hill_of(1000.0, 0.0), erosion::hill_of(8000.0, 0.0))
        }
        (Law::Rest, "Water in caves") => Measured(pull.rushes(0.5, 0.01), pull.rushes(0.5, 0.1)),
        (Law::Rest, "Air and clouds" | "Ash and smoke") => {
            Except("so thin that its own rubbing does not show")
        }

        // ---- Pressure.
        (Law::Pressure, "Soil on a slope") => {
            Measured(soil(1000.0, 0.6, 0.0), soil(1000.0, 0.6, 1.0))
        }
        (Law::Pressure, "Air and clouds") => {
            Measured(pull.air_thins(), Pull(0.5 * EARTH).air_thins())
        }
        (Law::Pressure, "Lava") => Measured(
            pull.presses(2600.0, 1.0) / crate::flowing::withstands(0.3),
            pull.presses(2600.0, 5.0) / crate::flowing::withstands(0.3),
        ),

        // ---- Floating.
        (Law::Floating, "Waves of the sea" | "Rivers and creeks" | "Water in caves") => {
            Except("it is what bears the others")
        }
        (Law::Floating, "Cliffs and overhangs" | "Mountains and open land" | "Caves") => {
            Except("rock: far too heavy to float")
        }

        // ---- Motion, and what strikes.
        (Law::Motion, "What falls from the sky") => {
            Measured(hole(12_000.0, 3000.0), hole(30_000.0, 3000.0))
        }
        (Law::Strength, "What falls from the sky") => {
            Measured(hole(15_000.0, 1000.0), hole(15_000.0, 7800.0))
        }
        (Law::Motion, "Loose rocks") => {
            Measured(erosion::carries(1.0, 0.002), erosion::carries(1.0, 0.02))
        }
        (Law::Motion, "Rain and wet ground") => Measured(pull.falls(2.0), pull.falls(9.0)),
        (Law::Motion, "Cliffs and overhangs" | "Mountains and open land" | "Caves") => {
            Except("it stands still; what comes off it is under loose rocks")
        }

        // ---- What eats and is eaten.
        (Law::Chemistry, "Caves" | "Water in caves") => {
            Measured(opens(0.1, 1.0e5), opens(1.0, 1.0e5))
        }
        (Law::Chemistry, "Lava") => Measured(runny(50.0), runny(60.0)),

        // ---- Time.
        (Law::Time, "Caves" | "Water in caves") => Measured(opens(1.0, 1.0e4), opens(1.0, 1.0e6)),
        (Law::Time, "Ash and smoke") => Measured(
            crate::lingers::aloft(1.0, 0.0, pull),
            crate::lingers::aloft(10.0, 0.0, pull),
        ),
        (Law::Time, "Whoever walks there") => State::Owes("nobody tires, hungers or ages"),

        // ---- Light.
        (Law::Light, "Whoever walks there") => Measured(
            crate::warmth::feels(12.0, 1.0, 0.5, 0.0),
            crate::warmth::feels(12.0, 1.0, 0.5, 600.0),
        ),
        (Law::Light, "Rain and wet ground") => Measured(
            crate::lingers::dries_in(12.0, 1.0, 0.0),
            crate::lingers::dries_in(12.0, 1.0, 1.0),
        ),
        (
            Law::Light,
            "Trees"
            | "Conifers"
            | "Bushes"
            | "Grass and herbs"
            | "Ferns and fronds"
            | "Creepers"
            | "Palms"
            | "Canes"
            | "What hangs down cliffs",
        ) => {
            // On a slope turned from the sun and on one turned to it.
            let grows = |sunny: f64| {
                let (warmer, wetter) = crate::warmth::by_the_sun(sunny);
                erosion::Here::under(0.24 + wetter, 9.0 + warmer).plants
            };
            Measured(grows(-1.0), grows(1.0))
        }
        (Law::Light, "Fungi") => {
            Except("shines only where there is little light: drawn, and not measured here")
        }
        (Law::Light, "Water under the ground" | "Caves" | "Water in caves") => {
            Except("no light comes there but its own")
        }

        // ---- Charge.
        (Law::Charge, "Ash and smoke") => Except(
            "charges itself as it rises, by its ash and by ice: drawn, and not measured here",
        ),
        (Law::Charge, "Air and clouds") => {
            Except("charged by the ice in the cloud: drawn, and not measured here")
        }
        (Law::Charge, "Whoever walks there" | "Trees" | "Conifers") => {
            State::Owes("lightning does not strike it")
        }
        (Law::Charge, "Crystals") => State::Owes("pressed, it gives no spark"),
        (Law::Charge, _) => Except("charge does nothing to it that one could see"),

        // ---- Sound.
        (Law::Sound, "Rivers and creeks" | "Water in caves") => {
            let brook = |watts: f64| sound::at_a_distance(sound::of_falling(watts), 10.0);
            Measured(brook(1.0e3), brook(1.0e7))
        }
        (Law::Sound, "Waves of the sea") => {
            let shore = |high: f64| {
                let watts = sound::surf(high, 8.0, pull.get()) * 60.0;
                sound::at_a_distance(sound::of_falling(watts), 30.0)
            };
            Measured(shore(0.3), shore(3.0))
        }
        (Law::Sound, "Rain and wet ground") => Measured(sound::of_rain(1.0), sound::of_rain(40.0)),
        (Law::Sound, "Caves") => Measured(
            sound::rings(60.0, 90.0, 10.0),
            sound::rings(8500.0, 2500.0, 10.0),
        ),
        (
            Law::Sound,
            "Air and clouds"
            | "Trees"
            | "Conifers"
            | "Bushes"
            | "Ferns and fronds"
            | "Creepers"
            | "Palms"
            | "Canes"
            | "What hangs down cliffs",
        ) => Measured(sound::of_wind(3.0), sound::of_wind(20.0)),
        (Law::Sound, "Grass and herbs") => {
            let grass = |wind: f64| sound::meadow::of_grass(wind, 0.6);
            Measured(grass(3.0), grass(20.0))
        }
        (Law::Sound, "Snow") => {
            Except("falls without a sound, and swallows others: heard, and not measured here")
        }
        (Law::Sound, "Lava") => {
            Except("grumbles by how fast it runs: heard, and not measured here")
        }
        (Law::Sound, "Ash and smoke") => {
            Measured(sound::of_eruption(3.0, 1.0), sound::of_eruption(20.0, 1.0))
        }
        (Law::Sound, "Loose rocks" | "Cliffs and overhangs") => {
            State::Owes("what rolls or comes down is not heard yet")
        }
        (Law::Sound, "What falls from the sky") => State::Owes("its blow is not heard yet"),
        (Law::Sound, "Whoever walks there") => {
            Except("treads by its weight on what lies there: heard, and not measured here")
        }
        (Law::Sound, _) => Except("lies still, and has no voice of its own"),

        (Law::Strength, _) => State::Owes("nothing breaks it"),
        (Law::Rest, _) => State::Owes("does not slide, nor lie as steep as it can"),
        (Law::Pressure, _) => State::Owes("how deep or high it is presses it no more or less"),
        (Law::Floating, _) => State::Owes("neither floats nor sinks by its weight"),
        (Law::Motion, _) => State::Owes("nothing that strikes it moves it"),
        (Law::Light, _) => State::Owes("light does nothing to it"),
        (Law::Chemistry, _) => State::Owes("nothing burns, rusts, rots or dissolves it"),
        (Law::Time, _) => State::Owes("does not age by the system all else does"),
        (Law::Gravity | Law::Wind | Law::Heat | Law::Water, _) => {
            unreachable!("held in `laws.rs`")
        }
    }
}
