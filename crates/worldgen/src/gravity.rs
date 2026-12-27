//! Gravity, as one system.
//!
//! A world has one pull at its ground, and carries it itself: a planet and
//! each moon that can be stood on ([`crate::terrain::Planet::gravity`]).
//! Everything that depends on gravity asks the world below for its [`Pull`]
//! and takes its numbers from the rules here. Nothing else may hold a pull
//! of its own, or write Earth's as a number: a test at the foot of this page
//! reads the source and fails if anything does. The drawing code has the
//! same rules in `gravity.wgsl` and is handed the same pull.
//!
//! Each rule is the simplest true one, and says what it leaves out.

use crate::heavens::air::Air;
use glam::DVec3;

/// Newton's constant, in m³ / (kg s²).
pub const G: f64 = 6.674_30e-11;

/// Earth's pull at its ground, in m/s². The measure the rules are given in.
pub const EARTH: f64 = 9.81;

/// How much colder air is for each metre of height, on Earth: 6.5 degrees a
/// kilometre, the mean of the weather layer.
const EARTH_COOLS: f64 = 0.0065;

/// Metres: where Earth's weather ends. A stand-in of one number for what in
/// truth runs from 8 km at the poles to 17 km at the equator.
const EARTH_WEATHER_TOP: f64 = 12_000.0;

/// Metres: the tallest a mountain stands on Earth from its foot before the
/// rock under it gives way (Mauna Kea, from the sea floor).
const EARTH_TALLEST: f64 = 10_000.0;

/// The drag of the ground on a liquid that tumbles over it, as a share of
/// the weight of its speed. A stand-in of one number for beds from smooth
/// rock to boulders.
pub const BED: f64 = 0.01;

/// Metres: how high the walker leaps on Earth.
const EARTH_LEAP: f64 = 1.2;

/// Metres: the height over which Earth's air thins to about a third. The
/// value taken by those who reckon what falls through it.
const EARTH_AIR_THINS: f64 = 8_000.0;

/// Metres: the widest a crater on Earth stays a plain bowl. Wider, its
/// walls slide in and its floor springs up into a hill or a ring.
const EARTH_BOWLS_END: f64 = 3_200.0;

/// The pull of a world at its ground, in m/s².
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pull(pub f64);

impl Pull {
    pub const EARTH: Pull = Pull(EARTH);

    /// In m/s², never nothing.
    pub fn get(self) -> f64 {
        self.0.max(0.01)
    }

    /// Against Earth's: 1 on Earth.
    pub fn against_earth(self) -> f64 {
        self.get() / EARTH
    }

    /// Degrees colder for each metre of height. Rising air cools by the work
    /// it does against the pull, so in proportion to it. That is exact for
    /// dry air; for the wet air of the weather it is taken to hold.
    pub fn cools(self) -> f64 {
        EARTH_COOLS * self.against_earth()
    }

    /// How much higher everything in the air reaches than on Earth: air of
    /// one warmth thins over a height in inverse proportion to the pull.
    pub fn reach(self) -> f64 {
        1.0 / self.against_earth()
    }

    /// Metres: where the weather ends.
    pub fn weather_top(self) -> f64 {
        EARTH_WEATHER_TOP * self.reach()
    }

    /// Metres: the height over which the air thins to about a third. Air of
    /// one warmth thins over a height in inverse proportion to the pull.
    /// Leaves out how warm the air is.
    pub fn air_thins(self) -> f64 {
        EARTH_AIR_THINS * self.reach()
    }

    /// Metres: the widest a crater stays a plain bowl. Rock holds a wall up
    /// against its weight, so in inverse proportion to the pull: about 20 km
    /// on a moon like ours. Leaves out what the ground is made of: on ice
    /// bowls end sooner.
    pub fn bowls_end(self) -> f64 {
        EARTH_BOWLS_END / self.against_earth()
    }

    /// The speed at which something falls through air, given its speed on
    /// Earth: weight against the air's drag, which goes with the square of
    /// the speed. Air as thick as Earth's at the ground is assumed.
    pub fn falls(self, on_earth: f64) -> f64 {
        on_earth * self.against_earth().sqrt()
    }

    /// Metres: the tallest a mountain can stand from its foot. In inverse
    /// proportion to the pull: about 26 km on Mars (Olympus Mons).
    pub fn tallest(self) -> f64 {
        EARTH_TALLEST * EARTH / self.0.max(0.1)
    }

    /// How many times as thick lava lies as it would on Earth. A stiff
    /// flow stops where the pull along the slope no longer overcomes its
    /// stiffness: thickness = stiffness / (density × pull × sine of the
    /// slope). So the same lava on the same slope lies thicker in inverse
    /// proportion to the pull. Left out: that a thicker flow keeps its heat
    /// longer and so runs further, and that gas swells lava more where the
    /// air is thin.
    pub fn lava_lies(self) -> f64 {
        (EARTH / self.get()).clamp(0.3, 6.0)
    }

    /// Metres a second: how fast a sheet of thick liquid creeps down a
    /// slope, taken through its depth. The weight along the slope against
    /// the liquid's stiffness: density × pull × sine × depth² / (3 ×
    /// stiffness), with the stiffness in Pa·s. In proportion to the pull.
    /// True while the liquid slides in layers; a thin liquid tumbles long
    /// before, and then [`Pull::rushes`] holds. Left out: banks at its
    /// sides, which slow a narrow stream.
    pub fn creeps(self, depth: f64, sine: f64, density: f64, stiffness: f64) -> f64 {
        density * self.get() * sine * depth * depth / (3.0 * stiffness.max(1.0e-6))
    }

    /// Metres a second: how fast a liquid that tumbles runs down a slope,
    /// its weight along the slope against the drag of its bed:
    /// √(pull × depth × sine / roughness). With the square root of the pull.
    /// The bed's roughness is one number for all ground ([`BED`]).
    pub fn rushes(self, depth: f64, sine: f64) -> f64 {
        (self.get() * depth * sine / BED).sqrt()
    }

    /// Metres a second: how fast a liquid runs down a slope, the lesser of
    /// creeping and rushing.
    pub fn runs(self, depth: f64, sine: f64, density: f64, stiffness: f64) -> f64 {
        self.creeps(depth, sine, density, stiffness)
            .min(self.rushes(depth, sine))
    }

    /// Pa: how hard a column of the given density and height presses at its
    /// foot: density × pull × height. In proportion to the pull.
    pub fn presses(self, density: f64, height: f64) -> f64 {
        density * self.get() * height
    }

    /// Pa: how hard something of a mass in kilograms presses on what it
    /// stands on, over so many square metres. In proportion to the pull.
    pub fn stands_with(self, mass: f64, area: f64) -> f64 {
        mass * self.get() / area.max(1.0e-6)
    }

    /// Metres: how deep a liquid that has a strength must stand on a slope
    /// before it moves at all: strength / (density × pull × sine), with the
    /// strength in Pa. In inverse proportion to the pull; this is the law
    /// that [`Pull::lava_lies`] gives as a ratio. A liquid without a
    /// strength moves at any depth.
    pub fn holds(self, strength: f64, density: f64, sine: f64) -> f64 {
        strength / (density * self.get() * sine.max(1.0e-6))
    }

    /// The pull at one spot at one moment, in m/s²: the world's own, less
    /// what the bodies in its sky take away or add. A body overhead or
    /// underfoot lightens what stands there by twice what one on the horizon
    /// makes it heavier: the same stretching that raises the tide. `up` is
    /// the spot's direction from the centre; the bodies are those of
    /// [`crate::heavens::Sky::pulls`], whose height is the rise of the sea
    /// under each (so the setting that makes tides stronger than physics
    /// gives them makes this stronger too).
    ///
    /// On Earth the moon overhead takes a nine-millionth of a body's weight.
    /// Not in it: while standing on a moon, the planet's pull on the one who
    /// stands there (the sky from a moon lists no bodies yet).
    pub fn felt(self, radius: f64, up: DVec3, bodies: &[crate::heavens::Pull]) -> f64 {
        let taken: f64 = bodies
            .iter()
            .map(|b| {
                let c = b.towards.dot(up);
                b.height / radius * (3.0 * c * c - 1.0)
            })
            .sum();
        self.get() * (1.0 - taken)
    }

    /// Every rule that gives one number, by name, with its value under this
    /// pull and its measure. For the tool that prints them
    /// (`cargo run -p tc-worldgen --example pull`), and so that whoever adds
    /// a rule lists it where it can be seen beside the others.
    pub fn told(self) -> Vec<(&'static str, f64, &'static str)> {
        vec![
            ("pull at the ground", self.get(), "m/s²"),
            ("against Earth's", self.against_earth(), "times"),
            (
                "air cools with height by",
                self.cools() * 1000.0,
                "degrees a km",
            ),
            (
                "air and weather reach",
                self.reach(),
                "times as high as on Earth",
            ),
            ("the weather ends at", self.weather_top(), "m"),
            ("rain (9 m/s on Earth) falls at", self.falls(9.0), "m/s"),
            ("snow (1.3 m/s on Earth) falls at", self.falls(1.3), "m/s"),
            ("the tallest mountain stands", self.tallest(), "m"),
            ("the air thins to a third over", self.air_thins(), "m"),
            ("craters stay plain bowls up to", self.bowls_end(), "m wide"),
            ("lava lies", self.lava_lies(), "times as thick as on Earth"),
            (
                "runny lava, 2 m on 1 in 10, runs at",
                self.runs(2.0, 0.1, 2600.0, 1000.0),
                "m/s",
            ),
            (
                "stiff lava (100 kPa) stops on it at",
                self.holds(1.0e5, 2400.0, 0.1),
                "m deep",
            ),
            (
                "a walker of 80 kg on one foot presses with",
                self.stands_with(80.0, 0.02) / 1000.0,
                "kPa",
            ),
            (
                "a metre of lava presses at its foot with",
                self.presses(2600.0, 1.0) / 1000.0,
                "kPa",
            ),
            (
                "water, 1 m on 1 in 100, runs at",
                self.runs(1.0, 0.01, 1000.0, 0.001),
                "m/s",
            ),
            (
                "a leap carries",
                leap() * leap() / (2.0 * self.get()),
                "m high",
            ),
            (
                "a trunk of wood 30 cm through stands",
                f64::from(crate::strand::stands(
                    crate::strand::Stuff::stem(1.0),
                    0.3,
                    self.get() as f32,
                    1.0,
                )),
                "m tall at most",
            ),
            (
                "waves under a wind of 10 m/s stand",
                0.21 * 100.0 / self.get(),
                "m high",
            ),
        ]
    }

    /// The air of a world like Earth's but with this pull: as much higher as
    /// it reaches, and as much more of it over each spot. The pressure at
    /// the ground is taken to be Earth's.
    pub fn air(self, earths: Air) -> Air {
        let reach = self.reach();
        Air {
            clear: earths.clear * reach,
            dust: earths.dust * reach,
            ozone: earths.ozone * reach,
            ozone_height: earths.ozone_height * reach,
            ozone_reach: earths.ozone_reach * reach,
            height: earths.height * reach,
            dust_height: earths.dust_height * reach,
            ..earths
        }
    }
}

/// The speed, in m/s, at which the walker leaves the ground in a leap. Legs
/// are the same everywhere, so this does not depend on the pull; how high it
/// carries does, since the world then pulls back.
pub fn leap() -> f64 {
    (2.0 * EARTH * EARTH_LEAP).sqrt()
}

/// Metres: how far from a body of the given mass something circles it in the
/// given time. Kepler's third law. A world's year and its distance from its
/// sun are one fact, not two: the year is set, the distance follows.
pub fn orbit(mass: f64, period: f64) -> f64 {
    (G * mass * period * period / (4.0 * std::f64::consts::PI.powi(2))).cbrt()
}

impl crate::terrain::Planet {
    /// The pull of this world, with the rules that follow from it.
    pub fn pull(&self) -> Pull {
        Pull(self.gravity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world like ours under a sun like ours, with this engine's moons.
    fn like_ours() -> crate::heavens::Settings {
        let year = 365.25 * 86_400.0;
        crate::heavens::Settings {
            seed: 1,
            day: 86_164.0,
            year,
            tilt: 23.44f64.to_radians(),
            planet_radius: 6_371_000.0,
            gravity: EARTH,
            sun_distance: orbit(1.989e30, year),
            sun_radius: 6.957e8,
            sun_mass: 1.989e30,
            tide_strength: 1.0,
            moon: crate::heavens::MoonSettings {
                radius: 1_737_400.0,
                density: 3344.0,
                distance: 210.0e6,
                family: crate::heavens::FAMILY.to_vec(),
            },
        }
    }

    #[test]
    fn on_earth_every_rule_gives_earths_number() {
        let p = Pull::EARTH;
        assert_eq!(p.against_earth(), 1.0);
        assert_eq!(p.cools(), 0.0065);
        assert_eq!(p.reach(), 1.0);
        assert_eq!(p.weather_top(), 12_000.0);
        assert_eq!(p.falls(9.0), 9.0);
        assert_eq!(p.tallest(), 10_000.0);
        assert_eq!(p.air_thins(), 8_000.0);
        assert_eq!(p.bowls_end(), 3_200.0);
        // On a moon like ours bowls reach 15 to 20 km.
        let moon = Pull(1.62).bowls_end();
        assert!(moon > 15_000.0 && moon < 20_500.0, "{moon}");
        assert_eq!(p.lava_lies(), 1.0);
        // Runny lava two metres deep on a slope of one in ten: 3.4 m/s,
        // as rivers of lava near their vents are seen to run.
        assert!((p.runs(2.0, 0.1, 2600.0, 1000.0) - 3.40).abs() < 0.01);
        // A stiff flow stops some forty metres thick on that slope.
        assert!((p.holds(1.0e5, 2400.0, 0.1) - 42.5).abs() < 0.1);
        // A walker of 80 kg on one foot: some 39 kPa.
        assert!((p.stands_with(80.0, 0.02) - 39_240.0).abs() < 1.0);
        assert!((Pull(1.62).stands_with(80.0, 0.02) - 6_480.0).abs() < 1.0);
        // Ten metres of water press with about one more air.
        assert!((p.presses(1000.0, 10.0) - 98_100.0).abs() < 1.0);
        assert!((Pull(3.72).presses(1000.0, 10.0) - 37_200.0).abs() < 1.0);
        // A metre of water on a slope of one in a hundred: 3.1 m/s.
        assert!((p.runs(1.0, 0.01, 1000.0, 0.001) - 3.13).abs() < 0.01);
        let air = Air::like_earth(6_371_000.0);
        let same = p.air(air);
        assert_eq!(same.height, air.height);
        assert_eq!(same.clear, air.clear);
        assert_eq!(same.ozone_height, air.ozone_height);
    }

    #[test]
    fn a_light_world_and_a_heavy_one() {
        // The moon that is like ours: a sixth of Earth's pull.
        let moon = Pull(1.62);
        // A leap of 1.2 m on Earth carries 7.3 m there.
        let high = leap() * leap() / (2.0 * moon.get());
        assert!((high - 7.27).abs() < 0.02, "{high}");
        assert!((moon.weather_top() - 72_667.0).abs() < 10.0);
        assert!((moon.cools() - 0.001_073).abs() < 1.0e-6);
        assert!((moon.falls(9.0) - 3.66).abs() < 0.01);
        assert!((Pull(3.72).tallest() - 26_371.0).abs() < 1.0);
        // Lava on Mars lies more than two and a half times as thick.
        assert!((Pull(3.72).lava_lies() - 2.637).abs() < 0.001);
        // On Mars thick lava creeps in proportion to the pull, water rushes
        // with its square root, and a stiff flow stands deeper before it
        // moves, in inverse proportion.
        let mars = Pull(3.72);
        let ratio = mars.against_earth();
        let (e, m) = (Pull::EARTH, mars);
        assert!(
            (m.creeps(2.0, 0.1, 2600.0, 1000.0) / e.creeps(2.0, 0.1, 2600.0, 1000.0) - ratio).abs()
                < 1.0e-9
        );
        assert!((m.rushes(1.0, 0.01) / e.rushes(1.0, 0.01) - ratio.sqrt()).abs() < 1.0e-9);
        assert!(
            (m.holds(1.0e5, 2400.0, 0.1) / e.holds(1.0e5, 2400.0, 0.1) - 1.0 / ratio).abs()
                < 1.0e-9
        );
        // Twice Earth's pull: air half as high, cooling twice as fast with
        // height, rain falling 1.41 times as fast, mountains half as tall.
        let heavy = Pull(2.0 * EARTH);
        assert_eq!(heavy.weather_top(), 6_000.0);
        assert_eq!(heavy.cools(), 0.013);
        assert!((heavy.falls(9.0) - 12.73).abs() < 0.01);
        assert_eq!(heavy.tallest(), 5_000.0);
        assert_eq!(heavy.air(Air::like_earth(6_371_000.0)).height, 7_000.0);
    }

    #[test]
    fn the_bodies_in_the_sky_change_what_is_felt() {
        use crate::heavens::Pull as Body;
        let r = 6_371_000.0;
        let overhead = [Body {
            towards: DVec3::Y,
            height: r * 1.0e-7,
        }];
        let g = Pull::EARTH.felt(r, DVec3::Y, &overhead);
        assert!((g / EARTH - (1.0 - 2.0e-7)).abs() < 1.0e-12, "{g}");
        // The same underfoot; and heavier by half as much with it on the horizon.
        assert_eq!(Pull::EARTH.felt(r, -DVec3::Y, &overhead), g);
        let side = Pull::EARTH.felt(r, DVec3::X, &overhead);
        assert!((side / EARTH - (1.0 + 1.0e-7)).abs() < 1.0e-12);
        assert_eq!(Pull::EARTH.felt(r, DVec3::Y, &[]), EARTH);
        // This world's moons and sun, as they stand at some moment: about a
        // millionth, never more than a hundred-thousandth.
        let h = crate::heavens::Heavens::new(like_ours(), DVec3::X);
        let sky = h.at(12_345.0);
        let felt = Pull::EARTH.felt(r, DVec3::X, &sky.pulls);
        assert!(
            felt != EARTH && (felt / EARTH - 1.0).abs() < 1.0e-5,
            "{felt}"
        );
    }

    #[test]
    fn the_year_and_the_suns_distance_are_one_fact() {
        let s = like_ours();
        let again = std::f64::consts::TAU * (s.sun_distance.powi(3) / (G * s.sun_mass)).sqrt();
        assert!((again / s.year - 1.0).abs() < 1.0e-12);
        // Earth's own: a year of 365.25 days puts it 149.6 million km out.
        assert!((orbit(1.989e30, 365.25 * 86_400.0) / 1.496e11 - 1.0).abs() < 1.0e-3);
    }

    /// The drawing code's page of rules is kept like this one: its numbers
    /// are read out of it and set against these.
    #[test]
    fn the_two_pages_of_rules_agree() {
        let page = include_str!("../../render/src/gravity.wgsl");
        let number_after = |what: &str| -> f64 {
            let at = page
                .find(what)
                .unwrap_or_else(|| panic!("gravity.wgsl has no `{what}`"));
            let rest = &page[at + what.len()..];
            let end = rest
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .unwrap();
            rest[..end].parse().unwrap()
        };
        assert_eq!(number_after("const EARTH_PULL = "), EARTH);
        assert_eq!(
            number_after("fn world_cools() -> f32 {\n    return "),
            EARTH_COOLS
        );
        assert_eq!(
            number_after("fn world_weather_top() -> f32 {\n    return "),
            EARTH_WEATHER_TOP
        );
        // Each rule of one number that the drawing code needs is there.
        for rule in [
            "world_pull",
            "world_against_earth",
            "world_cools",
            "world_reach",
            "world_weather_top",
            "world_falls",
        ] {
            assert!(
                page.contains(&format!("fn {rule}(")),
                "gravity.wgsl lacks {rule}"
            );
        }
    }

    #[test]
    fn every_rule_is_told() {
        let told = Pull::EARTH.told();
        let of = |name: &str| told.iter().find(|t| t.0 == name).unwrap().1;
        assert_eq!(of("pull at the ground"), EARTH);
        assert_eq!(of("the weather ends at"), 12_000.0);
        assert!((of("a leap carries") - 1.2).abs() < 1.0e-9);
        assert!((of("waves under a wind of 10 m/s stand") - 2.14).abs() < 0.01);
        // Under a sixth of the pull the same trunk stands taller, the leap
        // carries six times as high, and the weather ends six times as high.
        let light = Pull(EARTH / 6.0).told();
        let there = |name: &str| light.iter().find(|t| t.0 == name).unwrap().1;
        assert!((there("a leap carries") - 7.2).abs() < 1.0e-9);
        assert!((there("the weather ends at") - 72_000.0).abs() < 1.0e-6);
        assert!(
            there("a trunk of wood 30 cm through stands")
                > of("a trunk of wood 30 cm through stands")
        );
    }

    /// Gravity is one system: no page but the two of rules may write Earth's
    /// pull, or its cooling with height, as a number.
    #[test]
    fn nothing_brings_a_pull_of_its_own() {
        fn walk(dir: &std::path::Path, found: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                let name = path.file_name().unwrap().to_string_lossy().to_string();
                if path.is_dir() {
                    if name != "target" {
                        walk(&path, found);
                    }
                    continue;
                }
                let source = name.ends_with(".rs") || name.ends_with(".wgsl");
                if !source || name == "gravity.rs" || name == "gravity.wgsl" {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap();
                for (n, line) in text.lines().enumerate() {
                    let bare = |what: &str| {
                        line.match_indices(what).any(|(at, _)| {
                            let before = line[..at].chars().next_back();
                            let after = line[at + what.len()..].chars().next();
                            !before.is_some_and(|c| c.is_ascii_digit() || c == '.')
                                && !after.is_some_and(|c| c.is_ascii_digit())
                        })
                    };
                    if bare("9.81") || bare("9.8") || bare("0.0065") {
                        found.push(format!("{}:{}: {}", path.display(), n + 1, line.trim()));
                    }
                    // A new page takes the pull as a `Pull`, with its rules,
                    // not as a bare number to do its own sums with. The
                    // pages that did so before this rule are named.
                    let before = [
                        "waves.rs",
                        "strand.rs",
                        "plates.rs",
                        "terrain.rs",
                        "heavens.rs",
                        "atlas.rs",
                        "evolve.rs",
                        "camera.rs",
                        "config.rs",
                        "planet.rs",
                        "plates_map.rs",
                    ];
                    let takes_a_number =
                        line.contains("gravity: f64") || line.contains("gravity: f32");
                    if takes_a_number && !before.contains(&name.as_str()) {
                        found.push(format!(
                            "{}:{}: takes gravity as a bare number; take a `Pull`: {}",
                            path.display(),
                            n + 1,
                            line.trim()
                        ));
                    }
                }
            }
        }
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        let mut found = Vec::new();
        walk(crates, &mut found);
        assert!(
            found.is_empty(),
            "gravity written as a number outside gravity.rs and gravity.wgsl; ask the world below for its pull instead:\n{}",
            found.join("\n")
        );
    }
}
