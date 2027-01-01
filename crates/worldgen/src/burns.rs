//! Where fire went through.
//!
//! The owner: "forest fires and blackening should go in", and of how fire is
//! to go: "see to it it's wired into our climate, weather, gravity systems".
//! What is read and what is taken from it stands in `docs/research/fire.md`.
//!
//! This is what a fire left, not the fire: a burn has a place where it began,
//! a time since, and a rim. All that shows it asks here: the ground that is
//! black ([`blacken`]), the plants that are gone or coming back ([`lay`]), and
//! the wood that lies and stands charred (`deadwood.rs`).
//!
//! - **Whether** a square of some 1.2 km has had one in the lifetime of a
//!   tree: by its climate. Where it is too dry nothing grows close enough to
//!   carry it, where it is wet nothing is dry enough, where it is cold the
//!   summer is too short. Between them, in grass with trees and in woods that
//!   are dry in summer, most have.
//! - **Its rim.** From where it began a fire runs out as a long egg: far
//!   before the wind, a little against it, less to the sides, the longer the
//!   harder it blew (the wind of the belts there, `weather.rs`, turned some by
//!   the day's weather). Along each of [`RAYS`] ways out it is followed over
//!   the ground as that is: uphill it runs fast and far, downhill slowly; at
//!   water it stops, unless sparks carry over, and they carry the farther the
//!   harder it blew and the less the world pulls them down (`gravity.rs`); on
//!   bare steep rock, in the sea and above the trees' cold it stops.
//! - **How hot** it was: by its own lot, and hotter where it is drier. A hot
//!   one went through the crowns and killed the trees; a cool one cleared the
//!   floor and left them.
//!
//! Not built: fire that burns now; trunks scorched at the foot only; ash on
//! the wind; soil washed from burnt slopes (the erosion account is not told).
//! The rim is found by walking out along each way once, when the burn is
//! first asked for; it is not a fire stepped through time.

use crate::cube::PatchId;
use crate::flora::{Build, Dead, Home, Plant, Storey};
use crate::patch::SurfacePoint;
use crate::plates::smooth;
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::{DVec3, Vec3};
use std::f64::consts::TAU;

/// Days that a fire burns at the longest (`days`).
const LONGEST: f64 = 40.0;

/// Ways out from where a fire began along which its rim is found.
pub const RAYS: usize = 32;
/// Metres that the greatest fire runs before the wind on even ground.
const FARTHEST: f64 = 1100.0;
/// How many times as far it may run uphill.
const UPHILL: f64 = 1.5;
/// Metres within which a burn may have begun that came to a place.
const REACH: f64 = 1.4 * UPHILL * FARTHEST + 60.0;
/// Metres from its middle to its farthest point of the widest patch that is
/// made black.
const SEEN: f64 = 5000.0;
/// Until when the ground is black, and until when what burnt off is gone, of
/// the time that a burn can be told (the lifetime of a tree).
const BLACK: f64 = 0.10;
const BARE: f64 = 0.035;
/// Until when the trees that it killed are not back.
const DEAD: f64 = 0.45;

/// Years that a burn can be told: the lifetime of a tree.
pub const LIFETIME: f64 = 80.0;
/// Seconds to a year, as the clock of the fires counts them.
const YEAR: f64 = 31_557_600.0;

/// The burns that have been asked for: of a square, up to a year.
pub(crate) type Kept = crate::rivers::Handy<(u8, u32, u32, i32), Vec<Burn>>;

/// One burn.
#[derive(Clone, Debug)]
pub struct Burn {
    /// Where it began: from the planet's middle, a length of one.
    pub at: DVec3,
    /// When it began, in years from today (`Planet::years`), and how many
    /// years it took to burn out: hours, for the most part.
    pub began: f64,
    pub lasts: f64,
    /// How many years its run before the wind takes while it runs: hours.
    /// A fire does not run all the days it burns; it runs for some hours
    /// and lies low for the rest. By this the depth of its flames is told.
    pub runs: f64,
    /// From 0, now, to 1, a lifetime of trees ago: by the clock.
    pub since: f64,
    /// How far it has got: from 0, as it begins, to 1, burnt out.
    pub share: f64,
    /// From 0, along the floor, to 1, through the crowns.
    pub hot: f64,
    /// Which way the wind blew it, east and north there.
    ways: [DVec3; 3],
    /// Metres that it ran along each way out, the first before the wind.
    pub reach: [f32; RAYS],
    far: f32,
    seed: u64,
}

/// What a burn did to a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burnt {
    pub since: f64,
    pub hot: f64,
    /// From 0 at its rim to 1 where it began.
    pub within: f64,
}

impl Burnt {
    /// How black the ground still is.
    pub fn black(&self) -> f64 {
        smooth(BLACK, 0.3 * BLACK, self.since) * smooth(0.0, 0.12, self.within)
    }

    /// Whether the wood that stood here is gone, as it is seen from afar: where
    /// a hot one went through, and for as long as nothing tall is back.
    pub fn cleared(&self) -> bool {
        self.since < DEAD && self.within > 0.08 && self.hot > 0.35
    }

    /// Whether wood that fell or died here is charred.
    pub fn chars(&self) -> bool {
        self.since < DEAD && self.within > 0.06
    }
}

fn unit(x: u64) -> f64 {
    (mix(x) >> 11) as f64 / (1u64 << 53) as f64
}

impl Burn {
    /// What it did to a place, if it came there.
    pub fn over(&self, to: DVec3, radius: f64) -> Option<Burnt> {
        let off = (to - self.at) * radius;
        let [before, across, _] = self.ways;
        let (x, y) = (off.dot(before), off.dot(across));
        let far = x.hypot(y);
        if far > 1.4 * self.farthest() + 60.0 {
            return None;
        }
        let turn = y.atan2(x).rem_euclid(TAU) / TAU * RAYS as f64;
        let (k, part) = (turn as usize % RAYS, turn.fract());
        let even =
            f64::from(self.reach[k]) * (1.0 - part) + f64::from(self.reach[(k + 1) % RAYS]) * part;
        // Its rim is ragged: tongues of it ran on, islands were left.
        let ragged = crate::noise::value(to * (radius / 23.0), self.seed)
            + 0.5 * crate::noise::value(to * (radius / 7.0), self.seed ^ 1);
        // (While it burns, its front stands at a share of the way.)
        let rim = even * (1.0 + 0.34 * ragged) * self.share;
        (far < rim).then(|| Burnt {
            since: self.since,
            hot: self.hot,
            within: 1.0 - far / rim.max(1.0),
        })
    }

    /// Which way the wind blew it.
    pub fn before(&self) -> DVec3 {
        self.ways[0]
    }

    /// The farthest that it ran, in metres.
    pub fn farthest(&self) -> f64 {
        f64::from(self.far)
    }
}

/// How many days a fire burns, by what it has to burn and by the rain.
///
/// As it is: fire in grass and brush lasts hours or at the most some days;
/// in forest it lasts weeks, even months (before people fought them with
/// machines, six to eight days on the average). And what ends a fire that
/// is not put out is rain: half an inch over three days is reckoned to end
/// the fire season in the northern Rocky Mountains.
///
/// So: what there is to burn gives the days it could burn (open ground 0.15
/// to 2, closed forest 3 to 40, most of them short, by its own lot `fuel`);
/// and the climate gives how long one waits there for a rain that ends it
/// (where it is dry some forty days in the mean, where it is moist some
/// two; by its own lot `wait`). The lesser of the two.
pub fn days(rain: f64, warmth: f64, fuel: f64, wait: f64) -> f64 {
    let wood = if warmth < -7.0 {
        0.0
    } else {
        ((rain - 0.36) / 0.22).clamp(0.0, 1.0)
    };
    let burns = (0.15 + 2.85 * wood) * (1.0 + 12.0 * fuel * fuel);
    let mean = 0.9 / rain.max(0.12).powf(2.7);
    let rains = -mean * (1.0 - wait.min(0.999)).ln();
    burns.min(rains.max(0.1))
}

/// How readily a country burns, from 0 to 1: by its rain and its warmth.
pub fn burns(rain: f64, warmth: f64) -> f64 {
    smooth(0.13, 0.26, rain) * (1.0 - smooth(0.54, 0.74, rain)) * smooth(-2.0, 6.0, warmth)
}

impl Planet {
    fn burn_level(&self) -> u8 {
        let squares = std::f64::consts::FRAC_PI_2 * self.radius / 1200.0;
        (squares.log2().round() as u8).clamp(2, 20)
    }

    /// The latest burn that began in a square of the burns' own grid, if one
    /// did within the lifetime of a tree: as old as the clock says, and as far
    /// on its way if it is burning still.
    pub fn burn_in(&self, square: PatchId) -> Option<Burn> {
        let now = self.years();
        let year = now.floor() as i32;
        let known = self
            .burns
            .get_or((square.face as u8, square.x, square.y, year), || {
                self.find_burns(square, year)
            });
        let mut burn = known.iter().find(|b| b.began <= now)?.clone();
        burn.since = ((now - burn.began) / LIFETIME).clamp(0.0, 1.0);
        burn.share = ((now - burn.began) / burn.lasts).clamp(0.0, 1.0);
        Some(burn)
    }

    /// The fires that burn now and began within so many metres of a place:
    /// for what is seen of a fire from afar, its smoke and the ash that falls
    /// from it. Made to be asked over a hundred kilometres: a square is
    /// looked into only if its lot says that a fire could have begun in it
    /// within the longest that a fire burns, which is one square in a
    /// thousand or so.
    pub fn burning_near(&self, to: DVec3, reach: f64) -> Vec<Burn> {
        if !self.has_plates() {
            return Vec::new();
        }
        let level = self.burn_level();
        let side = std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << level);
        let east = to.any_orthonormal_vector();
        let north = to.cross(east);
        let steps = (reach / (0.6 * side)).ceil() as i32;
        let now = self.years();
        let year = now.floor() as i32;
        // (The greatest chance a year that any square has: see `find_burns`.)
        let most = -(1.0f64 - 0.6).ln() / LIFETIME;
        let mut seen = std::collections::HashSet::new();
        let mut all = Vec::new();
        for i in -steps..=steps {
            for j in -steps..=steps {
                let off = (east * f64::from(i) + north * f64::from(j)) * (reach / f64::from(steps));
                let square = PatchId::containing((to + off / self.radius).normalize(), level);
                if !seen.insert((square.face as u8, square.x, square.y)) {
                    continue;
                }
                let own = derive(self.seed, Subsystem::Burns, 0)
                    ^ mix((square.face as u64) << 60
                        | u64::from(square.x) << 30
                        | u64::from(square.y));
                // (As `find_burns` draws the lot and `burn_of` the day; no
                // fire burns longer than `LONGEST` days.)
                let could = [year, year - 1].iter().any(|y| {
                    let seed = own ^ mix(*y as i64 as u64 ^ 0xf1e2);
                    let began = f64::from(*y) + 0.2 + 0.6 * unit(seed ^ 6 << 20);
                    if !(unit(seed) < most && began <= now && now < began + LONGEST / 365.25) {
                        return false;
                    }
                    // (Then by the days it burns, as `burn_of` reckons
                    // them, before the whole fire is made; its run takes
                    // half a day at the most.)
                    let lot = |k: u64| unit(seed ^ k << 20);
                    let part = |k: u64| (6.0 + 52.0 * lot(k)) as u32;
                    let at = square.direction(part(1), part(2), 64);
                    let climate = self.climate(at, self.height(at, 30.0).value.max(0.0) as f32);
                    let burns = days(
                        f64::from(climate.rain),
                        f64::from(climate.warmth),
                        lot(8),
                        lot(9),
                    );
                    now < began + burns.max(0.5) / 365.25
                });
                if could {
                    let live = self
                        .burn_in(square)
                        .filter(|b| b.share > 0.0 && b.share < 1.0);
                    all.extend(live);
                }
            }
        }
        all
    }

    /// The burns that began within so many metres of a place.
    pub fn burns_near(&self, to: DVec3, reach: f64) -> Vec<Burn> {
        if !self.has_plates() {
            return Vec::new();
        }
        let level = self.burn_level();
        let side = std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << level);
        let east = to.any_orthonormal_vector();
        let north = to.cross(east);
        let steps = (reach / (0.6 * side)).ceil() as i32;
        let mut seen = std::collections::BTreeSet::new();
        let mut all = Vec::new();
        for i in -steps..=steps {
            for j in -steps..=steps {
                let off = (east * f64::from(i) + north * f64::from(j)) * (reach / f64::from(steps));
                let square = PatchId::containing((to + off / self.radius).normalize(), level);
                if seen.insert((square.face as u8, square.x, square.y)) {
                    all.extend(self.burn_in(square));
                }
            }
        }
        all
    }

    /// What fire did to a place, if any came there: the latest, if several.
    pub fn burnt(&self, to: DVec3) -> Option<Burnt> {
        (self.burns_near(to, REACH).iter())
            .filter_map(|b| b.over(to, self.radius))
            .min_by(|a, b| a.since.total_cmp(&b.since))
    }

    /// The last two burns of a square up to a year, the later first: fire comes
    /// in some years and not in others, the oftener the readier the country
    /// burns, and so that most squares of such country have had one in the
    /// lifetime of a tree.
    fn find_burns(&self, square: PatchId, year: i32) -> Vec<Burn> {
        let own = derive(self.seed, Subsystem::Burns, 0)
            ^ mix((square.face as u64) << 60 | u64::from(square.x) << 30 | u64::from(square.y));
        let middle = square.direction(1, 1, 2);
        let ground = self.height(middle, 30.0);
        if ground.value < 2.0 {
            return Vec::new();
        }
        let c = self.climate(middle, ground.value as f32);
        let readily = burns(f64::from(c.rain), f64::from(c.warmth));
        if readily <= 0.0 {
            return Vec::new();
        }
        let a_year = -(1.0 - 0.6 * readily).ln() / LIFETIME;
        let mut found = Vec::new();
        for back in 0..=LIFETIME as i32 {
            let year = year - back;
            let seed = own ^ mix(year as i64 as u64 ^ 0xf1e2);
            if unit(seed) >= a_year {
                continue;
            }
            found.extend(self.burn_of(square, seed, year));
            if found.len() == 2 {
                break;
            }
        }
        found
    }

    /// The burn of a square in a year, by its seed.
    fn burn_of(&self, square: PatchId, seed: u64, year: i32) -> Option<Burn> {
        let lot = |k: u64| unit(seed ^ k << 20);
        let part = |k: u64| (6.0 + 52.0 * lot(k)) as u32;
        let at = square.direction(part(1), part(2), 64);
        let ground = self.height(at, 30.0);
        if ground.value < 2.0 {
            return None;
        }
        let climate = self.climate(at, ground.value as f32);
        let rain = f64::from(climate.rain);
        // The wind of the belts there, and the day's own.
        let weather = crate::weather::Weather::new(crate::weather::Settings {
            seed: self.seed,
            day: 86_400.0,
            radius: self.radius,
        });
        let wind = weather.belt_wind(at);
        let wind = wind - at * wind.dot(at);
        let blew = (wind.length() / crate::weather::BELT_WIND).clamp(0.15, 1.0) * (0.5 + lot(3));
        let east = DVec3::Y.cross(at).normalize_or(at.any_orthonormal_vector());
        let north = at.cross(east);
        let turn = wind.dot(north).atan2(wind.dot(east)) + 1.5 * (lot(4) - 0.5);
        let before = east * turn.cos() + north * turn.sin();
        let across = at.cross(before);
        // Most fires are small; a few are great.
        let far = 60.0 * (FARTHEST / 60.0).powf(lot(5).powf(1.5));
        // The harder it blew, the longer the egg: so long to so wide.
        let long = 1.0 + 2.5 * blew.min(1.2);
        let narrow = (1.0 - 1.0 / (long * long)).sqrt();
        // Sparks fly on the wind for as long as they fall.
        let pull = self.pull().get() / crate::gravity::EARTH;
        let sparks = 14.0 * blew / pull.sqrt();
        let mut reach = [0.0f32; RAYS];
        for (k, reach) in reach.iter_mut().enumerate() {
            let turn = k as f64 / RAYS as f64 * TAU;
            let way = before * turn.cos() + across * turn.sin();
            // On even ground, with nothing in its way.
            let even = far * (1.0 - narrow) / (1.0 - narrow * turn.cos());
            let step = (even / 16.0).clamp(15.0, 60.0);
            let (mut gone, mut spent) = (0.0, 0.0);
            while spent < even && gone < UPHILL * FARTHEST {
                let to = (at + way * ((gone + step) / self.radius)).normalize();
                let (here, water) = self.ground_and_water(to, step);
                let climbs = here.slope.dot(way) / self.radius;
                let steep = here.slope.length() / self.radius;
                let wet = water.is_some_and(|w| {
                    w.deep > 0.05 && (w.lake.is_some() || w.wide > sparks * turn.cos().max(0.0))
                });
                if here.value < 0.5 || wet || steep > 0.9 {
                    break;
                }
                // Uphill the flames lie on what is to burn next.
                let runs = if climbs > 0.0 {
                    (1.0 + 20.0 * climbs * climbs).min(6.0)
                } else {
                    1.0 / (1.0 + 1.5 * -climbs)
                };
                // (As far into its last stretch as it still had the breath for.)
                let costs = step / runs;
                gone += step * ((even - spent) / costs).min(1.0);
                spent += costs;
            }
            *reach = gone as f32;
        }
        let farthest = reach.iter().copied().fold(0.0, f32::max);
        // Its head runs a few hand's breadths a second in a light wind, a
        // stride or more in a strong one (Rothermel: by the wind and what
        // burns): so long it takes.
        let speed = 0.03 + 0.25 * blew * blew;
        // Seconds that its run before the wind takes, when it runs.
        let runs = f64::from(reach[0].max(30.0)) / speed;
        (farthest > 30.0).then(|| Burn {
            at,
            // In the warm half of its year, when it is dry.
            began: f64::from(year) + 0.2 + 0.6 * lot(6),
            lasts: runs.max(days(rain, f64::from(climate.warmth), lot(8), lot(9)) * 86_400.0)
                / YEAR,
            runs: runs / YEAR,
            since: 0.0,
            share: 1.0,
            hot: (0.15 + 0.85 * lot(7)) * (0.55 + 0.45 * (1.0 - smooth(0.25, 0.6, rain))),
            ways: [before, across, at],
            reach,
            far: farthest,
            seed,
        })
    }
}

/// The burns that may have come to a patch; none for one too wide to show
/// them.
pub(crate) fn near_patch(planet: &Planet, center: DVec3, points: &[SurfacePoint]) -> Vec<Burn> {
    let far = (points.iter())
        .map(|p| Vec3::from(p.offset).length())
        .fold(0.0, f32::max);
    if points.is_empty() || f64::from(far) > SEEN {
        return Vec::new();
    }
    planet.burns_near(center.normalize(), f64::from(far) + REACH)
}

/// Makes the ground of a patch black where fire went through of late.
pub(crate) fn blacken(planet: &Planet, center: DVec3, points: &mut [SurfacePoint]) {
    let Some(far) = (points.iter())
        .map(|p| Vec3::from(p.offset).length())
        .max_by(f32::total_cmp)
    else {
        return;
    };
    // (From farther off than this a burn is not told from the country.)
    if f64::from(far) > SEEN {
        return;
    }
    let burns = planet.burns_near(center.normalize(), f64::from(far) + REACH);
    // (One that is burning still is drawn by the clock, not laid down.)
    let burns: Vec<&Burn> = (burns.iter())
        .filter(|b| b.since < BLACK && b.share >= 1.0)
        .collect();
    if burns.is_empty() {
        return;
    }
    for point in points {
        let to = (center + Vec3::from(point.offset).as_dvec3()).normalize();
        let black = (burns.iter())
            .filter_map(|b| b.over(to, planet.radius))
            .map(|b| b.black())
            .fold(0.0, f64::max);
        point.burnt = black as f32;
    }
}

/// Takes from a patch what burnt, and lets what comes back be young.
pub(crate) fn lay(
    planet: &Planet,
    center: DVec3,
    points: &[SurfacePoint],
    plants: &mut Vec<Plant>,
) {
    let Some(far) = (points.iter())
        .map(|p| Vec3::from(p.offset).length())
        .max_by(f32::total_cmp)
    else {
        return;
    };
    if f64::from(far) > SEEN {
        return;
    }
    let mut burns = planet.burns_near(center.normalize(), f64::from(far) + REACH);
    burns.retain(|b| b.share >= 1.0);
    if burns.is_empty() {
        return;
    }
    plants.retain_mut(|plant| {
        let kind = plant.kind();
        // (What lies dead is charred by its own page; stone does not burn.)
        if kind.dead != Dead::No
            || kind.home != Home::No
            || matches!(kind.build, Build::Stone | Build::Crystal | Build::Drip)
        {
            return true;
        }
        let to = (center + Vec3::from(plant.offset).as_dvec3()).normalize();
        let Some(burnt) = (burns.iter())
            .filter_map(|b| b.over(to, planet.radius))
            .min_by(|a, b| a.since.total_cmp(&b.since))
        else {
            return true;
        };
        // Each plant's own lot, by where it stands.
        let lot = (plant.offset[0].to_bits() ^ plant.offset[2].to_bits().rotate_left(11))
            .wrapping_mul(0x9e37_79b9)
            >> 8;
        let lot = f64::from(lot) / f64::from(1u32 << 24);
        let low = kind.storey == Storey::Herb || plant.height < 2.5;
        if low {
            // The floor burns off, all but islands of it, and is back within
            // a few years: grass first.
            return burnt.since > BARE || lot > 0.93 * smooth(0.0, 0.1, burnt.within);
        }
        // Trees die where it went through the crowns; the thicker the bark
        // of a great one, the likelier it stood.
        let great = smooth(12.0, 34.0, f64::from(plant.height));
        let dies = burnt.hot * (0.95 - 0.45 * great) * smooth(0.0, 0.25, burnt.within);
        if lot >= dies {
            return true;
        }
        if burnt.since < DEAD {
            return false;
        }
        // What has come up since is not yet tall.
        plant.height *= (0.35 + 0.65 * smooth(DEAD, 1.0, burnt.since)) as f32;
        true
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fire has been where the country burns and not elsewhere; it ran
    /// farther before the wind than against it and farther uphill than down;
    /// no burn lies over water; no two are alike.
    #[test]
    fn fire_went_where_it_could() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let level = planet.burn_level();
        let (mut land, mut all) = (0, Vec::new());
        let (mut wet, mut dry, mut cold) = ([0, 0], [0, 0], [0, 0]);
        for k in 0..6000u32 {
            let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / 6000.0;
            let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
            let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
            let high = planet.unwatered(to, 400.0).value;
            if high < 5.0 {
                continue;
            }
            land += 1;
            let c = planet.climate(to, high as f32);
            let burn = planet.burn_in(PatchId::containing(to, level));
            let of = if c.rain > 0.78 {
                &mut wet
            } else if c.rain < 0.11 {
                &mut dry
            } else if c.warmth < -4.0 {
                &mut cold
            } else {
                &mut [0, 0]
            };
            of[0] += 1;
            of[1] += usize::from(burn.is_some());
            all.extend(burn);
        }
        // (Two places may lie in one square.)
        let mut seen = std::collections::BTreeSet::new();
        all.retain(|b: &Burn| seen.insert(b.at.to_array().map(f64::to_bits)));
        let black = all.iter().filter(|b| b.since < BLACK).count();
        let mut far: Vec<f64> = all.iter().map(Burn::farthest).collect();
        far.sort_by(f64::total_cmp);
        println!(
            "{} burns in {land} squares of land ({black} still black); the middle one ran {:.0} m, the greatest {:.0} m; wet {wet:?}, dry {dry:?}, cold {cold:?}",
            all.len(),
            far[far.len() / 2],
            far[far.len() - 1]
        );
        assert!(all.len() * 12 > land && all.len() * 2 < land);
        assert!(wet[1] == 0 && dry[1] == 0 && cold[1] * 20 <= cold[0]);
        assert!(far[far.len() / 2] < 0.35 * far[far.len() - 1]);
        // Before the wind and against it.
        let (before, against): (f64, f64) = all.iter().fold((0.0, 0.0), |s, b| {
            (
                s.0 + f64::from(b.reach[0]),
                s.1 + f64::from(b.reach[RAYS / 2]),
            )
        });
        println!(
            "before the wind {:.0} m, against it {:.0} m",
            before / all.len() as f64,
            against / all.len() as f64
        );
        assert!(before > 2.0 * against);
        // Uphill and down: of the two ways across the wind, where only the
        // ground decides. And water.
        let (mut up, mut down, mut drowned, mut asked) = (0, 0, 0, 0);
        let mut shapes = std::collections::BTreeSet::new();
        for burn in &all {
            shapes.insert(burn.reach.map(|r| (r * 4.0) as i64));
            let [before, across, _] = burn.ways;
            let climbs = planet.height(burn.at, 60.0).slope.dot(across) / planet.radius;
            let (left, right) = (burn.reach[RAYS / 4], burn.reach[3 * RAYS / 4]);
            if climbs.abs() > 0.06 && left != right {
                if (left > right) == (climbs > 0.0) {
                    up += 1;
                } else {
                    down += 1;
                }
            }
            for (k, reach) in burn.reach.iter().enumerate() {
                let turn = k as f64 / RAYS as f64 * TAU;
                let way = before * turn.cos() + across * turn.sin();
                let end = (burn.at + way * (f64::from(*reach) / planet.radius)).normalize();
                let water = planet.ground_and_water(end, 30.0).1;
                asked += 1;
                drowned += usize::from(water.is_some_and(|w| w.lake.is_some() && w.deep > 1.0));
            }
        }
        println!(
            "across the wind on a slope: {up} ran farther uphill, {down} farther downhill; {drowned} of {asked} rims in a lake"
        );
        assert!(up > 20 && up > 2 * down);
        assert!(drowned * 100 <= asked);
        assert_eq!(shapes.len(), all.len(), "two burns alike");
    }

    /// Where it is black nothing low stands, further in than its rim; and
    /// what a burn says of a place does not depend on who asks.
    #[test]
    fn black_ground_is_bare_and_the_same_for_all() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let level = planet.burn_level();
        let burn = (0..40_000u32)
            .find_map(|k| {
                let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / 40_000.0;
                let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
                let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
                if planet.unwatered(to, 400.0).value < 5.0 {
                    return None;
                }
                planet
                    .burn_in(PatchId::containing(to, level))
                    .filter(|b| b.since < BARE && b.share >= 1.0 && b.farthest() > 150.0)
            })
            .expect("a fresh burn");
        // It is burnt along every way out for as far as the fire ran.
        for (k, reach) in burn.reach.iter().enumerate() {
            let turn = k as f64 / RAYS as f64 * TAU;
            let way = burn.ways[0] * turn.cos() + burn.ways[1] * turn.sin();
            let to = (burn.at + way * (0.6 * f64::from(*reach) / planet.radius)).normalize();
            assert!(
                *reach < 12.0 || planet.burnt(to).is_some(),
                "way {k}, {reach} m"
            );
        }
        // From afar as well: in wider patches too.
        for wider in [6, 8, 9] {
            let level = crate::flora::cell_level(planet.radius) - wider;
            let patch =
                crate::patch::PatchData::generate(&planet, PatchId::containing(burn.at, level));
            let black = patch.points.iter().filter(|p| p.burnt > 0.5).count();
            println!(
                "  {wider} wider: {black} of {} points black",
                patch.points.len()
            );
            assert!(black > 0);
        }
        let fine = crate::flora::cell_level(planet.radius) - 4;
        let patch = crate::patch::PatchData::generate(&planet, PatchId::containing(burn.at, fine));
        let black = patch.points.iter().filter(|p| p.burnt > 0.5).count();
        println!(
            "a burn {:.2} old that ran {:.0} m: {black} of {} points black, {} plants",
            burn.since,
            burn.farthest(),
            patch.points.len(),
            patch.plants.len()
        );
        assert!(black * 2 > patch.points.len());
        for point in &patch.points {
            let to = (patch.center + Vec3::from(point.offset).as_dvec3()).normalize();
            let asked = planet.burnt(to).map_or(0.0, |b| b.black());
            assert!((asked - f64::from(point.burnt)).abs() < 1.0e-3);
        }
        let low = (patch.plants.iter())
            .filter(|p| p.kind().dead == Dead::No && p.kind().home == Home::No)
            .filter(|p| !matches!(p.kind().build, Build::Stone | Build::Crystal | Build::Drip))
            .filter(|p| p.height < 2.5)
            .filter(|p| {
                let to = (patch.center + Vec3::from(p.offset).as_dvec3()).normalize();
                planet.burnt(to).is_some_and(|b| b.within > 0.2)
            })
            .count();
        // (Islands of it are left.)
        assert!(
            low * 12 < black.max(100),
            "{low} low plants on black ground"
        );
    }

    /// A fire is an event on the clock: before it began there is none of it,
    /// while it burns its front is on its way, after that it is a burn that
    /// grows old.
    /// Fires burn for as long as they do in the world: grass for hours or
    /// a few days, forest for days to weeks; and where it rains often, not
    /// for long.
    #[test]
    fn fires_burn_for_days_by_what_burns_and_the_rain() {
        let lots = |k: u32| (f64::from(k) + 0.5) / 400.0;
        let mean = |rain: f64, warmth: f64| {
            let all: Vec<f64> = (0..400)
                .flat_map(|a| (0..40).map(move |b| (a, b)))
                .map(|(a, b)| days(rain, warmth, lots(a), (f64::from(b) + 0.5) / 40.0))
                .collect();
            let longest = all.iter().copied().fold(0.0, f64::max);
            (all.iter().sum::<f64>() / all.len() as f64, longest)
        };
        let (grass, grass_longest) = mean(0.30, 18.0);
        let (dry_wood, wood_longest) = mean(0.50, 12.0);
        let (wet_wood, _) = mean(0.75, 12.0);
        println!(
            "days a fire burns, in the mean (and at the longest): dry grassland {grass:.1} ({grass_longest:.1}), \
             woodland {dry_wood:.1} ({wood_longest:.1}), wet forest {wet_wood:.1}"
        );
        // Grass: hours to a few days. Forest: days, at the longest weeks.
        assert!((0.1..3.0).contains(&grass) && grass_longest < 3.0);
        assert!(dry_wood > 2.0 * grass && (10.0..=LONGEST).contains(&wood_longest));
        // Where it rains often the rain ends it sooner than the wood would.
        assert!(wet_wood < dry_wood);
        // And never longer than the longest that is looked for from afar.
        assert!(wood_longest <= LONGEST);
    }

    #[test]
    fn a_fire_runs_by_the_clock() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let level = planet.burn_level();
        let (square, burn) = (0..40_000u32)
            .find_map(|k| {
                let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / 40_000.0;
                let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
                let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
                if planet.unwatered(to, 400.0).value < 5.0 {
                    return None;
                }
                let square = PatchId::containing(to, level);
                let burn = planet.burn_in(square).filter(|b| b.reach[0] > 300.0)?;
                Some((square, burn))
            })
            .expect("a burn");
        let hours = burn.lasts * YEAR / 3600.0;
        println!(
            "a fire that began {:.1} years ago ran {:.0} m before the wind in {hours:.1} hours",
            -burn.began, burn.reach[0]
        );
        assert!((0.05..24.0 * (LONGEST + 1.0)).contains(&hours));
        assert!(burn.share == 1.0 && burn.since > 0.0);
        let along = |part: f64| {
            (burn.at + burn.before() * (part * f64::from(burn.reach[0]) / planet.radius))
                .normalize()
        };
        // Just before it began: not this fire.
        planet.set_years(burn.began - 1.0e-6);
        assert!(planet.burn_in(square).is_none_or(|b| b.began < burn.began));
        // Half way through: the near half is burnt, the far half is not yet.
        planet.set_years(burn.began + 0.5 * burn.lasts);
        let now = planet.burn_in(square).expect("it burns");
        assert!((now.share - 0.5).abs() < 1.0e-3 && now.since < 1.0e-3);
        assert!(now.over(along(0.2), planet.radius).is_some());
        assert!(now.over(along(0.85), planet.radius).is_none());
        // While it burns it is found from afar too, and is the same fire;
        // and not before it began, nor after it has burnt out.
        let here = along(0.5);
        let afar = |planet: &Planet| {
            (planet.burning_near(here, 100_000.0).iter())
                .any(|b| b.began == burn.began && b.at == burn.at)
        };
        let clock = std::time::Instant::now();
        assert!(afar(&planet));
        println!(
            "found from afar within 100 km in {:.1} ms",
            clock.elapsed().as_secs_f64() * 1e3
        );
        planet.set_years(burn.began - 1.0e-6);
        assert!(!afar(&planet));
        planet.set_years(burn.began + 2.0 * burn.lasts);
        assert!(!afar(&planet));
        planet.set_years(burn.began + 0.5 * burn.lasts);
        // (Nothing of it is laid down while it burns.)
        assert!(planet.burnt(along(0.2)).is_some());
        // Burnt out: all of it; and it grows old.
        planet.set_years(burn.began + 2.0 * burn.lasts);
        let out = planet.burn_in(square).expect("it has burnt");
        assert!(out.share == 1.0 && out.over(along(0.6), planet.radius).is_some());
        planet.set_years(burn.began + 0.5 * LIFETIME);
        let old = planet.burn_in(square).expect("it is still told");
        assert!(old.began > burn.began || (old.since - 0.5).abs() < 1.0e-6);
        // A lifetime on, it is told no more.
        planet.set_years(burn.began + LIFETIME + 1.0);
        assert!(planet.burn_in(square).is_none_or(|b| b.began > burn.began));
    }
}
