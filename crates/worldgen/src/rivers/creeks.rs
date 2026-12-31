//! Creeks: the small water that runs to the rivers.
//!
//! A world has far too many to lay them all. They are laid where one comes
//! near, always the same ones: from a river's bank each climbs the valley's
//! side, step by step through the lowest ground before it, and on the way
//! it forks. Seen from its spring: small ones meet and make a greater one,
//! and that runs into the river.
//!
//! **Brooks** are creeks that run to no river. Rivers are laid on a coarse
//! net, and the land between has water of its own: a brook that comes down
//! to the sea by itself, and in dry country and on limestone one that runs
//! down into a hollow and sinks away there. Each square of some three
//! kilometres has one at the most, laid as a creek is, from its end up to
//! its springs. Where one begins, there is a spring.

use super::handy::Handy;
use super::lakes::FINE;
use super::{Country, Curve, Rivers, cell_of, lot};
use crate::cube::PatchId;
use crate::field::Field;
use crate::noise::gradient;
use crate::seed::{Subsystem, derive};
use crate::terrain::Planet;
use glam::DVec3;
use std::sync::Arc;

/// Metres between points of ground from which creeks are not shown.
pub(super) const SEEN: f64 = 40.0;
/// Metres to either side within which a creek can change the ground.
pub(super) const REACH: f64 = 160.0;
/// Metres that a creek climbs between two of its places.
const STEP: f64 = 330.0;
/// Metres within which the whole of a creek lies, from where it ends.
const WHOLE: f64 = 3400.0;
/// Metres to the side of the squares that have one brook at the most: as far
/// as one reaches, so that the nine squares about a place hold all that can
/// come to it.
const BROOKS: f64 = WHOLE;

thread_local! {
    /// Set while ground is asked for with rivers only: then no brook is
    /// looked for, or laying one would ask for itself.
    static ONLY_RIVERS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Does something with no brooks in the ground.
pub(crate) fn only_rivers<T>(work: impl FnOnce() -> T) -> T {
    let before = ONLY_RIVERS.replace(true);
    let made = work();
    ONLY_RIVERS.set(before);
    made
}

/// The creeks that have been asked for so far.
pub(super) struct Creeks {
    /// By the knot that they run into.
    laid: Handy<u32, Vec<Curve>>,
    /// By the cell that they pass.
    near: Handy<u32, Vec<Curve>>,
    /// Brooks: by their square, and by the cell that they pass.
    brooks: Handy<(u8, u32, u32), Vec<Curve>>,
    by_brooks: Handy<u32, Vec<Curve>>,
}

impl Default for Creeks {
    fn default() -> Self {
        Self {
            laid: Handy::of(4_000),
            near: Handy::of(3_000),
            brooks: Handy::of(4_000),
            by_brooks: Handy::of(3_000),
        }
    }
}

/// How much water a creek carries when it runs full, in cubic metres a
/// second, with so many metres of it above: the land that it drains goes
/// with its length (Hack, 1957), and the water with the land.
fn carries(above: f64) -> f64 {
    let land = ((above + 700.0) / 1000.0 / 1.4).powf(1.0 / 0.6);
    0.9 * land.powf(0.75)
}

impl Rivers {
    /// The creeks that may pass a direction.
    pub(super) fn creeks_near(&self, planet: &Planet, direction: DVec3) -> Option<Arc<Vec<Curve>>> {
        let about = self.about(direction);
        if about.is_empty() && !self.brook_reach(planet, direction) {
            return None;
        }
        let id = PatchId::containing(direction, FINE);
        let cell = cell_of(id);
        Some(
            self.creeks
                .near
                .get_or(cell, || self.find_creeks(planet, id, about)),
        )
    }

    fn find_creeks(&self, planet: &Planet, id: PatchId, about: &[u32]) -> Vec<Curve> {
        let middle = id.direction(1, 1, 2);
        let wide = std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << FINE);
        let mut own = Vec::new();
        for &k in about {
            let end = self.knots[k as usize].at;
            if end.distance(middle) * self.radius > WHOLE + 3.0 * wide {
                continue;
            }
            for curve in self.creeks_of(planet, k).iter() {
                let from = curve.0[1].distance(middle) * self.radius;
                if from < wide + 0.6 * STEP + REACH + 60.0 {
                    own.push(*curve);
                }
            }
        }
        own.extend(self.brooks_by(planet, id).iter());
        own
    }

    /// Whether a brook may change the ground at a place.
    pub fn brook_reach(&self, planet: &Planet, direction: DVec3) -> bool {
        !ONLY_RIVERS.get()
            && !self
                .brooks_by(planet, PatchId::containing(direction, FINE))
                .is_empty()
    }

    /// The brooks that may pass a cell.
    pub(super) fn brooks_by(&self, planet: &Planet, id: PatchId) -> Arc<Vec<Curve>> {
        self.creeks.by_brooks.get_or(cell_of(id), || {
            let middle = id.direction(1, 1, 2);
            let wide = std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << FINE);
            let level = (std::f64::consts::FRAC_PI_2 * self.radius / BROOKS)
                .log2()
                .ceil() as u8;
            let side = std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << level);
            let east = middle.any_orthonormal_vector();
            let north = middle.cross(east);
            let mut seen = Vec::new();
            let mut own = Vec::new();
            for k in 0..25 {
                let (i, j) = (f64::from(k % 5) - 2.0, f64::from(k / 5) - 2.0);
                let to = (middle + (east * i + north * j) * (0.7 * side / self.radius)).normalize();
                let square = PatchId::containing(to, level);
                if seen.contains(&square) {
                    continue;
                }
                seen.push(square);
                for curve in self.brook_in(planet, square).iter() {
                    let from = curve.0[1].distance(middle) * self.radius;
                    if from < wide + 0.6 * STEP + REACH + 60.0 {
                        own.push(*curve);
                    }
                }
            }
            own
        })
    }

    /// The brook of a square, if it has one.
    fn brook_in(&self, planet: &Planet, square: PatchId) -> Arc<Vec<Curve>> {
        let key = (square.face as u8, square.x, square.y);
        let number = 1 << 40 | (key.0 as u64) << 36 | u64::from(key.1) << 18 | u64::from(key.2);
        // (Half of them are done with here.)
        if lot(self.seed ^ 0xb400_c5ee, number) < 0.5 {
            return Arc::new(Vec::new());
        }
        self.creeks
            .brooks
            .get_or(key, || self.lay_brook(planet, square, number))
    }

    fn lay_brook(&self, planet: &Planet, square: PatchId, number: u64) -> Vec<Curve> {
        let of = |n: u64| lot(self.seed ^ 0xb400_c5ee, number.wrapping_mul(64) + 1 + n);
        let ground = |d: DVec3| planet.with_rivers_only(d, 120.0);
        // Some places of the square, away from every river.
        let places: Vec<(DVec3, f64)> = (0..6u64)
            .map(|k| {
                let part = |n: u64| (8.0 + 48.0 * of(10 + 2 * k + n)) as u32;
                square.direction(part(0), part(1), 64)
            })
            .filter(|d| {
                // (A brook is what runs where no river does.)
                let far = |k: &u32| self.knots[*k as usize].at.normalize().distance(*d);
                self.lake_at(*d).is_none()
                    && self.about(*d).iter().all(|k| far(k) * self.radius > 2500.0)
            })
            .map(|d| (d, ground(d)))
            .collect();
        let land = places.iter().filter(|p| p.1 > 2.0);
        let Some(lowest) = land.clone().min_by(|a, b| a.1.total_cmp(&b.1)) else {
            return Vec::new();
        };
        let rain = f64::from(planet.climate(lowest.0, lowest.1 as f32).rain);
        let dry = 1.0 - crate::plates::smooth(0.20, 0.60, rain);
        // Where it is dry most of them carry no water.
        if of(0) > 0.85 - 0.75 * dry {
            return Vec::new();
        }
        let sea = places.iter().find(|p| p.1 < 0.0);
        let (mouth, level) = if let Some(sea) = sea {
            // Down to the sea: its mouth is where the land between meets it.
            let (mut wet, mut shore) = (sea.0, lowest.0);
            for _ in 0..14 {
                let half = (wet + shore).normalize();
                if ground(half) > 0.6 {
                    shore = half;
                } else {
                    wet = half;
                }
            }
            (shore, 0.2)
        } else {
            // No sea near: only where the ground drinks it. Limestone does,
            // and dry country, where it runs out into its own gravel.
            let lime =
                planet.beds(lowest.0, 120.0).at(lowest.1).kind == crate::rock::Kind::Limestone;
            if !lime && rain > 0.42 {
                return Vec::new();
            }
            (lowest.0, lowest.1 - 0.6)
        };
        // Up from there, the way the land rises.
        let rises = planet.unwatered(mouth, 120.0).slope;
        let way = (rises - mouth * rises.dot(mouth)).normalize_or_zero();
        if way == DVec3::ZERO {
            return Vec::new();
        }
        let mut places = vec![Place {
            at: mouth,
            level,
            down: 0,
            above: 0.0,
        }];
        self.up_from(planet, &mut places, 0, way, 9, (number, dry), 1);
        let country = Country {
            dry,
            hard: 0.5,
            ..Country::default()
        };
        self.curves_of(places, country)
    }

    /// The creeks that run into a river at one of its knots.
    pub(super) fn creeks_of(&self, planet: &Planet, k: u32) -> Arc<Vec<Curve>> {
        self.creeks.laid.get_or(k, || self.climb(planet, k))
    }

    fn climb(&self, planet: &Planet, k: u32) -> Vec<Curve> {
        let mut all = self.climb_on(planet, k, 0);
        all.extend(self.climb_on(planet, k, 1));
        all
    }

    /// The one on either side.
    fn climb_on(&self, planet: &Planet, k: u32, hand: u64) -> Vec<Curve> {
        let knot = self.knots[k as usize];
        let of = |n: u64| lot(self.seed ^ 0x5eed_c4ee, u64::from(k) * 64 + n + 4 * hand);
        // Where it is dry most of them carry no water.
        if knot.lake
            || knot.down == k
            || knot.up == k
            || knot.level < 2.0
            || of(0) > 0.85 - 0.75 * knot.here.dry
        {
            return Vec::new();
        }
        let start = self.unbent(knot.at.normalize());
        let run = self.knots[knot.down as usize].at - knot.at;
        let across = start.cross(run).normalize_or_zero();
        let side = if hand == 0 { across } else { -across };
        // They meet the river leaning a little downstream.
        let way = (side - run.normalize_or_zero() * (0.25 + 0.5 * of(2))).normalize_or_zero();
        let mut places = vec![Place {
            at: start,
            level: knot.level,
            down: 0,
            above: 0.0,
        }];
        self.up_from(
            planet,
            &mut places,
            0,
            way,
            9,
            (u64::from(k), knot.here.dry),
            1 + 16 * hand,
        );
        let land = Country {
            mud: 0.0,
            laid: 0.0,
            ..knot.here
        };
        self.curves_of(places, land)
    }

    /// The stretches of a creek, from its places.
    fn curves_of(&self, mut places: Vec<Place>, land: Country) -> Vec<Curve> {
        if places.len() < 4 {
            return Vec::new();
        }
        // How much creek there is above each place: from the ends down.
        for i in (1..places.len()).rev() {
            let down = places[i].down;
            let far = places[i].at.distance(places[down].at) * self.radius;
            places[down].above += places[i].above + far;
        }
        // The one above each that goes on: the longer.
        let mut up = vec![usize::MAX; places.len()];
        for i in 1..places.len() {
            let down = places[i].down;
            if up[down] == usize::MAX || places[up[down]].above < places[i].above {
                up[down] = i;
            }
        }
        let half = |a: &Place, b: &Place| ((a.at + b.at) * 0.5, 0.5 * (a.level + b.level));
        (1..places.len())
            .map(|i| {
                let (own, down) = (&places[i], &places[places[i].down]);
                let (a, la) = match up[i] {
                    usize::MAX => (own.at, own.level),
                    up => half(&places[up], own),
                };
                let (b, lb) = if places[i].down == 0 {
                    (down.at, down.level)
                } else if up[places[i].down] == i {
                    half(own, down)
                } else {
                    // Into the middle of the greater one, a little below.
                    let below = &places[down.down];
                    let (q, lq) = half(down, below);
                    ((down.at + q) * 0.5, 0.5 * (down.level + lq))
                };
                Curve(
                    [a, own.at, b],
                    [la, own.level.min(la), lb.min(own.level).min(la)],
                    carries(own.above),
                    [land; 2],
                    None,
                    None,
                )
            })
            .collect()
    }

    /// Goes on uphill from the last place, and forks on the way.
    #[allow(clippy::too_many_arguments)]
    fn up_from(
        &self,
        planet: &Planet,
        places: &mut Vec<Place>,
        from: usize,
        mut way: DVec3,
        steps: u64,
        // Its own number, and how dry its country is.
        whose: (u64, f64),
        branch: u64,
    ) {
        let ground = |d: DVec3| planet.with_rivers_only(d, 120.0);
        let of = |n: u64| {
            lot(
                self.seed ^ 0x5eed_c4ee,
                whose.0.wrapping_mul(64) + 7 + branch * 97 + n,
            )
        };
        let forks = 2 + (of(40) * 3.0) as u64;
        let mut last = from;
        for step in 0..steps {
            let at = places[last].at;
            let level = places[last].level;
            let side = at.cross(way).normalize_or_zero();
            let far = STEP * (0.8 + 0.4 * of(step)) / self.radius;
            let tries = [-0.75f64, -0.38, 0.0, 0.38, 0.75].map(|turn| {
                let turn = turn + 0.25 * (of(step + 20) - 0.5);
                let to = way * turn.cos() + side * turn.sin();
                let d = (at + to * far).normalize();
                (ground(d), d, to)
            });
            // The lowest before it, but not down on the other side.
            let Some(best) = tries
                .into_iter()
                .filter(|t| t.0 > level + 0.8)
                .min_by(|a, b| a.0.total_cmp(&b.0))
            else {
                return;
            };
            let between = ground((at + best.1).normalize());
            if between < level + 0.6 {
                return;
            }
            // Never over the ground, here or half way.
            let own = (best.0 - 0.7).min(2.0 * (between - 0.5) - level);
            if own < level + 0.05 || (places[0].at.distance(best.1) * self.radius) > WHOLE - 200.0 {
                return;
            }
            places.push(Place {
                at: best.1,
                level: own,
                down: last,
                above: 0.0,
            });
            way = (best.2 - best.1 * best.2.dot(best.1)).normalize_or_zero();
            last = places.len() - 1;
            if step == forks && branch % 16 < 8 && steps > 3 {
                // Two of like size part at some seventy degrees where it is
                // wet, at some forty-five where it is dry.
                let dry = whose.1;
                let turn = (72.0 - 27.0 * dry).to_radians() * (0.8 + 0.4 * of(41));
                let hand = if of(42) < 0.5 { 1.0 } else { -1.0 };
                let side = best.1.cross(way).normalize_or_zero();
                let off = way * (0.7 * turn).cos() + side * ((0.7 * turn).sin() * hand);
                self.up_from(
                    planet,
                    places,
                    last,
                    off,
                    steps - step - 2,
                    whose,
                    branch + branch % 16,
                );
                let on = way * (0.3 * turn).cos() - side * ((0.3 * turn).sin() * hand);
                self.up_from(
                    planet,
                    places,
                    last,
                    on,
                    steps - step - 1,
                    whose,
                    branch + branch % 16 + 1,
                );
                return;
            }
        }
    }

    /// A creek's own small windings (see [`Rivers::bent`]).
    pub(super) fn bent_small(&self, direction: DVec3) -> (DVec3, [DVec3; 3]) {
        self.bent_by(direction, &[(230.0, 26.0), (70.0, 9.0), (22.0, 2.0)], 32)
    }
}

/// A place on a creek, told from the river up.
#[derive(Clone, Copy)]
struct Place {
    at: DVec3,
    level: f64,
    /// The one below it.
    down: usize,
    /// Metres of creek above it, all its forks together.
    above: f64,
}

/// Lets a thing of noise be asked for in metres.
pub(super) fn mottled(radius: f64, seed: u64, direction: DVec3, long: f64, which: u64) -> Field {
    let often = radius / long;
    let mut f = gradient(
        direction * often,
        derive(seed, Subsystem::Rivers, 1 << 59 | which),
    );
    f.slope *= often;
    f
}
