//! Wind and storms, from the planet's own numbers. The base of the weather.
//!
//! Nothing here is simulated step by step; forecasting does that on large
//! machines. Instead, the rules that such simulations obey are applied
//! directly, so that any moment can be asked for without the ones before it:
//!
//! - Moving air is turned aside on a spinning planet (Coriolis), by
//!   `f = 2 x spin x sin(latitude)`: to the right in the north, to the left
//!   in the south, not at all on the equator. So air circles a low.
//! - Storms have a natural width, the Rossby radius `c / f`.
//! - Air rises at the equator, sinks a belt further, rises again, and so on
//!   to the pole. Between lie belts of steady wind. Earth has three such
//!   belts per hemisphere; a faster spin gives more and narrower ones.
//!
//! Everything is told in directions fixed to the ground, with the planet's
//! axis along y, as everywhere else.

use crate::seed::{Subsystem, derive, mix};
use glam::DVec3;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// How fast a wave of weather travels through air like Earth's, in m/s. It
/// stands for the air's layering and depth, and sets the width of storms.
pub const AIR_WAVE_SPEED: f64 = 100.0;
/// Seconds in which Earth turns once against the stars: the day of the
/// weather that the world is made by.
pub const WORLD_DAY: f64 = 86_164.0;
const EARTH_SPIN: f64 = TAU / WORLD_DAY;
const DAY: f64 = 86_400.0;
/// Strongest steady wind of a belt, east-west and north-south, in m/s.
pub const BELT_WIND: f64 = 8.0;
const BELT_DRIFT: f64 = 2.5;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub seed: u64,
    /// Seconds for one turn of the planet.
    pub day: f64,
    /// Metres.
    pub radius: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StormKind {
    /// Wide, where warm and cold air meet in the westerlies. Comma-shaped.
    Frontal,
    /// Tight, over warm water near the equator, with an eye.
    Tropical,
}

/// A low that the air circles.
#[derive(Clone, Copy, Debug)]
pub struct Storm {
    pub kind: StormKind,
    /// Its middle, as a direction from the planet's centre.
    pub center: DVec3,
    /// Metres from its middle to its rim.
    pub radius: f64,
    /// From 0, just born or nearly gone, to 1 at its height.
    pub strength: f64,
    /// 1 if it turns against the clock seen from above (north), -1 if with it (south).
    pub turn: f64,
    /// Seconds since it was born.
    pub age: f64,
    /// Its strongest wind at full strength, in m/s.
    pub wind: f64,
}

pub struct Weather {
    pub settings: Settings,
    /// Radians per second.
    pub spin: f64,
    /// Belts of rising and sinking air per hemisphere. Earth: 3.
    pub cells: u32,
    /// What lies under the weather, if it has been told.
    under: Option<std::sync::Arc<Under>>,
}

/// What the weather feels under it at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feels {
    pub land: bool,
    /// The sea's warmth at its top, in degrees.
    pub warmth: f32,
    /// Metres above the sea, for land.
    pub height: f32,
}

impl Feels {
    /// Warm open sea: what the weather takes to lie under it where it has
    /// not been told.
    pub const WARM_SEA: Feels = Feels {
        land: false,
        warmth: 28.0,
        height: 0.0,
    };
}

/// What lies under the weather: a coarse map of the planet, as storms feel
/// it. A storm is hundreds of kilometres wide and does not feel less.
pub struct Under {
    wide: usize,
    high: usize,
    cells: Vec<Feels>,
}

impl Under {
    /// A map of `wide` by `high` places, each asked of `feels`.
    pub fn new(wide: usize, high: usize, feels: &dyn Fn(DVec3) -> Feels) -> Self {
        let mut cells = Vec::with_capacity(wide * high);
        for j in 0..high {
            let latitude = ((j as f64 + 0.5) / high as f64 - 0.5) * PI;
            for i in 0..wide {
                cells.push(feels(direction(
                    latitude,
                    (i as f64 + 0.5) / wide as f64 * TAU,
                )));
            }
        }
        Self { wide, high, cells }
    }

    pub fn at(&self, up: DVec3) -> Feels {
        let latitude = up.y.clamp(-1.0, 1.0).asin();
        // As `direction` lays them out.
        let longitude = (-up.z).atan2(up.x).rem_euclid(TAU);
        let j = (((latitude / PI + 0.5) * self.high as f64) as usize).min(self.high - 1);
        let i = ((longitude / TAU * self.wide as f64) as usize).min(self.wide - 1);
        self.cells[j * self.wide + i]
    }
}

/// How a tropical storm stands after so many seconds of a life of `life`
/// seconds, from 0 to 1, where `feels(age)` tells what lay under it at each
/// age. It lives on warm sea: over water above some 26 degrees it grows
/// from a stir to a storm in a few days; over cooler water it fades; over
/// land it has nothing to live on and loses its strength in about a day,
/// sooner over heights.
fn tropical_life(age: f64, life: f64, feels: &dyn Fn(f64) -> Feels) -> f64 {
    let mut strong = 0.04;
    let step = life / 36.0;
    let mut at = 0.0;
    while at < age {
        let dt = step.min(age - at);
        let under = feels(at + 0.5 * dt);
        let days = dt / DAY;
        if under.land {
            strong -= strong * (1.0 + f64::from(under.height.max(0.0)) / 1500.0) * days;
        } else {
            let warm = smooth(25.0, 28.0, f64::from(under.warmth));
            strong += (strong * (1.0 - strong) * warm / 0.7 - (1.0 - warm) * strong / 2.0) * days;
        }
        strong = strong.clamp(0.0, 1.0);
        at += dt;
    }
    strong
}

/// The same for a frontal storm. It is born of the contrast of warm and
/// cold air and lives on that stock: it grows by using it, and when the
/// cold air has cut the warm off from the ground there is no more to use,
/// and it dies. Sea feeds it a little; land and heights drag on it.
fn frontal_life(age: f64, life: f64, feels: &dyn Fn(f64) -> Feels) -> f64 {
    let (mut stock, mut strong) = (1.0, 0.03);
    let step = life / 48.0;
    let mut at = 0.0;
    while at < age {
        let dt = step.min(age - at);
        let under = feels(at + 0.5 * dt);
        let days = dt / DAY;
        let (feed, drag) = if under.land {
            (
                0.95,
                1.05 + 0.4 * (f64::from(under.height) / 2500.0).clamp(0.0, 1.0),
            )
        } else {
            (1.1, 0.8)
        };
        let uses = 3.0 * strong * stock * days;
        strong = (strong + uses * feed - strong * drag * days).max(0.0);
        stock = (stock - 1.1 * uses).max(0.0);
        at += dt;
    }
    // Below a breath of wind it is no storm; a strong one over open sea
    // stands at 1.
    ((strong - 0.03) / 0.40).clamp(0.0, 1.0)
}

fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Weather {
    /// The weather that the world itself goes by: one for all who ask the
    /// wind of the belts or where air rises while the world is made (rain
    /// shadow, sands, the sea's warmth, which way a fire is driven, the
    /// one-story check). Nobody makes one of his own with a day of his own.
    /// Its day is Earth's (`WORLD_DAY`), a setting: the heavens are not
    /// known while the ground is made.
    pub fn of_world(seed: u64, radius: f64) -> Self {
        Self::new(Settings {
            seed,
            day: WORLD_DAY,
            radius,
        })
    }

    pub fn new(settings: Settings) -> Self {
        let spin = TAU / settings.day;
        // A rule of thumb: the belts narrow with the square root of the spin.
        let cells = (3.0 * (spin / EARTH_SPIN).sqrt()).round().clamp(1.0, 9.0) as u32;
        Self {
            settings,
            spin,
            cells,
            under: None,
        }
    }

    /// Tells the weather what lies under it.
    pub fn over(mut self, under: Under) -> Self {
        self.under = Some(std::sync::Arc::new(under));
        self
    }

    fn feels(&self, up: DVec3) -> Feels {
        self.under.as_ref().map_or(Feels::WARM_SEA, |u| u.at(up))
    }

    /// How strongly moving air is turned aside at a latitude (its sine), per second.
    pub fn coriolis(&self, sin_latitude: f64) -> f64 {
        2.0 * self.spin * sin_latitude
    }

    /// The natural width of a storm at a latitude, in metres. Near the
    /// equator it has no meaning; there it is capped at a sixth of the way
    /// around the planet.
    pub fn rossby_radius(&self, sin_latitude: f64) -> f64 {
        let widest = self.settings.radius * PI / 3.0;
        (AIR_WAVE_SPEED / self.coriolis(sin_latitude).abs().max(1e-9)).min(widest)
    }

    /// From 1 where air rises (cloud, rain) to -1 where it sinks (clear).
    pub fn rising(&self, sin_latitude: f64) -> f64 {
        (2.0 * f64::from(self.cells) * sin_latitude.abs().asin()).cos()
    }

    /// The steady wind of the belts at a place, in m/s along the ground.
    pub fn belt_wind(&self, up: DVec3) -> DVec3 {
        let east = DVec3::Y.cross(up);
        if east.length_squared() < 1e-12 {
            return DVec3::ZERO;
        }
        let east = east.normalize();
        let north = up.cross(east);
        let wave = libm::sin(2.0 * f64::from(self.cells) * libm::asin(up.y.abs()));
        // Where the wave is positive the wind comes from the east and blows
        // towards the equator (trade winds); where negative, the reverse.
        east * (-BELT_WIND * wave) + north * (-BELT_DRIFT * wave * up.y.signum())
    }

    /// All storms alive at a moment, in seconds since the world began. The
    /// same moment always gives the same storms.
    ///
    /// A storm is born by a timetable: a place in its belt every so many
    /// days. How it stands then follows from what has befallen it since, on
    /// its way from its birth: see `tropical_life` and `frontal_life`.
    pub fn storms(&self, clock: f64) -> Vec<Storm> {
        let r = self.settings.radius;
        let seed = derive(self.settings.seed, Subsystem::Weather, 0);
        let mut storms = Vec::new();
        let width = FRAC_PI_2 / f64::from(self.cells);
        for (side, sign) in [(0u64, 1.0), (1u64, -1.0)] {
            // Frontal storms travel east along every belt of westerlies.
            for belt in (1..self.cells).step_by(2) {
                let track = (f64::from(belt) + 0.5) * width;
                let size = self.rossby_radius(track.sin());
                let count = (TAU * r * track.cos() / (5.0 * size))
                    .round()
                    .clamp(2.0, 12.0) as u64;
                for slot in 0..count {
                    let key = mix(seed ^ (side << 60) ^ (u64::from(belt) << 48) ^ slot);
                    let life = 6.0 * DAY;
                    let since = clock + unit(mix(key)) * life;
                    let born = (since / life).floor();
                    let age = since - born * life;
                    let h = mix(key ^ (born as i64 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
                    let way = |age: f64| {
                        let latitude =
                            track + (unit(mix(h ^ 1)) - 0.5) * 0.5 * width + 0.10 * age / life;
                        let longitude =
                            unit(mix(h ^ 2)) * TAU + 10.0 * age / (r * latitude.cos().max(0.2));
                        direction(sign * latitude, longitude)
                    };
                    storms.push(Storm {
                        kind: StormKind::Frontal,
                        center: way(age),
                        radius: size * (0.7 + 0.5 * unit(mix(h ^ 3))),
                        strength: frontal_life(age, life, &|then| self.feels(way(then))),
                        turn: sign,
                        age,
                        wind: 16.0 + 10.0 * unit(mix(h ^ 4)),
                    });
                }
            }
            // A few tropical storms drift west with the trade winds and curve away
            // from the equator. None forms on it: nothing turns the air there.
            for slot in 0..3u64 {
                let key = mix(seed ^ (side << 60) ^ (0xff << 48) ^ slot);
                let life = 9.0 * DAY;
                let since = clock + unit(mix(key)) * life;
                let born = (since / life).floor();
                let age = since - born * life;
                let h = mix(key ^ (born as i64 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
                // Not every season has one.
                if unit(mix(h ^ 5)) < 0.35 {
                    continue;
                }
                // Its way curves from the tropics to just past where the
                // westerlies begin.
                let reach = width.min(0.5);
                let (from, to) = (reach * (0.30 + 0.25 * unit(mix(h ^ 1))), 1.1 * reach);
                let latitude_at = |age: f64| from + (to - from) * (age / life) * (age / life);
                let way = |age: f64| {
                    let latitude = latitude_at(age);
                    direction(
                        sign * latitude,
                        unit(mix(h ^ 2)) * TAU - 5.0 * age / (r * latitude.cos()),
                    )
                };
                // There the winds aloft tear it apart.
                let torn = smooth(0.85 * reach, 1.1 * reach, latitude_at(age));
                storms.push(Storm {
                    kind: StormKind::Tropical,
                    center: way(age),
                    radius: 250_000.0 + 250_000.0 * unit(mix(h ^ 3)),
                    strength: tropical_life(age, life, &|then| self.feels(way(then)))
                        * (1.0 - torn),
                    turn: sign,
                    age,
                    wind: 35.0 + 25.0 * unit(mix(h ^ 4)),
                });
            }
        }
        storms
    }

    /// The wind at a place and moment, in m/s along the ground: the belts,
    /// and the air circling every storm near enough.
    pub fn wind(&self, up: DVec3, storms: &[Storm]) -> DVec3 {
        let mut wind = self.belt_wind(up);
        for s in storms {
            let away = s.center.angle_between(up) * self.settings.radius;
            if away >= s.radius {
                continue;
            }
            // Fastest at the edge of the core, slower inside and outside it.
            let x = away / (0.25 * s.radius);
            let speed = s.wind * s.strength * if x < 1.0 { x } else { 1.0 / x };
            let around = s.center.cross(up);
            if around.length_squared() > 1e-12 {
                wind += around.normalize()
                    * (s.turn * speed * (1.0 - smooth(0.7, 1.0, away / s.radius)));
            }
        }
        wind
    }
}

/// How rough a ground is to the wind, as a length in metres: about a tenth
/// to a thirtieth of the height of what stands on it. `height` is above the
/// sea in metres, `rain` the climate's from 0 to 1, which here stands for
/// how much grows. Open sea 0.0002, bare land 0.003, grass 0.03, forest 1.
pub fn roughness(height: f64, rain: f64) -> f64 {
    if height < 0.0 {
        return 0.0002;
    }
    libm::pow(10.0, -2.5 + 2.5 * smooth(0.05, 0.6, rain))
}

/// The weather's own wind is the wind at this height over this roughness:
/// ten metres up over grass, where wind is measured.
const MEASURED: (f64, f64) = (10.0, 0.03);
/// Metres up to which the ground slows the wind.
const SLOWED: f64 = 1000.0;

impl Weather {
    /// The wind at a height over ground of a roughness, from the wind as
    /// [`Self::wind`] gives it. Near the ground it is slowed, the more the
    /// rougher, by the rule of the logarithm; a kilometre up it is the same
    /// whatever lies below; higher still it grows on towards the fast
    /// streams at the top of the weather. And it turns with height, since
    /// slowed air cannot hold the course of the air above: more over rough
    /// ground, one way north of the equator and the other way south.
    pub fn wind_at(&self, up: DVec3, storms: &[Storm], high: f64, rough: f64) -> DVec3 {
        let measured = self.wind(up, storms);
        let aloft = libm::log(SLOWED / MEASURED.1) / libm::log(MEASURED.0 / MEASURED.1);
        let speed = if high >= SLOWED {
            aloft * (1.0 + 1.2 * smooth(SLOWED, 11_000.0, high))
        } else {
            // Under a few times the roughness there is no wind to speak of.
            aloft * libm::log(high.max(rough) / rough) / libm::log(SLOWED / rough)
        };
        // Degrees between the wind at the ground and the wind aloft: about
        // 12 over the sea, 35 over forest. The measured wind stands for
        // grass, so aloft lies one grass-turn off it.
        let turn = |rough: f64| (12.0 + 23.0 * smooth(-3.7, 0.0, libm::log10(rough))).to_radians();
        let low = 1.0 - smooth(0.0, SLOWED, high);
        let angle = turn(MEASURED.1) - turn(rough) * low * low;
        // Clockwise with height in the north, the other way in the south.
        let way = -up.y.signum() * angle;
        let (sin, cos) = (libm::sin(way), libm::cos(way));
        (measured * cos + up.cross(measured) * sin) * speed
    }

    /// The wind's unrest at a place and a moment in seconds: what to
    /// multiply its speed by, and by how many radians it has swung. Gusts
    /// come slowly and quickly at once, and are the stronger the rougher
    /// the ground: over the sea the wind is nearly even, over a wood it is
    /// never still.
    pub fn gust(&self, up: DVec3, clock: f64, rough: f64) -> (f64, f64) {
        let seed = derive(self.settings.seed, Subsystem::Weather, 0x6057);
        // How unsteady: one over the logarithm of height by roughness.
        let unrest = (1.0 / libm::log(MEASURED.0 / rough.min(3.0))).clamp(0.05, 0.6);
        // Gusts are some hundred metres across and pass with the wind.
        let place = up * (self.settings.radius / 400.0);
        let at = |every: f64, salt: u64| {
            crate::noise::value(place + DVec3::splat(clock / every), seed ^ salt)
        };
        let swell = 0.55 * at(47.0, 1) + 0.30 * at(11.0, 2) + 0.15 * at(3.0, 3);
        let swing = 0.6 * at(61.0, 4) + 0.4 * at(13.0, 5);
        ((1.0 + 1.6 * unrest * swell).max(0.2), 0.9 * unrest * swing)
    }
}

/// Longitude grows eastwards, the way the planet turns.
fn direction(latitude: f64, longitude: f64) -> DVec3 {
    DVec3::new(
        latitude.cos() * longitude.cos(),
        latitude.sin(),
        -latitude.cos() * longitude.sin(),
    )
}

/// The air at the foot of a country, as far as mist asks for it.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    /// Degrees, on the ground that the mist lies on.
    pub warmth: f64,
    /// How wet the climate is, from 0 to 1 (`biome::Climate`).
    pub rain: f64,
    /// The share of the country round about that is sea.
    pub sea: f64,
    /// Metres that this ground lies above the sea.
    pub floor: f64,
    /// The sine of the sun's height, and whether it is climbing.
    pub sun: f64,
    pub rises: bool,
    /// Metres a second.
    pub wind: f64,
    /// How hard it rains or snows, from 0 to 1.
    pub falls: f64,
}

impl Air {
    /// How much mist lies in the low air: 1 on a damp and mild day, some
    /// twentieth of it over a desert at noon, more over a rain forest at dawn.
    ///
    /// It is water that makes it. Warm air can hold much and cold air little,
    /// and high land has less air above it to bring any. A night cools the
    /// ground until the damp comes out of the air; the morning's sun takes it up
    /// again, and wind mixes it away. (The shapes are ours; that it goes so, any
    /// book on the weather has it.)
    pub fn mist(&self) -> f64 {
        let ease = |a: f64, b: f64| {
            let t = ((self.warmth - a) / (b - a)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let holds = 0.22 + 0.78 * ease(-18.0, 24.0);
        let wet = self.rain.max(0.62 * self.sea.sqrt());
        let damp = 1.5 * libm::pow(wet, 1.5) * holds * libm::exp(-self.floor / 2400.0);
        // Thickest as the sun comes up, gone by the middle of the morning.
        let from_dawn = (self.sun - 0.04) / if self.sun < 0.04 { 0.35 } else { 0.22 };
        let night = libm::exp(-from_dawn * from_dawn) * if self.rises { 1.3 } else { 0.25 };
        let blows = 1.0 / (1.0 + (self.wind / 8.0) * (self.wind / 8.0));
        let falling = 0.7 * self.falls.clamp(0.0, 1.0);
        (0.04 + damp * (0.55 + night * blows + 0.2 * blows) + falling).min(2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mist_lies_where_the_air_is_damp() {
        let mild = Air {
            warmth: 12.0,
            rain: 0.6,
            sea: 0.0,
            floor: 150.0,
            sun: 0.6,
            rises: false,
            wind: 4.0,
            falls: 0.0,
        };
        let day = mild.mist();
        assert!((0.25..0.7).contains(&day), "{day}");
        let of = |air: Air| air.mist();
        let desert = of(Air {
            rain: 0.05,
            warmth: 32.0,
            ..mild
        });
        let jungle = of(Air {
            rain: 0.95,
            warmth: 27.0,
            ..mild
        });
        assert!(desert < 0.08 && jungle > 1.5 * day, "{desert}, {jungle}");
        // Morning, wind, height, cold, the sea and rain.
        let dawn = Air {
            sun: 0.05,
            rises: true,
            wind: 1.0,
            ..mild
        };
        assert!(of(dawn) > 1.6 * day && of(Air { wind: 14.0, ..dawn }) < 0.7 * of(dawn));
        assert!(
            of(Air {
                rises: false,
                ..dawn
            }) < 0.7 * of(dawn)
        );
        assert!(
            of(Air {
                floor: 3500.0,
                ..mild
            }) < 0.4 * day
        );
        assert!(
            of(Air {
                warmth: -20.0,
                ..mild
            }) < 0.5 * day
        );
        assert!(
            of(Air {
                rain: 0.05,
                sea: 0.5,
                ..mild
            }) > 2.0 * desert
        );
        assert!(of(Air { falls: 1.0, ..mild }) > day + 0.6);
        println!(
            "desert {desert:.2}, mild day {day:.2}, dawn {:.2}, jungle {jungle:.2}",
            of(dawn)
        );
    }

    fn earth(day: f64) -> Weather {
        Weather::new(Settings {
            seed: 1,
            day,
            radius: 6_371_000.0,
        })
    }

    #[test]
    fn storms_are_as_wide_as_on_earth() {
        let w = earth(86_164.0);
        assert_eq!(w.cells, 3);
        let at_45 = w.rossby_radius(45f64.to_radians().sin());
        println!("Rossby radius at 45 degrees: {:.0} km", at_45 / 1000.0);
        assert!((900e3..1100e3).contains(&at_45));
        // A day half as long: storms half as wide, and more belts.
        let fast = earth(43_082.0);
        assert!((fast.rossby_radius(0.6) / w.rossby_radius(0.6) - 0.5).abs() < 0.01);
        assert!(fast.cells > w.cells);
    }

    #[test]
    fn belts_blow_as_on_earth() {
        let w = earth(86_164.0);
        let at = |degrees: f64| direction(degrees.to_radians(), 0.3);
        let east = |up: DVec3| w.belt_wind(up).dot(DVec3::Y.cross(up).normalize());
        // Trade winds come from the east, westerlies from the west.
        assert!(east(at(15.0)) < -3.0 && east(at(-15.0)) < -3.0);
        assert!(east(at(45.0)) > 3.0 && east(at(-45.0)) > 3.0);
        assert!(east(at(75.0)) < -3.0);
        // Trade winds blow towards the equator from both sides.
        assert!(w.belt_wind(at(15.0)).y < 0.0 && w.belt_wind(at(-15.0)).y > 0.0);
        // Air rises at the equator and near 60 degrees, and sinks near 30.
        assert!(
            w.rising(0.0) > 0.9 && w.rising(0.5) < -0.9 && w.rising(60f64.to_radians().sin()) > 0.9
        );
    }

    #[test]
    fn storms_turn_the_right_way_and_come_back_the_same() {
        let w = earth(86_164.0);
        let mut seen_tropical = false;
        for day in 0..60 {
            let clock = f64::from(day) * DAY;
            let storms = w.storms(clock);
            let again = w.storms(clock);
            assert!(storms.len() >= 8);
            for (s, t) in storms.iter().zip(&again) {
                assert_eq!(s.center, t.center);
                assert_eq!(
                    s.turn,
                    s.center.y.signum(),
                    "north against the clock, south with it"
                );
                assert!((0.0..=1.0).contains(&s.strength));
                let latitude = s.center.y.abs().asin().to_degrees();
                match s.kind {
                    StormKind::Tropical => {
                        seen_tropical = true;
                        assert!((5.0..35.0).contains(&latitude), "{latitude}");
                    }
                    StormKind::Frontal => assert!((30.0..70.0).contains(&latitude), "{latitude}"),
                }
            }
        }
        assert!(seen_tropical);
        // Air circles a northern storm against the clock: east of its middle it blows north.
        let s = Storm {
            kind: StormKind::Frontal,
            center: direction(0.8, 0.0),
            radius: 1.0e6,
            strength: 1.0,
            turn: 1.0,
            age: 0.0,
            wind: 20.0,
        };
        let east_of_it = direction(0.8, 0.05);
        let blows = w.wind(east_of_it, &[s]) - w.belt_wind(east_of_it);
        assert!(blows.y > 5.0, "{blows:?}");
    }
    /// Wind by height and roughness, as measured on the Earth: at ten metres
    /// the sea has about seven tenths of the wind a kilometre up, a forest
    /// a third; a kilometre up they have the same; and it turns with height,
    /// opposite ways in the two halves of the world.
    #[test]
    fn wind_grows_and_turns_with_height() {
        let w = earth(86_400.0);
        let storms = [];
        for up in [
            DVec3::new(0.6, 0.5, 0.3).normalize(),
            DVec3::new(0.2, -0.6, 0.7).normalize(),
        ] {
            let at = |high: f64, rough: f64| w.wind_at(up, &storms, high, rough);
            let aloft = at(1000.0, 0.03).length();
            assert!((at(10.0, 0.03).length() - w.wind(up, &storms).length()).abs() < 1e-9);
            assert!((at(10.0, 0.0002).length() / aloft - 0.70).abs() < 0.02);
            assert!((at(10.0, 1.0).length() / aloft - 0.33).abs() < 0.02);
            assert!((at(1000.0, 1.0).length() - at(1000.0, 0.0002).length()).abs() < 1e-9);
            // Ever faster with height, and along the ground always.
            let mut last = 0.0;
            for high in [0.5, 2.0, 10.0, 50.0, 300.0, 1000.0, 4000.0, 12_000.0] {
                let here = at(high, 0.03);
                assert!(here.length() >= last && here.dot(up).abs() < 1e-9, "{high}");
                last = here.length();
            }
            assert!(last > 1.9 * aloft);
            // It turns: over forest more than over sea, clockwise seen from
            // above in the north, the other way in the south.
            let turned = |rough: f64| {
                let (low, high) = (at(10.0, rough), at(1000.0, rough));
                low.cross(high).dot(up).atan2(low.dot(high)).to_degrees()
            };
            assert!(turned(1.0).abs() > turned(0.0002).abs() + 15.0);
            assert!((turned(0.0002).abs() - 12.0).abs() < 2.0);
            assert!(turned(0.03) * up.y < 0.0, "{}", turned(0.03));
        }
        assert_eq!(roughness(-5.0, 0.9), 0.0002);
        assert!(roughness(5.0, 0.0) < 0.005 && (roughness(5.0, 0.9) - 1.0).abs() < 1e-9);
    }

    /// Gusts: the same moment the same gust; stronger over rough ground;
    /// and over time neither more nor less wind than without them.
    #[test]
    fn gusts_are_the_same_each_time_and_rougher_over_rough_ground() {
        let w = earth(86_400.0);
        let up = DVec3::new(0.3, 0.6, 0.5).normalize();
        assert_eq!(w.gust(up, 1234.5, 0.03), w.gust(up, 1234.5, 0.03));
        let spread = |rough: f64| {
            let all: Vec<f64> = (0..4000)
                .map(|i| w.gust(up, f64::from(i) * 1.7, rough).0)
                .collect();
            let mean = all.iter().sum::<f64>() / all.len() as f64;
            let wide = (all.iter().map(|g| (g - mean) * (g - mean)).sum::<f64>()
                / all.len() as f64)
                .sqrt();
            (mean, wide, all.iter().copied().fold(0.0, f64::max))
        };
        let (sea, wood) = (spread(0.0002), spread(1.0));
        assert!(
            (sea.0 - 1.0).abs() < 0.05 && (wood.0 - 1.0).abs() < 0.08,
            "{sea:?} {wood:?}"
        );
        assert!(wood.1 > 2.5 * sea.1 && sea.1 > 0.01);
        assert!(wood.2 < 2.2 && wood.2 > 1.15);
        // It changes from second to second, but not in leaps.
        let step = (w.gust(up, 500.0, 1.0).0 - w.gust(up, 500.2, 1.0).0).abs();
        assert!(step < 0.08, "{step}");
    }

    const SEA: fn(f64) -> Feels = |_| Feels::WARM_SEA;

    /// A tropical storm lives on warm sea and dies of what it comes over.
    #[test]
    fn a_tropical_storm_lives_on_warm_sea() {
        let life = 9.0 * DAY;
        // Over warm sea it grows to a storm in some days and holds.
        assert!(tropical_life(1.0 * DAY, life, &SEA) < 0.3);
        assert!(tropical_life(5.0 * DAY, life, &SEA) > 0.9);
        assert!(tropical_life(8.0 * DAY, life, &SEA) > 0.9);
        // Come ashore on the fifth day, it has lost more than half a day
        // later, as was measured, and is nearly gone after three.
        let ashore = |age: f64| Feels {
            land: age > 5.0 * DAY,
            warmth: 28.0,
            height: 100.0,
        };
        let (at, day, three) = (
            tropical_life(5.0 * DAY, life, &ashore),
            tropical_life(6.0 * DAY, life, &ashore),
            tropical_life(8.0 * DAY, life, &ashore),
        );
        assert!((0.25 * at..0.5 * at).contains(&day), "{at} then {day}");
        assert!(three < 0.08 * at, "{three}");
        // Over heights sooner.
        let hills = |age: f64| Feels {
            height: 2000.0,
            ..ashore(age)
        };
        assert!(tropical_life(6.0 * DAY, life, &hills) < 0.6 * day);
        // Over cool sea it never becomes one, and one that comes over it fades.
        let cool = |_: f64| Feels {
            warmth: 22.0,
            ..Feels::WARM_SEA
        };
        assert!(tropical_life(6.0 * DAY, life, &cool) < 0.04);
        let cools = |age: f64| Feels {
            warmth: if age > 5.0 * DAY { 20.0 } else { 28.0 },
            ..Feels::WARM_SEA
        };
        assert!(
            tropical_life(8.0 * DAY, life, &cools) < 0.4 * tropical_life(5.0 * DAY, life, &cools)
        );
    }

    /// A frontal storm uses up what it was born of: with nothing but sea
    /// under it, it is at its height after a day and a half to three and
    /// gone by the sixth. Land weakens it; it still crosses.
    #[test]
    fn a_frontal_storm_uses_itself_up() {
        let life = 6.0 * DAY;
        let over = |feels: &dyn Fn(f64) -> Feels| {
            let all: Vec<f64> = (0..=60)
                .map(|i| frontal_life(f64::from(i) * 0.1 * DAY, life, feels))
                .collect();
            let height = all.iter().copied().fold(0.0, f64::max);
            let when = all.iter().position(|&s| s == height).unwrap() as f64 * 0.1;
            (height, when, all[60])
        };
        let (height, when, last) = over(&SEA);
        assert!(height > 0.8, "{height}");
        assert!((1.5..3.0).contains(&when), "at its height on day {when}");
        assert!(last < 0.03, "{last}");
        let land = |_: f64| Feels {
            land: true,
            warmth: 0.0,
            height: 300.0,
        };
        let (on_land, _, last) = over(&land);
        assert!(on_land < 0.7 * height && on_land > 0.15, "{on_land}");
        assert!(last < 0.03, "{last}");
        // At its birth it is nothing yet.
        assert_eq!(frontal_life(0.0, life, &SEA), 0.0);
    }

    /// Told what lies under it, the weather has fewer storms over land,
    /// and the same moment still gives the same storms.
    #[test]
    fn storms_feel_what_lies_under_them() {
        let sea = earth(86_164.0);
        let land = earth(86_164.0).over(Under::new(48, 24, &|_| Feels {
            land: true,
            warmth: 0.0,
            height: 500.0,
        }));
        let (mut over_sea, mut over_land) = (0.0, 0.0);
        for day in 0..40 {
            let clock = f64::from(day) * DAY;
            let (a, b) = (sea.storms(clock), land.storms(clock));
            assert_eq!(b.len(), land.storms(clock).len());
            for (s, t) in a.iter().zip(&b) {
                // Its way is the same; only how it stands differs.
                assert_eq!(s.center, t.center);
                assert_eq!(
                    t.strength,
                    land.storms(clock)
                        .iter()
                        .find(|u| u.center == t.center)
                        .unwrap()
                        .strength
                );
                over_sea += s.strength;
                over_land += t.strength;
            }
        }
        assert!(over_land < 0.6 * over_sea, "{over_land} against {over_sea}");
    }

    /// The map under the weather gives back what was put in.
    #[test]
    fn the_map_under_the_weather() {
        let under = Under::new(72, 36, &|up| Feels {
            land: up.y > 0.0,
            warmth: (up.x * 10.0) as f32,
            height: (up.z * 10.0) as f32,
        });
        for (latitude, longitude) in [(0.7, 1.0), (-0.7, 4.0), (0.1, 6.2), (-1.5, 0.0)] {
            let up = direction(latitude, longitude);
            let feels = under.at(up);
            assert_eq!(feels.land, latitude > 0.0);
            assert!((f64::from(feels.warmth) - up.x * 10.0).abs() < 1.5);
            assert!((f64::from(feels.height) - up.z * 10.0).abs() < 1.5);
        }
    }
}
