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
//! Where a place lies in its ocean is found by walking along its latitude to
//! the shores on either side ([`shores`]); small islands are walked past.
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

/// Metres along its latitude from a place to the nearest shore of a
/// landmass, westwards and eastwards; `REACH` if there is none that near.
///
/// A shore counts only if it is a wall to the water: land that is also there
/// a little to the north or south, or a little further on. A lone island or
/// a chain of small ones lets a current through, and does not count.
pub fn shores(up: DVec3, radius: f64, land: &dyn Fn(DVec3) -> bool) -> (f64, f64) {
    // Never further than half way round at this latitude.
    let around = PI * radius * (1.0 - up.y * up.y).sqrt();
    let reach = REACH.min(around);
    let north_of = |p: DVec3, metres: f64| {
        let east = DVec3::Y.cross(p).normalize_or(DVec3::X);
        (p + p.cross(east) * (metres / radius)).normalize()
    };
    let march = |sign: f64| {
        let mut far = STEP * 0.5;
        while far < reach {
            let at = east_of(up, sign * far, radius);
            if land(at) {
                let beyond = east_of(up, sign * (far + 1.5 * STEP), radius);
                let wall = u8::from(land(north_of(at, WALL)))
                    + u8::from(land(north_of(at, -WALL)))
                    + u8::from(land(beyond));
                if wall >= 2 {
                    return far;
                }
            }
            far += STEP;
        }
        REACH
    };
    (march(-1.0), march(1.0))
}

/// How far the search for a shore goes, its step, and how far to the side
/// land must also lie to be a wall.
const REACH: f64 = 7000.0e3;
const STEP: f64 = 120.0e3;
const WALL: f64 = 200.0e3;

/// On which side of its ocean a place lies, and how much that counts: up to
/// 1 hard by a western shore, down to -1 by an eastern one, 0 in mid ocean.
///
/// - **A ring needs room.** In a sea under some 800 km wide the wind cannot
///   wind the water up, and there is none; it is whole from 4,000 km.
/// - **The warm side is narrow and strong, the cold side broad and mild.**
///   The turning of the planet presses every ring against the west shore of
///   its ocean: the warm current there is a jet a few hundred kilometres
///   wide, while the cold return spreads over a thousand and more.
pub fn side(up: DVec3, radius: f64, land: &dyn Fn(DVec3) -> bool) -> f64 {
    let (west, east) = shores(up, radius, land);
    if west >= REACH && east >= REACH {
        return 0.0;
    }
    let room = ease(800.0e3, 4000.0e3, west + east);
    room * ((-west / 450.0e3).exp() - (-east / 1300.0e3).exp())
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

/// The year's mean at the surface, without the walk through the months.
pub fn mean_surface(
    up: DVec3,
    s: &Settings,
    land: &dyn Fn(DVec3) -> bool,
    turn: &dyn Fn(f64) -> f64,
) -> f64 {
    let most = sunshine_of_year(0.0, s.tilt);
    let whole = sunshine_of_year(up.y, s.tilt) / most;
    let at_pole = sunshine_of_year(1.0, s.tilt) / most;
    let by_sun = s.coldest
        + (s.warmest - s.coldest) * ((whole - at_pole) / (1.0 - at_pole)).clamp(-0.5, 1.2);
    (by_sun + current(up, s, land, turn)).max(s.freezing)
}

/// The sea's warmth over a whole planet, worked out once and then read.
/// Rows run evenly from pole to pole by the sine of the latitude, columns
/// evenly round.
pub struct Table {
    warm: Vec<f32>,
}

/// The table keeps its degrees in steps of a 255th between these two, so
/// that the pictures made from it for drawing say exactly the same.
pub const LOWEST: f32 = -2.0;
pub const HIGHEST: f32 = 32.0;

const ROWS: usize = 96;
const COLUMNS: usize = 192;
/// Until the sky's own numbers are read here: Earth's tilt, in radians, and
/// its day, in seconds.
const TILT: f64 = 0.409;
const DAY: f64 = 86_164.0;

impl Table {
    pub fn new(planet: &crate::terrain::Planet) -> Self {
        let s = Settings::earth(planet.radius, TILT);
        let weather = Weather::new(crate::weather::Settings {
            seed: planet.seed,
            day: DAY,
            radius: planet.radius,
        });
        let rows: Vec<usize> = (0..ROWS).collect();
        let threads = std::thread::available_parallelism()
            .map_or(2, usize::from)
            .min(8);
        let mut warm = vec![0.0f32; ROWS * COLUMNS];
        std::thread::scope(|on| {
            let (s, weather) = (&s, &weather);
            for (part, out) in rows
                .chunks(ROWS.div_ceil(threads))
                .zip(warm.chunks_mut(ROWS.div_ceil(threads) * COLUMNS))
            {
                on.spawn(move || {
                    let land = |up: DVec3| planet.height(up, 20_000.0).value > 0.0;
                    let turns = |y: f64| turn(weather, y);
                    for (k, row) in part.iter().enumerate() {
                        let y = (*row as f64 + 0.5) / ROWS as f64 * 2.0 - 1.0;
                        let r = (1.0 - y * y).sqrt();
                        for column in 0..COLUMNS {
                            let (sin, cos) =
                                ((column as f64 + 0.5) / COLUMNS as f64 * TAU).sin_cos();
                            out[k * COLUMNS + column] =
                                mean_surface(DVec3::new(r * cos, y, r * sin), s, &land, &turns)
                                    as f32;
                        }
                    }
                });
            }
        });
        for w in &mut warm {
            let step = ((*w - LOWEST) / (HIGHEST - LOWEST) * 255.0)
                .round()
                .clamp(0.0, 255.0);
            *w = LOWEST + step / 255.0 * (HIGHEST - LOWEST);
        }
        Self { warm }
    }

    /// The table as a picture for drawing: points across, points down, and
    /// one number from 0 to 255 for each, `LOWEST` to `HIGHEST`.
    pub fn picture(&self) -> (u32, u32, Vec<u8>) {
        let bytes = self
            .warm
            .iter()
            .map(|w| ((w - LOWEST) / (HIGHEST - LOWEST) * 255.0).round() as u8);
        (COLUMNS as u32, ROWS as u32, bytes.collect())
    }

    /// Such a picture before a planet is known: of the same size, and empty.
    pub fn no_picture() -> (u32, u32, Vec<u8>) {
        (COLUMNS as u32, ROWS as u32, vec![0; COLUMNS * ROWS])
    }

    /// Degrees of the sea's surface in a direction, the year's mean.
    pub fn at(&self, up: DVec3) -> f32 {
        let row =
            ((up.y.clamp(-1.0, 1.0) + 1.0) * 0.5 * ROWS as f64 - 0.5).clamp(0.0, ROWS as f64 - 1.0);
        let column = (up.z.atan2(up.x).rem_euclid(TAU) / TAU * COLUMNS as f64 - 0.5)
            .rem_euclid(COLUMNS as f64);
        let (r, c) = (row.floor() as usize, column.floor() as usize);
        let (fr, fc) = ((row - row.floor()) as f32, (column - column.floor()) as f32);
        let get = |r: usize, c: usize| self.warm[r.min(ROWS - 1) * COLUMNS + c % COLUMNS];
        let low = get(r, c) + (get(r, c + 1) - get(r, c)) * fc;
        let high = get(r + 1, c) + (get(r + 1, c + 1) - get(r + 1, c)) * fc;
        low + (high - low) * fr
    }

    /// The table of a planet. It is made the first time it is asked for and
    /// kept; the same planet always gives the same table.
    pub fn of(planet: &crate::terrain::Planet) -> std::sync::Arc<Table> {
        type Kept = Vec<((u64, u64, u64), std::sync::Arc<Table>)>;
        static KEPT: std::sync::RwLock<Kept> = std::sync::RwLock::new(Vec::new());
        let key = (planet.seed, planet.radius.to_bits(), planet.sea.to_bits());
        // Many may read at once; only the first to ask for a planet waits.
        let found = |kept: &Kept| kept.iter().find(|k| k.0 == key).map(|k| k.1.clone());
        if let Some(table) = found(
            &KEPT
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        ) {
            return table;
        }
        let mut kept = KEPT
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(table) = found(&kept) {
            return table;
        }
        let made = std::sync::Arc::new(Table::new(planet));
        if kept.len() >= 4 {
            kept.remove(0);
        }
        kept.push((key, made.clone()));
        made
    }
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

/// How the whole world's warmth wanders through its history.
#[derive(Clone, Copy, Debug)]
pub struct Ages {
    pub seed: u64,
    /// Years a long age lasts, about, and how many degrees it may lie above
    /// or below the middle.
    pub age: f64,
    pub age_swing: f64,
    /// Below so many degrees of a long age, ice sheets can stand, and the
    /// world falls into a beat of ice ages.
    pub ice_below: f64,
    /// Degrees the world's own make adds for good: land about the poles
    /// gives ice a place to stand and cools it. See [`Ages::for_world`].
    pub lean: f64,
    /// Years between ice ages, the two lesser beats, and the degrees the
    /// world loses at the depth of one.
    pub beat: f64,
    pub lesser: (f64, f64),
    pub ice_swing: f64,
    /// Degrees of the wander over centuries.
    pub wander: f64,
    /// The poles change so many times more than the equator.
    pub at_poles: f64,
    /// Metres the sea falls for each degree the world cools while ice
    /// sheets stand, and the most it falls.
    pub sea_falls: f64,
    pub sea_lowest: f64,
}

impl Ages {
    /// Earth's: long ages of some hundred and fifty million years; within a
    /// cold one, an ice age about every hundred thousand years, with beats
    /// of forty-one and twenty-three thousand from the wobble of the axis
    /// and of the path round the sun.
    pub fn earth(seed: u64) -> Self {
        Self {
            seed,
            age: 150.0e6,
            age_swing: 6.0,
            ice_below: -2.4,
            lean: 0.0,
            beat: 100.0e3,
            lesser: (41.0e3, 23.0e3),
            ice_swing: 5.0,
            wander: 0.4,
            at_poles: 2.5,
            sea_falls: 25.0,
            sea_lowest: 130.0,
        }
    }

    /// For a world of which so much of the ground beyond 60 degrees is land,
    /// from 0 to 1. Ice sheets stand on land: a world with seas at both
    /// poles is hard to freeze, one with land there is easily cold. Earth
    /// has about a third.
    pub fn for_world(seed: u64, polar_land: f64) -> Self {
        Self {
            lean: -4.0 * (polar_land - 0.33),
            ..Self::earth(seed)
        }
    }

    /// A smooth wander between -1 and 1 that changes about once in `period`.
    fn drift(&self, years: f64, period: f64, salt: u64) -> f64 {
        let x = years / period;
        let at = |k: f64| {
            let h =
                crate::seed::mix(self.seed ^ crate::seed::mix((k as i64 as u64) ^ (salt << 48)));
            (h >> 11) as f64 / (1u64 << 52) as f64 - 1.0
        };
        let (k, t) = (x.floor(), x - x.floor());
        at(k) + (at(k + 1.0) - at(k)) * t * t * (3.0 - 2.0 * t)
    }

    /// The long age at a time, in degrees about the middle: above, a hot
    /// age with no ice anywhere; below, a cold one.
    pub fn long_age(&self, years: f64) -> f64 {
        self.lean
            + self.age_swing
                * (0.7 * self.drift(years, self.age, 1)
                    + 0.3 * self.drift(years, self.age * 0.31, 2))
    }

    /// How much ice sheets rule the time, from 0 to 1.
    pub fn icy(&self, years: f64) -> f64 {
        ease(
            self.ice_below + 1.5,
            self.ice_below - 1.5,
            self.long_age(years),
        )
    }

    /// Degrees the whole world is warmer or colder than its middle, at a
    /// time in years since it began. Any moment can be asked for.
    pub fn shift(&self, years: f64) -> f64 {
        self.shift_with(years, &[])
    }

    /// The same with what has happened to the world: see [`Pull`].
    pub fn shift_with(&self, years: f64, pulls: &[Pull]) -> f64 {
        let age = self.long_age(years) + pulls.iter().map(|p| p.at(years)).sum::<f64>();
        let icy = ease(self.ice_below + 1.5, self.ice_below - 1.5, age);
        // Small ice sheets come and go with the nodding of the axis, the
        // shorter beat. Only great ones outlast it: they build through
        // several nods, for most of the long beat, and then go in a tenth of
        // it. So a cold age begins with short mild ice ages and ends with
        // long hard ones.
        let great = ease(0.45, 0.85, icy);
        let turn = years / self.beat;
        let through = turn - turn.floor();
        let depth = 0.6 + 0.4 * (0.5 + 0.5 * self.drift(turn.floor(), 1.0, 3));
        let built = if through < 0.9 {
            through / 0.9
        } else {
            1.0 - ease(0.9, 1.0, through)
        };
        let nod = 0.5 - 0.5 * (TAU * years / self.lesser.0).cos();
        let ripple =
            0.08 * (TAU * years / self.lesser.0).sin() + 0.05 * (TAU * years / self.lesser.1).sin();
        let ice = great * depth * built.powf(0.7) + icy * (1.0 - great) * 0.35 * nod;
        // With no ice to build, the same beats are only ripples.
        age - self.ice_swing * (ice + (0.15 + 0.85 * icy) * ripple)
            + self.wander * self.drift(years, 350.0, 4)
    }

    /// The same at a latitude (its sine): more towards the poles, where ice
    /// and snow throw the sunshine back.
    pub fn shift_at(&self, years: f64, lat_sin: f64) -> f64 {
        self.shift(years) * (1.0 + (self.at_poles - 1.0) * lat_sin * lat_sin)
    }

    /// Metres the sea stands above or below today's: water that lies on the
    /// land as ice is missing from the sea.
    pub fn sea_level(&self, years: f64) -> f64 {
        let colder = (self.long_age(years) - self.shift(years)).max(0.0);
        -(self.icy(years) * colder * self.sea_falls).min(self.sea_lowest)
    }
}

/// Something that happened to the world and pulls its warmth for a time.
/// These are for the other lines to hand in: the labs know when plants took
/// the land, the ground knows its eruptions, the sky what fell.
#[derive(Clone, Copy, Debug)]
pub struct Pull {
    /// Years since the world began.
    pub when: f64,
    /// Degrees at its strongest.
    pub degrees: f64,
    /// Years it takes to come on, and years after which it is half gone.
    pub rise: f64,
    pub lasts: f64,
}

impl Pull {
    /// Plants take the land. Roots break rock, and broken rock binds the
    /// gas that keeps the world warm; dead wood buries more. Cold for a
    /// hundred million years.
    pub fn plants_take_land(when: f64) -> Self {
        Self {
            when,
            degrees: -4.0,
            rise: 30.0e6,
            lasts: 90.0e6,
        }
    }

    /// Mountains rise where lands meet: fresh rock to weather. Cold.
    pub fn mountains_rise(when: f64) -> Self {
        Self {
            when,
            degrees: -2.5,
            rise: 10.0e6,
            lasts: 40.0e6,
        }
    }

    /// A flood of lava. First its ash and haze: years of cold. Then its
    /// gas: warm for a long time. This is the second.
    pub fn lava_flood(when: f64) -> Self {
        Self {
            when,
            degrees: 4.0,
            rise: 0.2e6,
            lasts: 1.5e6,
        }
    }

    /// The winter after a great eruption or a fall from the sky: dust and
    /// haze hide the sun. Sharp, and soon over.
    pub fn dark_winter(when: f64, degrees: f64) -> Self {
        Self {
            when,
            degrees: -degrees.abs(),
            rise: 0.5,
            lasts: 4.0,
        }
    }

    pub fn at(&self, years: f64) -> f64 {
        let since = years - self.when;
        if since <= 0.0 {
            return 0.0;
        }
        self.degrees
            * ease(0.0, self.rise, since)
            * 0.5f64.powf((since - self.rise).max(0.0) / self.lasts)
    }
}

/// Degrees a sun of another brightness makes of the world, `light` being
/// times today's. A young sun is fainter by a third, which alone would
/// freeze everything; but a young world has thicker air that holds heat in,
/// and `made_up` is the share of the loss that this makes good.
pub fn from_the_sun(light: f64, made_up: f64) -> f64 {
    288.0 * (light.max(0.01).powf(0.25) - 1.0) * (1.0 - made_up)
}

/// What the world's written history does to its warmth: its floods of lava,
/// what fell on it, and the day plants took the land. `today` is the world's
/// age in years. The history counts in million years before today.
pub fn pulls_of(history: &crate::descent::History, today: f64) -> Vec<Pull> {
    let then = |before: f64| today - before * 1.0e6;
    let mut all = vec![Pull::plants_take_land(then(history.begins))];
    for e in &history.events {
        let hard = f64::from(e.severity);
        // Dust and haze first, whatever it was.
        all.push(Pull::dark_winter(then(e.at), 4.0 + 10.0 * hard));
        if e.name.contains("lava") {
            all.push(Pull {
                degrees: 2.0 + 5.0 * hard,
                ..Pull::lava_flood(then(e.at))
            });
        }
    }
    all
}

/// How much of the ground beyond 60 degrees of latitude is land.
pub fn polar_land(land: &dyn Fn(DVec3) -> bool) -> f64 {
    let mut found = 0;
    for k in 0..400 {
        // Evenly over both caps.
        let y = (0.866 + 0.134 * (f64::from(k / 2) + 0.5) / 200.0)
            * if k % 2 == 0 { 1.0 } else { -1.0 };
        let r = (1.0 - y * y).sqrt();
        let (sin, cos) = (f64::from(k) * 2.399_963_229_728_653).sin_cos();
        found += u32::from(land(DVec3::new(r * cos, y, r * sin)));
    }
    f64::from(found) / 400.0
}

/// The sea's surface at a place, a time of year and a time in history.
pub fn surface_in(
    up: DVec3,
    season: f64,
    years: f64,
    s: &Settings,
    ages: &Ages,
    land: &dyn Fn(DVec3) -> bool,
    turn: &dyn Fn(f64) -> f64,
) -> f64 {
    let moved = Settings {
        warmest: s.warmest + ages.shift(years),
        coldest: s.coldest + ages.shift_at(years, 1.0),
        ..*s
    };
    surface(up, season, &moved, land, turn)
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
        let west_side = |lat: f64| surface(place(lat, 33.0), 0.0, &s, &land, &turns);
        let east_side = |lat: f64| surface(place(lat, -33.0), 0.0, &s, &land, &turns);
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
        assert!(current(place(25.0, 180.0), &s, &land, &turns).abs() < 0.1);
        // A shore has sea on one side; mid continent has none about it.
        assert!(sea_around(place(10.0, 0.0), R, &land) < 0.01);
        assert!((0.2..0.8).contains(&sea_around(place(10.0, 30.5), R, &land)));
    }

    /// What used to fool it: a lone island, a chain of islets, and a narrow
    /// sea. And the two sides of an ocean are not alike.
    #[test]
    fn islands_and_narrow_seas_do_not_make_currents() {
        let at = place(25.0, 180.0);
        // A round island 150 km across, 400 km to the west, in open ocean.
        let islet = east_of(at, -400.0e3, R);
        let island = |up: DVec3| up.distance(islet) * R < 75.0e3;
        assert_eq!(side(at, R, &island), 0.0);
        // A chain of such islets from north to south, one every 500 km.
        let chain = |up: DVec3| {
            (-4..=4).any(|k| up.distance(place(25.0 + 4.5 * f64::from(k), 176.0)) * R < 70.0e3)
        };
        assert_eq!(side(at, R, &chain), 0.0);
        // The same place with a real shore there: a current.
        let shore = |up: DVec3| land(up) || up.distance(islet) * R < 250.0e3;
        assert!(side(at, R, &shore) > 0.2, "{}", side(at, R, &shore));
        // A sea 600 km wide between two lands: no room for a ring.
        let strait = |up: DVec3| !(87.0..93.0).contains(&up.z.atan2(up.x).to_degrees().abs());
        let inside = place(25.0, 90.0);
        assert!(
            !strait(inside) && side(inside, R, &strait).abs() < 0.02,
            "{}",
            side(inside, R, &strait)
        );
        // Across an ocean: a narrow warm side, a broad cold side.
        let across: Vec<f64> = (0..10)
            .map(|k| side(place(25.0, 31.0 + 33.0 * f64::from(k)), R, &land))
            .collect();
        println!("across the ocean, west to east: {across:.2?}");
        assert!(
            across[0] > 0.5 && across[1].abs() < 0.1,
            "the warm side is narrow"
        );
        assert!(
            across[9] < -0.7 && across[8] < -0.05,
            "the cold side is broad"
        );
        // And it changes little from one step to the next: no seams.
        let steps: Vec<f64> = (0..200)
            .map(|k| side(place(25.0, 32.0 + 0.05 * f64::from(k)), R, &land))
            .collect();
        let jump = steps
            .windows(2)
            .map(|w| (w[0] - w[1]).abs())
            .fold(0.0, f64::max);
        assert!(jump < 0.3, "a jump of {jump}");
    }

    /// On the engine's own planet: how much of the sea has a current, and
    /// what one answer costs.
    #[test]
    fn on_a_real_planet() {
        let planet = crate::terrain::Planet::new(1, R, 0.0, crate::gravity::EARTH);
        let is_land = |up: DVec3| planet.height(up, 20_000.0).value > 0.0;
        let began = std::time::Instant::now();
        let (mut sea, mut warm, mut cold) = (0, 0, 0);
        for k in 0..3000 {
            let y = 1.0 - 2.0 * (f64::from(k) + 0.5) / 3000.0;
            let r = (1.0 - y * y).sqrt();
            let (sin, cos) = (f64::from(k) * 2.399_963_229_728_653).sin_cos();
            let up = DVec3::new(r * cos, y, r * sin);
            if is_land(up) {
                continue;
            }
            sea += 1;
            let here = side(up, R, &is_land);
            warm += u32::from(here > 0.25);
            cold += u32::from(here < -0.25);
        }
        let each = began.elapsed().as_secs_f64() * 1000.0 / 3000.0;
        println!(
            "{sea} places at sea: {warm} by a warm shore, {cold} by a cold one; {each:.2} ms an answer"
        );
        assert!(warm > 0 && cold > warm, "the cold side is the broader");
    }

    /// Long hot and cold ages; within the cold ones, ice ages that build
    /// slowly and end fast; any moment the same whenever it is asked.
    #[test]
    fn the_world_has_hot_ages_and_ice_ages() {
        let a = Ages::earth(7);
        assert_eq!(a.shift(1.234e9), a.shift(1.234e9));
        let (mut hot, mut cold, mut low, mut high) = (None, None, f64::MAX, f64::MIN);
        for k in 0..4540 {
            let years = f64::from(k) * 1.0e6;
            let age = a.long_age(years);
            (low, high) = (low.min(age), high.max(age));
            if hot.is_none() && age > 3.0 {
                hot = Some(years);
            }
            if cold.is_none() && age < -3.5 {
                cold = Some(years);
            }
        }
        let cold_ages = (0..4540)
            .filter(|k| a.icy(f64::from(*k) * 1.0e6) > 0.5)
            .count();
        println!(
            "long ages from {low:.1} to {high:.1} degrees; ice sheets stand in {cold_ages} of 4540 million years"
        );
        // Earth has been without ice for about 85% of its time.
        assert!((350..1150).contains(&cold_ages));
        let (hot, cold) = (hot.expect("a hot age"), cold.expect("a cold age"));
        // Through a cold age, a thousand years at a time for a million.
        let run = |from: f64| {
            (0..1000)
                .map(|k| a.shift(from + f64::from(k) * 1000.0) - a.long_age(from))
                .collect::<Vec<f64>>()
        };
        let (in_cold, in_hot) = (run(cold), run(hot));
        let span = |v: &[f64]| {
            v.iter().cloned().fold(f64::MIN, f64::max) - v.iter().cloned().fold(f64::MAX, f64::min)
        };
        println!(
            "within a million years: {:.1} degrees of swing in a cold age, {:.1} in a hot one",
            span(&in_cold),
            span(&in_hot)
        );
        assert!(span(&in_cold) > 3.5 && span(&in_hot) < 2.5);
        // Cooling takes far longer than warming.
        // Taken twenty thousand years apart, so that the small beats do not count.
        let cooling = in_cold.windows(21).filter(|w| w[20] < w[0]).count();
        println!("in the cold age it is cooling {cooling} thousand years in every 980");
        assert!(cooling > 620);
        // The poles change more, the sea falls, and the ice comes nearer
        // the equator.
        let s = earth();
        let deepest = (0..1000)
            .map(|k| cold + f64::from(k) * 1000.0)
            .min_by(|p, q| a.shift(*p).total_cmp(&a.shift(*q)))
            .unwrap_or(cold);
        assert!(a.shift_at(deepest, 1.0).abs() > 2.0 * a.shift(deepest).abs());
        let edge = |years: f64| {
            (0..90)
                .map(f64::from)
                .find(|lat| {
                    surface_in(place(*lat, 180.0), 0.75, years, &s, &a, &open, &|_| 0.0)
                        <= s.freezing
                })
                .unwrap_or(90.0)
        };
        println!(
            "at its coldest: the world {:.1} degrees down, the sea {:.0} m lower, winter ice from {} degrees north; in the hot age from {}",
            a.shift(deepest),
            a.sea_level(deepest),
            edge(deepest),
            edge(hot)
        );
        assert!(a.sea_level(deepest) < -60.0 && a.sea_level(hot) == 0.0);
        assert!(edge(deepest) < edge(hot) - 10.0);
    }

    /// What happens to a world pulls its warmth: for an age, for a while, or
    /// for a few years. And land at the poles makes a cold world.
    #[test]
    fn what_happens_to_a_world_changes_its_warmth() {
        let a = Ages::earth(7);
        let at = 4.0e9;
        let plants = [Pull::plants_take_land(at)];
        let pulled = |years: f64, pulls: &[Pull]| pulls.iter().map(|p| p.at(years)).sum::<f64>();
        assert_eq!(pulled(at - 1.0, &plants), 0.0);
        assert!(pulled(at + 40.0e6, &plants) < -3.0 && pulled(at + 700.0e6, &plants) > -0.3);
        assert!(a.shift_with(at + 40.0e6, &plants) < a.shift(at + 40.0e6));
        // A flood of lava: a dark winter of years, then warmth for a million.
        let flood = [Pull::dark_winter(at, 6.0), Pull::lava_flood(at)];
        let moved = |years: f64| pulled(years, &flood);
        println!(
            "after a flood of lava: {:.1} degrees in year 1, {:.1} after 60 years, {:.1} after 300,000, {:.1} after 10 million",
            moved(at + 1.0),
            moved(at + 60.0),
            moved(at + 3.0e5),
            moved(at + 1.0e7)
        );
        assert!(
            moved(at + 1.0) < -4.0
                && moved(at + 60.0).abs() < 0.3
                && moved(at + 3.0e5) > 3.0
                && moved(at + 1.0e7) < 0.2
        );
        // A world with seas at its poles against one with land there.
        let icy_share = |a: &Ages| {
            (0..4540)
                .filter(|k| a.icy(f64::from(*k) * 1.0e6) > 0.5)
                .count()
        };
        let (seas, lands) = (Ages::for_world(7, 0.0), Ages::for_world(7, 0.9));
        println!(
            "ice sheets stand in {} of 4540 million years with seas at the poles, in {} with land there",
            icy_share(&seas),
            icy_share(&lands)
        );
        assert!(icy_share(&lands) > 3 * icy_share(&seas).max(50));
        assert!((polar_land(&land) - 60.0 / 360.0).abs() < 0.05 && polar_land(&open) == 0.0);
    }

    /// The world's own history, read into pulls; and its young sun.
    #[test]
    fn the_worlds_history_and_its_sun_are_read() {
        let today = 4.54e9;
        let pulls = pulls_of(&crate::descent::History::usual(), today);
        let pulled = |years: f64| pulls.iter().map(|p| p.at(years)).sum::<f64>();
        // Before plants: nothing. Fifty million years after: cold.
        assert_eq!(pulled(today - 600.0e6), 0.0);
        assert!(pulled(today - 490.0e6) < -3.0);
        // The year after the two falls, and the age after the flood of lava.
        assert!(pulled(today - 250.0e6 + 1.0) < pulled(today - 250.0e6 - 1.0) - 8.0);
        assert!(pulled(today - 400.0e6 + 0.3e6) > pulled(today - 400.0e6 - 1.0) + 2.0);
        println!(
            "the world's history pulls {:.1} degrees today",
            pulled(today)
        );
        // A sun at seven tenths, with four fifths made up by thicker air.
        let young = from_the_sun(0.7, 0.8);
        println!(
            "a young sun at 0.7 of today's light: {:.1} degrees alone, {young:.1} with a young world's air",
            from_the_sun(0.7, 0.0)
        );
        assert!(
            from_the_sun(0.7, 0.0) < -20.0
                && (-6.0..-3.0).contains(&young)
                && from_the_sun(1.0, 0.8) == 0.0
        );
    }

    /// The table of the engine's planet: made once, quick to read, and warm
    /// and cold where they should be.
    #[test]
    fn a_planets_table_is_made_once_and_read() {
        let planet = crate::terrain::Planet::new(1, R, 0.0, crate::gravity::EARTH);
        let began = std::time::Instant::now();
        let table = Table::of(&planet);
        let made = began.elapsed().as_secs_f64();
        let began = std::time::Instant::now();
        let again = Table::of(&planet);
        assert!(std::sync::Arc::ptr_eq(&table, &again) && began.elapsed().as_secs_f64() < 0.01);
        println!(
            "the table of a planet: {made:.2} s to make; equator {:.1}, 45 north {:.1}, pole {:.1}",
            table.at(place(0.0, 10.0)),
            table.at(place(45.0, 10.0)),
            table.at(place(89.0, 10.0))
        );
        assert!(table.at(place(0.0, 10.0)) > 22.0 && table.at(place(89.0, 10.0)) < 0.0);
        // Between two rows it is between them: no steps.
        let (a, b) = (
            f64::from(table.at(place(30.0, 50.0))),
            f64::from(table.at(place(30.2, 50.0))),
        );
        assert!((a - b).abs() < 1.0);
    }
}
