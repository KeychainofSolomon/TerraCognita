//! Biomes in two words: a zone (the broad stroke, from warmth) and a cover
//! (what lies within it, from rain and the lie of the land).
//!
//! Simplified on purpose. Warmth and rain are two numbers per place; real
//! climate (winds, rain shadow, rivers) will later replace how they are
//! worked out, and nothing else. The graphics card works out the same
//! numbers in `planet.wgsl`; the two must be changed together.

use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Zone {
    Arctic,
    Boreal,
    Temperate,
    Subtropical,
    Equatorial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cover {
    Ice,
    Rock,
    Desert,
    Steppe,
    Grassland,
    Forest,
    Swamp,
    // Between two others.
    SemiDesert,
    Shrubland,
    Woodland,
    /// Flat shore that the sea floods: salt marsh or mangrove.
    Tidal,
    // Not of this Earth; rare.
    FungalForest,
    Glowmire,
    RedWeed,
    GlassBarrens,
    // Crystals, by where they grow.
    SaltPan,
    GypsumBlades,
    /// Crystals in wet mud, with quicksand.
    Sabkha,
    QuartzSpires,
    FrostNeedles,
    CrystalGlade,
    AcidFlats,
    /// Liquid asphalt with methane seeping through it, and the ground around it.
    TarLake,
    SeepHeath,
}

impl Cover {
    /// Not of this Earth. Crystals in the open are merely rare ground; in
    /// a forest they count as alien.
    pub fn is_alien(self) -> bool {
        use Cover::*;
        matches!(
            self,
            FungalForest
                | Glowmire
                | RedWeed
                | GlassBarrens
                | AcidFlats
                | TarLake
                | SeepHeath
                | CrystalGlade
        )
    }
}

/// Above this strangeness, the ground is alien. Chosen so that about a tenth of the land is.
pub const STRANGE: f32 = 0.570;
/// Above this, crystals grow: in forest, and elsewhere.
pub const CRYSTAL_IN_FOREST: f32 = 0.775;
pub const CRYSTAL: f32 = 0.665;

/// Warmth in degrees Celsius over the year, and rain from 0 (none) to 1.
#[derive(Clone, Copy, Debug)]
pub struct Climate {
    pub warmth: f32,
    pub rain: f32,
    /// From 0 to 1: decides where wet lowland becomes swamp.
    pub pocket: f32,
    /// From 0 to 1: rare high values mark alien ground. `kind` helps to pick which.
    pub strange: f32,
    pub kind: f32,
    /// From 0 to 1: rare high values mark pockets of crystals.
    pub crystal: f32,
}

fn fract(v: Vec3) -> Vec3 {
    v - v.floor()
}

/// Three numbers from 0 to 1 that belong to a place. The same as `random3` in the shaders.
fn random3(p: Vec3) -> Vec3 {
    let mut q = fract(p * Vec3::new(0.1031, 0.1030, 0.0973));
    q += Vec3::splat(q.dot(Vec3::new(q.y, q.x, q.z) + 33.33));
    fract((Vec3::new(q.x, q.x, q.y) + Vec3::new(q.y, q.x, q.x)) * Vec3::new(q.z, q.y, q.x))
}

/// Soft random blotches, about one unit across, from 0 to 1.
fn blotches(p: Vec3) -> f32 {
    let i = p.floor() + 500.0;
    let f = fract(p);
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let at = |x: f32, y: f32, z: f32| random3(i + Vec3::new(x, y, z)).x;
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = mix(at(0.0, 0.0, 0.0), at(1.0, 0.0, 0.0), u.x);
    let x10 = mix(at(0.0, 1.0, 0.0), at(1.0, 1.0, 0.0), u.x);
    let x01 = mix(at(0.0, 0.0, 1.0), at(1.0, 0.0, 1.0), u.x);
    let x11 = mix(at(0.0, 1.0, 1.0), at(1.0, 1.0, 1.0), u.x);
    mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z)
}

fn billows(p: Vec3) -> f32 {
    blotches(p) * 0.5 + blotches(p * 2.03 + 7.1) * 0.3 + blotches(p * 4.1 + 3.3) * 0.2
}

/// Warmth and rain in a direction from the planet's centre, `height` metres above the sea.
pub fn climate(up: Vec3, height: f32) -> Climate {
    let lat = up.y.abs();
    // Whole regions are wetter or drier; within them lie pockets.
    let region = billows(up * 3.0 + 40.0);
    let pocket = billows(up * 23.0 + 90.0);
    // Warm at the equator, cold at the poles and on mountains.
    let warmth = 30.0 - 46.0 * lat * lat - height.max(0.0) * 0.0065
        + (region - 0.5) * 5.0
        + (pocket - 0.5) * 2.0;
    // Rain as on Earth: wet at the equator, dry near 30 degrees, wet near 50, dry poles.
    let belt =
        0.85 * (-(lat / 0.22).powi(2)).exp() + 0.62 * (-((lat - 0.74) / 0.19).powi(2)).exp() + 0.10;
    let rain = (belt * (0.35 + 1.3 * region) + (pocket - 0.5) * 0.30).clamp(0.0, 1.0);
    Climate {
        warmth,
        rain,
        pocket: billows(up * 61.0 + 12.0),
        strange: billows(up * 4.3 + 77.0),
        kind: blotches(up * 9.0 + 5.0),
        crystal: billows(up * 90.0 + 201.0),
    }
}

pub fn zone(warmth: f32) -> Zone {
    match warmth {
        w if w < -7.0 => Zone::Arctic,
        w if w < 4.0 => Zone::Boreal,
        w if w < 15.0 => Zone::Temperate,
        w if w < 23.0 => Zone::Subtropical,
        _ => Zone::Equatorial,
    }
}

/// `steep` runs from 0 (level) to 1 (cliff). The order of the questions is
/// the same in `planet.wgsl`.
pub fn cover(c: Climate, height: f32, steep: f32) -> Cover {
    let wet_flat = height < 150.0 && steep < 0.10;
    if c.warmth < -10.0 {
        Cover::Ice
    } else if steep > 0.55 {
        Cover::Rock
    } else if c.crystal
        > if c.rain >= 0.50 {
            CRYSTAL_IN_FOREST
        } else {
            CRYSTAL
        }
    {
        // Pockets of crystals: rare under trees, less rare in the open. Which
        // kind grows depends on the place.
        if c.rain >= 0.50 {
            Cover::CrystalGlade
        } else if c.warmth < -3.0 {
            Cover::FrostNeedles
        } else if height > 1200.0 || steep > 0.30 {
            Cover::QuartzSpires
        } else if height < 12.0 && steep < 0.10 {
            Cover::Sabkha
        } else if c.rain < 0.20 {
            Cover::SaltPan
        } else {
            Cover::GypsumBlades
        }
    } else if c.strange > STRANGE {
        // At the heart of a strange region: tar, and a ring of heath around it.
        // Tar only flows where it is warm, and lies in lowland.
        if c.strange > STRANGE + 0.055 {
            if steep < 0.10 && c.warmth > 8.0 && height < 400.0 {
                Cover::TarLake
            } else {
                Cover::SeepHeath
            }
        } else if c.strange > STRANGE + 0.035 {
            Cover::SeepHeath
        } else if c.rain > 0.50 {
            if wet_flat {
                Cover::Glowmire
            } else {
                Cover::FungalForest
            }
        } else if c.rain < 0.20 {
            Cover::GlassBarrens
        } else if c.kind > 0.5 {
            Cover::RedWeed
        } else {
            Cover::AcidFlats
        }
    } else if height < 2.5 && steep < 0.10 && c.rain > 0.25 && c.warmth > -7.0 {
        Cover::Tidal
    } else if c.rain > 0.50 && wet_flat && c.pocket > 0.50 {
        Cover::Swamp
    } else if c.rain < 0.13 {
        Cover::Desert
    } else if c.rain < 0.19 {
        Cover::SemiDesert
    } else if c.rain < 0.30 {
        Cover::Steppe
    } else if c.rain < 0.36 {
        Cover::Shrubland
    } else if c.rain < 0.50 || c.warmth < -7.0 {
        // Also where it is too cold for trees: open ground.
        Cover::Grassland
    } else if c.rain < 0.58 {
        Cover::Woodland
    } else {
        Cover::Forest
    }
}

/// What to call a place.
pub fn name(zone: Zone, cover: Cover, height: f32) -> String {
    let warm = matches!(zone, Zone::Subtropical | Zone::Equatorial);
    match (zone, cover) {
        (_, Cover::Ice) => "Ice".into(),
        (_, Cover::FungalForest) => "Fungal forest".into(),
        (_, Cover::Glowmire) => "Glowmire".into(),
        (_, Cover::RedWeed) => "Red weed plains".into(),
        (_, Cover::SaltPan) => "Salt pan".into(),
        (_, Cover::GypsumBlades) => "Gypsum blade fields".into(),
        (_, Cover::Sabkha) => "Crystal sabkha (quicksand)".into(),
        (_, Cover::QuartzSpires) => "Quartz spires".into(),
        (_, Cover::FrostNeedles) => "Frost needle fields".into(),
        (_, Cover::CrystalGlade) => "Crystal glade".into(),
        (_, Cover::GlassBarrens) => "Glass barrens".into(),
        (_, Cover::AcidFlats) => "Acid flats".into(),
        (_, Cover::TarLake) => "Tar lake".into(),
        (_, Cover::SeepHeath) => "Seep heath".into(),
        (_, Cover::Tidal) if warm => "Mangrove coast".into(),
        (_, Cover::Tidal) => "Salt marsh".into(),
        (Zone::Arctic, Cover::Grassland) if height > 1500.0 => "Alpine tundra".into(),
        (_, Cover::Grassland) if height > 1500.0 => "Alpine meadow".into(),
        (Zone::Arctic, Cover::Grassland) => "Arctic tundra".into(),
        (Zone::Boreal, Cover::Forest) => "Boreal forest (taiga)".into(),
        (Zone::Boreal, Cover::Swamp) => "Boreal bog".into(),
        (_, Cover::Grassland) if warm => format!("{zone:?} savanna"),
        (_, Cover::Woodland) if warm => format!("{zone:?} wooded savanna"),
        (_, Cover::Woodland) => format!("{zone:?} open woodland"),
        (_, Cover::SemiDesert) => format!("{zone:?} semi-desert"),
        (Zone::Equatorial, Cover::Forest) => "Equatorial rainforest".into(),
        _ => format!("{zone:?} {}", format!("{cover:?}").to_lowercase()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn belts_as_on_earth() {
        assert_eq!(zone(climate(Vec3::Y, 0.0).warmth), Zone::Arctic);
        assert_eq!(cover(climate(Vec3::Y, 0.0), 10.0, 0.0), Cover::Ice);
        let mut seen = HashSet::new();
        let (mut dry, mut wet, mut warm_equator) = (0.0, 0.0, 0);
        let (mut alien, mut borders) = (0u32, 0u32);
        let (mut forest, mut glades, mut open, mut fields) = (0u32, 0u32, 0u32, 0u32);
        for i in 0..4000 {
            let y = 1.0 - (2.0 * i as f32 + 1.0) / 4000.0;
            let (s, c) = (i as f32 * 2.399_963).sin_cos();
            let r = (1.0 - y * y).sqrt();
            let up = Vec3::new(r * c, y, r * s);
            let here = climate(up, 100.0);
            let found = cover(here, 100.0, 0.0);
            seen.insert((zone(here.warmth), found));
            // The same place, were it a hillside.
            seen.insert((zone(here.warmth), cover(here, 400.0, 0.2)));
            alien += u32::from(found.is_alien());
            if here.rain >= 0.50 && here.warmth >= -7.0 {
                forest += 1;
                glades += u32::from(found == Cover::CrystalGlade);
            } else if here.warmth >= -10.0 {
                open += 1;
                fields += u32::from(matches!(
                    found,
                    Cover::SaltPan
                        | Cover::GypsumBlades
                        | Cover::Sabkha
                        | Cover::QuartzSpires
                        | Cover::FrostNeedles
                ));
            }
            borders += u32::from(matches!(
                found,
                Cover::SemiDesert | Cover::Shrubland | Cover::Woodland
            ));
            if y.abs() < 0.12 {
                wet += here.rain;
                warm_equator += i32::from(zone(here.warmth) == Zone::Equatorial);
            }
            if (y.abs() - 0.47).abs() < 0.05 {
                dry += here.rain;
            }
        }
        // 0.24 of the sphere lies in the first band, 0.20 in the second.
        assert!(
            wet / 0.24 > 2.0 * dry / 0.20,
            "the equator is wetter than the dry belts"
        );
        assert!(warm_equator > 400);
        println!("{} kinds of place: {seen:?}", seen.len());
        assert!(seen.len() >= 30, "{}", seen.len());
        println!(
            "alien: {:.1}%, between two others: {:.1}%",
            f64::from(alien) / 40.0,
            f64::from(borders) / 40.0
        );
        assert!(
            (880..=1120).contains(&alien),
            "about a quarter of the land is strange: {alien} of 4000"
        );
        assert!(borders > 300);
        let (in_forest, in_open) = (
            f64::from(glades) / f64::from(forest),
            f64::from(fields) / f64::from(open),
        );
        println!(
            "crystals: {:.2}% of forest, {:.2}% of open ground",
            in_forest * 100.0,
            in_open * 100.0
        );
        assert!(
            in_forest > 0.0 && in_forest < 0.012,
            "crystals are rare in forest"
        );
        assert!(
            in_open > 3.0 * in_forest && in_open < 0.07,
            "less rare in the open, but still special"
        );
        // Tar does not flow in the cold or on high ground.
        let pocket = Climate {
            warmth: 20.0,
            rain: 0.3,
            pocket: 0.0,
            strange: 0.0,
            kind: 0.0,
            crystal: 0.9,
        };
        assert_eq!(cover(pocket, 5.0, 0.0), Cover::Sabkha);
        assert_eq!(cover(pocket, 2000.0, 0.0), Cover::QuartzSpires);
        assert_eq!(
            cover(
                Climate {
                    warmth: -5.0,
                    ..pocket
                },
                300.0,
                0.0
            ),
            Cover::FrostNeedles
        );
        let heart = Climate {
            warmth: 0.0,
            rain: 0.4,
            pocket: 0.0,
            strange: 0.9,
            kind: 0.0,
            crystal: 0.0,
        };
        assert_eq!(cover(heart, 100.0, 0.0), Cover::SeepHeath);
        assert_eq!(
            cover(
                Climate {
                    warmth: 20.0,
                    ..heart
                },
                100.0,
                0.0
            ),
            Cover::TarLake
        );
        assert_eq!(
            cover(
                Climate {
                    warmth: 20.0,
                    ..heart
                },
                900.0,
                0.0
            ),
            Cover::SeepHeath
        );
        for kind in [
            Cover::FungalForest,
            Cover::RedWeed,
            Cover::SaltPan,
            Cover::GypsumBlades,
            Cover::FrostNeedles,
            Cover::CrystalGlade,
            Cover::GlassBarrens,
            Cover::AcidFlats,
            Cover::Glowmire,
            Cover::TarLake,
            Cover::SeepHeath,
        ] {
            assert!(seen.iter().any(|(_, c)| *c == kind), "{kind:?} occurs");
        }
        assert_eq!(name(Zone::Arctic, Cover::Desert, 0.0), "Arctic desert");
        assert_eq!(
            name(Zone::Equatorial, Cover::Swamp, 0.0),
            "Equatorial swamp"
        );
        assert_eq!(name(Zone::Temperate, Cover::Tidal, 0.0), "Salt marsh");
        assert_eq!(
            name(Zone::Boreal, Cover::Grassland, 2000.0),
            "Alpine meadow"
        );
        let shore = Climate {
            warmth: 20.0,
            rain: 0.6,
            pocket: 0.0,
            strange: 0.0,
            kind: 0.0,
            crystal: 0.0,
        };
        assert_eq!(cover(shore, 1.0, 0.0), Cover::Tidal);
        // A mountain at the equator reaches the cold.
        assert_eq!(zone(climate(Vec3::X, 6500.0).warmth), Zone::Arctic);
    }
}
