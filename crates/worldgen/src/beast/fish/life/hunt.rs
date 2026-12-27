//! Who eats whom, and how that is done.
//!
//! How one kills is not said of any of them: it follows from what is in its
//! mouth and about it (`Kills::by`), so that every young one of two kinds has
//! a way of its own.
//!
//! - *Gulps*: what fits in goes in whole. Most fish do only this.
//! - *Sucks*: one that lies still, and opens so wide and so fast that the
//!   water before it goes in, with whoever is in it (monkfish).
//! - *Shears*: bony blades that go past each other. What does not fit in is
//!   cut in two (Dunkleosteus).
//! - *Snags*: many small hooked teeth that let nothing out. It lunges as a
//!   snake does, holds on, shakes, and works it down head first (frilled
//!   shark).
//! - *Grasps*: two tentacles shoot out and bring it in; eight arms fold about
//!   it, and a beak in their middle does the rest (squid).
//! - *Crushes*: a beak for what is hard, that takes bites (puffer).
//!
//! A hunt has its steps too: it looks for one, comes nearer unseen, from
//! below and behind if it can, strikes with all it has for a second or two,
//! and must get its breath back. Who strikes into a crowd often has nothing,
//! for it cannot keep its eye on one.
//!
//! *How deep a bite goes* is reckoned (`Sea::wound`): the newtons it is made
//! with, against how much of its edge meets flesh at once and what that flesh
//! withstands. Blades cut as scissors do, a little at a time, and bone armour
//! stops most of it. What goes all the way through cuts in two; anything less
//! takes a piece out. So two of a size do not kill each other at one blow:
//! they turn on each other, trade bites or a hold, and the one that is worse
//! off breaks away.
//!
//! What is caught fights as hard as its muscle lets it, and may get off,
//! wounded. Wounds bleed, blood is smelled, and what has lost too much of it
//! dies: it cramps, gasps, rolls over, pales and goes limp; then it rises or
//! sinks, as it is lighter or heavier than water, until others have eaten it.

use super::acts::Stuff;
use super::{HAND, MIDDLE, Mood, STEP, Sea, mix, smooth};
use crate::beast::fish::habits::Habit;
use crate::beast::fish::swim::Bent;
use crate::beast::fish::{Genes, Motion};
use glam::{Quat, Vec3};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kills {
    Gulps,
    Sucks,
    Shears,
    Snags,
    Grasps,
    Crushes,
}

impl Kills {
    pub const ALL: [Kills; 6] = [
        Kills::Gulps,
        Kills::Sucks,
        Kills::Shears,
        Kills::Snags,
        Kills::Grasps,
        Kills::Crushes,
    ];

    pub fn by(g: &Genes) -> Self {
        let j = &g.jaw;
        // How long its foremost teeth are, against its mouth.
        let blades = j.teeth * (1.0 + j.front) / j.long;
        if g.rare.arms > 0.1 {
            Kills::Grasps
        } else if g.way.floor > 0.9 {
            Kills::Sucks
        } else if g.rare.claws > 0.1 {
            Kills::Snags
        } else if j.whorl > 0.0 {
            Kills::Shears
        } else if blades > 0.22 && j.many < 12.0 {
            if j.long > 0.09 {
                Kills::Shears
            } else {
                Kills::Crushes
            }
        } else if j.teeth > 0.005 && j.many >= 9.0 && j.front < 0.45 {
            Kills::Snags
        } else {
            Kills::Gulps
        }
    }
}

/// Which step of a hunt it is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Stalks,
    Strikes,
    /// Out of breath.
    Rests,
    /// Round about them, until it is its turn.
    Circles,
}

/// By what one is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Grip {
    Teeth,
    Arms,
    /// It is in the mouth already.
    Mouth,
}

/// Half of one that was cut in two.
#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub breed: usize,
    pub at: Vec3,
    pub turn: Quat,
    pub front: bool,
    /// Where along it the cut is; and that moves on as it is eaten.
    pub cut: f32,
    going: Vec3,
    spin: Vec3,
    pub age: f32,
    curve: f32,
}

/// Blood in the water.
#[derive(Clone, Copy, Debug)]
pub struct Blood {
    pub at: Vec3,
    pub much: f32,
    pub age: f32,
}

/// Seconds for which blood is seen, and smelled.
pub const BLEEDS: f32 = 7.0;
/// Seconds of dying, and of being dead before it is gone by itself.
pub const DIES: f32 = 5.5;
const LIES: f32 = 140.0;
/// How many pieces there are at most.
const MOST: usize = 16;

/// What a hunter does next.
pub(super) struct Plan {
    pub way: Vec3,
    pub speed: f32,
    pub backs: bool,
    pub stage: Stage,
}

impl Sea {
    /// Whether one could kill and eat another at all.
    pub(super) fn could_eat(&self, n: usize, k: usize) -> bool {
        let (a, b) = (self.breed(n), self.breed(k));
        if self.fish[n].breed == self.fish[k].breed
            || !self.fish[k].swims()
            || a.genes.way.hunts <= 0.0
            // Nobody eats the one that mends it.
            || b.genes.habits.has(Habit::Mends)
        {
            return false;
        }
        let thick = self.thick(k);
        let heavy = b.able.mass / a.able.mass;
        let long = b.genes.long / a.genes.long;
        match a.able.kills {
            Kills::Gulps | Kills::Sucks => {
                // Some have eyes larger than their mouths.
                let more = 1.0 + 0.4 * a.genes.habits.keen(Habit::Gorges);
                thick < 0.8 * a.able.gape * more && heavy < 0.6
            }
            // Blades need not have all of it in the mouth.
            Kills::Shears => heavy < 1.3,
            Kills::Snags => thick < 0.85 * a.able.gape && long < 0.75,
            // Whatever its arms get about, even if that is heavier than it.
            Kills::Grasps => heavy < 5.0 && thick < 1.1 * a.genes.long * a.genes.rare.arms,
            Kills::Crushes => heavy < 0.05,
        }
    }

    /// How a hunter goes about it, with one it has its eye on.
    /// What one bite of one does to another, `f` of the way back on it: how
    /// deep it goes, in metres, and how much harm that is, where 1 kills.
    pub(super) fn wound(&self, by: usize, on: usize, f: f32) -> (f32, f32) {
        let (a, b) = (self.breed(by), self.breed(on));
        // Pascals. Single shark's teeth took 8 to 42 N to go through scales
        // and flesh of a sheepshead, on some square centimetres; squid is
        // softer, and bone is bone.
        let hide = if f < b.genes.rare.armour || (b.genes.rare.shell > 0.5 && f > 0.17) {
            1.2e6
        } else if b.genes.rare.arms > 0.1 {
            6.5e4
        } else {
            1.5e5
        };
        let wide = if a.genes.rare.arms > 0.1 {
            // Its beak, and not the ring of its arms.
            0.024 * a.genes.long
        } else {
            a.able.gape
        };
        // How much of its edge is at work at once.
        let edge = match a.able.kills {
            Kills::Shears => 0.12,
            Kills::Grasps => 0.30,
            _ => 0.45,
        };
        let thick = b.able.thick;
        let deep = (a.able.bite / (hide * edge * wide))
            .min(0.6 * wide)
            .min(thick);
        let piece = 1000.0 * 0.5 * wide * wide.min(thick) * deep / b.able.mass;
        (deep, 1.4 * piece + 0.3 * deep / thick)
    }

    /// How two would come out of it that go for each other: over 1, the first
    /// does more to the other than that to it.
    fn odds(&self, n: usize, k: usize) -> f32 {
        let does = |a: usize, b: usize| {
            // A hold is many bites.
            let many = if self.breed(a).able.kills == Kills::Grasps {
                14.0
            } else {
                1.0
            };
            many * self.wound(a, b, 0.6).1 * (1.0 - self.fish[a].harm)
        };
        does(n, k) / does(k, n).max(1e-4)
    }

    /// Whether it turns on one that could kill it, and does not flee.
    pub(super) fn stands(&self, n: usize, k: usize) -> bool {
        self.fish[n].harm < 0.45 && self.could_eat(n, k) && self.odds(n, k) > 0.22
    }

    /// Whether it would go for another: at who can bite back, only if it does
    /// not come off too badly.
    pub(super) fn dares(&self, n: usize, k: usize) -> bool {
        self.could_eat(n, k) && (!self.could_eat(k, n) || self.stands(n, k))
    }

    /// One is bitten, `f` of the way back, and not in two.
    fn bitten(&mut self, by: usize, k: usize, f: f32, share: f32) {
        let much = share * self.wound(by, k, f).1 * (0.7 + 0.6 * self.dice.roll());
        let b = *self.breed(k);
        let turn = self.fish[k].turn();
        let from = self.mouth(by);
        let wide = self.breed(by).able.gape.min(b.able.thick);
        let o = &mut self.fish[k];
        let on = o.at + turn * Vec3::X * (MIDDLE - f) * b.genes.long;
        let out = (from - on).normalize_or(Vec3::Y);
        o.harm += much;
        o.alarm = 1.0;
        if share >= 1.0 {
            // Where the piece is missing, in its own lengths.
            let skin = turn.inverse() * out * 0.45 * b.able.thick / b.genes.long;
            let at = Vec3::new(MIDDLE - f, 0.0, 0.0) + Vec3::new(0.0, skin.y, skin.z);
            o.scar = (at, 0.45 * wide / b.genes.long);
        }
        let bleeds = (0.3 + 1.4 * much).min(1.0);
        self.bleeds(on + out * 0.4 * b.able.thick, bleeds);
        if much > 0.12 {
            self.bleeds(on, bleeds);
        }
    }

    pub(super) fn after(&self, n: usize, k: usize) -> Plan {
        let (f, o) = (&self.fish[n], &self.fish[k]);
        let b = self.breed(n);
        let (g, able, long) = (&b.genes, &b.able, b.genes.long);
        let to = o.at - f.at;
        let off = to.length().max(1e-3);
        let since = self.now - f.since;
        let ready = f.wind > 0.45;
        let mut plan = Plan {
            way: to / off,
            speed: able.cruise,
            backs: false,
            stage: f.stage,
        };
        // How near it must be to strike.
        let strikes = match able.kills {
            Kills::Snags => 1.15 * long + 0.2,
            // From its middle: half its body, and then its arms.
            Kills::Grasps => (0.45 + 1.41 * g.rare.arms) * long,
            Kills::Sucks => 0.95 * long + 0.05,
            _ => 2.3 * long + 0.7,
        };
        // Those that hunt together go in one after the other.
        let pack: Vec<usize> = (0..self.fish.len())
            .filter(|h| {
                let h = &self.fish[*h];
                let same = matches!(h.mood, Mood::Hunts(p) if self.fish[p].breed == o.breed);
                h.breed == f.breed && same
            })
            .collect();
        let school = &self.schools[o.breed];
        // Whoever drives does so for a while, or nobody gets to the far side.
        let drives = g.habits.has(Habit::Drives);
        let takes = if drives { 9.0 } else { 3.5 };
        let turn = (self.now / takes) as usize % pack.len().max(1);
        // And it does not begin before one of them is there.
        let mine = f.at - school.mid;
        let there = |h: &usize| (self.fish[*h].at - school.mid).dot(mine) < -0.3 * mine.length();
        let holds = drives && pack.len() > 1 && !pack.iter().any(there);
        let leads = pack.get(turn) == Some(&n);
        // Nor do they, on their way there.
        let placed = drives && !leads && pack.get(turn).is_some_and(there);
        let waits = pack.len() > 1 && (school.many > 5 || drives) && (!leads || holds);
        let nets = self.nets(n, o.breed, off);
        let ready_there = off < strikes && ready && to.dot(f.nose()) > 0.55 * off;
        // Those that chase keep at it for a while; the others have one try.
        let lasts = match able.kills {
            Kills::Gulps | Kills::Shears | Kills::Crushes => 4.0,
            _ => 1.9,
        };
        plan.stage = match f.stage {
            Stage::Strikes if since > lasts || f.wind < 0.08 => Stage::Rests,
            // It went past it.
            Stage::Strikes if since > 0.4 && to.dot(f.nose()) < -0.2 * long => Stage::Rests,
            Stage::Strikes => Stage::Strikes,
            Stage::Rests if since < 1.6 + 1.6 * f.own || !ready => Stage::Rests,
            // Whoever waits for what is driven to it takes it.
            _ if waits && placed && ready_there => Stage::Strikes,
            _ if waits || nets => Stage::Circles,
            _ if ready_there => Stage::Strikes,
            _ => Stage::Stalks,
        };
        // Who breaches waits far below what is at the top; who sneaks up, a
        // little below, with its body behind its head.
        let keen = |h: Habit| g.habits.keen(h);
        let high = o.at.y > -4.0 - long;
        let breaches = if high { keen(Habit::Breaches) } else { 0.0 };
        let below = Vec3::NEG_Y * (0.5 * long + 0.3 + breaches * (2.5 + 0.6 * long));
        let strikes = strikes * (1.0 + 0.8 * breaches);
        match plan.stage {
            Stage::Strikes => {
                // To where it will be, as well as that can be told.
                let soon = (off / able.burst).min(0.6);
                // It is its mouth that has to get there, not its middle.
                let to_mouth = o.at - self.mouth(n) + o.going * soon;
                plan.way = to_mouth.normalize_or(to / off);
                plan.speed = able.burst;
                plan.way += Vec3::Y * 0.35 * breaches;
                if able.kills == Kills::Grasps {
                    // Its arms are faster than it is.
                    plan.speed = 1.3 * able.cruise;
                }
            }
            Stage::Stalks => {
                // From below and from behind, and not in haste.
                let behind = o.at + below - o.going.normalize_or(o.nose()) * 0.8 * long;
                let far = smooth(strikes, 2.6 * strikes, off);
                plan.way = to.lerp(behind - f.at, far).normalize_or(to / off);
                plan.speed = able.cruise
                    * match able.kills {
                        // A snake in no hurry.
                        Kills::Snags => mix(0.55, 1.2, far),
                        Kills::Grasps => mix(0.7, 1.4, far),
                        _ => mix(1.0, 1.55, far),
                    };
                plan.speed *= 1.0 - 0.4 * keen(Habit::Sneaks).max(keen(Habit::Corners));
                plan.backs = g.way.jets > 0.5 && (able.fools > 0.3 || off > 3.0 * strikes);
                if g.way.floor > 0.9 {
                    // One that lies waits until it comes by.
                    plan.speed = 0.0;
                }
            }
            Stage::Circles => {
                let to = school.mid - f.at;
                let far = to.length().max(1e-3);
                let own = school.ball(self.breeds[o.breed].genes.long) + 1.3 * long;
                let round = Vec3::new(-to.z, 0.0, to.x).normalize_or(Vec3::X);
                let side = if f.own < 0.5 { 1.0 } else { -1.0 };
                plan.way = round * side + to / far * ((far - own) / own).clamp(-1.2, 1.2);
                plan.speed = 1.35 * able.cruise;
                if holds && leads {
                    plan.speed = 0.5 * able.cruise;
                }
                if nets {
                    // Round below it, and closer the longer it goes on.
                    let low = school.mid.y - 0.5 * own - f.at.y;
                    plan.way.y = low.clamp(-0.6, 0.6);
                    plan.speed = 1.8 * able.cruise;
                } else if let Some(driver) = pack.get(turn).filter(|_| drives && !leads) {
                    // Behind it, as the one sees it that drives it.
                    let from = school.mid - self.fish[*driver].at;
                    let there = school.mid + from.normalize_or(round) * (own + 0.8 * long);
                    let goes = there.distance(f.at);
                    // Round them, and not through the middle of them.
                    let wide = to / far * smooth(1.6 * own, 0.7 * own, far) * 1.4;
                    plan.way = (there - f.at) / goes.max(0.1) - wide;
                    plan.speed = mix(0.4 * able.cruise, 0.9 * able.burst, smooth(0.2, 2.5, goes));
                }
            }
            Stage::Rests => {
                plan.way = f.nose() + Vec3::NEG_Y * 0.15;
                plan.speed = 0.8 * able.cruise;
            }
        }
        plan
    }

    pub(super) fn bleeds(&mut self, at: Vec3, much: f32) {
        if self.blood.len() >= 48 {
            self.blood.remove(0);
        }
        self.blood.push(Blood { at, much, age: 0.0 });
    }

    /// What is there to be eaten that is dead: the nearest of it.
    pub(super) fn remains(&self, at: Vec3) -> Option<(Vec3, f32)> {
        let dead = (0..self.fish.len()).filter(|k| self.fish[*k].mood == Mood::Dead);
        let dead = dead.map(|k| self.dead_mid(k));
        let bits = self.bits.iter().map(|b| self.bit_mid(b));
        dead.chain(bits)
            .map(|p| (p, p.distance(at)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The middle of what is left of a dead one.
    fn dead_mid(&self, k: usize) -> Vec3 {
        let f = &self.fish[k];
        let mid = match (f.taken > 0.0, f.headless) {
            (false, _) => MIDDLE,
            (_, true) => 0.5 * (1.0 + f.taken),
            (_, false) => 0.5 * (1.0 - f.taken),
        };
        f.at + f.turn() * Vec3::X * (MIDDLE - mid) * self.breed(k).genes.long
    }

    /// What one is worth in a quarrel: its weight, and how hungry it is.
    pub(super) fn rank(&self, n: usize) -> f32 {
        let hunger = smooth(-20.0, 40.0, self.now - self.fish[n].hungry);
        self.breed(n).able.mass * (0.8 + 0.6 * hunger) * (0.85 + 0.3 * self.fish[n].own)
    }

    /// The strongest other that is at the same food, or holds it.
    pub(super) fn rival(&self, n: usize, food: Vec3) -> Option<usize> {
        let long = self.breed(n).genes.long;
        let near = |k: &usize| {
            let o = &self.fish[*k];
            let far = 0.7 * (long + self.breed(*k).genes.long) + 0.3;
            let at_it = matches!(o.mood, Mood::Feeds | Mood::Rivals(_));
            // Its own shoal it eats beside, unless both are large.
            let own = o.breed == self.fish[n].breed && self.breed(n).genes.way.shoals > 1.0;
            *k != n && at_it && !own && o.at.distance(food) < far
        };
        let all = (0..self.fish.len()).filter(near);
        all.max_by(|a, b| self.rank(*a).total_cmp(&self.rank(*b)))
    }

    /// One that has something in its mouth or arms, that is worth taking
    /// from it.
    pub(super) fn to_rob(&self, n: usize) -> Option<usize> {
        let sees = 3.0 + 3.0 * self.breed(n).genes.long;
        let own = self.rank(n);
        self.fish.iter().find_map(|o| match o.mood {
            Mood::Held(by) if by != n && o.grip != Grip::Mouth => {
                let near = self.fish[by].at.distance(self.fish[n].at) < sees;
                let weaker = self.rank(by) < 0.75 * own && self.rank(by) > 0.02 * own;
                let other = self.fish[by].breed != self.fish[n].breed;
                (near && weaker && other && !self.could_eat(n, by)).then_some(by)
            }
            _ => None,
        })
    }

    /// Two that quarrel have met: one of them gives way, for a while.
    pub(super) fn quarrel(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.rank(a), self.rank(b));
        let roll = 0.7 + 0.6 * self.dice.roll();
        let (won, lost) = if ra * roll > rb { (a, b) } else { (b, a) };
        let now = self.now;
        let from = self.fish[won].at;
        self.lets_go(lost);
        let quick = self.breed(lost).able.burst;
        let bite = 0.05f32.max(0.5 * self.wound(won, lost, 0.7).1);
        let f = &mut self.fish[lost];
        f.yields = now + 9.0;
        f.feasts = 0.0;
        f.harm = (f.harm + bite).min(0.9);
        f.mood = Mood::Flees(HAND);
        f.until = now + 1.6;
        f.want = (f.at - from).normalize_or(Vec3::X) * quick;
        let f = &mut self.fish[won];
        (f.mood, f.until) = (Mood::Feeds, now);
    }

    /// Whatever one has hold of is let go: it swims off, or it is dead, and
    /// then it is food for whoever finds it.
    pub(super) fn lets_go(&mut self, by: usize) {
        for k in 0..self.fish.len() {
            if self.fish[k].mood != Mood::Held(by) {
                continue;
            }
            let now = self.now;
            let f = &mut self.fish[k];
            f.headless = f.taken > 0.0;
            f.roll = 0.0;
            if f.harm >= 1.0 || f.taken > 0.03 {
                (f.mood, f.since) = (Mood::Dead, now);
            } else {
                (f.mood, f.taken) = (Mood::Flees(by), 0.0);
            }
            let at = f.at;
            self.bleeds(at, 0.5);
        }
    }

    /// The middle of what is left of a half.
    pub(super) fn bit_mid(&self, b: &Bit) -> Vec3 {
        let f = if b.front {
            0.5 * b.cut
        } else {
            0.5 * (b.cut + 1.0)
        };
        b.at + b.turn * Vec3::X * (MIDDLE - f) * self.breeds[b.breed].genes.long
    }

    /// One step of all that has to do with mouths.
    pub(super) fn eats(&mut self) {
        for n in 0..self.fish.len() {
            match self.fish[n].mood {
                Mood::Hunts(k) => self.catches(n, k),
                Mood::Feeds => self.bites(n),
                Mood::Held(by) => {
                    self.is_held(n, by);
                    continue;
                }
                Mood::Dying | Mood::Dead | Mood::Gone => continue,
                _ => {}
            }
            self.wounds(n);
            // Whoever holds something has its mouth or its arms about it.
            let holds = self.fish.iter().find(|o| o.mood == Mood::Held(n));
            let holds = holds.map(|o| (o.grip, o.drawn, o.taken, self.thick_of(o)));
            let b = *self.breed(n);
            let f = &mut self.fish[n];
            let (mut open, mut shot) = (f.opens, 0.0);
            f.opens = 0.0;
            if let Some((grip, drawn, taken, thick)) = holds {
                let wide = (thick / b.able.gape).clamp(0.12, 1.0);
                (open, shot) = match grip {
                    Grip::Arms if drawn > 1.9 => (0.4 + 0.4 * (self.now * 11.0).sin(), 0.0),
                    Grip::Arms => (0.3, (1.0 - drawn).max(0.0)),
                    // It works it in, now with one side and now with the other.
                    _ if taken > 0.0 => (wide + 0.12 * (self.now * 9.0).sin(), 0.0),
                    _ => (0.8 * wide, 0.0),
                };
            } else if b.able.kills == Kills::Grasps && open > 0.0 {
                shot = 1.0;
            }
            let quick = if b.able.kills == Kills::Sucks {
                45.0
            } else {
                16.0
            };
            f.jaw += (open - f.jaw) * (STEP * quick).min(1.0);
            f.shot += (shot - f.shot) * STEP * 13.0;
        }
        for k in 0..self.bits.len() {
            self.floats(k);
        }
        self.bits.retain(|b| {
            let left = if b.front { b.cut - 0.06 } else { 0.94 - b.cut };
            left > 0.0 && b.age < 150.0
        });
        for b in &mut self.blood {
            b.age += STEP;
        }
        self.blood.retain(|b| b.age < BLEEDS);
    }

    fn thick_of(&self, f: &super::Live) -> f32 {
        self.breeds[f.breed].able.thick
    }

    /// A hunter, and one it is after: whether it has it now.
    fn catches(&mut self, n: usize, k: usize) {
        if !self.fish[k].swims() {
            return;
        }
        let mouth = self.mouth(n);
        let b = *self.breed(n);
        let (g, able, long) = (&b.genes, &b.able, b.genes.long);
        let f = &self.fish[n];
        let strikes = f.stage == Stage::Strikes;
        // The nearest part of it, and not its middle.
        let prey = *self.breed(k);
        let o = &self.fish[k];
        let along = (mouth - o.at).dot(o.nose()) / prey.genes.long;
        let at = along.clamp(MIDDLE - 1.0, MIDDLE);
        let near = o.at + o.nose() * at * prey.genes.long;
        let to = near - mouth;
        let far = (to.length() - 0.35 * self.thick(k)).max(0.0);
        let before = to.normalize_or(f.nose()).dot(f.nose());
        if able.kills == Kills::Grasps {
            let reach = 1.45 * g.rare.arms * long;
            if !strikes || far > 1.15 * reach || before < 0.6 {
                return;
            }
            self.fish[n].opens = 0.3;
            if self.fish[n].shot > 0.8 && far < reach && before > 0.7 {
                self.may_dazzle(k, n);
                if self.fish[n].mood == Mood::Stunned {
                    return;
                }
                if self.sheds(n, k) {
                    self.rests(n);
                    return;
                }
                self.takes(n, k, Grip::Arms);
            }
            return;
        }
        if strikes {
            if prey.genes.habits.has(Habit::Blights) && far < 0.6 * long {
                self.may_ink(k);
            }
            let wide = smooth(1.0 * long + 0.25, 0.25 * long, far);
            self.fish[n].opens = wide;
        }
        if strikes && self.slashes(n, k, far) {
            return;
        }
        // Water that is sucked in brings along what is in it; blades that
        // open in a fiftieth of a second do that too, though less.
        let sucks = match able.kills {
            Kills::Sucks => 2.6,
            Kills::Shears => 1.3,
            _ => 1.0,
        };
        // And it swings its head to it at the last, the further the looser it
        // is: a snake's neck reaches where a tunny's does not.
        let swings = 0.02 + 0.32 * g.way.loose.max(0.10);
        let has = 0.45 * able.gape * sucks + swings * long + 0.01;
        if !strikes || far > has || before < 0.1 {
            return;
        }
        // In a crowd it had its eye on one, and then on another.
        let sure = 1.0 / (1.0 + 0.13 * self.fish[k].among);
        if able.kills != Kills::Sucks && self.dice.roll() > sure {
            self.rests(n);
            let away = to.normalize_or(Vec3::Y);
            self.fish[k].going += away * prey.able.burst * 0.5;
            return;
        }
        // The last that it can do, it does without a thought.
        self.may_dazzle(k, n);
        if self.fish[n].mood == Mood::Stunned {
            return;
        }
        if self.sheds(n, k) {
            self.rests(n);
            return;
        }
        let thick = self.thick(k);
        let fits = thick < 0.8 * able.gape;
        match able.kills {
            Kills::Shears if thick > 0.20 * able.gape || !fits => {
                let f = MIDDLE - at;
                if self.wound(n, k, f).0 > 0.85 * thick {
                    self.cuts(n, k, f);
                } else {
                    self.bitten(n, k, f, 1.0);
                    self.rests(n);
                }
            }
            Kills::Snags => self.takes(n, k, Grip::Teeth),
            Kills::Crushes => {
                self.fish[k].harm += 0.45;
                self.bleeds(near, 0.4);
                self.rests(n);
            }
            _ => self.takes(n, k, Grip::Mouth),
        }
    }

    /// One with a sword goes through them with that before it takes any: who
    /// is near it is struck. Whether it did so now.
    fn slashes(&mut self, n: usize, k: usize, far: f32) -> bool {
        let now = self.now;
        let b = *self.breed(n);
        let (long, bill) = (b.genes.long, b.genes.rare.bill);
        if !b.genes.habits.has(Habit::Slashes) || bill < 0.15 {
            return false;
        }
        let since = now - self.fish[n].mind.slashed;
        if since < 7.0 || far > 0.9 * bill * long {
            // With its sword before it, it cannot bite until it is past them.
            return since < 0.7;
        }
        self.fish[n].mind.slashed = now;
        let (mouth, nose) = (self.mouth(n), self.fish[n].nose());
        let on = mouth + nose * 0.6 * bill * long;
        for o in 0..self.fish.len() {
            let (a, size) = (self.breed(o).able.mass, self.breed(o).genes.long);
            let light = a < 0.25 * b.able.mass || o == k;
            let near = self.fish[o].at.distance(on) < 0.75 * bill * long + 0.3 * size;
            if o == n || !light || !near || !self.fish[o].swims() {
                continue;
            }
            let off = (self.fish[o].at - on).normalize_or(Vec3::Y);
            let f = &mut self.fish[o];
            (f.mood, f.until) = (Mood::Stunned, now + 2.5 + 2.0 * f.own);
            f.harm = (f.harm + 0.25).min(0.9);
            f.going += off * 0.5;
            f.rolling += 5.0;
            let at = f.at;
            self.bleeds(at, 0.25);
            self.stirs(Stuff::Air, at, off * 0.4, 0.08);
        }
        true
    }

    fn rests(&mut self, n: usize) {
        let f = &mut self.fish[n];
        (f.stage, f.since) = (Stage::Rests, self.now);
    }

    pub(super) fn takes(&mut self, n: usize, k: usize, grip: Grip) {
        let now = self.now;
        let long = self.breed(n).genes.long;
        let (at, turn) = (self.fish[n].at, self.fish[n].turn());
        let o = &mut self.fish[k];
        // Where it is as its holder sees it: from there it is brought in.
        o.caught = (
            turn.inverse() * (o.at - at) / long,
            turn.inverse() * o.turn(),
        );
        o.mood = Mood::Held(n);
        (o.grip, o.since, o.drawn, o.taken) = (grip, now, 0.0, 0.0);
        if o.harm < 0.1 && grip == Grip::Teeth {
            o.harm = 0.1;
        }
        self.fish[n].mood = Mood::Calm;
        self.rests(n);
        // Nothing else until this one is down.
        self.fish[n].hungry = now + 60.0 + 50.0 * self.fish[n].own;
        if grip != Grip::Arms {
            self.is_poisoned(n, k);
        }
    }

    /// The blades close, and there are two of it.
    fn cuts(&mut self, n: usize, k: usize, at: f32) {
        let now = self.now;
        let o = self.fish[k].clone();
        let cut = at.clamp(0.30, 0.72);
        let b = *self.breed(k);
        let turn = o.turn();
        let goes = 0.35 * o.going + 0.45 * self.fish[n].going;
        let on = o.at + o.nose() * (MIDDLE - cut) * b.genes.long;
        for front in [true, false] {
            let aside = turn * Vec3::Z * (2.0 * self.dice.roll() - 1.0) * 0.4;
            self.drops(k, cut, front, goes + aside * b.genes.long.min(1.0));
        }
        for _ in 0..4 {
            let mut roll = || (self.dice.roll() - 0.5) * 0.5 * b.genes.long;
            let p = on + Vec3::new(roll(), roll(), roll());
            self.bleeds(p, 1.0);
        }
        self.gone(k);
        // And it comes round again for the halves.
        self.rests(n);
        let f = &mut self.fish[n];
        (f.mood, f.jaw) = (Mood::Calm, 0.0);
        f.feasts = now + 25.0;
        f.hungry = now + 70.0 + 50.0 * f.own;
    }

    /// One half of one goes its own way from here on.
    pub(super) fn drops(&mut self, k: usize, cut: f32, front: bool, going: Vec3) {
        let o = self.fish[k].clone();
        let long = self.breed(k).genes.long;
        let sign = if front { 1.0 } else { -1.0 };
        let mut roll = || 2.0 * self.dice.roll() - 1.0;
        let spin = Vec3::new(roll(), roll(), roll()) * 2.4;
        // The oldest falls apart before there are too many to drift about.
        if self.bits.len() >= MOST {
            self.bits.remove(0);
        }
        self.bits.push(Bit {
            breed: o.breed,
            at: o.at,
            turn: o.turn(),
            front,
            cut,
            going: going + o.nose() * sign * 0.6 * long.min(1.0),
            spin,
            age: 0.0,
            curve: o.bends[1],
        });
    }

    /// Nobody sees it any more; after a while another comes in its place.
    fn gone(&mut self, k: usize) {
        let o = &mut self.fish[k];
        o.mood = Mood::Gone;
        o.until = self.now + 25.0 + 30.0 * o.own;
    }

    /// Where one that is held is, and how it is turned, in the lengths and
    /// before the eyes of whoever holds it. What is held and what holds it
    /// both go by this, so that neither slips.
    pub(super) fn gripped(&self, n: usize, by: usize) -> (Vec3, Quat) {
        let (f, a, b) = (&self.fish[n], self.breed(by), self.breed(n));
        let size = b.genes.long / a.genes.long;
        let half = 0.5 * b.able.thick / a.genes.long;
        let since = self.now - f.since;
        // Crosswise first, and then turned round to go down head first.
        let turns = match f.grip {
            Grip::Mouth => 1.0,
            Grip::Teeth => smooth(0.0, 0.16, f.taken),
            Grip::Arms => 0.0,
        };
        let first = match f.grip {
            // So far off that the arms have room to fold about it.
            Grip::Arms => MIDDLE + 0.17 * a.genes.rare.arms + half,
            _ => MIDDLE - 0.02,
        };
        let down = MIDDLE + (MIDDLE - f.taken) * size;
        let to = Vec3::new(mix(first, down, turns), 0.0, 0.0);
        let side = if f.own < 0.5 { 1.0 } else { -1.0 };
        let turn = Quat::from_rotation_y(side * mix(0.5 * PI, PI, turns));
        // It throws itself about in their grip, and they give with it.
        let left = smooth(1.0, 0.6, f.harm) * (1.0 - turns);
        let t = self.now * 11.0 + 6.0 * f.own;
        let jerk = Vec3::new(0.3 * (1.7 * t).sin(), t.sin(), 0.6 * (1.3 * t).cos());
        let to = to + jerk * 0.10 * half * left;
        let turn = turn
            * Quat::from_rotation_y(0.16 * left * t.sin())
            * Quat::from_rotation_x(0.35 * left * (0.8 * t).cos());
        // Dead, the arms bring it to the beak, and hold it there aslant with
        // what the beak is at before it: what is eaten is gone from there,
        // and the rest moves up.
        let eats = if f.grip == Grip::Arms {
            smooth(1.0, 2.0, f.drawn)
        } else {
            0.0
        };
        let aslant = Quat::from_rotation_y(side * 0.70 * PI);
        let turn = turn.slerp(aslant, eats);
        let beak = Vec3::X * (MIDDLE + 0.015 + 0.35 * half);
        let at_it = MIDDLE - (f.taken + 0.05).min(0.9);
        let chews = 0.02 * (self.now * 9.0).sin() * eats;
        let to = to.lerp(beak - turn * Vec3::X * at_it * size, eats) + Vec3::Y * chews * half;
        let drawn = match f.grip {
            Grip::Arms => smooth(0.0, 1.0, f.drawn),
            _ => smooth(0.0, 0.12, since),
        };
        let (at, was) = f.caught;
        (at.lerp(to, drawn), was.slerp(turn, smooth(0.0, 0.7, drawn)))
    }

    /// One that somebody holds.
    fn is_held(&mut self, n: usize, by: usize) {
        let now = self.now;
        let holder = self.fish[by].clone();
        // Only who is left in peace gets it down: whoever is struck, hurt or
        // put to flight lets go of it.
        let struck = holder.struck > 0.35 * self.breed(by).able.burst;
        let flees = matches!(holder.mood, Mood::Flees(_) | Mood::Stunned);
        if !holder.swims() || struck || flees {
            self.lets_go(by);
            return;
        }
        let (a, b) = (*self.breed(by), *self.breed(n));
        let (mouth, into) = (self.mouth(by), holder.nose());
        // How it does against whoever holds it.
        let grip = self.fish[n].grip;
        let fights = if grip == Grip::Arms {
            // All it can push with, against what their muscle holds.
            (b.able.force(0.0) / a.able.holds.max(1.0)).min(2.0)
        } else {
            (b.able.force(0.0) / a.able.force(0.0)).min(1.0)
        };
        let alive = self.fish[n].harm < 1.0;
        let mut down = grip == Grip::Mouth;
        if alive && !down {
            let lasts = match grip {
                Grip::Arms => {
                    // Two bites a second at what is behind its armour, and
                    // no water to breathe.
                    let f = b.genes.rare.armour.max(0.3) + 0.15;
                    1.0 / (2.0 * self.wound(by, n, f).1 + 0.022)
                }
                _ => 1.8 + 3.0 * fights,
            };
            let chance = STEP
                * if grip == Grip::Arms {
                    0.10 * fights.powf(1.5)
                } else {
                    0.9 * fights
                };
            let drawn = self.fish[n].drawn;
            if self.dice.roll() < chance && now - self.fish[n].since > 0.4 {
                // It gets off, and not whole.
                let f = &mut self.fish[n];
                f.harm = (f.harm + 0.2).min(0.85);
                f.mood = Mood::Flees(by);
                f.wind = f.wind.max(0.5);
                f.going += f.nose() * b.able.burst * 0.7;
                let h = &mut self.fish[by];
                h.hungry = now + 6.0;
                return;
            }
            if grip == Grip::Arms {
                self.drags(n, by, fights);
                // And it snaps at the arms that are before its mouth.
                let snaps = b.able.kills != Kills::Grasps && b.able.bite > 0.1 * a.able.bite;
                if snaps && drawn > 0.6 && self.dice.roll() < 0.16 * STEP {
                    self.bitten(n, by, 0.02, 0.5);
                    if self.fish[by].harm > 0.55 {
                        self.lets_go(by);
                        self.fish[by].alarm = 1.0;
                        self.fish[by].yields = now + 9.0;
                        return;
                    }
                }
            }
            let f = &mut self.fish[n];
            // Teeth hurt from the first, a beak only when it is there.
            let hurts = if grip == Grip::Arms {
                smooth(0.6, 1.0, drawn)
            } else {
                1.0
            };
            f.harm += STEP / lasts * hurts;
            f.phase += 24.0 * STEP;
            if self.steps.is_multiple_of(26) && hurts > 0.5 {
                self.bleeds(mouth + into * 0.1 * b.genes.long, 0.35);
            }
        } else {
            down = true;
        }
        // Blown up in a throat, it is of no use to anybody.
        if b.genes.rare.puffs > 0.5
            && b.genes.rare.spines > 0.02
            && alive
            && now - self.fish[n].since > 0.25
        {
            let f = &mut self.fish[n];
            (f.mood, f.taken) = (Mood::Flees(by), 0.0);
            f.blown = now + 9.0;
            f.puff = 0.7;
            f.going = holder.going + into * 1.5;
            let h = &mut self.fish[by];
            h.harm += 0.25;
            h.hungry = now + 40.0;
            self.bleeds(mouth, 0.5);
            return;
        }
        let gape = a.able.gape;
        let f = &mut self.fish[n];
        let most = if grip == Grip::Arms && down { 2.0 } else { 1.0 };
        f.drawn = (f.drawn + STEP / if f.drawn < 1.0 { 0.9 } else { 1.6 }).min(most);
        if grip == Grip::Arms && f.drawn >= 2.0 {
            // A squid's gullet goes through its brain: it can only have small
            // pieces, and its beak bites them off one by one.
            let slow = (14.0 * (b.able.mass / (0.02 * a.able.mass)).sqrt()).max(4.0);
            f.taken += STEP / slow;
            if self.steps.is_multiple_of(34) {
                self.bleeds(mouth + into * 0.03 * a.genes.long, 0.3);
            }
            if self.steps.is_multiple_of(68) {
                let at = mouth + into * 0.06 * a.genes.long;
                self.crumbs.push(super::Crumb { at, left: 20.0 });
            }
            let f = &self.fish[n];
            if f.taken < 0.9 && f.taken * b.able.mass > 0.12 * a.able.mass {
                self.lets_go(by);
                self.fish[by].hungry = now + 90.0;
                self.fish[by].yields = now + 60.0;
                return;
            }
        } else if down && grip != Grip::Arms {
            let slow = 0.10 + 2.2 * (b.able.thick / gape).min(1.4).powi(2);
            let slow = slow * if grip == Grip::Mouth { 0.6 } else { 1.5 };
            f.taken += STEP / slow;
        }
        // It is locked to whoever has it: where that one's tentacles, arms or
        // teeth are at this moment, there it is, and turned as they hold it.
        let m = self.held(by);
        let (local, turn) = self.gripped(n, by);
        let at = Bent::of(&a.genes, &m);
        let (mid, ahead) = (at.bend(local), at.bend(local + Vec3::X * 0.01));
        let bends = ahead - mid;
        let bends = Quat::from_rotation_y((-bends.z).atan2(bends.x));
        let f = &mut self.fish[n];
        f.at = holder.at + holder.turn() * mid * a.genes.long;
        f.locked = (holder.turn() * bends * turn).normalize();
        let nose = f.locked * Vec3::X;
        f.yaw = nose.z.atan2(nose.x);
        f.pitch = nose.y.clamp(-1.0, 1.0).asin();
        f.going = holder.going;
        f.turning = holder.turning;
        if f.taken >= 1.0 {
            self.gone(n);
        }
    }

    /// What one that is held does to whoever holds it: it goes the way it is
    /// turned with all it has, by fits, and takes the other along.
    fn drags(&mut self, n: usize, by: usize, fights: f32) {
        let b = *self.breed(n);
        let whole = b.able.mass + self.breed(by).able.mass;
        let left = 1.0 - self.fish[n].harm.min(1.0);
        let t = self.now + 9.0 * self.fish[n].own;
        let fit = smooth(-0.2, 0.6, (t * 1.9).sin()) * left;
        let push = 0.45 * b.able.force(0.0) / whole * fit;
        let share = b.able.mass / whole;
        let nose = self.fish[n].nose();
        let h = &mut self.fish[by];
        h.going += nose * push * STEP;
        h.going = h.going.clamp_length_max(1.2 * b.able.burst);
        h.turning += 5.0 * share * fit * (t * 2.7).sin() * fights.min(1.0) * STEP;
        h.rolling += 4.0 * share * fit * (t * 1.3).cos() * fights.min(1.0) * STEP;
    }

    /// One that eats of what is dead, or crumbs.
    fn bites(&mut self, n: usize) {
        let mouth = self.mouth(n);
        let b = *self.breed(n);
        let (long, gape) = (b.genes.long, b.able.gape);
        let near = |p: Vec3, far: f32| p.distance(mouth) < far;
        if let Some(k) = (self.crumbs.iter()).position(|c| near(c.at, 0.10 * long + 0.04)) {
            self.crumbs.swap_remove(k);
        }
        let mut chews = self.crumbs.iter().any(|c| near(c.at, 0.5 * long));
        // How much of it a mouth takes in a second.
        let share = |size: f32| (0.35 * gape / size).min(1.0) * STEP;
        let mut torn = None;
        for k in 0..self.fish.len() {
            let size = self.breed(k).genes.long;
            if self.fish[k].mood == Mood::Dead && near(self.dead_mid(k), 0.45 * size + 0.12 * long)
            {
                self.fish[k].taken += share(size);
                torn = Some(self.dead_mid(k));
                if self.fish[k].taken > 0.92 {
                    self.gone(k);
                }
                break;
            }
        }
        for k in 0..self.bits.len() {
            let size = self.breeds[self.bits[k].breed].genes.long;
            let at = self.bit_mid(&self.bits[k]);
            if torn.is_none() && near(at, 0.4 * size + 0.12 * long) {
                let bit = &mut self.bits[k];
                bit.cut += share(size) * if bit.front { -1.0 } else { 1.0 };
                bit.going += (mouth - at) * 1.5 * STEP;
                torn = Some(at);
            }
        }
        if let Some(at) = torn {
            chews = true;
            if self.dice.roll() < 0.6 * STEP {
                self.bleeds(at, 0.3);
            }
            if self.dice.roll() < 0.9 * STEP {
                self.crumbs.push(super::Crumb { at, left: 30.0 });
            }
        }
        if chews {
            self.fish[n].opens = 0.35 + 0.35 * (self.now * 11.0 + 6.0 * self.fish[n].own).sin();
        }
    }

    /// What becomes of its wounds.
    fn wounds(&mut self, n: usize) {
        let f = &mut self.fish[n];
        if f.harm <= 0.0 {
            return;
        }
        if f.harm >= 1.0 {
            self.dies(n);
            return;
        }
        f.harm = (f.harm - 0.006 * STEP).max(0.0);
        let (harm, at) = (f.harm, f.at);
        if harm > 0.15 && self.dice.roll() < 1.6 * harm * STEP {
            self.bleeds(at, 0.25 + 0.3 * harm);
        }
    }

    pub fn dies(&mut self, n: usize) {
        let f = &mut self.fish[n];
        if !matches!(f.mood, Mood::Dying | Mood::Dead | Mood::Gone) {
            f.mood = Mood::Dying;
            (f.since, f.taken, f.blown) = (self.now, 0.0, 0.0);
            f.headless = false;
        }
    }

    /// How a dying or dead body goes on: whether it is over with it.
    pub(super) fn is_dead(&mut self, n: usize) {
        let (now, dice) = (self.now, self.dice.roll());
        let b = *self.breed(n);
        let f = &mut self.fish[n];
        let t = now - f.since;
        if f.mood == Mood::Dying {
            // It kicks, each time more weakly.
            let left = 1.0 - t / DIES;
            if dice < 2.2 * left * STEP {
                f.going += f.nose() * b.able.burst * 0.30 * left;
                f.turning += (if dice * 977.0 % 1.0 < 0.5 { -4.0 } else { 4.0 }) * left;
            }
            f.phase += Motion::cramps(t, f.own) * 26.0 * STEP;
            if t > DIES {
                f.mood = Mood::Dead;
                f.since = now;
            }
            return;
        }
        // The water moves it a little.
        let sway = Vec3::new((0.21 * now + 9.0 * f.own).sin(), 0.0, (0.17 * now).cos());
        f.going += sway * 0.02 * STEP;
        if t > LIES {
            self.gone(n);
        }
    }

    /// How much heavier than water a body is that nobody is in any more.
    pub(super) fn sinks_dead(&self, n: usize) -> f32 {
        let own = self.breed(n).genes.way.sinks;
        let f = &self.fish[n];
        let t = self.now - f.since + if f.mood == Mood::Dead { DIES } else { 0.0 };
        if own > 0.003 {
            return own.max(0.015);
        }
        // What had air in it goes up, until that is out of it.
        mix(-0.012, 0.022, smooth(20.0, 27.0, t)) * smooth(0.0, 3.0, t)
    }

    /// A half on its way down.
    fn floats(&mut self, k: usize) {
        let pull = self.pull();
        let mid = self.bit_mid(&self.bits[k]);
        let floor = self.water.ground(mid.x, mid.z);
        let b = &self.breeds[self.bits[k].breed];
        let thick = 0.35 * b.able.thick;
        let bit = &mut self.bits[k];
        bit.age += STEP;
        let wet = smooth(thick, -thick, mid.y);
        // It falls by what it is heavier than water, until that holds it.
        bit.going.y -= pull * (1.0 - wet / 1.035) * STEP;
        let slows = 0.9 + 1.4 * bit.going.length() / b.genes.long.max(0.1);
        bit.going *= 1.0 - (slows * wet * STEP).min(0.5);
        bit.spin *= 1.0 - 0.55 * STEP;
        let mut lift = 0.0;
        if mid.y < floor + thick {
            lift = floor + thick - mid.y;
            bit.going *= 0.90;
            bit.spin *= 0.90;
            bit.going.y = bit.going.y.max(0.0);
        }
        bit.at += bit.going * STEP + Vec3::Y * lift * 0.3;
        // It turns about its own middle, and not about that of the whole.
        let turn = Quat::from_scaled_axis(bit.spin * STEP);
        let off = bit.at - mid;
        bit.at = bit.at + turn * off - off;
        bit.turn = (turn * bit.turn).normalize();
    }

    /// How a half is held: the one with the head still gasps a little.
    pub fn half(&self, k: usize) -> Motion {
        let b = &self.bits[k];
        let g = &self.breeds[b.breed].genes;
        let mut m = Motion::dies(g, if b.front { b.age } else { DIES }, 0.3, self.now);
        m.curve = b.curve + 0.5 * m.curve;
        m.after = m.curve;
        if !b.front {
            // Nerves do not know yet.
            m.sway = 0.05 * smooth(2.5, 0.0, b.age);
            m.phase = 16.0 * b.age;
        }
        m.down = b.turn.inverse() * Vec3::NEG_Y;
        (m.cut, m.part) = (b.cut, if b.front { 1 } else { 2 });
        m
    }

    /// How pale one is: those that change their colour lose all of it.
    pub fn pale(&self, n: usize) -> f32 {
        let f = &self.fish[n];
        let most = if self.breed(n).genes.way.jets > 0.5 {
            0.85
        } else {
            0.42
        };
        most * match f.mood {
            Mood::Dying => smooth(0.8, DIES, self.now - f.since),
            Mood::Dead => 1.0,
            Mood::Held(_) => smooth(0.8, 1.0, f.harm),
            _ => 0.0,
        }
    }

    /// Which way it lies when it does not hold itself up any more.
    pub(super) fn lies(&self, n: usize) -> f32 {
        if self.breed(n).genes.way.sinks > 0.003 {
            0.42 * PI
        } else {
            PI
        }
    }

    /// Whether blood is near enough to be smelled by a hunter.
    pub(super) fn smells(&self, at: Vec3) -> Option<Vec3> {
        let near = |b: &&Blood| b.at.distance(at) < 5.0 + 8.0 * b.much;
        let blood = self.blood.iter().filter(near);
        blood.max_by(|a, b| a.much.total_cmp(&b.much)).map(|b| b.at)
    }

    /// Whom one is held by or after, if that is anybody in the sea.
    pub fn other(&self, n: usize) -> Option<usize> {
        match self.fish[n].mood {
            Mood::Hunts(k) | Mood::Flees(k) | Mood::Held(k) if k != HAND => Some(k),
            _ => None,
        }
    }
}
