//! What each does in peace that others do not: its habits.
//!
//! One that is at ease now and then takes to one of its habits and keeps at
//! it for a while; some it has all the time, at an hour or in a place. Fright
//! and hunger end any of them at once, for they are asked for anew each time
//! it thinks. A habit never moves a body itself: it says where it wants to
//! go, or, if it holds itself some way, how. `moves` does the rest, by the
//! same muscle and the same water as always.

use super::risen::Risen;
use super::{Mood, STEP, Sea, mix, smooth};
use crate::beast::fish::habits::Habit;
use crate::beast::yard::daylight;
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// How one holds itself while it is about something, and does not swim: its
/// fins alone move it then, and turn it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    /// Where its fins take it, in metres a second.
    pub drift: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

/// What a habit comes to now.
pub(super) struct Doing {
    pub habit: Habit,
    pub way: Vec3,
    pub speed: f32,
    pub pose: Option<Pose>,
    /// It means to go up to the top, or out of it, or as steep as it likes.
    pub free: bool,
}

/// What is stirred up, or let out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Sand,
    Air,
    Ink,
    /// What a poisoned one lets out.
    Slime,
    /// Ink with poison in it, bubbles that hang, and water that freezes.
    Blight,
    Net,
    Frost,
}

#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub at: Vec3,
    pub going: Vec3,
    pub what: Stuff,
    /// How wide it is by the end, in metres; how old; and how old it gets.
    pub wide: f32,
    pub age: f32,
    pub lasts: f32,
}

const PUFFS: usize = 90;

/// What one remembers of its habits.
#[derive(Clone, Copy, Debug)]
pub struct Mind {
    /// What it is at, since when and until when; and when it may begin again.
    pub at: Option<Habit>,
    since: f32,
    until: f32,
    next: f32,
    /// Where it goes for that, and which way is out from there.
    to: Vec3,
    out: Vec3,
    /// When it last had air.
    air: f32,
    /// Where it lives, if it has a home, and which way is out of it.
    pub home: Option<(Vec3, Vec3)>,
    pub(super) pose: Option<Pose>,
    /// How far it is under sand, in a hole, or in a cocoon; and how far its
    /// fins are spread; and how it bends by itself, before and behind.
    pub hid: f32,
    pub spread: f32,
    pub(super) curls: [f32; 2],
    /// When it last struck with its sword, inked, or stirred something up.
    pub(super) slashed: f32,
    pub(super) risen: Risen,
    inked: f32,
    stirred: f32,
}

impl Mind {
    pub(super) fn new(own: f32, now: f32) -> Self {
        Self {
            at: None,
            since: now,
            until: now,
            next: now + 3.0 + 22.0 * own,
            to: Vec3::ZERO,
            out: Vec3::X,
            air: now - 40.0 * own,
            home: None,
            pose: None,
            hid: 0.0,
            spread: 0.0,
            curls: [0.0; 2],
            slashed: f32::MIN,
            risen: Risen::NEW,
            inked: f32::MIN,
            stirred: f32::MIN,
        }
    }
}

pub(super) fn level(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

pub(super) fn yaw_of(v: Vec3) -> f32 {
    v.z.atan2(v.x)
}

impl Sea {
    pub(super) fn stirs(&mut self, what: Stuff, at: Vec3, going: Vec3, wide: f32) {
        if self.puffs.len() >= PUFFS {
            self.puffs.remove(0);
        }
        let lasts = match what {
            Stuff::Ink | Stuff::Blight => 9.0,
            Stuff::Net => 7.5,
            Stuff::Frost => 4.0,
            Stuff::Air => 3.0,
            Stuff::Sand => 3.5,
            Stuff::Slime => 5.0,
        };
        self.puffs.push(Puff {
            at,
            going,
            what,
            wide,
            age: 0.0,
            lasts,
        });
    }

    pub(super) fn settles_puffs(&mut self) {
        for p in &mut self.puffs {
            p.age += STEP;
            let rises = match p.what {
                Stuff::Air => 0.55,
                Stuff::Net => 0.10,
                Stuff::Sand => -0.05,
                _ => 0.0,
            };
            p.going += (Vec3::Y * rises - p.going) * 1.6 * STEP;
            p.at += p.going * STEP;
        }
        self.puffs.retain(|p| p.age < p.lasts && p.at.y < 0.0);
    }

    /// How thick the ink is somewhere, from 0 to 1.
    pub(super) fn ink(&self, at: Vec3) -> f32 {
        self.cloud(at, |s| matches!(s, Stuff::Ink | Stuff::Blight))
    }

    /// How thick a cloud of some stuff is somewhere, from 0 to 1.
    pub(super) fn cloud(&self, at: Vec3, of: impl Fn(Stuff) -> bool) -> f32 {
        let much = |p: &Puff| {
            let t = p.age / p.lasts;
            let wide = p.wide * (0.35 + 0.65 * t.sqrt());
            smooth(1.2 * wide, 0.4 * wide, p.at.distance(at)) * smooth(1.0, 0.5, t)
        };
        let ink = self.puffs.iter().filter(|p| of(p.what));
        ink.map(much).fold(0.0, f32::max)
    }

    /// A rock near where one is, that its kind can live by: which, the
    /// nearest first.
    fn rock_by(&self, n: usize, least: f32) -> Option<(Vec3, f32)> {
        let f = &self.fish[n];
        let band = self.breed(n).genes.way.band(self.hour);
        let suits = |r: &&(Vec3, f32)| {
            r.1 > least && -r.0.y > band[0] - 1.5 && -r.0.y < band[1] + 3.0 && r.0.y < -1.0
        };
        let rocks = self.water.rocks.iter().filter(suits);
        rocks
            .min_by(|a, b| {
                let far = |r: &(Vec3, f32)| r.0.distance_squared(f.at);
                far(a).total_cmp(&far(b))
            })
            .copied()
    }

    /// Gives one that needs it a home, all of a kind that guards one the
    /// same.
    fn homes(&mut self, n: usize) {
        let g = self.breed(n).genes;
        let (dens, guards) = (g.habits.has(Habit::Dens), g.habits.has(Habit::Guards));
        if self.fish[n].mind.home.is_some() || !(dens || guards) {
            return;
        }
        let breed = self.fish[n].breed;
        let theirs = self.fish.iter().filter(|o| guards && o.breed == breed);
        let theirs = theirs.filter_map(|o| o.mind.home).next();
        let home = theirs.or_else(|| {
            let (at, half) = self.rock_by(n, if dens { 0.55 * g.long } else { 0.4 })?;
            let turn = TAU * self.fish[n].own;
            // A hole is in the side of it, and what one guards on top.
            let up: f32 = if dens { 0.10 } else { 0.95 };
            let out = Vec3::new(turn.cos() * up.cos(), up.sin(), turn.sin() * up.cos());
            let mut p = at + out * half;
            p.y = p.y.max(self.water.ground(p.x, p.z) + 0.10 * g.long + 0.02);
            Some((p, out))
        });
        self.fish[n].mind.home = home;
    }

    /// What of its habits one is at now, if at any; `calm` if it has nothing
    /// else to do. Whoever is frightened goes home, if it has one.
    pub(super) fn acts(&mut self, n: usize, drowsy: f32, calm: bool, fear: f32) -> Option<Doing> {
        let g = self.breed(n).genes;
        if self.level.is_some() || g.habits == crate::beast::fish::Habits::NONE {
            return None;
        }
        self.homes(n);
        let frightened = fear > 0.30;
        if frightened {
            self.fish[n].mind.at = None;
            return if g.habits.has(Habit::Guards) || (g.habits.has(Habit::Dens) && fear > 0.42) {
                self.goes_home(n, true)
            } else {
                None
            };
        }
        // Nobody holds its breath for ever, whatever it is at.
        if g.habits.has(Habit::Breathes)
            && calm
            && let Some(doing) = self.breathes(n)
        {
            return Some(doing);
        }
        if !calm {
            self.fish[n].mind.at = None;
            return None;
        }
        // What it does all the time, at this hour or in this place.
        if let Some(doing) = self.stays(n, drowsy) {
            return Some(doing);
        }
        let now = self.now;
        let mind = self.fish[n].mind;
        if let Some(habit) = mind.at {
            if now < mind.until
                && let Some(doing) = self.does(n, habit)
            {
                return Some(doing);
            }
            let f = &mut self.fish[n];
            // Out of the cold it has to get warm.
            let chain = habit == Habit::Dives && g.habits.has(Habit::Basks);
            f.mind.at = None;
            f.mind.next = now + if chain { 0.0 } else { 9.0 + 16.0 * f.own };
        }
        if now < self.fish[n].mind.next || drowsy > 0.7 {
            return None;
        }
        let last = mind.at;
        let mut may = Vec::new();
        for habit in Habit::ALL {
            let keen = g.habits.keen(habit);
            if keen > 0.0
                && last != Some(habit)
                && let Some(plan) = self.may(n, habit)
            {
                may.push((habit, keen, plan));
            }
        }
        if last == Some(Habit::Dives) && may.iter().any(|m| m.0 == Habit::Basks) {
            may.retain(|m| m.0 == Habit::Basks);
        }
        let all: f32 = may.iter().map(|m| m.1).sum();
        // Whoever is not keen on anything does nothing now and then.
        let mut pick = self.dice.roll() * all.max(1.0);
        let picked = may.into_iter().find(|m| {
            pick -= m.1;
            pick < 0.0
        });
        let f = &mut self.fish[n];
        let Some((habit, _, (to, out, lasts))) = picked else {
            f.mind.next = now + 8.0;
            return None;
        };
        f.mind.at = Some(habit);
        (f.mind.since, f.mind.until) = (now, now + lasts);
        (f.mind.to, f.mind.out) = (to, out);
        self.does(n, habit)
    }

    /// Whether one could take to a habit here and now: where, which way is
    /// out from there, and for how long.
    fn may(&mut self, n: usize, habit: Habit) -> Option<(Vec3, Vec3, f32)> {
        let f = self.fish[n].clone();
        let b = *self.breed(n);
        let (g, long) = (&b.genes, b.genes.long);
        let band = g.way.band(self.hour);
        let day = daylight(self.hour);
        let ground = self.water.ground(f.at.x, f.at.z);
        let nose = level(f.nose()).normalize_or(Vec3::X);
        let near_top = f.at.y > -14.0;
        let here = |lasts: f32| Some((f.at, nose, lasts));
        match habit {
            Habit::Basks if day > 0.45 && near_top => here(26.0),
            Habit::Dives => {
                let down = (ground + 0.6 * long + 0.8).max(-1.5 * band[1] - 2.0);
                (f.at.y - down > 3.0).then_some((Vec3::new(0.0, down, 0.0), nose, 24.0))
            }
            Habit::Hovers | Habit::Darts => here(9.0),
            Habit::Loops if band[1] > 2.0 && f.at.y < -1.2 * long => here(11.0),
            Habit::Props if f.at.y - ground < 6.0 => here(14.0),
            Habit::Grubs if -ground < band[1] + 7.0 || f.at.y - ground < 4.0 => {
                let far = 0.8 + 1.6 * long;
                let turn = yaw_of(nose) + 2.2 * (self.dice.roll() - 0.5);
                let (s, c) = turn.sin_cos();
                let (x, z) = (f.at.x + c * far, f.at.z + s * far);
                let to = Vec3::new(x, self.water.ground(x, z), z);
                Some((to, Vec3::new(c, 0.0, s), 13.0))
            }
            Habit::Grazes | Habit::Cleans => {
                let (at, half) = self.rock_by(n, 0.6)?;
                if at.distance(f.at) > half + 26.0 {
                    return None;
                }
                let turn = TAU * self.dice.roll();
                let up: f32 = if habit == Habit::Cleans { 1.45 } else { 0.55 };
                let out = Vec3::new(turn.cos() * up.cos(), up.sin(), turn.sin() * up.cos());
                Some((at + out * half, out, 16.0))
            }
            Habit::Peers => {
                let eye = self.eye.filter(|e| e.distance(f.at) < 15.0)?;
                Some((eye, nose, 14.0))
            }
            Habit::Begs => {
                let eye = self.eye.unwrap_or(f.at);
                (near_top && day > 0.3 && eye.distance(f.at) < 22.0).then_some((eye, nose, 12.0))
            }
            Habit::Flares => self.match_of(n).map(|k| (self.fish[k].at, nose, 7.0)),
            _ => None,
        }
    }

    /// One near by that is a match for it: its own, or one of its weight
    /// that bites as well.
    fn match_of(&self, n: usize) -> Option<usize> {
        let (f, b) = (&self.fish[n], self.breed(n));
        let far = 6.0 * b.genes.long + 2.0;
        (0..self.fish.len()).find(|k| {
            let (o, a) = (&self.fish[*k], self.breed(*k));
            let heavy = a.able.mass / b.able.mass;
            let same = o.breed == f.breed || a.genes.way.hunts > 0.5 && (0.4..2.5).contains(&heavy);
            *k != n && same && o.swims() && o.at.distance(f.at) < far
        })
    }

    /// Up for air, over, and down again.
    fn breathes(&mut self, n: usize) -> Option<Doing> {
        let now = self.now;
        let b = *self.breed(n);
        let (long, keen) = (b.genes.long, b.genes.habits.keen(Habit::Breathes));
        let f = &mut self.fish[n];
        let without = now - f.mind.air;
        if without < mix(120.0, 55.0, keen) + 20.0 * f.own {
            // For a moment after it has had some it is on its way down.
            return (without < 1.6).then_some(Doing {
                habit: Habit::Breathes,
                way: level(f.nose()).normalize_or(Vec3::X) - Vec3::Y * 0.8,
                speed: 1.3 * b.able.cruise,
                pose: None,
                free: true,
            });
        }
        let way = level(f.nose()).normalize_or(Vec3::X) + Vec3::Y * 1.2;
        let mouth = self.mouth(n);
        if mouth.y > -0.04 * long {
            self.fish[n].mind.air = now;
            for k in 0..4 {
                let aside = Vec3::new(self.dice.roll() - 0.5, -0.4, self.dice.roll() - 0.5);
                let at = mouth - Vec3::Y * (0.10 + 0.05 * k as f32) * long.max(0.4);
                self.stirs(
                    Stuff::Air,
                    at + aside * 0.1 * long,
                    aside * 0.3,
                    0.05 + 0.03 * long,
                );
            }
        }
        self.fish[n].opens = if mouth.y > -0.3 * long { 0.5 } else { 0.0 };
        Some(Doing {
            habit: Habit::Breathes,
            way,
            speed: 1.5 * b.able.cruise,
            pose: None,
            free: true,
        })
    }

    /// To where it lives, and into it.
    fn goes_home(&mut self, n: usize, haste: bool) -> Option<Doing> {
        let b = *self.breed(n);
        let (g, able, long) = (&b.genes, &b.able, b.genes.long);
        let f = &mut self.fish[n];
        let (home, out) = f.mind.home?;
        let dens = g.habits.has(Habit::Dens);
        let habit = if dens { Habit::Dens } else { Habit::Guards };
        // In its hole only its head looks out, turned to who might come.
        // Of those that share one, each has its own place in it.
        let place = if dens {
            home - out * long * 0.16
        } else {
            let turn = 40.0 * f.own;
            home + Vec3::new(turn.sin(), 0.4 * (1.7 * turn).sin(), turn.cos()) * 1.7 * long
        };
        let to = place - f.at;
        let far = to.length();
        let speed = if haste {
            0.95 * able.burst
        } else {
            able.cruise
        };
        if far > 25.0 {
            return None;
        }
        if far > 0.5 * long + 0.08 {
            return Some(Doing {
                habit,
                way: to / far,
                speed: speed * smooth(0.0, 1.2 * long, far).max(0.3),
                pose: None,
                free: false,
            });
        }
        let sways = 0.25 * (self.now * 0.5 + 6.0 * f.own).sin();
        Some(Doing {
            habit,
            way: out,
            speed: 0.0,
            pose: Some(Pose {
                drift: to * 1.8,
                yaw: yaw_of(out) + sways,
                pitch: if dens { 0.10 * sways } else { 0.2 },
                roll: 0.0,
            }),
            free: false,
        })
    }

    /// What one does all the time, at an hour or in a place.
    fn stays(&mut self, n: usize, drowsy: f32) -> Option<Doing> {
        let now = self.now;
        let b = *self.breed(n);
        let (g, able, long) = (&b.genes, &b.able, b.genes.long);
        let f = self.fish[n].clone();
        let has = |h: Habit| g.habits.has(h);
        if let Some(doing) = self
            .mends(n)
            .or_else(|| self.wards(n))
            .or_else(|| self.feigns(n))
        {
            return Some(doing);
        }
        if has(Habit::Dens) && drowsy > 0.35 {
            return self.goes_home(n, false);
        }
        if has(Habit::Guards)
            && let Some((home, _)) = f.mind.home
        {
            // Whoever comes near is rushed at, however large.
            let comes = self.fish.iter().enumerate().find(|(_, o)| {
                let size = self.breeds[o.breed].genes.long;
                let far = o.at.distance(home) - 0.45 * size;
                o.breed != f.breed && o.swims() && far < 5.0 * long + 0.3 && size < 20.0 * long
            });
            let off = f.at - home;
            if drowsy > 0.6 {
                return self.goes_home(n, false);
            }
            if let Some((_, o)) = comes.filter(|_| off.length() < 9.0 * long) {
                let to = (o.at - f.at).normalize_or(Vec3::X);
                // There and back, there and back.
                let there = (now * 1.1 + 6.0 * f.own).sin() > -0.2;
                return Some(Doing {
                    habit: Habit::Guards,
                    way: if there {
                        to
                    } else {
                        -off.normalize_or(Vec3::Y)
                    },
                    speed: 0.8 * able.burst,
                    pose: None,
                    free: false,
                });
            }
            let t = now * 0.7 + 30.0 * f.own;
            let about = Vec3::new(t.sin(), 0.5 + 0.5 * (1.7 * t).sin(), (1.3 * t).cos());
            let to = home + about * 3.2 * long - f.at;
            return Some(Doing {
                habit: Habit::Guards,
                way: to.normalize_or(Vec3::X),
                speed: able.cruise * (0.15 + smooth(0.0, 6.0 * long, to.length())),
                pose: None,
                free: false,
            });
        }
        if has(Habit::Cocoons) && drowsy > 0.55 {
            let ground = self.water.ground(f.at.x, f.at.z) + 0.6 * able.thick;
            let down = f.at.y - ground;
            let pose = Pose {
                drift: Vec3::Y * -down.clamp(-0.3, 0.5),
                yaw: f.yaw,
                pitch: 0.0,
                roll: 0.12,
            };
            return Some(Doing {
                habit: Habit::Cocoons,
                way: Vec3::NEG_Y,
                speed: 0.0,
                pose: Some(pose),
                free: false,
            });
        }
        if has(Habit::Buries) && (drowsy > 0.35 || (now * 0.021 + f.own).fract() < 0.6) {
            let ground = self.water.ground(f.at.x, f.at.z);
            if f.at.y - ground < 1.0 + 1.5 * long {
                return Some(self.settles_down(n, ground));
            }
        }
        // Not without a pause.
        let turn = (now * 0.013 + 0.5 * f.own).fract() < 0.72;
        if turn
            && has(Habit::Rounds)
            && daylight(self.hour) > 0.4
            && let Some((rock, half)) = self.rock_by(n, 0.8)
        {
            let off = level(f.at - rock);
            let far = off.length().max(0.1);
            let wide = half + 1.7 * long;
            let round = Vec3::new(-off.z, 0.0, off.x) / far;
            let own = self.pulled(n);
            let rise = (rock.y + 0.8 * half + 0.8 - f.at.y).clamp(-1.0, 1.0);
            let way = round + off / far * ((wide - far) / wide).clamp(-1.2, 1.2);
            return Some(Doing {
                habit: Habit::Rounds,
                way: way + Vec3::Y * 0.35 * rise + own.way * 0.8,
                speed: able.cruise,
                pose: None,
                free: false,
            });
        }
        if turn && has(Habit::Hangs) {
            let band = g.way.band(self.hour);
            let t = now * 0.05 + 20.0 * f.own;
            let likes = -mix(band[0], band[1], 0.5 + 0.35 * t.sin());
            let low = self.water.ground(f.at.x, f.at.z) + 0.8 * long;
            let suits = self.water.suits(f.at, band, 0.0);
            let up = (likes.max(low) - f.at.y).clamp(-1.0, 1.0);
            let drift = Vec3::new(t.cos(), 0.0, (1.3 * t).sin()) * 0.10 + suits * 0.4;
            return Some(Doing {
                habit: Habit::Hangs,
                way: Vec3::Y,
                speed: 0.0,
                pose: Some(Pose {
                    drift: drift + Vec3::Y * 0.35 * up,
                    yaw: f.yaw + 0.02,
                    pitch: 1.36 + 0.10 * (now * 0.4).sin(),
                    roll: 0.0,
                }),
                free: true,
            });
        }
        None
    }

    /// Down onto the sand, and under it with a shiver.
    fn settles_down(&mut self, n: usize, ground: f32) -> Doing {
        let now = self.now;
        let b = *self.breed(n);
        let (able, long) = (&b.able, b.genes.long);
        let f = &self.fish[n];
        // One that lies on its side is as high as it is thick.
        let half = mix(
            0.42 * able.thick,
            long * b.genes.trunk.side[5],
            (b.genes.way.tips / 1.45).clamp(0.0, 1.0),
        );
        let down = f.at.y - ground - half * (1.0 - 1.1 * f.mind.hid);
        let (at, yaw, hid) = (f.at, f.yaw, f.mind.hid);
        if down < 0.15 * long && hid < 0.9 && now - f.mind.stirred > 0.16 {
            self.fish[n].mind.stirred = now;
            let turn = TAU * self.dice.roll();
            let out = Vec3::new(turn.cos(), 0.35, turn.sin());
            let from = Vec3::new(at.x, ground + 0.03, at.z) + level(out) * 0.35 * long;
            self.stirs(Stuff::Sand, from, out * 0.35, 0.10 + 0.30 * long);
        }
        Doing {
            habit: Habit::Buries,
            way: Vec3::NEG_Y,
            speed: 0.0,
            pose: Some(Pose {
                drift: Vec3::Y * -(2.5 * down).clamp(-0.4, 0.8),
                yaw,
                pitch: 0.0,
                roll: 0.0,
            }),
            free: false,
        }
    }

    /// One step of a habit it has taken to.
    fn does(&mut self, n: usize, habit: Habit) -> Option<Doing> {
        let now = self.now;
        let b = *self.breed(n);
        let (g, able, long) = (&b.genes, &b.able, b.genes.long);
        let f = self.fish[n].clone();
        let (to, out, t) = (f.mind.to, f.mind.out, now - f.mind.since);
        let nose = level(f.nose()).normalize_or(Vec3::X);
        let swims = |way: Vec3, speed: f32, free: bool| {
            Some(Doing {
                habit,
                way,
                speed,
                pose: None,
                free,
            })
        };
        let holds = |drift: Vec3, yaw: f32, pitch: f32, roll: f32| {
            Some(Doing {
                habit,
                way: nose,
                speed: 0.0,
                pose: Some(Pose {
                    drift,
                    yaw,
                    pitch,
                    roll,
                }),
                free: true,
            })
        };
        match habit {
            Habit::Basks => {
                let top = -0.10 * long;
                if f.at.y < top - 0.5 * long {
                    return swims(nose + Vec3::Y * 0.9, 1.2 * able.cruise, true);
                }
                // On its side, and one fin waves in the air.
                let rocks = 0.12 * (now * 0.9 + f.own * 6.0).sin();
                let rise = Vec3::Y * (top - f.at.y).clamp(-0.3, 0.3);
                holds(rise + nose * 0.06, f.yaw + 0.01, 0.0, 1.35 + rocks)
            }
            Habit::Dives => {
                let deep = to.y;
                // Down, and when it has been there up again.
                let was = f.mind.out.y < -0.5;
                if f.at.y < deep + 1.0 {
                    self.fish[n].mind.out = Vec3::NEG_Y;
                }
                let up = if was || t > 14.0 { 1.0 } else { -1.0 };
                let band = g.way.band(self.hour);
                if up > 0.0 && f.at.y > -band[1] {
                    return None;
                }
                swims(nose + Vec3::Y * 1.2 * up, 1.7 * able.cruise, true)
            }
            Habit::Hovers => {
                let sways = 0.03 * (now * 0.8 + 6.0 * f.own).sin();
                holds(Vec3::Y * sways * long, yaw_of(out), 0.05, 0.0)
            }
            Habit::Darts => {
                // Off, stop, off again another way, and backwards as well.
                let beat = (t / 0.9).floor();
                let mut dice = crate::beast::Dice(beat as u64 * 7919 + n as u64 * 131);
                let turn = yaw_of(out) + 2.6 * (dice.roll() - 0.5);
                let goes = Vec3::new(turn.cos(), 0.7 * (dice.roll() - 0.5), turn.sin());
                let quick = able.burst * 0.55 * smooth(0.55, 0.0, (t / 0.9).fract());
                holds(goes * quick, yaw_of(out), 0.0, 0.0)
            }
            Habit::Loops => {
                self.fish[n].opens = 0.85;
                self.fish[n].mind.spread = 1.0;
                if t < 1.2 {
                    return swims(nose, able.cruise, true);
                }
                // Over backwards, three times.
                let over = (t - 1.2) / 3.1;
                if over > 3.0 {
                    return None;
                }
                let up = TAU * over;
                let (s, c) = up.sin_cos();
                let goes = (out * c + Vec3::Y * s) * (TAU / 3.1) * 0.62 * long;
                holds(goes, yaw_of(out), up, 0.0)
            }
            Habit::Props => {
                let ground = self.water.ground(f.at.x, f.at.z);
                if f.at.y - ground > 0.6 * long {
                    return swims(nose - Vec3::Y * 0.8, able.cruise, false);
                }
                let press = (0.5 - 0.5 * (t * 1.6).cos()).powf(0.7);
                let high = ground + 0.35 * able.thick + (0.02 + 0.055 * press) * long;
                self.fish[n].mind.spread = 1.0;
                let rise = Vec3::Y * (3.0 * (high - f.at.y)).clamp(-0.5, 0.5);
                holds(
                    rise + out * 0.03 * long,
                    yaw_of(out),
                    0.05 + 0.24 * press,
                    0.0,
                )
            }
            Habit::Grubs => {
                // Its mouth goes along just over the ground; the narrower the
                // mouth, the steeper it stands on it.
                let stands = if g.rare.hammer > 0.05 || g.way.sinks > 0.015 {
                    0.12
                } else {
                    mix(1.0, 0.45, smooth(0.3, 1.8, long))
                };
                let goes = to + out * 0.10 * long * t;
                let ground = self.water.ground(goes.x, goes.z);
                let high = 0.42 * long * f32::sin(stands) + 0.5 * able.thick * f32::cos(stands);
                let over =
                    Vec3::new(goes.x, ground + high, goes.z) - out * 0.42 * long * stands.cos();
                let off = over - f.at;
                if off.length() > 0.8 * long + 0.3 {
                    return swims(off.normalize_or(nose), able.cruise, false);
                }
                let mouth = self.mouth(n);
                let low = mouth.y - self.water.ground(mouth.x, mouth.z) < 0.16 * long + 0.04;
                if low && now - f.mind.stirred > 0.45 + 0.4 * f.own {
                    self.fish[n].mind.stirred = now;
                    let up = Vec3::new(self.dice.roll() - 0.5, 0.5, self.dice.roll() - 0.5);
                    self.stirs(Stuff::Sand, mouth, up * 0.35, 0.05 + 0.16 * long);
                }
                self.fish[n].opens = 0.25 + 0.25 * (now * 7.0).sin();
                // A wide head is swung over the sand like a dowser's rod.
                let sweeps = if g.rare.hammer > 0.05 { 0.55 } else { 0.12 };
                let yaw = yaw_of(out) + sweeps * (now * 2.1).sin();
                holds(off * 2.0, yaw, -stands, 0.0)
            }
            Habit::Grazes => {
                // Its mouth at the rock: a bite, back a little, and a bite.
                let beat = (t * 1.1).fract();
                let bites = smooth(0.0, 0.25, beat) * smooth(0.55, 0.3, beat);
                let mouth_at = to + out * long * mix(0.22, 0.02, bites);
                let place = mouth_at + out * 0.42 * long;
                let off = place - f.at;
                if off.length() > 0.7 * long + 0.3 {
                    return swims(off.normalize_or(nose), able.cruise, false);
                }
                self.fish[n].opens = if beat < 0.28 { 0.8 } else { 0.1 };
                if bites > 0.9 && now - f.mind.stirred > 0.5 {
                    self.fish[n].mind.stirred = now;
                    self.stirs(Stuff::Sand, to, out * 0.2, 0.04 + 0.12 * long);
                    // What was coral comes out behind as sand.
                    if g.habits.has(Habit::Cocoons) && self.dice.roll() < 0.3 {
                        let vent = f.at - f.nose() * 0.25 * long;
                        self.stirs(Stuff::Sand, vent, Vec3::NEG_Y * 0.2, 0.10 + 0.25 * long);
                    }
                }
                let level_out = level(out).length();
                holds(
                    off * 2.6,
                    yaw_of(-out),
                    -(out.y / level_out.max(0.1)).atan(),
                    0.0,
                )
            }
            Habit::Cleans => {
                let place = to + Vec3::Y * (able.thick + 0.25 * long);
                let off = place - f.at;
                if off.length() > 0.8 * long + 0.4 {
                    return swims(off.normalize_or(nose), able.cruise, false);
                }
                self.fish[n].mind.spread = 1.0;
                let round = yaw_of(nose) + 0.12;
                holds(off * 0.9, round, 0.12 * (now * 0.5).sin(), 0.0)
            }
            Habit::Peers | Habit::Begs => {
                let mut eye = self.eye.unwrap_or(to);
                if habit == Habit::Begs {
                    eye.y = -0.25 * long;
                }
                let off = f.at - eye;
                let far = off.length().max(0.01);
                let least = 0.9 + 1.1 * long;
                if far > least + 0.6 * long + 0.4 {
                    return swims(-off / far, 1.1 * able.cruise, habit == Habit::Begs);
                }
                let yaw = yaw_of(-off);
                let pitch = (-off.y / level(off).length().max(0.2))
                    .atan()
                    .clamp(-0.6, 0.6);
                let backs = off / far * (least - far).clamp(-0.4, 0.8);
                if habit == Habit::Begs {
                    self.fish[n].opens = 0.35 + 0.35 * (now * 5.0 + 6.0 * f.own).sin();
                }
                let aside = Vec3::new(-off.z, 0.0, off.x) / far * 0.12 * (now * 0.6).sin();
                holds(backs + aside, yaw, pitch + 0.1, 0.0)
            }
            Habit::Flares => {
                let k = self.match_of(n)?;
                let off = f.at - self.fish[k].at;
                let far = off.length().max(0.01);
                self.fish[n].mind.spread = 1.0;
                self.fish[n].opens = if g.jaw.blade > 0.0 { 0.75 } else { 0.35 };
                let least = 0.75 * long + 0.5 * self.breed(k).genes.long;
                let round = Vec3::new(-off.z, 0.0, off.x) / far * 0.35 * long;
                let keeps = off / far * (least - far).clamp(-0.5 * long, 0.5 * long);
                holds(
                    keeps * 1.4 + round,
                    yaw_of(-off),
                    0.0,
                    0.15 * (now * 6.0).sin(),
                )
            }
            _ => None,
        }
    }

    /// What goes on by itself, whatever one is about: how it is hidden, how it
    /// is bent before it springs, and what its sword does.
    pub(super) fn is_bent(&mut self, n: usize) {
        self.may_net(n);
        self.may_chill(n);
        let now = self.now;
        let g = self.breed(n).genes;
        let ground = self.water.ground(self.fish[n].at.x, self.fish[n].at.z);
        let prey = match self.fish[n].mood {
            Mood::Hunts(k) => Some((k, self.fish[n].at.distance(self.fish[k].at))),
            _ => None,
        };
        let long = g.long;
        let f = &mut self.fish[n];
        let low = f.at.y - ground < 0.6 * long;
        let hides = match f.mood {
            Mood::Acts(Habit::Buries) => low,
            Mood::Acts(Habit::Cocoons) => low,
            Mood::Acts(Habit::Dens | Habit::Guards | Habit::Feigns) => f.mind.pose.is_some(),
            _ => false,
        };
        let (to, rate) = if hides { (1.0, 0.7) } else { (0.0, 2.2) };
        f.mind.hid += (to - f.mind.hid) * rate * STEP;
        // Fans are spread before what is to be cornered.
        let corners = g.habits.has(Habit::Corners)
            && prey.is_some_and(|p| p.1 < 5.0 * long)
            && f.stage != super::Stage::Strikes;
        let spreads = corners || matches!(f.mood, Mood::Acts(_)) && f.mind.spread > 0.9;
        if corners {
            f.mind.spread += (1.0 - f.mind.spread) * 3.0 * STEP;
        } else if !spreads {
            f.mind.spread -= f.mind.spread * 2.0 * STEP;
        } else {
            f.mind.spread -= 0.02 * STEP;
        }
        let (mouth, stirred) = (f.at + f.nose() * 0.42 * long, f.mind.stirred);
        let springs = g.habits.keen(Habit::Springs);
        let coiled = springs > 0.0
            && f.stage == super::Stage::Stalks
            && prey.is_some_and(|p| p.1 < 2.6 * long + 1.0);
        // An S: the head one way, the tail the other.
        let mut curls = if coiled {
            [0.9 * springs, -1.5 * springs]
        } else {
            [0.0; 2]
        };
        let since = now - f.mind.slashed;
        if since < 0.7 {
            let cut = 1.25 * (since / 0.7 * TAU).sin();
            curls = [cut, 0.3 * cut];
        }
        let quick = if since < 0.7 || !coiled { 14.0 } else { 3.0 };
        for (c, to) in f.mind.curls.iter_mut().zip(curls) {
            *c += (to - *c) * quick * STEP;
        }
        if !matches!(f.mood, Mood::Acts(_)) {
            f.mind.pose = None;
        }
        let Some((k, far)) = prey.filter(|p| corners && p.1 < 3.2 * long + 0.3) else {
            return;
        };
        // It blows water at it; that turns to face the stream, and does not
        // see what comes with it.
        let to = (self.fish[k].at - mouth).normalize_or(Vec3::X);
        if now - stirred > 0.5 {
            self.fish[n].mind.stirred = now;
            self.stirs(
                Stuff::Air,
                mouth,
                to * 2.2 * far.max(0.2),
                0.05 + 0.10 * long,
            );
        }
        let o = &mut self.fish[k];
        let off = (yaw_of(-to) - o.yaw + PI).rem_euclid(TAU) - PI;
        o.yaw += off * 1.5 * STEP;
        o.going *= 1.0 - 1.2 * STEP;
        o.alarm *= 1.0 - 2.0 * STEP;
    }

    /// A cloud between it and whoever is after it.
    pub(super) fn may_ink(&mut self, n: usize) {
        let keen = self.breed(n).genes.habits.keen(Habit::Inks);
        let f = &self.fish[n];
        if keen <= 0.0 || self.now - f.mind.inked < mix(40.0, 18.0, keen) {
            return;
        }
        let long = self.breed(n).genes.long;
        let at = f.at;
        let blights = self.breed(n).genes.habits.has(Habit::Blights);
        let what = if blights { Stuff::Blight } else { Stuff::Ink };
        self.fish[n].mind.inked = self.now;
        for k in 0..5 {
            let turn = TAU * k as f32 / 5.0;
            let out = Vec3::new(turn.cos(), 0.4 * (2.0 * turn).sin(), turn.sin());
            self.stirs(
                what,
                at + out * 0.2 * long,
                out * 0.5 * long,
                0.5 + 0.8 * long,
            );
        }
    }

    /// It has one in its mouth that it should not have taken.
    pub(super) fn is_poisoned(&mut self, by: usize, k: usize) -> bool {
        let keen = self.breed(k).genes.habits.keen(Habit::Poisons);
        if keen <= 0.0 || self.dice.roll() > 0.85 * keen {
            return false;
        }
        let at = self.fish[k].at;
        let long = self.breed(k).genes.long;
        self.lets_go(by);
        for _ in 0..3 {
            let out = Vec3::new(self.dice.roll(), self.dice.roll(), self.dice.roll()) - 0.5;
            self.stirs(Stuff::Slime, at, out * 0.5, 0.2 + 0.8 * long);
        }
        let now = self.now;
        let f = &mut self.fish[by];
        // It shakes its head, and is not hungry any more.
        f.mood = Mood::Stunned;
        f.until = now + 2.2;
        f.hungry = now + 45.0;
        true
    }
}
