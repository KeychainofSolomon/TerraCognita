//! Birds at their nests, and the great bird in its lair.
//!
//! **Who builds where** is said in `nesters.rs`. A pair to each nest, but for some
//! of the gulls, whose mate is out at sea, and for the roc: grown ones share no
//! lair. She lives in it alone. Once a year she lays one egg, at a time of her own
//! about the start of spring, and then stays on it. From a month before that, and as
//! long as it lies there, her own male is suffered over the land about, but never in
//! the lair (`patrol.rs`); at other times she drives him off, and always any other
//! (`rivals.rs`).
//!
//! **What they do.** One of the two sits. The other stands by, and by day goes
//! out: it throws itself off, rounds some circles, comes home and stands again.
//! Of those on a pond it swims about. By night, in a gale and in winter all stay
//! at home (or, on water that freezes, are gone). When somebody on foot comes too
//! close they leave the nest, circle, and come back when it is safe; the roc
//! does not leave, but stands up.
//!
//! **How they fly.** The way is laid out before the bird leaves: from the ledge
//! out into the open, round its circles, and back, lifted wherever the ground
//! would come too near. How fast it goes, how it leans and when it beats its wings
//! follow from that way by the rules of all fliers (`beast/flight.rs`), and the
//! body is held by `beast/wings.rs`. Air that rises along the cliff carries it in
//! its circles, as it carries every soarer there; that air is taken for granted
//! and is not asked of the weather.

use super::patrol::{Aim, GROUND, Patrol, Track};
use super::rivals::{self, Chase, Foe};
use super::{Now, foot, lot, mean, smooth, turned, ways};
use crate::beast::{Beast, Flier, Flight, Moment, Perch, Shape, TAKES, Wings, built_for};
use crate::flora::Home;
use crate::gravity::Pull;
use crate::homes::Piece;
use crate::lives::needs::Needs;
use crate::lives::table::Bird;
use crate::nesters::number;
use crate::terrain::Planet;
use glam::{DVec3, Quat, Vec3};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

pub use crate::nesters::Nester as Fowl;

/// Kilograms of a cubic metre of air at the sea.
const AIR: f64 = 1.2;

impl Fowl {
    /// Metres from tip to tip, about; and how far it goes from its nest.
    pub fn span(self) -> f64 {
        match self {
            Self::Bird(b) => b.measured()[1],
            Self::Roc => 11.8,
        }
    }

    pub fn ranges(self) -> f64 {
        if self == Self::Roc {
            return GROUND;
        }
        let ([_, far], half, ..) = self.rounds();
        if self.swims() { 14.0 } else { 1.3 * far + half }
    }

    /// Of the seconds that its mate has, how long it stands by the nest at a time.
    fn rests(self) -> (f64, f64) {
        match self {
            Self::Bird(Bird::Gull) => (15.0, 70.0),
            Self::Bird(Bird::Kestrel) => (20.0, 80.0),
            Self::Roc => (35.0, 110.0),
            _ => (30.0, 120.0),
        }
    }

    /// Its circles: metres to their middle, from the nearest to the furthest;
    /// how wide, how much higher than the nest, and how many.
    fn rounds(self) -> ([f64; 2], f64, [f64; 2], [f64; 2]) {
        match self {
            Self::Roc => ([260.0, 620.0], 105.0, [40.0, 190.0], [3.0, 6.0]),
            Self::Bird(Bird::Eagle) => ([120.0, 330.0], 42.0, [20.0, 110.0], [3.0, 7.0]),
            Self::Bird(Bird::Kestrel) => ([35.0, 110.0], 15.0, [2.0, 25.0], [1.0, 4.0]),
            _ => ([28.0, 95.0], 19.0, [-6.0, 22.0], [1.0, 5.0]),
        }
    }
}

/// How each of them looks at rest, worked out once: the corners of its faces.
pub struct Wardrobe {
    pull: Pull,
    kept: HashMap<Fowl, Arc<Rests>>,
}

struct Rests {
    /// About the middle of its weight; and how high that is over its feet, or
    /// over what it lies on.
    stands: Vec<Vec3>,
    stood: f32,
    sits: Vec<Vec3>,
    sat: f32,
    /// Half as wide as it sits.
    half: f32,
    /// Where its neck begins, standing and sitting: how far on, and how high.
    necks: [(f32, f32); 2],
    flight: Flight,
    size: f32,
}

/// The faces of a body about the middle of its weight; and that middle.
fn laid(beast: &Beast) -> (Vec<Vec3>, Vec3) {
    let middle = beast.middle();
    let faces = (beast.triangles.iter())
        .map(|c| beast.corners[*c as usize].at - middle)
        .collect();
    (faces, middle)
}

impl Wardrobe {
    pub fn new(pull: Pull) -> Self {
        Self {
            pull,
            kept: HashMap::new(),
        }
    }

    fn body(&self, of: Fowl, perch: Perch) -> Beast {
        match (of, perch) {
            (Fowl::Bird(b), p) => Beast::fowl(b, true, self.pull, p),
            (Fowl::Roc, Perch::Flies(w)) => Shape::roc_at(true, self.pull, Moment::Flies(w)),
            // On its eggs it crouches, as it does before a leap.
            (Fowl::Roc, Perch::Sits) => Shape::roc_at(true, self.pull, Moment::Launches(0.40)),
            (Fowl::Roc, Perch::Stands) => Shape::roc_at(true, self.pull, Moment::Stands),
        }
    }

    /// Metres a second at which one of them likes to fly.
    pub fn cruises(&mut self, of: Fowl) -> f64 {
        self.rests(of).flight.cruises
    }

    /// Kilograms that one of them weighs.
    pub fn weighs(&mut self, of: Fowl) -> f64 {
        self.rests(of).flight.mass
    }

    fn rests(&mut self, of: Fowl) -> Arc<Rests> {
        if let Some(r) = self.kept.get(&of) {
            return r.clone();
        }
        let (stands, up) = laid(&self.body(of, Perch::Stands));
        let (sits, low) = laid(&self.body(of, Perch::Sits));
        let flight = match of {
            Fowl::Bird(b) => b.flight(self.pull, AIR),
            Fowl::Roc => self
                .body(of, Perch::Flies(Wings::STILL))
                .flight(self.pull, AIR),
        };
        let neck = |all: &[Vec3]| {
            let high = all.iter().map(|p| p.y).fold(f32::MIN, f32::max);
            let front = (all.iter().filter(|p| p.y > 0.8 * high)).map(|p| p.x);
            (0.35 * front.fold(f32::MIN, f32::max), 0.45 * high)
        };
        let made = Arc::new(Rests {
            necks: [neck(&stands), neck(&sits)],
            half: sits.iter().map(|p| p.z).fold(0.0, f32::max),
            stands,
            stood: up.y,
            sits,
            sat: low.y,
            flight,
            size: built_for(self.pull).0,
        });
        self.kept.insert(of, made.clone());
        made
    }
}

/// One of them as it is to be drawn: the corners of its faces about a place.
pub struct Shown {
    pub of: Fowl,
    pub faces: Vec<[f32; 3]>,
    pub at: DVec3,
    pub turn: Quat,
}

/// A way through the air, laid out at even distances.
#[derive(Clone, Debug)]
struct Trip {
    began: f64,
    /// From the nest's foot.
    line: Vec<Vec3>,
    gap: f64,
    /// Metres a second at both ends, and between them; how fast it gathers it.
    slow: f64,
    fast: f64,
    gains: f64,
    /// Which part of it is circles, in metres from the start.
    soars: (f64, f64),
}

impl Trip {
    fn long(&self) -> f64 {
        self.gap * (self.line.len() - 1) as f64
    }

    /// Metres that it takes to come to its speed.
    fn runs(&self) -> f64 {
        ((self.fast.powi(2) - self.slow.powi(2)) / (2.0 * self.gains)).min(0.45 * self.long())
    }

    fn top(&self) -> f64 {
        (self.slow.powi(2) + 2.0 * self.gains * self.runs()).sqrt()
    }

    fn lasts(&self) -> f64 {
        let (runs, top) = (self.runs(), self.top());
        2.0 * (top - self.slow) / self.gains + (self.long() - 2.0 * runs) / top
    }

    /// Metres gone, and metres a second, after so many seconds.
    fn gone(&self, t: f64) -> (f64, f64) {
        let (whole, long) = (self.lasts(), self.long());
        let t = t.clamp(0.0, whole);
        let (runs, top) = (self.runs(), self.top());
        let first = (top - self.slow) / self.gains;
        let from_rest = |t: f64| {
            (
                self.slow * t + 0.5 * self.gains * t * t,
                self.slow + self.gains * t,
            )
        };
        if t < first {
            from_rest(t)
        } else if t > whole - first {
            let (d, v) = from_rest(whole - t);
            (long - d, v)
        } else {
            (runs + (t - first) * top, top)
        }
    }

    fn at(&self, gone: f64) -> Vec3 {
        let last = self.line.len() - 1;
        let f = (gone / self.gap).clamp(0.0, last as f64);
        let k = (f as usize).min(last - 1);
        let t = (f - k as f64) as f32;
        let of = |n: i64| {
            // (Straight on beyond both ends.)
            if n < 0 {
                self.line[0] * 2.0 - self.line[1]
            } else if n as usize > last {
                self.line[last] * 2.0 - self.line[last - 1]
            } else {
                self.line[n as usize]
            }
        };
        let [a, b, c, d] = [-1, 0, 1, 2].map(|n| of(k as i64 + n));
        0.5 * (2.0 * b
            + (c - a) * t
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
            + (3.0 * b - a - 3.0 * c + d) * t * t * t)
    }

    fn place(&self, t: f64) -> Vec3 {
        self.at(self.gone(t).0)
    }

    /// Whether it is in its circles now, and will be for so many metres yet.
    fn free(&self, now: f64, more: f64) -> bool {
        let gone = self.gone(now - self.began).0;
        gone > self.soars.0 && gone + more < self.long() - 60.0
    }
}

#[derive(Clone, Debug)]
enum Does {
    /// On the eggs, or by them; until when it stays so.
    Rests(f64),
    /// The roc's leap from its lip, since when.
    Leaps(f64),
    Flies(Box<Trip>),
    /// After another roc, or on its way home from that.
    Hunts(Box<Patrol>),
    /// Coming down on its feet, since when, and from where.
    Lands(f64, Vec3),
    Swims,
}

/// One of the pair.
#[derive(Clone, Debug)]
pub(super) struct Soul {
    seed: u64,
    pub(super) sits: bool,
    does: Does,
    /// How often it has gone out: each time another way.
    trips: u64,
    /// Which way it looks, in radians from east to north; which way it looked
    /// before, and since when it turns.
    heads: f64,
    headed: f64,
    turns: f64,
    /// Until when it has stood up because of somebody.
    alarm: f64,
}

/// A roc over another's ground.
#[derive(Clone, Debug)]
pub(super) struct Guest {
    pub flies: Patrol,
    /// Her own male, out of season.
    pub own: bool,
    /// When he leaves of himself; whether he has seen that somebody comes for him,
    /// and who.
    pub until: f64,
    pub shied: bool,
    pub from: Option<Foe>,
}

/// A nest and the two that it belongs to.
pub struct Nest {
    pub id: u64,
    pub of: Fowl,
    /// From the planet's middle, the foot of the nest.
    pub foot: DVec3,
    up: DVec3,
    /// From there: the floor of the cup and half its width, and where the other
    /// stands.
    cup: Vec3,
    wide: f64,
    by: Vec3,
    /// Out into the open.
    out: DVec3,
    /// A pond: metres to its deep water each way about, and how high it stands.
    pond: Option<(Vec<f64>, f64)>,
    radius: f64,
    mean: f64,
    pub(super) pair: Vec<Soul>,
    /// Her own male over the land about a lair, in the courting season.
    pub(super) patrol: Option<Patrol>,
    /// A male that she does not suffer there now.
    pub(super) guest: Option<Guest>,
    /// The last spell in which one came.
    came: i64,
    /// A chase on this ground, and until when there is none; whom she or her male
    /// is after in it, and from whom her male flees over another's.
    pub(super) chase: Option<Chase>,
    pub(super) peace: f64,
    pub(super) after: Option<Foe>,
    pub(super) from: Option<Foe>,
    /// A great bird in the air near the nest of a smaller one: where it is.
    pub(super) hawk: Option<DVec3>,
    pub(super) lived: f64,
    /// Whether the hour and the wind were such that they fly.
    airy: bool,
}

/// Seconds that a bird takes to turn about, to open its wings, and to come down.
const TURNS: f64 = 1.1;
const OPENS: f64 = 0.40;
const LANDS: f64 = 1.5;

impl Nest {
    fn new(planet: &Planet, of: Fowl, piece: &Piece, out: DVec3, pair: usize) -> Self {
        let foot = foot(planet, piece);
        let id = number(planet, foot);
        let up = foot.normalize();
        let up32 = up.as_vec3();
        let tall = piece.tall;
        // (The measures of the nest are those of `flora/homes.rs`: its rim at 0.98
        // of its height, the floor of its cup at 0.62.)
        let slender = if piece.home == Home::ReedNest {
            0.30
        } else {
            0.38
        };
        let wide = 0.5 / slender * tall;
        let sunk = (tall * 0.08).min(0.25);
        let side = out.cross(up) * if lot(id, 1) < 0.5 { 1.0 } else { -1.0 };
        let by = (side * 0.85 + out * 0.3).normalize().as_vec3() * (0.74 * wide)
            + up32 * (0.95 * tall - sunk);
        let facing = {
            let (east, north) = ways(up);
            out.dot(north).atan2(out.dot(east))
        };
        let pair = (0..pair as u64)
            .map(|n| Soul {
                seed: id ^ (n + 1) << 40,
                sits: n == 0,
                does: Does::Rests(f64::MIN),
                trips: 0,
                heads: facing + 1.6 * (lot(id, 5 + n) - 0.5),
                headed: 0.0,
                turns: f64::MIN,
                alarm: f64::MIN,
            })
            .collect();
        Self {
            id,
            of,
            foot,
            up,
            cup: up32 * (0.62 * tall - sunk),
            wide: f64::from(0.70 * wide),
            by,
            out,
            pond: None,
            radius: planet.radius,
            mean: mean(planet, foot),
            pair,
            patrol: None,
            guest: None,
            came: i64::MIN,
            chase: None,
            peace: f64::MIN,
            after: None,
            from: None,
            hawk: None,
            lived: f64::MIN,
            airy: false,
        }
    }

    /// The one that belongs to a piece, if birds do.
    pub fn of_piece(planet: &Planet, piece: &Piece) -> Option<Self> {
        let up = piece.to;
        let (of, wall) = crate::nesters::of(planet, piece)?;
        match wall {
            None => {
                let (east, north) = ways(up);
                // Out to where the water is a foot deep, twelve metres at most.
                let mut level = f64::MIN;
                let mut reach = Vec::new();
                for k in 0..16 {
                    let turn = TAU * f64::from(k) / 16.0;
                    let way = east * turn.cos() + north * turn.sin();
                    let mut far = 0.0;
                    for n in 1..=12 {
                        let to = (up + way * (f64::from(n) / planet.radius)).normalize();
                        let (bed, water) = planet.ground_and_water(to, 1.0);
                        let Some(w) = water.filter(|w| w.deep > 0.05) else {
                            break;
                        };
                        level = level.max(bed.value + w.deep);
                        if w.deep > 0.25 {
                            far = f64::from(n) - 0.6;
                        }
                    }
                    reach.push(far);
                }
                let most = (0..16).max_by(|a, b| reach[*a].total_cmp(&reach[*b]))?;
                let turn = TAU * most as f64 / 16.0;
                let out = east * turn.cos() + north * turn.sin();
                // (No more than one, where there is no water to swim on.)
                let pair = if reach[most] > 3.0 { 2 } else { 1 };
                let mut nest = Self::new(planet, of, piece, out, pair);
                if pair == 2 {
                    nest.pair[1].does = Does::Swims;
                }
                nest.pond = Some((reach, level));
                Some(nest)
            }
            // (The lair's own nest.)
            Some(wall) if of == Fowl::Roc => Self::lair(planet, &wall, piece),
            Some(wall) => {
                let id = number(planet, foot(planet, piece));
                let alone = of == Fowl::Bird(Bird::Gull) && lot(id, 8) < 0.35;
                let pair = if alone { 1 } else { 2 };
                Some(Self::new(planet, of, piece, wall.ways[1], pair))
            }
        }
    }

    /// The great bird's: she lies on the nest, or stands on the lip of the cave.
    fn lair(planet: &Planet, wall: &crate::walls::Wall, piece: &Piece) -> Option<Self> {
        let hole = planet.lair_in(wall)?;
        let mut nest = Self::new(planet, Fowl::Roc, piece, wall.ways[1], 1);
        let mouth = planet.place_of(wall, &hole);
        let floor = wall.foot + wall.high * hole.up;
        let lip = mouth - wall.ways[1] * 2.2;
        let lip = lip.normalize() * (planet.radius + floor);
        nest.by = (lip - nest.foot).as_vec3();
        Some(nest)
    }

    fn heading(&self, turn: f64) -> Vec3 {
        let (east, north) = ways(self.up);
        (east * turn.cos() + north * turn.sin()).as_vec3()
    }

    fn turn_of(&self, way: Vec3) -> f64 {
        let (east, north) = ways(self.up);
        let way = way.as_dvec3();
        way.dot(north).atan2(way.dot(east))
    }

    /// Whether they are here at all: water birds go where ponds freeze.
    fn home(&self, now: &Now) -> bool {
        self.pond.is_none() || self.mean + now.season > 1.5
    }

    /// How much of its time on the nest the roc's egg has behind it, from 0 to 1, if
    /// there is one: laid once a year, from a month before spring to two months
    /// after it began, each year and by each at a time of its own.
    pub fn egg(&self, mass: f64, now: &Now) -> Option<f64> {
        if self.of != Fowl::Roc {
            return None;
        }
        Some(self.broods(mass, now)).filter(|gone| (0.0..1.0).contains(gone))
    }

    /// The courting season: from a month before the egg is laid, and while it lies.
    pub fn courts(&self, mass: f64, now: &Now) -> bool {
        let before = COURTS / brood(mass).1;
        self.of == Fowl::Roc && (-before..1.0).contains(&self.broods(mass, now))
    }

    /// How long since she last laid, or until she will if that is not two months
    /// off; of the time that she sits on it.
    fn broods(&self, mass: f64, now: &Now) -> f64 {
        let year = now.year + if self.up.y < 0.0 { 0.5 } else { 0.0 };
        // (The earliest is laid a twelfth of a year before spring begins.)
        let of = (year + 0.25).floor();
        let laid = of - 0.085 + 0.25 * lot(self.id, 0xe66 ^ (of as i64 as u64) << 8);
        (year - laid) * 365.25 / brood(mass).1
    }

    /// Whether she would go after one now: no egg holds her, nobody stands by her,
    /// and it is an hour and a wind to fly in.
    pub(super) fn hunts(&self, now: &Now) -> bool {
        let soul = &self.pair[0];
        self.airy && !soul.sits && now.at > soul.alarm
    }

    /// Where the great birds of a lair are that are in the air now.
    pub(super) fn rocs_aloft(&self, now: f64) -> Vec<DVec3> {
        let mut all = Vec::new();
        if self.of != Fowl::Roc || !(0.0..5.0).contains(&(now - self.lived)) {
            return all;
        }
        let guest = self.guest.as_ref().map(|g| &g.flies);
        for patrol in self.patrol.iter().chain(guest) {
            all.push(self.foot + patrol.place(now).as_dvec3());
        }
        match &self.pair[0].does {
            Does::Flies(trip) => all.push(self.foot + trip.place(now - trip.began).as_dvec3()),
            Does::Hunts(patrol) => all.push(self.foot + patrol.place(now).as_dvec3()),
            _ => {}
        }
        all
    }

    /// Where she is, if she is in the air after somebody.
    pub(super) fn her_track(&self, now: f64) -> Option<Track> {
        match &self.pair[0].does {
            Does::Hunts(p) if self.chase.is_some() => Some(p.track(self.foot)),
            _ => None,
        }
        .filter(|_| now >= self.lived)
    }

    /// Where the egg lies, and how long it is: for whoever draws it.
    pub fn egg_shown(&self, wear: &mut Wardrobe, now: &Now) -> Option<(DVec3, Quat, f32)> {
        let mass = wear.rests(self.of).flight.mass;
        self.egg(mass, now)?;
        let (long, up) = (brood(mass).0, self.up.as_vec3());
        let lies = self.cup + up * (0.40 * long) as f32;
        let turn = turned(self.heading(TAU * lot(self.id, 77)), up);
        Some((self.foot + lies.as_dvec3(), turn, long as f32))
    }

    fn rests_at(&self, soul: &Soul) -> Vec3 {
        if soul.sits { self.cup } else { self.by }
    }

    /// Everything up to a moment.
    pub fn live(&mut self, planet: &Planet, wear: &mut Wardrobe, now: &Now) {
        // (Nobody looked, or the clock was set: it begins anew.)
        let new = self.lived == f64::MIN || !(0.0..60.0).contains(&(now.at - self.lived));
        self.lived = now.at;
        if !self.home(now) {
            return;
        }
        let kind = wear.rests(self.of);
        let flies = goes_out(self.of, kind.flight.cruises, now.hour, now.wind, now.rain);
        let foot = self.foot;
        let near = |at: Vec3, by: f64| {
            now.walks.is_some() && (foot + at.as_dvec3()).distance(now.eye) < by
        };
        self.airy = flies;
        if self.of == Fowl::Roc {
            self.males(planet, &kind, now, new);
        }
        // (Whom she herself is after.)
        let quarry = (self.after.clone()).filter(|_| self.chase.as_ref().is_some_and(|c| c.hers));
        let mut pair = std::mem::take(&mut self.pair);
        for soul in &mut pair {
            let spot = self.rests_at(soul);
            let shy = self.of.shy();
            if new && !matches!(soul.does, Does::Swims) {
                let (least, most) = self.of.rests();
                let until = now.at + least * 0.2 + (most - least) * lot(soul.seed, now.at as u64);
                soul.does = Does::Rests(until);
                (soul.turns, soul.alarm) = (f64::MIN, f64::MIN);
                // Some are out already.
                if flies
                    && !soul.sits
                    && lot(soul.seed, 3 ^ now.at as u64) < 0.6
                    && !near(spot, shy)
                {
                    let mut trip = self.way(planet, &kind, soul, now.at);
                    trip.began -= trip.lasts() * (0.1 + 0.7 * lot(soul.seed, 4));
                    soul.does = Does::Flies(Box::new(trip));
                }
            }
            match &soul.does {
                Does::Rests(until) => {
                    let (until, close) = (*until, near(spot, shy));
                    if close {
                        soul.alarm = now.at + 4.0;
                    }
                    // It looks another way now and then, and at whoever comes close.
                    let spell = 14.0 + 40.0 * lot(soul.seed, 11);
                    let n = (now.at / spell + lot(soul.seed, 12)).floor() as i64 as u64;
                    let wants = if close {
                        let to = (now.eye - self.foot).as_vec3() - spot;
                        self.turn_of(to)
                    } else if let Some(hawk) = self.hawk {
                        // They keep an eye on it.
                        self.turn_of((hawk - self.foot).as_vec3() - spot)
                    } else {
                        let (first, free) = (self.turn_of(self.out.as_vec3()), lot(soul.seed, n));
                        first + if self.of == Fowl::Roc { 0.9 } else { 2.4 } * (free - 0.5)
                    };
                    let off = (wants - soul.heads + PI).rem_euclid(TAU) - PI;
                    if now.at - soul.turns > TURNS && off.abs() > 0.35 {
                        soul.headed = soul.heads;
                        soul.heads += off;
                        soul.turns = now.at;
                    }
                    let leaves = if close {
                        // The roc stands its ground; what swims slips away.
                        self.of != Fowl::Roc && !self.of.swims()
                    } else {
                        flies
                            && !soul.sits
                            && self.hawk.is_none()
                            && (now.at > until || quarry.is_some())
                    };
                    if leaves && now.at - soul.turns > TURNS {
                        soul.trips += 1;
                        soul.does = if self.of == Fowl::Roc {
                            // It must look out before it can leap out.
                            let out = self.turn_of(self.out.as_vec3());
                            let off = (out - soul.heads + PI).rem_euclid(TAU) - PI;
                            if off.abs() > 0.08 {
                                soul.headed = soul.heads;
                                soul.heads += off;
                                soul.turns = now.at;
                                soul.trips -= 1;
                                Does::Rests(now.at)
                            } else {
                                Does::Leaps(now.at)
                            }
                        } else {
                            Does::Flies(Box::new(self.way(planet, &kind, soul, now.at)))
                        };
                    }
                }
                Does::Leaps(since) => {
                    if now.at - since >= f64::from(TAKES) {
                        let trip = self.way(planet, &kind, soul, since + f64::from(TAKES));
                        soul.does = Does::Flies(Box::new(trip));
                    }
                }
                Does::Flies(trip) if quarry.is_some() && trip.free(now.at, 5.0 * 60.0) => {
                    let trip = trip.clone();
                    soul.does = Does::Hunts(Box::new(Patrol::taking(
                        planet,
                        self.foot,
                        soul.seed ^ soul.trips,
                        now.at,
                        Self::eases(&kind),
                        |t| trip.place(t - trip.began),
                    )));
                }
                Does::Flies(trip) => {
                    if now.at - trip.began >= trip.lasts() {
                        let end = trip.line[trip.line.len() - 1];
                        let before = trip.line[trip.line.len() - 2];
                        let flat = end - before;
                        soul.heads = self.turn_of(flat);
                        if near(spot, 1.3 * shy) && self.of != Fowl::Roc {
                            // Somebody is still there: round once more.
                            soul.trips += 1;
                            let next = self.way_from(planet, &kind, soul, now.at, Some(end));
                            soul.does = Does::Flies(Box::new(next));
                        } else {
                            soul.does = Does::Lands(now.at, end);
                        }
                    }
                }
                Does::Lands(since, _) => {
                    if now.at - since >= LANDS * self.haste() {
                        let (least, most) = self.of.rests();
                        let own = lot(soul.seed, 90 + soul.trips);
                        soul.does = Does::Rests(now.at + least + (most - least) * own);
                        soul.turns = f64::MIN;
                    }
                }
                Does::Hunts(patrol) => {
                    let mut patrol = patrol.clone();
                    let middle = self.rounds_about(soul);
                    let aim = match &quarry {
                        Some(foe) => Aim::Hunts(&foe.track),
                        None => Aim::Home(middle),
                    };
                    patrol.live(planet, self.foot, now.at, &aim);
                    // Back before the lair, and as high as she comes in from.
                    let off = patrol.place(now.at) - middle;
                    let up = self.up.as_vec3();
                    let high = off.dot(up);
                    let back = quarry.is_none()
                        && patrol.eased()
                        && (off - up * high).length() < 420.0
                        && high.abs() < 70.0;
                    soul.does = if back {
                        let next = self.comes_home(planet, &kind, soul, now.at, &patrol);
                        Does::Flies(Box::new(next))
                    } else {
                        Does::Hunts(patrol)
                    };
                }
                Does::Swims => {}
            }
        }
        self.pair = pair;
    }

    /// How fast they go on their rounds: a safe piece above the slowest.
    fn eases(kind: &Rests) -> f64 {
        (1.22 * kind.flight.slowest).max(0.85 * kind.flight.cruises)
    }

    /// The males over the ground about a lair.
    fn males(&mut self, planet: &Planet, kind: &Rests, now: &Now, new: bool) {
        let mass = kind.flight.mass;
        let (foot, flies, speed) = (self.foot, self.airy, Self::eases(kind));
        let about = flies && self.courts(mass, now);
        if new {
            // (She changes her place between nest and lip while nobody looks.)
            self.pair[0].sits = self.egg(mass, now).is_some();
            (self.patrol, self.guest, self.chase) = (None, None, None);
            (self.after, self.from) = (None, None);
            (self.came, self.peace) = (i64::MIN, f64::MIN);
        }
        // (He is always the same one.)
        let own = self.id ^ 0x3a1e;
        if about && self.patrol.is_none() {
            // (One that was suffered for a guest stays as he is.)
            let was = self.guest.take_if(|g| g.own).map(|g| g.flies);
            self.patrol =
                Some(was.unwrap_or_else(|| Patrol::new(planet, foot, own, now.at, speed, new)));
        }
        // Somebody by the lair he always goes to see, others now and then.
        let sees = now.walks.is_some()
            && self.foot.distance(now.eye) < 0.85 * GROUND
            && (self.foot.distance(now.eye) < 700.0
                || lot(self.id ^ 0x5ee, (now.at / 300.0) as i64 as u64) < 0.3);
        if let Some(p) = &mut self.patrol {
            let his = self.chase.as_ref().is_some_and(|c| !c.hers);
            let aim = match (&self.from, &self.after) {
                _ if !about => Aim::Leaves,
                (Some(foe), _) => Aim::Flees(&foe.track, foe.lair),
                (_, Some(foe)) if his => Aim::Hunts(&foe.track),
                _ => Aim::Rounds(1100.0, 3800.0, sees.then_some(now.eye)),
            };
            p.live(planet, foot, now.at, &aim);
            if !about && p.gone() {
                self.patrol = None;
            }
        }
        if let Some((spell, own_one)) = rivals::comes(self.id, now) {
            if flies && self.guest.is_none() && self.came != spell {
                self.came = spell;
                let is_own = own_one && !about;
                let seed = if is_own {
                    own
                } else {
                    crate::seed::mix(self.id ^ spell as u64)
                };
                self.guest = (!new).then(|| Guest {
                    flies: Patrol::new(planet, foot, seed, now.at, speed, false),
                    own: is_own,
                    until: now.at + rivals::STAYS,
                    shied: false,
                    from: None,
                });
            }
        }
        if let Some(guest) = &mut self.guest {
            let leaves = !flies || now.at > guest.until;
            let aim = match &guest.from {
                Some(foe) => Aim::Flees(&foe.track, foe.lair),
                None if leaves => Aim::Leaves,
                None => Aim::Rounds(500.0, 1900.0, None),
            };
            guest.flies.live(planet, foot, now.at, &aim);
            if leaves && guest.flies.gone() {
                self.guest = None;
            }
        }
    }

    /// Small ones do all of it faster.
    fn haste(&self) -> f64 {
        if self.of == Fowl::Roc { 1.0 } else { 0.45 }
    }

    /// Where the middle of its weight is when it rests.
    fn middle(&self, soul: &Soul, kind: &Rests, sitting: bool) -> Vec3 {
        let up = self.up.as_vec3();
        if soul.sits {
            // It lies as deep in the cup as it is slim: the cup is a cone.
            let deep = (f64::from(kind.half) * 0.8 / self.wide).min(1.0) as f32;
            let lies = self.cup + up * (deep * 0.36 / 0.62 * self.cup.length());
            let lies = if self.of == Fowl::Roc {
                self.cup + up * 0.35
            } else {
                lies
            };
            lies + up * if sitting { kind.sat } else { kind.stood }
        } else {
            self.by + up * if sitting { kind.sat } else { kind.stood }
        }
    }

    fn way(&self, planet: &Planet, kind: &Rests, soul: &Soul, at: f64) -> Trip {
        self.way_from(planet, kind, soul, at, None)
    }

    /// The middle of the circles of its next way, from the nest's foot.
    fn rounds_about(&self, soul: &Soul) -> Vec3 {
        let of = |k: u64| lot(soul.seed ^ soul.trips.wrapping_mul(0x9e37), 200 + k);
        let ([near, far], _, [low, high], _) = self.of.rounds();
        let (up, out) = (self.up.as_vec3(), self.out.as_vec3());
        out * (near + (far - near) * of(1)) as f32
            + out.cross(up) * (1.3 * far as f32 * (of(0) - 0.5) as f32)
            + up * (low + (high - low) * of(2)) as f32
    }

    /// Lays out the way home for one that is in the air already, at its usual speed.
    fn comes_home(
        &self,
        planet: &Planet,
        kind: &Rests,
        soul: &Soul,
        now: f64,
        patrol: &Patrol,
    ) -> Trip {
        let [a, b, c] = [0.0, 2.0, 4.0].map(|t| patrol.place(now + t));
        let speed = Self::eases(kind);
        // (A way is told from a stand. So it begins a little before where she is, by
        // as much as it takes to come to her speed.)
        let run = speed * speed / (1.1 * planet.pull().get());
        let before = a - (b - a).normalize_or(self.out.as_vec3()) * run as f32;
        let mut trip = self.laid_out(planet, kind, soul, now, &[before, a, b, c], true);
        let (mut early, mut late) = (0.0, 0.5 * trip.lasts());
        for _ in 0..40 {
            let t = 0.5 * (early + late);
            let (gone, _) = trip.gone(t);
            if gone < run { early = t } else { late = t }
        }
        trip.began = now - early;
        trip
    }

    /// Lays out a way: from where it stands (or is), out, round, and home.
    fn way_from(
        &self,
        planet: &Planet,
        kind: &Rests,
        soul: &Soul,
        at: f64,
        from: Option<Vec3>,
    ) -> Trip {
        let (up, out) = (self.up.as_vec3(), self.out.as_vec3());
        let great = self.of == Fowl::Roc;
        let stands = self.middle(soul, kind, soul.sits && !great);
        // The roc's leap has taken it on and up from where it stood.
        let begins = from.unwrap_or(if great {
            let up_there = laid(&Shape::roc_at(true, planet.pull(), Moment::Launches(1.0))).1;
            self.by + out * up_there.x + up * up_there.y
        } else {
            stands
        });
        let size = kind.flight.span as f32;
        // Off the ledge it falls a little, to gather speed.
        let falls = kind.flight.drops(planet.pull()) as f32 * 0.7;
        let knots = [
            begins,
            begins + out * (1.4 * size) - up * (0.25 * falls),
            begins + out * (3.5 * size + falls) - up * falls,
        ];
        self.laid_out(planet, kind, soul, at, &knots, false)
    }

    /// The rest of a way that begins with these: round, and home. `flies`: it is in
    /// the air already, and goes into its circles from where it is.
    fn laid_out(
        &self,
        planet: &Planet,
        kind: &Rests,
        soul: &Soul,
        at: f64,
        begins: &[Vec3],
        flies: bool,
    ) -> Trip {
        let of = |k: u64| lot(soul.seed ^ soul.trips.wrapping_mul(0x9e37), 200 + k);
        let (_, half, [low, high], [few, many]) = self.of.rounds();
        let (up, out) = (self.up.as_vec3(), self.out.as_vec3());
        let side = out.cross(up);
        let size = kind.flight.span as f32;
        let stands = self.middle(soul, kind, soul.sits && self.of != Fowl::Roc);
        let aside = (of(0) - 0.5) as f32;
        let middle = self.rounds_about(soul);
        let half = half * (0.75 + 0.5 * of(3));
        let mut knots = begins.to_vec();
        // Into the circles from the side that it comes from.
        let mut round = if of(4) < 0.5 { 1.0f64 } else { -1.0 };
        let turn = |p: Vec3| f64::from(p.dot(side)).atan2(f64::from(p.dot(out)));
        let first = if flies {
            let [.., a, b] = begins else {
                unreachable!("more than one")
            };
            let (was, is) = (turn(*a - middle), turn(*b - middle));
            let goes = (is - was + PI).rem_euclid(TAU) - PI;
            round = if goes < 0.0 { -1.0 } else { 1.0 };
            is + 0.9 * round
        } else {
            turn(stands - middle) + 0.9 * round
        };
        let rounds = few + (many - few) * of(5);
        // It comes home from below, which takes its speed from it.
        let falls = kind.flight.drops(planet.pull()) as f32 * 0.7;
        let steps = (rounds * 8.0) as usize + 4;
        let climbs = (high - low) * 0.35 * (of(6) - 0.2);
        let begun = knots.len();
        for n in 0..steps {
            let t = n as f64 / steps as f64;
            let a = first + round * TAU * n as f64 / 8.0;
            // (No circle is quite one: the air is not even.)
            let r = half * (1.0 + 0.16 * (1.7 * a + 6.0 * of(7)).sin());
            let p = middle + out * (a.cos() * r) as f32 + side * (a.sin() * r) as f32;
            knots.push(p + up * (climbs * t) as f32);
        }
        let ended = knots.len();
        // (It comes to rest from the open side: aslant along the wall.)
        let slants = side * (0.5 * aside + 0.25 * aside.signum());
        let comes = (out + slants).normalize();
        let ends = stands + comes * (0.5 * size) + up * (0.12 * size);
        knots.push(ends + comes * (9.0 * size + 2.0 * falls) - up * (0.6 * falls));
        knots.push(ends + comes * (3.0 * size + 0.8 * falls) - up * (0.85 * falls));
        knots.push(ends + comes * (0.9 * size) - up * (0.16 * falls));
        knots.push(ends);
        let gap = (0.35 * kind.flight.span).clamp(0.35, 2.5);
        let (mut line, marks, own) = evenly(&knots, gap);
        self.clears(planet, &mut line, own, f64::from(size));
        // (Lifted, its places no longer lie evenly: it would rush uphill.)
        let begun = (marks[begun] / own) as usize;
        let ended = (marks[ended - 1] / own) as usize;
        let (line, marks, gap) = evenly(&line, own);
        let slow = 0.30 * kind.flight.slowest;
        Trip {
            began: at,
            gap,
            slow,
            // As fast as it likes to be: a safe piece above the slowest.
            fast: Self::eases(kind),
            gains: 0.55 * planet.pull().get(),
            soars: (marks[begun], marks[ended.min(marks.len() - 1)]),
            line,
        }
    }

    /// Lifts a way wherever the ground comes too near to it.
    fn clears(&self, planet: &Planet, line: &mut [Vec3], gap: f64, span: f64) {
        let up = self.up.as_vec3();
        let every = ((8.0 / gap) as usize).max(1);
        let many = line.len();
        let long = gap * (many - 1) as f64;
        let mut lift = vec![0.0f64; many];
        for k in (0..many).step_by(every) {
            let on = gap * k as f64;
            // By the nest itself it may be as near as it likes.
            let free = smooth(1.5 * span, 5.0 * span + 6.0, on.min(long - on));
            if free <= 0.0 {
                continue;
            }
            let at = self.foot + line[k].as_dvec3();
            let ground = planet.height(at.normalize(), 12.0).value.max(0.0);
            let over = at.length() - planet.radius - ground;
            let short = free * (6.0 + 1.5 * span) - over;
            let upto = (k + every).min(many);
            lift[k..upto].fill(short.max(0.0));
        }
        // No steeper than one in four up to it and down from it, and then smooth.
        let slope = 0.25 * gap;
        for k in 1..many {
            lift[k] = lift[k].max(lift[k - 1] - slope);
        }
        for k in (0..many - 1).rev() {
            lift[k] = lift[k].max(lift[k + 1] - slope);
        }
        let wide = ((3.0 * span / gap) as usize).max(2);
        let sums: Vec<f64> = std::iter::once(0.0)
            .chain(lift.iter().scan(0.0, |s, l| {
                *s += l;
                Some(*s)
            }))
            .collect();
        for k in 0..many {
            // (Less and less wide towards the ends, which stay where they are.)
            let w = wide.min(k).min(many - 1 - k);
            let mean = (sums[k + w + 1] - sums[k - w]) / (2 * w + 1) as f64;
            let on = gap * k.min(many - 1 - k) as f64;
            line[k] += up * (mean * smooth(0.0, 5.0 * span + 6.0, on)) as f32;
        }
    }

    /// How they are now, those of them that are `seen` where they are: to take its
    /// shape costs a flying bird some time.
    pub fn shows(
        &self,
        wear: &mut Wardrobe,
        now: &Now,
        seen: &impl Fn(DVec3) -> bool,
        tell: &mut impl FnMut(Shown),
    ) {
        if !self.home(now) {
            return;
        }
        let kind = wear.rests(self.of);
        for soul in &self.pair {
            let about = match &soul.does {
                Does::Flies(trip) => trip.place(now.at - trip.began),
                Does::Hunts(patrol) => patrol.place(now.at),
                _ => self.rests_at(soul),
            };
            if !seen(self.foot + about.as_dvec3()) {
                continue;
            }
            let (faces, at, turn) = self.held(soul, &kind, wear, now);
            tell(Shown {
                of: self.of,
                faces,
                at: self.foot + at.as_dvec3(),
                turn,
            });
        }
        let guest = self.guest.as_ref().map(|g| (&g.flies, g.from.is_some()));
        let his = self.chase.as_ref().is_some_and(|c| !c.hers);
        let own = (self.patrol.as_ref()).map(|p| (p, his || self.from.is_some()));
        for (patrol, hard) in own.into_iter().chain(guest) {
            if seen(self.foot + patrol.place(now.at).as_dvec3()) {
                let (faces, at, turn) = self.patrolling(patrol, hard, &kind, wear, now);
                tell(Shown {
                    of: self.of,
                    faces,
                    at: self.foot + at.as_dvec3(),
                    turn,
                });
            }
        }
    }

    /// Where the flying ones are, and those at home: for whoever asks how it is.
    pub fn aloft(&self) -> usize {
        (self.pair.iter())
            .filter(|s| !matches!(s.does, Does::Rests(_) | Does::Swims))
            .count()
            + usize::from(self.patrol.is_some())
            + usize::from(self.guest.is_some())
    }

    fn held(
        &self,
        soul: &Soul,
        kind: &Rests,
        wear: &Wardrobe,
        now: &Now,
    ) -> (Vec<[f32; 3]>, Vec3, Quat) {
        let up = self.up.as_vec3();
        let night = !Needs::awake(crate::lives::table::Hours::Day, now.hour);
        match &soul.does {
            Does::Rests(_) => {
                let turning = ((now.at - soul.turns) / TURNS).clamp(0.0, 1.0);
                let t = smooth(0.0, 1.0, turning);
                let heads = if turning < 1.0 {
                    soul.headed + (soul.heads - soul.headed) * t
                } else {
                    soul.heads
                };
                // Sitting, unless somebody stands before it; all sleep sitting, and
                // keep low while a great bird is over them.
                let low = night || self.hawk.is_some();
                let sitting = (soul.sits && now.at > soul.alarm) || (low && now.at > soul.alarm);
                let (all, neck) = if sitting {
                    (&kind.sits, kind.necks[1])
                } else {
                    (&kind.stands, kind.necks[0])
                };
                let looks = if night && now.at > soul.alarm {
                    0.0
                } else {
                    glances(soul.seed, now.at)
                };
                let mut at = self.middle(soul, kind, sitting);
                // It turns by a hop, or by shifting its weight if it is heavy.
                let hops = (PI * turning).sin() * if turning < 1.0 { 1.0 } else { 0.0 };
                at += up * (hops * if self.of == Fowl::Roc { 0.05 } else { 0.06 }) as f32;
                (
                    looked(all, neck, looks as f32),
                    at,
                    turned(self.heading(heads), up),
                )
            }
            Does::Leaps(since) => {
                let t = ((now.at - since) as f32 / TAKES).clamp(0.0, 1.0);
                let body = Shape::roc_at(true, wear.pull, Moment::Launches(t));
                let (faces, middle) = laid(&body);
                let turn = turned(self.heading(soul.heads), up);
                let faces = faces.iter().map(|p| p.to_array()).collect();
                (faces, self.by + turn * middle, turn)
            }
            Does::Flies(trip) => self.flying(trip, kind, wear, now),
            Does::Hunts(patrol) => self.patrolling(patrol, self.chase.is_some(), kind, wear, now),
            Does::Lands(since, from) => {
                let t = ((now.at - since) / (LANDS * self.haste())).clamp(0.0, 1.0) as f32;
                let ends = self.middle(soul, kind, soul.sits && self.of != Fowl::Roc);
                // Down on its feet, slower and slower.
                let eased = 1.0 - (1.0 - t).powi(2);
                let at = from.lerp(ends, eased) + up * (0.12 * (1.0 - t) * t * 4.0) * kind.size;
                let faces: Vec<[f32; 3]> = if self.of == Fowl::Roc {
                    // The leap run backwards: hands down, then the hind feet.
                    let shut = 1.0 - 0.999 * smooth(0.0, 1.0, f64::from(t)) as f32;
                    let body = Shape::roc_at(true, wear.pull, Moment::Launches(shut));
                    laid(&body).0.iter().map(|p| p.to_array()).collect()
                } else {
                    let slows = Wings {
                        stroke: (now.at * 0.5 * kind.flight.beats).fract() as f32,
                        power: 0.9 * (1.0 - t),
                        noses: 0.40,
                        ..Wings::STILL
                    };
                    let body = wear.body(self.of, Perch::Flies(slows));
                    let rests = if soul.sits { &kind.sits } else { &kind.stands };
                    let shut = smooth(0.35, 1.0, f64::from(t)) as f32;
                    (laid(&body).0.iter().zip(rests))
                        .map(|(p, q)| p.lerp(*q, shut).to_array())
                        .collect()
                };
                (faces, at, turned(self.heading(soul.heads), up))
            }
            Does::Swims => self.swimming(soul, kind, now),
        }
    }

    /// One on its rounds, on the air that rises from the mountains; or `hard` at work
    /// in a chase.
    fn patrolling(
        &self,
        patrol: &Patrol,
        hard: bool,
        kind: &Rests,
        wear: &Wardrobe,
        now: &Now,
    ) -> (Vec<[f32; 3]>, Vec3, Quat) {
        let dt = 0.6;
        let ways = [-dt, 0.0, dt].map(|t| patrol.place(now.at + t));
        let speed = f64::from(ways[2].distance(ways[0])) / (2.0 * dt);
        // (By its speed, so that it begins and ends by degrees.)
        let eased = Self::eases(kind);
        let work = if hard { 0.25 } else { 0.0 } + 0.6 * smooth(1.02, 1.4, speed / eased);
        // (Any time will do, as long as it goes on: his beats follow from it.)
        let t = now.at.rem_euclid(40_000.0);
        let (faces, ahead) = self.winging(kind, wear, ways, dt, (t, speed), (0.8, work));
        let faces = faces.iter().map(|p| p.to_array()).collect();
        (faces, ways[1], turned(ahead, self.up.as_vec3()))
    }

    /// A body in the air that was, is and will be at three places, `dt` seconds from
    /// one to the next; `soars`: how much the air carries it; `work`: the least
    /// that it beats its wings. Tells which way it goes as well.
    fn winging(
        &self,
        kind: &Rests,
        wear: &Wardrobe,
        [a, b, c]: [Vec3; 3],
        dt: f64,
        (t, speed): (f64, f64),
        (soars, work): (f64, f64),
    ) -> (Vec<Vec3>, Vec3) {
        let up = self.up.as_vec3();
        let on = (c - a) / (2.0 * dt) as f32;
        let bends = (c + a - b * 2.0) / (dt * dt) as f32;
        let ahead = (on - up * on.dot(up)).normalize_or(self.out.as_vec3());
        let right = ahead.cross(up);
        let g = wear.pull.get();
        let climb = f64::from(on.dot(up));
        let leans = f64::from(bends.dot(right)).atan2(g).clamp(-1.0, 1.0);
        let bears = 0.5 + 1.8 * soars * kind.flight.span.min(2.5) / 2.5;
        let needs = smooth(-0.3, 2.2, climb - bears + kind.flight.sinks);
        let slow = smooth(1.05, 0.55, speed / kind.flight.slowest);
        // And in between a spell of strokes now and then.
        let spell = (t / (5.0 + kind.flight.span)).sin() + (t / 3.1).sin() * 0.6;
        let idly = 0.45 * smooth(0.5, 1.1, spell) * (1.0 - 0.75 * soars);
        let power = needs.max(slow).max(idly).max(work);
        let mut f = Flier::thrown(kind.flight, wear.pull, AIR, 50.0, speed, 0.0);
        f.time = t + 0.6;
        (f.speed, f.slope) = (speed, climb.atan2(speed));
        (f.effort, f.swing, f.leans) = (power, 1.15 * power, leans);
        // (Beats are even, or the wings would leap whenever it tires.)
        f.stroke = 0.25 + t * 1.05 * kind.flight.beats;
        let down = (-(TAU * f.stroke).cos()).max(0.0);
        f.load = 1.0 / leans.cos() + 0.55 * power * (PI * down - 1.0);
        let wings = Wings::of(&f);
        let body = wear.body(self.of, Perch::Flies(wings));
        let (faces, _) = laid(&body);
        (faces, ahead)
    }

    fn flying(
        &self,
        trip: &Trip,
        kind: &Rests,
        wear: &Wardrobe,
        now: &Now,
    ) -> (Vec<[f32; 3]>, Vec3, Quat) {
        let up = self.up.as_vec3();
        let t = now.at - trip.began;
        let (gone, speed) = trip.gone(t);
        let whole = trip.lasts();
        // Its way as it bends over a wing's breadth or so.
        let dt = (0.5 * kind.flight.span / speed).clamp(0.12, 0.6);
        let mid = t.clamp(dt, (whole - dt).max(dt));
        let [a, b, c] = [mid - dt, mid, mid + dt].map(|t| trip.place(t));
        // Along the wall and in its circles the air carries those that soar. The
        // rest, and all of them when they climb out or come in, must work.
        let soars = smooth(trip.soars.0, trip.soars.0 + 20.0, gone)
            * (1.0 - smooth(trip.soars.1 - 20.0, trip.soars.1, gone));
        let (faces, ahead) = self.winging(kind, wear, [a, b, c], dt, (t, speed), (soars, 0.0));
        // From the nest its wings open; the roc's leap has opened them.
        let shut = if self.of == Fowl::Roc {
            0.0
        } else {
            1.0 - smooth(0.0, OPENS, t)
        } as f32;
        let faces = (faces.iter().zip(&kind.stands))
            .map(|(p, q)| p.lerp(*q, shut).to_array())
            .collect();
        (faces, trip.at(gone), turned(ahead, up))
    }

    /// On the pond: here and there, never far from the nest.
    fn swimming(&self, soul: &Soul, kind: &Rests, now: &Now) -> (Vec<[f32; 3]>, Vec3, Quat) {
        let up = self.up.as_vec3();
        let Some((reach, level)) = &self.pond else {
            return (Vec::new(), Vec3::ZERO, Quat::IDENTITY);
        };
        // About the way where the water is widest, by slow waves that never meet.
        let main = self.turn_of(self.out.as_vec3());
        let of = |k: u64| lot(soul.seed, k);
        let place = |t: f64| {
            let turn =
                main + 0.7 * (t / 31.0 + TAU * of(1)).sin() + 0.35 * (t / 17.0 + TAU * of(2)).sin();
            let a = (turn / TAU).rem_euclid(1.0) * 16.0;
            let k = a as usize % 16;
            let room = reach[k] + (reach[(k + 1) % 16] - reach[k]) * a.fract();
            let far =
                room * (0.62 + 0.22 * (t / 23.0 + TAU * of(3)).sin() + 0.10 * (t / 11.0).sin());
            self.heading(turn) * far.max(1.3) as f32
        };
        let (p, q) = (place(now.at), place(now.at + 0.6));
        // Down into the water by a third of its body.
        let over = level + self.radius - self.foot.length();
        let rises = (over + 0.45 * f64::from(kind.sat)) as f32;
        let looks = glances(soul.seed, now.at) as f32;
        (
            looked(&kind.sits, kind.necks[1], 0.7 * looks),
            p + up * rises,
            turned((q - p).normalize_or(self.out.as_vec3()), up),
        )
    }
}

/// Knots joined by a smooth line, cut at even distances of about so much; how far
/// along it each knot is; and how much it is cut at.
fn evenly(knots: &[Vec3], gap: f64) -> (Vec<Vec3>, Vec<f64>, f64) {
    let last = knots.len() - 1;
    let far = |k: usize| knots[k + 1].distance(knots[k]).max(1.0e-3);
    // As steep through each knot as both its sides are, by how long they are.
    let slope = |k: usize| {
        if k == 0 {
            return (knots[1] - knots[0]) / far(0);
        }
        if k == last {
            return (knots[last] - knots[last - 1]) / far(last - 1);
        }
        let (a, b) = (far(k - 1), far(k));
        ((knots[k] - knots[k - 1]) / a * b + (knots[k + 1] - knots[k]) / b * a) / (a + b)
    };
    let mut fine: Vec<(Vec3, f64)> = vec![(knots[0], 0.0)];
    let mut marks = vec![0.0];
    for k in 0..last {
        let wide = far(k);
        let steps = ((f64::from(wide) / gap * 3.0).ceil() as usize).max(4);
        let (p, q) = (slope(k) * wide, slope(k + 1) * wide);
        for n in 1..=steps {
            let u = n as f32 / steps as f32;
            let (u2, u3) = (u * u, u * u * u);
            let at = knots[k] * (2.0 * u3 - 3.0 * u2 + 1.0)
                + p * (u3 - 2.0 * u2 + u)
                + knots[k + 1] * (3.0 * u2 - 2.0 * u3)
                + q * (u3 - u2);
            let before = fine[fine.len() - 1];
            fine.push((at, before.1 + f64::from(at.distance(before.0))));
        }
        marks.push(fine[fine.len() - 1].1);
    }
    let whole = fine[fine.len() - 1].1;
    let many = ((whole / gap).round() as usize).max(4);
    // (Not quite as asked, so that the last lies on the last knot.)
    let own = whole / many as f64;
    let mut k = 0;
    let mut line: Vec<Vec3> = (0..=many)
        .map(|n| {
            let to = own * n as f64;
            while k + 2 < fine.len() && fine[k + 1].1 < to {
                k += 1;
            }
            let (a, b) = (fine[k], fine[k + 1]);
            let t = ((to - a.1) / (b.1 - a.1).max(1.0e-9)).clamp(0.0, 1.0);
            a.0.lerp(b.0, t as f32)
        })
        .collect();
    line[many] = knots[last];
    (line, marks, own)
}

/// Which way a bird looks beside its beak: it holds its head still, and then
/// turns it all at once.
fn glances(seed: u64, at: f64) -> f64 {
    let every = 2.3 + 1.4 * lot(seed, 31);
    let t = at / every + lot(seed, 32);
    let n = t.floor() as i64 as u64;
    let to = |n: u64| 1.5 * (lot(seed, 1000u64.wrapping_add(n)) - 0.5);
    let turns = smooth(0.0, 0.16 / every, t.fract());
    to(n.wrapping_sub(1)) * (1.0 - turns) + to(n) * turns
}

/// The body with its head turned by so much.
fn looked(all: &[Vec3], (on, high): (f32, f32), by: f32) -> Vec<[f32; 3]> {
    if by.abs() < 1.0e-3 {
        return all.iter().map(|p| p.to_array()).collect();
    }
    let hinge = Vec3::new(on, 0.0, 0.0);
    all.iter()
        .map(|p| {
            let much = smooth(f64::from(high), f64::from(high) * 1.45, f64::from(p.y)) as f32
                * smooth(f64::from(-0.6 * on), f64::from(0.5 * on), f64::from(p.x)) as f32;
            if much <= 0.0 {
                return p.to_array();
            }
            (hinge + Quat::from_rotation_y(by * much) * (*p - hinge)).to_array()
        })
        .collect()
}

impl Planet {
    /// The nests within so many metres that birds live in, but for those known.
    pub fn nests_near(
        &self,
        direction: DVec3,
        reach: f64,
        known: &dyn Fn(u64) -> bool,
    ) -> Vec<Nest> {
        (self.homes_near(direction, reach).iter())
            .filter(|p| matches!(p.home, Home::ReedNest | Home::StickNest))
            .filter(|p| !known(number(self, foot(self, p))))
            .filter_map(|p| Nest::of_piece(self, p))
            .collect()
    }

    /// The lairs within so many metres: the great bird is seen from far beyond the
    /// reach of the others.
    pub fn lairs_near(&self, direction: DVec3, reach: f64) -> Vec<DVec3> {
        let mut all = Vec::new();
        for wall in self.cliffs_near(direction, reach) {
            if let Some((nest, _)) = self.lair_nest(&wall) {
                all.push(nest.normalize());
            }
        }
        all
    }
}

/// Whether one of them goes out now: by day, if it is no gale for it, and not into
/// more rain than it bears. (Rain is told in three: light to 2.5 mm an hour,
/// moderate to 10, heavy beyond. That small birds sit out all but the light, water
/// birds all but the heavy, and the great bird minds only a cloudburst, is a choice.)
pub fn goes_out(of: Fowl, cruises: f64, hour: f64, wind: f64, rain: f64) -> bool {
    let bears = match of {
        Fowl::Roc => 30.0,
        _ if of.swims() => 10.0,
        _ => 2.5,
    };
    Needs::awake(of.creature().life().hours, hour)
        && Needs::awake(crate::lives::table::Hours::Day, hour)
        && wind < 0.9 * cruises.max(14.0)
        && rain < bears
}

/// Metres from a nest within which a great bird in the air keeps smaller ones down.
pub(super) const OVERHEAD: f64 = 450.0;

/// Days before she lays from which she suffers her male.
const COURTS: f64 = 30.0;

/// Metres that the egg of a bird of so many kilograms is long, and days that it is
/// sat upon: the heavier the bird the heavier the egg, but not by as much, and the
/// heavier the egg the longer (Rahn and others, 1975; Ar and Rahn, 1978).
pub fn brood(mass: f64) -> (f64, f64) {
    let grams = 0.277 * (1000.0 * mass).powf(0.77);
    // (Of its length and breadth, in centimetres, times 0.548; it is three quarters
    // as broad as it is long.)
    let long = (grams / (0.548 * 0.75 * 0.75)).cbrt();
    (0.01 * long, 12.0 * grams.powf(0.217))
}

/// For the tests: where she is, and what she and her male are about.
#[cfg(test)]
impl Nest {
    pub(super) fn her_place(&self, now: f64) -> Option<DVec3> {
        let at = match &self.pair[0].does {
            Does::Flies(trip) => trip.place(now - trip.began),
            Does::Hunts(patrol) => patrol.place(now),
            _ => return None,
        };
        Some(self.foot + at.as_dvec3())
    }

    pub(super) fn hunting(&self) -> bool {
        matches!(self.pair[0].does, Does::Hunts(_))
    }

    pub(super) fn rests(&self) -> bool {
        matches!(self.pair[0].does, Does::Rests(_))
    }

    pub(super) fn flees(&self) -> bool {
        self.from.is_some()
    }
}
