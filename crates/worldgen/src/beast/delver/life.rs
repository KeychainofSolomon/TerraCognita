//! What delvers do in their hall, while somebody looks.
//!
//! Whoever holds on to rock goes by one rule, on floor, wall and roof alike:
//! its head goes on along the rock, its spine follows as a rope does, held as
//! far off the rock as its legs are high, and each foot stands where it was
//! set until it is left behind too far. None of them goes by light, but for
//! one: they feel, hear, smell and are warm to each other.
//!
//! This steps through time, as `heft.rs` and `fish/life.rs` do, and is only
//! for those in sight.

use super::hall::Hall;
use super::mushroom::{self, Growth};
use super::pose::{
    Chain, JOINTS, Node, Pose, Root, Waves, home, leg, rooted, roots, soft, spine_at, sways,
    turn_of, waved,
};
use super::touch;
use super::wickling::{self, Swarm};
use super::{CUTS, Country, Genes, Goes, Kin, Mouth, Quirk, Sense, Sort, mix};
use crate::beast::{Dice, smooth};
use crate::colony::{Colony, Form, Ground, Land, MOST, Scouts, place};
use crate::gravity::Pull;
use glam::{DVec3, Quat, Vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Roams,
    Rests,
    /// Eats what does not run.
    Grazes,
    Hunts,
    Flees,
    /// Has caught something.
    Eats,
    /// Shut, and passes for something else.
    Hides,
    /// Off the ground, on its way.
    Leaps,
    /// Under the roof, wings folded.
    Hangs,
    /// Light out, and waits.
    Lures,
    /// At home, in the holes of its wall.
    Nests,
    /// Eaten. Another comes out of the dark after a while.
    Gone,
    /// Out of the water, on a rock of its own, or on its way there.
    Basks,
}

/// What lies or grows on the rock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lies {
    Slime,
    Guano,
    Sprout,
    /// What a hunter left of its prey.
    Rest,
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub at: Vec3,
    pub up: Vec3,
    pub what: Lies,
    /// From 0 to 1; nothing is left at 0.
    pub size: f32,
    pub age: f32,
    /// Of a sprout: which of `mushroom::SORTS`.
    pub sort: usize,
}

/// What can be heard or seen for a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// A call, sent out to hear where things are.
    Call,
    /// Clicks against that.
    Click,
    /// A foot, a stone, somebody's knock.
    Knock,
    /// Something was caught.
    Snap,
}

#[derive(Clone, Copy, Debug)]
pub struct Heard {
    pub at: Vec3,
    pub what: Sound,
    pub age: f32,
}

#[derive(Clone, Copy, Debug)]
struct Foot {
    at: Vec3,
    from: Vec3,
    to: Vec3,
    /// From 0 to 1 in its step; it stands at 1.
    t: f32,
    long: f32,
}

#[derive(Clone)]
pub struct Body {
    pub kin: usize,
    pub genes: Genes,
    pub mood: Mood,
    /// How long it will be in that.
    pub left: f32,
    /// Whom it is after, or who is after it.
    pub whom: Option<usize>,
    pub spine: [Vec3; CUTS],
    pub(super) ups: [Vec3; CUTS],
    ahead: Vec3,
    /// It swims by nature and is on the rock now.
    pub ashore: bool,
    pub speed: f32,
    /// How it turns.
    curve: f32,
    pub(super) to: Option<Vec3>,
    feet: Vec<Foot>,
    pub(super) roots: Vec<Root>,
    pub gone: f32,
    beat: f32,
    pub hunger: f32,
    /// Of whatever its own habit needs: heat, breath, the way to its next
    /// mark.
    pub gauge: f32,
    waves: Waves,
    jaw: f32,
    pub shut: f32,
    pub sail: f32,
    /// It lets its heat off, by its sail and as steam.
    pub steams: bool,
    /// What grows on its shell.
    pub garden: Vec<Growth>,
    falls: Vec3,
    think: f32,
    own: f32,
    /// Hears through the clicks, this once.
    sure: bool,
    /// Where the tube of one that hangs threads is, and which way it runs.
    tube: (Vec3, Vec3),
    aims: Option<Vec3>,
    /// Of a colony: its shape, and that of its second band.
    pub form: Form,
    pub band: Form,
    /// Where the second band of a colony is, while there are two.
    pub other: Option<Node>,
    colony: Colony,
    /// Those that went out alone to look for food.
    pub scouts: Scouts,
    trail: Vec<Vec3>,
    /// The colour of the rock it is on, and how much it has taken that on.
    pub rock: Vec3,
    pub cloak: f32,
}

pub struct Cave {
    pub hall: Hall,
    /// Tops of rocks that stand in its water by themselves.
    isles: Vec<Vec3>,
    pub bodies: Vec<Body>,
    pub marks: Vec<Mark>,
    pub heard: Vec<Heard>,
    /// Small things that fly, and are eaten.
    pub midges: Vec<Vec3>,
    /// Those that have a light and a hive: the midges are where they are.
    pub swarm: Swarm,
    /// Where one hangs in the web, and for how long yet.
    pub stuck: Option<(Vec3, f32)>,
    pub pull: Pull,
    /// Where the light of whoever looks is. Only one of them minds.
    pub lamp: Option<Vec3>,
    pub time: f32,
    pub caught: u32,
    pub jammed: u32,
    dice: Dice,
}

/// How often a caller gets a moth that clicks at it. Of those that were
/// watched, about one in five (`docs/research/cave-life.md`).
const THROUGH: f32 = 0.20;

/// The most that grow on one shell.
const GARDEN: usize = 26;

/// What a colony eats of what lies about.
const EATS: [Lies; 4] = [Lies::Rest, Lies::Guano, Lies::Sprout, Lies::Slime];

/// How large one of a colony is, in metres.
fn b_size(g: &Genes) -> f32 {
    g.rare.mote * g.long
}

fn afloat(g: &Genes) -> bool {
    matches!(g.way.goes, Goes::Water | Goes::Air)
}

impl Cave {
    /// Those whose home a country is, and as many of each as are together.
    pub fn new(country: Country, seed: u64) -> Self {
        Self::peopled(Hall::new(country, seed), seed)
    }

    /// The same in a hall that is there already.
    pub fn peopled(hall: Hall, seed: u64) -> Self {
        let country = hall.country;
        let mut it = Self::in_hall(hall, seed);
        for (k, kin) in Kin::ALL.iter().enumerate() {
            let g = kin.genes();
            if g.homes.contains(&Some(country)) {
                for _ in 0..g.way.together {
                    it.comes(k);
                }
            }
        }
        it
    }

    pub fn empty(country: Country, seed: u64) -> Self {
        Self::in_hall(Hall::new(country, seed), seed)
    }

    fn in_hall(hall: Hall, seed: u64) -> Self {
        let country = hall.country;
        let dice = Dice(seed ^ 0x11fe);
        let many = match country {
            Country::IcePocket | Country::HotRoom | Country::Bare => 0,
            Country::Sour | Country::LakeShore | Country::FungusWood => 34,
            _ => 14,
        };
        // Where in the world this hall lies, as far as wicklings mind.
        let mut far = Dice(seed ^ 0xfa12);
        let mut place = || f64::from(far.roll()) * 40_000.0;
        let at = DVec3::new(place(), place(), place());
        let nest = matches!(country, Country::Dripstone | Country::LakeShore);
        let swarm = Swarm::of(&hall, 0x0171, at, many, nest);
        let midges = swarm.bugs.iter().map(|b| b.at).collect();
        let isles = hall.isles();
        Cave {
            hall,
            isles,
            bodies: Vec::new(),
            marks: Vec::new(),
            heard: Vec::new(),
            midges,
            swarm,
            stuck: None,
            pull: Pull::EARTH,
            lamp: None,
            time: 0.0,
            caught: 0,
            jammed: 0,
            dice,
        }
    }

    /// One more of a kind.
    pub fn comes(&mut self, kin: usize) -> usize {
        let genes = Kin::ALL[kin].genes();
        let own = self.dice.roll();
        self.bodies.push(Body {
            kin,
            genes,
            mood: Mood::Roams,
            left: 2.0 + 8.0 * own,
            whom: None,
            spine: [Vec3::ZERO; CUTS],
            ups: [Vec3::Y; CUTS],
            ahead: Vec3::X,
            ashore: false,
            speed: 0.0,
            curve: 0.0,
            to: None,
            feet: Vec::new(),
            roots: roots(&genes),
            gone: 0.0,
            beat: own * TAU,
            hunger: 0.3 + 0.5 * own,
            gauge: own,
            waves: Waves::default(),
            jaw: 0.0,
            shut: 0.0,
            sail: 0.0,
            steams: false,
            garden: if genes.rare.shell > 0.0 {
                let sorts = mushroom::of(self.hall.country, self.hall.seed);
                let many = 12 + (own * 11.9) as usize;
                mushroom::garden(&sorts, many, u64::from(own.to_bits()))
            } else {
                Vec::new()
            },
            falls: Vec3::ZERO,
            think: own * 0.5,
            own,
            sure: false,
            tube: (Vec3::ZERO, Vec3::X),
            aims: None,
            form: Form::Strider,
            band: Form::Carpet,
            other: None,
            colony: Colony::default(),
            scouts: Scouts::default(),
            trail: Vec::new(),
            rock: Vec3::ZERO,
            cloak: 0.0,
        });
        let n = self.bodies.len() - 1;
        if genes.rare.swarm > 0 {
            // From a handful to a crowd.
            let many = 90.0 * (MOST as f32 / 90.0).powf(0.25 + 0.75 * own);
            self.counts(n, many as usize);
        }
        self.puts(n);
        n
    }

    /// Sets one down somewhere it can live, near its own if it has any.
    fn puts(&mut self, n: usize) {
        let g = self.bodies[n].genes;
        let kin = self.bodies[n].kin;
        let mates: Vec<Vec3> = (self.bodies[..n].iter())
            .filter(|b| b.kin == kin && b.mood != Mood::Gone)
            .map(Body::mid)
            .collect();
        let mut best = (f32::MAX, Vec3::ZERO);
        for _ in 0..24 {
            let p = self.place_for(&g);
            let to_mates = mates.iter().map(|m| (m.distance(p) - 1.5 * g.long).abs());
            let near = to_mates.fold(f32::MAX, f32::min);
            let near = if mates.is_empty() { 0.0 } else { near };
            let crowd = self.bodies.iter().enumerate().filter(|(k, _)| *k != n);
            // Tubes on a roof need room to glide in.
            let room = if g.way.goes == Goes::Roof { 1.3 } else { 0.6 };
            let crowd = crowd.filter(|(_, b)| b.mid().distance(p) < room * (b.genes.long + g.long));
            let much = near.min(6.0) + 30.0 * crowd.count() as f32;
            if much < best.0 {
                best = (much, p);
            }
        }
        let (d, up) = self.hall.near(best.1);
        let high = g.way.stands * g.long;
        let at = if afloat(&g) {
            best.1
        } else {
            best.1 + up * (high - d)
        };
        let a = self.dice.roll() * TAU;
        let ahead = Quat::from_axis_angle(up, a) * up.any_orthonormal_vector();
        let b = &mut self.bodies[n];
        b.ahead = if afloat(&g) {
            Vec3::new(a.cos(), 0.0, a.sin())
        } else {
            ahead
        };
        b.ups = [if afloat(&g) { Vec3::Y } else { up }; CUTS];
        let ahead = b.ahead;
        b.spine = std::array::from_fn(|k| at - ahead * g.long * k as f32 / (CUTS - 1) as f32);
        b.tube = (at, ahead);
        b.feet.clear();
        b.colony.at.clear();
        b.trail.clear();
        b.mood = Mood::Roams;
        b.whom = None;
        b.to = None;
        b.falls = Vec3::ZERO;
        for _ in 0..4 {
            self.lies(n, 0.1);
        }
    }

    /// Any place where such a one can be.
    fn place_for(&mut self, g: &Genes) -> Vec3 {
        let high = g.way.stands * g.long;
        for _ in 0..40 {
            let p = match g.way.goes {
                Goes::Water => match self.hall.somewhere_wet(&mut self.dice) {
                    Some(p) => p,
                    None => {
                        return self.hall.floor_under(Vec3::new(-8.0, 1.0, 0.0)) + Vec3::Y * 0.3;
                    }
                },
                Goes::Air => return self.hall.somewhere_high(&mut self.dice),
                Goes::Roof => {
                    let from = self.hall.somewhere_high(&mut self.dice);
                    match self.hall.hit(from, Vec3::Y) {
                        Some(p) => p,
                        None => continue,
                    }
                }
                Goes::Rock => {
                    let from = self.hall.somewhere_high(&mut self.dice);
                    let way = Vec3::new(
                        self.dice.roll() - 0.5,
                        0.8 * self.dice.roll() - 0.8,
                        self.dice.roll() - 0.5,
                    );
                    match self.hall.hit(from, way.normalize_or(Vec3::NEG_Y)) {
                        Some(p) if p.y > self.hall.level + 0.1 => p,
                        _ => continue,
                    }
                }
                Goes::Floor => {
                    let p = self.hall.somewhere_low(&mut self.dice);
                    if p.y < self.hall.level - 0.4 * high || self.hall.near(p).1.y < 0.75 {
                        continue;
                    }
                    p
                }
            };
            return p;
        }
        self.hall.floor_under(Vec3::new(3.0, 2.0, 1.0))
    }

    /// The world pulls so from now on.
    pub fn pulls(&mut self, pull: Pull) {
        self.pull = pull;
        for n in 0..self.bodies.len() {
            self.counts(n, self.bodies[n].genes.rare.swarm);
        }
    }

    /// A colony with so many from now on.
    pub fn counts(&mut self, n: usize, many: usize) {
        let whole = Kin::ALL[self.bodies[n].kin].genes();
        let many = many.clamp(1, MOST);
        let b = &mut self.bodies[n];
        let same = b.genes.rare.swarm == many;
        if whole.rare.swarm == 0
            || same && b.genes.rare.holds == whole.crowd(many, self.pull).rare.holds
        {
            return;
        }
        b.genes = whole.crowd(many, self.pull);
        b.feet.clear();
        // What so many cannot be, they are not.
        let holds = b.genes.rare.holds;
        if !b.form.can(many, holds) {
            let rope = Form::Serpent.can(many, holds);
            b.form = if rope { Form::Serpent } else { Form::Apart };
        }
        if b.other.is_some() && !b.band.can(many * 2 / 5, holds) {
            b.other = None;
        }
    }

    /// Somebody knocks on the rock.
    pub fn knock(&mut self, at: Vec3) {
        self.hears(at, Sound::Knock);
        for n in 0..self.bodies.len() {
            let b = &self.bodies[n];
            let far = b.mid().distance(at);
            let feels = matches!(
                b.genes.way.sense,
                Sense::Tremor | Sense::Sound | Sense::Current
            );
            let reach = if feels { 9.0 } else { 3.5 };
            if far < reach && !matches!(b.mood, Mood::Gone | Mood::Leaps) {
                self.frightens(n, at, None);
            }
        }
    }

    fn hears(&mut self, at: Vec3, what: Sound) {
        if self.heard.len() > 24 {
            self.heard.remove(0);
        }
        self.heard.push(Heard { at, what, age: 0.0 });
    }

    /// What each does when it is afraid.
    fn frightens(&mut self, n: usize, of: Vec3, whom: Option<usize>) {
        let (roll, more) = (self.dice.roll(), self.dice.roll());
        let b = &mut self.bodies[n];
        if roll > b.genes.way.shy + 0.25 || b.mood == Mood::Nests {
            return;
        }
        if b.genes.rare.swarm > 0
            && more < 0.55
            && let Some(nest) = &self.hall.nest
            && nest.at.distance(b.mid()) < 9.0
        {
            // Home, if that is near.
            b.goes_home(nest.at, 16.0 + 10.0 * roll);
            return;
        }
        b.whom = whom;
        b.aims = None;
        match b.genes.way.quirk {
            Quirk::Pretends => {
                b.mood = Mood::Hides;
                b.left = 5.0 + 5.0 * more;
                return;
            }
            Quirk::Scatters => {
                b.mood = Mood::Flees;
                b.left = 6.0 + 4.0 * more;
                b.other = None;
                let many = b.genes.rare.swarm;
                b.form = match (roll * 40.0) as u32 % 4 {
                    0 if Form::Wheel.can(many, b.genes.rare.holds) => Form::Wheel,
                    1 if Form::Ball.can(many, b.genes.rare.holds) => Form::Ball,
                    _ => Form::Apart,
                };
                if b.form == Form::Ball {
                    b.mood = Mood::Hides;
                }
            }
            Quirk::Angles => {
                b.waves.strikes = 1.0;
                b.left = 5.0;
                return;
            }
            _ => {
                b.mood = Mood::Flees;
                b.left = 2.0 + 2.0 * more;
            }
        }
        let away = b.mid() - of;
        b.to = Some(b.mid() + away.normalize_or(b.ahead) * 5.0);
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.min(0.05);
        self.time += dt;
        for h in &mut self.heard {
            h.age += dt;
        }
        self.heard.retain(|h| h.age < 1.6);
        self.flit(dt);
        self.grows(dt);
        for n in 0..self.bodies.len() {
            self.bodies[n].left -= dt;
            self.bodies[n].think -= dt;
            if self.bodies[n].mood == Mood::Gone {
                if self.bodies[n].left < 0.0 {
                    self.puts(n);
                }
                continue;
            }
            if self.bodies[n].think < 0.0 {
                self.bodies[n].think = 0.25 + 0.2 * self.dice.roll();
                self.thinks(n);
            }
            self.habit(n, dt);
            self.goes(n, dt);
            self.lies(n, dt);
            self.treads(n, dt);
            self.flocks(n, dt);
        }
        self.parts();
        self.rounds();
    }

    /// Small things that fly go about, and into webs and threads.
    fn flit(&mut self, dt: f32) {
        if let Some((_, left)) = &mut self.stuck {
            *left -= dt;
            if *left < 0.0 {
                self.stuck = None;
            }
        }
        let web = self.hall.web;
        // A light in the dark draws them, whoever it is of.
        let lures: Vec<Vec3> = (self.bodies.iter())
            .filter(|b| b.mood == Mood::Lures || b.genes.way.quirk == Quirk::Angles)
            .map(|b| {
                b.mid()
                    + if b.mood == Mood::Lures {
                        Vec3::Y * 0.7
                    } else {
                        Vec3::NEG_Y * 0.6
                    }
            })
            .collect();
        // One is where it is no longer, if somebody took it.
        for k in 0..self.midges.len().min(self.swarm.bugs.len()) {
            if self.midges[k].distance_squared(self.swarm.bugs[k].at) > 1e-6 {
                self.swarm.attacked(&self.hall, k);
            }
        }
        let mut hung = None;
        for (k, b) in self.swarm.bugs.iter_mut().enumerate() {
            // A steady light draws those off their way that look for food.
            let looks = matches!(b.act, wickling::Act::Seeks | wickling::Act::Goes);
            let near = lures.iter().filter(|l| looks && l.distance(b.at) < 5.0);
            if let Some(l) = near.min_by(|p, q| p.distance(b.at).total_cmp(&q.distance(b.at))) {
                b.way += (*l - b.at).normalize_or_zero() * 5.5 * dt;
            }
            if self.stuck.is_none() && web.is_some_and(|w| b.at.distance(w) < 1.4) {
                self.stuck = Some((b.at, 14.0));
                hung = Some(k);
            }
        }
        if let Some(k) = hung {
            self.swarm.attacked(&self.hall, k);
        }
        // What flies and eats small things, and is close and quick.
        let hunters: Vec<(Vec3, f32)> = (self.bodies.iter())
            .filter(|b| b.genes.way.goes == Goes::Air && b.mood == Mood::Hunts)
            .map(|b| (b.mid(), 1.6))
            .collect();
        let food: Vec<Vec3> = (self.marks.iter().map(|m| m.at))
            .chain(self.hall.caps.iter().map(|c| c.at + Vec3::Y * c.high))
            .collect();
        self.swarm.step(&self.hall, dt, &hunters, &food);
        self.midges.clear();
        self.midges.extend(self.swarm.bugs.iter().map(|b| b.at));
    }

    fn grows(&mut self, dt: f32) {
        for m in &mut self.marks {
            m.age += dt;
            match m.what {
                Lies::Sprout => m.size = (m.size + dt * 0.03).min(1.0),
                Lies::Slime => m.size -= dt * 0.006,
                Lies::Guano => m.size -= dt * 0.004,
                Lies::Rest => m.size -= dt * 0.003,
            }
        }
        self.marks.retain(|m| m.size > 0.02);
    }

    fn leaves(&mut self, at: Vec3, what: Lies, size: f32) {
        if self.marks.len() >= 90 {
            // The oldest of it goes first.
            let old = (0..self.marks.len())
                .max_by(|a, b| self.marks[*a].age.total_cmp(&self.marks[*b].age));
            self.marks.swap_remove(old.expect("ninety"));
        }
        let at = self.hall.settled(at);
        let up = self.hall.near(at + Vec3::Y * 0.05).1;
        // What comes up is of the sort that stands nearest.
        let near = |c: &&super::hall::Cap| c.at.distance_squared(at);
        let sort = (self.hall.caps.iter())
            .min_by(|a, b| near(a).total_cmp(&near(b)))
            .map_or(0, |c| c.sort);
        self.marks.push(Mark {
            at,
            up,
            what,
            size,
            age: 0.0,
            sort,
        });
    }

    /// The nearest mark of a sort.
    fn mark(&self, from: Vec3, what: &[Lies], reach: f32) -> Option<usize> {
        (0..self.marks.len())
            .filter(|k| what.contains(&self.marks[*k].what) && self.marks[*k].size > 0.12)
            .map(|k| (self.marks[k].at.distance(from), k))
            .filter(|(d, _)| *d < reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, k)| k)
    }

    /// Whom it can catch from here, the nearest.
    fn prey(&self, n: usize) -> Option<usize> {
        let b = &self.bodies[n];
        let g = &b.genes;
        // How far it notices anybody at all.
        let reach = match g.way.sense {
            Sense::Sight => 7.0,
            Sense::Sound => 8.0,
            Sense::Warmth | Sense::Scent => 5.5,
            Sense::Current => 3.5,
            Sense::Tremor => 4.0,
            Sense::Touch => 0.8 + 2.5 * g.long,
        };
        (self.bodies.iter().enumerate())
            .filter(|(k, o)| {
                let shows = match o.mood {
                    Mood::Gone | Mood::Hides | Mood::Lures => false,
                    // Whoever keeps still is not felt, and hardly heard.
                    Mood::Rests | Mood::Hangs => {
                        !matches!(g.way.sense, Sense::Tremor | Sense::Current)
                    }
                    _ => true,
                };
                *k != n && o.kin != b.kin && shows && g.takes(&o.genes) && !self.wards(o)
            })
            .map(|(k, o)| (o.mid().distance(b.spine[0]), k))
            .filter(|(d, _)| *d < reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, k)| k)
    }

    fn thinks(&mut self, n: usize) {
        let b = &self.bodies[n];
        let g = b.genes;
        let (mood, left, mid, whom) = (b.mood, b.left, b.mid(), b.whom);
        self.bodies[n].hunger = (b.hunger + 0.35 * 0.012).min(1.0);
        // Who hunts it comes near.
        if !matches!(mood, Mood::Flees | Mood::Hides | Mood::Leaps | Mood::Lures) {
            let feared = self.bodies.iter().enumerate().find(|(k, o)| {
                *k != n
                    && o.whom == Some(n)
                    && matches!(o.mood, Mood::Hunts | Mood::Leaps)
                    && o.mid().distance(mid) < 0.6 + 1.6 * (o.genes.long + g.long)
            });
            if let Some((k, at)) = feared.map(|(k, o)| (k, o.mid())) {
                self.frightens(n, at, Some(k));
                return;
            }
        }
        match mood {
            Mood::Hunts => {
                let lost = whom.is_none_or(|k| {
                    let o = &self.bodies[k];
                    matches!(o.mood, Mood::Gone | Mood::Hides) || o.mid().distance(mid) > 9.0
                });
                if lost || left < 0.0 {
                    let b = &mut self.bodies[n];
                    b.whom = None;
                    b.hunger = b.hunger.min(0.55);
                    self.settles(n);
                }
            }
            Mood::Leaps | Mood::Gone => {}
            _ if left < 0.0 => self.settles(n),
            Mood::Roams | Mood::Rests => {
                let hungry = self.bodies[n].hunger > 0.6 && g.way.hunts > 0.0;
                let still = g.way.quirk == Quirk::Fasts && mood == Mood::Rests;
                if hungry
                    && g.way.goes != Goes::Roof
                    && self.dice.roll() < g.way.hunts * if still { 0.3 } else { 1.0 }
                    && let Some(k) = self.prey(n)
                {
                    let sure = self.dice.roll() < THROUGH;
                    let b = &mut self.bodies[n];
                    b.sure = sure;
                    b.mood = Mood::Hunts;
                    b.whom = Some(k);
                    b.left = 9.0;
                    if g.way.quirk == Quirk::Calls {
                        self.hears(mid, Sound::Call);
                    }
                }
            }
            _ => {}
        }
    }

    /// Whether what it bears would poison whoever eats it: enough of it, and
    /// hunters smell that and let it be.
    pub fn wards(&self, b: &Body) -> bool {
        let bad = |m: &&Growth| mushroom::poisonous(m.sort, self.hall.seed);
        3 * b.garden.iter().filter(bad).count() > b.garden.len()
    }

    /// Where one that comes out of the water would lie: on a rock of its own,
    /// the nearest first, not where another lies.
    fn lonely(&mut self, mid: Vec3) -> Option<Vec3> {
        let taken = |p: &Vec3| {
            let lies =
                |b: &&Body| b.mood == Mood::Basks && b.to.is_some_and(|t| t.distance(*p) < 1.0);
            self.bodies.iter().filter(lies).count() == 0
        };
        let far = |p: &Vec3| p.distance(mid);
        let free: Vec<Vec3> = self.isles.iter().copied().filter(taken).collect();
        let near = free.iter().map(far).fold(f32::MAX, f32::min);
        let own: Vec<Vec3> = free.into_iter().filter(|p| far(p) < near + 1.6).collect();
        if !own.is_empty() {
            return Some(own[(self.dice.roll() * own.len() as f32) as usize % own.len()]);
        }
        let level = self.hall.level;
        (0..30).find_map(|_| {
            let from = Vec3::new(
                20.0 * (self.dice.roll() - 0.7),
                level + 1.0,
                16.0 * (self.dice.roll() - 0.5),
            );
            let p = self.hall.floor_under(from);
            ((0.03..0.22).contains(&(p.y - level)) && self.hall.near(p).1.y > 0.8).then_some(p)
        })
    }

    /// What it does next, when nothing is the matter.
    fn settles(&mut self, n: usize) {
        let roll = self.dice.roll();
        let long = self.dice.roll();
        let g = self.bodies[n].genes;
        let to = self.place_for(&g);
        let mid = self.bodies[n].mid();
        let mates: Vec<Vec3> = (self.bodies.iter().enumerate())
            .filter(|(k, b)| *k != n && b.kin == self.bodies[n].kin && b.mood != Mood::Gone)
            .map(|(_, b)| b.mid())
            .collect();
        let centre = mates.iter().sum::<Vec3>() / mates.len().max(1) as f32;
        let food = match g.way.quirk {
            Quirk::Picks => self.mark(mid, &[Lies::Slime], 9.0),
            Quirk::Sows => self.mark(mid, &[Lies::Sprout], 9.0),
            Quirk::Headless => self.mark(mid, &[Lies::Rest, Lies::Guano, Lies::Slime], 7.0),
            // Itself it notices only what is close; the rest its scouts tell it.
            Quirk::Scatters => self.mark(mid, &EATS, 1.5),
            _ => None,
        };
        let food = food.map(|k| self.marks[k].at);
        // Nothing on the floor, or no wish for it: then off a neighbour's back,
        // for nobody reaches its own.
        let food = if g.way.quirk == Quirk::Sows && (food.is_none() || roll < 0.45) {
            let bears = |(k, b): &(usize, &Body)| {
                *k != n && b.kin == self.bodies[n].kin && b.garden.iter().any(|m| m.size > 0.4)
            };
            let far = |b: &Body| b.mid().distance(mid);
            (self.bodies.iter().enumerate())
                .filter(bears)
                .map(|(_, b)| b)
                .min_by(|a, b| far(a).total_cmp(&far(b)))
                .map(Body::mid)
                .or(food)
        } else {
            food
        };
        let isle = (g.way.quirk == Quirk::Fasts)
            .then(|| self.lonely(mid))
            .flatten();
        let b = &mut self.bodies[n];
        b.whom = None;
        b.aims = None;
        b.other = None;
        b.to = Some(to);
        b.mood = Mood::Roams;
        b.left = 6.0 + 9.0 * long;
        let rests = match g.way.quirk {
            Quirk::Fasts => 0.65,
            Quirk::Ambushes => 0.80,
            Quirk::Huddles => 0.55,
            Quirk::Angles => 0.95,
            Quirk::Cools => 0.45,
            Quirk::Jams => 0.25,
            _ => 0.22,
        };
        match g.way.quirk {
            Quirk::Scatters => {
                if let Some(nest) = self.hall.nest.as_ref().filter(|_| long > 0.86) {
                    b.goes_home(nest.at, 20.0 + 14.0 * roll);
                    return;
                }
                (b.mood, b.form) = match (food, (roll * 100.0) as u32) {
                    (Some(p), 0..45) => {
                        b.to = Some(p);
                        (Mood::Grazes, Form::Carpet)
                    }
                    (_, 0..28) => (Mood::Lures, Form::Stone),
                    (_, 28..46) => (Mood::Roams, Form::Strider),
                    (_, 46..58) => (Mood::Roams, Form::Serpent),
                    (_, 58..66) => (Mood::Rests, Form::Tower),
                    (_, 66..73) => (Mood::Rests, Form::Bridge),
                    (_, 73..80) => (Mood::Roams, Form::Carpet),
                    (_, 80..85) => (Mood::Rests, Form::Apart),
                    _ => (Mood::Roams, Form::Serpent),
                };
                let many = g.rare.swarm;
                let holds = g.rare.holds;
                if !b.form.can(many, holds) {
                    // Too few for that: a rope if they can, and always a crowd.
                    let rope = Form::Serpent.can(many, holds);
                    b.form = if rope { Form::Serpent } else { Form::Apart };
                    b.mood = Mood::Roams;
                }
                if b.mood == Mood::Lures {
                    b.left = 26.0 + 14.0 * long;
                } else if roll > 0.85 {
                    // Two bands, each its own way for a while.
                    let less = many * 2 / 5;
                    let can: Vec<Form> = Form::of(less, holds)
                        .filter(|f| {
                            !matches!(f, Form::Strider | Form::Wheel | Form::Ring | Form::Stone)
                        })
                        .collect();
                    if b.form.can(many - less, holds) && !can.is_empty() {
                        b.band = can[(long * can.len() as f32) as usize % can.len()];
                        b.other = Some(b.under());
                    }
                    b.left = 18.0;
                }
            }
            // Out, onto a rock that nobody can reach but by swimming; a shore
            // does if there is none.
            Quirk::Fasts if b.ashore => {
                // Enough of that: back in, wherever that is.
                b.left = 25.0;
            }
            Quirk::Fasts if long > 0.45 && isle.is_some() => {
                b.mood = Mood::Basks;
                b.left = 45.0 + 70.0 * roll;
                b.to = isle;
            }
            Quirk::Calls if roll < 0.35 => {
                b.mood = Mood::Hangs;
                b.left = 9.0 + 9.0 * long;
                b.to = self.hall.hit(mid, Vec3::new(0.2 * (long - 0.5), 1.0, 0.1));
            }
            Quirk::Huddles if !mates.is_empty() => {
                b.to = Some(centre);
                if mid.distance(centre) < 1.9 * g.long || roll < 0.2 {
                    b.mood = Mood::Rests;
                }
            }
            Quirk::Commutes => {
                // Down to the sulphur when it has breath, up when not.
                b.left = 14.0;
            }
            _ => {
                if let Some(p) = food.filter(|_| roll < 0.75) {
                    b.mood = Mood::Grazes;
                    b.left = 16.0;
                    b.to = Some(p);
                } else if roll > 1.0 - rests {
                    b.mood = Mood::Rests;
                    b.left = 4.0 + 10.0 * long;
                } else if let Some(day) = self.hall.shaft.filter(|_| g.way.quirk == Quirk::Ambushes)
                {
                    b.to = Some(day + (to - day).normalize_or_zero() * 1.6);
                } else if !mates.is_empty() && g.way.together > 4 && mid.distance(centre) > 5.0 {
                    b.to = Some(centre);
                }
            }
        }
    }

    /// What its kind alone does.
    fn habit(&mut self, n: usize, dt: f32) {
        let b = &self.bodies[n];
        let g = b.genes;
        let (mid, nose, mood, own) = (b.mid(), b.spine[0], b.mood, b.own);
        let time = self.time + own * 40.0;
        let node = b.node(0);
        match g.way.quirk {
            Quirk::Smears => {
                let gone = self.bodies[n].gone;
                if gone - self.bodies[n].gauge > 0.55 || gone < self.bodies[n].gauge {
                    self.bodies[n].gauge = gone;
                    self.leaves(self.bodies[n].spine[CUTS - 1], Lies::Slime, 0.8);
                }
            }
            Quirk::Sows => {
                for m in &mut self.bodies[n].garden {
                    m.size = (m.size + dt * 0.012).min(1.0);
                }
                let gone = self.bodies[n].gone;
                if gone - self.bodies[n].gauge > 3.5 || gone < self.bodies[n].gauge {
                    self.bodies[n].gauge = gone;
                    // What it bears drops its spores where it walks.
                    self.leaves(mid, Lies::Sprout, 0.06);
                    let lot = self.dice.roll();
                    let bears = &self.bodies[n].garden;
                    let one = (lot * bears.len() as f32) as usize;
                    if let (Some(b), Some(m)) = (bears.get(one), self.marks.last_mut()) {
                        m.sort = b.sort;
                    }
                }
            }
            Quirk::Calls => {
                self.bodies[n].gauge -= dt;
                if self.bodies[n].gauge < 0.0 {
                    self.bodies[n].gauge = if mood == Mood::Hunts {
                        0.45
                    } else {
                        2.0 + 2.5 * own
                    };
                    if mood != Mood::Hangs {
                        self.hears(nose, Sound::Call);
                    }
                    if self.dice.roll() < 0.16 {
                        // What falls from them feeds the ground.
                        let down = self.hall.floor_under(mid);
                        self.leaves(down, Lies::Guano, 0.7);
                    }
                }
            }
            Quirk::Cools => {
                let b = &mut self.bodies[n];
                let warm = 0.03 + 0.05 * b.speed;
                b.gauge = (b.gauge + dt * (warm - 0.15 * b.sail)).clamp(0.0, 1.0);
                // Once it has begun to cool it goes on until it is cool.
                b.steams = b.gauge > 0.75 || b.steams && b.gauge > 0.2;
                let up = if b.steams { 1.0 } else { 0.0 };
                b.sail += (up - b.sail).clamp(-0.6 * dt, 0.6 * dt);
            }
            Quirk::Commutes => {
                let b = &mut self.bodies[n];
                let low = mid.y - g.way.stands * g.long < self.hall.level + 0.55;
                b.gauge = (b.gauge + dt * if low { -0.05 } else { 0.10 }).clamp(0.0, 1.0);
                if low {
                    b.hunger = (b.hunger - 0.06 * dt).max(0.0);
                }
                if b.mood == Mood::Roams {
                    let level = self.hall.level;
                    let seeks =
                        |b: &Body| b.to.is_none_or(|p| (p.y < level + 0.5) != (b.gauge > 0.5));
                    if b.to.is_none() || (seeks(b) && !(0.12..=0.9).contains(&b.gauge)) {
                        let want = b.gauge > 0.5;
                        for _ in 0..12 {
                            let p = self.hall.somewhere_low(&mut self.dice);
                            let is = p.y < level + 0.35;
                            if is == want && p.y > level - 0.1 && p.y < level + 1.9 {
                                self.bodies[n].to = Some(p);
                                break;
                            }
                        }
                    }
                }
            }
            Quirk::Angles => {
                let b = &mut self.bodies[n];
                // Hand over hand, some two centimetres a second.
                b.waves.strikes = (b.waves.strikes - dt * 0.02 / (3.6 * g.long)).max(0.0);
                if b.waves.strikes == 0.0 {
                    let reach = 0.5 * g.long + 0.1;
                    let hangs = 3.6 * g.long;
                    let stuck = (0..self.midges.len()).find(|k| {
                        let d = self.midges[*k] - mid;
                        d.x.hypot(d.z) < reach && d.y < 0.0 && d.y > -hangs
                    });
                    if let Some(k) = stuck {
                        b.waves.strikes = 1.0;
                        b.hunger = 0.0;
                        let at = self.midges[k];
                        self.midges[k] = self.hall.somewhere_high(&mut self.dice);
                        self.hears(at, Sound::Snap);
                        self.caught += 1;
                    }
                }
            }
            Quirk::Shares => {
                if let Some((p, _)) = self.stuck
                    && matches!(mood, Mood::Roams | Mood::Rests)
                    && mid.distance(p) < 8.0
                {
                    // It is felt through the threads by all of them.
                    let foot = self.hall.settled(p);
                    let b = &mut self.bodies[n];
                    b.to = Some(foot);
                    b.mood = Mood::Grazes;
                    b.left = 11.0;
                }
            }
            Quirk::Taps => {
                // It feels the rock before it, left and right.
                let side = (time * 1.7).sin();
                let far = node.put(Vec3::new(1.7 * g.long, 0.0, side * 1.1 * g.long));
                let spot = self.hall.settled(far);
                self.bodies[n].aims = Some(spot);
            }
            Quirk::Picks => {
                let b = &mut self.bodies[n];
                b.aims = (mood == Mood::Grazes && b.speed < 0.05).then(|| {
                    // Down to it, and back to the mouth, which is behind.
                    let there = b.to.unwrap_or(nose);
                    let back = smooth(-0.2, 0.7, (time * 2.2).sin());
                    there.lerp(node.put(Vec3::new(0.05, -0.12, 0.0) * g.long), back)
                });
            }
            _ => {}
        }
        if mood == Mood::Grazes {
            let reach = 0.35 + 0.5 * g.long;
            let what = [Lies::Slime, Lies::Sprout, Lies::Guano, Lies::Rest];
            if self.bodies[n].speed < 0.06
                && let Some(k) = self.mark(nose, &what, reach + 0.4)
            {
                self.marks[k].size -= dt * 0.12;
                self.bodies[n].hunger = (self.bodies[n].hunger - 0.05 * dt).max(0.0);
                if self.marks[k].size < 0.14 {
                    if g.way.quirk == Quirk::Sows && self.marks[k].what == Lies::Sprout {
                        // What it ate takes root on it.
                        let sort = self.marks[k].sort;
                        let own = u64::from(self.dice.roll().to_bits());
                        mushroom::takes_root(&mut self.bodies[n].garden, sort, GARDEN, own);
                    }
                    if g.rare.swarm > 0 {
                        self.counts(n, g.rare.swarm + 4);
                    }
                    self.bodies[n].left = 0.0;
                }
            }
        }
        if mood == Mood::Grazes && g.rare.shell > 0.0 {
            self.grazes_off(n, nose, dt);
        }
        if mood == Mood::Lures {
            self.lures(n);
        }
        if matches!(mood, Mood::Hunts | Mood::Leaps) {
            self.strikes(n);
        }
        if g.rare.swarm > 0 {
            self.loses(n);
            self.scouts(n, dt);
            self.nests(n, dt);
        }
    }

    /// It eats a mushroom off somebody's back, bite by bite; and when that is
    /// gone, one of its sort takes root on whoever ate it.
    fn grazes_off(&mut self, n: usize, nose: Vec3, dt: f32) {
        let reach = 0.35 * self.bodies[n].genes.long;
        let mut best = (reach, None);
        for (k, b) in self.bodies.iter().enumerate() {
            if k == n || b.garden.is_empty() || b.mid().distance(nose) > b.genes.long + reach {
                continue;
            }
            let nodes = b.nodes();
            for (m, growth) in b.garden.iter().enumerate() {
                let far = growth.stands(&b.genes, &nodes).distance(nose);
                if growth.size > 0.05 && far < best.0 {
                    best = (far, Some((k, m)));
                }
            }
        }
        let Some((k, m)) = best.1 else {
            return;
        };
        let bitten = &mut self.bodies[k].garden[m];
        bitten.size -= 0.14 * dt;
        let (gone, sort) = (bitten.size <= 0.06, bitten.sort);
        let eats = &mut self.bodies[n];
        eats.hunger = (eats.hunger - 0.05 * dt).max(0.0);
        eats.to = None;
        if gone {
            self.bodies[k].garden.remove(m);
            let own = u64::from(self.dice.roll().to_bits());
            mushroom::takes_root(&mut self.bodies[n].garden, sort, GARDEN, own);
        }
    }

    /// Whatever comes to look at the light is shut in.
    fn lures(&mut self, n: usize) {
        let mid = self.bodies[n].mid();
        let g = self.bodies[n].genes;
        if self.bodies[n].cloak < 0.8 {
            return;
        }
        let small =
            (0..self.midges.len()).find(|k| self.midges[*k].distance(mid + Vec3::Y * 0.3) < 0.45);
        let large = (0..self.bodies.len()).find(|k| {
            let o = &self.bodies[*k];
            *k != n
                && g.takes(&o.genes)
                && !self.wards(o)
                && !matches!(o.mood, Mood::Gone | Mood::Hides | Mood::Hangs)
                && o.genes.way.goes != Goes::Roof
                && o.mid().distance(mid) < 0.40 + 0.4 * o.genes.long
        });
        if small.is_none() && large.is_none() {
            return;
        }
        if let Some(k) = small {
            self.midges[k] = self.hall.somewhere_high(&mut self.dice);
        }
        if let Some(k) = large {
            self.dies(k);
        }
        self.caught += 1;
        self.hears(mid, Sound::Snap);
        // Whoever eats becomes more.
        let many = self.bodies[n].genes.rare.swarm;
        self.counts(n, many + if large.is_some() { 24 } else { 6 });
        if large.is_some() {
            // More than one meal: the rest is for whoever finds it.
            self.leaves(mid + Vec3::X * 0.4, Lies::Rest, 0.8);
        }
        let b = &mut self.bodies[n];
        b.mood = Mood::Eats;
        b.form = if Form::Ring.can(many, g.rare.holds) {
            Form::Ring
        } else {
            Form::Carpet
        };
        b.hunger = 0.0;
        b.left = 7.0;
    }

    /// A few go out far, each by itself. Whoever finds something goes home, and
    /// all of them follow it there.
    fn scouts(&mut self, n: usize, dt: f32) {
        let b = &self.bodies[n];
        let many = b.genes.rare.swarm;
        let here = b.under();
        let out = if b.mood == Mood::Nests {
            0
        } else {
            Scouts::of(many)
        };
        let calm = matches!(
            b.mood,
            Mood::Roams | Mood::Rests | Mood::Lures | Mood::Grazes
        );
        if b.scouts.out.len() < out && calm && self.dice.roll() < 0.5 * dt {
            let (own, left) = (self.dice.roll(), 14.0 + 22.0 * self.dice.roll());
            self.bodies[n].scouts.sends(here, own, left);
        }
        let mut scouts = std::mem::take(&mut self.bodies[n].scouts);
        let food = |p: Vec3| self.mark(p, &EATS, 0.7).map(|k| self.marks[k].at);
        let land = Land {
            rock: &self.hall,
            level: self.hall.level,
            food: &food,
            half: b_size(&self.bodies[n].genes),
            time: self.time,
        };
        let told = scouts.go(here.at, &land, dt);
        let b = &mut self.bodies[n];
        b.scouts = scouts;
        if let Some(p) = told.filter(|_| matches!(b.mood, Mood::Roams | Mood::Rests)) {
            b.mood = Mood::Grazes;
            b.form = if Form::Serpent.can(many, b.genes.rare.holds) {
                Form::Serpent
            } else {
                Form::Apart
            };
            b.other = None;
            b.to = Some(p);
            b.left = 26.0;
        }
        if b.mood == Mood::Grazes
            && b.form == Form::Serpent
            && b.to.is_some_and(|p| p.distance(b.mid()) < 0.6)
        {
            // There: it spreads over it.
            b.form = Form::Carpet;
        }
    }

    /// At home they become more; and nobody comes into their hollow unseen.
    fn nests(&mut self, n: usize, dt: f32) {
        let Some(nest) = &self.hall.nest else {
            return;
        };
        let den = nest.den();
        let guest = self.lamp.zip(den).is_some_and(|(l, d)| l.distance(d) < 1.9);
        let home = nest.at;
        let b = &mut self.bodies[n];
        if guest && b.mood != Mood::Nests && b.gauge < 0.5 && b.mood != Mood::Gone {
            b.goes_home(home, 11.0);
        }
        if guest && b.mood == Mood::Nests && b.left < 7.0 && b.gauge < 1.0 {
            // Through the wall they came, and out of every hole at once.
            let size = b_size(&b.genes);
            let near = |p: &&super::hall::Pore| den.is_some_and(|d| d.distance(p.at) < 3.0);
            let holes: Vec<Node> = (nest.pores.iter().filter(near))
                .map(|p| Node::looking(p.at - p.up * 2.0 * size, p.up, Vec3::Y))
                .collect();
            for (k, m) in b.colony.at.iter_mut().enumerate() {
                if let Some(hole) = holes.get(k % holes.len().max(1)) {
                    *m = *hole;
                }
            }
            b.gauge = 25.0;
            b.left = 0.0;
            b.mood = Mood::Rests;
            b.form = Form::Apart;
            b.left = 14.0;
        }
        b.gauge = (b.gauge - dt).max(0.0);
        if b.mood == Mood::Nests && self.dice.roll() < 0.7 * dt {
            let many = b.genes.rare.swarm + 1;
            self.counts(n, many);
        }
    }

    /// Those far out are taken first.
    fn taken_out(&mut self, n: usize) -> bool {
        let gone = self.bodies[n].scouts.out.iter().position(|s| {
            self.bodies.iter().enumerate().any(|(k, o)| {
                k != n
                    && o.genes.way.hunts > 0.3
                    && matches!(o.mood, Mood::Roams | Mood::Rests | Mood::Hunts)
                    && o.spine[0].distance(s.at.at) < 0.08 + 0.3 * o.genes.long
            })
        });
        let Some(k) = gone else {
            return false;
        };
        let at = self.bodies[n].scouts.out.swap_remove(k).at.at;
        self.hears(at, Sound::Snap);
        let many = self.bodies[n].genes.rare.swarm;
        self.counts(n, many - 1);
        true
    }

    /// Alone, one of a colony is easy prey. Together they are not.
    fn loses(&mut self, n: usize) {
        let b = &self.bodies[n];
        if b.genes.rare.swarm < 2 || self.taken_out(n) {
            return;
        }
        let b = &self.bodies[n];
        if !matches!(b.form, Form::Apart | Form::Carpet) {
            return;
        }
        let taken = self.bodies.iter().enumerate().find_map(|(k, o)| {
            let hunts = k != n
                && o.genes.way.hunts > 0.3
                && o.hunger > 0.35
                && matches!(o.genes.way.goes, Goes::Floor | Goes::Rock)
                && matches!(o.mood, Mood::Roams | Mood::Rests);
            let reach = 0.10 + 0.3 * o.genes.long;
            let one = |m: &Node| m.at.distance(o.spine[0]) < reach;
            let m = b.colony.at.iter().position(one).filter(|_| hunts);
            m.map(|m| (k, m))
        });
        if let Some((k, m)) = taken {
            let o = &mut self.bodies[k];
            o.mood = Mood::Eats;
            o.left = 3.0;
            o.hunger -= 0.3;
            let b = &mut self.bodies[n];
            let at = b.colony.at.swap_remove(m).at;
            let many = b.genes.rare.swarm;
            self.counts(n, many - 1);
            self.hears(at, Sound::Snap);
        }
    }

    fn dies(&mut self, n: usize) {
        let b = &mut self.bodies[n];
        b.mood = Mood::Gone;
        b.left = 25.0 + 20.0 * b.own;
        b.whom = None;
        b.hunger = 0.2;
    }

    fn strikes(&mut self, n: usize) {
        let Some(k) = self.bodies[n].whom else {
            return;
        };
        let (b, o) = (&self.bodies[n], &self.bodies[k]);
        let g = b.genes;
        let far = (o.spine.iter())
            .map(|p| p.distance(b.spine[0]))
            .fold(f32::MAX, f32::min);
        let quirk = o.genes.way.quirk;
        let there = o.mid();
        // It hears the call close in on it, and clicks back.
        if quirk == Quirk::Jams && g.way.sense == Sense::Sound && far < 1.1 && !b.sure {
            self.hears(there, Sound::Click);
            self.jammed += 1;
            let b = &mut self.bodies[n];
            // It does not know any more where anything is.
            b.mood = Mood::Roams;
            b.whom = None;
            b.left = 5.0;
            b.hunger = 0.45;
            let off = b.ahead.cross(Vec3::Y) + Vec3::Y * 0.4;
            b.to = Some(b.spine[0] + off.normalize_or(Vec3::Y) * 4.0);
            self.bodies[k].mood = Mood::Flees;
            self.bodies[k].left = 2.0;
            self.bodies[k].to = None;
            return;
        }
        let arms = g
            .limbs()
            .find(|(_, l)| l.sort == Sort::Grasp)
            .map_or(0.0, |(_, l)| l.long);
        // What flies or swims takes it in passing, with wings and all.
        let sweeps = if afloat(&g) { 0.45 } else { 0.12 };
        let reach = g.long * (sweeps + 0.75 * arms) + 0.05;
        let b = &mut self.bodies[n];
        b.jaw = 1.0;
        if arms > 0.0 && far < reach * 1.6 {
            b.waves.strikes = 1.0;
            b.aims = Some(there);
        }
        if far < reach {
            if b.mood == Mood::Leaps {
                // It comes down with it first.
                b.whom = None;
            } else {
                b.mood = Mood::Eats;
            }
            b.left = 4.0 + 3.0 * b.own;
            b.hunger = 0.0;
            self.caught += 1;
            self.hears(there, Sound::Snap);
            let (own, prey) = (g.mass(), self.bodies[k].genes.mass());
            self.dies(k);
            // A stomach takes a tenth of its owner. What is over lies there.
            if prey > 0.1 * own && !afloat(&g) {
                self.leaves(there, Lies::Rest, (1.0 - 0.1 * own / prey).clamp(0.2, 1.0));
            }
        }
    }

    /// How one that leaps goes about it, as jumping spiders do. First it turns
    /// on the spot until it faces what it is after, in quick turns with a stop
    /// between them. Then it steals nearer, straight on, by fits and starts.
    /// Within a few of its own lengths it crouches, and takes aim; and only
    /// then it leaps, along the one arc that ends there. It never leaps where
    /// it does not look. Whether it is busy with any of that.
    fn springs(&mut self, n: usize, dt: f32) -> bool {
        let b = &self.bodies[n];
        let g = b.genes;
        if g.way.quirk != Quirk::Ambushes || !matches!(b.mood, Mood::Hunts | Mood::Flees) {
            return false;
        }
        let pull = self.pull.get() as f32;
        let up = b.ups[CUTS / 2];
        let mid = b.mid();
        let hunts = b.mood == Mood::Hunts;
        let goal = if hunts {
            b.whom
                .map(|k| (self.bodies[k].mid(), self.bodies[k].velocity()))
        } else {
            // Off, to where there is ground, a leap away.
            b.to.map(|p| {
                let way = (p - mid).with_y(0.0).normalize_or(b.ahead) * 5.0 * g.long;
                let from = mid + way + Vec3::Y * 0.9;
                (
                    self.hall.floor_under(from) + Vec3::Y * g.way.stands * g.long,
                    Vec3::ZERO,
                )
            })
        };
        let Some((there, moves)) = goal else {
            return false;
        };
        let time = |far: f32| (0.80 * (2.0 * far / pull).sqrt()).clamp(0.20, 0.75);
        let far = there.distance(mid);
        let aim = there + moves * time(far);
        let level = |v: Vec3| (v - up * v.dot(up)).normalize_or(b.ahead);
        let to = level(aim - mid);
        let off = b.ahead.angle_between(to);
        let t = time(aim.distance(mid));
        let arc = |s: f32| mid + (aim - mid) * s + Vec3::Y * 0.5 * pull * t * t * s * (1.0 - s);
        let free = (1..8).all(|k| self.hall.off(arc(k as f32 / 8.0)) > 0.10);
        let near = 5.5 * g.long;
        let turn = 11.0 * dt;
        let runs = (self.time * 2.1 + b.own * 20.0).sin() > -0.1;
        let b = &mut self.bodies[n];
        b.gauge -= dt;
        let soon = 1.0 - (-12.0 * dt).exp();
        b.speed -= b.speed * soon;
        if off > 0.10 {
            // Turns, a good part of a circle at once, and looks.
            if b.gauge <= 0.0 {
                let axis = b.ahead.cross(to).normalize_or(up);
                b.ahead = (Quat::from_axis_angle(axis, off.min(turn)) * b.ahead).normalize_or(to);
                // It turns about its middle, and not about its head.
                let head = mid + b.ahead * 0.5 * g.long;
                let part = g.long / (CUTS - 1) as f32;
                b.spine = std::array::from_fn(|k| {
                    let keep = (b.spine[k] - mid).dot(up);
                    head - b.ahead * part * k as f32 + up * keep
                });
                if off <= turn + 0.10 {
                    b.gauge = if hunts { 0.16 + 0.12 * b.own } else { 0.0 };
                }
            }
            b.shut -= b.shut * soon;
        } else if far > near || !free {
            // Nearer, low and straight; it runs a little, and stops.
            let fast = if hunts {
                g.way.cruise * 2.4
            } else {
                g.way.burst * 0.5
            };
            b.speed = if runs || !hunts { fast } else { 0.0 };
            let step = b.ahead * b.speed * dt;
            b.spine[0] += step;
            b.gone += step.length();
            b.gauge = 0.0;
            b.beat += dt * 9.0 * b.speed / g.long;
        } else if b.gauge <= -0.34 || !hunts && b.gauge <= -0.12 {
            b.falls = (aim - mid) / t + Vec3::Y * 0.5 * pull * t;
            b.mood = Mood::Leaps;
            b.left = 2.0;
            b.gauge = 0.0;
            b.shut = 0.0;
            b.feet.clear();
        } else {
            // Down on its legs, and still.
            b.shut += (0.75 - b.shut) * soon;
        }
        b.waves.time = b.own * 50.0 + self.time;
        true
    }

    /// Its head goes on.
    fn goes(&mut self, n: usize, dt: f32) {
        if self.springs(n, dt) {
            return;
        }
        let pull = self.pull.get() as f32;
        let prey = self.bodies[n].whom.map(|k| self.bodies[k].mid());
        let lamp = self.lamp;
        let roll = self.dice.roll();
        let b = &mut self.bodies[n];
        let g = b.genes;
        let way = g.way;
        let high = way.stands * g.long;
        if b.mood == Mood::Leaps {
            b.falls.y -= pull * dt;
            let step = b.falls * dt;
            b.spine.iter_mut().for_each(|p| *p += step);
            b.gone += step.length();
            b.speed = b.falls.length();
            let (d, up) = self.hall.near(b.mid());
            // In the air it lies along its way, nose up and then down, and
            // before it lands it has its legs under it.
            let mid = b.mid();
            let flat = (b.ahead - Vec3::Y * b.ahead.y).normalize_or(b.ahead);
            let lies = smooth(0.12, 0.55, d - high) * 0.65;
            let nose = flat
                .lerp(b.falls.normalize_or(flat), lies)
                .normalize_or(flat);
            let soon = 1.0 - (-14.0 * dt).exp();
            b.ahead = b.ahead.lerp(nose, soon).normalize_or(flat);
            let over = Vec3::Y.lerp(up, 1.0 - lies / 0.65);
            let back = (over - b.ahead * over.dot(b.ahead)).normalize_or(Vec3::Y);
            b.ups = b.ups.map(|u| u.lerp(back, soon).normalize_or(back));
            let part = g.long / (CUTS - 1) as f32;
            b.spine = std::array::from_fn(|k| {
                mid + b.ahead * part * (CUTS as f32 / 2.0 - 0.5 - k as f32)
            });
            if d < high * 0.8 && b.falls.dot(up) < 0.0 || b.left < 0.0 {
                b.mood = if b.hunger == 0.0 {
                    Mood::Eats
                } else {
                    Mood::Rests
                };
                // If it missed it stands, and looks about for what it lost.
                b.left = if b.hunger == 0.0 {
                    4.0
                } else {
                    0.9 + 1.2 * b.own
                };
                b.whom = None;
                b.speed = 0.0;
                b.gauge = 0.0;
                b.feet.clear();
            }
            return;
        }
        if way.goes == Goes::Roof {
            // It never leaves its tube. It glides in it, ahead or back, tends
            // its threads, and then hangs still for the better part.
            let t = self.time / 45.0 + b.own * 10.0;
            let at = |k: f32| ((k * 12.99 + b.own * 78.2).sin() * 43_758.5).fract() * 0.5 * g.long;
            let along = mix(
                at(t.floor()),
                at(t.floor() + 1.0),
                smooth(0.0, 0.32, t.fract()),
            );
            let (home, runs) = b.tube;
            let to = home + runs * along;
            let step = ((to - b.spine[0]).dot(runs) * dt).clamp(-0.03 * dt, 0.03 * dt);
            b.spine.iter_mut().for_each(|p| *p += runs * step);
            b.speed = (step / dt.max(1e-4)).abs();
            b.gone += step.abs();
            b.waves.time = b.own * 50.0 + self.time;
            b.waves.hard = 0.15;
            return;
        }
        let stays = b.genes.rare.swarm > 0 && b.form.stays();
        let fast = match b.mood {
            Mood::Roams | Mood::Grazes => way.cruise,
            Mood::Hunts if way.quirk == Quirk::Ambushes => way.cruise * 0.6,
            Mood::Hunts | Mood::Flees => way.burst,
            Mood::Hangs => way.cruise,
            // It crawls out at its ease, and swims there no faster than it must.
            Mood::Basks => way.cruise * if b.ashore { 0.9 } else { 3.0 },
            Mood::Nests => way.burst * 0.8,
            _ => 0.0,
        };
        let fast = if stays { 0.0 } else { fast };
        let fast = if b.form == Form::Wheel {
            fast * 1.7
        } else {
            fast
        };
        // Show the sail and stand; and what flies cannot.
        let fast = fast * (1.0 - 0.9 * b.sail);
        let fast = if way.goes == Goes::Air && b.mood != Mood::Hangs {
            fast.max(way.cruise * 0.8)
        } else {
            fast
        };
        if b.mood == Mood::Hunts {
            b.to = prey;
        }
        if way.quirk == Quirk::Ambushes
            && let Some(l) = lamp.filter(|l| l.distance(b.mid()) < 3.5)
            && b.mood == Mood::Rests
        {
            // The one that sees looks at the light, and at whoever holds it:
            // a quick turn, and then for long none.
            let up = b.ups[CUTS / 2];
            let way = l - b.mid();
            let to = (way - up * way.dot(up)).normalize_or(b.ahead);
            let off = b.ahead.angle_between(to);
            b.gauge = if off > 0.55 {
                1.0
            } else if off < 0.05 {
                0.0
            } else {
                b.gauge
            };
            if b.gauge > 0.5 {
                let axis = b.ahead.cross(to).normalize_or(up);
                b.ahead =
                    (Quat::from_axis_angle(axis, off.min(7.0 * dt)) * b.ahead).normalize_or(to);
                let (mid, part) = (b.mid(), g.long / (CUTS - 1) as f32);
                let head = mid + b.ahead * 0.5 * g.long;
                b.spine = std::array::from_fn(|k| {
                    head - b.ahead * part * k as f32 + up * (b.spine[k] - mid).dot(up)
                });
            }
        }
        let head = b.spine[0];
        // Where rock and water meet it changes from the one to the other.
        if way.goes == Goes::Water {
            let level = self.hall.level;
            let (d, _) = self.hall.near(head);
            let was = b.ashore;
            if b.mood == Mood::Basks && !was {
                let near = b.to.is_some_and(|p| (p - head).with_y(0.0).length() < 1.7);
                b.ashore = near && d < 0.30 && head.y > level - 0.75;
            } else if was {
                b.ashore = b.mid().y > level - 0.12 || b.mood == Mood::Basks && d < 0.6;
            }
            if was != b.ashore {
                b.feet.clear();
            }
        }
        let swims = b.swims();
        let goes = if b.ashore { Goes::Rock } else { way.goes };
        let up = b.ups[0];
        let near_enough = match b.mood {
            Mood::Grazes => 0.20 + 0.45 * g.long,
            Mood::Nests => 0.5,
            Mood::Hangs => high * 0.2 + 0.30,
            Mood::Basks => {
                if b.ashore {
                    0.30
                } else {
                    0.0
                }
            }
            _ => 0.35 * g.long + 0.1,
        };
        let there =
            b.to.is_some_and(|p| p.distance(head) < near_enough + if swims { 0.0 } else { high });
        if there {
            match b.mood {
                Mood::Roams if way.quirk == Quirk::Ambushes || way.quirk == Quirk::Huddles => {
                    b.mood = Mood::Rests;
                    b.left = 6.0 + 8.0 * b.own;
                }
                Mood::Roams if way.quirk != Quirk::Commutes => b.to = None,
                _ => {}
            }
        }
        let fast = if there
            && matches!(
                b.mood,
                Mood::Grazes | Mood::Hangs | Mood::Roams | Mood::Nests | Mood::Basks
            )
            && !(way.goes == Goes::Air && b.mood != Mood::Hangs)
        {
            0.0
        } else {
            fast
        };
        // Where to: there, or on, with a wander in it.
        let own = b.own * 50.0 + self.time;
        let wander = 0.55 * (own * 0.43).sin() + 0.35 * (own * 0.97).sin();
        // What has no bones flies as flies do: straight on for a moment, and
        // then all at once another way. Bats swing round in bows.
        let darts = way.goes == Goes::Air && way.quirk == Quirk::Jams && b.mood != Mood::Hangs;
        let (wander, climbs) = if darts {
            let part = own / 0.62;
            let odd = |k: f32| ((part.floor() * 12.99 + k).sin() * 43_758.5).fract().abs();
            (2.4 * (odd(1.0) - 0.5), 0.9 * (odd(7.0) - 0.45))
        } else {
            (wander, 0.25 * (own * 1.3).sin())
        };
        let mut want = b.to.map_or(b.ahead, |p| (p - head).normalize_or(b.ahead));
        let side = up.cross(b.ahead);
        want += side * wander * if b.mood == Mood::Hunts { 0.1 } else { 0.55 };
        let probe = head + b.ahead * (0.35 * g.long + 0.25);
        let (d, off) = self.hall.near(probe);
        match goes {
            Goes::Water => {
                let room = 0.10 + 0.10 * g.long;
                // Rock it means to climb it does not shun.
                let shuns = if b.mood == Mood::Basks { 0.25 } else { 2.2 };
                want += off * shuns * smooth(room * 3.0, room, d);
                want.y -= 2.5
                    * smooth(
                        self.hall.level - 3.0 * room,
                        self.hall.level - room,
                        probe.y,
                    );
                want.y *= 0.7;
            }
            Goes::Air => {
                let room = if b.mood == Mood::Hangs {
                    0.05
                } else {
                    0.5 + g.long
                };
                want += off * 2.6 * smooth(room * 2.2, room * 0.7, d);
                want.y += 1.8 * smooth(self.hall.level + 1.2, self.hall.level + 0.3, probe.y);
                if b.mood != Mood::Hangs {
                    want.y -= 1.2 * smooth(4.0, 5.5, probe.y);
                    want.y += climbs;
                }
            }
            Goes::Roof => {
                want.y += 2.0 * smooth(-0.75, -0.35, off.y);
            }
            Goes::Floor | Goes::Rock => {
                // Into deep water it does not go; and one that cannot climb
                // not up a wall.
                let wet = smooth(
                    self.hall.level + 0.3 * high,
                    self.hall.level - 0.5 * high,
                    probe.y - high,
                );
                let wet = if b.ashore { 0.0 } else { wet };
                want += Vec3::new(1.0, 0.6, 0.0) * wet * 2.5;
                if way.goes == Goes::Floor {
                    let steep = smooth(0.80, 0.55, off.y);
                    want += Vec3::new(off.x, 0.0, off.z) * steep * 3.0;
                }
            }
        }
        let flat = if swims {
            want
        } else {
            want - up * want.dot(up)
        };
        let flat = flat.normalize_or(b.ahead);
        // It turns no faster than a body of its length can.
        let nimble = if g.trunk.round {
            5.0
        } else {
            0.9 + 1.6 * (b.speed + 0.15) / g.long
        };
        let nimble = nimble.min(if swims { 4.5 } else { 3.2 });
        let nimble = if darts { 9.0 } else { nimble };
        // In the water nothing holds it: it has to bend first, and comes round
        // as the bow draws it.
        let nimble = if swims && way.goes == Goes::Water {
            nimble.min(b.curve.abs() * 1.35 + 0.30)
        } else {
            nimble
        };
        let turns = b.ahead.angle_between(flat).min(nimble * dt);
        let axis = b.ahead.cross(flat).normalize_or(up);
        let before = b.ahead;
        if b.speed > 0.01 || g.trunk.round || swims {
            b.ahead = (Quat::from_axis_angle(axis, turns) * b.ahead).normalize_or(before);
        }
        let curve = before.cross(b.ahead).dot(up) / dt.max(1e-3);
        b.curve += (curve - b.curve) * (1.0 - (-4.0 * dt).exp());
        let fast = fast * mix(0.35, 1.0, smooth(1.6, 0.4, before.angle_between(flat)));
        let grips = if b.mood == Mood::Flees || b.mood == Mood::Hunts {
            7.0
        } else {
            3.0
        };
        b.speed += (fast - b.speed) * (1.0 - (-grips * dt).exp());
        let step = b.speed * dt;
        b.gone += step;
        b.spine[0] += b.ahead * step;
        // The beat of whatever drives it, faster the smaller it is.
        let beats = match way.goes {
            Goes::Air => {
                TAU * g.beats(self.pull).unwrap_or(4.0)
                    * if b.mood == Mood::Hangs { 0.0 } else { 1.0 }
            }
            _ => 1.2 + 9.0 * b.speed / g.long.max(0.3),
        };
        b.beat += beats * dt;
        let glides = way.goes == Goes::Air && way.quirk == Quirk::Calls && (own * 0.8).sin() > 0.55;
        let hard = if glides {
            0.15
        } else {
            smooth(0.0, 0.5, b.speed / way.cruise.max(0.02)).max(0.12)
        };
        b.waves.hard += (hard - b.waves.hard) * (1.0 - (-3.0 * dt).exp());
        b.waves.beat = b.beat;
        let soon = 1.0 - (-3.5 * dt).exp();
        let flees = smooth(way.cruise * 2.5, way.burst * 0.75, b.speed);
        b.waves.fast += (flees - b.waves.fast) * soon;
        // Lying on its rock it is never quite straight.
        let bow = if b.ashore && b.speed < 0.03 {
            1.5 * (b.own - 0.5)
        } else {
            (b.curve * 0.85).clamp(-1.0, 1.0)
        };
        b.waves.turn += (bow - b.waves.turn) * soon;
        b.waves.time = own;
        if way.quirk != Quirk::Angles {
            b.waves.strikes = (b.waves.strikes - dt * 2.5).max(0.0);
        }
        let chews = matches!(b.mood, Mood::Eats | Mood::Grazes) && b.speed < 0.1;
        let open = if chews {
            0.35 + 0.35 * (own * 7.0).sin()
        } else {
            0.0
        };
        b.jaw += (open - b.jaw) * (1.0 - (-6.0 * dt).exp());
        let shut = if b.mood == Mood::Hides { 1.0 } else { 0.0 };
        b.shut += (shut - b.shut) * (1.0 - (-5.0 * dt).exp());
        // On hot ground, or bored, it treads where it stands.
        if b.speed < 0.03 && way.goes == Goes::Floor && !b.feet.is_empty() {
            let often = if way.quirk == Quirk::Cools { 1.6 } else { 0.12 };
            if roll < often * dt {
                let k = (roll / (often * dt) * b.feet.len() as f32) as usize % b.feet.len();
                if b.feet.iter().all(|f| f.t >= 1.0) {
                    let f = &mut b.feet[k];
                    (f.from, f.to, f.t, f.long) = (f.at, f.at, 0.0, 0.35);
                }
            }
        }
    }

    /// Its spine follows its head, over whatever lies under it.
    fn lies(&mut self, n: usize, dt: f32) {
        let b = &mut self.bodies[n];
        if b.mood == Mood::Leaps {
            return;
        }
        let g = b.genes;
        let part = g.long / (CUTS - 1) as f32;
        let high = g.way.stands * g.long * mix(1.0, 0.45, b.shut);
        let hall = &self.hall;
        if g.trunk.round {
            // It stands over one spot, and has no behind.
            let mut mid = b.spine[0];
            let (d, up) = hall.near(mid);
            mid += up * (high - d);
            b.spine = [mid; CUTS];
            let soft = 1.0 - (-6.0 * dt).exp();
            let up = b.ups[0].lerp(up, soft).normalize_or(up);
            b.ups = [up; CUTS];
            b.ahead = (b.ahead - up * b.ahead.dot(up)).normalize_or(up.any_orthonormal_vector());
            return;
        }
        if b.mood == Mood::Hangs
            && b.speed < 0.25
            && b.to.is_some_and(|p| p.distance(b.spine[0]) < 1.0)
        {
            // By its feet, head down.
            let top = b.to.expect("just seen");
            let soft = 1.0 - (-5.0 * dt).exp();
            for k in 0..CUTS {
                let t = k as f32 / (CUTS - 1) as f32;
                let to = top - Vec3::Y * (0.10 + (1.0 - t)) * g.long;
                b.spine[k] = b.spine[k].lerp(to, soft);
            }
            b.ahead = Vec3::NEG_Y;
            let front = Vec3::new((b.own * 9.0).cos(), 0.0, (b.own * 9.0).sin());
            b.ups = b.ups.map(|u| u.lerp(front, soft).normalize_or(front));
            b.waves.folds += (1.0 - b.waves.folds) * soft;
            b.speed = 0.0;
            return;
        }
        b.waves.folds *= (-6.0 * dt).exp();
        for k in 1..CUTS {
            let to = b.spine[k - 1] + (b.spine[k] - b.spine[k - 1]).normalize_or(-b.ahead) * part;
            b.spine[k] = to;
        }
        // What is stiff straightens.
        let line = (b.spine[CUTS - 1] - b.spine[0]).normalize_or(-b.ahead);
        for k in 1..CUTS {
            let to = b.spine[0] + line * part * k as f32;
            b.spine[k] = b.spine[k].lerp(to, g.way.stiff * 0.7);
        }
        let soft = 1.0 - (-7.0 * dt).exp();
        if b.swims() {
            for k in 0..CUTS {
                let [_, _, side, _] = g.cut(k as f32 / (CUTS - 1) as f32);
                let room = side * g.long + 0.03;
                let (d, off) = hall.near(b.spine[k]);
                if d < room {
                    b.spine[k] += off * (room - d);
                }
                if g.way.goes == Goes::Water {
                    b.spine[k].y = b.spine[k].y.min(hall.level - 0.04);
                }
            }
            // One of them swims with its back down.
            let over = if g.way.quirk == Quirk::Upturned {
                -1.0
            } else {
                1.0
            };
            let rolls =
                b.ahead.cross(Vec3::Y).normalize_or_zero() * (b.curve * 0.22).clamp(-0.8, 0.8);
            let up = (Vec3::Y * over + rolls * over).normalize();
            b.ups = b.ups.map(|u| u.lerp(up, soft).normalize_or(up));
            return;
        }
        let mut offs = [(0.0, Vec3::Y); CUTS];
        for (k, o) in offs.iter_mut().enumerate() {
            *o = hall.near(b.spine[k]);
        }
        for k in 0..CUTS {
            // Not over every pebble, but with its neighbours.
            let (a, c) = (k.saturating_sub(1), (k + 1).min(CUTS - 1));
            let up = (offs[a].1 + offs[k].1 * 2.0 + offs[c].1).normalize_or(offs[k].1);
            b.spine[k] += up
                * (high - offs[k].0)
                * if dt > 0.09 {
                    1.0
                } else {
                    (1.0 - (-14.0 * dt).exp()).max(0.15)
                };
            // Those of the floor stand upright on a slope.
            let up = if g.way.goes == Goes::Floor {
                (up + Vec3::Y * 0.8).normalize_or(Vec3::Y)
            } else {
                up
            };
            b.ups[k] = b.ups[k].lerp(up, soft).normalize_or(up);
        }
        let up = b.ups[0];
        b.ahead = (b.ahead - up * b.ahead.dot(up)).normalize_or(up.any_orthonormal_vector());
    }

    /// Its feet: each stands until it is left behind.
    fn treads(&mut self, n: usize, dt: f32) {
        let (nodes, b) = (self.bodies[n].nodes(), &self.bodies[n]);
        let g = b.genes;
        if b.swims() || b.mood == Mood::Leaps {
            return;
        }
        let standing: Vec<usize> = (0..b.roots.len())
            .filter(|k| {
                let l = g.limbs[b.roots[*k].sort]
                    .as_ref()
                    .expect("a root is of a limb");
                matches!(l.sort, Sort::Walk | Sort::Stub)
            })
            .collect();
        let high = g.way.stands * g.long * mix(1.0, 0.45, b.shut);
        let moves = b.velocity();
        let homes: Vec<(Vec3, f32)> = standing
            .iter()
            .map(|k| {
                let r = &b.roots[*k];
                let l = g.limbs[r.sort].as_ref().expect("a root is of a limb");
                let (f, _, _) = rooted(&g, l, r);
                let mut at = home(&g, l, r);
                let node = if g.trunk.round {
                    b.stands()
                } else {
                    at.x -= 0.5 - f;
                    spine_at(&nodes, f)
                };
                let shut = mix(1.0, 0.45, b.shut);
                let p = node.put(Vec3::new(at.x * shut * g.long, -high, at.z * shut * g.long));
                (p, l.long * g.long)
            })
            .collect();
        let hall = &self.hall;
        let first = b.feet.len() != standing.len();
        let b = &mut self.bodies[n];
        if first {
            b.feet = homes
                .iter()
                .map(|(p, long)| {
                    let at = hall.settled(*p);
                    Foot {
                        at,
                        from: at,
                        to: at,
                        t: 1.0,
                        long: *long,
                    }
                })
                .collect();
            return;
        }
        let up = b.ups[CUTS / 2];
        for k in 0..standing.len() {
            let r = b.roots[standing[k]];
            let l = g.limbs[r.sort].as_ref().expect("a root is of a limb");
            let (home, long) = homes[k];
            let stride = g.way.stride * long;
            if b.feet[k].t < 1.0 {
                let f = &mut b.feet[k];
                f.t = (f.t + dt / f.long.max(0.04)).min(1.0);
                let t = smooth(0.0, 1.0, f.t);
                let lift =
                    (f.t * PI).sin() * (0.25 * stride + 0.12 * f.from.distance(f.to) + 0.02 * long);
                f.at = f.from.lerp(f.to, t) + up * lift;
                continue;
            }
            let late = b.feet[k].at.distance(home) / stride.max(1e-3);
            // Its neighbours and the one across stand while it steps.
            let free = (0..standing.len()).all(|j| {
                let o = b.roots[standing[j]];
                let by = o.which.abs_diff(r.which);
                let beside = if l.many > 4 || g.trunk.round {
                    (o.side == r.side && by == 1) || (o.side != r.side && by == 0)
                } else {
                    (turn_of(&g, &o, 0) - turn_of(&g, &r, 0)).abs() > 0.2
                };
                j == k || o.sort != r.sort || !beside || b.feet[j].t >= 1.0
            });
            if late > 1.0 && (free || late > 2.2) || late > 4.0 {
                let long = (0.45 * stride / b.speed.max(0.05)).clamp(0.07, 0.30);
                let ahead = (moves * long * 1.1).clamp_length_max(stride * 0.9);
                let to = hall.settled(home + ahead);
                let f = &mut b.feet[k];
                (f.from, f.to, f.t, f.long) = (f.at, to, 0.0, long);
            }
        }
    }

    /// A colony: where each of its members goes, and what colour it is.
    fn flocks(&mut self, n: usize, dt: f32) {
        let b = &self.bodies[n];
        let g = b.genes;
        if g.rare.swarm == 0 {
            return;
        }
        let nodes = b.nodes();
        let limbs = self.limbs(n, &nodes);
        let beside = self.beside(n);
        let b = &mut self.bodies[n];
        // Where it has been.
        let here = b.under();
        if b.trail.first().is_none_or(|p| p.distance(here.at) > 0.1) {
            b.trail.insert(0, here.at);
            b.trail.truncate(48);
        }
        let all = g.rare.swarm;
        let half = if b.other.is_some() { all * 3 / 5 } else { all };
        if let Some(o) = &mut b.other {
            // The second band has a mind of its own.
            let t = self.time * 0.31 + b.own * 20.0;
            let mut way = o.turn * Vec3::X + o.turn * Vec3::Z * 0.8 * t.sin() * dt;
            let (d, up) = self.hall.near(o.at + o.turn * Vec3::Y * 0.12);
            if o.at.y < self.hall.level + 0.1 {
                way += Vec3::new(1.0, 0.5, 0.0) * 3.0 * dt;
            }
            // And comes back to the first in the end.
            let home = here.at - o.at;
            let back = smooth(7.0, 3.0, b.left);
            way += home.normalize_or_zero() * back * 3.0 * dt;
            let fast = if home.length() < 0.3 && back > 0.5 {
                0.0
            } else {
                0.32
            };
            let fast = if b.band == Form::Ball { 0.12 } else { fast };
            let up = (o.turn * Vec3::Y).lerp(up, (6.0 * dt).min(1.0));
            let ahead = way - up * way.dot(up);
            let at = o.at + ahead.normalize_or_zero() * fast * dt + up * (0.12 - d);
            *o = Node::looking(at, ahead, up);
        }
        let legs: Vec<&[Vec3]> = limbs.iter().map(|c| &c.at[..]).collect();
        let trunk = |f: f32| g.trunk_at(f);
        let ground = Ground {
            size: b_size(&g),
            holds: g.rare.holds,
            here,
            spine: &nodes,
            legs: &legs,
            trunk: &trunk,
            time: self.time,
            gone: b.gone,
            trail: &b.trail,
        };
        let band = Ground {
            here: b.other.unwrap_or(here),
            trail: &[],
            ..ground
        };
        let (form, second) = (b.form, b.band);
        let hall = &self.hall;
        let size = g.rare.mote * g.long;
        let lies = |form: Form, node: Node| {
            if form == Form::Strider {
                // That one stands on its feet, and they are on the rock.
                return node;
            }
            if !form.lies() {
                // Its foot fits the ground, bump by bump; its top does not care.
                let up = here.turn * Vec3::Y;
                let high = (node.at - here.at).dot(up).max(0.0);
                let off = hall.near(node.at - up * high).0.clamp(-0.6, 0.6);
                let at = node.at - up * off * (-high / (14.0 * size)).exp();
                return Node { at, ..node };
            }
            let (d, up) = hall.near(node.at);
            // How far over the rock it was to be is kept.
            let over = (node.at - here.at)
                .dot(here.turn * Vec3::Y)
                .clamp(0.0, 2.5 * size);
            let over = if form == Form::Serpent {
                d.clamp(0.0, 2.5 * size)
            } else {
                over
            };
            Node::looking(node.at + up * (over - d), node.turn * Vec3::X, up)
        };
        let runs = matches!(b.mood, Mood::Eats | Mood::Nests);
        let fast = 0.34 + 1.4 * b.speed + if runs { 0.9 } else { 0.0 };
        // Home: into the holes, as many as each takes.
        let nested = b.mood == Mood::Nests && b.to.is_some_and(|p| p.distance(b.mid()) < 2.2);
        let mut holes: Vec<super::hall::Pore> = Vec::new();
        if let Some(nest) = self.hall.nest.as_ref().filter(|_| nested) {
            for p in &nest.pores {
                holes.extend(std::iter::repeat_n(*p, p.takes(size)));
            }
        }
        // Out of the hollow, all over its walls.
        let den = self.hall.nest.as_ref().and_then(super::hall::Nest::den);
        let bursts = den.filter(|_| b.gauge > 11.0 && b.form == Form::Apart);
        let mut colony = std::mem::take(&mut b.colony);
        let are: Vec<Vec3> = if nested {
            colony.at.iter().map(|m| m.at).collect()
        } else {
            Vec::new()
        };
        let scouts = std::mem::take(&mut b.scouts);
        colony.goes(
            |k| {
                if let Some(s) = scouts.out.len().checked_sub(all - k) {
                    scouts.out[s].at
                } else if let Some(den) = bursts {
                    let t = self.time * 0.25 + k as f32 * 1.7;
                    let y = (k as f32 * 0.618).fract() * 1.8 - 0.9;
                    let a = k as f32 * 2.399 + 0.6 * t.sin();
                    let way = Vec3::new(a.cos(), y, a.sin()).normalize();
                    let at = hall.hit(den, way).unwrap_or(den);
                    let up = hall.near(at).1;
                    Node::looking(at + up * 0.4 * size, up.cross(way + Vec3::Y * 0.1), up)
                } else if nested && !holes.is_empty() {
                    // Over the rock to its rim, and then head first down it.
                    // Behind it are ways enough for all of them.
                    let hole = holes[k % holes.len()];
                    let off = are.get(k).map_or(Vec3::ZERO, |p| *p - hole.at);
                    let aside = off - hole.up * off.dot(hole.up);
                    if aside.length() > hole.half.max(size) {
                        let rim = hole.at + hole.up * 0.4 * size;
                        Node::looking(rim, -aside, hole.up)
                    } else {
                        let deep = (2.5 + (k / holes.len()) as f32) * size;
                        let out = aside.normalize_or(hole.up.any_orthonormal_vector());
                        Node::looking(hole.at - hole.up * deep, -hole.up, out)
                    }
                } else if k < half {
                    lies(form, place(form, k, half, &ground))
                } else {
                    lies(second, place(second, k - half, all - half, &band))
                }
            },
            all,
            fast,
            (hall, size),
            dt,
        );
        // Along the rock, and not through the air.
        if nested || bursts.is_some() || form == Form::Apart && b.other.is_none() {
            colony.clings(hall, 0.4 * size, dt);
        }
        // And over whoever is in its way or in its grip, not through it.
        for (o, nodes) in &beside {
            for m in &mut colony.at {
                if let Some(to) = touch::clears(o, nodes, m.at, 0.4 * size) {
                    m.at = to;
                }
            }
        }
        b.colony = colony;
        b.scouts = scouts;
        // It takes on the colour of what it lies on, slowly; when it goes,
        // it loses it.
        let rock = self.hall.looks(here.at);
        b.rock = if b.rock == Vec3::ZERO {
            rock
        } else {
            b.rock.lerp(rock, 0.4 * dt)
        };
        let to = match b.form {
            Form::Stone => 1.0,
            Form::Carpet | Form::Bridge | Form::Tower | Form::Ball => 0.70,
            _ => 0.35,
        };
        b.cloak += (to - b.cloak) * (1.0 - (-0.45 * dt).exp());
    }

    /// Nobody goes through anybody: the heavier gives way less.
    fn parts(&mut self) {
        let there = |b: &Body| b.mood != Mood::Gone && b.genes.rare.swarm == 0;
        let mut balls: Vec<_> = (self.bodies.iter())
            .map(|b| there(b).then(|| touch::balls(&b.genes, &b.nodes())))
            .collect();
        let masses: Vec<f32> = self.bodies.iter().map(|b| b.genes.mass()).collect();
        for a in 0..self.bodies.len() {
            for b in a + 1..self.bodies.len() {
                let (Some(own), Some(his)) = (balls[a], balls[b]) else {
                    continue;
                };
                let (p, q) = (&self.bodies[a], &self.bodies[b]);
                // One that bites the other has its mouth there.
                let bare = [p.whom == Some(b), q.whom == Some(a)];
                let (ga, gb) = (&p.genes, &q.genes);
                let reach = 0.75 * (ga.long + gb.long) + ga.rare.horns.max(gb.rare.horns);
                if p.mid().distance(q.mid()) > reach {
                    continue;
                }
                let flat = (!p.swims() && !q.swims()).then(|| p.ups[CUTS / 2]);
                // Half of it is given way to at once: the rest in the next
                // moment.
                let Some((push, f, h)) = touch::press(&own, &his, bare, flat) else {
                    continue;
                };
                let share = masses[b] / (masses[a] + masses[b]);
                for (n, by, f) in [
                    (a, push * share * 0.5, f),
                    (b, push * (share - 1.0) * 0.5, h),
                ] {
                    if self.bodies[n].genes.way.goes == Goes::Roof {
                        continue;
                    }
                    // It bends away where it is touched, and all of it follows.
                    let much = |g: f32| mix(1.0, 0.45, ((g - f).abs() * 1.6).min(1.0));
                    for (k, p) in self.bodies[n].spine.iter_mut().enumerate() {
                        *p += by * much(k as f32 / (CUTS - 1) as f32);
                    }
                    if let Some(all) = &mut balls[n] {
                        for (k, p) in all.iter_mut().enumerate() {
                            p.0 += by * much(if k == 5 { 0.0 } else { k as f32 * 0.25 });
                        }
                    }
                }
            }
        }
    }

    /// Nor does anybody walk through what stands there.
    fn rounds(&mut self) {
        for b in &mut self.bodies {
            if b.mood == Mood::Gone || b.genes.rare.swarm > 0 || b.genes.way.goes == Goes::Roof {
                continue;
            }
            let mid = b.mid();
            let near = |c: &&super::hall::Cap| {
                c.at.distance(mid) < 0.8 * b.genes.long + b.genes.rare.horns + c.high
            };
            let near: Vec<_> = self.hall.caps.iter().filter(near).collect();
            if near.is_empty() {
                continue;
            }
            let mut push = Vec3::ZERO;
            for (at, half) in touch::balls(&b.genes, &b.nodes()) {
                for c in &near {
                    let (off, out) = c.off(at);
                    if half - off > push.length() {
                        push = out * (half - off);
                    }
                }
            }
            b.spine.iter_mut().for_each(|p| *p += push * 0.3);
        }
    }

    /// Where one is in the way of light: its trunk as balls, and then its feet
    /// on the ground, each with how wide it is.
    pub fn solids(&self, n: usize) -> Vec<[f32; 4]> {
        let b = &self.bodies[n];
        if b.mood == Mood::Gone || b.genes.rare.swarm > 0 {
            return Vec::new();
        }
        let all = touch::balls(&b.genes, &b.nodes());
        let feet = b.feet.iter().filter(|f| f.t >= 1.0);
        let feet = feet.map(|f| (f.at, 0.055 * b.genes.long.sqrt()));
        let all = all.into_iter().chain(feet);
        all.map(|(at, half)| at.extend(half).to_array()).collect()
    }

    /// How far a place is from whatever is solid: rock, mushrooms, and all
    /// bodies but one.
    pub fn off(&self, p: Vec3, but: Option<usize>) -> f32 {
        let caps = self.hall.caps.iter().map(|c| c.off(p).0);
        let bodies = (self.bodies.iter().enumerate())
            .filter(|(n, b)| Some(*n) != but && b.mood != Mood::Gone)
            .filter(|(_, b)| b.genes.rare.swarm == 0 && b.mid().distance(p) < 2.0 * b.genes.long)
            .flat_map(|(_, b)| touch::balls(&b.genes, &b.nodes()))
            .map(|(at, half)| at.distance(p) - half);
        caps.chain(bodies).fold(self.hall.off(p), f32::min)
    }

    /// Who else is close enough for a part of one to be in the way.
    fn beside(&self, n: usize) -> Vec<(Genes, [Node; CUTS])> {
        let b = &self.bodies[n];
        let reach = |g: &Genes| {
            let limbs = g.limbs().map(|(_, l)| l.long).fold(0.0, f32::max);
            (0.5 + limbs) * g.long
        };
        let own = if b.genes.rare.swarm > 0 {
            2.5
        } else {
            reach(&b.genes)
        };
        (self.bodies.iter().enumerate())
            .filter(|(k, o)| *k != n && o.mood != Mood::Gone && o.genes.rare.swarm == 0)
            .filter(|(_, o)| o.mid().distance(b.mid()) < own + 0.6 * o.genes.long)
            .map(|(_, o)| (o.genes, o.nodes()))
            .collect()
    }

    fn limbs(&self, n: usize, nodes: &[Node; CUTS]) -> Vec<Chain> {
        let b = &self.bodies[n];
        let g = &b.genes;
        let mut foot = 0;
        b.roots
            .iter()
            .map(|r| {
                let l = g.limbs[r.sort].as_ref().expect("a root is of a limb");
                let (f, at, out) = rooted(g, l, r);
                let node = spine_at(nodes, f);
                let stands = matches!(l.sort, Sort::Walk | Sort::Stub);
                if !stands || b.feet.is_empty() || b.swims() || b.mood == Mood::Leaps {
                    let aims = b.aims.filter(|_| match l.sort {
                        Sort::Trunk | Sort::Grasp => true,
                        // One whip feels, the other sweeps.
                        Sort::Whip => (r.side > 0.0) == ((b.waves.time * 0.27).sin() > 0.0),
                        _ => false,
                    });
                    let mut c = waved(g, l, r, nodes, &b.waves, aims);
                    if l.sort == Sort::Whip || l.sort == Sort::Gill {
                        // Feelers lie on the rock, and not in it.
                        for p in &mut c.at[2..] {
                            let d = self.hall.off(*p);
                            if d < 0.02 {
                                *p += self.hall.near(*p).1 * (0.02 - d);
                            }
                        }
                    }
                    if b.shut > 0.01 {
                        let root = c.at[0];
                        c.at.iter_mut()
                            .for_each(|p| *p = root + (*p - root) * (1.0 - 0.75 * b.shut));
                    }
                    return c;
                }
                let to = b.feet[foot].at;
                foot += 1;
                let root = node.put(at * g.long);
                let up = if g.trunk.round {
                    b.ups[0]
                } else {
                    node.turn * Vec3::Y
                };
                if l.sort == Sort::Walk {
                    leg(root, to, node.turn * out, up, l, g.long)
                } else {
                    Chain {
                        up,
                        ..soft(root, node.turn * out, to, Vec3::ZERO, l.long * g.long)
                    }
                }
            })
            .collect()
    }

    /// Where all of a colony are.
    pub fn colony(&self, n: usize) -> &Colony {
        &self.bodies[n].colony
    }

    /// How one is held now.
    pub fn held(&self, n: usize) -> Pose {
        let b = &self.bodies[n];
        let spine = b.nodes();
        let mut limbs = self.limbs(n, &spine);
        if b.mood != Mood::Hangs && b.genes.way.quirk == Quirk::Picks {
            limbs.iter_mut().for_each(|c| {
                let d = self.hall.off(c.at[6]);
                if d < 0.0 {
                    c.at[6] += b.ups[0] * -d;
                }
            });
        }
        // No limb goes through its own trunk, nor through another's.
        let g = &b.genes;
        let beside = self.beside(n);
        for (r, c) in b.roots.iter().zip(&mut limbs) {
            let l = g.limbs[r.sort].as_ref().expect("a root is of a limb");
            let room = 0.6 * l.thick[1] * g.long;
            if matches!(l.sort, Sort::Walk | Sort::Grasp | Sort::Whip | Sort::Trunk) {
                touch::round(g, &spine, &mut c.at, 2, room);
            }
            if l.sort != Sort::Thread {
                for (o, nodes) in &beside {
                    touch::round(o, nodes, &mut c.at, 1, room);
                }
            }
        }
        let mut legs: Vec<(f32, f32, &mut [Vec3; JOINTS])> = (b.roots.iter().zip(&mut limbs))
            .filter_map(|(r, c)| {
                let l = g.limbs[r.sort].as_ref().filter(|l| l.sort == Sort::Walk)?;
                Some((l.thick[0] * g.long, l.thick[1] * g.long, &mut c.at))
            })
            .collect();
        touch::legs(g, &spine, &beside, &mut legs, |p| self.hall.near(p));
        let eats = b.genes.head.mouth == Mouth::Rasp;
        Pose {
            spine,
            limbs,
            jaw: b.jaw.max(if eats { 0.4 } else { 0.0 }),
            breath: (b.waves.time * if b.speed > 0.3 { 4.0 } else { 1.4 }).sin(),
            sail: b.sail,
            motes: Vec::new(),
        }
    }
}

impl Body {
    /// Off to its wall, and into the holes.
    pub(super) fn goes_home(&mut self, nest: Vec3, left: f32) {
        self.mood = Mood::Nests;
        self.form = if Form::Serpent.can(self.genes.rare.swarm, self.genes.rare.holds) {
            Form::Serpent
        } else {
            Form::Apart
        };
        self.other = None;
        self.whom = None;
        self.to = Some(nest);
        self.left = left;
    }

    /// Of each of its limbs, whether it stands on it now.
    pub fn legs(&self) -> impl Iterator<Item = bool> {
        let up = self.feet.is_empty();
        let mut foot = 0;
        self.roots.iter().map(move |r| {
            let l = self.genes.limbs[r.sort].as_ref();
            let walks = l.is_some_and(|l| matches!(l.sort, Sort::Walk | Sort::Stub));
            if !walks || up {
                return false;
            }
            foot += 1;
            self.feet[foot - 1].t >= 1.0
        })
    }

    pub fn mid(&self) -> Vec3 {
        self.spine[CUTS / 2]
    }

    /// Which way it leaps, and how fast.
    pub fn leaps_to(&self) -> Vec3 {
        self.falls
    }

    /// Whether water or air bears it now.
    fn swims(&self) -> bool {
        afloat(&self.genes) && !self.ashore
    }

    fn velocity(&self) -> Vec3 {
        self.ahead * self.speed
    }

    /// The rock under its middle.
    fn under(&self) -> Node {
        let mid = CUTS / 2;
        let up = self.ups[mid];
        let high = self.genes.way.stands * self.genes.long;
        Node::looking(self.spine[mid] - up * high, self.ahead, up)
    }

    /// Of one without a front: up is up, and its face is no matter.
    fn stands(&self) -> Node {
        let up = self.ups[0];
        let face = Quat::from_axis_angle(Vec3::Y, self.own * TAU) * Vec3::X;
        Node::looking(
            self.spine[0],
            Quat::from_rotation_arc(Vec3::Y, up) * face,
            up,
        )
    }

    fn node(&self, k: usize) -> Node {
        let ahead = self.spine[k.saturating_sub(1)] - self.spine[(k + 1).min(CUTS - 1)];
        Node::looking(self.spine[k], ahead.normalize_or(self.ahead), self.ups[k])
    }

    pub fn nodes(&self) -> [Node; CUTS] {
        if self.genes.trunk.round {
            let stands = self.stands();
            let up = stands.turn * Vec3::Y;
            let face = stands.turn * Vec3::NEG_X;
            return std::array::from_fn(|k| {
                let y = 0.5 - k as f32 / (CUTS - 1) as f32;
                Node::looking(stands.at + up * y * self.genes.long, up, face)
            });
        }
        let lift =
            |k: usize| self.genes.trunk.cuts[k][3] * self.genes.long * (1.0 - self.waves.folds);
        let mut nodes: [Node; CUTS] = std::array::from_fn(|k| {
            let mut n = self.node(k);
            n.at += self.ups[k] * lift(k);
            if self.genes.way.goes == Goes::Air {
                // Each stroke down throws it up a little, its head less.
                let beat = (self.waves.beat - 1.3).sin() * self.waves.hard;
                let much = 0.035 + 0.035 * k as f32 / (CUTS - 1) as f32;
                n.at += self.ups[k] * beat * much * self.genes.long;
            }
            n
        });
        if self.genes.way.goes == Goes::Water && self.genes.trunk.rings < 1.0 {
            // Its spine goes where its head went, and swings about that; on
            // the rock less, and only while it walks.
            let much = if self.ashore {
                0.45 * (self.speed / self.genes.way.cruise).min(1.0)
            } else {
                1.0
            };
            let at: [Vec3; CUTS] = std::array::from_fn(|k| {
                let f = k as f32 / (CUTS - 1) as f32;
                let aside = sways(f, &self.waves, much) * self.genes.long;
                nodes[k].at + nodes[k].turn * Vec3::Z * aside
            });
            for (k, n) in nodes.iter_mut().enumerate() {
                let ahead = at[k.saturating_sub(1)] - at[(k + 1).min(CUTS - 1)];
                *n = Node::looking(at[k], ahead.normalize_or(self.ahead), self.ups[k]);
            }
        }
        nodes
    }
}
