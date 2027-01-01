//! The male of the great bird, over the ground about a lair.
//!
//! The owner's rule: "adult rocs dont share lairs. but when an egg's been laid the
//! male is tolerated to territorially patrol the skies for some 5 km around." So
//! he has no place in it: he comes from beyond, rounds the lair by day at no even
//! distance, goes to see who walks there, and flies off over the edge of his
//! ground when night or a gale comes, or when the egg is no more.
//!
//! **How it goes.** He flies from knot to knot, each so far from the last that he
//! is there after the same time. Where the next one lies is steered: along a ring
//! whose width comes and goes, and no sharper than he can turn. How high it lies
//! follows from the land of two kilometres ahead, so that he begins to climb before
//! the mountain and not at it. How fast he goes is what the planet's pull asks of his
//! weight and his wings (`beast/flight.rs`).

use super::{lot, ways};
use crate::terrain::Planet;
use glam::{DVec2, DVec3, Vec3};
use std::collections::VecDeque;
use std::f64::consts::{PI, TAU};

/// Metres about the lair that he keeps to, and where he is out of sight of it.
pub const GROUND: f64 = 5000.0;
const AWAY: f64 = 7200.0;
/// Metres from knot to knot, and how many of them he looks ahead.
const STEP: f64 = 120.0;
const AHEAD: usize = 18;

#[derive(Clone, Debug)]
pub(super) struct Patrol {
    seed: u64,
    /// When he was at the first of the knots that are kept; seconds from each to
    /// the next.
    began: f64,
    each: f64,
    /// From the nest's foot.
    knots: VecDeque<Vec3>,
    /// What lies before the last of them: metres east and north of the lair, and
    /// how high the land is there.
    next: VecDeque<(DVec2, f64)>,
    at: DVec2,
    heads: f64,
    high: f64,
    steps: u64,
    pub leaves: bool,
}

/// From 0 to 1, and slowly from one to another.
fn drifts(seed: u64, k: u64, t: f64) -> f64 {
    let n = t.floor();
    let f = t - n;
    let of = |n: f64| lot(seed ^ k << 50, n as i64 as u64);
    let s = f * f * (3.0 - 2.0 * f);
    of(n) * (1.0 - s) + of(n + 1.0) * s
}

impl Patrol {
    /// `here`: he is about already; or else he comes from beyond his ground.
    pub fn new(planet: &Planet, foot: DVec3, seed: u64, now: f64, speed: f64, here: bool) -> Self {
        let own = seed ^ (now as i64 as u64) << 8;
        let far = if here {
            1200.0 + 2800.0 * lot(own, 1)
        } else {
            0.95 * AWAY
        };
        let turn = TAU * lot(own, 2);
        let mut it = Self {
            seed,
            began: now,
            each: STEP / speed,
            knots: VecDeque::new(),
            next: VecDeque::new(),
            at: DVec2::from_angle(turn) * far,
            heads: turn + if here { 0.5 * PI } else { PI },
            high: f64::MIN,
            steps: 0,
            leaves: false,
        };
        while it.knots.len() < 4 {
            it.step(planet, foot, None);
        }
        // (The first knot is only for how he goes through the second.)
        it.began = now - it.each;
        it
    }

    /// One knot more.
    fn step(&mut self, planet: &Planet, foot: DVec3, who: Option<DVec2>) {
        while self.next.len() <= AHEAD {
            self.steers(who);
            let land = |p: DVec2| planet.height(over(planet, foot, p), 12.0).value.max(0.0);
            let between = self.at - DVec2::from_angle(self.heads) * (0.5 * STEP);
            let high = land(self.at).max(land(between));
            self.next.push_back((self.at, high));
        }
        // As high over what is there as he likes to be, and over what comes, less
        // what he can climb until then.
        let likes = 120.0 + 190.0 * drifts(self.seed, 3, self.steps as f64 / 14.0);
        let wants = (self.next.iter().enumerate())
            .map(|(k, (_, land))| land + likes - 0.22 * STEP * k as f64)
            .fold(f64::MIN, f64::max);
        let (to, land) = self.next.pop_front().expect("looked ahead");
        self.high = if self.high == f64::MIN {
            wants
        } else {
            wants
                .clamp(self.high - 0.16 * STEP, self.high + 0.28 * STEP)
                .max(land + 60.0)
        };
        let at = over(planet, foot, to) * (planet.radius + self.high) - foot;
        self.knots.push_back(at.as_vec3());
        self.steps += 1;
    }

    /// Turns as far as he can towards where he wants to go, and goes on.
    fn steers(&mut self, who: Option<DVec2>) {
        let t = self.steps as f64 + self.next.len() as f64;
        let wants = if self.leaves {
            self.at.to_angle()
        } else {
            let (middle, ring) = match who {
                Some(eye) => (eye, 300.0),
                None => (
                    DVec2::ZERO,
                    1100.0 + 3800.0 * drifts(self.seed, 1, t / 34.0),
                ),
            };
            let round = if drifts(self.seed, 2, t / 160.0) < 0.5 {
                1.0
            } else {
                -1.0
            };
            let off = self.at - middle;
            // Along the ring; and the further off it, the more straight to it.
            let in_or_out = ((off.length() - ring) / (0.5 * ring).min(700.0)).atan();
            off.to_angle() + round * (0.5 * PI + in_or_out)
        };
        let off = (wants - self.heads + PI).rem_euclid(TAU) - PI;
        let most = if who.is_some() { 0.42 } else { 0.26 };
        let strays = 0.10 * (drifts(self.seed, 4, t / 5.0) - 0.5);
        self.heads += off.clamp(-most, most) + strays;
        self.at += DVec2::from_angle(self.heads) * STEP;
    }

    /// Everything up to a moment. `eye`: somebody on foot, if he goes to see who it
    /// is. Tells whether he is still about.
    pub fn live(&mut self, planet: &Planet, foot: DVec3, now: f64, eye: Option<DVec3>) -> bool {
        let who = eye.map(|eye| {
            let (east, north) = ways(foot.normalize());
            let off = (eye.normalize() - foot.normalize()) * planet.radius;
            DVec2::new(off.dot(east), off.dot(north))
        });
        // (Two knots behind him and two before him are asked for.)
        while (now - self.began) / self.each >= self.knots.len() as f64 - 4.0 {
            self.step(planet, foot, who.filter(|w| w.length() < 0.85 * GROUND));
        }
        while (now - self.began) / self.each >= 3.0 {
            self.knots.pop_front();
            self.began += self.each;
        }
        !(self.leaves && self.at.length() > AWAY)
    }

    /// Where he is, from the nest's foot.
    pub fn place(&self, now: f64) -> Vec3 {
        let f = ((now - self.began) / self.each).clamp(0.0, self.knots.len() as f64 - 1.001);
        let k = f as usize;
        let t = (f - k as f64) as f32;
        let last = self.knots.len() - 1;
        let of = |n: usize| self.knots[n.min(last)];
        let b = of(k);
        let c = of(k + 1);
        let a = if k == 0 { b * 2.0 - c } else { of(k - 1) };
        let d = of(k + 2);
        0.5 * (2.0 * b
            + (c - a) * t
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
            + (3.0 * b - a - 3.0 * c + d) * t * t * t)
    }
}

/// The way to a place so many metres east and north of another.
fn over(planet: &Planet, foot: DVec3, p: DVec2) -> DVec3 {
    let up = foot.normalize();
    let (east, north) = ways(up);
    (up + (east * p.x + north * p.y) / planet.radius).normalize()
}
