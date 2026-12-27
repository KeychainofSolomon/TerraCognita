//! The almanac: every number of a world's sky, on one page.
//!
//! Whoever builds something that depends on the sky (what falls, tides,
//! light, a moon to stand on) needs the same few dozen numbers: how heavy
//! the world is, how fast a thing must go to leave it, where each moon
//! stands and how hard it pulls, where the belt of rubble lies. They are
//! all in the engine already, in [`Heavens`], or follow from it by one of
//! Newton's laws. This page reads them out of the engine and writes them
//! down once, so that nobody types them into a tool of their own and nobody
//! has to go looking.
//!
//! Nothing here is a setting. Change the world's settings and the almanac
//! changes with them. It comes in two forms: [`Almanac::page`] for a person
//! to read, and [`Almanac::data`] as `key = value` lines for a tool to read.
//!
//! Left out: anything the engine does not hold. The green moon is told as
//! the engine has it, at its full weight; that it is a shell world which
//! hides its weight from afar is not in `Heavens` yet.

use crate::gravity::G;
use crate::heavens::Heavens;
use std::f64::consts::{PI, SQRT_2};
use std::fmt::Write;

/// One number, with the name a tool asks for it by.
#[derive(Clone, Debug)]
pub struct Line {
    pub key: String,
    pub what: &'static str,
    pub value: f64,
    pub measure: &'static str,
}

/// The numbers of one body.
#[derive(Clone, Debug)]
pub struct Chapter {
    pub title: String,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug)]
pub struct Almanac {
    pub chapters: Vec<Chapter>,
}

const KM: f64 = 1000.0;
const DAY: f64 = 86_400.0;

/// The speed that just carries a thing away for good, from this far out of
/// a mass.
fn leaves(mass: f64, from: f64) -> f64 {
    (2.0 * G * mass / from).sqrt()
}

/// The speed of a round orbit this far out of a mass.
fn circles(mass: f64, at: f64) -> f64 {
    (G * mass / at).sqrt()
}

/// How far a small body's own pull holds things against the pull of the
/// great one it circles. Beyond this, what orbits it is drawn off.
fn holds(mass: f64, great: f64, distance: f64) -> f64 {
    distance * (mass / (3.0 * great)).cbrt()
}

/// How heavy a ball is for its size, in kg/m³.
fn heaviness(mass: f64, radius: f64) -> f64 {
    mass / (4.0 / 3.0 * PI * radius.powi(3))
}

impl Almanac {
    pub fn of(heavens: &Heavens) -> Self {
        let s = &heavens.settings;
        let world = s.gravity * s.planet_radius.powi(2) / G;
        let old = &s.moon;
        let mut chapters = Vec::new();
        let line = |key: String, what, value, measure| Line {
            key,
            what,
            value,
            measure,
        };

        // The world itself.
        let round_the_sun = circles(s.sun_mass, s.sun_distance);
        let off = leaves(world, s.planet_radius);
        let w = |k: &str, what, value, measure| line(format!("world.{k}"), what, value, measure);
        chapters.push(Chapter {
            title: "The world".into(),
            lines: vec![
                w(
                    "radius",
                    "From its middle to its ground",
                    s.planet_radius / KM,
                    "km",
                ),
                w("pull", "Pull at its ground", s.gravity, "m/s²"),
                w("mass", "Its weight", world, "kg"),
                w(
                    "heaviness",
                    "How heavy for its size",
                    heaviness(world, s.planet_radius),
                    "kg/m³",
                ),
                w("day", "One turn", s.day / 3600.0, "hours"),
                w("year", "One round of the sun", s.year / DAY, "days"),
                w("tilt", "Tilt of its axis", s.tilt.to_degrees(), "degrees"),
                w(
                    "turns_at",
                    "Speed of the ground at the equator, from its turning",
                    2.0 * PI * s.planet_radius / s.day / KM,
                    "km/s",
                ),
                w(
                    "leaves_at",
                    "Speed that leaves it for good, from the ground",
                    off / KM,
                    "km/s",
                ),
                w(
                    "circles_at",
                    "Speed of a round orbit just over the ground",
                    circles(world, s.planet_radius) / KM,
                    "km/s",
                ),
                w(
                    "holds_to",
                    "How far its pull holds against the sun's",
                    holds(world, s.sun_mass, s.sun_distance) / KM,
                    "km",
                ),
                w(
                    "round_the_sun",
                    "Its speed round the sun",
                    round_the_sun / KM,
                    "km/s",
                ),
                w(
                    "slowest_fall",
                    "Slowest that anything from far off can arrive",
                    off / KM,
                    "km/s",
                ),
                w(
                    "fastest_fall",
                    "Fastest: met head on, on the swiftest path the sun allows",
                    ((round_the_sun * (1.0 + SQRT_2)).powi(2) + off * off).sqrt() / KM,
                    "km/s",
                ),
                w(
                    "tears_loose_within",
                    "A loose heap as heavy as the old moon is pulled apart within",
                    2.44 * s.planet_radius
                        * (heaviness(world, s.planet_radius) / old.density).cbrt()
                        / KM,
                    "km",
                ),
                w(
                    "tears_solid_within",
                    "A solid body of that kind is pulled apart within",
                    1.26 * s.planet_radius
                        * (heaviness(world, s.planet_radius) / old.density).cbrt()
                        / KM,
                    "km",
                ),
            ],
        });

        // The sun.
        let u = |k: &str, what, value, measure| line(format!("sun.{k}"), what, value, measure);
        chapters.push(Chapter {
            title: "The sun".into(),
            lines: vec![
                u("mass", "Its weight", s.sun_mass, "kg"),
                u(
                    "radius",
                    "From its middle to its face",
                    s.sun_radius / KM,
                    "km",
                ),
                u("distance", "How far off", s.sun_distance / KM, "km"),
                u(
                    "width",
                    "Its width in the sky",
                    (2.0 * (s.sun_radius / s.sun_distance).atan()).to_degrees(),
                    "degrees",
                ),
            ],
        });

        // The old moon, of which the moons of today are pieces.
        let whole = old.density * 4.0 / 3.0 * PI * old.radius.powi(3);
        let kept: f64 = heavens.moons.iter().map(|m| m.mass).sum();
        let o = |k: &str, what, value, measure| line(format!("old_moon.{k}"), what, value, measure);
        chapters.push(Chapter {
            title: "The old moon, before it came apart".into(),
            lines: vec![
                o("mass", "Its weight", whole, "kg"),
                o(
                    "radius",
                    "From its middle to its ground",
                    old.radius / KM,
                    "km",
                ),
                o("heaviness", "How heavy for its size", old.density, "kg/m³"),
                o(
                    "kept",
                    "Share of it that is in the moons of today",
                    kept / whole,
                    "of 1",
                ),
                o(
                    "lost",
                    "Weight of what is not: fallen, flown off, or rubble",
                    whole - kept,
                    "kg",
                ),
            ],
        });

        // Each moon.
        for (i, m) in heavens.moons.iter().enumerate() {
            let a = m.orbit.a;
            let pull = G * m.mass / m.radius.powi(2);
            let n = i + 1;
            let l =
                |k: &str, what, value, measure| line(format!("moon.{n}.{k}"), what, value, measure);
            chapters.push(Chapter {
                title: format!("Moon {n}: {}", m.row.name),
                lines: vec![
                    l("share", "Share of the old moon", m.row.share, "of 1"),
                    l("mass", "Its weight", m.mass, "kg"),
                    l(
                        "radius",
                        "From its middle to its ground",
                        m.radius / KM,
                        "km",
                    ),
                    l("distance", "How far off, on average", a / KM, "km"),
                    l("nearest", "Nearest", m.orbit.perigee() / KM, "km"),
                    l("farthest", "Farthest", m.orbit.apogee() / KM, "km"),
                    l(
                        "oval",
                        "How oval its path is (0: a circle)",
                        m.orbit.e,
                        "of 1",
                    ),
                    l(
                        "tilt",
                        "Tilt of its path to the world's equator",
                        m.row.tilt,
                        "degrees",
                    ),
                    l(
                        "node",
                        "Where its path rises through the equator",
                        m.row.node,
                        "degrees",
                    ),
                    l(
                        "ahead",
                        "Its place on its path at the start, ahead of the first moon",
                        m.row.ahead,
                        "degrees",
                    ),
                    l(
                        "month",
                        "One round of the world",
                        m.orbit.period() / DAY,
                        "days",
                    ),
                    l(
                        "speed",
                        "Its speed on its path",
                        a * m.orbit.mean_motion / KM,
                        "km/s",
                    ),
                    l(
                        "width",
                        "Its width in the world's sky",
                        (2.0 * (m.radius / a).atan()).to_degrees(),
                        "degrees",
                    ),
                    l("tide", "Tide it raises on the open sea", m.tide, "m"),
                    l("pull", "Pull at its ground", pull, "m/s²"),
                    l(
                        "leaves_at",
                        "Speed that leaves it for good, from its ground",
                        leaves(m.mass, m.radius) / KM,
                        "km/s",
                    ),
                    l(
                        "holds_to",
                        "How far its pull holds against the world's",
                        holds(m.mass, world, a) / KM,
                        "km",
                    ),
                    l(
                        "world_leaves_at",
                        "Speed that leaves the world for good, from this far out",
                        leaves(world, a) / KM,
                        "km/s",
                    ),
                    l("heat", "Heat from within", m.heat, "W/m²"),
                    l("air", "Air at its ground", m.row.air, "bar"),
                    l(
                        "water",
                        "Share of its ground under water",
                        m.row.water,
                        "of 1",
                    ),
                    l("ice", "Share of its ground under ice", m.row.ice, "of 1"),
                ],
            });
        }

        // The belt: the last of the rubble, along the first moon's path.
        if let Some(first) = heavens.moons.first() {
            let a = first.orbit.a;
            // A grain let fall from the belt: its path has its far end at
            // the belt and its near end at the ground.
            let lands = (G * world * (2.0 / s.planet_radius - 2.0 / (a + s.planet_radius))).sqrt();
            let b = |k: &str, what, value, measure| line(format!("belt.{k}"), what, value, measure);
            chapters.push(Chapter {
                title: format!("The belt of rubble, along the path of {}", first.row.name),
                lines: vec![
                    b("distance", "How far off", a / KM, "km"),
                    b(
                        "tilt",
                        "Tilt of its plane to the world's equator",
                        first.row.tilt,
                        "degrees",
                    ),
                    b(
                        "node",
                        "Where its plane rises through the equator",
                        first.row.node,
                        "degrees",
                    ),
                    b(
                        "round",
                        "One round of the world",
                        first.orbit.period() / DAY,
                        "days",
                    ),
                    b(
                        "speed",
                        "Speed of the rubble on its way",
                        circles(world, a) / KM,
                        "km/s",
                    ),
                    b(
                        "lands_at",
                        "Speed at which a grain let fall from it meets the ground",
                        lands / KM,
                        "km/s",
                    ),
                ],
            });
        }

        Self { chapters }
    }

    /// One number, by its key.
    pub fn get(&self, key: &str) -> Option<f64> {
        self.chapters
            .iter()
            .flat_map(|c| &c.lines)
            .find(|l| l.key == key)
            .map(|l| l.value)
    }

    /// For a person to read.
    pub fn page(&self) -> String {
        let mut text = String::from(
            "THE ALMANAC OF THIS WORLD'S SKY\n\
             Read out of the engine. Change the settings and it changes with them.\n",
        );
        for c in &self.chapters {
            let _ = write!(text, "\n{}\n", c.title.to_uppercase());
            for l in &c.lines {
                let _ = writeln!(
                    text,
                    "  {:<66}{:>14} {}",
                    l.what,
                    figure(l.value),
                    l.measure
                );
            }
        }
        text
    }

    /// For a tool to read: `key = value`, one to a line. Lines that begin
    /// with `#` say what follows.
    pub fn data(&self) -> String {
        let mut text = String::from("# The almanac of this world's sky, read out of the engine.\n");
        for c in &self.chapters {
            let _ = write!(text, "\n# {}\n", c.title);
            for l in &c.lines {
                let _ = writeln!(
                    text,
                    "{} = {:e}  # {}; {}",
                    l.key, l.value, l.measure, l.what
                );
            }
        }
        text
    }
}

/// A number as a person writes it: no more digits than mean something.
fn figure(v: f64) -> String {
    let a = v.abs();
    if a == 0.0 {
        "0".into()
    } else if !(1.0e-3..1.0e7).contains(&a) {
        format!("{v:.3e}")
    } else if a >= 1000.0 {
        format!("{v:.0}")
    } else if a >= 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.3}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heavens::{FAMILY, MoonSettings, Settings};
    use glam::DVec3;

    fn almanac() -> Almanac {
        let settings = Settings {
            seed: 1,
            day: 86_164.1,
            year: 365.25 * DAY,
            tilt: 23.44f64.to_radians(),
            planet_radius: 6_371_000.0,
            gravity: crate::gravity::EARTH,
            sun_distance: crate::gravity::orbit(1.989e30, 365.25 * DAY),
            sun_radius: 6.957e8,
            sun_mass: 1.989e30,
            tide_strength: 1.0,
            moon: MoonSettings {
                radius: 1_737_400.0,
                density: 3344.0,
                distance: 210_000_000.0,
                family: FAMILY.to_vec(),
            },
        };
        Almanac::of(&Heavens::new(settings, DVec3::new(0.62, 0.24, 0.75)))
    }

    fn near(a: f64, b: f64, by: f64) -> bool {
        (a - b).abs() <= by
    }

    #[test]
    fn a_world_like_earth_has_earths_numbers() {
        let a = almanac();
        // What is known of Earth.
        assert!(near(a.get("world.leaves_at").unwrap(), 11.19, 0.02));
        assert!(near(a.get("world.circles_at").unwrap(), 7.91, 0.02));
        assert!(near(a.get("world.round_the_sun").unwrap(), 29.78, 0.05));
        assert!(near(a.get("world.fastest_fall").unwrap(), 72.8, 0.3));
        assert!(near(a.get("world.holds_to").unwrap(), 1.5e6, 0.02e6));
        assert!(near(a.get("world.heaviness").unwrap(), 5513.0, 15.0));
        assert!(near(a.get("sun.width").unwrap(), 0.533, 0.003));
    }

    #[test]
    fn the_moons_are_those_of_the_sky() {
        let a = almanac();
        // As `docs/astronomy.md` has them.
        assert!(near(a.get("moon.1.radius").unwrap(), 1379.0, 1.0));
        assert!(near(a.get("moon.1.month").unwrap(), 11.1, 0.1));
        assert!(near(a.get("moon.1.width").unwrap(), 0.75, 0.01));
        assert!(near(a.get("moon.2.month").unwrap(), 3.1, 0.1));
        assert!(near(a.get("moon.4.month").unwrap(), 53.5, 0.5));
        // Two moons on one path keep one month.
        assert_eq!(a.get("moon.1.month"), a.get("moon.3.month"));
        // The pieces and what was lost make up the old moon.
        let whole = a.get("old_moon.mass").unwrap();
        let pieces: f64 = (1..=4)
            .map(|i| a.get(&format!("moon.{i}.mass")).unwrap())
            .sum();
        assert!(near(
            (pieces + a.get("old_moon.lost").unwrap()) / whole,
            1.0,
            1e-12
        ));
    }

    #[test]
    fn what_falls_from_the_belt_is_slower_than_what_falls_from_afar() {
        let a = almanac();
        let from_belt = a.get("belt.lands_at").unwrap();
        assert!(from_belt < a.get("world.slowest_fall").unwrap());
        assert!(from_belt > a.get("world.circles_at").unwrap());
    }

    #[test]
    fn every_key_is_its_own_and_the_two_forms_agree() {
        let a = almanac();
        let keys: Vec<&String> = a
            .chapters
            .iter()
            .flat_map(|c| &c.lines)
            .map(|l| &l.key)
            .collect();
        let mut sorted = keys.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(keys.len(), sorted.len());
        // Every line of the data can be read back to the number it came from.
        let mut read = 0;
        for row in a
            .data()
            .lines()
            .filter(|r| !r.starts_with('#') && !r.is_empty())
        {
            let (key, rest) = row.split_once(" = ").unwrap();
            let value: f64 = rest.split_whitespace().next().unwrap().parse().unwrap();
            let held = a.get(key).unwrap();
            assert!(near(value, held, held.abs() * 1e-6), "{key}");
            read += 1;
        }
        assert_eq!(read, keys.len());
    }
}
