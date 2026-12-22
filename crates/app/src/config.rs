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
    /// Reads and checks settings. Errors are written for a person, not a programmer.
    pub fn parse(text: &str) -> Result<Self, String> {
        // Settings missing from an older file keep their built-in values.
        let mut table: toml::Table = toml::from_str(DEFAULT_TEXT).map_err(|e| e.to_string())?;
        let mut own: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        // No longer used, but still present in files from earlier versions.
        for (section, name) in [("planet", "detail"), ("benchmark", "blocks")] {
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
            Config::parse("[window]\nwidth = 800\n[planet]\ndetail = 4\n[benchmark]\nblocks = 9\n")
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
}
