//! Those that swim together.
//!
//! Nobody leads. Each minds the seven nearest of its own that it can see:
//! off from who is too near, along with where they go, and to where they are.
//! That much makes a school. What shape it takes is by the hour, by habit,
//! and by who is after it:
//!
//! - by day it streams, longer than it is wide, all one way;
//! - some go round and round for a while (sardines do, and tarpons in a ring);
//! - when it is dark or they are drowsy it comes loose;
//! - hunted, it draws together into a ball that turns, for whoever is outside
//!   of it is the one that is eaten.
//!
//! When the hunter comes through, those before it part to both sides and
//! close again behind it. And fright runs faster than the hunter swims: who
//! starts, startles those beside it.

use super::{Mood, Sea, mix, smooth};
use crate::beast::fish::habits::Habit;
use glam::Vec3;
use std::f32::consts::TAU;

/// Whom one minds at most.
const MINDS: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Loose,
    Stream,
    Mill,
    Ball,
    /// All of them one that is large.
    Giant,
}

/// All of one breed, as they are now.
#[derive(Clone, Copy, Debug)]
pub struct School {
    pub many: usize,
    pub mid: Vec3,
    pub shape: Shape,
    /// Where it goes as a whole, in radians seen from above.
    heads: f32,
    /// Until when it stays a ball.
    balls: f32,
}

impl School {
    pub(super) const NONE: School = School {
        many: 0,
        mid: Vec3::ZERO,
        shape: Shape::Loose,
        heads: 0.0,
        balls: 0.0,
    };

    /// Half as wide as it is as a ball.
    pub fn ball(&self, long: f32) -> f32 {
        long * (0.45 + 0.44 * (self.many as f32).cbrt())
    }
}

/// What the others make one want.
pub(super) struct Pulled {
    pub way: Vec3,
    /// How fast they go, if there are any.
    pub speed: Option<f32>,
    /// How frightened the most frightened beside it is.
    pub alarm: f32,
    pub among: f32,
}

impl Sea {
    /// Looks over all schools anew.
    pub(super) fn schools(&mut self, seconds: f32) {
        let now = self.now;
        for b in 0..self.breeds.len() {
            let way = self.breeds[b].genes.way;
            let mut s = self.schools[b];
            let own = || {
                let lives = |f: &&super::Live| f.breed == b && f.swims();
                self.fish.iter().filter(lives)
            };
            s.many = own().count();
            if s.many == 0 {
                self.schools[b] = s;
                continue;
            }
            s.mid = own().map(|f| f.at).sum::<Vec3>() / s.many as f32;
            let long = self.breeds[b].genes.long;
            // Whoever is after one of them is after all of them.
            let hunted = self.fish.iter().any(|h| {
                matches!(h.mood, Mood::Hunts(k) if self.fish[k].breed == b)
                    && h.at.distance(s.mid) < 5.0 + 6.0 * long
            });
            if hunted && way.balls > 0.3 && s.many > 5 {
                s.balls = now + 4.0;
            }
            let drowsy = way.hours.drowsy(self.hour, 0.5);
            let turn = (now / 80.0 + 0.37 * b as f32).fract();
            // Even asleep: it is then that they need it most.
            let masses = s.many > 11 && self.breeds[b].genes.habits.has(Habit::Masses);
            s.shape = if masses && (now < s.balls || (now / 70.0 + 0.2).fract() < 0.55) {
                Shape::Giant
            } else if now < s.balls {
                Shape::Ball
            } else if drowsy > 0.55 {
                Shape::Loose
            } else if turn < 0.6 * way.mills && s.many > 2 {
                Shape::Mill
            } else {
                Shape::Stream
            };
            // It wanders, and comes back from the edge of the world.
            let t = now * 0.05 + 1.7 * b as f32;
            s.heads += (0.16 * t.sin() + 0.12 * (2.7 * t).sin()) * seconds;
            let turns = |s: &mut School, to: Vec3, quick: f32| {
                let off = (to.z.atan2(to.x) - s.heads + 0.5 * TAU).rem_euclid(TAU) - 0.5 * TAU;
                s.heads += off * quick * seconds;
            };
            if self.level.is_none() {
                // To where there is water as deep as they like it.
                let suits = self.water.suits(s.mid, way.band(self.hour), way.floor);
                turns(&mut s, suits, 1.5 * suits.length());
            }
            let far = s.mid.x.hypot(s.mid.z) / self.water.reach;
            let home = (-s.mid.z).atan2(-s.mid.x);
            let off = (home - s.heads + 0.5 * TAU).rem_euclid(TAU) - 0.5 * TAU;
            s.heads += off * 1.3 * smooth(0.60, 0.90, far) * seconds;
            self.schools[b] = s;
        }
    }

    /// What its own make of one of them.
    pub(super) fn pulled(&self, n: usize) -> Pulled {
        let f = &self.fish[n];
        let b = self.breed(n);
        let (g, long) = (&b.genes, b.genes.long);
        let s = &self.schools[f.breed];
        let mut near = [(f32::MAX, usize::MAX); MINDS];
        for (k, o) in self.fish.iter().enumerate() {
            if k == n || o.breed != f.breed || !o.swims() {
                continue;
            }
            let far = o.at.distance_squared(f.at);
            if far < near[MINDS - 1].0 {
                let at = near.partition_point(|m| m.0 < far);
                near.copy_within(at..MINDS - 1, at + 1);
                near[at] = (far, k);
            }
        }
        let mut out = Pulled {
            way: Vec3::ZERO,
            speed: None,
            alarm: 0.0,
            among: 0.0,
        };
        let close = long
            * g.way.close
            * match s.shape {
                Shape::Ball | Shape::Giant => 0.62,
                Shape::Loose => 4.5,
                _ => 1.0,
            };
        let sees = 7.0 * long + 1.5;
        let nose = f.nose();
        let (mut mid, mut with, mut many) = (Vec3::ZERO, Vec3::ZERO, 0.0f32);
        for (far, k) in near.into_iter().filter(|m| m.1 != usize::MAX) {
            let far = far.sqrt().max(1e-3);
            let o = &self.fish[k];
            let d = o.at - f.at;
            if far < close {
                let deep = 1.0 - far / close;
                out.way -= d / far * deep * (0.9 + 1.4 * deep);
            }
            if far > sees {
                continue;
            }
            if far < 2.5 * long {
                out.among += 1.0;
            }
            out.alarm = out.alarm.max(o.alarm);
            // Behind it sees nothing.
            if d.dot(nose) > -0.75 * far {
                (mid, with, many) = (mid + o.at, with + o.going, many + 1.0);
            }
        }
        if g.way.shoals <= 1.0 || s.many < 2 {
            return out;
        }
        let round = self.shaped(n);
        out.way += round;
        if many > 0.0 {
            let lines = match s.shape {
                Shape::Loose => 0.0,
                Shape::Ball => 0.6,
                _ => g.way.lines,
            };
            let to = mid / many - f.at;
            let off = to.length();
            // One that has its own place keeps to that.
            let draws = if s.shape == Shape::Giant { 0.0 } else { 0.75 };
            out.way += to / off.max(1e-3) * draws * smooth(close, 4.0 * close, off);
            let pace = with.length() / many;
            out.way += with.normalize_or_zero() * 0.9 * lines;
            out.speed = Some(if s.shape == Shape::Loose { 0.0 } else { pace });
        }
        out
    }

    /// What the shape of the whole wants of one of them.
    fn shaped(&self, n: usize) -> Vec3 {
        let f = &self.fish[n];
        let b = self.breed(n);
        let (g, long) = (&b.genes, b.genes.long);
        let s = &self.schools[f.breed];
        let to = s.mid - f.at;
        let flat = Vec3::new(to.x, 0.0, to.z);
        let far = flat.length().max(1e-3);
        // Round the middle, always the same way about.
        let round = Vec3::new(-flat.z, 0.0, flat.x) / far;
        match s.shape {
            Shape::Loose => to / 8.0 * smooth(12.0 * long, 30.0 * long, to.length()),
            Shape::Stream => {
                let along = Vec3::new(s.heads.cos(), 0.0, s.heads.sin());
                // It may be long, but not wide.
                let wide = to - along * to.dot(along) * 0.45;
                let own = long * (0.4 + 0.32 * (s.many as f32).cbrt());
                along * 0.55 * (0.3 + 0.7 * g.way.lines)
                    + wide.normalize_or_zero() * 1.3 * smooth(0.8 * own, 2.4 * own, wide.length())
            }
            Shape::Mill => {
                let own = long * (0.9 + 0.12 * s.many as f32).min(3.6) * g.way.close.max(0.6);
                let in_ = flat / far * ((far - own) / own).clamp(-1.0, 1.4);
                round * 1.3 + in_ + Vec3::Y * (to.y / (2.0 * own)).clamp(-0.6, 0.6)
            }
            Shape::Giant => {
                let along = Vec3::new(s.heads.cos(), 0.0, s.heads.sin());
                let side = Vec3::new(-along.z, 0.0, along.x);
                let p = self.place_in(n);
                // Its tail goes from side to side, as that of a large one.
                let swings = 0.35 * (0.0f32.max(-p.x)) * (1.6 * self.now + 2.0 * p.x).sin();
                let to = to + along * p.x + Vec3::Y * p.y + side * (p.z + swings);
                along * 0.9 + (to / (1.6 * long)).clamp_length_max(2.6)
            }
            Shape::Ball => {
                let own = s.ball(long);
                let deep = to.length();
                to / deep.max(1e-3) * 1.9 * smooth(0.45 * own, 1.25 * own, deep)
                    + round * mix(0.4, 1.0, smooth(0.0, own, far))
            }
        }
    }

    /// How one goes round a hunter that is upon it: to the side it is on, and
    /// then back along it, so that they close again behind it.
    pub(super) fn parts_for(&self, n: usize, hunter: usize) -> Vec3 {
        let h = &self.fish[hunter];
        let off = self.fish[n].at - h.at;
        let goes = h.going.normalize_or(h.nose());
        let along = off.dot(goes);
        let aside = (off - goes * along).normalize_or(Vec3::Y);
        let size = self.breed(hunter).genes.long;
        // Before it, away to the side; beside it, back past it.
        let past = smooth(0.8 * size, -0.4 * size, along);
        aside * mix(1.5, 0.35, past) - goes * mix(-0.25, 1.3, past)
    }
}
