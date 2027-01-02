//! A great bird in the open air: the male over the ground about a lair, whoever comes
//! onto it unasked, and she herself when she drives one off it. Who chases whom is
//! in `rivals.rs`; how one flies then is here.
//!
//! The owner's rule: "adult rocs dont share lairs. but when an egg's been laid the
//! male is tolerated to territorially patrol the skies for some 5 km around." So
//! he has no place in it: he comes from beyond, rounds the lair by day at no even
//! distance, goes to see who walks there, and flies off over the edge of his
//! ground when night or a gale comes, or when his time there is over.
//!
//! **How it goes.** One flies from knot to knot, and is at each the same time after
//! the last: the further apart they lie, the faster. Where the next one lies is
//! steered: along a ring whose width comes and goes, after another or away from it,
//! and no sharper than one can turn. How high it lies follows from the land of two
//! kilometres ahead, so that one begins to climb before the mountain and not at it.
//! How fast one goes is what the planet's pull asks of weight and wings
//! (`beast/flight.rs`), and half as fast again in a chase.

use super::{lot, ways};
use crate::terrain::Planet;
use glam::{DVec2, DVec3, Vec3};
use std::collections::VecDeque;
use std::f64::consts::{PI, TAU};

/// Metres about the lair that he keeps to, and where he is out of sight of it.
pub const GROUND: f64 = 5000.0;
const AWAY: f64 = 7200.0;
/// Metres from knot to knot, and how many of them are looked ahead.
const STEP: f64 = 60.0;
const AHEAD: usize = 36;
/// The same for who is chased and, at most, for who chases.
const FLEES: f64 = 82.0;
const HUNTS: f64 = 96.0;
/// Metres that the one behind keeps from the other, and that it keeps above it.
const BEHIND: f64 = 42.0;
const ABOVE: f64 = 16.0;

/// Where somebody is and is about to be: knots from a foot, evenly in time.
#[derive(Clone, Debug)]
pub(super) struct Track {
    foot: DVec3,
    began: f64,
    each: f64,
    line: Vec<Vec3>,
}

impl Track {
    /// Where it is at a time, from the planet's middle; straight on after its last
    /// knot.
    pub fn at(&self, t: f64) -> DVec3 {
        let last = self.line.len() - 1;
        let f = ((t - self.began) / self.each).max(0.0);
        let k = (f as usize).min(last - 1);
        let at = self.line[k] + (self.line[k + 1] - self.line[k]) * (f - k as f64) as f32;
        self.foot + at.as_dvec3()
    }
}

/// What it is about.
pub(super) enum Aim<'a> {
    /// Along a ring so wide at its least and by so much wider at its most; or to
    /// see who stands there.
    Rounds(f64, f64, Option<DVec3>),
    /// Off, over the edge of the ground.
    Leaves,
    Hunts(&'a Track),
    /// From somebody, and out of the ground about a lair.
    Flees(&'a Track, DVec3),
    /// Back to before the lair, as high as this lies.
    Home(Vec3),
}

impl Aim<'_> {
    /// Whether what it will do hangs on what goes on, and is thought over anew.
    fn stirs(&self) -> bool {
        matches!(self, Self::Hunts(_) | Self::Flees(..) | Self::Home(_))
    }
}

#[derive(Clone, Copy, Debug)]
struct Place {
    /// Metres east and north of the lair; which way it heads; metres to the next.
    at: DVec2,
    heads: f64,
    pace: f64,
}

#[derive(Clone, Debug)]
pub(super) struct Patrol {
    seed: u64,
    /// When it was at the first of the knots that are kept; seconds from each to
    /// the next.
    began: f64,
    each: f64,
    /// From the nest's foot.
    knots: VecDeque<Vec3>,
    /// The last of them, and what lies before it, with how high the land is there.
    last: Place,
    next: VecDeque<(Place, f64)>,
    high: f64,
    steps: u64,
    stirred: bool,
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
    /// `here`: it is about already; or else it comes from beyond the ground.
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
            last: Place {
                at: DVec2::from_angle(turn) * far,
                heads: turn + if here { 0.5 * PI } else { PI },
                pace: STEP,
            },
            next: VecDeque::new(),
            high: f64::MIN,
            steps: 0,
            stirred: false,
        };
        while it.knots.len() < 4 {
            it.step(planet, foot, &Aim::Rounds(1100.0, 3800.0, None));
        }
        // (The first knot is only for how it goes through the second.)
        it.began = now - it.each;
        it
    }

    /// One that flies already, along a way known for a while yet.
    pub fn taking(
        planet: &Planet,
        foot: DVec3,
        seed: u64,
        now: f64,
        speed: f64,
        way: impl Fn(f64) -> Vec3,
    ) -> Self {
        let each = STEP / speed;
        let knots: VecDeque<Vec3> = (-1..3).map(|n| way(now + f64::from(n) * each)).collect();
        let flat = |k: usize| flat(planet, foot, foot + knots[k].as_dvec3());
        let (a, b) = (flat(2), flat(3));
        Self {
            seed,
            began: now - each,
            each,
            last: Place {
                at: b,
                heads: (b - a).to_angle(),
                pace: STEP,
            },
            high: (foot + knots[3].as_dvec3()).length() - planet.radius,
            knots,
            next: VecDeque::new(),
            steps: 0,
            stirred: false,
        }
    }

    /// When it is at the last of its knots.
    fn until(&self) -> f64 {
        self.began + self.each * (self.knots.len() as f64 - 1.0)
    }

    /// One knot more.
    fn step(&mut self, planet: &Planet, foot: DVec3, aim: &Aim) {
        let stirs = aim.stirs();
        if stirs || self.stirred {
            self.next.clear();
        }
        self.stirred = stirs;
        while self.next.len() <= AHEAD {
            let from = self.next.back().map_or(self.last, |n| n.0);
            let to = self.steers(planet, foot, from, aim);
            // (What is far off and soon thought over again, every third place only.)
            let n = self.next.len();
            let land = match self.next.back() {
                Some((_, land)) if stirs && n > 8 && !n.is_multiple_of(3) => *land,
                _ => planet.height(over(planet, foot, to.at), 12.0).value,
            };
            self.next.push_back((to, land.max(0.0)));
        }
        // As high over what is there as it likes to be, and over what comes, less
        // what it can climb until then; and no lower than where it wants to be.
        let (likes, least) = match aim {
            Aim::Hunts(other) => {
                let t = self.until() + self.each;
                (70.0, other.at(t).length() - planet.radius + ABOVE)
            }
            Aim::Flees(..) => (80.0, f64::MIN),
            Aim::Home(middle) => {
                let high = (foot + middle.as_dvec3()).length() - planet.radius;
                (65.0, high)
            }
            _ => (
                120.0 + 190.0 * drifts(self.seed, 3, self.steps as f64 / 28.0),
                f64::MIN,
            ),
        };
        let mut gone = 0.0;
        let mut wants = least;
        for (place, land) in &self.next {
            wants = wants.max(land + likes - 0.22 * gone);
            gone += place.pace;
        }
        let (to, land) = self.next.pop_front().expect("looked ahead");
        self.high = if self.high == f64::MIN {
            wants
        } else {
            wants
                .clamp(self.high - 0.16 * to.pace, self.high + 0.28 * to.pace)
                .max(land + 60.0)
        };
        let at = over(planet, foot, to.at) * (planet.radius + self.high) - foot;
        self.knots.push_back(at.as_vec3());
        self.last = to;
        self.steps += 1;
    }

    /// Turns as far as it can towards where it wants to go, and goes on.
    fn steers(&self, planet: &Planet, foot: DVec3, from: Place, aim: &Aim) -> Place {
        let n = self.next.len() as f64 + 1.0;
        let t = self.steps as f64 + n;
        let when = self.until() + n * self.each;
        // Along a ring; and the further off it, the more straight to it.
        let along = |middle: DVec2, ring: f64| {
            let round = if drifts(self.seed, 2, t / 320.0) < 0.5 {
                1.0
            } else {
                -1.0
            };
            let off = from.at - middle;
            let in_or_out = ((off.length() - ring) / (0.5 * ring).min(700.0)).atan();
            off.to_angle() + round * (0.5 * PI + in_or_out)
        };
        // Which way, how far to the next, and by how much it can turn for each metre.
        let (wants, pace, bends) = match aim {
            Aim::Rounds(_, _, Some(eye)) => (along(flat(planet, foot, *eye), 300.0), STEP, 0.0035),
            Aim::Rounds(least, more, None) => {
                let ring = least + more * drifts(self.seed, 1, t / 68.0);
                (along(DVec2::ZERO, ring), STEP, 0.0022)
            }
            Aim::Leaves => (from.at.to_angle(), STEP, 0.0022),
            Aim::Home(middle) => {
                let middle = flat(planet, foot, foot + middle.as_dvec3());
                (along(middle, 260.0), STEP, 0.0042)
            }
            Aim::Hunts(other) => {
                // To where the other will be by then, and a little behind that.
                let [a, b] = [when - 0.5, when].map(|t| flat(planet, foot, other.at(t)));
                let to = b - (b - a).normalize_or_zero() * BEHIND - from.at;
                (to.to_angle(), to.length().clamp(0.7 * STEP, HUNTS), 0.0055)
            }
            Aim::Flees(other, lair) => {
                let off = from.at - flat(planet, foot, other.at(when));
                let out = from.at - flat(planet, foot, *lair);
                let way = off.normalize_or_zero() + out.normalize_or_zero();
                // It does not make it easy.
                let swerves = 0.9 * (drifts(self.seed, 5, t / 4.0) - 0.5);
                (way.to_angle() + swerves, FLEES, 0.0050)
            }
        };
        let pace = pace.clamp(from.pace - 7.0, from.pace + 7.0);
        let off = (wants - from.heads + PI).rem_euclid(TAU) - PI;
        let most = bends * pace;
        let strays = 0.05 * (drifts(self.seed, 4, t / 10.0) - 0.5);
        let mut heads = from.heads + off.clamp(-most, most) + strays;
        // Not at a mountain that it cannot climb before it is there: round it, by
        // whichever side is lower. (What is further on is thought over again.)
        if n < 6.0 && self.high > f64::MIN {
            let lacks = |heads: f64| {
                [160.0, 330.0, 520.0].into_iter().fold(0.0f64, |lacks, on| {
                    let at = over(planet, foot, from.at + DVec2::from_angle(heads) * on);
                    let climbs = self.high + 0.22 * (on + (n - 1.0) * pace);
                    lacks.max(planet.height(at, 12.0).value + 70.0 - climbs)
                })
            };
            let short = lacks(heads);
            if short > 0.0 {
                heads = [from.heads - most, from.heads + most]
                    .map(|heads| (lacks(heads), heads))
                    .into_iter()
                    .fold((short, heads), |a, b| if b.0 < a.0 { b } else { a })
                    .1;
            }
        }
        Place {
            at: from.at + DVec2::from_angle(heads) * pace,
            heads,
            pace,
        }
    }

    /// Everything up to a moment.
    pub fn live(&mut self, planet: &Planet, foot: DVec3, now: f64, aim: &Aim) {
        // (Two knots behind it and two before it are asked for.)
        while (now - self.began) / self.each >= self.knots.len() as f64 - 3.0 {
            self.step(planet, foot, aim);
        }
        while (now - self.began) / self.each >= 3.0 {
            self.knots.pop_front();
            self.began += self.each;
        }
    }

    /// Whether it has left the ground about the lair behind.
    pub fn gone(&self) -> bool {
        self.last.at.length() > AWAY
    }

    /// Whether it goes no faster than it does on its rounds.
    pub fn eased(&self) -> bool {
        self.last.pace < STEP + 1.0 && self.last.pace > STEP - 1.0
    }

    /// Where it is, from the nest's foot.
    pub fn place(&self, now: f64) -> Vec3 {
        let f = ((now - self.began) / self.each).clamp(0.0, self.knots.len() as f64 - 1.001);
        let k = f as usize;
        let t = (f - k as f64) as f32;
        let last = self.knots.len() - 1;
        let of = |n: usize| self.knots[n.min(last)];
        let b = of(k);
        let c = of(k + 1);
        let a = if k == 0 { b * 2.0 - c } else { of(k - 1) };
        let d = if k + 2 > last { c * 2.0 - b } else { of(k + 2) };
        0.5 * (2.0 * b
            + (c - a) * t
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
            + (3.0 * b - a - 3.0 * c + d) * t * t * t)
    }

    pub fn track(&self, foot: DVec3) -> Track {
        Track {
            foot,
            began: self.began,
            each: self.each,
            line: self.knots.iter().copied().collect(),
        }
    }
}

/// The way to a place so many metres east and north of another.
fn over(planet: &Planet, foot: DVec3, p: DVec2) -> DVec3 {
    let up = foot.normalize();
    let (east, north) = ways(up);
    (up + (east * p.x + north * p.y) / planet.radius).normalize()
}

/// The reverse: how many metres east and north of it a place is.
fn flat(planet: &Planet, foot: DVec3, at: DVec3) -> DVec2 {
    let up = foot.normalize();
    let (east, north) = ways(up);
    let to = at.normalize();
    let to = to / to.dot(up).max(0.1) * planet.radius;
    DVec2::new(to.dot(east), to.dot(north))
}
