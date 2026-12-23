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
const EARTH_SPIN: f64 = TAU / 86_164.0;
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
}

fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Weather {
    pub fn new(settings: Settings) -> Self {
        let spin = TAU / settings.day;
        // A rule of thumb: the belts narrow with the square root of the spin.
        let cells = (3.0 * (spin / EARTH_SPIN).sqrt()).round().clamp(1.0, 9.0) as u32;
        Self {
            settings,
            spin,
            cells,
        }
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
        let wave = (2.0 * f64::from(self.cells) * up.y.abs().asin()).sin();
        // Where the wave is positive the wind comes from the east and blows
        // towards the equator (trade winds); where negative, the reverse.
        east * (-BELT_WIND * wave) + north * (-BELT_DRIFT * wave * up.y.signum())
    }

    /// All storms alive at a moment, in seconds since the world began. The
    /// same moment always gives the same storms.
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
                    let part = age / life;
                    let latitude = track + (unit(mix(h ^ 1)) - 0.5) * 0.5 * width + 0.10 * part;
                    let longitude =
                        unit(mix(h ^ 2)) * TAU + 10.0 * age / (r * latitude.cos().max(0.2));
                    storms.push(Storm {
                        kind: StormKind::Frontal,
                        center: direction(sign * latitude, longitude),
                        radius: size * (0.7 + 0.5 * unit(mix(h ^ 3))),
                        strength: smooth(0.0, 0.25, part) * (1.0 - smooth(0.7, 1.0, part)),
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
                let part = age / life;
                let reach = width.min(0.5);
                let latitude = reach * (0.30 + 0.25 * unit(mix(h ^ 1))) + reach * 0.5 * part * part;
                let longitude = unit(mix(h ^ 2)) * TAU - 5.0 * age / (r * latitude.cos());
                storms.push(Storm {
                    kind: StormKind::Tropical,
                    center: direction(sign * latitude, longitude),
                    radius: 250_000.0 + 250_000.0 * unit(mix(h ^ 3)),
                    strength: smooth(0.0, 0.3, part) * (1.0 - smooth(0.75, 1.0, part)),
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

/// Longitude grows eastwards, the way the planet turns.
fn direction(latitude: f64, longitude: f64) -> DVec3 {
    DVec3::new(
        latitude.cos() * longitude.cos(),
        latitude.sin(),
        -latitude.cos() * longitude.sin(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
