//! How warm the sea is at its surface: the sea's part of the world's
//! temperature. See `docs/research/temperature.md`.
//!
//! By formula, for any place and any time of year, with nothing stepped:
//!
//! 1. **Sunshine.** How much a place gets in a day follows from its
//!    latitude, the tilt of the axis and the time of year, exactly.
//! 2. **The sea is slow.** Water holds so much heat that it swings far less
//!    through the year than land does, and is warmest long after midsummer.
//! 3. **Currents carry heat.** Steady winds drive the water of every ocean
//!    round in great rings. On the west side of an ocean the ring brings
//!    warm water from the equator; on the east side cold water from the
//!    pole, and there the wind also draws up cold water from below. Further
//!    towards the pole the ring turns the other way.
//! 4. **It cannot be colder than its freezing.** Below that it is ice.
//!
//! Which way a ring turns is read from the winds the world already has
//! (`weather.rs`): where the steady wind grows more westerly towards the
//! pole, the water between is turned one way; where it grows more easterly,
//! the other. A world that spins faster has more belts of wind and so more
//! rings, with nothing set here. Earth's values are settings.

use crate::weather::{BELT_WIND, Weather};
use glam::DVec3;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Tilt of the axis, in radians.
    pub tilt: f64,
    pub radius: f64,
    /// Degrees of the sea on the equator, and what a sea at the pole would
    /// have if it could not freeze.
    pub warmest: f64,
    pub coldest: f64,
    pub freezing: f64,
    /// The share of the swing through the year that the sea makes, of what
    /// the sunshine alone would give; and by how much of a year it is late.
    pub swing: f64,
    pub late: f64,
    /// Degrees a warm current adds and a cold one takes.
    pub warm_current: f64,
    pub cold_current: f64,
}

impl Settings {
    pub fn earth(radius: f64, tilt: f64) -> Self {
        Self {
            tilt,
            radius,
            warmest: 28.0,
            coldest: -6.0,
            freezing: -1.8,
            swing: 0.14,
            late: 0.18,
            warm_current: 4.0,
            cold_current: 6.0,
        }
    }
}

/// Sunshine in a day at a latitude (its sine) and a time of year, against
/// the equator's on the day the sun stands over it. `season` counts years:
/// 0 is the spring of the north, a quarter its midsummer.
pub fn sunshine(lat_sin: f64, tilt: f64, season: f64) -> f64 {
    let lat = lat_sin.clamp(-1.0, 1.0).asin();
    let sun = (tilt.sin() * (season * TAU).sin()).asin();
    // The half of the day, as an angle, that the sun is up.
    let up = (-lat.tan() * sun.tan()).clamp(-1.0, 1.0).acos();
    (up * lat.sin() * sun.sin() + lat.cos() * sun.cos() * up.sin()).max(0.0)
}

/// The same over a whole year.
pub fn sunshine_of_year(lat_sin: f64, tilt: f64) -> f64 {
    (0..24)
        .map(|k| sunshine(lat_sin, tilt, (f64::from(k) + 0.5) / 24.0))
        .sum::<f64>()
        / 24.0
}

fn ease(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The same latitude, so many metres further east.
fn east_of(up: DVec3, metres: f64, radius: f64) -> DVec3 {
    let around = (1.0 - up.y * up.y).sqrt().max(0.05);
    let (s, c) = (metres / (radius * around)).sin_cos();
    DVec3::new(up.x * c + up.z * s, up.y, up.z * c - up.x * s)
}

/// On which side of its ocean a place lies: 1 with land close to the west,
/// -1 with land close to the east, 0 in mid ocean or in a narrow sea.
pub fn side(up: DVec3, radius: f64, land: &dyn Fn(DVec3) -> bool) -> f64 {
    let mut sum = 0.0;
    for (far, weight) in [(500.0e3, 0.5), (1300.0e3, 0.3), (2400.0e3, 0.2)] {
        let west = f64::from(u8::from(land(east_of(up, -far, radius))));
        let east = f64::from(u8::from(land(east_of(up, far, radius))));
        sum += weight * (west - east);
    }
    sum
}

/// Which way the ring of water at a latitude (its sine) turns, from the
/// world's steady winds: 1 where it carries warm water up the west side of
/// an ocean, -1 where it carries cold water down it, and less between. None
/// on the equator, where the turning of the planet does not bend the water.
pub fn turn(weather: &Weather, lat_sin: f64) -> f64 {
    let lat = lat_sin.abs().clamp(0.0, 0.999).asin();
    let eastward = |lat: f64| {
        let up = DVec3::new(lat.cos(), lat.sin(), 0.0);
        weather
            .belt_wind(up)
            .dot(DVec3::Y.cross(up).normalize_or(DVec3::Z))
    };
    let step = 0.01;
    let grows = (eastward(lat + step) - eastward((lat - step).max(0.0))) / (2.0 * step);
    let most = BELT_WIND * 2.0 * f64::from(weather.cells);
    (grows / most).clamp(-1.0, 1.0) * ease(0.03, 0.2, lat_sin.abs())
}

/// What the currents add at a place, in degrees. `turn` as [`turn`] gives it.
pub fn current(
    up: DVec3,
    s: &Settings,
    land: &dyn Fn(DVec3) -> bool,
    turn: &dyn Fn(f64) -> f64,
) -> f64 {
    let turns = turn(up.y);
    if turns.abs() < 1e-6 {
        return 0.0;
    }
    let pushes = side(up, s.radius, land) * turns;
    if pushes > 0.0 {
        pushes * s.warm_current
    } else {
        pushes * s.cold_current
    }
}

/// Degrees of the sea's surface at a place and a time of year.
pub fn surface(
    up: DVec3,
    season: f64,
    s: &Settings,
    land: &dyn Fn(DVec3) -> bool,
    turn: &dyn Fn(f64) -> f64,
) -> f64 {
    let most = sunshine_of_year(0.0, s.tilt);
    let whole = sunshine_of_year(up.y, s.tilt) / most;
    let at_pole = sunshine_of_year(1.0, s.tilt) / most;
    let by_sun = |share: f64| {
        s.coldest + (s.warmest - s.coldest) * ((share - at_pole) / (1.0 - at_pole)).clamp(-0.5, 1.2)
    };
    // The year's mean, and a part of what the day's sunshine would make of
    // it, late.
    let now = sunshine(up.y, s.tilt, season - s.late) / most;
    let warm = by_sun(whole) + s.swing * (by_sun(now) - by_sun(whole)) + current(up, s, land, turn);
    warm.max(s.freezing)
}

/// How much of what lies around a place is sea, from 0 to 1, within some
/// hundred kilometres. For the land: near the sea, summers are cooler and
/// winters milder.
pub fn sea_around(up: DVec3, radius: f64, land: &dyn Fn(DVec3) -> bool) -> f64 {
    let east = DVec3::Y.cross(up).normalize_or(DVec3::X);
    let north = up.cross(east);
    let mut sea = 0;
    for k in 0..12 {
        let (sin, cos) = (f64::from(k) * TAU / 12.0).sin_cos();
        let far = if k % 2 == 0 { 150.0e3 } else { 450.0e3 } / radius;
        sea += u32::from(!land((up + (east * cos + north * sin) * far).normalize()));
    }
    f64::from(sea) / 12.0
}

/// Whether the sea is frozen over there and then.
pub fn frozen(
    up: DVec3,
    season: f64,
    s: &Settings,
    land: &dyn Fn(DVec3) -> bool,
    turn: &dyn Fn(f64) -> f64,
) -> bool {
    surface(up, season, s, land, turn) <= s.freezing + 1e-9
}

/// The warmest and coldest the surface gets in a year.
pub fn range(
    up: DVec3,
    s: &Settings,
    land: &dyn Fn(DVec3) -> bool,
    turn: &dyn Fn(f64) -> f64,
) -> (f64, f64) {
    (0..12)
        .map(|k| surface(up, f64::from(k) / 12.0, s, land, turn))
        .fold((f64::MAX, f64::MIN), |(low, high), t| {
            (low.min(t), high.max(t))
        })
}

/// A direction from a latitude and a longitude in degrees, east counted as
/// the winds count it.
pub fn place(lat: f64, long: f64) -> DVec3 {
    let (ls, lc) = (lat * PI / 180.0).sin_cos();
    let (s, c) = (long * PI / 180.0).sin_cos();
    DVec3::new(lc * c, ls, -lc * s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f64 = 6_371_000.0;

    fn earth() -> Settings {
        Settings::earth(R, 23.4f64.to_radians())
    }

    /// One continent from pole to pole, 60 degrees wide, and one ocean.
    fn land(up: DVec3) -> bool {
        up.x > 0.0 && (up.z / up.x).atan().to_degrees().abs() < 30.0
    }

    fn open(_: DVec3) -> bool {
        false
    }

    fn winds(day: f64) -> Weather {
        Weather::new(crate::weather::Settings {
            seed: 1,
            day,
            radius: R,
        })
    }

    #[test]
    fn sunshine_follows_latitude_and_season() {
        let tilt = 23.4f64.to_radians();
        // The equator at the equinox is the measure.
        assert!((sunshine(0.0, tilt, 0.0) - 1.0).abs() < 1e-9);
        // The pole has none in winter, and in midsummer more in a day than
        // the equator: the sun does not set.
        assert_eq!(sunshine(1.0, tilt, 0.75), 0.0);
        assert!(sunshine(1.0, tilt, 0.25) > sunshine(0.0, tilt, 0.25));
        // Over the year the equator has most, the pole under half of it.
        let pole = sunshine_of_year(1.0, tilt) / sunshine_of_year(0.0, tilt);
        assert!(pole > 0.35 && pole < 0.5, "{pole}");
        // An upright axis: no seasons, and a pole with almost no sun.
        assert!((sunshine(0.5, 0.0, 0.25) - sunshine(0.5, 0.0, 0.75)).abs() < 1e-9);
        assert!(sunshine_of_year(1.0, 0.0) < 0.01);
    }

    #[test]
    fn the_sea_is_warm_at_the_equator_cold_at_the_poles_and_slow() {
        let s = earth();
        let w = winds(86_164.0);
        let turns = |y: f64| turn(&w, y);
        let at = |lat: f64, season: f64| surface(place(lat, 180.0), season, &s, &open, &turns);
        println!("the year's range at 0, 30, 45, 60, 80 degrees north:");
        for lat in [0.0, 30.0, 45.0, 60.0, 80.0] {
            let (low, high) = range(place(lat, 180.0), &s, &open, &turns);
            println!("  {lat}: {low:.1} to {high:.1}");
        }
        assert!(at(0.0, 0.0) > 26.0 && at(45.0, 0.0) < 18.0 && at(45.0, 0.0) > 6.0);
        // Never colder than its freezing; and the far north is frozen in
        // winter.
        assert_eq!(at(85.0, 0.75), s.freezing);
        assert!(frozen(place(85.0, 0.0), 0.8, &s, &open, &turns));
        // The swing is a few degrees, and the warmest time is after
        // midsummer, towards autumn.
        let months: Vec<f64> = (0..12).map(|k| at(40.0, f64::from(k) / 12.0)).collect();
        let warmest = (0..12)
            .max_by(|a, b| months[*a].total_cmp(&months[*b]))
            .unwrap_or(0);
        let swing = months.iter().cloned().fold(f64::MIN, f64::max)
            - months.iter().cloned().fold(f64::MAX, f64::min);
        println!(
            "at 40 north: swing {swing:.1} degrees, warmest in month {warmest} after the spring equinox"
        );
        assert!((3.0..10.0).contains(&swing));
        assert!((4..=6).contains(&warmest), "midsummer is month 3");
        // The south has its summer when the north has its winter.
        assert!(at(-40.0, 0.9) > at(-40.0, 0.4));
    }

    #[test]
    fn currents_make_one_shore_warm_and_the_other_cold() {
        let s = earth();
        // The continent lies about longitude 0. East of it, at 40 east, the
        // land is to the west: the west side of the ocean.
        let w = winds(86_164.0);
        let turns = |y: f64| turn(&w, y);
        // The rings as Earth has them: one way at 30 degrees, the other at 60.
        assert!(turns(0.5) > 0.9 && turns(0.866) < -0.9 && turns(0.0) == 0.0);
        // A world that turns four times as fast has twice the belts, and at
        // 30 degrees a ring that turns the other way.
        let fast = winds(86_164.0 / 4.0);
        assert!(fast.cells == 6 && turn(&fast, 0.5) < -0.9);
        let west_side = |lat: f64| surface(place(lat, 40.0), 0.0, &s, &land, &turns);
        let east_side = |lat: f64| surface(place(lat, -40.0), 0.0, &s, &land, &turns);
        let mid = |lat: f64| surface(place(lat, 180.0), 0.0, &s, &land, &turns);
        println!(
            "at 25 north: west side {:.1}, mid ocean {:.1}, east side {:.1}",
            west_side(25.0),
            mid(25.0),
            east_side(25.0)
        );
        println!(
            "at 58 north: west side {:.1}, mid ocean {:.1}, east side {:.1}",
            west_side(58.0),
            mid(58.0),
            east_side(58.0)
        );
        assert!(west_side(25.0) > mid(25.0) + 1.0 && east_side(25.0) < mid(25.0) - 1.5);
        // Nearer the pole it is the other way round.
        assert!(east_side(58.0) > west_side(58.0) + 2.0);
        // None on the equator, and none in mid ocean.
        assert_eq!(current(place(0.0, 40.0), &s, &land, &turns), 0.0);
        assert_eq!(current(place(25.0, 180.0), &s, &land, &turns), 0.0);
        // A shore has sea on one side; mid continent has none about it.
        assert!(sea_around(place(10.0, 0.0), R, &land) < 0.01);
        assert!((0.2..0.8).contains(&sea_around(place(10.0, 30.5), R, &land)));
    }
}
