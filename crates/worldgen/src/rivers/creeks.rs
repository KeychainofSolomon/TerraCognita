//! Creeks: the small water that runs to the rivers.
//!
//! A world has far too many to lay them all. They are laid where one comes
//! near, always the same ones: from a river's bank each climbs the valley's
//! side, step by step through the lowest ground before it, and on the way
//! it forks. Seen from its spring: small ones meet and make a greater one,
//! and that runs into the river.

use super::lakes::FINE;
use super::{Country, Curve, Rivers, cell_of, lot};
use crate::cube::PatchId;
use crate::field::Field;
use crate::noise::gradient;
use crate::seed::{Subsystem, derive};
use crate::terrain::Planet;
use glam::DVec3;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Metres between points of ground from which creeks are not shown.
pub(super) const SEEN: f64 = 40.0;
/// Metres to either side within which a creek can change the ground.
pub(super) const REACH: f64 = 160.0;
/// Metres that a creek climbs between two of its places.
const STEP: f64 = 330.0;
/// Metres within which the whole of a creek lies, from where it ends.
const WHOLE: f64 = 3400.0;

/// The creeks that have been asked for so far.
#[derive(Default)]
pub(super) struct Creeks {
    /// By the knot that they run into.
    laid: RwLock<HashMap<u32, Arc<Vec<Curve>>>>,
    /// By the cell that they pass.
    near: RwLock<HashMap<u32, Arc<Vec<Curve>>>>,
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
        if about.is_empty() {
            return None;
        }
        let id = PatchId::containing(direction, FINE);
        let cell = cell_of(id);
        let kept = &self.creeks.near;
        if let Some(own) = kept.read().expect("no panic with it").get(&cell) {
            return Some(own.clone());
        }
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
        let own = Arc::new(own);
        kept.write()
            .expect("no panic with it")
            .insert(cell, own.clone());
        Some(own)
    }

    /// The creeks that run into a river at one of its knots.
    pub(super) fn creeks_of(&self, planet: &Planet, k: u32) -> Arc<Vec<Curve>> {
        let kept = &self.creeks.laid;
        if let Some(own) = kept.read().expect("no panic with it").get(&k) {
            return own.clone();
        }
        let own = Arc::new(self.climb(planet, k));
        kept.write()
            .expect("no panic with it")
            .insert(k, own.clone());
        own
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
        self.up_from(planet, &mut places, 0, way, 9, k, 1 + 16 * hand);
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
        let land = Country {
            mud: 0.0,
            laid: 0.0,
            ..knot.here
        };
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
        k: u32,
        branch: u64,
    ) {
        let ground = |d: DVec3| planet.with_rivers_only(d, 120.0);
        let of = |n: u64| {
            lot(
                self.seed ^ 0x5eed_c4ee,
                u64::from(k) * 64 + 7 + branch * 97 + n,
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
                let dry = self.knots[k as usize].here.dry;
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
                    k,
                    branch + branch % 16,
                );
                let on = way * (0.3 * turn).cos() - side * ((0.3 * turn).sin() * hand);
                self.up_from(
                    planet,
                    places,
                    last,
                    on,
                    steps - step - 1,
                    k,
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
