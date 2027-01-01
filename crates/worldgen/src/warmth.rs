//! How warm is it, here and now? The one place that answers it.
//!
//! Nothing has to know what warms it. Whoever wants a temperature asks here
//! for a place and a moment, and gets what the sun, the shade, the wind, the
//! ground, the rock's depth, a cave's air, the sea and lava make of it.
//! Nothing is stepped: every answer is worked out at once, so any moment of
//! any year can be asked for. See `docs/research/temperature.md`.
//!
//! **How.** The sunshine of the last day is taken as it fell on that very
//! spot, and split into waves: one a day long, one half a day, and so on.
//! The ground answers each wave by itself (the exact solution for a deep
//! slab that is heated from above and cooled by the air): the wave is held
//! back by `cools + inertia * sqrt(its speed)`, comes late, and dies away
//! with depth. The year goes into the rock in the same way, only deeper.

use crate::heavens::Heavens;
use crate::terrain::Planet;
use glam::DVec3;
use std::f64::consts::{FRAC_PI_4, TAU};

/// Moments of the last day at which the sun is looked at.
const LOOKS: usize = 32;
/// Waves that the day is split into.
const WAVES: usize = 7;
/// Sunshine above the air, watts on a square metre.
const SUN: f64 = 1361.0;
/// Degrees by which the ground grows warmer with every metre of depth, in
/// usual country on Earth.
const INNER: f64 = 0.025;
/// Degrees at which rock begins to melt and turn over: from there down to the
/// core it is stirred, and grows warmer only as it is pressed.
const STIRRED: f64 = 1300.0;
const PRESSED: f64 = 0.0004;
/// Bearings and heights over the horizon at which shade is looked for.
const ROUND: usize = 16;
const TALL: usize = 9;

/// What the ground is of, as heat meets it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stuff {
    /// How slowly it warms: sqrt(conductivity * density * heat held).
    pub inertia: f64,
    /// How fast warmth goes through it, square metres a second.
    pub spreads: f64,
    /// The share of the sunshine that it takes in.
    pub takes: f64,
    /// Watts that go into drying, for a square metre and a degree.
    pub dries: f64,
}

impl Stuff {
    pub const SAND: Self = Self::of(550.0, 2.4e-7, 0.65, 0.0);
    pub const ROCK: Self = Self::of(2200.0, 1.1e-6, 0.75, 0.0);
    pub const SOIL: Self = Self::of(1000.0, 5.0e-7, 0.78, 3.0);
    pub const WET: Self = Self::of(1700.0, 6.0e-7, 0.85, 14.0);
    pub const SNOW: Self = Self::of(330.0, 3.0e-7, 0.18, 0.0);
    /// (It is stirred, and so takes its warmth far down.)
    pub const WATER: Self = Self::of(60_000.0, 1.0e-3, 0.92, 14.0);

    const fn of(inertia: f64, spreads: f64, takes: f64, dries: f64) -> Self {
        Self {
            inertia,
            spreads,
            takes,
            dries,
        }
    }

    /// Of the ground at a place, by what is known of it: how much blown sand
    /// lies there, its share of the year with rain, its slope as a rise on a
    /// way, how warm its year is, and how far it stands over water.
    pub fn of_ground(blown: f64, rain: f64, slope: f64, year: f64, over_water: f64) -> Self {
        let own = Self::ROCK
            .mix(Self::SOIL, rain / 0.25)
            .mix(Self::WET, (rain - 0.3) / 0.6)
            .mix(Self::WET, 1.0 - over_water / 1.5)
            // What is steep keeps no soil.
            .mix(Self::ROCK, (slope - 0.55) / 0.5)
            .mix(Self::SAND, blown * 2.0);
        if over_water < 0.0 {
            Self::WATER
        } else {
            own.mix(Self::SNOW, (-7.0 - year) / 3.0)
        }
    }

    pub fn mix(self, to: Self, share: f64) -> Self {
        let by = |a: f64, b: f64| a + (b - a) * share.clamp(0.0, 1.0);
        Self {
            inertia: by(self.inertia, to.inertia),
            spreads: by(self.spreads, to.spreads),
            takes: by(self.takes, to.takes),
            dries: by(self.dries, to.dries),
        }
    }
}

/// From where the sun reaches a place: what stands round it, seen from there.
#[derive(Clone, Debug, PartialEq)]
pub struct Open {
    east: DVec3,
    north: DVec3,
    up: DVec3,
    /// A bit for each height over the horizon, for each bearing.
    round: [u16; ROUND],
}

impl Open {
    /// Open country as far as one sees.
    pub fn all(up: DVec3) -> Self {
        Self::seen(up, |_| true)
    }

    /// `free` tells whether one can see out along a direction.
    pub fn seen(up: DVec3, mut free: impl FnMut(DVec3) -> bool) -> Self {
        let east = DVec3::Y.cross(up).normalize_or(up.any_orthonormal_vector());
        let north = up.cross(east);
        let round = std::array::from_fn(|k| {
            let (s, c) = (TAU * k as f64 / ROUND as f64).sin_cos();
            (0..TALL).fold(0u16, |all, j| {
                let (rise, flat) = Self::height(j).sin_cos();
                let way = (east * s + north * c) * flat + up * rise;
                all | (u16::from(free(way)) << j)
            })
        });
        Self {
            east,
            north,
            up,
            round,
        }
    }

    fn height(j: usize) -> f64 {
        (j as f64 + 0.35) / TALL as f64 * std::f64::consts::FRAC_PI_2
    }

    /// The share of the sun's light that comes in from a direction.
    pub fn lit(&self, from: DVec3) -> f64 {
        let rise = from.dot(self.up).clamp(-1.0, 1.0).asin();
        let tall = rise / std::f64::consts::FRAC_PI_2 * TALL as f64 - 0.35;
        let bearing = from.dot(self.east).atan2(from.dot(self.north)) / TAU * ROUND as f64;
        let bit = |k: f64, j: f64| {
            let k = k.rem_euclid(ROUND as f64) as usize % ROUND;
            let j = (j.max(0.0) as usize).min(TALL - 1);
            f64::from(self.round[k] >> j & 1)
        };
        let (k, j) = (bearing.floor(), tall.floor());
        let (u, v) = (bearing - k, tall - j);
        let row = |j: f64| bit(k, j) * (1.0 - u) + bit(k + 1.0, j) * u;
        row(j) * (1.0 - v) + row(j + 1.0) * v
    }

    /// The share of the whole sky that is to be seen.
    pub fn sky(&self) -> f64 {
        let (mut own, mut all) = (0.0, 0.0);
        for j in 0..TALL {
            // (What stands high gives more light to level ground.)
            let weighs = (2.0 * Self::height(j)).sin();
            for k in 0..ROUND {
                own += weighs * f64::from(self.round[k] >> j & 1);
                all += weighs;
            }
        }
        own / all
    }
}

/// Under a roof: a place in a cave.
#[derive(Clone, Copy, Debug)]
pub struct Under {
    /// Metres of rock overhead.
    pub roof: f64,
    /// How little of the outside comes in: 0 at the mouth, 1 deep within.
    pub shut: f64,
    /// Metres that the place lies over the mouth.
    pub over_mouth: f64,
    /// How much of the rock's heat running water carries off, from 0 to 1.
    pub washed: f64,
}

/// What is asked about, besides the place itself.
#[derive(Clone, Debug)]
pub struct Spot {
    /// Which way the ground faces.
    pub faces: DVec3,
    pub stuff: Stuff,
    pub open: Open,
    /// Metres a second, as it blows just there and not in the weather.
    pub wind: f64,
    /// Metres over the ground.
    pub high: f64,
    pub under: Option<Under>,
    /// Watts on a square metre that come over from lava (`glow_of`).
    pub glow: f64,
}

/// How warm it is, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warmth {
    /// The air there.
    pub air: f64,
    /// The face of the ground below it.
    pub ground: f64,
    /// What it feels like to someone there, by wind, damp and sun.
    pub feels: f64,
    /// Sunshine on level ground there, watts on a square metre.
    pub sun: f64,
}

/// The waves of a day: a mean, and for each wave its size now and a quarter
/// of its length ago.
#[derive(Clone, Copy, Debug, Default)]
struct Day {
    mean: f64,
    waves: [(f64, f64); WAVES],
}

impl Day {
    /// Of what was so at `LOOKS` moments of the last day; the first is now.
    fn of(at: &[f64; LOOKS]) -> Self {
        let n = LOOKS as f64;
        Self {
            mean: at.iter().sum::<f64>() / n,
            waves: std::array::from_fn(|k| {
                at.iter().enumerate().fold((0.0, 0.0), |(c, s), (j, v)| {
                    let (sin, cos) = (TAU * (k + 1) as f64 * j as f64 / n).sin_cos();
                    (c + v * cos * 2.0 / n, s + v * sin * 2.0 / n)
                })
            }),
        }
    }

    /// Each wave made smaller, and later by so much of a turn.
    fn held(mut self, by: impl Fn(usize) -> (f64, f64)) -> Self {
        for (k, own) in self.waves.iter_mut().enumerate() {
            let (share, late) = by(k + 1);
            let (s, c) = late.sin_cos();
            *own = (
                share * (own.0 * c + own.1 * s),
                share * (own.1 * c - own.0 * s),
            );
        }
        self
    }

    fn plus(mut self, other: Self, times: f64) -> Self {
        self.mean += other.mean * times;
        for (own, more) in self.waves.iter_mut().zip(other.waves) {
            own.0 += more.0 * times;
            own.1 += more.1 * times;
        }
        self
    }

    fn swing_now(&self) -> f64 {
        self.waves.iter().map(|w| w.0).sum()
    }
}

/// Watts that a square metre gives to the air and the sky, for each degree
/// that it is warmer: more in the wind.
fn cools(stuff: Stuff, wind: f64) -> f64 {
    10.5 + 3.8 * wind.max(0.0) + stuff.dries
}

/// How the ground takes up a wave of warmth: smaller and later, and the more
/// so the deeper.
fn answers(stuff: Stuff, cools: f64, speed: f64, deep: f64) -> (f64, f64) {
    let slow = stuff.inertia * speed.sqrt();
    let (s, c) = FRAC_PI_4.sin_cos();
    let (re, im) = (cools + slow * c, slow * s);
    let in_waves = deep / (2.0 * stuff.spreads / speed).sqrt();
    ((-in_waves).exp() / re.hypot(im), im.atan2(re) + in_waves)
}

/// Sunshine straight from the sun, on whatever faces it, through the air.
fn beam(rise: f64, cloud: f64) -> f64 {
    if rise <= 0.0 {
        return 0.0;
    }
    let through = 1.0 / (rise + 0.05);
    SUN * 0.75f64.powf(through.powf(0.68)) * (1.0 - 0.85 * cloud)
}

/// Light from the whole sky, on level ground.
fn skylight(rise: f64, cloud: f64) -> f64 {
    let r = rise.max(0.0);
    SUN * r * (0.10 + 0.22 * cloud * (1.0 - 0.4 * cloud))
}

/// Everything that a place's warmth is made of, for one moment. What is the
/// same for all that lies about is worked out once.
pub struct Moment<'a> {
    heavens: &'a Heavens,
    clock: f64,
    up: DVec3,
    /// Where the sun stood in the last day, now first.
    suns: [DVec3; LOOKS],
    /// The air's yearly mean at this height, and the season's part.
    /// Degrees warmer for each metre down (`Planet::warms_down`).
    warms: f64,
    pull: crate::gravity::Pull,
    mean: f64,
    season: f64,
    /// The share of the year with rain.
    pub rain: f64,
    /// The air's own day, near the ground.
    air: Day,
    level: f64,
    cloud: f64,
    /// How warm the sea is here, if this is sea.
    sea: Option<f64>,
}

impl<'a> Moment<'a> {
    /// `height`: metres over the sea.
    pub fn new(
        planet: &Planet,
        heavens: &'a Heavens,
        clock: f64,
        up: DVec3,
        height: f64,
        cloud: f64,
    ) -> Self {
        // (Over the weather it grows no colder: nothing rises there.)
        let height = height.min(planet.pull().weather_top());
        let climate = planet.climate(up, height as f32);
        let day = heavens.day();
        let suns = std::array::from_fn(|j| heavens.sun_at(clock - day * j as f64 / LOOKS as f64));
        let rain = f64::from(climate.rain);
        let mut own = Self {
            warms: planet.warms_down(up),
            pull: planet.pull(),
            heavens,
            clock,
            up,
            suns,
            mean: f64::from(climate.warmth),
            season: heavens.season_warmth(up, clock),
            rain,
            air: Day::default(),
            level: 0.0,
            cloud,
            sea: None,
        };
        let sea = planet.has_plates() && planet.height(up, 400.0).value < 0.0;
        if sea {
            own.sea = Some(f64::from(crate::sea::heat::Table::of(planet).at(up)));
        }
        // The air over a country goes with the ground of that country: later
        // than it, and less than half as far.
        let stuff = if sea {
            Stuff::WATER
        } else {
            Stuff::SAND
                .mix(Stuff::SOIL, rain / 0.3)
                .mix(Stuff::WET, (rain - 0.3) / 0.6)
        };
        let shines = own.shines(up, &Open::all(up));
        own.level = shines.mean;
        let speed = own.speed();
        own.air = shines.held(|k| {
            let (share, late) = answers(stuff, cools(stuff, 3.0), speed * k as f64, 0.0);
            // (A quick wave does not get far up.)
            (
                0.55 * stuff.takes * share / k as f64,
                late + 0.30 * k as f64,
            )
        });
        own
    }

    /// Degrees that the open air is warmer now than over a whole year: the
    /// season's part and the day's.
    pub fn swing(&self) -> f64 {
        self.season + self.air.swing_now()
    }

    /// The mean of a year here.
    pub fn year_here(&self) -> f64 {
        self.mean
    }

    fn speed(&self) -> f64 {
        TAU / self.heavens.day()
    }

    /// The sunshine of the last day on something that faces so.
    fn shines(&self, faces: DVec3, open: &Open) -> Day {
        let sky = open.sky() * (0.5 + 0.5 * faces.dot(self.up));
        Day::of(&std::array::from_fn(|j| {
            let sun = self.suns[j];
            let rise = sun.dot(self.up);
            let falls = sun.dot(faces).max(0.0);
            let lit = if rise > 0.0 && falls > 0.0 {
                open.lit(sun)
            } else {
                0.0
            };
            beam(rise, self.cloud) * falls * lit + skylight(rise, self.cloud) * sky
        }))
    }

    /// The warmth of the rock or ground so many metres down, where it is
    /// covered: the year comes down late, and the day hardly at all.
    pub fn within(&self, stuff: Stuff, deep: f64) -> f64 {
        let deep = deep.max(0.0);
        let year = self.heavens.year();
        let in_waves = deep / (stuff.spreads * year / std::f64::consts::PI).sqrt();
        let then = self.clock - in_waves / TAU * year;
        self.mean
            + self.heavens.season_warmth(self.up, then) * (-in_waves).exp()
            + self.warms * deep
    }

    /// The warmth of open ground so many metres down.
    pub fn ground(&self, spot: &Spot, deep: f64) -> f64 {
        if let Some(sea) = self.sea {
            return sea;
        }
        let loses = cools(spot.stuff, spot.wind);
        let speed = self.speed();
        let shines = self.shines(spot.faces, &spot.open);
        // What the sun gives, and what the air gives.
        let day = Day {
            mean: 0.0,
            ..shines
        };
        let day = Day {
            waves: day
                .waves
                .map(|(a, b)| (a * spot.stuff.takes, b * spot.stuff.takes)),
            ..day
        }
        .plus(self.air, loses - spot.stuff.dries);
        let day = day.held(|k| answers(spot.stuff, loses, speed * k as f64, deep));
        // Where less falls than on open level ground it is colder all year.
        // (Less so than by the sun alone: warmth comes in from all round.)
        let more = 0.7 * spot.stuff.takes * (shines.mean - self.level) / loses;
        let year = self.within(spot.stuff, deep);
        // What stands by lava is warmed by it, though the deep is not yet.
        let glow = spot.glow / loses * (-deep / 0.15).exp();
        year + more + glow + day.swing_now()
    }

    /// The air over open ground, and all the rest.
    pub fn at(&self, spot: &Spot) -> Warmth {
        let ground = self.ground(spot, 0.0);
        // Higher up the day is felt less.
        let day = self.air.swing_now() * (-spot.high.max(0.0) / 700.0).exp();
        let free = self.mean + self.season + day;
        let free = self.sea.map_or(free, |sea| free + 0.5 * (sea - free));
        // Just over the ground the air is the ground's, unless wind takes it.
        let near = 0.45 * (-spot.high.max(0.0) / 1.2).exp() / (1.0 + spot.wind / 2.0);
        let mut air = free + near * (ground - free);
        // Hot rock warms the air that passes over it, too.
        air += spot.glow / (40.0 + 25.0 * spot.wind);
        let mut own = ground;
        let rise = self.suns[0].dot(self.up);
        let lit = if rise > 0.0 {
            spot.open.lit(self.suns[0])
        } else {
            0.0
        };
        let straight = beam(rise, self.cloud) * lit;
        let mut sun = straight * rise.max(0.0) + skylight(rise, self.cloud) * spot.open.sky();
        if let Some(under) = spot.under {
            // Cold water from above keeps rock cold that it has run over for
            // ages; itself it grows warmer only by its fall, for all that
            // weight coming down turns to warmth.
            let by_water = self.mean + self.pull.get() * under.roof.max(0.0) / 4186.0;
            let rock = self.within(Stuff::ROCK, under.roof);
            let rock = rock + (by_water - rock) * under.washed.clamp(0.0, 1.0);
            // Cold air is heavy. It runs down into what lies below the mouth
            // and stays; warm air rises into what lies above it. The other
            // way round little moves.
            let outside = free - rock;
            let goes = if outside * under.over_mouth > 0.0 || under.over_mouth.abs() < 2.0 {
                1.0
            } else {
                0.30
            };
            // So a hole that goes down keeps something of every winter.
            let winter = self.swing_of_year() * (-under.over_mouth / 25.0).clamp(0.0, 1.0);
            let kept = rock - 0.45 * winter * (1.0 - under.shut * under.shut);
            let comes = (1.0 - under.shut) * goes;
            air = kept + (free - kept) * comes;
            // (Rock is slow: it has a third of what the air has.)
            own = kept + (free - kept) * comes * 0.33;
            sun *= (1.0 - under.shut).powi(2);
        }
        let straight = if spot.under.is_some() { 0.0 } else { straight };
        Warmth {
            air,
            ground: own,
            feels: feels(
                air,
                spot.wind,
                (0.2 + 0.75 * self.rain).min(1.0),
                straight + 3.0 * spot.glow,
            ),
            sun,
        }
    }

    /// Degrees from the year's mean to its warmest or coldest.
    pub fn swing_of_year(&self) -> f64 {
        let year = self.heavens.year();
        (0..12)
            .map(|k| {
                self.heavens
                    .season_warmth(self.up, year * f64::from(k) / 12.0)
            })
            .fold(0.0, f64::max)
    }
}

/// How sunny a slope lies, from -1, turned from the sun of noon, to 1: `faces`
/// is which way the ground looks. In the middle of the world it hardly
/// matters, far from it much.
pub fn sunny_side(up: DVec3, faces: DVec3) -> f64 {
    let to_middle = (up * up.y - DVec3::Y) * up.y.signum();
    if to_middle.length_squared() < 1.0e-6 {
        return 0.0;
    }
    let leans = (faces - up).dot(to_middle.normalize());
    (leans * 2.4 * up.y.abs()).clamp(-1.0, 1.0)
}

/// What a sunny slope does to warmth, in degrees, and to how wet the ground
/// stays, as a part of the rain: so that dry hills are green on the side
/// turned from the sun, and cold ones on the side turned to it.
pub fn by_the_sun(sunny: f64) -> (f64, f64) {
    (3.5 * sunny, -0.07 * sunny)
}

/// What the air feels like: colder in wind, warmer in damp and in the sun
/// (Steadman, 1994).
pub fn feels(air: f64, wind: f64, damp: f64, sun: f64) -> f64 {
    let vapour = damp * 6.105 * (17.27 * air / (237.7 + air.max(-90.0))).exp();
    air + 0.348 * vapour - 0.70 * wind + 0.70 * (0.16 * sun) / (wind + 10.0) - 4.25
}

impl Planet {
    /// Degrees that the rock under a place grows warmer for each metre down.
    /// The heat comes from the world's middle and from the rock itself. Old
    /// thick middles of continents let little of it through; where plates
    /// meet the crust is hot; and most over the chamber of a volcano, which
    /// lies some kilometres down with melt of a thousand degrees in it.
    ///
    /// Left out: water that carries heat up or down, as in hot springs, and
    /// that a small world has cooled further than a large one.
    pub fn warms_down(&self, up: DVec3) -> f64 {
        let Some(place) = self.place(up) else {
            // (A dead moon.)
            return 0.4 * INNER;
        };
        let country = INNER
            * (1.0 - 0.45 * place.core.value.clamp(0.0, 1.0)
                + 0.45 * place.belt.value.clamp(0.0, 1.0));
        let melt = self.volcanoes().map_or(0.0, |v| {
            let from = |m: &crate::volcano::Mount| {
                let deep = m.deep.max(1500.0);
                let away = m.at.distance(up) * self.radius;
                if away > 6.0 * deep {
                    return 0.0;
                }
                1000.0 / deep * (-(away / (1.6 * deep)).powi(2)).exp()
            };
            v.mounts.iter().map(from).fold(0.0, f64::max)
        });
        country.max(melt)
    }

    /// The warmth of the rock so many metres under a place, from the mean of
    /// the year at the face of the ground.
    pub fn warmth_below(&self, up: DVec3, mean: f64, deep: f64) -> f64 {
        let deep = deep.max(0.0);
        let by = self.warms_down(up);
        let knee = (STIRRED - mean) / by;
        mean + by * deep.min(knee) + PRESSED * self.pull().against_earth() * (deep - knee).max(0.0)
    }
}

/// What lava round a place sends to it, in watts on a square metre: by the
/// fourth power of its heat, and by how much of the view it fills.
pub fn glow_of(planet: &Planet, at: DVec3) -> f64 {
    const BEARINGS: usize = 10;
    let up = at.normalize();
    let east = up.any_orthonormal_vector();
    let north = up.cross(east);
    let ground = planet.height(up, 4.0).value.max(0.0);
    let high = (at.length() - planet.radius - ground).max(1.0);
    let mut all = 0.0;
    // Rings, each a good half wider than the last.
    let mut inner = 0.0;
    for outer in [1.5, 4.0, 9.0, 18.0, 35.0, 70.0, 140.0] {
        // The share of the view downwards that a ring fills.
        let fills = |r: f64| r * r / (r * r + high * high);
        let share = (fills(outer) - fills(inner)) / BEARINGS as f64;
        let far = 0.5 * (inner + outer);
        for k in 0..BEARINGS {
            let (s, c) = (TAU * (k as f64 + far) / BEARINGS as f64).sin_cos();
            let to = (up + (east * c + north * s) * (far / planet.radius)).normalize();
            let heat = f64::from(planet.heat(to));
            if heat > 0.0 {
                let hot = of_lava(heat, 20.0) + 273.0;
                all += share * 0.95 * 5.67e-8 * (hot.powi(4) - 293.0f64.powi(4));
            }
        }
        inner = outer;
    }
    all
}

/// Lava's own warmth, from what `flows::heat` tells: 0 cold, 1 molten.
pub fn of_lava(heat: f64, ground: f64) -> f64 {
    ground + (1150.0 - ground) * heat.clamp(0.0, 1.0)
}

/// What a fire that burns near makes of the warmth of a place.
///
/// `flames`: metres that its flames stand tall where they are nearest;
/// `away`: metres to them, 0 among them; `fierce`: from 0 to 1, how hot the
/// fire is.
///
/// By measure. A wall of flame gives off 30 kW to the square metre (grass)
/// to 100 (the crowns of a wood), and a place before it gets of that what
/// of its sky the flames take up: about `flames / (flames + 2 away)`. So
/// beside a fire in the crowns one has measured 57 kW/m² at 7.6 m. The sun
/// at noon gives 1; bare skin bears 2 for a minute; wood takes fire at 12
/// or so. The air itself is hot only where the fire's own gases go: some
/// 700 degrees among the flames, under 100 a flame's height off.
pub fn of_fire(own: Warmth, flames: f64, away: f64, fierce: f64) -> Warmth {
    if flames <= 0.0 {
        return own;
    }
    // (And the air between takes its share: a front is not endless, and
    // smoke and damp stand before it.)
    let sees = flames / (flames + 2.0 * away.max(0.0)) * (-away.max(0.0) / 400.0).exp();
    let shines = (30.0 + 70.0 * fierce.clamp(0.0, 1.0)) * sees;
    Warmth {
        air: own.air + (700.0 - own.air).max(0.0) * sees * sees,
        // (What the sun's one kilowatt does to bare ground, many times over;
        // and no hotter than what glows.)
        ground: (own.ground + 25.0 * shines).min(own.ground.max(650.0)),
        feels: own.feels + 15.0 * shines + (700.0 - own.air).max(0.0) * sees * sees,
        sun: own.sun + 1000.0 * shines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Beside a fire it is as hot as has been measured, and far from it the
    /// fire is not felt.
    #[test]
    fn a_fire_warms_what_is_near_it() {
        let cool = Warmth {
            air: 20.0,
            ground: 25.0,
            feels: 20.0,
            sun: 600.0,
        };
        // A fire in the crowns, 20 m of flame, 7.6 m off: 57 kW/m².
        let crown = of_fire(cool, 20.0, 7.6, 1.0);
        let kilowatts = (crown.sun - cool.sun) / 1000.0;
        println!(
            "7.6 m before a crown fire: {kilowatts:.0} kW/m², air {:.0}, ground {:.0}, feels {:.0}",
            crown.air, crown.ground, crown.feels
        );
        assert!((50.0..64.0).contains(&kilowatts));
        // Among the flames: the fire's own heat.
        assert!(of_fire(cool, 2.0, 0.0, 0.5).air > 600.0);
        // A grass fire at thirty steps: warm on the face, no more.
        let grass = of_fire(cool, 2.0, 25.0, 0.3);
        assert!(
            grass.air < 25.0
                && (grass.feels - cool.feels) > 10.0
                && (grass.feels - cool.feels) < 60.0
        );
        // A kilometre off: nothing.
        let far = of_fire(cool, 20.0, 1000.0, 1.0);
        assert!((far.air - cool.air) < 0.1 && (far.feels - cool.feels) < 10.0);
        // And no fire, no change.
        assert!(of_fire(cool, 0.0, 0.0, 1.0).air == cool.air);
    }

    /// Old country is cool to great depth, and over a volcano's chamber it is
    /// hot at once.
    #[test]
    fn it_grows_hot_sooner_in_some_places_than_in_others() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let mut all: Vec<f64> = (0..20_000u32)
            .map(|k| {
                let y = 1.0 - 2.0 * (f64::from(k) + 0.5) / 20_000.0;
                let (t, r) = (f64::from(k) * 2.399_963, (1.0 - y * y).sqrt());
                DVec3::new(r * t.cos(), y, r * t.sin())
            })
            .filter(|d| planet.place(*d).unwrap().crust.value > 0.0)
            .map(|d| planet.warms_down(d) * 1000.0)
            .collect();
        all.sort_by(f64::total_cmp);
        let at = |share: f64| all[((all.len() - 1) as f64 * share) as usize];
        println!(
            "degrees a km under land: least {:.0}, a tenth under {:.0}, half {:.0}, nine tenths {:.0}, most {:.0}",
            at(0.0),
            at(0.1),
            at(0.5),
            at(0.9),
            at(1.0)
        );
        let peak = planet.volcanoes().unwrap().mounts[0].at;
        let on = planet.warms_down(peak) * 1000.0;
        println!("on a volcano {on:.0}");
        assert!(at(0.0) < 17.0 && (18.0..32.0).contains(&at(0.5)) && on > 150.0);
        // Down to where rock is stirred, and from there slowly.
        let deep = |km: f64| planet.warmth_below(peak, 10.0, km * 1000.0);
        assert!(deep(1.0) > 150.0 && deep(2900.0) < 3500.0 && deep(2900.0) > deep(100.0));
    }

    fn world() -> (Planet, Heavens) {
        let planet = Planet::new(20_260_922, 6_371_000.0, 0.65, crate::gravity::EARTH);
        let heavens = Heavens::new(
            crate::heavens::tests::like_ours(),
            DVec3::new(0.4, 0.2, 0.9),
        );
        (planet, heavens)
    }

    fn spot(up: DVec3, stuff: Stuff) -> Spot {
        Spot {
            faces: up,
            stuff,
            open: Open::all(up),
            wind: 2.0,
            high: 1.7,
            under: None,
            glow: 0.0,
        }
    }

    /// Land halfway to the pole.
    fn mild(planet: &Planet) -> DVec3 {
        (0..720)
            .map(|k| {
                let (s, c) = (f64::from(k) * 0.0087).sin_cos();
                DVec3::new(0.66 * c, 0.75, 0.66 * s).normalize()
            })
            .find(|up| (50.0..900.0).contains(&planet.height(*up, 400.0).value))
            .expect("some land there")
    }

    /// The coldest and the warmest of a day, and the share of a day that the
    /// warmest comes after the sun stood highest.
    fn day(heavens: &Heavens, up: DVec3, of: impl Fn(f64) -> f64) -> (f64, f64, f64) {
        let mut all = (f64::MAX, f64::MIN, 0.0);
        let mut noon = (f64::MIN, 0.0);
        for k in 0..96 {
            let part = f64::from(k) / 96.0;
            let t = part * heavens.day();
            let own = of(t);
            all.0 = own.min(all.0);
            if own > all.1 {
                (all.1, all.2) = (own, part);
            }
            let high = heavens.sun_at(t).dot(up);
            if high > noon.0 {
                noon = (high, part);
            }
        }
        (all.0, all.1, (all.2 - noon.1).rem_euclid(1.0))
    }

    fn dry(planet: &Planet) -> DVec3 {
        let sands = planet.sands().expect("a world with wind");
        sands.places("across")[40].0
    }

    #[test]
    fn a_desert_burns_by_day_and_freezes_or_nearly_by_night() {
        let (planet, heavens) = world();
        let up = dry(&planet);
        let height = planet.height(up, 400.0).value;
        let at = |t: f64, stuff: Stuff, wind: f64| {
            let now = Moment::new(&planet, &heavens, t, up, height, 0.0);
            now.at(&Spot {
                wind,
                ..spot(up, stuff)
            })
        };
        let sand = day(&heavens, up, |t| at(t, Stuff::SAND, 2.0).ground);
        let rock = day(&heavens, up, |t| at(t, Stuff::ROCK, 2.0).ground);
        let wet = day(&heavens, up, |t| at(t, Stuff::WET, 2.0).ground);
        let windy = day(&heavens, up, |t| at(t, Stuff::SAND, 12.0).ground);
        let air = day(&heavens, up, |t| at(t, Stuff::SAND, 2.0).air);
        println!("sand {sand:?}\nrock {rock:?}\nwet {wet:?}\nwindy {windy:?}\nair {air:?}");
        let swing = |d: (f64, f64, f64)| d.1 - d.0;
        assert!((35.0..65.0).contains(&swing(sand)));
        assert!(swing(rock) < 0.8 * swing(sand));
        assert!(swing(wet) < swing(rock));
        assert!(swing(windy) < 0.75 * swing(sand));
        assert!((10.0..26.0).contains(&swing(air)));
        // Sand is hottest soon after noon, rock later, the air last.
        assert!(sand.2 < rock.2 && rock.2 < air.2 + 0.03 && air.2 < 0.25);
    }

    #[test]
    fn shade_and_the_way_a_slope_faces_matter() {
        let (planet, heavens) = world();
        let up = mild(&planet);
        let height = planet.height(up, 400.0).value;
        let noon = (0..96)
            .map(|k| f64::from(k) / 96.0 * heavens.day())
            .max_by(|a, b| {
                let of = |t: f64| heavens.sun_at(t).dot(up);
                of(*a).total_cmp(&of(*b))
            })
            .expect("a day");
        let now = Moment::new(&planet, &heavens, noon, up, height, 0.0);
        let open = now.at(&spot(up, Stuff::ROCK));
        let sun = heavens.sun_at(noon);
        let shut = now.at(&Spot {
            open: Open::seen(up, |way| way.dot(sun) < 0.5),
            ..spot(up, Stuff::ROCK)
        });
        let away = (sun - up * sun.dot(up)).normalize_or_zero();
        let slope = |by: f64| {
            now.at(&Spot {
                faces: (up + away * by).normalize(),
                ..spot(up, Stuff::ROCK)
            })
        };
        println!(
            "open {open:?}\nshade {shut:?}\nto {:?}\nfrom {:?}",
            slope(0.7),
            slope(-0.7)
        );
        assert!(shut.ground < open.ground - 8.0);
        assert!(shut.feels < open.feels - 3.0);
        assert!(slope(-0.7).ground < slope(0.7).ground - 5.0);
        let cloudy = Moment::new(&planet, &heavens, noon, up, height, 1.0);
        assert!(cloudy.at(&spot(up, Stuff::ROCK)).ground < open.ground - 5.0);
    }

    #[test]
    fn rock_keeps_the_day_out_and_then_the_year() {
        let (planet, heavens) = world();
        let up = mild(&planet);
        let own = spot(up, Stuff::ROCK);
        let swing = |deep: f64, long: f64| {
            let all: Vec<f64> = (0..48)
                .map(|k| {
                    let t = f64::from(k) / 48.0 * long;
                    Moment::new(&planet, &heavens, t, up, 200.0, 0.0).ground(&own, deep)
                })
                .collect();
            all.iter().copied().fold(f64::MIN, f64::max)
                - all.iter().copied().fold(f64::MAX, f64::min)
        };
        let day = [0.0, 0.2, 1.0].map(|d| swing(d, heavens.day()));
        // (At the same hour every day of the year.)
        let days = (heavens.year() / heavens.day()).round() * heavens.day();
        let year = [0.0, 3.0, 20.0].map(|d| swing(d, days));
        println!("day {day:?} year {year:?}");
        assert!(day[0] > 8.0 && day[1] < 0.5 * day[0] && day[2] < 0.3);
        assert!(year[1] < 0.6 * year[0] && year[2] < 0.5);
    }

    #[test]
    fn a_cave_is_cool_in_summer_and_warm_in_winter() {
        let (planet, heavens) = world();
        let up = mild(&planet);
        let year = heavens.year();
        let warm = |t: f64| heavens.season_warmth(up, t);
        let all = || (0..360).map(|k| f64::from(k) / 360.0 * year);
        let summer = all()
            .max_by(|a, b| warm(*a).total_cmp(&warm(*b)))
            .expect("one");
        let winter = all()
            .min_by(|a, b| warm(*a).total_cmp(&warm(*b)))
            .expect("one");
        let at = |t: f64, shut: f64, over_mouth: f64| {
            Moment::new(&planet, &heavens, t, up, 200.0, 0.0).at(&Spot {
                under: Some(Under {
                    roof: 25.0,
                    shut,
                    over_mouth,
                    washed: 0.0,
                }),
                wind: 0.0,
                ..spot(up, Stuff::ROCK)
            })
        };
        let out =
            |t: f64| Moment::new(&planet, &heavens, t, up, 200.0, 0.0).at(&spot(up, Stuff::ROCK));
        let deep = (at(summer, 1.0, 0.0).air, at(winter, 1.0, 0.0).air);
        println!(
            "deep {deep:?}, out {:?} {:?}",
            out(summer).air,
            out(winter).air
        );
        assert!((deep.0 - deep.1).abs() < 0.6);
        assert!(deep.0 < out(summer).air - 3.0 && deep.1 > out(winter).air + 3.0);
        // What goes down holds the winter's cold; what goes up the summer's warmth.
        let down = at(summer, 0.5, -30.0).air;
        let up = at(summer, 0.5, 30.0).air;
        println!("down {down}, up {up}");
        assert!(down < up - 4.0);
    }
}
