//! Sun, moons and tides.
//!
//! Everything here follows from a few settings and the time. The planet once
//! had one great moon. It came apart (see `docs/astronomy.md`); what is left
//! today are several lesser moons, each a row in a table ([`MoonRow`]). From
//! its share of the old moon and its orbit follows all else: its size, its
//! month, the tide it raises, and how warm the planet's pull keeps it inside.
//!
//! Moons cannot be put just anywhere: they pull at each other. Those in
//! [`FAMILY`] were tried in a simulation of 300,000 years, in which they kept
//! their places. Heavier or differently placed families soon lost one.
//!
//! Directions use the planet's own frame: the y axis is its axis of spin.

pub mod air;
pub mod stars;
pub mod stranger;
pub mod sun;

use crate::seed::mix;
use glam::{DMat3, DVec3};
use std::f64::consts::{PI, TAU};

const G: f64 = crate::gravity::G;
/// How much a moon gives way to the planet's pull, over how smoothly it does
/// so. This is Io's: warm inside. A cold moon gives way some ten times less.
const KNEADING: f64 = 0.015;
/// Heat left from its own rock, in watts per square metre, for a body of the
/// old moon's size. A smaller one has less, by its radius.
const OWN_HEAT: f64 = 0.018;

/// One moon. Distances are times that of the greatest moon.
#[derive(Clone, Copy, Debug)]
pub struct MoonRow {
    pub name: &'static str,
    /// Share of the old moon's mass.
    pub share: f64,
    /// Average distance.
    pub distance: f64,
    /// 0 for a circle; nearly 1 for a long, thin oval.
    pub oval: f64,
    /// Tilt of its orbit to the planet's equator, and where it rises through
    /// it, in degrees.
    pub tilt: f64,
    pub node: f64,
    /// Place on its orbit when the clock reads zero, in degrees ahead of the
    /// greatest moon.
    pub ahead: f64,
    /// Air at its ground, in bar.
    pub air: f64,
    /// Share of its ground under water, and under ice.
    pub water: f64,
    pub ice: f64,
}

/// The moons of today, greatest first. Air, water and ice are worked out in
/// `docs/astronomy.md`; the first moon's air rests on one stated exception.
pub const FAMILY: [MoonRow; 4] = [
    // Green: seas, algae, forests, under a deep and hazy sky.
    MoonRow {
        name: "the green moon",
        share: 0.50,
        distance: 1.0,
        oval: 0.003,
        tilt: 2.0,
        node: 0.0,
        ahead: 0.0,
        air: 0.25,
        water: 0.52,
        ice: 0.06,
    },
    // Fiery: so near that the planet kneads it warm.
    MoonRow {
        name: "the fire moon",
        share: 0.10,
        distance: 90.0 / 210.0,
        oval: 0.018,
        tilt: 1.0,
        node: 40.0,
        ahead: 100.0,
        air: 0.0,
        water: 0.0,
        ice: 0.0,
    },
    // Shares the green moon's orbit, a sixth of the way ahead.
    MoonRow {
        name: "the follower",
        share: 0.08,
        distance: 1.0,
        oval: 0.004,
        tilt: 2.0,
        node: 0.0,
        ahead: 60.0,
        air: 0.0,
        water: 0.0,
        ice: 0.10,
    },
    // Thrown far out, where it goes its own slow, slanting way.
    MoonRow {
        name: "the far moon",
        share: 0.06,
        distance: 600.0 / 210.0,
        oval: 0.08,
        tilt: 16.0,
        node: 90.0,
        ahead: 200.0,
        air: 0.0,
        water: 0.0,
        ice: 0.85,
    },
];

#[derive(Clone, Debug)]
pub struct MoonSettings {
    /// Of the old moon before it came apart: metres, and kilograms per cubic metre.
    pub radius: f64,
    pub density: f64,
    /// Average distance of the greatest moon today, in metres. The others keep
    /// their proportion to it.
    pub distance: f64,
    pub family: Vec<MoonRow>,
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub seed: u64,
    /// Seconds for one turn of the planet against the stars.
    pub day: f64,
    /// Seconds for one orbit of the sun.
    pub year: f64,
    /// Tilt of the planet's axis, in radians.
    pub tilt: f64,
    pub planet_radius: f64,
    /// Gravity at the planet's surface, in m/s².
    pub gravity: f64,
    /// Distance of the sun and its radius, in metres, and its mass in kilograms.
    pub sun_distance: f64,
    pub sun_radius: f64,
    pub sun_mass: f64,
    /// 1 is what physics gives.
    pub tide_strength: f64,
    pub moon: MoonSettings,
}

/// A path around the planet.
#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    /// Towards perigee, along the orbit's axis, and the third direction.
    pub axes: [DVec3; 3],
    pub a: f64,
    pub e: f64,
    /// Radians per second, and the angle when the clock reads zero.
    pub mean_motion: f64,
    pub start: f64,
}

impl Orbit {
    /// An orbit by its size, shape and tilt. `turned` is where on it the
    /// nearest point lies, and `node` where it rises through the equator.
    fn new(a: f64, e: f64, tilt: f64, node: f64, turned: f64, start: f64, mu: f64) -> Self {
        // The orbit's axis, and the direction in which it rises.
        let (ns, nc) = node.sin_cos();
        let (ts, tc) = tilt.sin_cos();
        let rises = DVec3::new(nc, 0.0, -ns);
        let level = DVec3::new(-ns, 0.0, -nc);
        let axis = DVec3::Y * tc - level * ts;
        let on = level * tc + DVec3::Y * ts;
        let (s, c) = turned.sin_cos();
        let p = rises * c + on * s;
        Self {
            axes: [p, axis, axis.cross(p)],
            a,
            e,
            mean_motion: (mu / a.powi(3)).sqrt(),
            start,
        }
    }

    pub fn perigee(&self) -> f64 {
        self.a * (1.0 - self.e)
    }

    pub fn apogee(&self) -> f64 {
        self.a * (1.0 + self.e)
    }

    pub fn period(&self) -> f64 {
        TAU / self.mean_motion
    }

    /// Position at a mean anomaly (the angle that grows evenly with time).
    fn at_anomaly(&self, mean_anomaly: f64) -> DVec3 {
        // Kepler's equation: the angle E with E - e sin E = m.
        let mut x = mean_anomaly + self.e * mean_anomaly.sin();
        for _ in 0..8 {
            x -= (x - self.e * x.sin() - mean_anomaly) / (1.0 - self.e * x.cos());
        }
        let (s, c) = x.sin_cos();
        let [p, _, q] = self.axes;
        p * (self.a * (c - self.e)) + q * (self.a * (1.0 - self.e * self.e).sqrt() * s)
    }

    pub fn at(&self, clock: f64) -> DVec3 {
        self.at_anomaly(self.start + self.mean_motion * clock)
    }
}

/// One of the moons of today.
#[derive(Clone, Copy, Debug)]
pub struct Moon {
    pub row: MoonRow,
    /// Kilograms, metres.
    pub mass: f64,
    pub radius: f64,
    pub orbit: Orbit,
    /// Greatest rise of the sea under it at its average distance, in metres.
    pub tide: f64,
    /// Heat that comes up through its ground, in watts per square metre.
    /// Earth: 0.09. Jupiter's moon Io: 2.5.
    pub heat: f64,
}

impl Moon {
    /// How volcanic it is: 0 for a dead moon, about 0.5 for one as warm as
    /// Earth, 1 for one like Io.
    pub fn fire(&self) -> f64 {
        ((self.heat / 0.025).ln() / (2.5f64 / 0.025).ln()).clamp(0.0, 1.0)
    }
}

/// A moon at one moment, in the planet's frame.
#[derive(Clone, Copy, Debug)]
pub struct MoonNow {
    pub center: DVec3,
    /// Its own frame. z points at the planet: like our moon, each always shows
    /// the same face.
    pub turn: DMat3,
    /// Lit share of its face, from 0 (new) to 1 (full).
    pub lit: f64,
}

/// Where the planet stands, seen from one of its moons.
#[derive(Clone, Copy, Debug)]
pub struct HomeNow {
    /// Its centre from the moon's, in the moon's frame.
    pub center: DVec3,
    /// From the moon's frame into the planet's.
    pub turn: DMat3,
    pub lit: f64,
}

/// Degrees that a pole would gain in summer if the planet lay on its side.
/// Gives about 13 at 50 degrees north for a tilt like Earth's: central Europe
/// has 9 to 11, inland Asia far more. A guess between them.
const SEASON_SWING: f64 = 42.0;

#[derive(Clone, Debug)]
pub struct Heavens {
    pub settings: Settings,
    /// Greatest first.
    pub moons: Vec<Moon>,
    /// Shared by every copy.
    pub stars: std::sync::Arc<stars::Stars>,
    planet_mass: f64,
    turn_at_start: f64,
    season_at_start: f64,
}

/// A body that raises a tide.
#[derive(Clone, Copy, Debug)]
pub struct Pull {
    /// Direction from the planet's centre.
    pub towards: DVec3,
    /// Greatest rise of the sea under it, in metres.
    pub height: f64,
}

/// How the sea rises and falls at one place, as the share of the time each
/// level is under water. From `Heavens::tide_course`.
#[derive(Clone, Debug)]
pub struct TideCourse {
    /// The sea's height at 129 even shares of the time, lowest first, in
    /// metres above the middle of the tide at that place.
    heights: Vec<f32>,
}

impl TideCourse {
    /// The share of the time a level is under water, from 0 to 1. `level`
    /// is metres above the middle of the tide there, as in `strand::under`.
    pub fn under(&self, level: f32) -> f32 {
        let h = &self.heights;
        let last = h.len() - 1;
        if level <= h[0] {
            return 1.0;
        }
        if level >= h[last] {
            return 0.0;
        }
        let k = h.partition_point(|&x| x <= level);
        let part = (level - h[k - 1]) / (h[k] - h[k - 1]).max(1e-9);
        1.0 - ((k - 1) as f32 + part) / last as f32
    }

    /// The lowest and the highest the sea gets there, in metres.
    pub fn reach(&self) -> (f32, f32) {
        (self.heights[0], self.heights[self.heights.len() - 1])
    }
}

/// The sky at one moment.
#[derive(Clone, Debug)]
pub struct Sky {
    /// Direction to the sun.
    pub sun: DVec3,
    /// In the order of `Heavens::moons`.
    pub moons: Vec<MoonNow>,
    /// The axis of the greatest moon's orbit, along which the last of the rubble lies.
    pub orbit_axis: DVec3,
    /// How far the planet has turned against the stars, in radians.
    pub turn: f64,
    /// Each moon, and the sun last.
    pub pulls: Vec<Pull>,
    /// True while the greatest moon's lit share is growing.
    pub waxing: bool,
}

impl Sky {
    /// Height of the tide in a direction from the planet's centre, in metres.
    pub fn tide(&self, up: DVec3) -> f64 {
        self.pulls
            .iter()
            .map(|p| {
                let c = up.dot(p.towards);
                p.height * (3.0 * c * c - 1.0) * 0.5
            })
            .sum()
    }

    /// To where the sea comes again and again, in metres above the middle of
    /// the tide, on the equator: nearly the most there can be, for the bodies
    /// that draw it seldom stand in one line.
    pub fn often_floods(&self) -> f64 {
        0.85 * self.highest_tide()
    }

    /// The highest the tide can get with these bodies.
    pub fn highest_tide(&self) -> f64 {
        self.pulls.iter().map(|p| p.height).sum()
    }
}

fn turn_y(v: DVec3, angle: f64) -> DVec3 {
    let (s, c) = angle.sin_cos();
    DVec3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c)
}

fn azimuth(v: DVec3) -> f64 {
    v.x.atan2(v.z)
}

/// A number from 0 to 1 that belongs to an address.
fn chance(seed: u64, index: u64) -> f64 {
    (mix(seed.wrapping_add(index.wrapping_mul(0x9e37_79b9_7f4a_7c15))) >> 11) as f64
        / (1u64 << 53) as f64
}

impl Heavens {
    /// `sun_at_start` is the direction of the sun when the clock reads zero.
    pub fn new(settings: Settings, sun_at_start: DVec3) -> Self {
        let planet_mass = settings.gravity * settings.planet_radius.powi(2) / G;
        let old = &settings.moon;
        let whole = old.density * 4.0 / 3.0 * PI * old.radius.powi(3);
        let make = |row: &MoonRow, start: f64| {
            let mass = row.share * whole;
            let radius = old.radius * row.share.cbrt();
            let a = old.distance * row.distance;
            let orbit = Orbit::new(
                a,
                row.oval,
                row.tilt.to_radians(),
                row.node.to_radians(),
                0.0,
                start,
                G * (planet_mass + mass),
            );
            // Heat from kneading. Every turn, a moon on an oval orbit is
            // stretched a little more, then a little less.
            let kneaded =
                10.5 * KNEADING * orbit.mean_motion.powi(5) * radius.powi(5) * row.oval.powi(2) / G;
            let heat = kneaded / (4.0 * PI * radius * radius) + OWN_HEAT * radius / old.radius;
            Moon {
                row: *row,
                mass,
                radius,
                orbit,
                tide: mass / planet_mass
                    * (settings.planet_radius / a).powi(3)
                    * settings.planet_radius,
                heat,
            }
        };
        let mut moons: Vec<Moon> = settings.moon.family.iter().map(|r| make(r, 0.0)).collect();

        // Moons that share a path hold each other in step: one month for both.
        for i in 1..moons.len() {
            if let Some(j) = (0..i).find(|j| moons[*j].row.distance == moons[i].row.distance) {
                moons[i].orbit.mean_motion = moons[j].orbit.mean_motion;
            }
        }

        // The season and the hour that put the sun where it is asked to be.
        let s = sun_at_start.normalize();
        let season_at_start = (s.y / settings.tilt.sin()).clamp(-1.0, 1.0).asin();
        let mut heavens = Self {
            stars: std::sync::Arc::new(stars::Stars::new(settings.seed)),
            settings,
            moons,
            planet_mass,
            turn_at_start: 0.0,
            season_at_start,
        };
        heavens.turn_at_start = azimuth(heavens.sun_among_stars(0.0)) - azimuth(s);
        // Start with the greatest moon well past half, in the evening sky.
        let sun = heavens.sun_among_stars(0.0);
        if let Some(first) = heavens.moons.first() {
            let begin = (0..720)
                .map(|i| f64::from(i) * TAU / 720.0)
                .min_by(|a, b| {
                    let miss = |anomaly: f64| {
                        let moon = first.orbit.at_anomaly(anomaly);
                        let lit = (1.0 - moon.normalize().dot(sun)) * 0.5;
                        (lit - 0.78).abs() + if sun.cross(moon).y > 0.0 { 0.0 } else { 1.0 }
                    };
                    miss(*a).total_cmp(&miss(*b))
                })
                .unwrap_or(0.0);
            for m in &mut heavens.moons {
                // Counted from the same direction among the stars, whatever
                // point of its orbit a moon counts from itself.
                m.orbit.start = begin + (m.row.ahead - m.row.node).to_radians();
            }
        }
        heavens
    }

    fn sun_among_stars(&self, clock: f64) -> DVec3 {
        let season = self.season_at_start + TAU * clock / self.settings.year;
        let (s, c) = season.sin_cos();
        let (ts, tc) = self.settings.tilt.sin_cos();
        DVec3::new(c, s * ts, -s * tc)
    }

    /// How far the year has come, from 0 to 1, told for the northern half: 0 is
    /// the start of spring, 0.25 the longest day, 0.5 the start of autumn. The
    /// southern half is half a year apart.
    pub fn season(&self, clock: f64) -> f64 {
        (self.season_at_start / TAU + clock / self.settings.year).rem_euclid(1.0)
    }

    /// Years that have gone: [`Self::season`] with the whole ones before it.
    pub fn years(&self, clock: f64) -> f64 {
        self.season_at_start / TAU + clock / self.settings.year
    }

    /// Degrees by which a place is warmer than its yearly mean now. The most is
    /// a twelfth of a year after the longest day, as on Earth; it grows
    /// towards the poles and with the planet's tilt.
    pub fn season_warmth(&self, up: DVec3, clock: f64) -> f64 {
        let late = TAU * (self.season(clock) - 1.0 / 12.0);
        SEASON_SWING * self.settings.tilt.sin() * up.y * late.sin()
    }

    /// Angular radius of the sun's disc, in radians.
    pub fn sun_size(&self) -> f64 {
        (self.settings.sun_radius / self.settings.sun_distance).atan()
    }

    /// How far the planet has turned against the stars, in radians.
    pub fn turned(&self, clock: f64) -> f64 {
        self.turn_at_start + TAU * clock / self.settings.day
    }

    /// Where the sun stands from the planet's centre, as `at` tells it, for
    /// those who need nothing else.
    pub fn sun_at(&self, clock: f64) -> DVec3 {
        let turn = self.turn_at_start + TAU * clock / self.settings.day;
        turn_y(self.sun_among_stars(clock), -turn)
    }

    /// Seconds from noon to noon: a little longer than one turn, as the
    /// planet goes on round its sun meanwhile.
    pub fn day(&self) -> f64 {
        1.0 / (1.0 / self.settings.day - 1.0 / self.settings.year)
    }

    /// Seconds that it takes to go round its sun.
    pub fn year(&self) -> f64 {
        self.settings.year
    }

    /// The sky `clock` seconds after the start.
    pub fn at(&self, clock: f64) -> Sky {
        let turn = self.turn_at_start + TAU * clock / self.settings.day;
        let fixed = |v: DVec3| turn_y(v, -turn);
        let sun = self.sun_among_stars(clock);
        let lit = |moon: DVec3, sun: DVec3| (1.0 - moon.normalize().dot(sun)) * 0.5;
        let r = self.settings.planet_radius;
        let pull = |mass: f64, at: DVec3| Pull {
            towards: at.normalize(),
            height: self.settings.tide_strength * mass / self.planet_mass
                * (r / at.length()).powi(3)
                * r,
        };
        let mut pulls = Vec::with_capacity(self.moons.len() + 1);
        let moons: Vec<MoonNow> = self
            .moons
            .iter()
            .map(|m| {
                let at = m.orbit.at(clock);
                // It turns evenly, once per orbit, so on an oval path its
                // face sways a little.
                let axis = m.orbit.axes[1];
                let along = m.orbit.start + m.orbit.mean_motion * clock;
                let (s, c) = along.sin_cos();
                let z = -(m.orbit.axes[0] * c + m.orbit.axes[2] * s);
                let center = fixed(at);
                pulls.push(pull(m.mass, center));
                MoonNow {
                    center,
                    turn: DMat3::from_cols(fixed(axis.cross(z)), fixed(axis), fixed(z)),
                    lit: lit(at, sun),
                }
            })
            .collect();
        pulls.push(pull(
            self.settings.sun_mass,
            fixed(sun) * self.settings.sun_distance,
        ));
        let (orbit_axis, waxing) = self.moons.first().map_or((DVec3::Y, false), |m| {
            let soon = lit(
                m.orbit.at(clock + 600.0),
                self.sun_among_stars(clock + 600.0),
            );
            (fixed(m.orbit.axes[1]), soon > moons[0].lit)
        });
        Sky {
            sun: fixed(sun),
            moons,
            orbit_axis,
            turn,
            pulls,
            waxing,
        }
    }

    /// The sky as it is seen from one of the moons, in that moon's own frame:
    /// z points at the planet, and stays there. The moon itself stays in the
    /// list, at the middle. Tides are left out: there is no sea.
    pub fn from_moon(&self, moon: usize, clock: f64) -> (Sky, HomeNow) {
        let sky = self.at(clock);
        let here = sky.moons[moon];
        // From the planet's frame into the moon's.
        let into = here.turn.transpose();
        let sun = into * sky.sun;
        let lit = |towards: DVec3| (1.0 - towards.normalize_or(-sun).dot(sun)) * 0.5;
        let moons = sky
            .moons
            .iter()
            .map(|m| {
                let center = into * (m.center - here.center);
                MoonNow {
                    center,
                    turn: into * m.turn,
                    lit: lit(center),
                }
            })
            .collect();
        let center = into * -here.center;
        let orbit = &self.moons[moon].orbit;
        let home = HomeNow {
            center,
            turn: here.turn,
            lit: lit(center),
        };
        let sky = Sky {
            sun,
            moons,
            orbit_axis: into * sky.orbit_axis,
            // It turns against the stars once in an orbit.
            turn: orbit.start + orbit.mean_motion * clock,
            pulls: Vec::new(),
            waxing: sky.waxing,
        };
        (sky, home)
    }

    /// The tide's course at a place on the planet: for what share of the time
    /// each level of a shore is under water. Read off the sea's height there
    /// at 8,192 moments spread over 117 days, each by formula; so it holds
    /// the springs and neaps of every moon and the sun together, and the
    /// lean that a place's latitude gives its two tides a day.
    pub fn tide_course(&self, up: DVec3) -> TideCourse {
        let up = up.normalize();
        let mut seen: Vec<f32> = (0..8192)
            .map(|i| self.at(f64::from(i) * 1234.5).tide(up) as f32)
            .collect();
        // Measured from the middle of the tide at this place. The bulges
        // lift the sea a little for good near the equator and lower it near
        // the poles; a shore knows only its own middle.
        let middle = seen.iter().sum::<f32>() / seen.len() as f32;
        seen.iter_mut().for_each(|h| *h -= middle);
        seen.sort_by(f32::total_cmp);
        // Every 64th, and the last: enough to read any level between.
        let heights = (0..=128).map(|k| seen[(k * 64).min(8191)]).collect();
        TideCourse { heights }
    }

    /// The pull at the ground of a moon, in m/s².
    pub fn moon_gravity(&self, moon: usize) -> f64 {
        let m = &self.moons[moon];
        G * m.mass / m.radius.powi(2)
    }

    /// Share of the sun's disc that the moons leave uncovered, seen from
    /// `place` (metres from the planet's centre). Sun and moons are taken
    /// `size` times larger than they are, as they are drawn.
    pub fn sun_share(&self, sky: &Sky, place: DVec3, size: f64) -> f64 {
        let sun = self.sun_size() * size;
        self.moons
            .iter()
            .zip(&sky.moons)
            .map(|(m, now)| {
                let to = now.center - place;
                let far = to.length();
                let apart = (to / far - sky.sun).length();
                let disc = m.radius / far * size;
                let hidden = ((disc + sun - apart) / (2.0 * disc.min(sun))).clamp(0.0, 1.0);
                1.0 - (disc * disc / (sun * sun)).min(1.0) * hidden * hidden * (3.0 - 2.0 * hidden)
            })
            .product()
    }

    /// The darkest moment of the next eclipse of the sun at `place`, by day,
    /// and the share of the sun left. Looks thirty years ahead.
    pub fn next_sun_eclipse(&self, after: f64, place: DVec3, size: f64) -> Option<(f64, f64)> {
        let up = place.normalize();
        // How far apart a moon and the sun may stand, seen from the planet's
        // middle, and still meet for someone on its ground.
        let reach: Vec<f64> = self
            .moons
            .iter()
            .map(|m| {
                let near = m.orbit.perigee();
                self.settings.planet_radius / near
                    + (m.radius / near + self.sun_size()) * size
                    + 0.01
            })
            .collect();
        self.search(
            after,
            |sky| {
                sky.moons
                    .iter()
                    .zip(&reach)
                    .any(|(m, r)| (m.center.normalize() - sky.sun).length() < *r)
            },
            |clock| {
                let sky = self.at(clock);
                if sky.sun.dot(up) > 0.05 {
                    self.sun_share(&sky, place, size)
                } else {
                    1.0
                }
            },
            0.6,
        )
    }

    /// The deepest moment of the next eclipse of the greatest moon, and how far
    /// it then is from the middle of the planet's shadow, in planet radii.
    pub fn next_moon_eclipse(&self, after: f64) -> Option<(f64, f64)> {
        let miss = |sky: &Sky| {
            let Some(moon) = sky.moons.first() else {
                return f64::MAX;
            };
            let behind = -moon.center.dot(sky.sun);
            if behind < 0.0 {
                return f64::MAX;
            }
            (moon.center + sky.sun * behind).length() / self.settings.planet_radius
        };
        self.search(
            after,
            |sky| miss(sky) < 2.5,
            |clock| miss(&self.at(clock)),
            0.75,
        )
    }

    /// Steps ahead in time. Where the sky is `near` an eclipse, looks closely
    /// for the lowest `measure`, and is content if that is under `limit`.
    fn search(
        &self,
        after: f64,
        near: impl Fn(&Sky) -> bool,
        measure: impl Fn(f64) -> f64,
        limit: f64,
    ) -> Option<(f64, f64)> {
        const STEP: f64 = 1800.0;
        // Begin outside an eclipse that is going on.
        let mut clock = after + 4.0 * 3600.0;
        let end = after + 30.0 * 365.25 * 86_400.0;
        while clock < end {
            if !near(&self.at(clock)) {
                clock += STEP;
                continue;
            }
            let mut best = (clock, f64::MAX);
            let mut t = clock - STEP;
            while t < clock + 8.0 * 3600.0 {
                let m = measure(t);
                if m < best.1 {
                    best = (t, m);
                }
                t += 30.0;
            }
            if best.1 < limit {
                return Some(best);
            }
            clock += 12.0 * 3600.0;
        }
        None
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn like_ours() -> Settings {
        Settings {
            seed: 1,
            day: 86_164.1,
            year: 365.25 * 86_400.0,
            tilt: 23.44f64.to_radians(),
            planet_radius: 6_371_000.0,
            gravity: crate::gravity::EARTH,
            sun_distance: crate::gravity::orbit(1.989e30, 365.25 * 86_400.0),
            sun_radius: 6.957e8,
            sun_mass: 1.989e30,
            tide_strength: 1.0,
            moon: MoonSettings {
                radius: 1_737_400.0,
                density: 3344.0,
                distance: 210_000_000.0,
                family: FAMILY.to_vec(),
            },
        }
    }

    fn heavens() -> Heavens {
        Heavens::new(like_ours(), DVec3::new(0.62, 0.24, 0.75))
    }

    #[test]
    fn the_tide_s_course_tells_how_long_a_level_is_under_water() {
        let h = heavens();
        for up in [
            DVec3::X,
            DVec3::new(0.6, 0.5, 0.62),
            DVec3::new(0.2, 0.9, 0.38),
        ] {
            let course = h.tide_course(up);
            let (low, high) = course.reach();
            assert!(low < 0.0 && high > 0.0);
            assert!(f64::from(high - low) <= 1.5 * h.at(0.0).highest_tide());
            assert_eq!(course.under(low - 0.1), 1.0);
            assert_eq!(course.under(high + 0.1), 0.0);
            // The higher, the less under water; and never by a leap.
            let mut before = 1.0;
            for k in 0..=200 {
                let now = course.under(low + (high - low) * k as f32 / 200.0);
                assert!(
                    now <= before + 1e-6 && before - now < 0.06,
                    "{k}: {before} {now}"
                );
                before = now;
            }
            // It agrees with the sea's height asked moment by moment.
            let level = 0.3 * high;
            let all: Vec<f32> = (0..3000)
                .map(|i| h.at(f64::from(i) * 3331.0).tide(up.normalize()) as f32)
                .collect();
            let middle = all.iter().sum::<f32>() / 3000.0;
            let counted = all.iter().filter(|t| **t - middle > level).count() as f32 / 3000.0;
            assert!((course.under(level) - counted).abs() < 0.03, "{counted}");
            println!(
                "{up:?}: {low:.2} to {high:.2} m; under water at 0 m {:.2}, at half the height {:.2}",
                course.under(0.0),
                course.under(0.5 * high)
            );
            // Against one even wave of the same height: how far that is off.
            let even = |level: f32| (level / high).clamp(-1.0, 1.0).acos() / std::f32::consts::PI;
            println!(
                "   one even wave would say {:.2} and {:.2}",
                even(0.0),
                even(0.5 * high)
            );
        }
    }

    #[test]
    fn the_year_has_seasons_and_the_halves_differ() {
        let h = heavens();
        let north = DVec3::new(0.6, 0.8, 0.0);
        let south = DVec3::new(0.6, -0.8, 0.0);
        let year = h.settings.year;
        let (mut hot, mut cold) = ((f64::MIN, 0.0), (f64::MAX, 0.0));
        for i in 0..365 {
            let t = year * f64::from(i) / 365.0;
            let s = h.season(t);
            // Halfway from spring to autumn the sun stands over the north.
            assert!(
                (h.at(t).sun.y - (TAU * s).sin() * h.settings.tilt.sin()).abs() < 1e-9,
                "the season follows the sun"
            );
            let w = h.season_warmth(north, t);
            assert!((w + h.season_warmth(south, t)).abs() < 1e-9);
            if w > hot.0 {
                hot = (w, s);
            }
            if w < cold.0 {
                cold = (w, s);
            }
        }
        // Warmest a month after the longest day, coldest a month after the shortest.
        assert!((hot.1 - (0.25 + 1.0 / 12.0)).abs() < 0.01, "{hot:?}");
        assert!((cold.1 - (0.75 + 1.0 / 12.0)).abs() < 0.01, "{cold:?}");
        assert!(hot.0 > 8.0 && hot.0 < 18.0, "{hot:?}");
        assert_eq!(h.season_warmth(DVec3::X, 0.3 * year), 0.0);
    }

    #[test]
    fn the_family_follows_from_its_table() {
        let h = heavens();
        for m in &h.moons {
            println!(
                "{:15} radius {:5.0} km, {:5.0} km away, {:5.2} days, {:4.2} degrees wide, tide {:5.3} m, heat {:5.3} W/m2, fire {:4.2}",
                m.row.name,
                m.radius / 1e3,
                m.orbit.a / 1e3,
                m.orbit.period() / 86_400.0,
                (2.0 * m.radius / m.orbit.a).to_degrees(),
                m.tide,
                m.heat,
                m.fire()
            );
        }
        assert!(h.moons.windows(2).all(|w| w[0].mass >= w[1].mass));
        let share: f64 = h.moons.iter().map(|m| m.row.share).sum();
        assert!(share < 1.0, "no more moons than there was moon");
        // Kepler's third law, against our own moon: 27.3 days at 384,400 km.
        let months = (h.moons[0].orbit.period() / 86_400.0) / 27.32;
        assert!((months / (210.0f64 / 384.4).powf(1.5) - 1.0).abs() < 0.01);
        // Our own moon raises 0.36 m. Half of it, 1.83 times nearer: 1.1 m.
        assert!((h.moons[0].tide - 1.10).abs() < 0.03, "{}", h.moons[0].tide);
        // The near one is as warm as Earth or more; the others are cold.
        assert!(
            (0.09..1.0).contains(&h.moons[1].heat),
            "{}",
            h.moons[1].heat
        );
        assert!(
            h.moons
                .iter()
                .enumerate()
                .all(|(i, m)| i == 1 || m.fire() < 0.05)
        );
    }

    /// The moons as they truly pull at each other, worked out step by step.
    /// This is the only place where time is stepped through: to check that
    /// orbits given by formula are orbits that last.
    #[test]
    fn the_family_keeps_together() {
        let h = heavens();
        let mu = G * h.planet_mass;
        let mut at: Vec<DVec3> = h.moons.iter().map(|m| m.orbit.at(0.0)).collect();
        let mut going: Vec<DVec3> = h
            .moons
            .iter()
            .map(|m| (m.orbit.at(1.0) - m.orbit.at(-1.0)) / 2.0)
            .collect();
        let pull = |at: &[DVec3]| -> Vec<DVec3> {
            // The planet is held still, so what pulls it is taken off all.
            let shared: DVec3 = at
                .iter()
                .zip(&h.moons)
                .map(|(p, m)| *p * (G * m.mass / p.length().powi(3)))
                .sum();
            (0..at.len())
                .map(|i| {
                    let mut a = -at[i] * (mu / at[i].length().powi(3)) - shared;
                    for j in (0..at.len()).filter(|j| *j != i) {
                        let to = at[j] - at[i];
                        a += to * (G * h.moons[j].mass / to.length().powi(3));
                    }
                    a
                })
                .collect()
        };
        let step = 4000.0;
        let years = 60.0;
        let mut a = pull(&at);
        let (mut nearest, mut farthest) = (vec![f64::MAX; at.len()], vec![0.0f64; at.len()]);
        let mut apart = f64::MAX;
        for _ in 0..(years * 365.25 * 86_400.0 / step) as u64 {
            for i in 0..at.len() {
                going[i] += a[i] * step * 0.5;
                at[i] += going[i] * step;
            }
            a = pull(&at);
            for i in 0..at.len() {
                going[i] += a[i] * step * 0.5;
                nearest[i] = nearest[i].min(at[i].length());
                farthest[i] = farthest[i].max(at[i].length());
                for j in 0..i {
                    apart = apart.min(at[i].distance(at[j]));
                }
            }
        }
        for (i, m) in h.moons.iter().enumerate() {
            println!(
                "{:15} {:4.0} to {:4.0} thousand km",
                m.row.name,
                nearest[i] / 1e6,
                farthest[i] / 1e6
            );
            assert!(nearest[i] > 0.80 * m.orbit.a && farthest[i] < 1.20 * m.orbit.a);
        }
        println!("never nearer to each other than {:.0} km", apart / 1e3);
        assert!(apart > 6.0e7);
    }

    #[test]
    fn moons_keep_to_their_orbits_and_show_one_face() {
        let h = heavens();
        for i in 0..2000 {
            let sky = h.at(f64::from(i) * 9000.0);
            for (m, now) in h.moons.iter().zip(&sky.moons) {
                let far = now.center.length();
                assert!(far > m.orbit.perigee() * 0.9999 && far < m.orbit.apogee() * 1.0001);
                assert!((now.turn.determinant() - 1.0).abs() < 1.0e-9);
                // The face sways by no more than the oval makes it.
                let sway = now.turn.z_axis.angle_between(-now.center);
                assert!(sway < 2.2 * m.row.oval + 1.0e-6, "{sway}");
            }
            // The follower keeps a sixth of the way ahead of the green moon.
            let ahead = sky.moons[0].center.angle_between(sky.moons[2].center);
            assert!(
                (ahead.to_degrees() - 60.0).abs() < 2.0,
                "{}",
                ahead.to_degrees()
            );
        }
        // Kepler's second law: equal areas in equal times, also on the oval.
        let orbit = h.moons[3].orbit;
        let area = |t: f64| orbit.at(t).cross(orbit.at(t + 60.0)).length();
        let first = area(0.0);
        for i in 0..200 {
            assert!((area(orbit.period() * f64::from(i) / 200.0) / first - 1.0).abs() < 1.0e-3);
        }
    }

    #[test]
    fn days_phases_and_tides_behave() {
        let h = heavens();
        let start = h.at(0.0);
        assert!(
            start.sun.angle_between(DVec3::new(0.62, 0.24, 0.75)) < 0.01,
            "{}",
            start.sun
        );
        assert!((start.moons[0].lit - 0.78).abs() < 0.05);
        // After one turn of the planet the sun is nearly back; after half a turn, opposite.
        let here = DVec3::new(0.62, 0.0, 0.75).normalize();
        assert!(h.at(43_082.0).sun.dot(here) < -0.8);
        assert!(h.at(86_164.0).sun.dot(here) > 0.9);
        // The sun crosses the sky from east to west.
        let east = DVec3::Y.cross(here).normalize();
        assert!(h.at(-3.0 * 3600.0).sun.dot(east) > h.at(3.0 * 3600.0).sun.dot(east));
        // The green moon shows every phase within its month of 11 days.
        let lit: Vec<f64> = (0..1300)
            .map(|i| h.at(f64::from(i) * 900.0).moons[0].lit)
            .collect();
        let (new, full) = lit
            .iter()
            .fold((1.0f64, 0.0f64), |(a, b), x| (a.min(*x), b.max(*x)));
        assert!(new < 0.05 && full > 0.95, "{new} {full}");

        // The tide: bulges that hold no water in total.
        assert_eq!(start.pulls.len(), 4 + 1);
        println!("highest possible tide {:.2} m", start.highest_tide());
        assert!((3.5..5.0).contains(&start.highest_tide()));
        let mut sum = 0.0;
        for i in 0..5000 {
            let y = 1.0 - (2.0 * f64::from(i) + 1.0) / 5000.0;
            let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
            let r = (1.0 - y * y).sqrt();
            sum += start.tide(DVec3::new(r * c, y, r * s));
        }
        assert!((sum / 5000.0).abs() < 5.0e-3);
    }

    /// Seen from a moon the planet hangs still, and the stars wheel with the sun.
    #[test]
    fn the_sky_of_a_moon() {
        let h = heavens();
        assert!(
            (h.moon_gravity(2) - 0.70).abs() < 0.02,
            "{}",
            h.moon_gravity(2)
        );
        let among_stars = |clock: f64| {
            let (sky, _) = h.from_moon(2, clock);
            turn_y(sky.sun, sky.turn)
        };
        let start = among_stars(0.0);
        for i in 0..40 {
            let clock = f64::from(i) * 40_000.0;
            let (sky, home) = h.from_moon(2, clock);
            assert!(home.center.normalize().z > 0.999, "the planet wanders");
            // Back in the planet's frame, everything is where it was.
            let there = h.at(clock);
            assert!((home.turn * sky.sun - there.sun).length() < 1.0e-9);
            let fire = home.turn * (sky.moons[1].center - home.center);
            assert!((fire - there.moons[1].center).length() < 1.0);
            // In eighteen days the sun moves by as many degrees among the stars.
            let moved = among_stars(clock).angle_between(start).to_degrees();
            let days = clock / 86_400.0;
            assert!(moved < days * 1.2 + 0.1, "{moved} degrees in {days} days");
        }
    }

    #[test]
    fn eclipses_can_be_found() {
        let h = heavens();
        let place = DVec3::new(0.3, 0.4, 0.86).normalize() * 6_371_000.0;
        let (clock, share) = h
            .next_sun_eclipse(0.0, place, 3.0)
            .expect("an eclipse of the sun");
        println!(
            "sun: after {:.1} days, {:.0}% covered",
            clock / 86_400.0,
            100.0 * (1.0 - share)
        );
        assert!(share < 0.6);
        assert!(h.at(clock).sun.dot(place.normalize()) > 0.05);
        assert!(h.sun_share(&h.at(clock - 3600.0 * 5.0), place, 3.0) > share);
        let (clock, miss) = h.next_moon_eclipse(0.0).expect("an eclipse of the moon");
        println!(
            "moon: after {:.1} days, {miss:.2} planet radii from the middle of the shadow",
            clock / 86_400.0
        );
        assert!(h.at(clock).moons[0].lit > 0.98);
    }
}
