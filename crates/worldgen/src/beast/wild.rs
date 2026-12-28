//! The beasts at large. Who is born where follows from the climate and the
//! world's seed; from then on each goes where it likes.
//!
//! Each has a home that it stays about. While it is ill at ease where it is
//! (`range.rs`) its patience runs out, and at ease it comes back twice as
//! fast. When it has had enough, five minutes of it in one go, it looks for
//! the nearest place that is better and moves its home there, step by step.
//! If nowhere it can reach is better it goes anyway, and looks again from
//! there.
//!
//! Only those near the watcher are alive in all they do (`ways.rs`). The
//! others are reckoned in steps of a minute, and only what matters from afar:
//! whether they are at ease, and how far they have come.

use super::acts::Kind;
use super::lot;
use super::range::{Here, Minds, UNEASY};
use super::ways::{Mood, Pen, Stranger};
use super::yard::{Relief, Stone, Stones};
use crate::cube::PatchId;
use crate::gravity::Pull;
use crate::seed::{Subsystem, derive, mix};
use glam::{DVec3, Vec2, Vec3};
use std::collections::HashSet;
use std::sync::Arc;

/// Seconds that it puts up with what it does not like.
pub const PATIENCE: f32 = 300.0;
/// Metres: who is nearer than that is alive, and who is further than the
/// second is so no more.
const WAKES: f32 = 330.0;
const SLEEPS: f32 = 420.0;
/// How wide a square of land is that has a band of its own, or none.
const SQUARE: f64 = 220.0;
/// As many as may be alive at once.
pub const MOST: usize = 48;
/// Metres a second at which one gets on that is going somewhere, with all
/// its stops.
const PACE: f32 = 0.55;
/// Seconds of one step of those far off.
const STEP: f64 = 60.0;

/// One of them, for as long as the world is visited.
#[derive(Clone, Debug)]
pub struct Being {
    pub kind: Kind,
    seed: u64,
    /// Where it is, as a direction from the middle of the world.
    pub up: DVec3,
    /// How long it has been ill at ease, in seconds, and how much it is now
    /// and why.
    pub uneasy: f32,
    pub lacks: f32,
    pub minds: Minds,
    /// Where it is moving to.
    pub goal: Option<DVec3>,
    /// How often it has moved on.
    pub moves: u32,
    /// Up to when it has been reckoned.
    seen: f64,
    /// Which one of the living it is.
    alive: Option<usize>,
}

/// What a place is like, asked by its direction.
pub type Land<'a> = &'a dyn Fn(DVec3) -> Here;

/// The rock that stands within so many metres of a place: the foot of each
/// piece as a direction, how far it reaches aside, and how high.
pub type Rocks<'a> = &'a dyn Fn(DVec3, f64) -> Vec<(DVec3, f32, f32)>;

/// The moment, and who watches.
pub struct Now {
    /// Seconds.
    pub at: f64,
    /// Of the day there, from 0 to 24.
    pub hour: f32,
    /// Where the watcher is, as a direction; and if it is somebody on foot,
    /// how fast they go, to the east and to the north, and look.
    pub eye: DVec3,
    pub walks: Option<(Vec2, Vec2)>,
    /// The wind, to the east and to the north.
    pub wind: Vec2,
}

pub struct Wild {
    radius: f64,
    seed: u64,
    level: u8,
    /// The middle of the piece of land that the living go about on, taken
    /// for flat, and its ways: east, up, south.
    ways: Option<[DVec3; 3]>,
    pub pen: Pen,
    pub beings: Vec<Being>,
    /// The squares whose bands have been born.
    peopled: HashSet<PatchId>,
    /// Which being each of the living is.
    who: Vec<usize>,
    /// About where the rock in the way was last asked for.
    rocks_at: Option<DVec3>,
    /// Land asked for the next relief, and from where on.
    asked: Option<Relief>,
    lived: f64,
    turn: usize,
}

impl Wild {
    pub fn new(radius: f64, seed: u64, pull: Pull) -> Self {
        let side = std::f64::consts::FRAC_PI_2 * radius;
        let level = (side / SQUARE).log2().round().clamp(1.0, 22.0) as u8;
        Self {
            radius,
            seed: derive(seed, Subsystem::Beasts, 0),
            level,
            ways: None,
            pen: Pen::open(pull, 1.0e6),
            beings: Vec::new(),
            peopled: HashSet::new(),
            who: Vec::new(),
            rocks_at: None,
            asked: None,
            lived: f64::MIN,
            turn: 0,
        }
    }

    /// The seconds that the living count from: whole numbers of the small
    /// kind stay exact for hours only.
    fn told(at: f64) -> f32 {
        at as f32
    }

    pub fn alive(&self) -> usize {
        self.who.len()
    }

    /// From a place on the flat piece to a direction, and back.
    pub fn direction(&self, p: Vec2) -> DVec3 {
        let [east, up, south] = self.ways.expect("somebody is alive");
        (up * self.radius + east * f64::from(p.x) + south * f64::from(p.y)).normalize()
    }

    fn flat(&self, way: DVec3) -> Vec2 {
        let [east, up, south] = self.ways.expect("a middle");
        let d = way * (self.radius / way.dot(up).max(1.0e-3));
        Vec2::new(d.dot(east) as f32, d.dot(south) as f32)
    }

    /// The ways of that piece: east, up, south.
    pub fn ways(&self) -> Option<[DVec3; 3]> {
        self.ways
    }

    /// Metres between two directions.
    fn apart(&self, a: DVec3, b: DVec3) -> f64 {
        a.distance(b) * self.radius
    }

    /// Everything, up to a moment. `land` is asked some hundreds of times at
    /// most.
    pub fn live(&mut self, now: &Now, land: Land) {
        if self.lived == f64::MIN {
            self.lived = now.at;
        }
        let passed = (now.at - self.lived).max(0.0);
        self.lived = now.at;
        // A new middle, if the watcher has gone far.
        let far = self.ways.map(|w| self.apart(w[1], now.eye));
        if far.is_none_or(|f| f > 4000.0) {
            for k in (0..self.who.len()).rev() {
                self.sleeps(k, now.at);
            }
            let east = DVec3::Y.cross(now.eye).normalize_or(DVec3::X);
            self.ways = Some([east, now.eye, east.cross(now.eye)]);
            self.asked = None;
            self.pen.yard.land = Some(Arc::new(Relief::default()));
            self.rocks_at = None;
        }
        self.reads(now, land);
        self.births(now, land);
        self.wakes(now, land);

        // One wind for the pen.
        let south = |v: Vec2| Vec2::new(v.x, -v.y);
        self.pen.yard.wind = south(now.wind);
        let stranger = now.walks.map(|(going, looks)| Stranger {
            at: self.flat(now.eye),
            going: south(going),
            looks: south(looks).to_angle(),
        });
        self.pen.live(Self::told(now.at), now.hour, stranger);
        for k in 0..self.who.len() {
            let at = self.pen.minds[k].place(Self::told(now.at)).ground();
            let up = self.direction(at);
            let b = &mut self.beings[self.who[k]];
            b.up = up;
            b.seen = now.at;
        }
        self.feels(passed as f32, land);
        self.far_off(now, land);
    }

    /// Learns what rock stands around, whenever the watcher has gone some way
    /// on. Before anybody is alive there is nothing to learn it for.
    pub fn learns(&mut self, eye: DVec3, rocks: Rocks) {
        let far = self.rocks_at.map(|at| self.apart(at, eye));
        let Some(known) = self.pen.yard.land.as_deref() else {
            return;
        };
        if self.ways.is_none() || far.is_some_and(|f| f < 60.0) {
            return;
        }
        self.rocks_at = Some(eye);
        let all = rocks(eye, f64::from(WAKES));
        let all = all.into_iter().map(|(foot, half, high)| Stone {
            at: self.flat(foot),
            half,
            high,
        });
        let known = Relief {
            stones: Stones::of(all),
            ..known.clone()
        };
        self.pen.yard.land = Some(Arc::new(known));
        // Whoever was born in rock while it was not known wakes anew, beside
        // it (`wakes`).
        for k in (0..self.who.len()).rev() {
            let place = self.pen.minds[k].place(Self::told(self.lived));
            if place.at.y < 0.1
                && self
                    .beside(place.ground())
                    .is_some_and(|to| to.distance(place.ground()) > 1.4)
            {
                self.sleeps(k, self.lived);
            }
        }
    }

    /// The nearest place clear of rock, if this one is not.
    fn beside(&self, at: Vec2) -> Option<Vec2> {
        const ROOM: f32 = 1.3;
        let stones = &self.pen.yard.land.as_ref()?.stones;
        let free = |p: Vec2| stones.near(p, ROOM).next().is_none();
        if free(at) {
            return None;
        }
        (1..400)
            .map(|k| at + Vec2::from_angle(2.4 * k as f32) * 0.9 * (k as f32).sqrt())
            .find(|p| free(*p))
    }

    /// Learns the land around, a part of it each time.
    fn reads(&mut self, now: &Now, land: Land) {
        const ACROSS: usize = 64;
        const CELL: f32 = 14.0;
        let eye = self.flat(now.eye);
        let known = self.pen.yard.land.as_deref();
        let old = known.is_none_or(|l| l.bad.is_empty() || l.mid.distance(eye) > 160.0);
        if self.asked.is_none() && !old {
            return;
        }
        let mut asked = self.asked.take().unwrap_or(Relief {
            mid: eye,
            cell: CELL,
            across: ACROSS,
            bad: Vec::with_capacity(ACROSS * ACROSS),
            ..Default::default()
        });
        for _ in 0..128 {
            let n = asked.bad.len();
            let q = Vec2::new((n % ACROSS) as f32, (n / ACROSS) as f32);
            let p = asked.mid + (q - 0.5 * (ACROSS - 1) as f32) * CELL;
            let here = land(self.direction(p));
            let steep = super::smooth(26.0, 42.0, here.steep);
            asked.bad.push(if here.high < 0.15 { 1.0 } else { steep });
            if asked.bad.len() == ACROSS * ACROSS {
                if let Some(known) = self.pen.yard.land.as_deref() {
                    asked.stones = known.stones.clone();
                }
                self.pen.yard.land = Some(Arc::new(asked));
                return;
            }
        }
        self.asked = Some(asked);
    }

    /// The bands of the squares that come within reach.
    fn births(&mut self, now: &Now, land: Land) {
        let [east, up, south] = self.ways.expect("a middle");
        let _ = up;
        let mut new = 0;
        let steps = (f64::from(WAKES) / SQUARE * 1.6).ceil() as i32;
        for i in -steps..=steps {
            for j in -steps..=steps {
                let off = (east * f64::from(i) + south * f64::from(j)) * (SQUARE * 0.6);
                if off.length() > f64::from(SLEEPS) {
                    continue;
                }
                let way = (now.eye + off / self.radius).normalize();
                let id = PatchId::containing(way, self.level);
                if self.peopled.contains(&id) {
                    continue;
                }
                self.peopled.insert(id);
                self.born(id, now.at, land);
                new += 1;
                if new == 4 {
                    return;
                }
            }
        }
    }

    /// Who is born in a square of land: always the same.
    fn born(&mut self, id: PatchId, at: f64, land: Land) {
        let own = u64::from(id.x) | u64::from(id.y) << 24 | (id.face as u64) << 48;
        let seed = mix(self.seed ^ mix(own));
        let part = |n: usize| (lot(n, seed) * 64.0) as u32;
        let mid = id.direction(part(0).min(63), part(1).min(63), 64);
        if lot(2, seed) > 0.62 {
            return;
        }
        let here = land(mid);
        if here.high < 0.5 {
            return;
        }
        let share = |k: &Kind| {
            let well = k.thrives(&here);
            well * well * k.range().common
        };
        let all: f32 = Kind::WILD.iter().map(share).sum();
        // Poor land feeds few.
        if lot(3, seed) * 0.8 > all {
            return;
        }
        let mut pick = lot(4, seed) * all;
        let kind = Kind::WILD.into_iter().find(|k| {
            pick -= share(k);
            pick <= 0.0
        });
        let Some(kind) = kind else { return };
        let (least, most) = kind.range().band;
        let many = least + (lot(5, seed) * (most - least + 1) as f32) as u32;
        for n in 0..many.min(most) as usize {
            let turn = lot(10 + n, seed) * std::f32::consts::TAU;
            let far = if n == 0 { 0.0 } else { 3.5 + 2.2 * n as f32 };
            let e = DVec3::Y.cross(mid).normalize_or(DVec3::X);
            let off = e * f64::from(turn.cos() * far) + mid.cross(e) * f64::from(turn.sin() * far);
            let up = (mid + off / self.radius).normalize();
            if n > 0 && land(up).high < 0.3 {
                continue;
            }
            self.beings.push(Being {
                kind,
                seed: mix(seed ^ (n as u64 + 77)),
                up,
                uneasy: 0.0,
                lacks: 0.0,
                minds: Minds::Cold,
                goal: None,
                moves: 0,
                seen: at,
                alive: None,
            });
        }
    }

    /// Who comes near is alive, and who is far off no longer.
    fn wakes(&mut self, now: &Now, land: Land) {
        for k in (0..self.who.len()).rev() {
            let up = self.beings[self.who[k]].up;
            if self.apart(up, now.eye) > f64::from(SLEEPS) {
                self.sleeps(k, now.at);
            }
        }
        if self.who.len() >= MOST {
            return;
        }
        let mut near: Vec<(f64, usize)> = (self.beings.iter().enumerate())
            .filter(|(_, b)| b.alive.is_none())
            .map(|(n, b)| (self.apart(b.up, now.eye), n))
            .filter(|(far, _)| *far < f64::from(WAKES))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, n) in near.into_iter().take((MOST - self.who.len()).min(4)) {
            self.catches_up(n, now.at, land);
            let b = &self.beings[n];
            let (kind, seed) = (b.kind, b.seed ^ u64::from(b.moves));
            let looks = lot(6, seed) * std::f32::consts::TAU;
            let at = self.flat(b.up);
            let at = self.beside(at).unwrap_or(at);
            self.pen.comes(kind, seed, at, looks, Self::told(now.at));
            self.beings[n].alive = Some(self.who.len());
            self.who.push(n);
        }
    }

    fn sleeps(&mut self, k: usize, at: f64) {
        self.pen.goes(k);
        let n = self.who.swap_remove(k);
        self.beings[n].alive = None;
        self.beings[n].seen = at;
        if let Some(moved) = self.who.get(k) {
            self.beings[*moved].alive = Some(k);
        }
    }

    /// How each of the living finds it where it is; a few are asked each
    /// time, and all within a second or two.
    fn feels(&mut self, passed: f32, land: Land) {
        for k in 0..self.who.len() {
            let n = self.who[k];
            if (k + self.turn).is_multiple_of(16) {
                let b = &mut self.beings[n];
                (b.lacks, b.minds) = b.kind.minds(&land(b.up));
            }
            let b = &mut self.beings[n];
            b.waits(passed);
            if b.uneasy >= PATIENCE && b.goal.is_none() {
                self.sets_out(n, land);
            }
            let Some(goal) = self.beings[n].goal else {
                continue;
            };
            let to = self.flat(goal);
            let mind = &mut self.pen.minds[k];
            // Its home goes ahead of it, never further than it can see to.
            let at = mind.place(Self::told(self.lived)).ground();
            let off = to - at;
            mind.home = if off.length() < 14.0 {
                self.beings[n].arrives();
                to
            } else if mind.mood == Mood::Calm {
                at + off.normalize() * 14.0
            } else {
                mind.home
            };
        }
        self.turn += 1;
    }

    /// Those that are not near: a few are reckoned each time.
    fn far_off(&mut self, now: &Now, land: Land) {
        let many = self.beings.len();
        for k in 0..many.min(2) {
            let n = (2 * self.turn + k) % many;
            if self.beings[n].alive.is_none() && now.at - self.beings[n].seen > STEP {
                self.catches_up(n, now.at, land);
            }
        }
    }

    /// One that nobody has seen for a while, in steps of a minute: at most
    /// as many as an hour has, the last of them.
    fn catches_up(&mut self, n: usize, at: f64, land: Land) {
        let steps = ((at - self.beings[n].seen) / STEP) as usize;
        for _ in 0..steps.min(60) {
            let b = &mut self.beings[n];
            (b.lacks, b.minds) = b.kind.minds(&land(b.up));
            b.waits(STEP as f32);
            if let Some(goal) = b.goal {
                let far = goal.distance(b.up) * self.radius;
                let step = f64::from(PACE) * STEP;
                if far <= step {
                    b.up = goal;
                    b.arrives();
                } else {
                    let next = (b.up + (goal - b.up) * (step / far)).normalize();
                    // It goes round what it cannot cross, or looks again.
                    if land(next).high < 0.3 {
                        b.arrives();
                    } else {
                        b.up = next;
                    }
                }
            } else if b.uneasy >= PATIENCE {
                self.sets_out(n, land);
            }
        }
        if steps > 0 {
            self.beings[n].seen = at;
        }
    }

    /// It has had enough, and looks about for the nearest place that is
    /// better.
    fn sets_out(&mut self, n: usize, land: Land) {
        let b = &self.beings[n];
        let (from, kind) = (b.up, b.kind);
        let now = kind.minds(&land(from)).0;
        let east = DVec3::Y.cross(from).normalize_or(DVec3::X);
        let north = from.cross(east);
        let own = b.seed ^ u64::from(b.moves) << 32;
        let at = |far: f64, turn: f64| {
            let off = east * (turn.cos() * far) + north * (turn.sin() * far);
            (from + off / self.radius).normalize()
        };
        let shift = f64::from(lot(8, own));
        let mut best: Option<(f32, DVec3)> = None;
        for far in [150.0, 400.0, 1000.0, 2500.0, 6000.0] {
            for k in 0..10 {
                let turn = (f64::from(k) + shift) / 10.0 * std::f64::consts::TAU;
                let to = at(far, turn);
                // Not through the sea to get there.
                let half = at(0.5 * far, turn);
                if land(to).high < 0.5 || land(half).high < 0.5 {
                    continue;
                }
                let lacks = kind.minds(&land(to)).0;
                if best.is_none_or(|b| lacks < b.0) {
                    best = Some((lacks, to));
                }
            }
            if best.is_some_and(|b| b.0 < 0.8 * UNEASY) {
                break;
            }
        }
        let anywhere = at(600.0, f64::from(lot(9, own)) * std::f64::consts::TAU);
        let to = match best {
            Some((lacks, to)) if lacks < now - 0.03 => to,
            _ if land(anywhere).high > 0.5 => anywhere,
            _ => from,
        };
        let b = &mut self.beings[n];
        b.goal = Some(to);
        b.moves += 1;
    }

    /// So many of all kinds in one place, for measuring: they are born there
    /// whatever the climate.
    pub fn gathers(&mut self, way: DVec3, many: usize, at: f64) {
        let east = DVec3::Y.cross(way).normalize_or(DVec3::X);
        let north = way.cross(east);
        for n in 0..many {
            let turn = n as f64 * 2.399_963;
            let far = 5.0 + 3.4 * (n as f64).sqrt();
            let off = east * (turn.cos() * far) + north * (turn.sin() * far);
            self.beings.push(Being {
                kind: Kind::WILD[n % Kind::WILD.len()],
                seed: mix(self.seed ^ (n as u64 + 9001)),
                up: (way + off / self.radius).normalize(),
                uneasy: 0.0,
                lacks: 0.0,
                minds: Minds::Cold,
                goal: None,
                moves: 0,
                seen: at,
                alive: None,
            });
        }
    }

    /// How the living are to be drawn: who, where its foot is, how high over
    /// the ground, and its corners about that, east, up and south.
    pub fn stands(&mut self, k: usize, at: f64, corners: &[super::Corner]) -> Stood {
        let now = Self::told(at);
        let place = self.pen.minds[k].place(now);
        let kind = self.pen.minds[k].kind;
        let (bones, shut) = self.pen.stand(k, now);
        let foot = Vec3::new(place.at.x, 0.0, place.at.z);
        let bent = self.pen.frame(kind).bent(corners, &bones, shut);
        Stood {
            kind,
            up: self.direction(place.ground()),
            lift: place.at.y,
            corners: bent.into_iter().map(|p| (p - foot).to_array()).collect(),
        }
    }

    /// What there is to say of whoever is nearest: what it is, how it finds
    /// it here, and what it is about.
    pub fn told_of(&self, eye: DVec3) -> Option<(f64, &Being)> {
        (self.who.iter())
            .map(|n| &self.beings[*n])
            .map(|b| (self.apart(b.up, eye), b))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

/// One of them as it stands at a moment.
pub struct Stood {
    pub kind: Kind,
    pub up: DVec3,
    pub lift: f32,
    pub corners: Vec<[f32; 3]>,
}

impl Being {
    /// Its patience, after so many seconds of how it is.
    fn waits(&mut self, passed: f32) {
        if self.lacks > UNEASY {
            self.uneasy = (self.uneasy + passed).min(PATIENCE);
        } else {
            self.uneasy = (self.uneasy - 2.0 * passed).max(0.0);
            // Good enough: it need not go on.
            if self.lacks < 0.5 * UNEASY {
                self.goal = None;
            }
        }
    }

    fn arrives(&mut self) {
        self.goal = None;
        self.uneasy = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RADIUS: f64 = 6.0e6;

    /// Warm in the west and colder to the east, by a degree every 100 m; dry
    /// land all over.
    fn slope(way: DVec3) -> Here {
        let warmth = 14.0 - (way.dot(DVec3::X) * RADIUS / 100.0) as f32;
        Here {
            mean: warmth,
            warmth,
            rain: 0.6,
            steep: 3.0,
            high: 40.0,
        }
    }

    fn even(warmth: f32) -> impl Fn(DVec3) -> Here {
        move |_| Here {
            mean: 15.0,
            warmth,
            rain: 0.6,
            steep: 3.0,
            high: 40.0,
        }
    }

    fn now(at: f64) -> Now {
        Now {
            at,
            hour: 12.0,
            eye: DVec3::Z,
            walks: None,
            wind: Vec2::new(2.0, 1.0),
        }
    }

    fn lived(land: Land, seconds: f64) -> Wild {
        let mut wild = Wild::new(RADIUS, 5, Pull::EARTH);
        let mut at = 0.0;
        while at < seconds {
            wild.live(&now(at), land);
            at += 0.1;
        }
        wild
    }

    /// Nobody is in rock that stands about, nor walks into it; and it hides
    /// what is behind it.
    #[test]
    fn they_go_round_rock() {
        let land = even(15.0);
        let mut wild = Wild::new(RADIUS, 5, Pull::EARTH);
        // A stone at every eleven metres.
        let rocks = |eye: DVec3, reach: f64| {
            let east = DVec3::Y.cross(eye).normalize();
            let north = eye.cross(east);
            let n = (reach / 11.0) as i32;
            (-n..=n)
                .flat_map(|i| (-n..=n).map(move |j| (i, j)))
                .map(|(i, j)| {
                    let off = east * f64::from(i) * 11.0 + north * f64::from(j) * 11.0;
                    ((eye + off / RADIUS).normalize(), 1.9f32, 3.0f32)
                })
                .collect()
        };
        let (mut within, mut asked, mut went) = (0, 0, 0.0);
        let mut was: std::collections::HashMap<u64, Vec2> = Default::default();
        for step in 0..900 {
            let at = f64::from(step) * 0.1;
            wild.live(&now(at), &land);
            wild.learns(DVec3::Z, &rocks);
            let stones = &wild.pen.yard.land.as_ref().expect("land").stones;
            for (k, mind) in wild.pen.minds.iter().enumerate() {
                let p = mind.place(at as f32).ground();
                asked += 1;
                within += usize::from(stones.near(p, 0.0).next().is_some());
                let seed = wild.beings[wild.who[k]].seed;
                if let Some(old) = was.insert(seed, p) {
                    went += old.distance(p);
                }
            }
        }
        println!("{within} of {asked} times in rock; {went:.0} m gone");
        assert!(within * 200 < asked && went > 60.0);
        let yard = &wild.pen.yard;
        let (a, b) = (Vec3::new(-4.0, 1.0, 0.0), Vec3::new(4.0, 1.0, 0.0));
        assert!(yard.between(a, b), "it hides what is behind it");
        assert!(!yard.between(a + Vec3::Y * 5.0, b + Vec3::Y * 5.0));
    }

    #[test]
    fn the_same_world_has_the_same_beasts() {
        let land = even(15.0);
        let (a, b) = (lived(&land, 5.0), lived(&land, 5.0));
        assert!(a.alive() > 5, "{} alive", a.alive());
        assert!(a.alive() <= MOST);
        let all = |w: &Wild| {
            let own = |b: &Being| (b.kind, b.seed, b.up);
            w.beings.iter().map(own).collect::<Vec<_>>()
        };
        assert_eq!(all(&a), all(&b));
    }

    /// At ease they stay; ill at ease they stay for five minutes, and then
    /// they do not.
    #[test]
    fn it_moves_on_after_five_minutes_and_not_before() {
        let good = lived(&even(15.0), 400.0);
        assert!(good.beings.iter().all(|b| b.moves == 0));
        let bad = even(50.0);
        let before = lived(&bad, 280.0);
        assert!(before.beings.iter().all(|b| b.moves == 0));
        assert!(before.who.iter().all(|n| before.beings[*n].uneasy > 200.0));
        let after = lived(&bad, 330.0);
        let moved = after.who.iter().filter(|n| after.beings[**n].moves > 0);
        assert!(moved.count() * 10 >= after.alive() * 9);
    }

    /// And it goes to where it is better, whether anybody watches or not.
    #[test]
    fn it_goes_where_it_is_better() {
        let mut wild = Wild::new(RADIUS, 5, Pull::EARTH);
        let being = |x: f64| Being {
            kind: Kind::BogHorse,
            seed: 9,
            up: DVec3::new(x / RADIUS, 0.0, 1.0).normalize(),
            uneasy: 0.0,
            lacks: 0.0,
            minds: Minds::Cold,
            goal: None,
            moves: 0,
            seen: 0.0,
            alive: None,
        };
        // Far too warm for it: 34 degrees.
        wild.beings.push(being(-2000.0));
        for k in 1..=120 {
            wild.catches_up(0, f64::from(k) * 60.0, &slope);
        }
        let b = &wild.beings[0];
        assert!(b.moves >= 1);
        assert!(b.kind.minds(&slope(b.up)).0 < UNEASY, "{b:?}");

        // The same alive, under the eyes of somebody who goes along.
        let mut wild = Wild::new(RADIUS, 5, Pull::EARTH);
        wild.beings.push(being(-1300.0));
        let mut at = 0.0;
        while at < 2400.0 {
            let eye = wild.beings[0].up;
            wild.live(&Now { eye, ..now(at) }, &slope);
            at += 0.2;
        }
        let b = &wild.beings[0];
        let (was, is) = (slope(being(-1300.0).up).warmth, slope(b.up).warmth);
        assert!(is < was - 2.0, "{was} to {is}: {b:?}");
    }

    /// None of them walks into the sea.
    #[test]
    fn they_stay_out_of_the_water() {
        let shore = |way: DVec3| Here {
            high: (60.0 - way.dot(DVec3::X) * RADIUS) as f32 * 0.1,
            ..even(15.0)(way)
        };
        let mut wild = Wild::new(RADIUS, 11, Pull::EARTH);
        let (mut at, mut wet, mut all) = (0.0, 0, 0);
        while at < 240.0 {
            wild.live(&now(at), &shore);
            for n in &wild.who {
                all += 1;
                wet += usize::from(shore(wild.beings[*n].up).high < -1.0);
            }
            at += 0.2;
        }
        assert!(all > 1000 && wet * 100 < all, "{wet} of {all}");
    }
}
