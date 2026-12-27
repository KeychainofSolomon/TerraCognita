//! Wicklings: gnats with a light of their own, and a people. Nobody leads the
//! single one. It smells the roads its kind has walked, sees the lights of
//! others and answers them, and does the next thing. What a hive does comes
//! of that, and of who rules it.
//!
//! Hives are far apart, about one to each kilometre of rock, so whoever meets
//! wicklings in one hall mostly meets those of one hive, and meets them again
//! some storeys lower. Where the lands of two hives touch there is war.

use super::hall::Hall;
use crate::beast::paint::cloud;
use crate::beast::{Dice, smooth};
use glam::{DVec3, IVec3, Vec3};
use std::f32::consts::TAU;

/// How large a piece of the world has one hive in it, in metres.
pub const LAND: f64 = 1000.0;

/// What a swarm burns in at war: blood orange if it comes to take a hive, and
/// green if it holds its own.
pub const TAKES: Vec3 = Vec3::new(1.00, 0.13, 0.025);
pub const HOLDS: Vec3 = Vec3::new(0.26, 1.00, 0.24);

/// How long a scent stays, in seconds, if nobody renews it.
const FADES: f32 = 150.0;
/// How far off one sees another's light, if no rock is between them.
const SEES: f32 = 6.0;
/// How far the scent of a queen or of a duke carries.
const REIGNS: f32 = 6.5;

/// Who sits in a hive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    Queen,
    /// Of a hive that was taken: one of its own that has grown fat, and passes
    /// on what the queen of another wants.
    Duke,
    /// Nobody, for the time being.
    None,
}

/// A hive as the world has it, whether anybody looks or not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hive {
    pub id: u64,
    pub at: DVec3,
    /// Its colour, and its call: twelve beats, lit or dark.
    pub ink: Vec3,
    pub call: u16,
    /// How strong it is, from 0.5 to 1.5: its land reaches that much further.
    pub strong: f32,
    pub rule: Rule,
    /// Whose queen it obeys, if it was taken.
    pub under: Option<u64>,
}

fn dice(seed: u64, cell: IVec3) -> Dice {
    let mut h = seed ^ 0x3c79_ac49_2ba7_b653;
    for v in cell.to_array() {
        h = (h ^ v as u32 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        h ^= h >> 29;
    }
    Dice(h)
}

/// The hive of one piece of the world.
fn hive_of(seed: u64, cell: IVec3) -> Hive {
    let mut d = dice(seed, cell);
    // Not near the edges of its piece, or two would sit side by side.
    let mut place = || 0.18 + 0.64 * f64::from(d.roll());
    let at = (cell.as_dvec3() + DVec3::new(place(), place(), place())) * LAND;
    // In peace all hives burn warm, each a little otherwise.
    let inks = [
        Vec3::new(1.00, 0.62, 0.16),
        Vec3::new(1.00, 0.46, 0.12),
        Vec3::new(1.00, 0.84, 0.40),
        Vec3::new(1.00, 0.40, 0.24),
    ];
    let ink = inks[(d.roll() * 3.99) as usize];
    // A call begins with light and ends in the dark, and has three to five
    // flashes in it.
    let mut call = 1u16;
    while call.count_ones() < 3 + (d.roll() * 2.9) as u32 {
        call |= 1 << (2 + (d.roll() * 6.99) as u32);
    }
    Hive {
        id: d.0 | 1,
        at,
        ink,
        call,
        strong: 0.5 + d.roll(),
        rule: Rule::Queen,
        under: None,
    }
}

/// Whose land a place is, and who is next to it; and how near the border is,
/// from 0 far from any to 1 upon it. The strong of two takes from the weak:
/// where one lies well within the reach of a much stronger one it was taken,
/// obeys that, and has a duke.
pub fn land_of(seed: u64, at: DVec3) -> (Hive, Hive, f32) {
    let here = (at / LAND).floor().as_ivec3();
    let mut all: Vec<(f64, Hive)> = Vec::with_capacity(27);
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                let h = hive_of(seed, here + IVec3::new(x, y, z));
                all.push((h.at.distance(at) / f64::from(h.strong).sqrt(), h));
            }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut own, next) = (all[0].1, all[1].1);
    let lord = all[1..].iter().map(|(_, h)| h).find(|h| {
        h.strong > 1.8 * own.strong && h.at.distance(own.at) < LAND * f64::from(h.strong) * 0.75
    });
    if let Some(lord) = lord {
        own.rule = Rule::Duke;
        own.under = Some(lord.id);
    }
    let edge = 1.0 - ((all[1].0 - all[0].0) / (0.12 * LAND)).clamp(0.0, 1.0);
    (own, next, edge as f32)
}

/// What one is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Worker,
    /// Three times as long, with a hind body in two fat parts.
    Queen,
    /// Fat too, in one part.
    Duke,
}

/// What one does. What its light does comes of that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Along a road of scent, out or home.
    Goes,
    /// Off the road, after food.
    Seeks,
    /// It has found some, and says so.
    Feeds,
    /// Round another, in turn with it.
    Dances,
    /// High up on the rock, nearly dark.
    Rests,
    /// It tells of a hunter, and is gone.
    Warns,
    Flees,
    /// Dark, flat on the rock, until it is over.
    Cowers,
    /// Against one of another hive.
    Fights,
    /// With its queen, to take a hive.
    Marches,
    /// About its hive or its queen.
    Guards,
    Falls,
}

#[derive(Clone, Copy, Debug)]
pub struct Bug {
    pub at: Vec3,
    pub way: Vec3,
    /// Which of the hives here it is of.
    pub hive: usize,
    pub kind: Kind,
    pub act: Act,
    /// How long it has done that, and how long it will.
    pub since: f32,
    pub left: f32,
    pub whom: Option<usize>,
    /// Where it is on its road, and whether it goes home.
    mark: f32,
    home: bool,
    /// How bright it is now.
    pub light: f32,
    /// How ready it is to go for strangers, and how much it still can take.
    pub angry: f32,
    /// The colour it burns in now.
    pub burns: Vec3,
    life: f32,
    own: f32,
}

/// A road: where it runs, and how much it smells there still.
#[derive(Clone, Debug, Default)]
pub struct Road {
    pub at: Vec<Vec3>,
    pub scent: Vec<f32>,
}

/// A hive as far as this hall has to do with it.
#[derive(Clone, Debug)]
pub struct Camp {
    pub hive: Hive,
    /// Where it hangs, if it is in this hall: at the root of what, how thick
    /// that is, and how large it is itself.
    pub nest: Option<Nest>,
    pub road: Road,
    /// How many it can still send, and when the next comes.
    pub stock: i32,
    next: f32,
    /// How much it has against the others here.
    grudge: f32,
    /// How far a duke has grown, from 0 to 1, where there is no queen.
    grows: f32,
    marches: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Nest {
    pub at: Vec3,
    /// Half as wide as the rock it is built round.
    pub core: f32,
    pub half: f32,
}

/// What has happened, for whoever tells of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Alarm,
    War,
    QueenFell(usize),
    Taken(usize),
    Duke(usize),
    Beaten(usize),
    /// It has raised a queen of its own.
    Crowned(usize),
}

/// All wicklings of a hall.
#[derive(Clone, Debug, Default)]
pub struct Swarm {
    pub bugs: Vec<Bug>,
    pub camps: Vec<Camp>,
    pub news: Vec<(f32, News)>,
    time: f32,
    dice: u64,
}

/// How bright one is that has done so for so long: each act has its own beat,
/// and those of one hive call alike. `beat` runs on for all of a hive.
pub fn light(act: Act, since: f32, own: f32, call: u16, rule: bool) -> f32 {
    let flash = |t: f32, long: f32| smooth(0.0, 0.05, t) * smooth(long, long * 0.45, t);
    let calls = |beat: f32, every: f32| {
        let t = (since + own * every).rem_euclid(every) / beat;
        let n = t as u32;
        if n < 12 && call >> n & 1 == 1 {
            flash(t.fract(), 0.95)
        } else {
            0.0
        }
    };
    let breath = 0.05 + 0.04 * (since * 0.9 + own * TAU).sin();
    if rule {
        // Whoever rules is never quite dark: a slow swell.
        return 0.45 + 0.30 * (since * 1.1).sin();
    }
    match act {
        Act::Goes => breath + calls(0.17, 5.0 + 3.0 * own),
        Act::Seeks => breath + 0.8 * calls(0.17, 8.0 + 5.0 * own),
        // Come here: a long swell, over and over.
        Act::Feeds => 0.10 + 0.90 * (since * 2.0).sin().max(0.0).powi(2),
        // In turn: one when the other is dark, faster and faster, and at the
        // end both at once.
        Act::Dances => {
            let fast = 1.2 + 0.35 * since.min(9.0);
            let turn = if own < 0.5 { 0.0 } else { 0.5 };
            if since > 9.0 {
                smooth(12.0, 9.5, since)
            } else {
                flash((0.5 * since * fast + turn).fract() * 2.0, 0.9)
            }
        }
        Act::Rests => 0.02 + 0.10 * (since * 0.55 + own * TAU).sin().max(0.0).powi(6),
        // Three short ones, and dark.
        Act::Warns => {
            let t = since / 0.11;
            if t < 6.0 && (t as u32).is_multiple_of(2) {
                1.4
            } else {
                0.0
            }
        }
        Act::Flees | Act::Cowers => 0.0,
        Act::Fights => 0.35 + 0.85 * f32::from((since * 9.0 + own * 3.0).fract() < 0.4),
        Act::Marches => 0.25 + 0.75 * flash((since * 1.6).fract() * 0.9, 0.5),
        Act::Guards => breath + 0.5 * calls(0.17, 6.0),
        Act::Falls => 0.8 * (-1.1 * since).exp(),
    }
}

impl Swarm {
    /// Those of a hall that lies there in the world. If the hive itself is in
    /// it, that hangs where the largest stone hangs from the roof.
    pub fn of(hall: &Hall, seed: u64, at: DVec3, many: usize, nest: bool) -> Self {
        let (own, next, edge) = land_of(seed, at);
        let mut it = Swarm {
            dice: hall.seed ^ 0x51f0_11f7,
            ..Self::default()
        };
        if many == 0 {
            return it;
        }
        it.camp(hall, own, nest);
        let guests = if edge > 0.0 {
            (many as f32 * 0.45 * edge) as usize
        } else {
            0
        };
        for _ in 0..many - guests {
            it.hatch(hall, 0, true);
        }
        if guests > 0 {
            it.camp(hall, next, false);
            for _ in 0..guests {
                it.hatch(hall, 1, true);
            }
        }
        it
    }

    fn roll(&mut self) -> f32 {
        let mut d = Dice(self.dice);
        let r = d.roll();
        self.dice = d.0;
        r
    }

    /// One more hive has to do with this hall.
    pub fn camp(&mut self, hall: &Hall, hive: Hive, nest: bool) -> usize {
        let nest = nest
            .then(|| hall.roof_stone())
            .flatten()
            .map(|(at, core)| Nest {
                at,
                core,
                half: 1.35 * core + 0.24,
            });
        // From one end of the hall to the other, or to the hive.
        let k = self.camps.len();
        let turn = TAU * (0.07 + 0.31 * k as f32 + 0.1 * self.roll());
        let open = |a: f32| {
            let way = Vec3::new(a.cos(), 0.12, a.sin()).normalize();
            let mid = Vec3::new(0.0, 2.2, 0.0);
            hall.hit(mid, way)
                .map_or(mid + way * 10.0, |p| p - way * 0.35)
        };
        let from = open(turn);
        let to = nest.map_or_else(|| open(turn + 2.6), |n| n.at - Vec3::Y * (n.half + 0.15));
        let mut road = Road::default();
        const STEPS: usize = 28;
        for s in 0..=STEPS {
            let t = s as f32 / STEPS as f32;
            let bend = (t * TAU * 0.5).sin();
            let mut p = from.lerp(to, t)
                + Vec3::new(
                    (t * 9.0).sin() * 0.8,
                    0.5 * bend,
                    (t * 7.0 + 1.0).cos() * 0.8,
                ) * bend;
            for _ in 0..6 {
                let (d, off) = hall.near(p);
                if d < 0.45 {
                    p += off * (0.45 - d);
                }
            }
            road.at.push(p);
            road.scent.push(1.0);
        }
        self.camps.push(Camp {
            hive,
            nest,
            road,
            stock: 60,
            next: 4.0,
            grudge: 0.0,
            grows: if hive.rule == Rule::Duke { 1.0 } else { 0.0 },
            marches: false,
        });
        k
    }

    /// One comes: out of its hive or in by the road; or it was there already.
    fn hatch(&mut self, hall: &Hall, camp: usize, there: bool) -> usize {
        let (own, t) = (self.roll(), self.roll());
        let road = &self.camps[camp].road.at;
        let last = road.len() - 1;
        let mark = if there {
            t * last as f32
        } else if self.camps[camp].nest.is_some() {
            last as f32
        } else {
            0.0
        };
        let k = (mark as usize).min(last);
        let at = road[k] + Vec3::new(own - 0.5, t - 0.5, (own * 7.0).fract() - 0.5) * 0.4;
        let at = if hall.off(at) > 0.05 { at } else { road[k] };
        self.bugs.push(Bug {
            at,
            way: Vec3::ZERO,
            hive: camp,
            kind: Kind::Worker,
            act: Act::Goes,
            since: own * 5.0,
            left: 4.0 + 14.0 * t,
            whom: None,
            mark,
            home: own < 0.5,
            light: 0.0,
            angry: 0.0,
            burns: self.camps[camp].hive.ink,
            life: 1.0,
            own,
        });
        self.bugs.len() - 1
    }

    /// Those of another hive come with their queen, to take this one.
    pub fn invade(&mut self, hall: &Hall, hive: Hive, many: usize) {
        let k = self.camp(hall, hive, false);
        self.camps[k].marches = true;
        self.camps[k].stock = 0;
        for _ in 0..many {
            let n = self.hatch(hall, k, false);
            let b = &mut self.bugs[n];
            (b.act, b.left) = (Act::Marches, 900.0);
        }
        let n = self.hatch(hall, k, false);
        self.crowns(n, Kind::Queen);
        self.bugs[n].act = Act::Marches;
        self.bugs[n].left = 900.0;
        // They come as they mean it.
        for b in self.bugs.iter_mut().filter(|b| b.hive == k) {
            b.burns = TAKES;
        }
        self.tells(News::War);
    }

    fn crowns(&mut self, n: usize, kind: Kind) {
        let b = &mut self.bugs[n];
        b.kind = kind;
        b.life = if kind == Kind::Queen { 26.0 } else { 12.0 };
        (b.act, b.left, b.since) = (Act::Guards, 1e9, 0.0);
        b.whom = None;
    }

    fn tells(&mut self, news: News) {
        self.news.insert(0, (self.time, news));
        self.news.truncate(6);
    }

    /// What those of a hive burn in: warm in peace, and at war by which side
    /// they are on.
    fn stance(&self, camp: usize) -> Vec3 {
        if self.camps[camp].marches {
            TAKES
        } else if (0..self.camps.len()).any(|k| self.camps[k].marches && !self.kin(k, camp)) {
            HOLDS
        } else {
            self.camps[camp].hive.ink
        }
    }

    /// Whether those of a hive are on the march.
    pub fn at_war(&self, camp: usize) -> bool {
        self.camps[camp].marches
    }

    /// What happened last, and how long ago.
    pub fn last(&self) -> Option<(f32, News)> {
        self.news.first().map(|(t, n)| (self.time - t, *n))
    }

    /// Whether two are of one people: of one hive, or one obeys the other.
    pub fn kin(&self, a: usize, b: usize) -> bool {
        let lord = |k: usize| {
            let h = &self.camps[k].hive;
            h.under.unwrap_or(h.id)
        };
        a == b || lord(a) == lord(b)
    }

    /// Who rules where one is: a queen it can smell comes before any duke.
    fn rules(&self, n: usize) -> Option<usize> {
        let b = &self.bugs[n];
        let near = |kind: Kind| {
            (0..self.bugs.len()).find(|k| {
                let o = &self.bugs[*k];
                o.kind == kind
                    && o.act != Act::Falls
                    && self.kin(o.hive, b.hive)
                    && o.at.distance(b.at) < REIGNS
            })
        };
        near(Kind::Queen).or_else(|| near(Kind::Duke))
    }

    /// One was taken there, by whoever hunts it. All that see it tell the
    /// others, and are gone.
    pub fn attacked(&mut self, hall: &Hall, n: usize) {
        if self.bugs[n].act == Act::Falls {
            return;
        }
        let at = self.bugs[n].at;
        self.scares(hall, at, SEES);
        let (hive, kind) = (self.bugs[n].hive, self.bugs[n].kind);
        if kind != Kind::Worker {
            self.falls(n);
            return;
        }
        // Another comes for it, some time, by the road.
        self.bugs[n].act = Act::Falls;
        self.bugs[n].left = 0.0;
        self.camps[hive].stock += 1;
    }

    /// Something is there that eats wicklings.
    fn scares(&mut self, hall: &Hall, at: Vec3, far: f32) {
        let mut told = false;
        for n in 0..self.bugs.len() {
            let b = &self.bugs[n];
            let deaf = matches!(b.act, Act::Warns | Act::Flees | Act::Cowers | Act::Falls);
            let d = b.at.distance(at);
            if deaf || b.kind != Kind::Worker || d > far || !clear(hall, b.at, at) {
                continue;
            }
            let b = &mut self.bugs[n];
            (b.act, b.since, b.left) = (Act::Warns, -0.03 * d, 0.70 + 0.03 * d);
            b.way += (b.at - at).normalize_or(Vec3::Y) * 1.2;
            told = true;
        }
        if told
            && !self
                .news
                .iter()
                .any(|(t, n)| *n == News::Alarm && self.time - t < 6.0)
        {
            self.tells(News::Alarm);
        }
    }

    /// `hunters`: where those are that eat them, and how far one shuns each.
    /// `food`: where there is something for them.
    pub fn step(&mut self, hall: &Hall, dt: f32, hunters: &[(Vec3, f32)], food: &[Vec3]) {
        self.time += dt;
        for (at, far) in hunters {
            self.scares(hall, *at, *far);
        }
        for c in &mut self.camps {
            for s in &mut c.road.scent {
                *s = (*s - dt / FADES).max(0.0);
            }
            c.grudge = (c.grudge - dt * 0.004).max(0.0);
        }
        self.sees(hall);
        for n in 0..self.bugs.len() {
            self.bugs[n].since += dt;
            self.bugs[n].left -= dt;
            if self.bugs[n].left < 0.0 {
                self.next(hall, n, food);
            }
            self.flies(hall, n, dt);
            let b = &self.bugs[n];
            let war = self.stance(b.hive);
            let call = self.camps[b.hive].hive.call;
            let to = light(b.act, b.since, b.own, call, b.kind != Kind::Worker);
            let b = &mut self.bugs[n];
            b.burns = b.burns.lerp(war, 1.0 - (-0.9 * dt).exp());
            // A light goes on faster than it goes out.
            let soon = if to > b.light { 30.0 } else { 11.0 };
            b.light += (to - b.light) * (1.0 - (-soon * dt).exp());
        }
        self.fights(dt);
        self.reigns(hall, dt);
        self.comes(hall, dt);
    }

    /// Lights that others see: an alarm runs from one to the next, and
    /// strangers are known by their call.
    fn sees(&mut self, hall: &Hall) {
        let warns: Vec<Vec3> = (self.bugs.iter())
            .filter(|b| b.act == Act::Warns && (0.25..0.34).contains(&b.since))
            .map(|b| b.at)
            .collect();
        for at in warns {
            self.scares(hall, at, SEES * 0.75);
        }
        // One of them looks round in each step: that is often enough.
        if self.bugs.is_empty() || self.camps.len() < 2 {
            return;
        }
        let looks = 1 + self.bugs.len() / 12;
        for _ in 0..looks {
            let n = (self.roll() * self.bugs.len() as f32) as usize % self.bugs.len();
            let b = self.bugs[n];
            if b.kind != Kind::Worker
                || matches!(b.act, Act::Fights | Act::Falls | Act::Warns | Act::Flees)
            {
                continue;
            }
            // What rules decides how it takes strangers. A queen in the field
            // makes them furious; a duke leaves it to a queen that is not
            // there, so his hold still unless they are touched.
            let rule = self.rules(n).map(|k| self.bugs[k].kind);
            let far = match rule {
                Some(Kind::Queen) => 5.0,
                Some(_) => 1.3,
                None => 2.4,
            };
            let foe = (0..self.bugs.len())
                .filter(|k| {
                    let o = &self.bugs[*k];
                    o.act != Act::Falls && !self.kin(o.hive, b.hive)
                })
                .map(|k| {
                    // Whoever sees the one that rules goes for her, past all
                    // that stand nearer.
                    let o = &self.bugs[k];
                    let worth = if o.kind == Kind::Worker { 1.0 } else { 0.4 };
                    (o.at.distance(b.at) * worth, k)
                })
                .filter(|(d, _)| *d < far)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, foe)) = foe.filter(|(_, k)| clear(hall, b.at, self.bugs[*k].at)) else {
                continue;
            };
            self.camps[b.hive].grudge += 0.05;
            let angry = match rule {
                Some(Kind::Queen) => 1.0,
                Some(_) => 0.5,
                None => 0.25 + self.camps[b.hive].grudge.min(0.6),
            };
            if self.roll() < angry {
                let b = &mut self.bugs[n];
                b.angry = angry;
                (b.act, b.since, b.left, b.whom) = (Act::Fights, 0.0, 6.0, Some(foe));
                let o = &mut self.bugs[foe];
                if o.kind == Kind::Worker && !matches!(o.act, Act::Fights | Act::Falls) {
                    (o.act, o.since, o.left, o.whom) = (Act::Fights, 0.0, 6.0, Some(n));
                }
            }
        }
    }

    /// What one does when it is done with something.
    fn next(&mut self, hall: &Hall, n: usize, food: &[Vec3]) {
        let (roll, long) = (self.roll(), self.roll());
        let b = self.bugs[n];
        let camp = &self.camps[b.hive];
        let calm = |b: &mut Bug, act: Act, left: f32| {
            (b.act, b.since, b.left, b.whom) = (act, 0.0, left, None);
        };
        let marches = camp.marches;
        let mate = (0..self.bugs.len()).find(|k| {
            let o = &self.bugs[*k];
            *k != n
                && o.hive == b.hive
                && o.kind == Kind::Worker
                && matches!(o.act, Act::Goes | Act::Seeks | Act::Rests)
                && o.at.distance(b.at) < 3.0
        });
        let b = &mut self.bugs[n];
        match b.act {
            Act::Warns => calm(b, Act::Flees, 1.4 + 0.8 * long),
            Act::Flees => calm(b, Act::Cowers, 6.0 + 9.0 * long),
            Act::Falls => {}
            _ if b.kind != Kind::Worker => b.left = 1e9,
            _ if marches => calm(b, Act::Marches, 600.0),
            Act::Dances => {
                b.home = true;
                calm(b, Act::Goes, 12.0);
            }
            Act::Seeks if roll < 0.55 => {
                let near = food.iter().any(|f| f.distance(b.at) < 1.2);
                if near {
                    calm(b, Act::Feeds, 5.0 + 5.0 * long);
                } else {
                    calm(b, Act::Goes, 10.0 + 10.0 * long);
                }
            }
            Act::Feeds => {
                // Home with it, and the road smells of that.
                b.home = true;
                calm(b, Act::Goes, 25.0);
            }
            _ => match (roll * 100.0) as u32 {
                0..18 => calm(b, Act::Rests, 14.0 + 25.0 * long),
                18..34 if mate.is_some() => {
                    let m = mate.expect("just seen");
                    calm(b, Act::Dances, 12.0);
                    (b.whom, b.own) = (Some(m), 0.5 * b.own.fract());
                    let o = &mut self.bugs[m];
                    calm(o, Act::Dances, 12.0);
                    (o.whom, o.own) = (Some(n), 0.5 + 0.49 * o.own.fract());
                }
                34..62 => calm(b, Act::Seeks, 7.0 + 8.0 * long),
                _ => {
                    b.home = roll > 0.8 || b.home;
                    calm(b, Act::Goes, 10.0 + 14.0 * long);
                }
            },
        }
        let _ = hall;
    }

    /// Where it flies.
    fn flies(&mut self, hall: &Hall, n: usize, dt: f32) {
        let b = self.bugs[n];
        let t = self.time * 1.1 + b.own * 60.0;
        let mut fast = if b.kind == Kind::Worker { 0.75 } else { 0.42 };
        let mut want = Vec3::new(
            (t * 1.7).sin() + 0.6 * (t * 3.1).cos(),
            0.9 * (t * 2.3).sin(),
            (t * 1.4).cos() + 0.6 * (t * 2.7).sin(),
        ) * 0.22;
        let mut lands = false;
        let to = |p: Vec3| (p - b.at).normalize_or_zero();
        let target = b.whom.and_then(|k| self.bugs.get(k)).map(|o| (o.at, o.act));
        match b.act {
            Act::Goes => {
                let camp = &mut self.camps[b.hive];
                let last = (camp.road.at.len() - 1) as f32;
                let k = (b.mark as usize).min(camp.road.at.len() - 1);
                if camp.road.scent[k] < 0.04 {
                    // The road is gone here: it looks for it.
                    want *= 3.0;
                }
                want += to(camp.road.at[k]) * 0.9;
                if b.at.distance(camp.road.at[k]) < 0.7 {
                    camp.road.scent[k] = (camp.road.scent[k] + 0.12).min(1.0);
                    let b = &mut self.bugs[n];
                    b.mark += if b.home { 1.0 } else { -1.0 };
                    if b.mark < 0.0 || b.mark > last {
                        b.mark = b.mark.clamp(0.0, last);
                        b.home = !b.home;
                    }
                }
            }
            Act::Seeks => want *= 3.4,
            Act::Feeds => {
                fast *= 0.35;
                want *= 1.4;
            }
            Act::Dances => {
                // Round a place between them, closer and closer, and upward.
                if let Some((o, Act::Dances)) = target {
                    let mid = b.at.lerp(o, 0.5);
                    let half = 0.42 - 0.030 * b.since.min(10.0);
                    let turn = self.time * (1.6 + 0.25 * b.since.min(10.0))
                        + if b.own < 0.5 { 0.0 } else { TAU * 0.5 };
                    let at =
                        mid + Vec3::new(turn.cos(), 0.35 * (turn * 0.5).sin(), turn.sin()) * half;
                    want = (at - b.at) * 5.0 + Vec3::Y * 0.10;
                    fast = 1.2;
                } else {
                    self.bugs[n].left = 0.0;
                }
            }
            Act::Rests | Act::Cowers => {
                let (d, off) = hall.near(b.at);
                // Up, and onto the rock.
                want = Vec3::Y * if b.act == Act::Rests { 0.9 } else { 0.4 } - off * 0.5;
                lands = d < 0.10 && (off.y < 0.35 || b.act == Act::Cowers);
                fast = if b.act == Act::Cowers { 1.6 } else { 0.7 };
            }
            Act::Warns | Act::Flees => {
                fast = 2.6;
                want = want * 3.0 + b.way.normalize_or(Vec3::Y) + Vec3::Y * 0.4;
            }
            Act::Fights => {
                if let Some((o, act)) = target.filter(|(_, a)| *a != Act::Falls) {
                    let _ = act;
                    let turn = self.time * 9.0 + b.own * TAU;
                    let round = Vec3::new(turn.cos(), (turn * 1.3).sin(), turn.sin()) * 0.10;
                    want = (o + round - b.at) * 4.0;
                    fast = 1.9;
                } else {
                    self.bugs[n].left = 0.0;
                }
            }
            Act::Marches => {
                // Behind their queen, and she goes for the hive; or for what
                // rules it, where that is out.
                let queen = (0..self.bugs.len()).find(|k| {
                    let o = &self.bugs[*k];
                    o.kind == Kind::Queen && o.hive == b.hive && o.act != Act::Falls
                });
                let aim = self.aim(b.hive);
                if b.kind == Kind::Queen {
                    want += to(aim) * if b.at.distance(aim) > 1.6 { 0.8 } else { 0.1 };
                    fast = 0.50;
                } else if let Some(q) = queen {
                    let o = self.bugs[q].at;
                    let ahead = (aim - o).normalize_or_zero() * 0.9;
                    let a = b.own * TAU + self.time * 0.6;
                    let ring = Vec3::new(a.cos(), 0.6 * (a * 2.0).sin(), a.sin())
                        * (0.5 + 0.8 * (b.own * 9.0).fract());
                    want = (o + ahead + ring - b.at) * 1.6;
                    fast = 1.1;
                }
            }
            Act::Guards => {
                let seat = self.camps[b.hive]
                    .nest
                    .map(|n| n.at - Vec3::Y * (n.half + 0.25));
                if let Some(p) = seat {
                    want += (p - b.at) * 0.8;
                }
                fast = 0.4;
            }
            Act::Falls => {
                let b = &mut self.bugs[n];
                if hall.off(b.at) > 0.03 && b.at.y > hall.level {
                    // So light a thing falls slowly, and turns as it does.
                    b.way = b.way.lerp(
                        Vec3::new(want.x * 0.5, -1.3, want.z * 0.5),
                        1.0 - (-2.0 * dt).exp(),
                    );
                    b.at += b.way * dt;
                }
                return;
            }
        }
        let (d, off) = hall.near(b.at);
        let b = &mut self.bugs[n];
        if lands {
            b.way = Vec3::ZERO;
            b.at += off * (0.018 - d);
            return;
        }
        if !matches!(b.act, Act::Rests | Act::Cowers) {
            want += off * smooth(0.55, 0.10, d) * 1.6;
        }
        want.y += 1.5 * smooth(hall.level + 0.45, hall.level + 0.05, b.at.y);
        let want = want.clamp_length_max(1.0) * fast;
        b.way += (want - b.way) * (1.0 - (-5.0 * dt).exp());
        b.at += b.way * dt;
        let (d, off) = hall.near(b.at);
        if d < 0.015 {
            b.at += off * (0.015 - d);
        }
    }

    /// Where those of a hive march to: another's nest here, or its road.
    fn aim(&self, hive: usize) -> Vec3 {
        let foe = (0..self.camps.len()).find(|k| !self.kin(*k, hive));
        let ruler = foe.and_then(|f| {
            (self.bugs.iter())
                .find(|b| b.hive == f && b.kind != Kind::Worker && b.act != Act::Falls)
        });
        match (ruler, foe.map(|f| &self.camps[f])) {
            (Some(b), _) => b.at,
            (_, Some(c)) => c
                .nest
                .map_or(c.road.at[c.road.at.len() / 2], |n| n.at - Vec3::Y * n.half),
            _ => self.camps[hive].road.at[0],
        }
    }

    fn fights(&mut self, dt: f32) {
        // Whoever rules does not fly at anybody, but bites what is at her.
        for n in 0..self.bugs.len() {
            let b = self.bugs[n];
            if b.kind == Kind::Worker || b.act == Act::Falls {
                continue;
            }
            let at_her = (0..self.bugs.len()).find(|k| {
                let o = &self.bugs[*k];
                o.act == Act::Fights && o.whom == Some(n) && o.at.distance(b.at) < 0.30
            });
            if let Some(k) = at_her {
                self.bugs[k].life -= dt * if b.kind == Kind::Queen { 0.45 } else { 0.25 };
                if self.bugs[k].life < 0.0 {
                    self.falls(k);
                }
            }
        }
        for n in 0..self.bugs.len() {
            let b = self.bugs[n];
            let Some(foe) = b.whom.filter(|_| b.act == Act::Fights) else {
                continue;
            };
            if foe >= self.bugs.len() || self.bugs[foe].at.distance(b.at) > 0.30 {
                continue;
            }
            // Under the eyes of their queen they bite harder.
            let hard = 0.10 + 0.22 * b.angry;
            self.bugs[foe].life -= hard * dt * (0.5 + self.roll());
            if self.bugs[foe].life < 0.0 {
                self.falls(foe);
            }
        }
    }

    fn falls(&mut self, n: usize) {
        let b = &mut self.bugs[n];
        if b.act == Act::Falls {
            return;
        }
        let (kind, hive) = (b.kind, b.hive);
        (b.act, b.since, b.left) = (Act::Falls, 0.0, 7.0);
        match kind {
            Kind::Worker => {}
            Kind::Queen => {
                self.tells(News::QueenFell(hive));
                self.camps[hive].hive.rule = Rule::None;
                self.camps[hive].grows = 0.0;
                self.overthrown(hive);
            }
            Kind::Duke => {
                self.camps[hive].hive.rule = Rule::None;
                self.camps[hive].grows = 0.0;
                // Where he falls to those that march on him, his hive does too.
                self.overthrown(hive);
            }
        }
    }

    /// The queen of a hive is dead. If another hive beat her, those that are
    /// left go over to it; if she led them out, they go home.
    fn overthrown(&mut self, hive: usize) {
        if self.camps[hive].marches {
            self.camps[hive].marches = false;
            self.tells(News::Beaten(hive));
            for b in &mut self.bugs {
                if b.hive == hive && b.act != Act::Falls {
                    (b.act, b.since, b.left, b.home) = (Act::Warns, 0.0, 0.7, false);
                }
            }
            return;
        }
        let victor = (0..self.camps.len())
            .find(|k| !self.kin(*k, hive) && self.camps[*k].marches)
            .map(|k| self.camps[k].hive);
        let Some(lord) = victor else {
            return;
        };
        self.camps[hive].hive.under = Some(lord.id);
        self.camps[hive].grows = 0.0;
        self.tells(News::Taken(hive));
        for c in &mut self.camps {
            c.grudge = 0.0;
            c.marches = false;
        }
        for b in &mut self.bugs {
            if b.act != Act::Falls && b.kind == Kind::Worker {
                (b.act, b.since, b.left, b.whom) = (Act::Goes, 0.0, 6.0 + 9.0 * b.own, None);
            }
        }
    }

    /// Who rules: a queen shows herself seldom, and only to lead; in a hive
    /// that was taken one of its own grows into a duke.
    fn reigns(&mut self, hall: &Hall, dt: f32) {
        // A queen with nobody left about her gives it up.
        for k in 0..self.camps.len() {
            let left = |b: &&Bug| b.hive == k && b.kind == Kind::Worker && b.act != Act::Falls;
            if self.camps[k].marches && self.bugs.iter().filter(left).count() < 2 {
                self.camps[k].marches = false;
                self.tells(News::Beaten(k));
                for b in self
                    .bugs
                    .iter_mut()
                    .filter(|b| b.hive == k && b.act != Act::Falls)
                {
                    (b.act, b.since, b.whom, b.home) = (Act::Goes, 0.0, None, false);
                }
            }
        }
        for k in 0..self.camps.len() {
            let c = &self.camps[k];
            if c.nest.is_none() {
                continue;
            }
            if c.hive.under.is_none() {
                // A hunter took her, and nobody the hive: it raises another.
                if c.hive.rule == Rule::None {
                    self.camps[k].grows += dt / 90.0;
                    if self.camps[k].grows >= 1.0 {
                        self.camps[k].grows = 0.0;
                        self.camps[k].hive.rule = Rule::Queen;
                        self.tells(News::Crowned(k));
                    }
                }
                continue;
            }
            let duke = (self.bugs.iter())
                .any(|b| b.hive == k && b.kind == Kind::Duke && b.act != Act::Falls);
            if duke {
                continue;
            }
            self.camps[k].grows += dt / 25.0;
            if self.camps[k].grows < 1.0 {
                continue;
            }
            let heir = (0..self.bugs.len()).find(|n| {
                let b = &self.bugs[*n];
                b.hive == k && matches!(b.act, Act::Goes | Act::Seeks | Act::Rests)
            });
            let heir = heir.unwrap_or_else(|| self.hatch(hall, k, false));
            self.crowns(heir, Kind::Duke);
            self.camps[k].hive.rule = Rule::Duke;
            self.tells(News::Duke(k));
        }
        // The queen of a hive that is attacked comes out to face it.
        for k in 0..self.camps.len() {
            let c = &self.camps[k];
            let Some(nest) = c.nest.filter(|_| c.hive.rule == Rule::Queen) else {
                continue;
            };
            let out = (self.bugs.iter()).any(|b| b.hive == k && b.kind == Kind::Queen);
            let foe = (self.bugs.iter()).any(|b| {
                !self.kin(b.hive, k) && b.act == Act::Marches && b.at.distance(nest.at) < 4.5
            });
            if foe && !out {
                let n = self.hatch(hall, k, false);
                self.crowns(n, Kind::Queen);
                for b in &mut self.bugs {
                    if b.hive == k && b.kind == Kind::Worker && b.act != Act::Falls {
                        (b.act, b.since, b.left) = (Act::Guards, 0.0, 30.0);
                    }
                }
            }
        }
    }

    /// The dead go, and others come after them.
    fn comes(&mut self, hall: &Hall, dt: f32) {
        let mut n = 0;
        while n < self.bugs.len() {
            if self.bugs[n].act == Act::Falls && self.bugs[n].left < 0.0 {
                self.bugs.swap_remove(n);
                let last = self.bugs.len();
                for b in &mut self.bugs {
                    b.whom = match b.whom {
                        Some(k) if k == n => None,
                        Some(k) if k == last => Some(n),
                        other => other,
                    };
                }
            } else {
                n += 1;
            }
        }
        for k in 0..self.camps.len() {
            self.camps[k].next -= dt;
            let many = self.bugs.iter().filter(|b| b.hive == k).count();
            let room = if k == 0 { 26 } else { 10 };
            if self.camps[k].next < 0.0 {
                self.camps[k].next = 5.0;
                if self.camps[k].stock > 0 && many < room && !self.camps[k].marches {
                    self.camps[k].stock -= 1;
                    let n = self.hatch(hall, k, false);
                    self.bugs[n].home = self.camps[k].nest.is_none();
                }
            }
        }
    }
}

/// Whether nothing is between two places.
fn clear(hall: &Hall, a: Vec3, b: Vec3) -> bool {
    (1..8).all(|k| hall.off(a.lerp(b, k as f32 / 8.0)) > 0.0)
}

/// A hive as faces, for whoever draws it: of every corner where it is, its
/// colour, and how much light it gives. Resin that has set round the root of a
/// hanging stone, all of eight-sided cells with small squares between them, as
/// one lays tiles. It is old: no cell is like the next, some are shut with a
/// crust, some broken, some lit from within. Roots of resin hold it to the
/// stone (`rock` tells how far off that is, and which way), and what the
/// builders ate sticks in it.
pub fn comb(
    nest: &Nest,
    ink: Vec3,
    seed: u64,
    rock: impl Fn(Vec3) -> (f32, Vec3),
) -> Vec<[f32; 7]> {
    let mut d = Dice(seed ^ 0x0c70);
    let mut out: Vec<[f32; 7]> = Vec::new();
    let honey = Vec3::new(0.300, 0.112, 0.022);
    let crust = Vec3::new(0.060, 0.034, 0.018);
    let bone = Vec3::new(0.300, 0.250, 0.165);
    let mut put = |t: [Vec3; 3], c: Vec3, l: f32| {
        out.extend(t.map(|p| [p.x, p.y, p.z, c.x, c.y, c.z, l]));
    };
    const ROWS: usize = 5;
    // One lump after another ran down and set: it bulges, and sags.
    let salt = seed % 89;
    let lumps = |p: Vec3| {
        1.0 + 0.36 * (cloud(p + Vec3::splat(7.0), 0.62, 700 + salt) - 0.5)
            + 0.13 * (cloud(p + Vec3::splat(3.0), 0.21, 701 + salt) - 0.5)
    };
    let set = |p: Vec3, r: f32| {
        let long = Vec3::new(1.0, if p.y < 0.0 { 1.30 } else { 0.95 }, 1.0);
        nest.at + p * long * nest.half * r * lumps(p)
    };
    let side = |f: usize, u: f32, v: f32| {
        // As wide in the middle of a side as at its edge.
        let (a, b) = ((u * 0.785).tan(), (v * 0.785).tan());
        let p = match f {
            0 => Vec3::new(1.0, a, b),
            1 => Vec3::new(-1.0, b, a),
            2 => Vec3::new(b, 1.0, a),
            3 => Vec3::new(a, -1.0, b),
            4 => Vec3::new(a, b, 1.0),
            _ => Vec3::new(b, a, -1.0),
        };
        let p = p.normalize();
        // The rows run crooked.
        let bent = |k: u64| cloud(p + Vec3::splat(5.0), 0.45, 710 + k + salt) - 0.5;
        (p + Vec3::new(bent(0), bent(1), bent(2)) * 0.15).normalize()
    };
    let ball = |f: usize, u: f32, v: f32, r: f32| set(side(f, u, v), r);
    let step = 2.0 / ROWS as f32;
    // A cell reaches so far; what is over at the corners is the squares.
    let (wide, cut) = (0.5 * step, 0.5 * step * 0.4142);
    for f in 0..6 {
        for i in 0..ROWS {
            for j in 0..ROWS {
                let (u, v) = (
                    -1.0 + step * (i as f32 + 0.5),
                    -1.0 + step * (j as f32 + 0.5),
                );
                let corner = |n: usize, s: f32| {
                    let at = [
                        [wide, -cut],
                        [wide, cut],
                        [cut, wide],
                        [-cut, wide],
                        [-wide, cut],
                        [-wide, -cut],
                        [-cut, -wide],
                        [cut, -wide],
                    ][n % 8];
                    [u + at[0] * s, v + at[1] * s]
                };
                // The older a cell, the darker; those at the top are oldest.
                let top = smooth(-0.5, 0.9, side(f, u, v).y);
                let old = (0.55 * d.roll() + 0.55 * top).min(1.0);
                let tone = honey.lerp(crust, 0.15 + 0.75 * old);
                let lit = d.roll();
                let shut = lit < 0.30;
                let broken = !shut && lit < 0.44;
                let glow = if lit > 0.86 {
                    0.04 + 0.07 * d.roll()
                } else {
                    0.0
                };
                let lip = 1.03 + 0.09 * d.roll();
                let inner = 0.66 + 0.16 * d.roll();
                let deep = if shut {
                    1.02 + 0.05 * d.roll()
                } else {
                    0.70 + 0.12 * d.roll()
                };
                let mid = ball(f, u, v, if shut { deep + 0.07 } else { deep });
                let gone = (d.roll() * 8.0) as usize;
                let p = |n: usize, s: f32, r: f32| {
                    let [u, v] = corner(n, s);
                    ball(f, u, v, r)
                };
                let ragged: [f32; 8] = std::array::from_fn(|n| {
                    let off = (n + 8 - gone) % 8;
                    // A piece of its rim has come away.
                    if broken && off < 4 {
                        0.84 + 0.05 * (off % 2) as f32
                    } else {
                        lip * (0.985 + 0.03 * d.roll())
                    }
                });
                for n in 0..8 {
                    let m = (n + 1) % 8;
                    // The rim, the wall down into it, and its ground.
                    let (a, b) = (p(n, 1.0, 0.985), p(m, 1.0, 0.985));
                    let (c, e) = (p(n, inner + 0.12, ragged[n]), p(m, inner + 0.12, ragged[m]));
                    let (g, h) = (p(n, inner - 0.06, deep), p(m, inner - 0.06, deep));
                    let worn = tone * (0.72 + 0.5 * d.roll());
                    put([a, b, e], worn, 0.0);
                    put([a, e, c], worn * 0.86, 0.0);
                    let wall = if shut {
                        crust.lerp(honey, 0.25)
                    } else {
                        tone * 0.42
                    };
                    put([c, e, h], wall, glow * 0.25);
                    put([c, h, g], wall * 0.8, glow * 0.25);
                    let floor = if glow > 0.0 {
                        ink.lerp(honey * 2.0, 0.6) * 0.40
                    } else if shut {
                        // A lid of chewed rock and spit.
                        crust.lerp(bone, 0.10 + 0.14 * d.roll()) * (0.8 + 0.5 * (n % 2) as f32)
                    } else {
                        crust * 0.35
                    };
                    put([g, h, mid], floor, glow);
                }
                // The square at one of its corners; at the edges of a side it
                // is only half of one.
                let q = |a: f32, b: f32, r: f32| {
                    ball(f, (u + wide + a).min(1.0), (v + wide + b).min(1.0), r)
                };
                let s = wide - cut;
                let (a, b, c, e) = (
                    q(-s, 0.0, 0.985),
                    q(0.0, -s, 0.985),
                    q(s, 0.0, 0.985),
                    q(0.0, s, 0.985),
                );
                let m = q(0.0, 0.0, 1.04 + 0.10 * d.roll() * d.roll());
                let c_ = tone.lerp(crust, 0.4);
                for (k, t) in [[a, b, m], [b, c, m], [c, e, m], [e, a, m]]
                    .into_iter()
                    .enumerate()
                {
                    put(t, c_ * (0.7 + 0.2 * k as f32), 0.0);
                }
            }
        }
        // Behind it all it is dark, and one does not see through.
        const PARTS: usize = 4;
        let part = 2.0 / PARTS as f32;
        for (i, j) in (0..PARTS).flat_map(|i| (0..PARTS).map(move |j| (i, j))) {
            let at = |a: usize, b: usize| {
                ball(
                    f,
                    -1.0 + part * (i + a) as f32,
                    -1.0 + part * (j + b) as f32,
                    0.74,
                )
            };
            put([at(0, 0), at(1, 0), at(1, 1)], crust * 0.30, 0.0);
            put([at(0, 0), at(1, 1), at(0, 1)], crust * 0.30, 0.0);
        }
    }
    // Roots of resin, up and down along the stone, that grip it.
    for n in 0..13 {
        let a = TAU * (n as f32 + 0.6 * d.roll()) / 13.0;
        let down = if n % 3 == 0 { -1.0 } else { 1.0 };
        let out_ = Vec3::new(a.cos(), 0.0, a.sin());
        let mut p = nest.at + out_ * nest.core + Vec3::Y * down * nest.half * 0.55;
        let long = nest.half * (0.7 + 1.2 * d.roll());
        let thick = 0.022 + 0.034 * d.roll();
        const JOINTS: usize = 7;
        let mut last: Option<[Vec3; 3]> = None;
        let mut turn = 0.0f32;
        for k in 0..=JOINTS {
            let t = k as f32 / JOINTS as f32;
            for _ in 0..3 {
                let (far, off) = rock(p);
                p -= off * (far - 0.004).clamp(-0.2, 0.2);
            }
            let off = rock(p).1;
            let along = (Vec3::Y * down + out_.cross(Vec3::Y) * turn).normalize_or(Vec3::Y);
            let across = along.cross(off).normalize_or(Vec3::X);
            let half = thick * (1.0 - 0.88 * t) * (0.8 + 0.5 * d.roll());
            let row = [p - across * half, p + off * half * 1.1, p + across * half];
            if let Some(o) = last {
                for (x, y) in [(0, 1), (1, 2)] {
                    let c =
                        honey.lerp(crust, 0.35 + 0.35 * d.roll()) * if x == 0 { 1.0 } else { 0.7 };
                    put([o[x], o[y], row[y]], c, 0.0);
                    put([o[x], row[y], row[x]], c, 0.0);
                }
            }
            last = Some(row);
            turn = (turn + 1.3 * (d.roll() - 0.5)).clamp(-0.8, 0.8);
            p += along * long / JOINTS as f32;
        }
    }
    // What ran down before it set, in drops with corners.
    for _ in 0..12 {
        let (a, low) = (TAU * d.roll(), 0.40 + 0.55 * d.roll());
        let flat = (1.0 - low * low).sqrt();
        let foot = set(Vec3::new(a.cos() * flat, -low, a.sin() * flat), 0.99);
        let (wide, long) = (0.012 + 0.020 * d.roll(), 0.05 + 0.24 * d.roll() * d.roll());
        let at = |k: usize, t: f32, r: f32| {
            let (s, c) = (k as f32 / 4.0 * TAU).sin_cos();
            foot + Vec3::new(c * r * wide, -long * t, s * r * wide)
        };
        for k in 0..4 {
            for (t, r, u, q) in [
                (-0.3, 2.2, 0.55, 0.5),
                (0.55, 0.5, 0.86, 0.95),
                (0.86, 0.95, 1.0, 0.05),
            ] {
                let c = honey * (0.75 + 0.35 * (k % 2) as f32);
                put([at(k, t, r), at(k + 1, t, r), at(k + 1, u, q)], c, 0.0);
                put([at(k, t, r), at(k + 1, u, q), at(k, u, q)], c, 0.0);
            }
        }
    }
    // Legs, ribs and splinters of those they ate, half sunk in it.
    for _ in 0..16 {
        let (a, y) = (TAU * d.roll(), 1.7 * d.roll() - 0.95);
        let flat = (1.0 - y * y).max(0.0).sqrt();
        let way = Vec3::new(a.cos() * flat, y, a.sin() * flat);
        let foot = set(way, 0.94);
        let lean = Vec3::new(d.roll() - 0.5, d.roll() - 0.7, d.roll() - 0.5) * 1.5;
        let to = (way + lean).normalize_or(way);
        let long = nest.half * (0.16 + 0.26 * d.roll());
        let x = to.any_orthonormal_vector() * long * 0.09;
        let z = to.cross(x);
        let bend = foot + to * long * 0.6 + lean * long * 0.16;
        let tip = foot + to * long - Vec3::Y * long * 0.25;
        let ring = [x, z, -x, -z].map(|o| (foot + o, bend + o * 0.7));
        for k in 0..4 {
            let ((a, b), (c, e)) = (ring[k], ring[(k + 1) % 4]);
            let ink = bone * (0.55 + 0.30 * (k % 2) as f32);
            put([a, c, e], ink * 0.75, 0.0);
            put([a, e, b], ink * 0.75, 0.0);
            put([b, e, tip], ink, 0.0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::beast::delver::Country;

    fn hall() -> Hall {
        Hall::new(Country::Dripstone, 5)
    }

    #[test]
    fn hives_are_a_kilometre_apart() {
        let (mut all, mut dukes) = (0.0, 0);
        for n in 0..200 {
            let at = DVec3::new(
                f64::from(n) * 731.0,
                f64::from(n * n % 97) * 211.0,
                40.0 * f64::from(n),
            );
            let (own, next, _) = land_of(3, at);
            all += own.at.distance(next.at);
            dukes += usize::from(own.rule == Rule::Duke);
            // A few storeys lower it is the same hive.
            let same = land_of(3, own.at + DVec3::new(30.0, -60.0, 20.0)).0;
            assert_eq!(same.id, own.id);
        }
        let mean = all / 200.0;
        println!("{mean:.0} m from one to the next, {dukes} of 200 have a duke");
        assert!((600.0..1500.0).contains(&mean) && (5..100).contains(&dukes));
    }

    #[test]
    fn an_alarm_runs_and_all_go_dark() {
        let h = hall();
        let mut s = Swarm::of(&h, 3, DVec3::splat(500.0), 30, true);
        for _ in 0..600 {
            s.step(&h, 1.0 / 30.0, &[], &[]);
        }
        let at = s.bugs[4].at;
        s.scares(&h, at, 2.5);
        let first = s.bugs.iter().filter(|b| b.act == Act::Warns).count();
        for _ in 0..45 {
            s.step(&h, 1.0 / 30.0, &[], &[]);
        }
        let fled = |b: &&Bug| matches!(b.act, Act::Warns | Act::Flees | Act::Cowers);
        let all = s.bugs.iter().filter(fled).count();
        println!("{first} saw it, {all} of {} know", s.bugs.len());
        assert!(all > first && first > 0);
        for b in s
            .bugs
            .iter()
            .filter(|b| b.act == Act::Flees && b.since > 0.4)
        {
            assert!(b.light < 0.1, "one that flees shines {}", b.light);
        }
    }

    #[test]
    fn a_hive_that_loses_its_queen_is_taken_and_grows_a_duke() {
        let h = hall();
        let (mut taken, mut held) = (0, 0);
        for n in 0..8 {
            let mut s = Swarm::of(&h, 3, DVec3::splat(500.0), 20, true);
            if n > 5 {
                // One that was taken before, and has a duke.
                let own = &mut s.camps[0];
                (own.hive.rule, own.hive.under, own.grows) = (Rule::Duke, Some(77), 0.99);
            }
            assert!(s.camps[0].nest.is_some(), "no hive in the hall");
            s.dice ^= n * 77;
            let foe = land_of(9, DVec3::splat(500.0)).0;
            s.invade(
                &h,
                Hive {
                    rule: Rule::Queen,
                    under: None,
                    ..foe
                },
                if n % 2 == 0 { 34 } else { 5 },
            );
            for _ in 0..30 * 420 {
                s.step(&h, 1.0 / 30.0, &[], &[]);
            }
            assert!(s.camps.iter().all(|c| !c.marches), "a war without an end");
            let own = &s.camps[0].hive;
            if own.under == Some(foe.id) {
                taken += 1;
                assert_eq!(own.rule, Rule::Duke, "nobody grew into a duke");
                assert!(s.kin(0, 1));
                let duke = s.bugs.iter().find(|b| b.kind == Kind::Duke);
                assert!(duke.is_some_and(|b| b.hive == 0));
            } else {
                held += 1;
            }
            for b in &s.bugs {
                assert!(b.at.is_finite() && h.off(b.at) > -0.3, "{b:?}");
            }
        }
        println!("{taken} taken, {held} held");
        assert!(taken >= 1 && held >= 1);
    }

    #[test]
    fn a_queen_can_be_taken() {
        let h = hall();
        // By a hunter: they grieve, and in the end raise another.
        let mut s = Swarm::of(&h, 3, DVec3::splat(500.0), 20, true);
        (s.camps[0].hive.rule, s.camps[0].hive.under) = (Rule::Queen, None);
        let n = s.hatch(&h, 0, false);
        s.crowns(n, Kind::Queen);
        s.attacked(&h, n);
        assert_eq!(s.camps[0].hive.rule, Rule::None);
        assert!(s.bugs.iter().any(|b| b.act == Act::Warns), "nobody minds");
        for _ in 0..30 * 95 {
            s.step(&h, 1.0 / 30.0, &[], &[]);
        }
        assert_eq!(s.camps[0].hive.rule, Rule::Queen, "it stays without one");
        // By her foes: one that sees her goes for her, and not for a worker
        // that is nearer.
        let mut s = Swarm::of(&h, 3, DVec3::splat(500.0), 12, true);
        let foe = land_of(9, DVec3::splat(500.0)).0;
        s.invade(
            &h,
            Hive {
                rule: Rule::Queen,
                under: None,
                ..foe
            },
            8,
        );
        let (mut at_her, mut bitten) = (0, false);
        for _ in 0..30 * 120 {
            s.step(&h, 1.0 / 30.0, &[], &[]);
            for b in s.bugs.iter().filter(|b| b.act == Act::Fights) {
                let o = b.whom.and_then(|k| s.bugs.get(k));
                at_her += usize::from(o.is_some_and(|o| o.kind == Kind::Queen));
            }
            bitten |= s
                .bugs
                .iter()
                .any(|b| b.kind == Kind::Queen && b.life < 25.5);
        }
        println!("{at_her} moments of fights with a queen");
        assert!(at_her > 0 && bitten);
    }

    #[test]
    fn a_comb_is_not_too_many_faces() {
        let n = Nest {
            at: Vec3::Y * 4.0,
            core: 0.3,
            half: 0.5,
        };
        let faces = comb(&n, Vec3::ONE, 1, |p| {
            (
                p.x.hypot(p.z) - 0.3,
                Vec3::new(p.x, 0.0, p.z).normalize_or(Vec3::X),
            )
        })
        .len()
            / 3;
        println!("{faces} faces");
        assert!((2000..8000).contains(&faces));
    }
}
