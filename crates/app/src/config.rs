//! Settings, read from `terracognita.toml` next to the program.

use serde::Deserialize;
use std::path::Path;
use tc_render::BackendChoice;

pub const DEFAULT_TEXT: &str = include_str!("../../../config/default.toml");
pub const FILE_NAME: &str = "terracognita.toml";

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub window: Window,
    pub graphics: Graphics,
    pub camera: Camera,
    pub planet: Planet,
    pub terrain: Terrain,
    pub sea: Sea,
    pub time: Time,
    pub sky: Sky,
    pub light: Light,
    pub ground: Ground,
    pub weather: Weather,
    #[serde(default)]
    pub sound: Sound,
    pub moon: Moon,
    pub tides: Tides,

    pub scene: Scene,
    pub benchmark: Benchmark,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Window {
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Graphics {
    pub backend: Backend,
    pub vsync: bool,
    pub max_fps: u32,
    /// Leaves out ornaments while the card cannot keep the pace (`ease.rs`).
    #[serde(default = "yes")]
    pub ease: bool,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    Dx12,
    Vulkan,
}

impl From<Backend> for BackendChoice {
    fn from(b: Backend) -> Self {
        match b {
            Backend::Dx12 => BackendChoice::Dx12,
            Backend::Vulkan => BackendChoice::Vulkan,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Camera {
    pub field_of_view: f32,
    pub mouse_sensitivity: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planet {
    pub seed: u64,
    pub radius: f64,
    pub gravity: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terrain {
    pub quality: f64,
    pub memory_mb: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sea {
    pub wind: f64,
    pub level: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Time {
    pub speed: f64,
    pub day_hours: f64,
    pub year_days: f64,
    pub tilt: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sky {
    pub size: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Light {
    pub glow: f32,
    pub eyes: f32,
    pub shadows: f32,
    pub hollows: f32,
    pub mist: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    pub squares: f32,
}

/// (Files from before there was any sound do not name it.)
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sound {
    pub volume: f32,
}

impl Default for Sound {
    fn default() -> Self {
        Self { volume: 0.6 }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weather {
    pub clouds: f32,
    pub rain: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moon {
    pub radius: f64,
    pub density: f64,
    pub distance: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tides {
    pub strength: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub blocks: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Benchmark {
    pub seconds: f64,
}

/// Puts the values of `from` over those already in `onto`.
fn overlay(onto: &mut toml::Table, from: toml::Table) {
    for (key, value) in from {
        match (onto.get_mut(&key), value) {
            (Some(toml::Value::Table(a)), toml::Value::Table(b)) => overlay(a, b),
            (_, value) => {
                onto.insert(key, value);
            }
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::parse(DEFAULT_TEXT).expect("the built-in settings are checked by a test")
    }
}

impl Config {
    /// The world these settings describe. Working it out takes a few seconds.
    pub fn world(&self) -> tc_worldgen::Planet {
        tc_worldgen::Planet::new(
            self.planet.seed,
            self.planet.radius,
            self.sea.level,
            self.planet.gravity,
        )
    }

    /// Reads and checks settings. Errors are written for a person, not a programmer.
    pub fn parse(text: &str) -> Result<Self, String> {
        // Settings missing from an older file keep their built-in values.
        let mut table: toml::Table = toml::from_str(DEFAULT_TEXT).map_err(|e| e.to_string())?;
        let mut own: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        // No longer used, but still present in files from earlier versions.
        for (section, name) in [
            ("planet", "detail"),
            ("benchmark", "blocks"),
            ("moon", "distance_before"),
            ("moon", "strike_energy"),
            ("moon", "beam_width"),
            ("moon", "pieces"),
        ] {
            if let Some(toml::Value::Table(t)) = own.get_mut(section) {
                t.remove(name);
            }
        }
        overlay(&mut table, own);
        let c: Config = table.try_into().map_err(|e| e.to_string())?;
        let check = |ok: bool, name: &str, range: &str| {
            if ok {
                Ok(())
            } else {
                Err(format!("\"{name}\" must be {range}."))
            }
        };
        check(
            (320..=16384).contains(&c.window.width),
            "width",
            "between 320 and 16384",
        )?;
        check(
            (240..=16384).contains(&c.window.height),
            "height",
            "between 240 and 16384",
        )?;
        check(
            (20.0..=120.0).contains(&c.camera.field_of_view),
            "field_of_view",
            "between 20 and 120",
        )?;
        check(
            (0.05..=20.0).contains(&c.camera.mouse_sensitivity),
            "mouse_sensitivity",
            "between 0.05 and 20",
        )?;
        check(
            (1.0e3..=1.0e8).contains(&c.planet.radius),
            "radius",
            "between 1000 and 100000000",
        )?;
        check(
            (0.1..=100.0).contains(&c.planet.gravity),
            "gravity",
            "between 0.1 and 100",
        )?;
        check(
            (3.0..=10.0).contains(&c.terrain.quality),
            "quality",
            "between 3 and 10",
        )?;
        check(
            (256..=16384).contains(&c.terrain.memory_mb),
            "memory_mb",
            "between 256 and 16384",
        )?;
        check(
            (0.0..=40.0).contains(&c.sea.wind),
            "wind",
            "between 0 and 40",
        )?;
        check(
            (-4000.0..=4000.0).contains(&c.sea.level),
            "level",
            "between -4000 and 4000",
        )?;
        check(
            (0.0..=100_000.0).contains(&c.time.speed),
            "speed",
            "between 0 and 100000",
        )?;
        check(
            (1.0..=1000.0).contains(&c.time.day_hours),
            "day_hours",
            "between 1 and 1000",
        )?;
        check(
            (10.0..=10_000.0).contains(&c.time.year_days),
            "year_days",
            "between 10 and 10000",
        )?;
        check(
            (1.0..=60.0).contains(&c.time.tilt),
            "tilt",
            "between 1 and 60",
        )?;
        check(
            (1.0..=10.0).contains(&c.sky.size),
            "sky size",
            "between 1 and 10",
        )?;
        check(
            (0.0..=3.0).contains(&c.light.glow),
            "glow",
            "between 0 and 3",
        )?;
        for (value, name) in [
            (c.light.shadows, "shadows"),
            (c.light.hollows, "hollows"),
            (c.light.mist, "mist"),
        ] {
            let most = if name == "mist" { 3.0 } else { 1.0 };
            check(
                (0.0..=most).contains(&value),
                name,
                &format!("between 0 and {most}"),
            )?;
        }
        check(
            (0.0..=2.0).contains(&c.light.eyes),
            "eyes",
            "between 0 and 2",
        )?;
        check(
            (1.0e5..=1.0e7).contains(&c.moon.radius),
            "moon radius",
            "between 100000 and 10000000",
        )?;
        check(
            (500.0..=20_000.0).contains(&c.moon.density),
            "density",
            "between 500 and 20000",
        )?;
        check(
            c.moon.distance >= c.planet.radius * 20.0 && c.moon.distance <= 5.0e8,
            "moon distance",
            "at least twenty times the planet's radius, and at most 500000000",
        )?;
        check(
            (0.0..=20.0).contains(&c.tides.strength),
            "tides strength",
            "between 0 and 20",
        )?;
        check(
            c.scene.blocks <= 1_000_000,
            "scene blocks",
            "at most 1000000",
        )?;

        check(
            (1.0..=600.0).contains(&c.benchmark.seconds),
            "seconds",
            "between 1 and 600",
        )?;
        Ok(c)
    }

    /// Sun, moon and tides as the settings describe them.
    pub fn heavens(&self) -> tc_worldgen::heavens::Settings {
        tc_worldgen::heavens::Settings {
            seed: self.planet.seed,
            day: self.time.day_hours * 3600.0,
            year: self.time.year_days * 86_400.0,
            tilt: self.time.tilt.to_radians(),
            planet_radius: self.planet.radius,
            gravity: self.planet.gravity,
            // A sun like ours. How far off it stands follows from the year:
            // the two are one fact.
            sun_distance: tc_worldgen::gravity::orbit(1.989e30, self.time.year_days * 86_400.0),
            sun_radius: 6.957e8,
            sun_mass: 1.989e30,
            tide_strength: self.tides.strength,
            moon: tc_worldgen::heavens::MoonSettings {
                radius: self.moon.radius,
                density: self.moon.density,
                distance: self.moon.distance,
                family: tc_worldgen::heavens::FAMILY.to_vec(),
            },
        }
    }

    /// What keeps light away.
    pub fn shading(&self) -> tc_render::Shading {
        tc_render::Shading {
            shadows: self.light.shadows,
            hollows: self.light.hollows,
            mist: self.light.mist,
        }
    }

    /// How light becomes a picture.
    pub fn exposure(&self) -> tc_render::Exposure {
        tc_render::Exposure {
            glow: self.light.glow,
            adapt: self.light.eyes,
        }
    }

    /// Loads the settings file, creating it with default values if there is none.
    pub fn load(folder: &Path) -> Result<Self, String> {
        let path = folder.join(FILE_NAME);
        match std::fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text).map_err(|e| {
                format!(
                    "There is a mistake in the settings file:\n{}\n\n{e}\n\n\
                     Correct it, or delete the file to go back to the original settings.",
                    path.display()
                )
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if let Err(e) = std::fs::write(&path, DEFAULT_TEXT) {
                    tracing::warn!("could not create {}: {e}", path.display());
                }
                Ok(Self::default())
            }
            Err(e) => Err(format!(
                "Could not read the settings file {}:\n{e}",
                path.display()
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_settings_are_valid() {
        assert_eq!(Config::default().planet.radius, tc_coords::EARTH_RADIUS);
    }

    #[test]
    fn mistakes_are_explained() {
        let e = Config::parse(&DEFAULT_TEXT.replace("vsync = true", "vsink = true")).unwrap_err();
        assert!(e.contains("vsink"), "{e}");
        let e = Config::parse(&DEFAULT_TEXT.replace("= 60.0", "= 500.0")).unwrap_err();
        assert!(e.contains("between 20 and 120"), "{e}");
        let e = Config::parse(&DEFAULT_TEXT.replace("\"dx12\"\n", "\"metal\"\n")).unwrap_err();
        assert!(e.contains("metal") && e.contains("vulkan"), "{e}");
    }

    #[test]
    fn settings_from_an_older_version_still_work() {
        let c =
            Config::parse("[window]\nwidth = 800\n[planet]\ndetail = 4\n[benchmark]\nblocks = 9\n[moon]\npieces = 4\n")
                .unwrap();
        assert_eq!(
            (c.window.width, c.window.height, c.planet.seed),
            (800, 900, 1)
        );
    }

    #[test]
    fn missing_file_is_created_and_broken_file_is_reported() {
        let dir = std::env::temp_dir().join(format!("tc-config-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Config::load(&dir).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join(FILE_NAME)).unwrap(),
            DEFAULT_TEXT
        );
        std::fs::write(dir.join(FILE_NAME), "[window").unwrap();
        assert!(
            Config::load(&dir)
                .unwrap_err()
                .contains("mistake in the settings file")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// One wind for all: the weather that is drawn goes by the day of the
    /// heavens, the world was made by the weather of `Weather::of_world`.
    /// With the settings as they come the two have the same belts and the
    /// same wind in them everywhere.
    #[test]
    fn the_weather_drawn_and_the_worlds_blow_alike() {
        use tc_worldgen::weather::{Settings, Weather};
        let day = Config::default().heavens().day;
        let (drawn, worlds) = (
            Weather::new(Settings {
                seed: 1,
                day,
                radius: 6_371_000.0,
            }),
            Weather::of_world(1, 6_371_000.0),
        );
        for k in 0..2000u32 {
            let y = 1.0 - 2.0 * (f64::from(k) + 0.5) / 2000.0;
            let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
            let up = glam::DVec3::new(r * turn.cos(), y, r * turn.sin());
            assert!(drawn.belt_wind(up).distance(worlds.belt_wind(up)) < 1.0e-9);
        }
    }
}
