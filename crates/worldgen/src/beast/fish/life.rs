//! A piece of sea, and fish that live in it.
//!
//! It goes in steps of one length, whoever asks and however often, so the
//! same sea comes out the same. (That is the one thing here that steps
//! through time, as `heft.rs` does for beasts, and only for fish in sight.)
//!
//! In each step every fish first makes up its mind (`Sea::minds`), then its
//! body does what it can of that (`Sea::moves`), and then it is asked who is
//! where someone else is, or where there is stone (`Sea::meets`). How they
//! keep together is in `life/school.rs`, how they hunt, kill and die in
//! `life/hunt.rs`. The forces
//! are the same for all: the pull of the world on what it weighs, the water
//! that bears it as far as it is in it, the water that holds it back, and
//! what its own muscle gives. So nobody needs to be told how to leap: what
//! comes out of the water fast is out of it for a while.

mod acts;
mod body;
mod hunt;
mod risen;
mod school;

pub use acts::{Mind, Puff, Stuff};
pub use hunt::{BLEEDS, Bit, Blood, DIES, Kills, Stage};
pub use school::{School, Shape};

use super::DEPTHS;
use super::climate::Place;
use super::habits::Habit;
use super::swim::{Bent, MIDDLE, SEA, spouts};
use super::{Able, Genes, Motion, mix};
use crate::beast::bump::SPRING;
use crate::beast::nature::Hours;
use crate::beast::yard::daylight;
use crate::beast::{Dice, smooth};
use crate::gravity::Pull;
pub use body::Body;
use body::MOST_BALLS;
use glam::{Quat, Vec3};
use hunt::Grip;
use std::f32::consts::{PI, TAU};

/// Seconds in a step.
pub const STEP: f32 = 1.0 / 60.0;

/// What a piece of sea is like.
#[derive(Clone, Debug)]
pub struct Water {
    /// Metres to every side, and down to the ground.
    pub reach: f32,
    pub deep: f32,
    /// Boulders: where, and half as wide as they are.
    pub rocks: Vec<(Vec3, f32)>,
    /// Where kelp or grass stands: the middle, on the ground, and how far.
    pub groves: Vec<(Vec3, f32)>,
    /// How warm the water is at the top, in degrees, if that is to matter.
    pub top: Option<f32>,
    pub pull: Pull,
}

impl Water {
    pub fn new(seed: u64) -> Self {
        let mut water = Self {
            reach: 40.0,
            deep: 62.0,
            rocks: Vec::new(),
            groves: Vec::new(),
            top: None,
            pull: Pull::EARTH,
        };
        water.grows(seed);
        let mut dice = Dice(seed ^ 0x5ea);
        for n in 0..34 {
            let turn = TAU * (n as f32 + dice.roll()) / 34.0;
            let far = 5.0 + 32.0 * dice.roll();
            let half = 0.7 + 2.6 * dice.roll().powi(2);
            let (s, c) = turn.sin_cos();
            let (x, z) = (c * far, s * far);
            let y = water.ground(x, z) + half * (0.1 + 0.5 * dice.roll());
            water.rocks.push((Vec3::new(x, y, z), half));
        }
        water
    }

    /// Groves stand where there is light enough at the ground.
    fn grows(&mut self, seed: u64) {
        let mut dice = Dice(seed ^ 0x6e1f);
        for _ in 0..200 {
            let (turn, far) = (TAU * dice.roll(), 36.0 * dice.roll().sqrt());
            let (x, z) = (turn.cos() * far, turn.sin() * far);
            let y = self.ground(x, z);
            if (-10.5..-1.9).contains(&y) && self.groves.len() < 22 {
                self.groves
                    .push((Vec3::new(x, y, z), 1.8 + 1.6 * dice.roll()));
            }
        }
    }

    /// How warm it is so far down, in degrees, if that matters here.
    pub fn warmth(&self, y: f32) -> Option<f32> {
        let depth = (-y).max(0.0) * DEPTHS;
        self.top.map(|top| crate::sea::warmth(top, depth))
    }

    /// Which way there is a place of the sort one is at home in, if there is
    /// one, and it is not there: as a push, seen from above.
    pub fn draws(&self, at: Vec3, place: Place) -> Vec3 {
        let nearest = |all: &mut dyn Iterator<Item = &(Vec3, f32)>| {
            all.map(|(p, half)| {
                let to = Vec3::new(p.x - at.x, 0.0, p.z - at.z);
                (to, to.length() - half)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        };
        let near = match place {
            Place::Kelp | Place::Seagrass => nearest(&mut self.groves.iter()),
            Place::Reef => nearest(&mut self.rocks.iter().filter(|r| r.0.y > -13.0)),
            _ => None,
        };
        near.map_or(Vec3::ZERO, |(to, off)| {
            to.normalize_or_zero() * smooth(1.0, 6.0, off)
        })
    }

    /// How high the ground is; the surface is at 0. On one side there is a
    /// reef just below it, then a shelf, and then it goes down a long slope to
    /// where no light comes.
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        let u = x / self.reach + 0.07 * (z * 0.10).sin() + 0.03 * (z * 0.31 + 1.0).sin();
        let shelf = 5.6 * smooth(-0.74, -0.52, u);
        let slope = smooth(-0.08, 0.62, u);
        let deep = 2.8 + shelf + (self.deep - 8.4) * slope;
        let swell = (x * 0.19 + 0.8).sin() * (z * 0.16 - 0.4).cos();
        let small = (x * 0.55 + z * 0.23).sin() * (z * 0.47 - x * 0.12).sin();
        // Where it is steep there are ledges.
        let ledge = 1.5 * (deep * 0.9).sin() * slope * (1.0 - slope) * 2.0;
        let rim = smooth(0.80, 1.1, x.hypot(z) / self.reach) * (0.3 * deep).min(3.0);
        -deep + (0.8 * swell + 0.28 * small) * (0.2 * deep).min(1.0) + ledge + rim
    }

    /// Which way there is water for one that lives between two depths, seen
    /// from above; 0 where there is.
    pub fn suits(&self, at: Vec3, band: [f32; 2], floor: f32) -> Vec3 {
        let deep = -self.ground(at.x, at.z);
        let down = self.slope(at.x, at.z);
        let down = Vec3::new(down.x + 1e-3, 0.0, down.z).normalize();
        let least = if floor > 0.4 {
            band[0]
        } else {
            // Room to swim in, and not only the top of where it lives.
            band[0] + (0.4 * (band[1] - band[0])).min(6.0) + 1.0
        };
        if deep < least {
            down * smooth(0.0, 4.0, least - deep)
        } else if floor > 0.4 && deep > band[1] {
            -down * smooth(0.0, 4.0, deep - band[1])
        } else {
            Vec3::ZERO
        }
    }

    /// Which way the ground looks.
    fn slope(&self, x: f32, z: f32) -> Vec3 {
        let d = 0.15;
        let dx = self.ground(x + d, z) - self.ground(x - d, z);
        let dz = self.ground(x, z + d) - self.ground(x, z - d);
        Vec3::new(-dx, 2.0 * d, -dz).normalize()
    }
}

/// What one is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    /// By itself, or with its own.
    Calm,
    Drowsy,
    /// After another, or away from it; by number.
    Hunts(usize),
    Flees(usize),
    /// After a crumb.
    Feeds,
    /// Lying on the ground, waiting.
    Waits,
    /// At one of its habits.
    Acts(Habit),
    /// At odds with another over something to eat.
    Rivals(usize),
    /// It was struck too hard, until then.
    Stunned,
    /// In somebody's teeth, arms or throat.
    Held(usize),
    Dying,
    Dead,
    /// In nobody's sight.
    Gone,
}

/// A kind there is in the sea.
#[derive(Clone, Copy, Debug)]
pub struct Breed {
    pub genes: Genes,
    pub able: Able,
    pub body: Body,
}

#[derive(Clone, Debug)]
pub struct Live {
    pub breed: usize,
    pub at: Vec3,
    pub going: Vec3,
    /// Which way it looks, how far up, and how far it leans over.
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// How fast it turns, in radians a second, and is rolled.
    pub turning: f32,
    pub rolling: f32,
    /// How fast its nose goes up or down.
    nodding: f32,
    /// How much it is curved, before its middle and at its tail; and where it
    /// steers for, which comes after what it wants.
    bends: [f32; 2],
    steers: Vec3,
    pub mood: Mood,
    phase: f32,
    jaw: f32,
    puff: f32,
    shot: f32,
    hard: f32,
    /// How fast it goes, taken over a stroke or so; and which way its
    /// funnel looks.
    mean: f32,
    aims: f32,
    /// Where it wants to go, and how fast.
    want: Vec3,
    /// It swims with its tail first, as squids do when nobody has to be
    /// caught.
    backs: bool,
    /// Until when its mood lasts, whatever comes; when it is hungry again;
    /// until when it is blown up; and when it swims from where it lies.
    until: f32,
    hungry: f32,
    blown: f32,
    moves_on: f32,
    leaps: bool,
    own: f32,
    /// How many of its own are close about it, and how frightened it is.
    among: f32,
    alarm: f32,
    /// How much breath it has for swimming hard, from 0 to 1.
    pub wind: f32,
    /// How badly it is wounded: at 1 it dies.
    pub harm: f32,
    /// Which step of a hunt it is at; and since when it is that, or is held,
    /// or dead.
    pub stage: Stage,
    since: f32,
    /// By what it is held, how far it is drawn in, and how far it is
    /// swallowed or eaten.
    grip: Grip,
    drawn: f32,
    pub taken: f32,
    /// Where it was and how it was turned when it was caught, as its holder
    /// sees it; and how it is turned now, if it is held.
    caught: (Vec3, Quat),
    locked: Quat,
    /// How far it means to open its mouth now, and until when it eats of
    /// what it killed.
    opens: f32,
    feasts: f32,
    /// Until when it leaves food to another; and whether, dead, it lacks its
    /// head rather than its tail.
    yields: f32,
    headless: bool,
    /// Where a piece was bitten out of it, in its own lengths, and how wide.
    scar: (Vec3, f32),
    /// What it knows of its habits.
    pub mind: Mind,
    /// How hard it was last struck, in metres a second.
    pub struck: f32,
}

/// Something small to eat, sinking.
#[derive(Clone, Copy, Debug)]
pub struct Crumb {
    pub at: Vec3,
    left: f32,
}

/// Someone the sea has no number for: a hand, that is feared.
pub const HAND: usize = usize::MAX;

#[derive(Clone, Debug)]
pub struct Sea {
    pub water: Water,
    pub breeds: Vec<Breed>,
    pub fish: Vec<Live>,
    pub crumbs: Vec<Crumb>,
    pub bits: Vec<Bit>,
    pub blood: Vec<Blood>,
    /// Sand, air and ink in the water.
    pub puffs: Vec<Puff>,
    /// Where somebody looks from, if anybody does: some come to see who.
    pub eye: Option<Vec3>,
    /// One for each breed.
    pub schools: Vec<School>,
    pub hour: f32,
    /// If all are to stay at one depth, whatever they like: which.
    pub level: Option<f32>,
    pub now: f32,
    left: f32,
    steps: u32,
    dice: Dice,
}

impl Clone for Dice {
    fn clone(&self) -> Self {
        Dice(self.0)
    }
}
impl std::fmt::Debug for Dice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Dice({})", self.0)
    }
}

/// How two bodies that touch part again.
struct Touch {
    /// From the first to the second, how deep, and where.
    to: Vec3,
    deep: f32,
    on: Vec3,
}

impl Live {
    /// Which way its nose points.
    pub fn nose(&self) -> Vec3 {
        let ((s, c), (up, level)) = (self.yaw.sin_cos(), self.pitch.sin_cos());
        Vec3::new(c * level, up, s * level)
    }

    /// How it is turned.
    pub fn turn(&self) -> Quat {
        if let Mood::Held(_) = self.mood {
            return self.locked;
        }
        Quat::from_rotation_y(-self.yaw)
            * Quat::from_rotation_z(self.pitch)
            * Quat::from_rotation_x(self.roll)
    }

    pub fn there(&self) -> bool {
        !matches!(self.mood, Mood::Gone)
    }

    /// Whether it is alive, and its own master.
    pub fn swims(&self) -> bool {
        let gone = matches!(self.mood, Mood::Gone | Mood::Held(_));
        !gone && !matches!(self.mood, Mood::Dying | Mood::Dead)
    }
}

impl Sea {
    pub fn new(seed: u64) -> Self {
        Self {
            water: Water::new(seed),
            breeds: Vec::new(),
            fish: Vec::new(),
            crumbs: Vec::new(),
            bits: Vec::new(),
            blood: Vec::new(),
            puffs: Vec::new(),
            eye: None,
            schools: Vec::new(),
            hour: 10.0,
            level: None,
            now: 0.0,
            left: 0.0,
            steps: 0,
            dice: Dice(seed ^ 0xf15),
        }
    }

    /// So many of a kind, near each other. Returns the number of the kind.
    pub fn add(&mut self, genes: Genes, many: usize) -> usize {
        let able = Able::of(&genes);
        self.breeds.push(Breed {
            genes,
            able,
            body: Body::of(&genes),
        });
        self.schools.push(School::NONE);
        let breed = self.breeds.len() - 1;
        let mid = self.settles(breed, 0.1, 0.8);
        let yaw = TAU * self.dice.roll();
        for _ in 0..many {
            let apart = 1.4 * genes.long * (many as f32).cbrt() + 0.2;
            let mut roll = || (2.0 * self.dice.roll() - 1.0) * apart;
            let at = mid + Vec3::new(roll(), 0.5 * roll(), roll());
            self.put(breed, at, yaw);
        }
        breed
    }

    /// A place where one of a kind can live, so far out.
    fn settles(&mut self, breed: usize, least: f32, most: f32) -> Vec3 {
        let way = self.breeds[breed].genes.way;
        let band = way.band(self.hour);
        let mut best = (f32::MAX, Vec3::ZERO);
        for _ in 0..40 {
            let turn = TAU * self.dice.roll();
            let far = self.water.reach * mix(least, most, self.dice.roll().sqrt());
            let at = Vec3::new(turn.cos() * far, 0.0, turn.sin() * far);
            let off = self.water.suits(at, band, way.floor).length();
            if off < best.0 {
                best = (off, at);
            }
        }
        best.1
    }

    /// How high one of a kind likes to be at a place; `t` is its own whim,
    /// from 0 to 1.
    fn likes(&self, way: &super::Way, at: Vec3, t: f32) -> f32 {
        let ground = self.water.ground(at.x, at.z);
        if let Some(level) = self.level {
            return (level + 1.6 * (t - 0.5)).clamp(ground + 0.3, -0.25);
        }
        let band = way.band(self.hour);
        let free = -mix(band[0], band[1], t).max(0.25);
        let low = ground + 0.3 + 1.4 * t;
        mix(free, low.max(-band[1] - 1.0), way.floor.round()).max(ground + 0.3)
    }

    fn put(&mut self, breed: usize, at: Vec3, yaw: f32) {
        let own = self.dice.roll();
        let way = self.breeds[breed].genes.way;
        let mut at = at;
        let ground = self.water.ground(at.x, at.z);
        at.y = (at.y + self.likes(&way, at, 0.5)).clamp(ground + 0.2, -0.2);
        self.fish.push(Live {
            breed,
            at,
            going: Vec3::ZERO,
            yaw,
            pitch: 0.0,
            roll: 0.0,
            turning: 0.0,
            rolling: 0.0,
            mood: Mood::Calm,
            phase: TAU * own,
            jaw: 0.0,
            puff: 0.0,
            shot: 0.0,
            hard: 0.0,
            mean: 0.0,
            aims: 1.0,
            want: Vec3::new(yaw.cos(), 0.0, yaw.sin()) * 0.3,
            backs: false,
            until: 0.0,
            hungry: 6.0 + 50.0 * own,
            blown: 0.0,
            moves_on: 25.0 + 40.0 * own,
            leaps: false,
            own,
            among: 0.0,
            alarm: 0.0,
            wind: 1.0,
            harm: 0.0,
            stage: Stage::Stalks,
            since: 0.0,
            grip: Grip::Mouth,
            drawn: 0.0,
            nodding: 0.0,
            bends: [0.0; 2],
            steers: Vec3::new(yaw.cos(), 0.0, yaw.sin()),
            caught: (Vec3::ZERO, Quat::IDENTITY),
            locked: Quat::IDENTITY,
            taken: 0.0,
            opens: 0.0,
            feasts: 0.0,
            yields: 0.0,
            headless: false,
            scar: (Vec3::ZERO, 0.0),
            mind: Mind::new(own, self.now),
            struck: 0.0,
        });
    }

    /// Lets so many seconds go by.
    pub fn lives(&mut self, seconds: f32) {
        self.left = (self.left + seconds).min(0.25);
        while self.left >= STEP {
            self.left -= STEP;
            self.step();
        }
    }

    fn step(&mut self) {
        self.now += STEP;
        self.steps += 1;
        if self.steps % 6 == 1 {
            self.schools(6.0 * STEP);
        }
        // One in six of them thinks in each step.
        for n in 0..self.fish.len() {
            if (n as u32 + self.steps).is_multiple_of(6) {
                self.minds(n);
            }
            self.is_bent(n);
            self.moves(n);
        }
        self.settles_puffs();
        self.meets();
        self.eats();
        for c in &mut self.crumbs {
            c.left -= STEP;
            let floor = self.water.ground(c.at.x, c.at.z) + 0.02;
            c.at.y = (c.at.y - 0.22 * STEP * self.water.pull.against_earth() as f32).max(floor);
        }
        self.crumbs.retain(|c| c.left > 0.0);
    }

    /// Puts the first of all here before the others, hungry, so that it is
    /// seen how it hunts them. Whether it can eat them at all.
    pub fn sets_on(&mut self) -> bool {
        let way = self.breed(0).genes.way;
        let lies = way.floor > 0.9;
        let size = self.breed(0).genes.long;
        let mut mid = self.settles(self.fish[0].breed, 0.0, 0.6);
        let ground = self.water.ground(mid.x, mid.z);
        mid.y = if lies {
            ground + 0.12 * size
        } else {
            let band = way.band(self.hour);
            (-(band[0] + 0.3 * (band[1] - band[0]))).clamp(ground + 2.0, -1.5)
        };
        // Here they stay together, though one of them may live elsewhere.
        self.level = Some(if lies { ground + 1.6 } else { mid.y });
        self.fish[0].at = mid;
        self.fish[0].yaw = 0.0;
        self.fish[0].moves_on = 1e9;
        self.fish[0].hungry = 0.0;
        let far = if lies { 0.5 * size } else { 3.0 + 2.4 * size };
        let shift = mid + Vec3::new(far, 0.35 * size, 0.0) - self.fish[1].at;
        for f in &mut self.fish[1..] {
            f.at += shift;
        }
        (1..self.fish.len()).any(|k| self.could_eat(0, k))
    }

    /// Something to eat falls in.
    pub fn feed(&mut self, at: Vec3) {
        for _ in 0..7 {
            let mut roll = || 0.5 * (self.dice.roll() - 0.5);
            let at = at + Vec3::new(roll(), roll(), roll());
            self.crumbs.push(Crumb { at, left: 40.0 });
        }
        let many = self.crumbs.len();
        self.crumbs.drain(..many.saturating_sub(60));
    }

    /// A hand pushes one of them, with so many newton seconds.
    pub fn poke(&mut self, n: usize, on: Vec3, with: Vec3) {
        self.struck(n, on, with);
        let f = &mut self.fish[n];
        if !matches!(f.mood, Mood::Stunned) && f.swims() {
            f.mood = Mood::Flees(HAND);
            f.until = self.now + 2.5;
            f.want = with.normalize_or(f.nose()) * self.breeds[f.breed].able.burst;
            if self.breeds[f.breed].genes.rare.puffs > 0.3 {
                f.blown = self.now + 7.0;
            }
        }
    }

    /// For tests: it wants that way out of the water, as fast as it can.
    #[cfg(test)]
    pub(super) fn flush(&mut self, n: usize, way: Vec3) {
        let burst = self.breed(n).able.burst;
        let f = &mut self.fish[n];
        (f.want, f.leaps, f.mood) = (way.normalize() * burst, true, Mood::Flees(HAND));
        f.until = self.now + 1.0;
    }

    /// For tests: it is hungry, whatever it had.
    #[cfg(test)]
    pub(super) fn ready(&mut self, n: usize) {
        let f = &mut self.fish[n];
        if self.now > f.since + 4.0 {
            f.hungry = f.hungry.min(0.0);
        }
    }

    /// For tests: one of them sees what nobody else does.
    #[cfg(test)]
    pub(super) fn startle(&mut self, n: usize) {
        self.fish[n].alarm = 1.0;
        self.fish[n].going *= 3.0;
    }

    /// For tests: how deep any two are in each other at most, against the
    /// length of the shorter.
    #[cfg(test)]
    pub(super) fn overlap(&self) -> f32 {
        let mut worst = 0.0f32;
        let solid = |f: &Live| {
            !matches!(
                f.mood,
                Mood::Gone
                    | Mood::Held(_)
                    | Mood::Hunts(_)
                    | Mood::Dying
                    | Mood::Dead
                    | Mood::Feeds
                    | Mood::Rivals(_)
            )
        };
        for a in 0..self.fish.len() {
            for b in a + 1..self.fish.len() {
                if !solid(&self.fish[a]) || !solid(&self.fish[b]) {
                    continue;
                }
                let long = self.breed(a).genes.long.min(self.breed(b).genes.long);
                let ((p, i), (q, j)) = (self.balls(a), self.balls(b));
                for (i, p) in p[..i].iter().enumerate() {
                    for (j, q) in q[..j].iter().enumerate() {
                        let far = p.distance(*q).max(1e-4);
                        let to = (*q - *p) / far;
                        let deep = self.reaches(a, i, to) + self.reaches(b, j, -to) - far;
                        if deep / long > 0.15 && std::env::var("TRACE").is_ok() {
                            let who = [a, b].map(|n| (self.fish[n].breed, self.fish[n].mood));
                            println!("{who:?} {:.2}", deep / long);
                        }
                        worst = worst.max(deep / long);
                    }
                }
            }
        }
        worst
    }

    fn breed(&self, n: usize) -> &Breed {
        &self.breeds[self.fish[n].breed]
    }

    /// How thick one is now, for whoever would swallow it.
    fn thick(&self, n: usize) -> f32 {
        let (f, b) = (&self.fish[n], self.breed(n));
        let ball = 0.67 + 1.6 * b.genes.rare.spines;
        mix(
            b.able.thick,
            b.genes.long * ball,
            f.puff * b.genes.rare.puffs,
        )
    }

    fn mouth(&self, n: usize) -> Vec3 {
        let f = &self.fish[n];
        f.at + f.nose() * MIDDLE * self.breed(n).genes.long
    }

    /// What one makes of what is about it.
    fn minds(&mut self, n: usize) {
        let now = self.now;
        let f = self.fish[n].clone();
        let b = *self.breed(n);
        let (g, able) = (&b.genes, &b.able);
        match f.mood {
            Mood::Held(_) | Mood::Dying | Mood::Dead => return,
            Mood::Gone => {
                if now > f.until {
                    self.comes(n);
                }
                return;
            }
            Mood::Stunned if now < f.until => {
                self.fish[n].want = Vec3::ZERO;
                return;
            }
            _ => {}
        }
        if !self.is_touched(n) {
            return;
        }
        let drowsy = g.way.hours.drowsy(self.hour, f.own);
        let long = g.long;
        let wet = f.at.y < 0.0;

        let holds = self.fish.iter().any(|o| o.mood == Mood::Held(n));

        // Whom it has to fear most, and whom it would like to have.
        let sees = 2.2 + 5.0 * long.min(1.2);
        // By night whoever lives by day is half blind.
        let dim = if g.way.hours == Hours::Diurnal {
            0.6
        } else {
            0.25
        };
        let sees =
            sees * (1.0 - dim * (1.0 - daylight(self.hour) * (0.10 * f.at.y.min(0.0)).exp()));
        let sees = sees * (1.0 - 0.85 * self.ink(f.at));
        let (mut fear, mut worst) = (None, 0.0f32);
        let (mut prey, mut best) = (None, f32::MAX);
        let own = self.pulled(n);
        let band = g.way.band(self.hour);
        let mut room = Vec3::ZERO;
        let mut drawn = None;
        for (k, o) in self.fish.iter().enumerate() {
            if k == n || !o.swims() {
                continue;
            }
            let d = o.at - f.at;
            let size = self.breed(k).genes.long;
            let far = d.length().max(1e-3);
            if o.breed == f.breed {
                // Those that do not keep together keep apart.
                let near = 2.4 * long;
                if g.way.shoals <= 1.0 && far < near {
                    room -= d / far * (1.0 - far / near);
                }
                continue;
            }
            // Many that keep the shape of one are feared as that one would be.
            if let Some(size) = self.looms(o.breed)
                && size > 0.45 * long
                && self.could_eat(n, k)
            {
                let off = self.schools[o.breed].mid.distance(f.at) - 0.5 * size;
                let much = 0.35 + 0.5 * (1.0 - off / (0.8 * sees));
                if off < 0.8 * sees && much > worst {
                    (fear, worst) = (Some(k), much);
                }
                continue;
            }
            // A lure over nobody that it can see: now and then one of them
            // goes to look at it.
            let lure = self.breed(k).genes.rare.lure * size;
            let curious = (now * 0.045 + 7.0 * f.own).fract() < 0.55;
            let still = matches!(o.mood, Mood::Waits | Mood::Acts(Habit::Feigns));
            if lure > 0.0 && still && curious && size > 1.5 * long && drowsy < 0.8 {
                let bait = self.mouth(k) + Vec3::Y * 0.7 * lure + o.nose() * 0.5 * lure;
                let to = bait - f.at;
                let near = to.length().max(1e-3);
                // What gives light is seen from further.
                let shines = self.breed(k).genes.glow.is_some_and(|g| g.lamp > 0.0);
                let seen = if shines { 10.0 } else { 6.5 };
                if near < seen && g.jaw.long * long < 0.25 {
                    drawn = Some(to / near * smooth(0.05, 0.4, near));
                }
            }
            let off = far - 0.45 * size;
            // Whoever lies still on the ground is not seen.
            let seen = o.mood != Mood::Waits || off < 0.35;
            // And one that passes for a fish is one, until it turns round.
            let fools = self.breed(k).able.fools * if o.shot < 0.1 { 1.0 } else { 0.0 };
            // Nor one that comes up slowly from behind, until late.
            let behind = d.dot(f.nose()) < -0.55 * far && o.stage != Stage::Strikes;
            let hidden = (0.75 * fools).max(if behind { 0.6 } else { 0.0 });
            // Nor what is under sand or in a hole; and of one with a long
            // neck only the head is seen.
            let sneaks = if o.stage == Stage::Strikes {
                0.0
            } else {
                0.6 * self.breed(k).genes.habits.keen(Habit::Sneaks)
            };
            // What hides by it, it does see.
            let lee = if g.habits.has(Habit::Feigns) {
                0.0
            } else {
                0.95 * o.mind.risen.lee
            };
            let hidden = hidden.max(0.9 * o.mind.hid).max(sneaks).max(lee);
            let seen = seen && off < sees * (1.0 - hidden);
            if off < sees && seen && self.could_eat(k, n) && !self.stands(n, k) {
                let comes = (-d / far).dot(o.going / size.max(0.3)).max(0.0);
                let after = o.mood == Mood::Hunts(n);
                let much = (1.0 - off / sees) * (0.25 + 0.75 * g.way.shy)
                    + 0.25 * comes.min(1.5)
                    + if after { 0.6 } else { 0.0 };
                if much > worst {
                    (fear, worst) = (Some(k), much);
                }
            }
            let hungry = now > f.hungry && drowsy < 0.75 && !holds;
            // Where two are set on each other they do not lose each other.
            let far_off = if self.level.is_some() { 6.0 } else { 1.8 };
            // It does not go after them to where it cannot live.
            let within = o.at.y < 3.0 - band[0] && o.at.y > -band[1] - 4.0;
            let within = within || self.level.is_some() || g.way.floor > 0.9;
            // And whoever comes for it, it turns on, if it can.
            let turns = o.mood == Mood::Hunts(n) && self.could_eat(k, n);
            let within = within && (o.mind.hid.max(lee) < 0.6 || off < 0.6 * long);
            // Weed does not go after anybody: `feigns` has its own way.
            let within = within && f.mood != Mood::Acts(Habit::Feigns);
            if (hungry || turns && !holds) && within && off < far_off * sees && self.dares(n, k) {
                // The near, the slow, and those before its nose.
                let ahead = d.dot(f.nose()) / far;
                let cost = off * (1.6 - 0.6 * ahead) + 2.0 * self.breed(k).able.cruise;
                // Not one in the thick of it; one that bleeds; and the one
                // it has its eye on already.
                let cost = cost + 0.35 * o.among - 3.0 * o.harm;
                // Rather a small one than one that is as strong as itself.
                let cost = cost + 5.0 * (self.breed(k).able.mass / able.mass).min(2.0);
                let squid = self.breed(k).genes.rare.arms > 0.1;
                let cost = cost
                    - if squid {
                        5.0 * g.habits.keen(Habit::Squids)
                    } else {
                        0.0
                    };
                let cost = cost - if turns { 12.0 } else { 0.0 };
                let cost = cost - if f.mood == Mood::Hunts(k) { 2.5 } else { 0.0 };
                if cost < best && self.clear(f.at, o.at) {
                    (prey, best) = (Some(k), cost);
                }
            }
            // Of what is large one keeps a little off.
            let near = 0.5 * (size + long);
            if far < near && self.breed(k).able.mass > 0.3 * able.mass {
                room -= d / far * (1.0 - far / near);
            }
        }

        // Blood makes hungry.
        let scent = if g.way.hunts > 0.4 && !holds {
            self.smells(f.at)
        } else {
            None
        };
        if scent.is_some() {
            // Some lose their heads over it, and are not afraid any more.
            let mad = g.habits.keen(Habit::Frenzies);
            self.fish[n].hungry -= 0.35 + 3.0 * mad;
            worst *= 1.0 - 0.6 * mad;
        }
        let lies = g.way.floor > 0.9;
        let mut mood = if drowsy > 0.6 {
            Mood::Drowsy
        } else {
            Mood::Calm
        };
        let pace = able.cruise * mix(1.0, 0.28, drowsy) * (0.75 + 0.5 * f.own);
        // Whoever has taken more than is good for it is slow for a while.
        let full = g.habits.keen(Habit::Gorges) * smooth(15.0, 45.0, f.hungry - now);
        let pace = pace * (1.0 - 0.6 * full);
        // In water that is too warm or too cold for it, all of it goes slower.
        let ails = self
            .water
            .warmth(f.at.y)
            .map_or(0.0, |t| 1.0 - g.way.bears(t));
        let pace = pace * (1.0 - 0.55 * ails);
        // By itself it goes on as it went, a little to one side and then to
        // the other, at the depth it likes.
        let t = now * 0.13 + 40.0 * f.own;
        let shared = if g.way.shoals > 1.0 { 0.0 } else { 1.0 };
        let turn = 0.9 * (t * 1.7).sin() + 0.6 * (t * 3.1 + 2.0).sin();
        let ahead = f.want.normalize_or(f.nose());
        let level = Vec3::new(ahead.x, 0.0, ahead.z).normalize_or(Vec3::X);
        let aside = Vec3::new(-level.z, 0.0, level.x);
        // It goes up and down all the time between the depths it lives at;
        // and whoever keeps to the ground sleeps on it.
        let hides = drowsy > 0.6 && g.way.floor > 0.4;
        let whim = if hides {
            0.0
        } else {
            0.5 + 0.45 * (t * 0.9).sin()
        };
        // And what is large stays under water with all of it.
        let likes = self.likes(&g.way, f.at, whim).min(-0.2 * long);
        let suits = if self.level.is_some() {
            Vec3::ZERO
        } else {
            self.water.suits(f.at, band, g.way.floor)
        };
        let shape = self.schools[f.breed].shape;
        let shared = if shape == Shape::Loose { 2.5 } else { shared };
        let mut way = level + aside * turn * 0.10 * (0.4 + shared);
        way += suits * 1.2;
        // And to where its own sort of place is.
        way += self.water.draws(f.at, g.way.place) * 0.7;
        way.y = ((likes - f.at.y) / (1.0 + 2.0 * long.min(3.5))).clamp(-0.9, 0.9);
        let mut speed = if hides { 0.15 * pace } else { pace };
        // With its own: what they want of it counts more than its own whim.
        way += own.way * 1.5;
        if let Some(theirs) = own.speed {
            let pace = pace
                * if self.schools[f.breed].shape == Shape::Ball {
                    1.5
                } else {
                    1.0
                };
            speed = mix(pace, theirs.max(0.5 * pace), 0.45);
        }
        if let (Some(at), true) = (scent, own.speed.is_none() && !lies) {
            way += (at - f.at).normalize_or_zero() * 1.2;
        }
        way += room * 1.6;

        // A crumb, if it is small enough for whoever likes such things; and
        // what is dead, for whoever likes that.
        let small = g.jaw.long * long < 0.3;
        // For what needs no chase a hungry one wakes up.
        let wakes = if now > f.hungry { 1.1 } else { 0.75 };
        if drowsy < wakes && !lies && !holds {
            let mouth = self.mouth(n);
            let crumbs = self.crumbs.iter().filter(|_| small);
            let crumbs = crumbs.map(|c| (c.at, c.at.distance(f.at)));
            let near = crumbs.min_by(|a, b| a.1.total_cmp(&b.1));
            let near = near.filter(|k| k.1 < 7.0);
            let eats = g.way.hunts > 0.3 || (small && g.way.shoals < 20.0 && long > 0.2);
            let dead = self.remains(f.at).filter(|k| {
                let far = if now < f.feasts { 25.0 } else { 13.0 };
                // Not what has sunk to where it cannot live.
                let deep = -band[1] - 4.0 > k.0.y && self.level.is_none();
                eats && !deep && k.1 < far && (now < f.feasts || now + 25.0 > f.hungry || small)
            });
            if let Some((at, far)) = dead.or(near).filter(|_| now > f.yields) {
                mood = Mood::Feeds;
                way = (at - mouth).normalize_or(way) + room * 0.5;
                speed = able.cruise * mix(0.5, 1.8, smooth(0.3 * long, 2.0 + long, far));
                // Who is there already? The stronger eats, the weaker goes
                // round it and waits; two alike have it out; and what is very
                // small is not worth the trouble and steals in between.
                if let Some(k) = self.rival(n, at).filter(|_| dead.is_some()) {
                    let (mine, other) = (self.rank(n), self.rank(k));
                    let size = self.breed(k).genes.long;
                    if other > 1.5 * mine && other < 60.0 * mine {
                        let off = f.at - at;
                        let round = Vec3::new(-off.z, 0.0, off.x).normalize_or(Vec3::X);
                        let wide = 1.1 * size + 0.8 * long;
                        let out = ((wide - off.length()) / wide).clamp(-1.0, 1.0);
                        way = round + off.normalize_or(Vec3::Y) * out * 1.6;
                        speed = 0.8 * able.cruise;
                    } else if other > mine / 1.5 && far < size + long && f.wind > 0.5 {
                        let f = &mut self.fish[n];
                        (f.mood, f.until) = (Mood::Rivals(k), now + 1.5);
                    }
                }
            }
            let robs = g.way.hunts > 0.4 && now > f.yields && now + 20.0 > f.hungry;
            if let Some(k) = self.to_rob(n).filter(|_| robs && f.wind > 0.5) {
                let f = &mut self.fish[n];
                if !matches!(f.mood, Mood::Rivals(_)) {
                    (f.mood, f.until) = (Mood::Rivals(k), now + 4.0);
                }
            }
        }

        if let Some(to) = drawn.filter(|_| matches!(mood, Mood::Calm) && worst < 0.42) {
            way = to * 1.6 + own.way * 0.35 + room;
            speed = 0.8 * able.cruise;
        }

        // One that lies on the ground waits there, and moves on now and then.
        if lies && (now % f.moves_on > 6.0 || f.moves_on > 1e6) {
            mood = Mood::Waits;
            speed = 0.0;
        }

        // What it does that others do not, if nothing else is to be done.
        let calm = matches!(mood, Mood::Calm | Mood::Drowsy)
            && prey.is_none()
            && drawn.is_none()
            && scent.is_none();
        let act = if holds {
            None
        } else {
            self.acts(n, drowsy, calm, worst)
        };
        self.fish[n].mind.pose = None;
        if let Some(doing) = &act {
            mood = Mood::Acts(doing.habit);
            (way, speed) = (doing.way + room * 0.4, doing.speed);
            self.fish[n].mind.pose = doing.pose;
        }
        let touches = act.as_ref().is_some_and(|d| d.habit.touches());
        let free = act.as_ref().is_some_and(|d| d.free);
        // At home, or on its way there, it need not flee.
        let safe = act.is_some() && worst > 0.30;

        let mut backs = g.way.jets > 0.5 && act.as_ref().is_none_or(|d| d.pose.is_none());
        if let Some(k) = prey.filter(|_| now > f.feasts) {
            let plan = self.after(n, k);
            // One that lies sees only what comes near.
            if !lies || plan.stage != Stage::Stalks {
                mood = Mood::Hunts(k);
                (way, speed, backs) = (plan.way + room * 0.3, plan.speed, plan.backs);
            }
            let f = &mut self.fish[n];
            if plan.stage != f.stage {
                (f.stage, f.since) = (plan.stage, now);
                // Drawn up like a spring, a long loose body lets go at once.
                let springs = match able.kills {
                    Kills::Snags => 0.7,
                    _ => 0.0,
                };
                let springs = g.habits.keen(Habit::Springs).max(springs);
                if plan.stage == Stage::Strikes {
                    f.going += f.nose() * springs * able.burst;
                }
            }
            // Not for ever.
            if !matches!(f.mood, Mood::Hunts(_)) {
                f.until = now + 22.0;
            } else if now > f.until {
                f.hungry = now + 9.0 + 12.0 * f.own;
            }
        }
        // Fright goes from one to the next, and a little is lost each time.
        let alarm = worst
            .max(0.90 * own.alarm - 0.02)
            .max(0.90 * f.alarm - 0.01);
        (self.fish[n].alarm, self.fish[n].among) = (alarm, own.among);
        if let Mood::Rivals(k) = self.fish[n].mood
            && now < self.fish[n].until
            && self.fish[k].swims()
        {
            mood = Mood::Rivals(k);
            way = (self.fish[k].at - self.mouth(n)).normalize_or(way);
            speed = 0.75 * able.burst;
            self.fish[n].opens = 0.5;
        }
        let mut leaps = false;
        if matches!(mood, Mood::Hunts(_))
            && self.fish[n].stage == Stage::Strikes
            && g.habits.has(Habit::Breaches)
        {
            leaps = true;
        }
        if let Some(k) = fear.filter(|_| worst > 0.42 && !safe) {
            leaps = false;
            mood = Mood::Flees(k);
            let from = f.at - self.fish[k].at;
            let away = from.normalize_or(Vec3::X);
            // Aside of where it is coming, not before it.
            let theirs = self.fish[k].going.normalize_or(Vec3::ZERO);
            let off = (away - theirs * away.dot(theirs) * 0.7).normalize_or(away);
            way = if own.speed.is_some() {
                // Its own are safety: it parts with them, and closes again.
                self.parts_for(n, k) * mix(0.7, 1.6, worst) + own.way * 1.1
            } else {
                off * 1.4
            } + room;
            speed = able.burst * mix(0.6, 1.0, smooth(0.42, 0.9, worst));
            if let Some(roof) = self.shelter(n, k) {
                // Off from the hunter first, and to the roof as far as that is
                // the same way; under it, it stays there.
                let to = roof - f.at;
                let there = smooth(3.0 * long + 0.3, long, to.length());
                way = way.normalize_or(Vec3::Y) * mix(0.8, 0.1, there) + to.normalize_or(Vec3::Y);
                speed *= mix(1.0, smooth(0.0, 2.0 * long + 0.3, to.length()), there);
            }
            backs = g.way.jets > 0.5;
            self.may_dazzle(n, k);
            // Poison is for whoever is close behind.
            let close =
                !g.habits.has(Habit::Blights) || self.mouth(k).distance(f.at) < 1.2 + 1.5 * long;
            if worst > 0.55 && close {
                self.may_ink(n);
            }
            if g.rare.puffs > 0.3 && worst > 0.55 {
                self.fish[n].blown = now + 6.0;
            }
            // Whoever has wings, and is not far below, goes out by the top.
            let up = -f.at.y;
            let flies = able.taxis().powi(2) > able.glides(self.pull());
            if flies && up < 3.0 {
                // Not out of the world: the further out, the more inwards.
                let out = f.at.x.hypot(f.at.z) / self.water.reach;
                let home = -Vec3::new(f.at.x, 0.0, f.at.z).normalize_or_zero();
                way = way.normalize_or(home) + home * 2.4 * smooth(0.25, 0.75, out);
                way.y = 0.75;
                leaps = true;
            }
        } else if alarm > 0.45
            && worst <= 0.42
            && own.speed.is_some()
            && !matches!(mood, Mood::Hunts(_))
        {
            // It has seen nothing, but it has seen them start.
            speed = able.burst * mix(0.4, 0.8, smooth(0.45, 0.9, alarm));
        } else if mood == Mood::Flees(HAND) || matches!(f.mood, Mood::Flees(HAND)) && now < f.until
        {
            mood = f.mood;
            way = f.want;
            speed = able.burst;
        } else if able.leaps(self.pull()) > 0.55 * long
            && long < 2.0
            && g.way.day[0] < 5.0
            && self.level.is_none()
            && matches!(mood, Mood::Calm)
        {
            // Large and quick ones leap by themselves, now and then.
            let t = (now * (0.024 + 0.012 * f.own) + f.own).fract();
            // Most of it at dusk and at dawn.
            let off = (self.hour - 6.5).abs().min((self.hour - 19.5).abs());
            if t < 0.03 + 0.07 * (1.0 - off).max(0.0) {
                let up = -f.at.y;
                way = level + Vec3::Y * if t < 0.014 && up < 3.0 { -0.8 } else { 1.7 };
                speed = able.burst;
                leaps = true;
            }
        }

        way += self.shuns_nets(n);
        speed *= 1.0 - 0.62 * f.mind.risen.numb;

        // Out of the way of stone, of the wall of the world, and of the top.
        let ahead = way.normalize_or(f.nose());
        let look = 0.7 * long + 0.8 * f.going.length() + 0.3;
        for (at, half) in self.water.rocks.iter().filter(|_| !touches) {
            let to = *at - f.at;
            let along = to.dot(ahead);
            if along < 0.0 || along > look + half {
                continue;
            }
            let off = to - ahead * along;
            let near = half + 0.25 * long + 0.2;
            if off.length() < near {
                way -= off.normalize_or(Vec3::NEG_Y) * 1.6 * (1.0 - off.length() / near);
            }
        }
        let far = f.at.x.hypot(f.at.z) / self.water.reach;
        let wall = smooth(0.74, 0.96, far);
        way -= Vec3::new(f.at.x, 0.0, f.at.z).normalize_or_zero() * 2.6 * wall;
        let then = f.at + ahead * look;
        if !lies && !touches {
            let low = self.water.ground(then.x, then.z) + 0.18 * long + 0.1;
            way.y += 1.8 * smooth(0.5 * long + 0.5, 0.0, then.y - low);
        }
        if !leaps && !free {
            way.y -= 1.8 * smooth(-0.3 - 0.6 * long.min(3.5), 0.0, then.y);
        }
        let strikes = matches!(mood, Mood::Hunts(_)) && self.fish[n].stage == Stage::Strikes;
        let steep = if leaps || strikes || free { 1.4 } else { 0.75 };
        let mut way = way.normalize_or(f.nose());
        let flat = way.x.hypot(way.z).max(0.05);
        way.y = way.y.clamp(-steep * flat, steep * flat);
        let f = &mut self.fish[n];
        f.mood = mood;
        f.leaps = leaps;
        f.backs = backs;
        if wet {
            f.want = way.normalize() * speed;
        }
    }

    fn pull(&self) -> f32 {
        self.water.pull.get() as f32
    }

    /// Whether there is no stone between two places.
    fn clear(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let long = d.length().max(1e-3);
        self.water.rocks.iter().all(|(at, half)| {
            let t = ((*at - a).dot(d) / long).clamp(0.0, long);
            (a + d / long * t).distance(*at) > *half
        })
    }

    /// One that was eaten is another now, that comes in from outside.
    fn comes(&mut self, n: usize) {
        // To its own, if there are any left, and by where it can live.
        let breed = self.fish[n].breed;
        let own = self.fish.iter().find(|o| o.breed == breed && o.swims());
        let own = own.map(|o| o.at);
        let mut at = self.settles(breed, 0.86, 0.93);
        for _ in 0..5 {
            let other = self.settles(breed, 0.86, 0.93);
            if own.is_some_and(|p| p.distance(other) < p.distance(at)) {
                at = other;
            }
        }
        let way = self.breeds[breed].genes.way;
        at.y = self.likes(&way, at, 0.5);
        let turn = at.z.atan2(at.x);
        let yaw = turn + PI;
        let f = &mut self.fish[n];
        f.at = at;
        f.mind.risen = risen::Risen::NEW;
        (f.headless, f.yields, f.scar) = (false, 0.0, (Vec3::ZERO, 0.0));
        f.yaw = yaw;
        (f.pitch, f.roll, f.puff, f.blown) = (0.0, 0.0, 0.0, 0.0);
        f.going = f.nose() * 0.3;
        f.want = f.going;
        f.mood = Mood::Calm;
        (f.harm, f.alarm, f.wind, f.taken) = (0.0, 0.0, 1.0, 0.0);
        (f.hungry, f.feasts, f.rolling) = (self.now + 15.0 + 40.0 * f.own, 0.0, 0.0);
    }

    /// What its body does of that.
    fn moves(&mut self, n: usize) {
        let now = self.now;
        let pull = self.pull();
        if matches!(self.fish[n].mood, Mood::Dying | Mood::Dead) {
            self.is_dead(n);
        }
        let (sunk, lies) = (self.sinks_dead(n), self.lies(n));
        let b = *self.breed(n);
        let (g, able) = (&b.genes, &b.able);
        let long = g.long;
        let tight = self.schools[self.fish[n].breed].shape == Shape::Ball;
        let f = &mut self.fish[n];
        if matches!(f.mood, Mood::Gone | Mood::Held(_)) {
            return;
        }
        let dead = matches!(f.mood, Mood::Dying | Mood::Dead);
        let limp = f.mood == Mood::Stunned || dead;
        // How much of it is in the water, and how much of its tail.
        // On its side it is not as high.
        let lying = 1.0 - 0.6 * f.roll.sin().abs();
        let half = 0.5 * (able.thick * lying).max(long * 0.6 * f.pitch.sin().abs());
        let wet = smooth(half, -half, f.at.y);
        let tail = f.at - f.nose() * 0.65 * long;
        let grip = smooth(0.10 * long, -0.06 * long, tail.y);

        // Its own muscle. A squid pushes the other way, and by strokes.
        let fore = f.nose() * if f.backs { -1.0 } else { 1.0 };
        let speed = f.going.dot(fore);
        let blown = f.puff * g.rare.puffs;
        let taxis = f.leaps && wet < 0.6 && able.wings > 0.0;
        let top = if taxis { able.taxis() } else { able.burst };
        let want = if limp {
            0.0
        } else {
            f.want.length().min(top) * (1.0 - 0.85 * blown)
        };
        let want = if taxis { 1.2 * top } else { want };
        // Nobody swims his hardest for long: some seconds, and then he must
        // get his breath back for three times as many. A wound slows too.
        let easy = 1.5 * able.cruise;
        let hard = ((want - easy) / (able.burst - easy).max(0.05)).clamp(0.0, 1.0);
        f.wind =
            (f.wind + STEP * if hard > 0.0 { -hard / 8.0 } else { 1.0 / 24.0 }).clamp(0.0, 1.0);
        let best =
            mix(easy, top.max(easy), smooth(0.0, 0.20, f.wind)) * (1.0 - 0.45 * f.harm.min(1.0));
        let want = if taxis { want } else { want.min(best) };
        // Who blows water goes by thrusts, and glides between: it cannot tell
        // from one moment what the whole stroke will come to.
        let blows = g.way.jets > 0.5;
        f.mean += (speed - f.mean) * STEP * if blows { 1.4 } else { 60.0 };
        let keen = if blows { 1.5 } else { 3.5 };
        let needs = able.mass * keen * (want - f.mean) + able.drags * want.max(f.mean).powi(2);
        let steady = needs.clamp(0.0, able.force(f.mean.max(0.0)));
        let force = steady * if blows { spouts(f.phase) } else { 1.0 };
        // Skimming, the lower lobe alone is enough, while it is in at all.
        let force = force * if taxis { grip.powf(0.25) } else { grip };
        let mut push = fore * force;
        let holds = f.want.length() < 0.6 * speed && !limp;

        // The water: little along its body, much across it, and more if it is
        // a ball, or puts out its fins to stop.
        let along = f.nose() * f.going.dot(f.nose());
        let across = f.going - along;
        // Of one that skims, only the edge of its tail is in it.
        let skims = if taxis { 0.05 } else { 1.0 };
        let stops = if holds { 5.0 } else { 0.0 };
        let body = able.drags * (1.0 + 14.0 * blown + stops) * skims;
        let flat = 0.5 * SEA * 0.9 * able.thick * long * 0.8 * skims;
        // It never stops more than there is, however quick a small one is.
        let held = |much: f32, v: Vec3| {
            let much = much * v.length() * wet / able.mass;
            v * much / (1.0 + much * STEP)
        };
        push -= (held(body, along) + held(flat, across)) * able.mass;
        // Nothing that slow is stopped by its square.
        push -= f.going * able.mass * 0.25 * wet * skims;

        // One that holds itself some way is moved by its fins alone.
        let pose = f
            .mind
            .pose
            .filter(|_| !limp && matches!(f.mood, Mood::Acts(_)));
        if let Some(pose) = pose {
            push += (pose.drift - f.going) * able.mass * 5.0 * wet;
        }

        // The pull on what it weighs, and the water that bears it. A ball
        // has swallowed water, which weighs nothing in water.
        let heavy = able.mass * pull;
        let weighs = if dead { sunk } else { g.way.sinks };
        push.y -= heavy * (1.0 - wet / (1.0 + weighs));
        // What is a little too heavy is carried by its fins as it goes.
        let sinks = heavy * g.way.sinks * wet;
        if !limp && f.mood != Mood::Waits {
            let bears = 0.5 * SEA * f.going.length_squared() * able.wings.max(0.01 * long * long);
            push.y += sinks.min(bears + 0.25 * sinks);
        }
        // And that edge, at such a speed, holds the rest of it up.
        if taxis {
            let edge = 0.5 * SEA * f.going.length_squared() * 0.02 * able.fins;
            // It rides on it: too deep it is lifted, too high it is let down.
            let fast = smooth(1.35, 1.65, f.going.length_squared() / able.glides(pull));
            push.y += edge.min(1.6 * heavy) * grip - push.y.max(0.0) * 0.8 * (1.0 - fast);
            push.y -= able.mass * 12.0 * f.going.y * grip * (1.0 - fast);
        }
        // In the air wide fins bear it, if it is fast enough.
        if wet < 0.5 && !limp && able.wings > 0.0 {
            let level = Vec3::new(f.going.x, 0.0, f.going.z).length_squared();
            let bears = heavy * level / able.glides(pull);
            if bears > 0.3 * heavy || taxis {
                // Fast enough, it pulls up, to about as high as it is
                // worth its while.
                let most = mix(2.6, 1.0, smooth(0.15, 0.9, f.at.y));
                push.y += bears.min(most * heavy) * (1.0 - wet);
                push.y -= able.mass * 1.2 * f.going.y;
                push -= f.going * 0.085 * able.mass;
            }
        }
        f.going += push / able.mass * STEP;
        f.at += f.going * STEP;

        // Here the world ends, in the air as well.
        let far = f.at.x.hypot(f.at.z);
        if far > self.water.reach {
            let out = Vec3::new(f.at.x, 0.0, f.at.z) / far;
            f.at -= out * (far - self.water.reach);
            f.going -= out * 1.3 * f.going.dot(out).max(0.0);
        }

        // It turns as fast as it goes, and a little by its fins alone.
        // Nobody changes his mind with all of his body at once: who is not in
        // haste comes round to it, the larger the more slowly.
        let haste = f.leaps
            || match f.mood {
                Mood::Flees(_) | Mood::Rivals(_) => true,
                Mood::Hunts(_) => f.stage == Stage::Strikes,
                // Hunted together, each has to be where the others are.
                _ => tight,
            };
        if haste {
            f.steers = f.want;
        } else {
            let rate = 4.6 / (0.55 + 0.45 * long.sqrt());
            f.steers += (f.want - f.steers) * (1.0 - (-rate * STEP).exp());
        }
        let aim = f.steers * if f.backs { -1.0 } else { 1.0 };
        let (to, up) = if wet < 0.35 && !limp {
            // In the air it lies along its way.
            let v = f.going;
            let lift = if taxis && grip > 0.05 {
                // Its nose up, its wings out, its tail still at work below.
                0.24
            } else if able.wings > 0.0 && v.length_squared() > able.glides(pull) * 0.4 {
                0.10
            } else {
                (v.y / v.x.hypot(v.z).max(0.3)).atan()
            };
            (f.yaw, lift)
        } else {
            (
                aim.z.atan2(aim.x),
                (aim.y / aim.x.hypot(aim.z).max(1e-3)).atan(),
            )
        };
        let quick = f.going.length() / long;
        let most = (able.turns * quick + able.pivots).min(7.0) * (1.0 - 0.7 * blown);
        // By its fins alone it turns about as fast, however large.
        let (to, up, most) = match pose {
            Some(p) => (p.yaw, p.pitch, most.max(2.6 / (1.0 + 0.12 * long))),
            None => {
                // After a turn over it is as it was before.
                f.pitch = (f.pitch + PI).rem_euclid(TAU) - PI;
                (to, up, most)
            }
        };
        let off = (to - f.yaw + PI).rem_euclid(TAU) - PI;
        // What is right above it or below is to no side of it.
        let aside = if pose.is_none() && wet >= 0.35 {
            smooth(0.0, 0.4, aim.x.hypot(aim.z) / aim.length().max(1e-6))
        } else {
            1.0
        };
        let off = off * aside;
        let turn = if limp || aim.length_squared() < 1e-6 {
            f.turning * 0.97
        } else if haste {
            (off * 3.5).clamp(-most, most)
        } else {
            most * (off * 2.8 / most).tanh()
        };
        let eases = if haste { [10.0, 3.5] } else { [9.0, 2.8] };
        let eases = 1.0 - (-STEP * mix(eases[0], eases[1], smooth(0.2, 3.0, long))).exp();
        f.turning += (turn - f.turning) * eases;
        f.yaw = (f.yaw + f.turning * STEP).rem_euclid(TAU);
        let up = if f.mood == Mood::Waits { 0.0 } else { up };
        let tilts = most * ((up - f.pitch) * 2.8 / most).tanh();
        if limp {
            f.nodding = 0.0;
        } else {
            f.nodding = if haste {
                ((up - f.pitch).clamp(-most, most) * 3.0).clamp(-most, most)
            } else {
                f.nodding + (tilts - f.nodding) * eases
            };
            f.pitch += f.nodding * STEP;
        }
        // The head turns first; the bend runs back along it as fast as the
        // water goes by, and the tail comes last.
        let along = f.going.length().max(0.25 * able.cruise) / long;
        let bend = 1.35 * (0.55 * mix(f.turning, turn, 0.6) / along / 1.35).tanh();
        let first = 1.0 - (-STEP * mix(11.0, 3.8, smooth(0.2, 3.0, long))).exp();
        let then = 1.0 - (-STEP * (1.7 * quick + 1.8)).exp();
        f.bends[0] += (bend - f.bends[0]) * first;
        f.bends[1] += (f.bends[0] - f.bends[1]) * then;
        // Struck, it rolls over; well, it rights itself, and leans into its
        // turns as far as it has wings to do it with.
        f.rolling *= 0.985;
        if dead {
            // Nothing holds it upright any more: it goes over, on its side
            // or on its back, and its head hangs.
            let t = if f.mood == Mood::Dead {
                9.0
            } else {
                now - f.since
            };
            let to = lies * smooth(0.5, 3.5, t) * if f.own < 0.5 { -1.0 } else { 1.0 };
            let off = (to - f.roll + PI).rem_euclid(TAU) - PI;
            f.rolling += (off * 2.2 - f.rolling) * 2.0 * STEP;
            let hangs = if sunk > 0.0 { -0.45 } else { 0.20 };
            let lies_on = f.at.y < self.water.ground(f.at.x, f.at.z) + able.thick;
            let hangs = if lies_on { 0.0 } else { hangs };
            f.pitch += (hangs * smooth(0.5, 4.0, t) - f.pitch) * 0.9 * STEP;
            f.turning *= 0.985;
        }
        let leans = -0.30 * (f.turning * quick).clamp(-2.5, 2.5) * (1.0 - g.way.flaps) + g.way.tips;
        let leans = pose.map_or(leans, |p| p.roll + g.way.tips);
        if !limp {
            let back = ((leans - f.roll + PI).rem_euclid(TAU) - PI) * 3.0;
            f.rolling += (back - f.rolling) * 4.0 * STEP;
        }
        f.roll += f.rolling * STEP;

        // What of it moves by itself.
        let force = if blows { steady } else { force };
        let shown = if taxis {
            3.0 * able.burst
        } else {
            force.min(able.drags * able.burst.powi(2))
        };
        let hard = if taxis {
            1.0
        } else {
            (shown / (able.drags * able.burst.powi(2))).sqrt()
        };
        f.hard += (hard - f.hard) * 5.0 * STEP;
        let aims = if f.backs { 1.0 } else { -1.0 };
        f.aims += (aims - f.aims) * 4.0 * STEP;
        let beat = if blows {
            able.strokes(f.hard, long)
        } else {
            able.beat(f.hard.max(0.12) * able.burst, long) * if taxis { 2.2 } else { 1.0 }
        };
        if !limp {
            f.phase = (f.phase + beat * STEP).rem_euclid(TAU * 10.0);
        }
        let ball = if now < f.blown { 1.0 } else { 0.0 };
        f.puff += (ball - f.puff) * STEP * if ball > f.puff { 5.5 } else { 0.9 };
        f.struck *= 0.97;
    }

    /// How hard it blows, and which way the water goes.
    pub fn jet(&self, n: usize) -> (f32, Vec3) {
        let (f, b) = (&self.fish[n], self.breed(n));
        if b.genes.way.jets <= 0.5 || !f.there() {
            return (0.0, Vec3::ZERO);
        }
        let to = f.nose() * f.aims.signum();
        (spouts(f.phase) / 6.0 * (0.3 + 0.7 * f.hard), to)
    }

    /// Who is where someone else is, and what is where stone is.
    fn meets(&mut self) {
        let many = self.fish.len();
        let balls: Vec<_> = (0..many).map(|n| self.balls(n)).collect();
        let solid = |f: &Live| !matches!(f.mood, Mood::Gone | Mood::Held(_));
        // Whoever eats of one that is dead is at it, and not beside it.
        let feeds = |a: &Live, b: &Live| a.mood == Mood::Feeds && b.mood == Mood::Dead;
        let wide = |s: &Self, n: usize| {
            let g = &s.breed(n).genes;
            g.long * (0.62 + 0.7 * g.rare.arms + g.rare.bill)
        };
        for a in 0..many {
            if !solid(&self.fish[a]) {
                continue;
            }
            for b in a + 1..many {
                if !solid(&self.fish[b]) {
                    continue;
                }
                let near = wide(self, a) + wide(self, b);
                if self.fish[a].at.distance_squared(self.fish[b].at) > near * near {
                    continue;
                }
                // One that is about to be swallowed goes in, not off.
                let (one, two) = (&self.fish[a], &self.fish[b]);
                if feeds(one, two)
                    || feeds(two, one)
                    || self.fish[a].mood == Mood::Hunts(b) && self.fish[a].jaw > 0.3
                    || self.fish[b].mood == Mood::Hunts(a) && self.fish[b].jaw > 0.3
                {
                    continue;
                }
                let mut worst: Option<Touch> = None;
                for (i, p) in balls[a].0[..balls[a].1].iter().enumerate() {
                    for (j, q) in balls[b].0[..balls[b].1].iter().enumerate() {
                        let d = *q - *p;
                        let far = d.length().max(1e-4);
                        let to = d / far;
                        let reach = self.reaches(a, i, to) + self.reaches(b, j, -to);
                        let deep = reach - far;
                        if deep > worst.as_ref().map_or(0.0, |w| w.deep) {
                            let on = *p + to * (self.reaches(a, i, to) - 0.5 * deep);
                            worst = Some(Touch { to, deep, on });
                        }
                    }
                }
                if let Some(touch) = worst {
                    self.parts(a, b, &touch);
                }
            }
            self.on_stone(a, &balls[a]);
        }
    }

    /// Two that touch: the lighter gives way more, and what they had of
    /// speed against each other is shared by their weight.
    fn parts(&mut self, a: usize, b: usize, t: &Touch) {
        let (ma, mb) = (self.breed(a).able.mass, self.breed(b).able.mass);
        let share = mb / (ma + mb);
        // Not all at once, or they would jump.
        let off = t.to * t.deep * 0.50;
        self.fish[a].at -= off * share;
        self.fish[b].at += off * (1.0 - share);
        let closing = (self.fish[a].going - self.fish[b].going).dot(t.to);
        if closing > 0.0 {
            let blow = (1.0 + SPRING) * closing / (1.0 / ma + 1.0 / mb);
            self.struck(a, t.on, -t.to * blow);
            self.struck(b, t.on, t.to * blow);
        }
        if self.fish[a].mood == Mood::Rivals(b) {
            self.quarrel(a, b);
        } else if self.fish[b].mood == Mood::Rivals(a) {
            self.quarrel(b, a);
        }
    }

    /// One has a blow of so many newton seconds at a place.
    fn struck(&mut self, n: usize, on: Vec3, blow: Vec3) {
        let now = self.now;
        let b = *self.breed(n);
        let (long, able) = (b.genes.long, &b.able);
        let f = &mut self.fish[n];
        // Its own muscle takes what it can of that while its flesh gives.
        let holds = if f.mood == Mood::Stunned {
            0.0
        } else {
            able.force(0.0)
        };
        let much = blow.length();
        let lasts = (0.12 * long / (much / able.mass).max(0.1)).min(0.25);
        let left = (much - 0.5 * holds * lasts).max(0.6 * much);
        let by = blow.normalize_or_zero() * left / able.mass;
        f.going += by;
        // Off its middle, it is turned by it.
        let arm = on - f.at;
        let spin = arm.cross(by) / (0.09 * long * long);
        f.turning = (f.turning - 0.5 * spin.y).clamp(-9.0, 9.0);
        f.rolling = (f.rolling + 0.35 * spin.dot(f.nose())).clamp(-9.0, 9.0);
        f.struck = f.struck.max(by.length());
        // What throws a body faster than it could throw itself stuns it.
        let hard = by.length() > 0.9 * able.burst && by.length() > 1.2;
        if hard {
            f.harm += 0.10 * by.length() / able.burst;
        }
        if hard && f.swims() {
            f.mood = Mood::Stunned;
            f.until = now + 1.5 + 0.8 * by.length().min(4.0);
        }
    }

    fn on_stone(&mut self, n: usize, (balls, many): &([Vec3; MOST_BALLS], usize)) {
        // Stone has a hole in it for whoever lives there.
        let f = &self.fish[n];
        let home = f.mind.home.map_or(f32::MAX, |h| h.0.distance(f.at));
        let g = &self.breed(n).genes;
        let hole = g.habits.has(Habit::Dens)
            && home < 0.9 * g.long
            && (f.mind.hid > 0.03 || matches!(f.mood, Mood::Acts(Habit::Dens)));
        let mut worst: Option<Touch> = None;
        let mut deepest = |t: Touch| {
            if t.deep > worst.as_ref().map_or(0.0, |w| w.deep) {
                worst = Some(t);
            }
        };
        for (i, p) in balls[..*many].iter().enumerate() {
            let ground = self.water.ground(p.x, p.z);
            if p.y < ground + self.breed(n).genes.long {
                let up = self.water.slope(p.x, p.z);
                // Under sand it is as deep as it has dug itself in.
                let reach = self.reaches(n, i, -up) * (1.0 - 0.95 * self.fish[n].mind.hid);
                let deep = reach - (p.y - ground) * up.y;
                deepest(Touch {
                    to: up,
                    deep,
                    on: *p,
                });
            }
            for (at, half) in self.water.rocks.iter().filter(|_| !hole) {
                let d = *p - *at;
                let far = d.length().max(1e-3);
                let to = d / far;
                if far < half + self.breed(n).genes.long {
                    let deep = half + self.reaches(n, i, -to) - far;
                    deepest(Touch { to, deep, on: *p });
                }
            }
        }
        let Some(t) = worst else {
            return;
        };
        self.fish[n].at += t.to * t.deep * 0.5;
        // A stone never pushes anyone down into the ground, such as one that
        // comes out of its hole.
        if !hole {
            let at = self.fish[n].at;
            self.fish[n].at.y = at.y.max(self.water.ground(at.x, at.z) + 0.001);
        }
        let into = -self.fish[n].going.dot(t.to);
        if into > 0.0 {
            let mass = self.breed(n).able.mass;
            if into > 0.5 {
                self.struck(n, t.on, t.to * into * (1.0 + SPRING) * mass);
            }
            let f = &mut self.fish[n];
            let still = -f.going.dot(t.to);
            f.going += t.to * still.max(0.0);
        }
        // Stone holds what lies on it.
        let f = &mut self.fish[n];
        if matches!(f.mood, Mood::Waits | Mood::Stunned | Mood::Dead) {
            f.going *= 0.93;
        }
    }

    /// Where a piece is missing from one, and half how wide, in metres.
    pub fn scar(&self, n: usize) -> Option<(Vec3, f32)> {
        let f = &self.fish[n];
        let g = &self.breed(n).genes;
        // It closes as it heals.
        let wide = f.scar.1 * g.long * smooth(0.0, 0.12, f.harm);
        let at = Bent::of(g, &self.held(n)).bend(f.scar.0) * g.long;
        (wide > 0.0).then_some((f.at + f.turn() * at, wide))
    }

    /// How one is held now.
    pub fn held(&self, n: usize) -> Motion {
        let (f, b) = (&self.fish[n], self.breed(n));
        let (g, able) = (&b.genes, &b.able);
        let time = self.now + 60.0 * f.own;
        let down = f.turn().inverse() * Vec3::NEG_Y;
        if matches!(f.mood, Mood::Dying | Mood::Dead) {
            let t = if f.mood == Mood::Dead {
                DIES
            } else {
                self.now - f.since
            };
            let mut m = Motion::dies(g, t, f.own, time);
            (m.phase, m.puff, m.down) = (f.phase, f.puff, down);
            if f.taken > 0.0 {
                // It is eaten from the tail on, or from where its head was.
                (m.cut, m.part) = if f.headless {
                    (f.taken, 2)
                } else {
                    (1.0 - f.taken, 1)
                };
            } else if let Some(cut) = self.stub(n) {
                (m.cut, m.part) = (cut, 1);
            }
            return m;
        }
        let speed = f.hard * able.burst;
        let mut m = Motion::swims(g, able, speed, f.bends[0], f.phase, time);
        m.after = f.bends[1];
        m.jaw = m.jaw.max(f.jaw);
        m.puff = f.puff;
        m.shot = f.shot;
        m.trail = smooth(0.0, 0.8 * able.burst, f.going.length());
        m.aims = f.aims;
        if f.backs {
            m.apart *= 0.4;
        } else if f.shot > 0.05 {
            // The others open to take what the two bring in.
            m.apart += 0.5 * f.shot;
        }
        // Held some way, it does not swim: its fins stir, and its tail hardly.
        if f.mind.pose.is_some() {
            m.sway = m.sway.min(0.018);
            m.flap = m.flap.max(0.22);
            m.fold = 0.0;
        }
        m.fold *= 1.0 - f.mind.spread;
        m.trail *= 1.0 - 0.8 * f.mind.spread;
        m.apart += 0.5 * f.mind.spread;
        m.curve += f.mind.curls[0];
        m.after += f.mind.curls[1];
        let gapes = g.habits.keen(Habit::Gapes);
        m.jaw = m.jaw.max(0.55 * gapes * (0.5 + 0.5 * (time * 1.5).sin()));
        // In the air wings are held out and still.
        let dry = smooth(0.0, 0.3 * g.long, f.at.y);
        if able.wings > 0.0 && f.leaps {
            m.fold = mix(m.fold, 0.0, dry);
            m.flap *= 1.0 - dry;
        }
        if matches!(f.mood, Mood::Stunned) {
            (m.sway, m.flap, m.fold, m.jaw) = (0.02, 0.05, 0.1, 0.35);
        }
        if let Mood::Held(_) = f.mood {
            // It throws itself about, until it cannot any more.
            let left = smooth(1.0, 0.6, f.harm) * smooth(0.5, 0.0, f.taken);
            m.sway = 0.02 + 0.11 * left;
            m.curve = 0.9 * left * (self.now * 13.0 + 6.0 * f.own).sin();
            m.after = 0.9 * left * (self.now * 13.0 + 6.0 * f.own - 1.1).sin();
            (m.jaw, m.fold, m.flap) = (0.45, 0.3, 0.4 * left);
            (m.limp, m.down) = (1.0 - left, down);
            if f.taken > 0.0 {
                (m.cut, m.part) = (f.taken.min(1.0), 2);
            }
        }
        let shakes = self
            .fish
            .iter()
            .enumerate()
            .find(|o| o.1.mood == Mood::Held(n));
        if let Some((k, o)) = shakes.filter(|o| o.1.grip == Grip::Arms) {
            // Its tentacles and its arms go by what they have hold of.
            let (at, turn) = self.gripped(k, n);
            let prey = self.breed(k);
            let left = 1.0 - o.taken;
            // Once the arms have it, the two that caught it let go, unless it
            // is one that has to be held with all there is.
            let heavy = prey.able.mass > 0.3 * able.mass && o.harm < 1.0;
            let gives = if heavy {
                0.0
            } else {
                smooth(1.5, 2.6, self.now - o.since)
            };
            (m.holds, m.coils) = (1.0 - gives, smooth(0.35, 0.95, o.drawn));
            (m.prey, m.axis) = (at, turn * Vec3::X);
            m.round = 0.46 * prey.able.thick / g.long;
            m.reach = 0.42 * left * prey.genes.long / g.long;
            // About the middle of what is left of it.
            let mid = MIDDLE - 0.5 * (1.0 + o.taken);
            let eats = smooth(1.0, 2.0, o.drawn);
            m.prey += m.axis * mid * eats * prey.genes.long / g.long;
        }
        if g.rare.arms > 0.1 {
            // It keeps its head still for what it does with its arms.
            let still = 1.0 - 0.85 * f.shot.max(m.holds).max(m.coils).min(1.0);
            (m.curve, m.after) = (m.curve * still, m.after * still);
        }
        let shakes = shakes.map(|o| o.1);
        if let Some(o) = shakes.filter(|o| o.grip == Grip::Teeth && o.harm < 1.0) {
            // It shakes what it has in its teeth.
            m.curve += 0.55 * (self.now * 12.0).sin() * smooth(0.0, 0.3, self.now - o.since);
            m.sway += 0.03;
        }
        if f.stage == Stage::Stalks
            && b.able.kills == Kills::Snags
            && matches!(f.mood, Mood::Hunts(_))
        {
            // As a snake, it draws itself up before it lunges.
            m.sway *= 1.5;
        }
        if f.mood == Mood::Waits {
            (m.sway, m.flap, m.fold) = (0.004, 0.04, 0.0);
        }
        if let Some(cut) = self.stub(n).filter(|_| m.part == 0) {
            (m.cut, m.part) = (cut, 1);
        }
        m
    }
}
