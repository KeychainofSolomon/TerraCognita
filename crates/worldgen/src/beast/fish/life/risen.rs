//! What comes of two that neither of them had.
//!
//! The ten kinds in `hybrids/second.rs` each have a habit that follows from
//! what both parents are, though neither has it. What such a habit does to
//! others is here, and it is asked from the other's side: whoever thinks asks
//! first what the water about it does to it (`is_touched`). So nobody has to
//! know of all others who could reach it.
//!
//! None of it is a wonder. A shoal looms because it keeps in step and in
//! shape; a cloud stings because there is poison in it.

use super::acts::{Doing, Pose, Stuff, level, yaw_of};
use super::hunt::Grip;
use super::school::Shape;
use super::{HAND, Mood, STEP, Sea, mix, smooth};
use crate::beast::fish::habits::Habit;
use glam::Vec3;
use std::f32::consts::TAU;

/// Seconds between two flashes, two nets, and until a tail has grown again.
const FLASHES: f32 = 14.0;
const NETS: f32 = 26.0;
/// How long it blows before it goes up through the ring.
const RINGS: f32 = 7.0;
const GROWS: f32 = 80.0;
/// Where a tail comes off, and how far away a wounded one is noticed.
const SHEDS: f32 = 0.56;
const NOTICES: f32 = 14.0;
/// How far off one that shelters others keeps a hunter, in its own lengths.
const WARDS: f32 = 1.5;

/// What one remembers of these.
#[derive(Clone, Copy, Debug)]
pub struct Risen {
    /// How well it is hidden by another, and how numb with cold it is.
    pub lee: f32,
    pub numb: f32,
    /// When it last flashed, dropped its tail, or was at its net.
    flashed: f32,
    shed: f32,
    pub(super) netted: f32,
}

impl Risen {
    pub(super) const NEW: Risen = Risen {
        lee: 0.0,
        numb: 0.0,
        flashed: f32::MIN,
        shed: f32::MIN,
        netted: f32::MIN,
    };
}

impl Sea {
    fn keen(&self, n: usize, on: Habit) -> f32 {
        self.breed(n).genes.habits.keen(on)
    }

    /// What the water about one does to it. Whether it can still think.
    pub(super) fn is_touched(&mut self, n: usize) -> bool {
        let b = *self.breed(n);
        let long = b.genes.long;
        let (at, breed) = (self.fish[n].at, self.fish[n].breed);
        let (mut lee, mut numb) = (0.0f32, 0.0f32);
        // Whoever is at home in ice does not mind the cold.
        let feels = 1.0 - b.genes.way.bears(-1.0);
        let afraid = self.fish[n].alarm > 0.25;
        let mut calls = false;
        let mut warded = None;
        for o in self.fish.iter().filter(|o| o.breed != breed || !afraid) {
            if !o.swims() {
                continue;
            }
            let a = &self.breeds[o.breed];
            let far = o.at.distance(at);
            if o.breed == breed {
                // One that goes for something calls the others.
                calls |= matches!(o.mood, Mood::Hunts(_)) && far < 14.0;
                continue;
            }
            let size = a.genes.long;
            let cold = a.genes.habits.keen(Habit::Chills);
            if cold > 0.0 {
                numb = numb.max(cold * feels * smooth(3.4 * size + 0.6, 1.1 * size, far));
            }
            if afraid && far < 0.95 * size && long < 0.5 * size && self.hosts(o) {
                lee = 1.0;
            }
            // It goes for whoever hunts by it, as one does that has a brood.
            if a.genes.habits.has(Habit::Shelters)
                && matches!(self.fish[n].mood, Mood::Hunts(_))
                && far < WARDS * size
                && b.able.mass < 1.5 * a.able.mass
            {
                warded = Some(o.at);
            }
        }
        // It is what it breathes that does it.
        let blight = self.cloud(self.mouth(n), |s| s == Stuff::Blight);
        // Whoever has poison in it has the cure in it.
        let immune = [Habit::Blights, Habit::Poisons]
            .iter()
            .any(|h| b.genes.habits.has(*h));
        let now = self.now;
        let f = &mut self.fish[n];
        let risen = &mut f.mind.risen;
        risen.lee += (lee - risen.lee) * 0.25;
        risen.numb += (numb - risen.numb) * 0.12;
        if calls && b.genes.habits.has(Habit::Drives) && now > f.feasts {
            f.hungry = f.hungry.min(now);
        }
        if let Some(from) = warded {
            // It has had enough of it for a while, and goes.
            (f.mood, f.until) = (Mood::Flees(HAND), now + 1.8);
            f.want = (f.at - from).normalize_or(Vec3::X) * b.able.burst;
            f.hungry = now + 25.0;
            return false;
        }
        if blight > 0.18 && !immune {
            f.mood = Mood::Stunned;
            f.until = now + 2.0;
            f.want = Vec3::ZERO;
            f.harm = (f.harm + 0.10 * blight).min(0.8);
            return false;
        }
        true
    }

    /// Whether one is a roof over others now.
    fn hosts(&self, o: &super::Live) -> bool {
        let habits = &self.breeds[o.breed].genes.habits;
        habits.has(Habit::Shelters) || o.mood == Mood::Acts(Habit::Feigns)
    }

    /// Where a small one that flees from `from` can hide: under one that
    /// shelters, or by what looks like weed, and may not be.
    pub(super) fn shelter(&self, n: usize, from: usize) -> Option<Vec3> {
        let f = &self.fish[n];
        let long = self.breed(n).genes.long;
        let roofs = self.fish.iter().enumerate().filter(|(k, o)| {
            let size = self.breed(*k).genes.long;
            let far = o.at.distance(f.at);
            let small = long < 0.5 * size && far < 1.2 + 1.6 * size;
            // It must be there before the hunter is, and not past it.
            let (to, hunter) = (o.at - f.at, self.fish[from].at - f.at);
            let open = to.dot(hunter) < 0.35 * far * hunter.length() || far < 0.8 * size;
            let first = far < self.fish[from].at.distance(o.at);
            let could = *k != from && o.breed != f.breed && small && o.swims();
            could && open && first && self.hosts(o)
        });
        let (k, o) = roofs.min_by(|a, b| {
            let far = |o: &super::Live| o.at.distance_squared(f.at);
            far(a.1).total_cmp(&far(b.1))
        })?;
        let b = self.breed(k);
        let turn = 40.0 * f.own;
        let place = Vec3::new(turn.sin(), 0.0, turn.cos()) * 0.36 * b.genes.long;
        Some(o.at + place - Vec3::Y * (0.5 * b.able.thick + 0.6 * long))
    }

    /// How long the thing is that a shoal makes of itself now, if it does.
    pub(super) fn looms(&self, breed: usize) -> Option<f32> {
        let s = &self.schools[breed];
        let long = self.breeds[breed].genes.long;
        (s.shape == Shape::Giant).then(|| long * 1.5 * (s.many as f32).sqrt())
    }

    /// Where one of many has its place in that: along it, and up and to the
    /// side of its middle.
    pub(super) fn place_in(&self, n: usize) -> Vec3 {
        let breed = self.fish[n].breed;
        let s = &self.schools[breed];
        let long = self.looms(breed).unwrap_or(1.0);
        let before = self.fish[..n]
            .iter()
            .filter(|o| o.breed == breed && o.swims());
        let k = before.count() as f32;
        let u = (k + 0.5) / s.many.max(1) as f32;
        let v = 2.0 * (k * 0.618_034).fract() - 1.0;
        let w = 2.0 * (k * 0.754_878).fract() - 1.0;
        // A body like an almond, and a tail that forks.
        let up = if u < 0.78 {
            v * 0.21 * (TAU * 0.5 * (u / 0.78).powf(0.75)).sin()
        } else {
            v.signum() * (u - 0.78) * 1.05
        };
        Vec3::new(0.5 - u, up, 0.05 * w) * long
    }

    /// Off from a wall of bubbles.
    pub(super) fn shuns_nets(&self, n: usize) -> Vec3 {
        if self.breed(n).able.mass > 40.0 || self.breed(n).genes.habits.has(Habit::Nets) {
            return Vec3::ZERO;
        }
        let at = self.fish[n].at;
        let mut off = Vec3::ZERO;
        for p in self.puffs.iter().filter(|p| p.what == Stuff::Net) {
            let d = at - p.at;
            let far = d.length().max(0.05);
            off += level(d) / far * smooth(0.9, 0.1, far);
        }
        off.clamp_length_max(1.6)
    }

    /// Whether one goes round a shoal and blows, before it goes up through
    /// it.
    pub(super) fn nets(&self, n: usize, school: usize, off: f32) -> bool {
        let f = &self.fish[n];
        let b = self.breed(n);
        if !b.genes.habits.has(Habit::Nets) || self.schools[school].many < 4 {
            return false;
        }
        match f.stage {
            super::Stage::Circles => self.now - f.since < RINGS,
            super::Stage::Stalks => {
                self.now - f.mind.risen.netted > NETS && off < 1.6 * b.genes.long + 2.5
            }
            _ => false,
        }
    }

    /// And it blows, while it goes round.
    pub(super) fn may_net(&mut self, n: usize) {
        let Mood::Hunts(k) = self.fish[n].mood else {
            return;
        };
        let school = self.fish[k].breed;
        if self.fish[n].stage != super::Stage::Circles || !self.nets(n, school, 0.0) {
            return;
        }
        self.fish[n].mind.risen.netted = self.now;
        if (self.steps + n as u32).is_multiple_of(9) {
            let at = self.mouth(n);
            self.stirs(Stuff::Net, at, Vec3::Y * 0.4, 0.22);
        }
    }

    /// All its light at once, into the eyes of whoever is about to have it.
    pub(super) fn may_dazzle(&mut self, n: usize, by: usize) {
        let keen = self.keen(n, Habit::Dazzles);
        let now = self.now;
        let (at, long) = (self.fish[n].at, self.breed(n).genes.long);
        // Not too early: it has only the one.
        let near = self.mouth(by).distance(at) < 0.8 + 1.4 * long;
        if keen <= 0.0 || !near || now - self.fish[n].mind.risen.flashed < FLASHES {
            return;
        }
        self.fish[n].mind.risen.flashed = now;
        for k in 0..self.fish.len() {
            let other = self.fish[k].breed != self.fish[n].breed && self.fish[k].swims();
            let to = at - self.mouth(k);
            // Only who looks at it, and is not blind to it by day.
            let looks = to.dot(self.fish[k].nose()) > 0.0;
            if other && looks && to.length() < 3.0 + 3.0 * long && self.could_eat(k, n) {
                let f = &mut self.fish[k];
                (f.mood, f.until) = (Mood::Stunned, now + 1.4 + 1.8 * keen);
                f.hungry = now + 14.0;
            }
        }
    }

    /// How bright its flash still is, from 0 to 1.
    pub fn flash(&self, n: usize) -> f32 {
        smooth(1.3, 0.0, self.now - self.fish[n].mind.risen.flashed)
    }

    /// Whether one that is caught leaves its tail and is gone.
    pub(super) fn sheds(&mut self, by: usize, k: usize) -> bool {
        let now = self.now;
        if !self.breed(k).genes.habits.has(Habit::Sheds)
            || now - self.fish[k].mind.risen.shed < GROWS
        {
            return false;
        }
        let from = self.fish[by].at;
        let b = *self.breed(k);
        let aside = self.fish[k].turn() * Vec3::Z * (self.dice.roll() - 0.5);
        self.drops(k, SHEDS, false, aside * 0.8);
        let f = &mut self.fish[k];
        f.mind.risen.shed = now;
        let away = (f.at - from).normalize_or(f.nose());
        (f.mood, f.until) = (Mood::Flees(by), now + 2.5);
        f.going += away * b.able.burst * 0.6;
        f.want = away * b.able.burst;
        let at = f.at;
        self.bleeds(at - away * 0.3 * b.genes.long, 0.4);
        true
    }

    /// How much there is of one whose tail is off: it grows again.
    pub fn stub(&self, n: usize) -> Option<f32> {
        let since = self.now - self.fish[n].mind.risen.shed;
        (since < GROWS).then(|| mix(SHEDS, 1.0, smooth(0.15 * GROWS, GROWS, since)))
    }

    /// Whether it still is a wound.
    pub fn is_raw(&self, n: usize) -> bool {
        self.now - self.fish[n].mind.risen.shed < 0.12 * GROWS
    }

    /// To whoever is hurt, and to it with its mouth: it cleans the wound,
    /// and that closes sooner.
    pub(super) fn mends(&mut self, n: usize) -> Option<Doing> {
        let keen = self.keen(n, Habit::Mends);
        if keen <= 0.0 {
            return None;
        }
        let f = &self.fish[n];
        let (at, long) = (f.at, self.breed(n).genes.long);
        let hurt = (0..self.fish.len()).filter(|k| {
            let o = &self.fish[*k];
            *k != n && o.harm > 0.06 && o.swims() && o.at.distance(at) < NOTICES
        });
        let k = hurt.min_by(|a, b| {
            let far = |k: &usize| self.fish[*k].at.distance_squared(at);
            far(a).total_cmp(&far(b))
        })?;
        let size = self.breed(k).genes.long;
        // Each has its own place about it.
        let turn = self.now * 0.35 + 40.0 * f.own;
        let round = Vec3::new(turn.cos(), 0.25 * (1.7 * turn).sin(), turn.sin());
        let place = self.fish[k].at + round * (0.34 * size + 0.8 * long);
        let to = place - at;
        let far = to.length();
        let able = &self.breed(n).able;
        let speed = mix(0.4 * able.cruise, 0.8 * able.burst, smooth(0.0, 3.0, far));
        if far < 0.4 * size + 1.5 * long {
            let o = &mut self.fish[k];
            // It is asked for ten times a second.
            o.harm = (o.harm - 0.007 * keen).max(0.0);
        }
        Some(Doing {
            habit: Habit::Mends,
            way: to / far.max(1e-3),
            speed,
            pose: None,
            free: true,
        })
    }

    /// To the small that are hunted, and between them and whoever hunts them.
    pub(super) fn wards(&mut self, n: usize) -> Option<Doing> {
        let b = self.breed(n);
        if !b.genes.habits.has(Habit::Shelters) {
            return None;
        }
        let (at, long) = (self.fish[n].at, b.genes.long);
        let hunts = self.fish.iter().filter_map(|h| {
            let Mood::Hunts(k) = h.mood else {
                return None;
            };
            let small = self.breed(k).genes.long < 0.5 * long;
            let light = self.breeds[h.breed].able.mass < 1.5 * b.able.mass;
            let far = self.fish[k].at.distance(at);
            (small && light && far < NOTICES).then_some((h.at.lerp(self.fish[k].at, 0.5), far))
        });
        let (to, far) = hunts.min_by(|a, b| a.1.total_cmp(&b.1))?;
        Some(Doing {
            habit: Habit::Shelters,
            way: (to - at) / far.max(0.1),
            speed: b.able.burst * mix(0.5, 1.0, smooth(0.5, 3.0, far)),
            pose: None,
            free: false,
        })
    }

    /// Stands on its tail on the ground, as weed does, and sways as that does.
    pub(super) fn feigns(&mut self, n: usize) -> Option<Doing> {
        let b = *self.breed(n);
        if !b.genes.habits.has(Habit::Feigns) {
            return None;
        }
        let f = &self.fish[n];
        let long = b.genes.long;
        let ground = self.water.ground(f.at.x, f.at.z);
        // It wants room above it, and leaves now and then.
        let moves_on = (self.now * 0.008 + f.own).fract() > 0.8;
        if moves_on || ground > -1.25 * long || f.at.y - ground > 3.0 * long {
            return None;
        }
        let sways = 0.16 * (self.now * 0.7 + 6.0 * f.own).sin();
        let high = ground + 0.62 * long;
        // Whoever comes to look at the lamp is before its mouth by then; its
        // neck alone goes for it.
        let (now, stands) = (self.now, f.nose().y > 0.85);
        if stands && now > f.hungry && now > f.feasts {
            let mouth = self.mouth(n);
            let near = |k: &usize| self.fish[*k].at.distance(mouth);
            let who = (0..self.fish.len()).filter(|k| near(k) < 0.42 * long);
            let who = who.filter(|k| self.could_eat(n, *k));
            if let Some(k) = who.min_by(|a, b| near(a).total_cmp(&near(b))) {
                let far = near(&k);
                self.fish[n].opens = 0.9;
                if far < 0.28 * long && self.dice.roll() < 0.25 {
                    self.takes(n, k, Grip::Teeth);
                    return None;
                }
            }
        }
        let f = &self.fish[n];
        Some(Doing {
            habit: Habit::Feigns,
            way: Vec3::Y,
            speed: 0.0,
            pose: Some(Pose {
                drift: Vec3::Y * (high - f.at.y).clamp(-0.6, 0.6),
                yaw: yaw_of(level(f.nose()).normalize_or(Vec3::X)),
                pitch: 1.40 + sways,
                roll: 0.0,
            }),
            free: true,
        })
    }

    /// Now and then its breath is seen.
    pub(super) fn may_chill(&mut self, n: usize) {
        let long = self.breed(n).genes.long;
        if self.keen(n, Habit::Chills) > 0.0
            && self.fish[n].swims()
            && self.dice.roll() < 1.6 * STEP
        {
            let mut roll = || self.dice.roll() - 0.5;
            let off = Vec3::new(roll(), 0.6 * roll(), roll()) * 2.4 * long;
            let at = self.fish[n].at + off;
            self.stirs(Stuff::Frost, at, Vec3::NEG_Y * 0.1, 0.35 + 0.5 * long);
        }
    }
}
