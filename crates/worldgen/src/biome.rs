//! Biomes in two words: a zone (the broad stroke, from warmth) and a cover
//! (what lies within it, from rain and the lie of the land).
//!
//! Simplified on purpose. Warmth and rain are two numbers per place; real
//! climate (winds, rain shadow, rivers) will later replace how they are
//! worked out, and nothing else. What lies on the ground, and where, is
//! the table in `ground.rs`.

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
    /// Moss, and bare columns of a life that is neither plant nor fungus.
    BeforeTrees,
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
    // Under the sea. See sea.rs.
    SeaFloor,
    SeaRock,
    Wrack,
    Seagrass,
    Kelp,
    Reef,
    ShellBed,
    Maerl,
    SpongeGarden,
    ColdCoral,
    PolarGarden,
    PenField,
    Ooze,
    Nodules,
    Vents,
    ColdSeep,
    GlowGarden,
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
                | BeforeTrees
                | AcidFlats
                | TarLake
                | SeepHeath
                | CrystalGlade
        )
    }
}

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

/// Metres between points at which the country round a place is asked for: no
/// dale or hill of its own is in it.
pub const COUNTRY: f64 = 1200.0;

impl Climate {
    /// This, moved a share of the way to another.
    pub(crate) fn towards(self, to: Self, share: f32) -> Self {
        let by = |a: f32, b: f32| a + (b - a) * share;
        Self {
            warmth: by(self.warmth, to.warmth),
            rain: by(self.rain, to.rain),
            pocket: by(self.pocket, to.pocket),
            strange: by(self.strange, to.strange),
            kind: by(self.kind, to.kind),
            crystal: by(self.crystal, to.crystal),
        }
    }

    /// How well plants grow, from 0 to 1: by rain and warmth; none in frost.
    pub fn growth(&self) -> f64 {
        f64::from(self.rain) * (f64::from(self.warmth) / 15.0).clamp(0.0, 1.0)
    }

    /// The same place where the country round it stands so many metres higher,
    /// below nought lower, seen in ground whose points stand `metres` apart. On
    /// still nights cold air runs down and lies in hollows, so there the order
    /// of the woods can stand on its head. (Water gathers there too: what that
    /// means for each plant is told in `soil.rs`.)
    pub fn lying(mut self, below: f32, metres: f32) -> Self {
        // (Coarse ground does not know its hollows: there they come in slowly.)
        let known = (1.0 - (metres - 75.0) / 24.0).clamp(0.0, 1.0);
        self.warmth -= 1.6 * (below / 28.0).clamp(0.0, 1.0) * known;
        // Above the trees the wind sorts the snow, and the snow sorts what
        // grows: a ridge is blown bare and dries out, in a hollow snow lies
        // into the summer. Ridge after ridge, within a stone's throw
        // (`docs/research/biome-variety.md`).
        let above = ((crate::flora::tree_line() + 1.0 - self.warmth) / 3.0).clamp(0.0, 1.0);
        let lies = (below / 6.0).clamp(-1.0, 1.0) * known * above;
        if lies > 0.0 {
            self.warmth -= 2.5 * lies;
            self.rain = (self.rain + 0.10 * lies).min(1.0);
        } else {
            self.rain = (self.rain + 0.14 * lies).max(0.0);
        }
        self
    }

    /// The same place with a river or lake by it: `over` is how many metres
    /// its water stands over this ground, below nought how far the ground
    /// stands out of it. How high ground lies over the nearest water tells
    /// how wet it is better than anything else (Nobre and others, 2011). So
    /// a river through a desert has green banks, and what lies hardly over
    /// the water is marsh.
    pub fn beside_water(mut self, over: f32) -> Self {
        let near = |from: f32, to: f32| {
            let t = ((over + from) / (from - to)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let (green, marsh) = (near(11.0, 1.5), near(1.5, 0.6));
        self.rain += (0.52 - self.rain).max(0.0) * 0.8 * green;
        self.rain += (0.66 - self.rain).max(0.0) * marsh;
        self.pocket += (0.72 - self.pocket).max(0.0) * marsh;
        self
    }
}

/// The numbers that a point of a mesh carries (`Planet::makeup`), with
/// water beside it.
pub(crate) fn makeup_beside_water(mut made: [f32; 14], over: f32) -> [f32; 14] {
    let wet = Climate {
        warmth: made[0],
        rain: made[1],
        strange: made[2],
        crystal: made[3],
        pocket: made[4],
        kind: made[5],
    }
    .beside_water(over);
    (made[1], made[4]) = (wet.rain, wet.pocket);
    made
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

/// Warmth and rain in a direction from the planet's centre, `height` metres above the sea,
/// on a world of the given pull: the stronger it is, the faster air cools with height.
pub fn climate(up: Vec3, height: f32, pull: crate::gravity::Pull) -> Climate {
    let lat = up.y.abs();
    // Whole regions are wetter or drier; within them lie pockets.
    let region = billows(up * 3.0 + 40.0);
    let pocket = billows(up * 23.0 + 90.0);
    // Warm at the equator, cold at the poles and on mountains.
    let warmth = 30.0 - 46.0 * lat * lat - height.max(0.0) * pull.cools() as f32
        + (region - 0.5) * 5.0
        + (pocket - 0.5) * 2.0;
    // Rain as on Earth: wet at the equator, dry near 30 degrees, wet near 50, dry poles.
    let belt = 0.85 * libm::expf(-(lat / 0.22).powi(2))
        + 0.62 * libm::expf(-((lat - 0.74) / 0.19).powi(2))
        + 0.10;
    let rain = (belt * (0.35 + 1.3 * region) + (pocket - 0.5) * 0.30).clamp(0.0, 1.0);
    // Strange regions are read from a map that is bent first. Without that,
    // each would be a round hill of strangeness and its kinds of ground rings
    // around the top, like a target.
    let push = |at: f32| {
        Vec3::new(
            billows(up * 9.0 + at),
            billows(up * 9.0 + at + 26.0),
            billows(up * 9.0 + at + 54.0),
        ) - 0.5
    };
    let nudge = Vec3::new(
        blotches(up * 40.0 + 3.0),
        blotches(up * 40.0 + 17.0),
        blotches(up * 40.0 + 29.0),
    ) - 0.5;
    let bent = up + push(5.0) * 0.08 + nudge * 0.02;
    let (lies, crystal) = pockets(up);
    Climate {
        warmth,
        rain,
        pocket: lies,
        strange: billows(bent * 4.3 + 77.0),
        kind: blotches(bent * 9.0 + 5.0),
        crystal,
    }
}

/// What of the climate changes within some miles: how pocketed the land is, and
/// how much crystal there is.
pub(crate) fn pockets(up: Vec3) -> (f32, f32) {
    (billows(up * 61.0 + 12.0), billows(up * 90.0 + 201.0))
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

/// What to call the ground at a place. `steep` runs from 0 (level) to 1
/// (cliff). Whatever lies or grows on the ground is asked from the one table
/// in `ground.rs`; only plain open ground and forest are told apart here, by rain.
pub fn cover(c: Climate, height: f32, steep: f32) -> Cover {
    if let Some(cover) = crate::ground::cover(c, height, steep) {
        return cover;
    }
    if c.rain < 0.13 {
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
        (_, Cover::BeforeTrees) => "Land before trees".into(),
        (Zone::Arctic | Zone::Boreal, Cover::Steppe) => "Mammoth steppe".into(),
        (Zone::Equatorial, Cover::Swamp) => "Coal swamp".into(),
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

    /// Above the trees a ridge, a slope and a hollow are three places, a
    /// stone's throw apart; in the wood below they are one.
    #[test]
    fn above_the_trees_ridge_and_hollow_differ() {
        let air = |warmth: f32| Climate {
            warmth,
            rain: 0.5,
            strange: 0.0,
            crystal: 0.0,
            pocket: 0.5,
            kind: 0.5,
        };
        let line = crate::flora::tree_line();
        let high = air(line - 3.0);
        let (ridge, slope, hollow) = (
            high.lying(-6.0, 2.0),
            high.lying(0.0, 2.0),
            high.lying(6.0, 2.0),
        );
        assert!(ridge.rain < slope.rain - 0.1 && ridge.warmth == slope.warmth);
        assert!(hollow.rain > slope.rain + 0.05 && hollow.warmth < slope.warmth - 2.0);
        // In a wood only the cold air of a hollow tells, as before.
        let low = air(line + 12.0);
        let same = |a: Climate, b: Climate| a.warmth == b.warmth && a.rain == b.rain;
        assert!(same(low.lying(-6.0, 2.0), low));
        assert!((low.lying(6.0, 2.0).warmth - (low.warmth - 1.6 * 6.0 / 28.0)).abs() < 1.0e-4);
        assert_eq!(low.lying(6.0, 2.0).rain, low.rain);
        // Ground too coarse to know its hollows knows none of it.
        assert!(same(high.lying(6.0, 200.0), high));
    }

    #[test]
    fn belts_as_on_earth() {
        assert_eq!(
            zone(climate(Vec3::Y, 0.0, crate::gravity::Pull::EARTH).warmth),
            Zone::Arctic
        );
        assert_eq!(
            cover(
                climate(Vec3::Y, 0.0, crate::gravity::Pull::EARTH),
                10.0,
                0.0
            ),
            Cover::Ice
        );
        let mut seen = HashSet::new();
        let (mut dry, mut wet, mut warm_equator) = (0.0, 0.0, 0);
        let (mut alien, mut borders) = (0u32, 0u32);
        let (mut forest, mut glades, mut open, mut fields) = (0u32, 0u32, 0u32, 0u32);
        for i in 0..4000 {
            let y = 1.0 - (2.0 * i as f32 + 1.0) / 4000.0;
            let (s, c) = (i as f32 * 2.399_963).sin_cos();
            let r = (1.0 - y * y).sqrt();
            let up = Vec3::new(r * c, y, r * s);
            let here = climate(up, 100.0, crate::gravity::Pull::EARTH);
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
            (520..=1120).contains(&alien),
            "a sixth to a quarter of the land is strange: {alien} of 4000"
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
            in_open > 3.0 * in_forest && in_open < 0.08,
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
            pocket: 0.9,
            strange: 0.9,
            kind: 0.5,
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
                350.0,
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
        assert_eq!(name(Zone::Equatorial, Cover::Swamp, 0.0), "Coal swamp");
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
        assert_eq!(
            zone(climate(Vec3::X, 6500.0, crate::gravity::Pull::EARTH).warmth),
            Zone::Arctic
        );
    }
}
