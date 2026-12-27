//! How a creature goes through its days: what it does from one minute to the
//! next, by what it needs and by what it senses. No act is set for an hour;
//! each has a pressing need behind it, and the greatest wins.
//!
//! What reaches it comes through the six doors (`sea/senses.rs`): the eye has
//! a field, and does not see what is behind it; an odour comes down the wind,
//! so that whoever stalks must come up against it; and the mind keeps what
//! has gone out of sight for a while.

use super::arms::Arm;
use super::fight::{Fighter, best_way, takes_along};
use super::guild::{Food, Guild};
use super::needs::{Needs, takes};
use super::table::{Blood, Creature, Defence, Hunt, Life};
use crate::gravity::Pull;
use crate::sea::senses::{Contact, Object, Urge, Water, What};
use std::f64::consts::{PI, TAU};

/// What it is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    Sleeps,
    /// Lies in the sun until it is warm, or in the shade until it is not.
    Basks,
    Cools,
    Drinks,
    Feeds,
    /// At a carcass.
    Scavenges,
    /// Goes about, looking for what it eats.
    Searches,
    /// Lies in wait; goes up unseen; runs it down.
    Waits,
    Stalks,
    Chases,
    Flees,
    /// Sits still and is not seen, or is shut up in its armour.
    Hides,
    /// Stands up to it.
    Stands,
    /// Is with its own: rests, cleans itself, plays, looks after its young.
    Keeps,
    /// Wets its skin.
    Bathes,
}

impl Act {
    pub const ALL: [Self; 15] = [
        Self::Sleeps,
        Self::Basks,
        Self::Cools,
        Self::Drinks,
        Self::Feeds,
        Self::Scavenges,
        Self::Searches,
        Self::Waits,
        Self::Stalks,
        Self::Chases,
        Self::Flees,
        Self::Hides,
        Self::Stands,
        Self::Keeps,
        Self::Bathes,
    ];
}

/// The land they are on: a piece of country some kilometres wide, whose edges
/// meet. What the world has for each of these is given to it.
#[derive(Clone, Debug)]
pub struct Land {
    pub wide: f64,
    /// Where one can drink.
    pub waters: Vec<[f64; 2]>,
    /// Degrees of the air at noon and before dawn.
    pub warm: (f64, f64),
    /// Which way the wind blows, in radians.
    pub wind: f64,
    pub pull: Pull,
    /// How much each goes for each, by their places among all.
    web: Vec<Vec<f64>>,
    /// Who lies dead, and how many kilograms are left.
    pub dead: Vec<([f64; 2], f64, Creature)>,
}

impl Land {
    fn way(&self, from: [f64; 2], to: [f64; 2]) -> ([f64; 2], f64) {
        let d = [0, 1].map(|k| {
            let d = to[k] - from[k];
            d - self.wide * (d / self.wide).round()
        });
        (d, d[0].hypot(d[1]))
    }

    /// So much of a way on.
    fn moves(&self, at: &mut [f64; 2], way: [f64; 2], share: f64) {
        for (p, d) in at.iter_mut().zip(way) {
            *p = (*p + d * share).rem_euclid(self.wide);
        }
    }

    /// Degrees at an hour, and how light it is, from 0 to 1.
    pub fn air(&self, hour: f64) -> f64 {
        let t = 0.5 - 0.5 * ((hour - 3.5) / 24.0 * TAU).cos();
        self.warm.1 + (self.warm.0 - self.warm.1) * t
    }

    pub fn light(hour: f64) -> f64 {
        (((hour - 6.0) / 12.5 * PI).sin() * 3.0).clamp(0.02, 1.0)
    }
}

#[derive(Clone, Debug)]
pub struct Living {
    pub creature: Creature,
    pub life: &'static Life,
    pub needs: Needs,
    pub at: [f64; 2],
    pub heads: f64,
    pub act: Act,
    /// Days' worth of food it has on it, and of water; less than 0 is a debt.
    pub fed: f64,
    pub water: f64,
    /// Hours of sleep it is short of.
    pub tired: f64,
    /// Degrees of its body; hours since its skin was wet.
    pub warmth: f64,
    pub dry: f64,
    /// What is in its mind, and since when.
    kept: Option<(Contact, f32, usize)>,
    /// The meal it is at, or is after: a food, or one of the others.
    after: Option<usize>,
    /// Hours that it has spent on each act, and what it ate of each food.
    pub spent: [f64; 15],
    pub ate: [f64; 10],
    /// Hunts begun, and won; how often it was hunted, and got away.
    pub hunts: (u32, u32),
    pub hunted: (u32, u32),
    pub dead: Option<&'static str>,
    dice: u64,
}

impl Living {
    pub fn new(creature: Creature, pull: Pull, at: [f64; 2]) -> Self {
        let life = creature.life();
        let needs = Needs::of(creature, pull);
        Self {
            creature,
            life,
            needs,
            at,
            heads: 0.0,
            act: Act::Keeps,
            fed: 0.4 * needs.stores,
            water: 0.8,
            tired: 0.0,
            warmth: if life.blood == Blood::Cold {
                24.0
            } else {
                38.0
            },
            dry: 0.0,
            kept: None,
            after: None,
            spent: [0.0; 15],
            ate: [0.0; 10],
            hunts: (0, 0),
            hunted: (0, 0),
            dead: None,
            dice: (at[0] * 977.0 + at[1] * 13.0) as u64 ^ (needs.mass * 1e4) as u64,
        }
    }

    fn roll(&mut self) -> f64 {
        self.dice = self
            .dice
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.dice >> 33) as f64 / (1u64 << 31) as f64
    }

    pub fn lively(&self) -> f64 {
        Needs::lively(self.life.blood, self.warmth)
    }

    /// Metres a second when it hurries.
    fn hurries(&self) -> f64 {
        self.needs.flies.unwrap_or(self.needs.run) * self.lively()
    }

    fn eats(&self, food: Food) -> f64 {
        self.life
            .eats
            .iter()
            .find(|e| e.0 == food)
            .map_or(0.0, |e| e.1)
    }

    /// How another shows itself to it now, if it is anything to it at all.
    fn sees(&self, other: &Self, what: What, land: &Land, light: f64) -> Object {
        let (d, far) = land.way(self.at, other.at);
        // Of the circle around it, how much its eyes take in.
        let off = (d[1].atan2(d[0]) - self.heads + PI).rem_euclid(TAU) - PI;
        let in_field = off.abs() <= PI * self.life.sees.0;
        let long = other.needs.mass.cbrt() / 4.0;
        // Who lies still, or is small, is hard to see.
        let still = match other.act {
            Act::Hides | Act::Waits => 0.12,
            Act::Stalks => 0.30,
            Act::Sleeps => 0.4,
            _ => 1.0,
        };
        // The wind blows from the other to it.
        let down = (land.wind.cos() * -d[0] + land.wind.sin() * -d[1]) / far.max(1.0);
        Object {
            what,
            far: far as f32,
            shows: if in_field {
                (still * (0.4 + long)).min(1.0) as f32
            } else {
                0.0
            },
            glows: 0.0,
            sounds: (0.25 * still * long.sqrt()) as f32
                + if other.act == Act::Chases { 0.5 } else { 0.0 },
            smells: (0.8 * long.sqrt()).min(1.0) as f32,
            stirs: 0.0,
            upstream: down > 0.4,
        }
        .dimmed(light, self)
    }

    /// Metres that one goes in a hunt before it is noticed, and whether it
    /// has it in the end: how near one must come is a matter of the prey's
    /// doors, the rest of legs, wind and weapons.
    fn closes(&mut self, prey: &Self, land: &Land, light: f64) -> bool {
        let quiet = match self.life.hunts {
            Hunt::Ambush => 0.35,
            Hunt::Stalk => 0.5,
            Hunt::Outlast => 0.7,
            Hunt::Stoop => 0.4,
            Hunt::None => 1.0,
        };
        let asleep = if prey.act == Act::Sleeps { 0.35 } else { 1.0 };
        let dark = 0.55 + 0.45 * light;
        let own = 0.35 + 1.3 * self.roll();
        let gap = prey.needs.startles
            * quiet
            * asleep
            * dark
            * own
            * (1.0 + prey.life.company.many().ln() * 0.15);
        // What it carries reaches further than its hand.
        let armed = self.creature.armed();
        let throws = if armed {
            self.throw(prey, land.pull, gap)
        } else {
            0.0
        };
        if self.roll() < throws {
            return true;
        }
        let (a, b) = (self.hurries(), prey.hurries());
        // From a stoop it comes with the speed of its fall.
        let a = if self.life.hunts == Hunt::Stoop {
            a * 1.9
        } else {
            a
        };
        // The prey must first see it, and turn.
        let start = 0.4 + 0.5 * prey.needs.mass.powf(0.12);
        let gap = (gap - a * start - self.needs.mass.cbrt() * 0.3).max(0.0);
        let runs = if a > b { gap / (a - b) } else { f64::MAX };
        let caught = match self.life.hunts {
            // It goes on when the other has to stop for heat and breath, and
            // finds it again by its tracks. The hotter the day, the sooner.
            Hunt::Outlast => {
                let hot = ((land.warm.0 - 14.0) / 20.0).clamp(0.15, 1.0);
                runs < self.needs.sprint.min(prey.needs.sprint) || self.roll() < 0.45 * hot
            }
            _ => runs < self.needs.sprint.min(1.6 * prey.needs.sprint),
        };
        // What is chased turns: at the last moment, and into cover. In the air
        // that saves four of five.
        let turns = if prey.creature.flies() { 0.20 } else { 0.55 };
        caught && self.roll() < turns && self.brings_down(prey, land.pull)
    }

    /// The chance that something thrown brings it down, from there.
    fn throw(&self, prey: &Self, pull: Pull, gap: f64) -> f64 {
        let (_, far) = takes_along(self.creature, prey.creature, pull);
        // Spears thrown by trained hands hit a small target in 58 of 100
        // throws from 5 m and in 25 from 10 to 15 (Milks and others, 2019).
        let reach = match far {
            Arm::Bow => 22.0,
            Arm::Sling => 12.0,
            _ => 8.0,
        } * (prey.needs.mass / 30.0).cbrt().clamp(0.35, 2.0);
        let hits = 0.75
            * (-(gap / reach)).exp()
            * if prey.life.blood == Blood::Bird {
                0.5
            } else {
                1.0
            };
        let hunters = self.life.company.many().min(6.0);
        let f = Fighter::new(self.creature, far, pull);
        let Some(thrown) = f.throws(glam::Vec3::Y, glam::Vec3::X, 1.0) else {
            return 0.0;
        };
        let does = super::fight::wound(
            &thrown.blow(),
            prey.creature,
            crate::beast::Part::Trunk,
            prey.needs.mass,
        );
        // All of them throw; what is hurt is followed.
        1.0 - (1.0 - hits * (does * 2.5).min(1.0)).powf(hunters)
    }

    /// Whether it can kill what it has caught, before that hurts it too much.
    fn brings_down(&mut self, prey: &Self, pull: Pull) -> bool {
        let armed = self.creature.armed();
        let near = if armed {
            takes_along(self.creature, prey.creature, pull).0
        } else {
            Arm::Bare
        };
        let us = Fighter::new(self.creature, near, pull);
        let them = Fighter::new(prey.creature, Arm::Bare, pull);
        // A beast of prey has teeth and a grip: twice what claws alone do.
        let teeth = if armed { 1.0 } else { 2.2 };
        let many = self.life.company.many().min(8.0);
        let ours = best_way(&us, prey.creature, pull).1 * many * teeth;
        let theirs = best_way(&them, self.creature, pull).1
            * match prey.life.defence[0] {
                Defence::Charges => 1.0,
                Defence::Bluffs | Defence::Mobs => 0.5,
                _ => 0.15,
            };
        let good = ours / (ours + theirs / many.sqrt());
        self.roll() < good.powf(0.7)
    }

    /// What it would most like to do now, apart from what it fears.
    fn wants(&self, hour: f64, land: &Land) -> Act {
        let life = self.life;
        let awake = Needs::awake(life.hours, hour);
        let n = &self.needs;
        if life.blood == Blood::Cold && awake {
            let sun = Land::light(hour) > 0.5;
            if self.warmth < 26.0 && sun && land.air(hour) + 12.0 > self.warmth {
                return Act::Basks;
            }
        }
        if self.warmth > 41.5 {
            return Act::Cools;
        }
        if life.dries.is_some_and(|h| self.dry > 0.6 * h) {
            return Act::Bathes;
        }
        // How badly, each from 0 to beyond 1.
        let hungry = 1.0 - (self.fed / n.stores + 0.35).clamp(0.0, 1.2);
        let thirsty = if n.drink > 0.0 { 1.0 - self.water } else { 0.0 };
        let sleepy = match self.tired {
            t if t <= 0.0 => -1.0,
            t => t / n.sleep + if awake { -0.75 } else { 0.55 },
        };
        if thirsty > 0.45 && thirsty > hungry && sleepy < 0.9 {
            return Act::Drinks;
        }
        if sleepy > hungry.max(0.25) {
            return Act::Sleeps;
        }
        let begins = if matches!(
            self.act,
            Act::Feeds | Act::Searches | Act::Waits | Act::Scavenges
        ) {
            0.12
        } else {
            0.32
        };
        if hungry > begins && (awake || hungry > 0.85) {
            return Act::Searches;
        }
        if self.tired > 0.0 && !awake {
            Act::Sleeps
        } else {
            Act::Keeps
        }
    }
}

impl Object {
    fn dimmed(mut self, light: f64, by: &Living) -> Self {
        // Eyes made for the night do with little.
        let night = by.life.hours == super::table::Hours::Night;
        if night && light < 0.5 {
            self.shows = (self.shows * 6.0).min(12.0);
        }
        self
    }
}

/// How much faster water leaves a body in that air than in mild air.
pub fn dries_by(air: f64) -> f64 {
    1.0 + ((air - 20.0) / 18.0).max(0.0)
}

fn stands(act: Act) -> usize {
    Act::ALL
        .iter()
        .position(|a| *a == act)
        .expect("it is in the list")
}

fn dish(food: Food) -> usize {
    Food::ALL
        .iter()
        .position(|f| *f == food)
        .expect("it is in the list")
}

/// All of them, so many hours on from an hour of the day.
pub fn step(land: &mut Land, all: &mut [Living], hour: f64, hours: f64) {
    let light = Land::light(hour);
    let air = land.air(hour);
    if land.web.len() != all.len() {
        let pull = land.pull;
        let of = |a: &Living| {
            all.iter()
                .map(|b| takes(a.creature, b.creature, pull))
                .collect()
        };
        land.web = all.iter().map(of).collect();
    }
    for (_, left, _) in &mut land.dead {
        // It rots, and what is small eats of it.
        *left *= 0.5f64.powf(hours / 60.0);
    }
    land.dead.retain(|d| d.1 > 0.05);
    let mut killed: Vec<usize> = Vec::new();
    for me in 0..all.len() {
        if all[me].dead.is_some() {
            continue;
        }
        // ---- What it senses.
        let mut objects = Vec::new();
        let mut whose = Vec::new();
        for (k, other) in all.iter().enumerate() {
            if k == me || other.dead.is_some() || land.way(all[me].at, other.at).1 > 1500.0 {
                continue;
            }
            // What sleeps is no threat, and neither is what is not hunting.
            let after = other.after == Some(me)
                || matches!(
                    other.act,
                    Act::Searches | Act::Stalks | Act::Chases | Act::Waits
                );
            if after && land.web[k][me] > 0.0 {
                objects.push(all[me].sees(other, What::Hunter, land, light));
                whose.push(k);
            }
        }
        let body = Water {
            light: light as f32,
            clear: 1400.0,
            noise: 0.12,
            body: all[me].needs.mass.cbrt() as f32 * 0.3,
        };
        let mut senses = all[me].life.senses;
        if all[me].act == Act::Sleeps {
            // The ear stays open.
            senses.keen[0] = 0.0;
            senses.keen[2] *= 0.4;
        }
        let kept = all[me].kept.map(|(c, ago, _)| (c, ago));
        let contact = senses.contact(&objects, &body, kept);
        let old = all[me].kept;
        all[me].kept = contact.map(|c| {
            if c.door == crate::sea::senses::Door::Mind {
                let (was, ago, who) = old.expect("the mind had it");
                (was, ago + hours as f32 * 3600.0, who)
            } else {
                (c, 0.0, whose[c.object])
            }
        });
        let fears = all[me]
            .kept
            .filter(|(c, ..)| c.urge == Urge::Away)
            .map(|(.., who)| who);

        // ---- What it does.
        let wants = all[me].wants(hour, land);
        // Thirst that kills is worse than what might.
        let must = all[me].water < -0.8 || all[me].fed < -0.4 * all[me].needs.stores;
        let near = fears.filter(|who| {
            !must && land.way(all[me].at, all[*who].at).1 < all[me].needs.startles * 2.5
        });
        // Who is seen and stood up to has lost what it came for, as a rule.
        if let Some(who) = near
            && matches!(all[me].act, Act::Stands | Act::Hides)
            && all[me].roll() < hours * 12.0
        {
            all[who].after = None;
            all[who].kept = None;
            let less = all[who].needs.food * 0.03;
            all[who].ate[dish(Food::Prey)] += less;
            all[me].kept = None;
        }
        let mut act = if near.is_some() {
            let life = all[me].life;
            // The young and the many are bolder.
            match life.defence[usize::from(all[me].roll() < 0.35)] {
                Defence::Flees => Act::Flees,
                Defence::Hides | Defence::Rolls => Act::Hides,
                Defence::Poison | Defence::Bluffs | Defence::Charges | Defence::Mobs => Act::Stands,
            }
        } else {
            wants
        };
        if act == Act::Searches {
            act = forage(land, all, me, hour, hours, &mut killed);
        }
        let it = &mut all[me];
        // ---- What comes of it.
        let (walk, quick) = (it.needs.walk * it.lively().max(0.1), it.hurries());
        let goes = |it: &mut Living, to: [f64; 2], fast: f64| {
            let (d, far) = land.way(it.at, to);
            let by = (fast * hours * 3600.0).min(far);
            if far > 0.1 {
                it.heads = d[1].atan2(d[0]);
                land.moves(&mut it.at, d, by / far);
            }
            far - by
        };
        let mut works = 1.0;
        match act {
            Act::Drinks | Act::Bathes => {
                let near = land
                    .waters
                    .iter()
                    .copied()
                    .min_by(|a, b| land.way(it.at, *a).1.total_cmp(&land.way(it.at, *b).1))
                    .expect("there is water");
                let pace = if it.needs.flies.is_some() {
                    quick
                } else {
                    walk
                };
                if goes(it, near, pace) < 5.0 {
                    it.water = 1.0;
                    it.dry = 0.0;
                }
                works = 1.4;
            }
            Act::Flees => {
                if near.is_some() {
                    let away = it.heads + PI + (it.roll() - 0.5);
                    let to = [it.at[0] + 600.0 * away.cos(), it.at[1] + 600.0 * away.sin()];
                    goes(it, to, quick);
                }
                works = 5.0;
            }
            Act::Keeps | Act::Searches | Act::Feeds => {
                // It wanders a little, and turns about to look.
                let turn = (it.roll() - 0.5) * 2.5;
                it.heads += turn;
                let some = 40.0 * it.roll();
                let to = [
                    it.at[0] + some * it.heads.cos(),
                    it.at[1] + some * it.heads.sin(),
                ];
                goes(it, to, walk);
                works = 1.3;
            }
            Act::Chases | Act::Stalks => works = 4.0,
            Act::Sleeps => works = 0.6,
            _ => {}
        }
        if act == Act::Sleeps {
            it.tired = (it.tired - hours).max(-1.0);
        }
        // It is always some hours of sleep in debt for the hours it is awake.
        it.tired += hours * it.needs.sleep / 24.0;
        // The whole of a day's food is for a day of all these together.
        it.fed -= hours / 24.0
            * works
            * 0.88
            * if it.life.blood == Blood::Cold {
                it.lively().max(0.15) * 1.4
            } else {
                1.0
            };
        let heat = dries_by(air);
        it.water -= hours / 24.0 * heat * if it.needs.drink > 0.0 { 1.0 } else { 0.0 };
        it.dry += hours * heat;
        if it.life.blood == Blood::Cold {
            // Sun warms it by some fifteen degrees over the air; the large
            // take hours for it.
            let sun = match act {
                Act::Basks => 20.0 * light,
                Act::Cools | Act::Bathes => -6.0,
                _ => 9.0 * light,
            };
            let slow = 0.35 * it.needs.mass.powf(0.36);
            it.warmth += (air + sun - it.warmth) * (hours / slow).min(1.0);
            // The very large hold the warmth that they make.
            let own = (it.needs.mass / 5000.0).min(1.0) * 9.0;
            it.warmth = it.warmth.max(air + own * 0.6);
        }
        it.act = act;
        it.spent[stands(act)] += hours;

        if it.fed < -it.needs.stores {
            it.dead = Some("starved");
        }
        if it.water < -2.5 {
            it.dead = Some("thirst");
        }
        if it.life.dries.is_some_and(|h| it.dry > 2.0 * h) {
            it.dead = Some("dried out");
        }
    }
    for prey in killed {
        if all[prey].dead.is_some() {
            continue;
        }

        land.dead
            .push((all[prey].at, all[prey].needs.mass * 0.6, all[prey].creature));
        // One of a band is gone, and the band goes on; one alone is followed
        // by another of its kind, from elsewhere.
        if all[prey].life.company.many() < 2.0 {
            let far = all[prey].roll() * land.wide;
            all[prey].at = [far, land.wide - far];
        }
        all[prey].kept = None;
    }
}

/// Looks for what it eats, and eats: the food it is short of first.
fn forage(
    land: &mut Land,
    all: &mut [Living],
    me: usize,
    hour: f64,
    hours: f64,
    killed: &mut Vec<usize>,
) -> Act {
    let light = Land::light(hour);
    let need = all[me].needs;
    // Kilograms it can take in that time: a day's food in its feeding hours.
    let bite = need.food * hours / need.feeding * all[me].lively().max(0.1) * 1.25;
    // ---- Someone lies dead.
    let likes = all[me].eats(Food::Carrion).max(all[me].eats(Food::Prey));
    if likes > 0.0 {
        let sky = need.flies.is_some();
        let nose = f64::from(all[me].life.senses.keen[2]);
        // From the air one sees far; the nose tells it from down the wind.
        let finds = if sky && light > 0.3 {
            4000.0
        } else {
            150.0 + 1200.0 * nose
        };
        let found = (0..land.dead.len())
            .filter(|k| land.dead[*k].1 > 0.02 * need.food)
            .map(|k| (k, land.way(all[me].at, land.dead[k].0).1))
            .filter(|(_, far)| *far < finds)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((k, far)) = found {
            let pace = if sky {
                all[me].hurries()
            } else {
                need.walk * 1.5
            };
            let by = pace * hours * 3600.0;
            let there = land.dead[k].0;
            if far > by {
                let (d, _) = land.way(all[me].at, there);
                land.moves(&mut all[me].at, d, by / far);
                return Act::Searches;
            }
            all[me].at = there;
            // It gorges: who lives by the dead never knows when there is more.
            let many = all[me].life.company.many();
            let eaten = (bite * 4.0).min(land.dead[k].1 / many);
            land.dead[k].1 -= eaten * many;
            let own = all[me].after.is_some();
            let dish_ = if own && all[me].eats(Food::Prey) > 0.0 {
                Food::Prey
            } else {
                Food::Carrion
            };
            eat(&mut all[me], dish_, eaten);
            return Act::Scavenges;
        }
        all[me].after = None;
    }
    // ---- What it is most short of, by its habit.
    let total: f64 = all[me].ate.iter().sum::<f64>().max(1e-9);
    let (mut best, mut most) = (Food::Carrion, f64::MIN);
    for (food, share) in all[me].life.eats {
        if *food == Food::Carrion {
            continue;
        }
        let short = share - all[me].ate[dish(*food)] / total;
        if short > most {
            (best, most) = (*food, short);
        }
    }
    // ---- A hunt.
    if best == Food::Prey {
        let hunter = &all[me];
        let prey = all
            .iter()
            .enumerate()
            .filter(|(k, o)| *k != me && o.dead.is_none())
            .map(|(k, o)| {
                let wish = land.web[me][k];
                let far = land.way(hunter.at, o.at).1;
                let hidden = if o.act == Act::Hides { 0.3 } else { 1.0 };
                (k, wish * hidden / (1.0 + far / 900.0), far)
            })
            .filter(|p| p.1 > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((k, _, far)) = prey {
            all[me].after = Some(k);
            // To where it is, against the wind, and quietly.
            let pace = if need.flies.is_some() {
                all[me].hurries()
            } else {
                need.walk * 1.4
            };
            let by = pace * hours * 3600.0;
            let (d, _) = land.way(all[me].at, all[k].at);
            let reach = 60.0f64.min(need.startles + all[k].needs.startles);
            if far > by + reach {
                all[me].heads = d[1].atan2(d[0]);
                land.moves(&mut all[me].at, d, by / far);
                return if all[me].life.hunts == Hunt::Ambush && far < 500.0 {
                    Act::Waits
                } else {
                    Act::Searches
                };
            }
            // It takes a while to get near; most hunts end there.
            if all[me].roll() > hours * 3.0 {
                return if all[me].life.hunts == Hunt::Ambush {
                    Act::Waits
                } else {
                    Act::Stalks
                };
            }
            all[me].hunts.0 += 1;
            all[k].hunted.0 += 1;
            let prey = all[k].clone();
            if all[me].closes(&prey, land, light) {
                all[me].hunts.1 += 1;
                all[me].at = all[k].at;
                killed.push(k);
            } else {
                all[k].hunted.1 += 1;
                all[k].act = Act::Flees;
                // It has to get its breath, and looks for something else.
                all[me].after = None;
                all[me].fed -= 0.02;
                let less = all[me].needs.food * 0.02;
                all[me].ate[dish(Food::Prey)] += less;
            }
            return Act::Chases;
        }
        // Nobody about: what else there is.
        let second = all[me]
            .life
            .eats
            .iter()
            .filter(|e| !matches!(e.0, Food::Prey | Food::Carrion))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match second {
            Some((food, _)) => best = *food,
            None => return Act::Searches,
        }
    }
    // ---- What only the dead give, and nobody lies dead: it looks about.
    if best == Food::Carrion {
        // Beasts of the table are few; others die as well, unseen by us.
        let chance = hours
            * 0.05
            * need.range.sqrt().min(12.0)
            * if need.flies.is_some() { 1.0 } else { 0.4 };
        if all[me].roll() < chance {
            let at = all[me].at;
            let some = need.food * all[me].life.company.many() * 6.0;
            land.dead.push((at, some, all[me].creature));
        }
        let (a, b) = (all[me].roll(), all[me].roll());
        all[me].at = [a, b].map(|v| v * land.wide);
        return Act::Searches;
    }
    // ---- What is all about, or in the water.
    if best.in_water() {
        let near = land
            .waters
            .iter()
            .copied()
            .min_by(|a, b| {
                land.way(all[me].at, *a)
                    .1
                    .total_cmp(&land.way(all[me].at, *b).1)
            })
            .expect("there is water");
        let (d, far) = land.way(all[me].at, near);
        let pace = if need.flies.is_some() {
            all[me].hurries()
        } else {
            need.walk
        };
        let by = pace * hours * 3600.0;
        if far > by + 20.0 {
            all[me].heads = d[1].atan2(d[0]);
            land.moves(&mut all[me].at, d, by / far);
            return Act::Searches;
        }
        all[me].dry = 0.0;
        all[me].water = 1.0;
    }
    eat(&mut all[me], best, bite);
    let waits = !best.grows() && matches!(all[me].life.hunts, Hunt::Ambush | Hunt::Stoop);
    if waits { Act::Waits } else { Act::Feeds }
}

fn eat(it: &mut Living, food: Food, kilograms: f64) {
    let (worth, wet) = food.worth();
    let days = kilograms * worth / it.needs.energy;
    it.fed = (it.fed + days).min(it.needs.stores);
    it.ate[dish(food)] += kilograms;
    if it.needs.drink > 0.0 {
        it.water =
            (it.water + 0.5 * kilograms * wet / it.needs.drink.max(0.2 * it.needs.food)).min(1.0);
    }
}

/// One of each creature, set down on a piece of land.
pub fn everyone(land: &Land) -> Vec<Living> {
    super::table::LIVES
        .iter()
        .enumerate()
        .map(|(k, life)| {
            let a = k as f64 * 2.4;
            let r = land.wide * 0.46 * ((k as f64 + 0.5) / 19.0).sqrt();
            let mid = land.wide / 2.0;
            Living::new(
                life.creature,
                land.pull,
                [mid + r * a.cos(), mid + r * a.sin()],
            )
        })
        .collect()
}

/// Country of the middle latitudes, in summer.
pub fn country(pull: Pull, warm: (f64, f64)) -> Land {
    Land {
        wide: 3000.0,
        waters: vec![[600.0, 700.0], [2200.0, 1900.0], [1500.0, 2700.0]],
        warm,
        wind: 0.6,
        pull,
        web: Vec::new(),
        dead: Vec::new(),
    }
}

impl Guild {
    /// Whether it lives on others that have bones, dead or alive.
    pub fn eats_flesh(self) -> bool {
        self.kills() || self == Self::Scavenger
    }
}

#[cfg(test)]
mod tests {
    use super::super::table::{Hours, LIVES};
    use super::*;
    use crate::beast::Kind;

    fn days(land: &mut Land, many: usize) -> Vec<Living> {
        let mut all = everyone(land);
        for n in 0..many * 24 * 30 {
            let hour = (n as f64 / 30.0) % 24.0;
            step(land, &mut all, hour, 1.0 / 30.0);
        }
        all
    }

    /// Every creature there is has a life, of a guild, whose food adds up and
    /// is there to be had; every one that is hunted has a way out, and every
    /// guild has someone in it.
    #[test]
    fn nobody_is_without_habits() {
        for kind in Kind::ALL {
            let _ = Creature::Beast(kind).life();
        }
        for bird in super::super::table::Bird::ALL {
            let _ = Creature::Bird(bird).life();
        }
        for g in Guild::ALL {
            assert!(LIVES.iter().any(|l| l.guild == g), "{g:?}");
        }
        for l in LIVES {
            let sum: f64 = l.eats.iter().map(|e| e.1).sum();
            assert!((sum - 1.0).abs() < 1e-9, "{} eats {sum}", l.name);
            // What it hunts exists, or it would live on nothing.
            if l.eats.iter().any(|e| e.0 == Food::Prey) {
                let prey: Vec<_> = LIVES
                    .iter()
                    .filter(|o| takes(l.creature, o.creature, Pull::EARTH) > 0.0)
                    .map(|o| o.name)
                    .collect();
                println!("{} ({}) hunts {prey:?}", l.name, l.guild.term());
                assert!(!prey.is_empty(), "{} finds no prey", l.name);
                assert!(l.hunts != Hunt::None, "{}", l.name);
            }
        }
        // Nothing hunts the greatest.
        let horned = Creature::Beast(Kind::Horned);
        assert!(
            LIVES
                .iter()
                .all(|l| takes(l.creature, horned, Pull::EARTH) == 0.0)
        );
    }

    /// Food, sleep, speed and range for each.
    #[test]
    fn needs_go_by_weight() {
        for l in LIVES {
            let n = Needs::of(l.creature, Pull::EARTH);
            println!(
                "{:18} {:7.1} kg {:9.0} kJ {:6.2} kg food {:5.2} l; {:4.1} days in store; walks {:.1}, runs {:4.1}, flies {:4.1?} m/s; {:7.2} km2",
                l.name,
                n.mass,
                n.energy,
                n.food,
                n.drink,
                n.stores,
                n.walk,
                n.run,
                n.flies,
                n.range
            );
            assert!(n.food / n.mass < 1.6 && n.food > 0.0, "{}", l.name);
            assert!((0.05..3.0).contains(&n.walk), "{}", l.name);
        }
        let of = |c| Needs::of(c, Pull::EARTH);
        // A person runs 30 to 40 km/h and eats some kilograms a day.
        let man = of(Creature::Human);
        assert!((7.5..11.0).contains(&man.run) && (1.5..8.0).contains(&man.food));
        // Cold blood eats a tenth of what warm blood does.
        let lizard = of(Creature::Beast(Kind::Upright));
        assert!(lizard.energy < 2.0 * man.energy && lizard.mass > 5.0 * man.mass);
    }

    /// A month of it, all of them together: each finds food and water, sleeps,
    /// keeps its hours, does what it was made for, and nobody dies of being
    /// badly made. Hunters fail more often than not.
    #[test]
    fn everyone_lives() {
        let mut land = country(Pull::EARTH, (25.0, 11.0));
        let many = 30;
        let all = days(&mut land, many);
        let (mut begun, mut won) = (0, 0);
        for it in &all {
            let day = |a: Act| it.spent[stands(a)] / many as f64;
            let mut acts: Vec<_> = Act::ALL
                .iter()
                .filter(|a| day(**a) > 0.02)
                .map(|a| format!("{a:?} {:.1}", day(*a)))
                .collect();
            acts.truncate(15);
            println!(
                "{}: {}; hunts {:?}, hunted {:?}, fed {:.1} of {:.1} {:?}",
                it.life.name,
                acts.join(", "),
                it.hunts,
                it.hunted,
                it.fed,
                it.needs.stores,
                it.dead
            );
            begun += it.hunts.0;
            won += it.hunts.1;
        }
        println!("{won} of {begun} hunts won");
        for it in &all {
            let name = it.life.name;
            let day = |a: Act| it.spent[stands(a)] / many as f64;
            assert_eq!(it.dead, None, "{name}");
            assert!(it.fed > 0.0, "{name} is starving");
            assert!(
                (0.5 * it.needs.sleep..1.8 * it.needs.sleep + 1.0).contains(&day(Act::Sleeps)),
                "{name} sleeps {:.1}",
                day(Act::Sleeps)
            );
            assert!(day(Act::Keeps) > 0.2, "{name} has no time for its own");
            // It lives on what it was made to eat.
            let total: f64 = it.ate.iter().sum();
            for (food, share) in it.life.eats {
                let ate = it.ate[dish(*food)] / total;
                assert!(
                    ate > 0.0 || *share < 0.12 || matches!(food, Food::Prey | Food::Carrion),
                    "{name} never had {food:?}"
                );
            }
            if it.life.dries.is_some() {
                assert!(day(Act::Bathes) > 0.0);
            }
            if it.life.blood == Blood::Cold && it.life.hours == Hours::Day {
                assert!(day(Act::Basks) > 0.1, "{name} never lay in the sun");
            }
        }
        assert!(begun > 30 && won > 3);
        assert!((0.04..0.6).contains(&(f64::from(won) / f64::from(begun))));
    }

    /// The laws reach them: cold makes cold blood slow, and it lies in the sun
    /// longer; heat drives the bog horse to the water; and where more pulls,
    /// they are lighter and need less.
    #[test]
    fn they_heed_the_world() {
        let of = |warm| {
            let all = days(&mut country(Pull::EARTH, warm), 10);
            let it = all.iter().find(|i| i.life.name == "lizardfolk").unwrap();
            it.spent[stands(Act::Basks)] / 10.0
        };
        let (cool, hot) = (of((17.0, 6.0)), of((32.0, 20.0)));
        println!("lizardfolk bask {cool:.1} h where it is cool, {hot:.1} where it is hot");
        assert!(cool > hot && dries_by(34.0) > 1.5 * dries_by(18.0));
        assert!(Needs::lively(Blood::Cold, 15.0) < 0.35 * Needs::lively(Blood::Cold, 32.0));
        for c in [Creature::Human, Creature::Beast(Kind::BogHorse)] {
            let (a, b) = (Needs::of(c, Pull::EARTH), Needs::of(c, Pull(14.0)));
            assert!(b.mass < a.mass && b.food < a.food);
        }
    }

    /// One comes up against the wind and unseen, or not at all.
    #[test]
    fn eyes_have_a_field_and_noses_a_wind() {
        let land = country(Pull::EARTH, (25.0, 11.0));
        let mut horse = Living::new(
            Creature::Beast(Kind::Silverleap),
            Pull::EARTH,
            [1500.0, 1500.0],
        );
        horse.heads = 0.0;
        let mut man = Living::new(Creature::Human, Pull::EARTH, [1500.0, 1500.0]);
        let mut meets = |off: f64, far: f64| {
            man.at = [1500.0 + far * off.cos(), 1500.0 + far * off.sin()];
            horse.sees(&man, What::Hunter, &land, 1.0)
        };
        assert!(meets(0.0, 100.0).shows > 0.3);
        assert!(meets(PI, 100.0).shows == 0.0);
        // The wind blows towards 0.6: it brings what stands at 0.6 + a half
        // turn, and nothing of what stands at 0.6.
        assert!(meets(0.6 + PI, 100.0).upstream && !meets(0.6, 100.0).upstream);
    }
}
