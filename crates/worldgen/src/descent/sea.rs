//! Selection under the sea, on bodies the engine can grow.
//!
//! The same frame as `evolve`, seen through the sea. There a strip of land
//! runs from wet to dry; here one runs from a warm shore over the edge of
//! the shelf, across the deep floor and its vents, and up to a cold shore.
//! On land everything turns on light and water. Under the sea light is gone
//! after a hundred metres, food comes from above as a thin rain, and most
//! that stands still is an animal, which can be eaten. So here:
//!
//! - Two founders: a crust of weed and a crust of sponge.
//! - Seven ways to live, `dwellers::Way`: by light; by light and by catching,
//!   with guests in the flesh; by straining; on mud; by grazing; by
//!   hunting; and on what vents give off.
//! - What is eaten answers: with lime and spines, with stings, with light
//!   of its own that calls for help. What eats answers back. Both cost.
//! - Inventions come in an order, as on land: polyps before colonies, a
//!   front and a back before shells, a shell before one that floats.
//!
//! **The pace.** Nothing here leaps. There are three paces, and each is
//! slower than the one before:
//!
//! 1. *A line slides.* Each step a kind is tried against a variant of
//!    itself that differs by a few parts in a hundred: a little taller, a
//!    little more armoured, at home a little deeper. The variant is judged
//!    where the kind lives, by what it would earn there. If it earns more it
//!    may take its parent's place, the more surely the more it gains; if it
//!    earns the same it seldom does; if less, never. Counts change by one.
//! 2. *A line parts in two.* Now and then the part of a kind that lives at
//!    one end of its range goes its own way. Both halves slide on, each
//!    under the conditions of its own place.
//! 3. *Something new.* Very seldom a parting line carries an invention, or
//!    takes a body of the build next to its own. It keeps its size, its
//!    colours and its home, and what is new starts slight: a first shell is
//!    thin, first stings are few. What rebuilds the whole body comes only to
//!    small bodies.
//!
//! The sources are in `docs/research/sea.md` and
//! `docs/research/aquatic-life.md`. Besides:
//!
//! - **Measures change by shares,** and together: what grows larger grows
//!   coarser.
//! - **There are bounds.** They are read from the living: a body of some
//!   form can go somewhat beyond the smallest and largest of its form in
//!   `dwellers.rs`, a surface as far as `skins::Bounds`. They are soft. The
//!   nearer to one, the smaller the steps towards it, and what is
//!   extreme costs something.
//! - **A place leaves its mark.** In dim water the cups of corals get smaller
//!   and stand further apart; where there are hunters, ribs and spines rise.
//! - **Light of one's own** can come up in any line of animals. It costs,
//!   so it is kept only where it pays: as a lure in the deep, as an alarm
//!   where there are hunters in the dark.
//!
//! **The climate** is the world's (`sea::heat::Ages`): hot ages and cold
//! ones, and within a cold one the ice ages, which a step of the lab is as
//! long as and so meets as their mean. The cold shore changes more than the
//! warm one. While ice lies on the land the sea stands lower, and the shelf
//! falls dry.
//!
//! Nothing in the world uses this. It runs until stopped.

use super::{Dice, capital, root, syllable};
use crate::biome::Cover;
use crate::sea::dwellers::{DWELLERS, Dweller, Form, Glow, Size, Way};
use crate::sea::heat::Ages;
use crate::sea::medusa::{self, Plan};
use crate::sea::skins::{Skin, Traits};
use crate::sea::{cloudy, daylight, warmth};
use crate::seed::mix;

/// Sites along the strip.
pub const SITES: usize = 48;
/// Million years a step.
pub const STEP: f64 = 0.1;
/// Where the floor is hot, and where it seeps.
const VENTS: [usize; 3] = [23, 24, 31];
const MOST_WEEDS: usize = 34;
const MOST_ANIMALS: usize = 76;

/// The most a measure changes from a kind to its variant, as a share.
pub const SLIDE: f32 = 0.06;
/// A variant that earns this much more a step than its parent takes its
/// place every other time; one that earns less of a gain, more seldom.
const SURE: f32 = 0.004;
/// How often a kind that earns the same takes its parent's place.
const BY_CHANCE: f32 = 0.1;
/// How much seldomer an invention comes than its own chance says, and how
/// often a parting line takes the build next to its own.
const RARE: f32 = 0.04;
const NEXT_BUILD: f32 = 0.03;
/// Steps a parted line is left alone before it can be counted as one with
/// another again.
const TRIED: f64 = 2.0;

/// What a line has invented.
pub mod invented {
    pub const HOLDFAST: u32 = 1;
    pub const BLADDER: u32 = 1 << 1;
    pub const ROOTS: u32 = 1 << 2;
    pub const CANALS: u32 = 1 << 3;
    pub const GLASS: u32 = 1 << 4;
    pub const COMBS: u32 = 1 << 5;
    pub const POLYP: u32 = 1 << 6;
    pub const COLONY: u32 = 1 << 7;
    pub const LIME: u32 = 1 << 8;
    pub const HORN: u32 = 1 << 9;
    pub const GUESTS: u32 = 1 << 10;
    pub const BELL: u32 = 1 << 11;
    pub const FRONT: u32 = 1 << 12;
    pub const TUBE: u32 = 1 << 13;
    pub const SHELL: u32 = 1 << 14;
    pub const COIL: u32 = 1 << 15;
    pub const FIVES: u32 = 1 << 16;
    pub const LEGS: u32 = 1 << 17;
    pub const MICROBES: u32 = 1 << 18;
    pub const GLOW: u32 = 1 << 19;

    /// The bit, its name, what it needs first, whether it is a weed's, and
    /// the chance that a child which could invent it does.
    pub const ALL: [(u32, &str, u32, bool, f32); 20] = [
        (HOLDFAST, "a holdfast and blades", 0, true, 0.20),
        (BLADDER, "bladders of gas", HOLDFAST, true, 0.08),
        (ROOTS, "roots in sand", HOLDFAST, true, 0.06),
        (CANALS, "canals through the body", 0, false, 0.16),
        (GLASS, "a skeleton of glass", CANALS, false, 0.05),
        (COMBS, "combs that beat", 0, false, 0.03),
        (POLYP, "polyps that sting", 0, false, 0.12),
        (COLONY, "colonies", POLYP, false, 0.12),
        (LIME, "a skeleton of lime", COLONY, false, 0.12),
        (HORN, "a skeleton of horn", COLONY, false, 0.10),
        (GUESTS, "algae in the flesh", POLYP, false, 0.05),
        (BELL, "a bell to swim with", POLYP, false, 0.07),
        (FRONT, "a front and a back", 0, false, 0.07),
        (TUBE, "tubes to hide in", FRONT, false, 0.08),
        (SHELL, "a shell of two valves", FRONT, false, 0.08),
        (COIL, "a coiled shell that floats", SHELL, false, 0.05),
        (FIVES, "a body on fives", FRONT, false, 0.08),
        (LEGS, "legs of water", FIVES, false, 0.05),
        (MICROBES, "microbes that feed it", FRONT, false, 0.12),
        // Drawn apart: see `Sea::child`.
        (GLOW, "light of its own", 0, false, 0.0),
    ];
}
use invented::*;

/// A kind of the lab.
#[derive(Clone, Debug)]
pub struct Creature {
    pub name: String,
    /// As the grower takes it. Its `name` is empty and `after` says after
    /// which living kind its form first was.
    pub body: Dweller,
    pub weed: bool,
    pub has: u32,
    pub gained: u32,
    pub generation: u32,
    pub since: f64,
    /// Degrees it is at home in, and the depth, as a natural logarithm.
    pub warm: f32,
    pub deep: f32,
    /// How armoured it is, and how armed, from 0 to 1.
    pub guard: f32,
    pub sting: f32,
    /// How many times its surface has turned into another.
    pub turns: u32,
}

#[derive(Clone, Debug)]
pub struct Being {
    pub id: u32,
    pub parent: u32,
    pub c: Creature,
    pub a: Vec<f32>,
    pub total: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strike {
    /// Dust: weeks to years without light, then cold.
    Impact,
    /// The sea warms: corals lose the algae in their flesh.
    Bleaching,
    IceAge,
    /// The deep runs out of air.
    DeadWater,
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub at: f64,
    pub weeds: usize,
    pub animals: usize,
    /// Share of the animals that give light.
    pub glowing: f32,
    /// How armoured the animals are, by the ground they hold.
    pub guard: f32,
    /// Share of the ground held by what builds with lime.
    pub reef: f32,
    pub largest: f32,
}

pub struct Sea {
    pub clock: f64,
    pub alive: Vec<Being>,
    pub log: Vec<(f64, String)>,
    pub readings: Vec<Reading>,
    pub by_chance: bool,
    pub ever: u32,
    /// What was invented first: the invention, when, and by the how
    /// manieth form of its line.
    pub firsts: Vec<(u32, f64, u32)>,
    /// The world's ages of warmth and cold, and what they make of this
    /// step: degrees about the middle, and metres the sea stands lower.
    pub ages: Ages,
    pub age: f32,
    pub level: f32,
    icy: bool,
    mud: Vec<f32>,
    heat: f32,
    dark: f32,
    stale: f32,
    dice: Dice,
    steps: u64,
}

/// What a site offers in a step, the same for all that live there.
struct Site {
    floor: f32,
    /// How much of its room the shelf has left, and how much of the sea is
    /// under ice.
    room: f32,
    ice: f32,
    drifting: f32,
    cloud: f32,
    falls: f32,
    mud: f32,
    graze: f32,
    prey: f32,
    grazers: f32,
    hunters: f32,
    on: [f32; 8],
}

/// From 0 to 1 as `t` goes from 0 to 1, without a corner. Nothing that a
/// kind earns turns on a border: small steps find every border and stop
/// just beyond it.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Builds that lie next to each other: one can become the other without
/// anything between.
fn akin(a: Form, b: Form) -> bool {
    use Form::*;
    const NEXT: [(Form, Form); 38] = [
        // Weeds: a crust lifts into a bush or a blade; a blade gets a
        // stem, a stem floats.
        (Lumps, Weed),
        (Lumps, Blade),
        (Lumps, Leafy),
        (Weed, Blade),
        (Weed, Grass),
        (Blade, Grass),
        (Blade, Palm),
        (Palm, Kelp),
        (Weed, Kelp),
        // Sponges: a crust rises into pipes and cups.
        (Lumps, Pipes),
        (Lumps, Vase),
        (Pipes, Vase),
        (Vase, Palm),
        (Pipes, Whip),
        // Polyps: one alone, then many as a mound, and the mound's shapes.
        (Anemone, Plumes),
        (Anemone, Dome),
        (Anemone, Pipes),
        (Anemone, Pen),
        (Anemone, Jelly),
        (Dome, Table),
        (Dome, Pillar),
        (Dome, Leafy),
        (Dome, Disc),
        (Pillar, Branch),
        (Branch, Table),
        (Leafy, Table),
        (Branch, Fan),
        (Fan, Whip),
        (Fan, Weed),
        (Whip, Pen),
        // Those with a front and a back.
        (Cucumber, Plumes),
        (Clam, Shells),
        (Clam, Nautilus),
        (Cucumber, Star),
        (Cucumber, Urchin),
        (Star, Urchin),
        (Star, Lily),
        (Urchin, Disc),
    ];
    a == b
        || (a == Cucumber && b == SeaPig)
        || (a == SeaPig && b == Cucumber)
        || NEXT
            .iter()
            .any(|(p, q)| (*p, *q) == (a, b) || (*q, *p) == (a, b))
}

/// Metres down at a site: shelf, slope, deep floor, slope, shelf.
pub fn depth(x: usize) -> f32 {
    let x = x as f32;
    let far = (x.min((SITES - 1) as f32 - x)) / 23.0;
    // To 45 m over the first half, then down fast.
    1.2 * libm::expf(far * 3.6 + 4.6 * (far - 0.45).max(0.0) / 0.55)
}

/// Degrees of the air above a site.
fn air(x: usize) -> f32 {
    28.5 - 23.0 * x as f32 / (SITES - 1) as f32
}

/// How much drifts in the water above it: little in warm open water, much
/// on cold coasts.
fn food(x: usize) -> f32 {
    let shore = 1.0 - (x.min(SITES - 1 - x) as f32 / 23.0);
    0.22 + 0.30 * x as f32 / (SITES - 1) as f32 + 0.35 * shore * shore
}

/// The forms a line can take, with what it has invented.
fn forms(has: u32, weed: bool) -> Vec<Form> {
    let got = |bits: u32| has & bits == bits;
    let mut can = vec![Form::Lumps];
    if weed {
        if got(HOLDFAST) {
            can.extend([Form::Weed, Form::Blade, Form::Leafy, Form::Palm]);
        }
        if got(BLADDER) {
            can.extend([Form::Kelp, Form::Palm]);
        }
        if got(ROOTS) {
            can.extend([Form::Grass, Form::Grass]);
        }
        return can;
    }
    if got(FRONT) {
        // It is no crust any more.
        can = vec![Form::Cucumber];
        if got(TUBE) {
            can.extend([Form::Plumes, Form::Plumes]);
        }
        if got(SHELL) {
            can = vec![Form::Clam, Form::Clam, Form::Shells];
        }
        if got(COIL) {
            can = vec![Form::Nautilus, Form::Nautilus, Form::Clam];
        }
        if got(FIVES) {
            can = vec![
                Form::Star,
                Form::Urchin,
                Form::Lily,
                Form::Cucumber,
                Form::Disc,
            ];
        }
        if got(LEGS) {
            can.extend([Form::SeaPig, Form::SeaPig]);
        }
        return can;
    }
    if got(POLYP) {
        can = vec![Form::Anemone, Form::Plumes];
        if got(COLONY) {
            can.extend([Form::Dome, Form::Table, Form::Pipes]);
        }
        if got(LIME) {
            can.extend([
                Form::Branch,
                Form::Pillar,
                Form::Leafy,
                Form::Disc,
                Form::Dome,
            ]);
        }
        if got(HORN) {
            can.extend([Form::Fan, Form::Whip, Form::Pen, Form::Weed]);
        }
        if got(BELL) {
            can.extend([Form::Jelly; 7]);
        }
        return can;
    }
    if got(CANALS) {
        can.extend([Form::Pipes, Form::Vase]);
    }
    if got(GLASS) {
        can.extend([Form::Vase, Form::Palm, Form::Whip]);
    }
    if got(COMBS) {
        can = vec![Form::Jelly];
    }
    can
}

/// The ways something of a form can live.
fn ways(has: u32, form: Form, weed: bool) -> Vec<Way> {
    if weed {
        return vec![Way::Light];
    }
    let mut can = match form {
        Form::Cucumber => vec![Way::Mud, Way::Strain],
        Form::SeaPig => vec![Way::Mud],
        Form::Star => vec![Way::Hunt, Way::Graze, Way::Strain],
        Form::Urchin => vec![Way::Graze, Way::Mud],
        Form::Disc if has & FIVES != 0 => vec![Way::Mud],
        Form::Nautilus => vec![Way::Hunt],
        Form::Anemone => vec![Way::Hunt, Way::Strain],
        Form::Jelly if has & COMBS != 0 => vec![Way::Hunt],
        Form::Jelly => vec![Way::Hunt, Way::Strain],
        _ => vec![Way::Strain],
    };
    if has & GUESTS != 0 {
        can.push(Way::Garden);
    }
    if has & MICROBES != 0 && matches!(form, Form::Clam | Form::Shells | Form::Plumes) {
        can.push(Way::Vent);
    }
    can
}

/// Living kinds of a form that a line could be after.
fn models(form: Form, has: u32, weed: bool) -> Vec<&'static Dweller> {
    DWELLERS
        .iter()
        .filter(|d| d.form == form && (d.way == Way::Light) == weed)
        .filter(|d| {
            let glass = d.skin == Skin::Glass || d.frill == Skin::Glass;
            !glass || has & GLASS != 0
        })
        .filter(|d| match d.medusa.map(|m| m.plan) {
            None => true,
            Some(Plan::Comb) => has & COMBS != 0,
            Some(Plan::Chain | Plan::Float | Plan::Sailor) => {
                has & (BELL | COLONY) == BELL | COLONY
            }
            Some(_) => has & BELL != 0,
        })
        .collect()
}

/// The least and most that living kinds of a form have, of what is asked,
/// and somewhat beyond.
fn bounds(form: Form, weed: bool, of: impl Fn(&Dweller) -> f32) -> (f32, f32) {
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for d in DWELLERS
        .iter()
        .filter(|d| d.form == form && (d.way == Way::Light) == weed)
    {
        low = low.min(of(d));
        high = high.max(of(d));
    }
    if low > high {
        (1.0, 1.0)
    } else {
        (low * 0.6, high * 1.5)
    }
}

/// Where `v` lies between its bounds, by shares: -1 at the lower one, 1 at
/// the upper.
fn stretch(v: f32, (low, high): (f32, f32)) -> f32 {
    if high <= low * 1.001 || low <= 0.0 {
        return 0.0;
    }
    (2.0 * (v / low).max(1e-6).ln() / (high / low).ln() - 1.0).clamp(-1.0, 1.0)
}

/// A step of `v` by the share `by`, smaller the nearer the bound it leads to.
fn drift(v: f32, by: f32, range: (f32, f32)) -> f32 {
    if v <= 0.0 {
        return v;
    }
    let at = stretch(v, range);
    let room = if by > 0.0 { 1.0 - at } else { 1.0 + at };
    (v * (by * room.min(1.0)).exp()).clamp(range.0.min(v), range.1.max(v))
}

/// Surfaces that one can turn into, because the same process makes both.
fn near(skin: Skin) -> &'static [Skin] {
    use Skin::*;
    match skin {
        Cups => &[Honeycomb, Maze, Knobs, Tubes, Plates],
        Honeycomb => &[Cups, Maze],
        Maze => &[Cups, Honeycomb],
        Knobs | Tubes => &[Cups],
        Plates => &[Cups],
        Shell => &[Scutes, Pigment, Flakes],
        Scutes | Pigment | Flakes => &[Shell],
        Test => &[Petals],
        Petals => &[Test],
        Net => &[Warts],
        Warts => &[Net],
        Blade => &[Sieve, Veins],
        Sieve | Veins => &[Blade],
        Crust => &[Joints, Bubbles],
        Sponge => &[Bubbles, Scutes],
        Column => &[Bubbles, Gills],
        Gills => &[Barbs],
        Barbs => &[Gills],
        Rings => &[Joints],
        Joints => &[Thorns],
        Thorns => &[Joints, Mesh],
        Mesh => &[Knobs, Bubbles],
        Bell => &[Net, Bubbles],
        Bubbles => &[Column],
        Plain | Glass => &[],
    }
}

/// How extreme a surface is, from 0 to 1.
fn strain(skin: Skin, t: &Traits) -> f32 {
    let b = skin.bounds();
    let mid = |v: f32, (l, h): (f32, f32)| {
        if h > l {
            ((v - 0.5 * (l + h)) / (0.5 * (h - l))).powi(4)
        } else {
            0.0
        }
    };
    (mid(t.scale, b.scale) + mid(t.open, b.open) + mid(t.relief, b.relief)) / 3.0
}

fn change_skin(
    skin: Skin,
    t: &mut Traits,
    dice: &mut Dice,
    coarser: f32,
    deeper: f32,
    guard: f32,
    pace: f32,
) {
    let b = skin.bounds();
    let mut near_to = |v: f32, by: f32, (l, h): (f32, f32)| {
        if h <= l {
            return l;
        }
        let at = (2.0 * (v - l) / (h - l) - 1.0).clamp(-1.0, 1.0);
        let step = by + dice.between(-0.13, 0.13) * pace;
        let room = if step > 0.0 { 1.0 - at } else { 1.0 + at };
        (v + step * room.min(1.0) * 0.5 * (h - l)).clamp(l, h)
    };
    t.scale = near_to(t.scale, 0.5 * coarser - 0.05 * deeper, b.scale);
    t.open = near_to(t.open, 0.2 * coarser + 0.06 * deeper, b.open);
    t.wild = near_to(t.wild, 0.0, b.wild);
    t.relief = near_to(t.relief, 0.6 * guard, b.relief);
    let at = b
        .counts
        .iter()
        .position(|c| *c >= t.count)
        .unwrap_or(b.counts.len() - 1);
    let lot = dice.roll();
    let at = match lot {
        l if l < 0.05 * pace => at.saturating_sub(1),
        l if l > 1.0 - 0.05 * pace => (at + 1).min(b.counts.len() - 1),
        _ => at,
    };
    t.count = b.counts[at];
}

/// What a body is to the sea.
struct Life {
    h: f32,
    cost: f32,
    /// How much of it can be eaten.
    soft: f32,
    swims: bool,
    /// Metres down, of its own if it swims.
    at: f32,
    far: usize,
}

fn life(c: &Creature) -> Life {
    let d = &c.body;
    let h = d.tallest.max(0.01);
    let swims = d.form == Form::Jelly || d.form == Form::Nautilus;
    // Standing tall costs a weed little: water carries it.
    let size = match d.way {
        _ if swims => 0.020 * h.min(30.0).powf(0.45),
        Way::Light => 0.040 * h.powf(0.5),
        _ => 0.050 * h.powf(0.8),
    };
    let lime = if c.has & (LIME | SHELL) != 0 {
        0.02
    } else {
        0.0
    };
    let odd = strain(d.skin, &d.traits) + strain(d.frill, &d.frill_traits);
    Life {
        h,
        cost: 0.10
            + size
            + lime
            + 0.11 * c.guard * c.guard
            + 0.07 * c.sting * c.sting
            + if d.glow == Glow::None { 0.0 } else { 0.04 }
            + 0.003 * c.has.count_ones() as f32
            + 0.03 * odd,
        soft: (1.0 - 0.85 * c.guard) * (1.0 - 0.6 * c.sting),
        swims,
        at: c.deep.exp(),
        far: if swims {
            6
        } else if d.way == Way::Light {
            2
        } else {
            4
        },
    }
}

impl Sea {
    pub fn new(seed: u64) -> Self {
        let mut sea = Self {
            clock: 0.0,
            alive: Vec::new(),
            log: Vec::new(),
            readings: Vec::new(),
            by_chance: true,
            ever: 0,
            firsts: Vec::new(),
            ages: Ages::earth(seed),
            age: 0.0,
            level: 0.0,
            icy: false,
            mud: vec![0.1; SITES],
            heat: 0.0,
            dark: 0.0,
            stale: 0.0,
            dice: Dice(mix(seed ^ 0x0cea_4bed)),
            steps: 0,
        };
        sea.weather();
        sea.icy = sea.ages.icy(0.0) > 0.5;
        sea.found(true);
        sea.found(false);
        sea.say("A crust of weed and a crust of sponge cover the first rocks".into());
        sea
    }

    fn found(&mut self, weed: bool) {
        let model = models(Form::Lumps, 0, weed);
        let mut body = *model[if weed { model.len() - 1 } else { 0 }];
        (body.name, body.homes) = ("", &[(Cover::SeaFloor, 1.0)]);
        body.tallest = 0.03;
        let name = format!(
            "{}-{}",
            capital(&syllable(&mut self.dice, false)),
            syllable(&mut self.dice, true)
        );
        let c = Creature {
            name,
            body,
            weed,
            has: 0,
            gained: 0,
            generation: 0,
            since: self.clock,
            // It is at home in the water it settles in.
            warm: self.water(3, 2.0),
            deep: 1.2,
            guard: 0.1,
            sting: 0.0,
            turns: 0,
        };
        let mut a = vec![0.0; SITES];
        a[..8].fill(0.1);
        self.ever += 1;
        self.alive.push(Being {
            id: self.ever,
            parent: 0,
            c,
            a,
            total: 0.8,
        });
    }

    fn say(&mut self, text: String) {
        self.log.push((self.clock, text));
        if self.log.len() > 60 {
            self.log.remove(0);
        }
    }

    /// Degrees of the water at a depth over a site. The cold shore changes
    /// more with the world's ages than the warm one, as the poles do.
    pub fn water(&self, x: usize, deep: f32) -> f32 {
        let towards_pole = (x as f32 / (SITES - 1) as f32 * 0.96).sin().powi(2);
        let more = 1.0 + (self.ages.at_poles as f32 - 1.0) * towards_pole;
        warmth(air(x) + self.age * more + self.heat, deep)
    }

    /// How much room the shelf leaves: the strip is measured from the shore
    /// as it stands, and when the sea falls the shallows are a narrower
    /// band, down to a fifth once it has fallen to the shelf's edge.
    fn room(&self, x: usize) -> f32 {
        let shelf = 1.0 - ease((depth(x) - 90.0) / 60.0);
        1.0 - 0.8 * shelf * (-self.level / 130.0).clamp(0.0, 1.0)
    }

    /// What the world's ages make of this step. A step is as long as an ice
    /// age, so what lives meets the mean of one.
    fn weather(&mut self) {
        let years = self.clock * 1.0e6;
        let (mut shift, mut level) = (0.0, 0.0);
        for k in 0..8 {
            let at = years - STEP * 1.0e6 * (f64::from(k) + 0.5) / 8.0;
            shift += self.ages.shift(at) / 8.0;
            level += self.ages.sea_level(at) / 8.0;
        }
        (self.age, self.level) = (shift as f32, level as f32);
        let icy = self.ages.icy(years) > 0.5;
        if icy != self.icy {
            self.icy = icy;
            self.say(if icy {
                "A cold age: ice gathers on the land, the sea falls and the shelf narrows".into()
            } else {
                "The ice is gone. The sea rises over the shelf".into()
            });
        }
    }

    /// How fast a kind grows or shrinks at a site: the share of what it
    /// holds there that a step adds or takes. `lit` and `in_flow` are what
    /// those taller than it leave it of the light and of the flow.
    fn earns(&self, c: &Creature, l: &Life, x: usize, s: &Site, lit: f32, in_flow: f32) -> f32 {
        let d = &c.body;
        if l.swims && l.at > s.floor * 0.95 {
            return -0.3;
        }
        let at = if l.swims {
            l.at
        } else {
            (s.floor - l.h).max(0.3)
        };
        let t = self.water(x, at);
        // Ice with snow on it lets a tenth of the light through.
        let light = daylight(at, s.cloud)
            * (1.0 - self.dark)
            * (1.0 - 0.9 * s.ice)
            * if l.swims { 1.0 } else { lit };
        // It is used to a warmth, and to a depth: pressure.
        let mut fits = (-((t - c.warm) / 5.5).powi(2)).exp();
        fits *= (-((s.floor.max(0.5).ln() - c.deep) / 1.7).powi(2))
            .exp()
            .max(if l.swims { 1.0 } else { 0.0 });
        if d.way == Way::Vent && VENTS.contains(&x) {
            // Between hot and cold it finds the warmth it wants.
            fits = fits.max(0.75);
        }
        let up = (l.h / 0.1).max(0.1).powf(0.16);
        let warm_enough = ((t - 16.0) / 4.0).clamp(0.0, 1.0);
        let bleached = 1.0 - 0.85 * ease((t - 29.5) / 2.0);
        // Near the top food drifts by; far down only what falls is left.
        let above = 0.95 * s.drifting.max(s.falls) * if l.swims { 1.0 } else { up * in_flow };
        let below = 0.95 * s.falls * up * in_flow * 1.5;
        let strains = above + (below - above) * ease((at - 100.0) / 100.0);
        let lure = match d.glow {
            Glow::Steady => 1.0 + 0.3 * ease((at - 80.0) / 80.0),
            _ => 1.0,
        };
        let lime = if c.has & LIME != 0 { 1.25 } else { 1.0 };
        let gain = match d.way {
            Way::Light => 1.35 * light / (light + 0.12) * (0.65 + 0.5 * s.drifting) * up.min(1.7),
            Way::Garden => {
                1.15 * light / (light + 0.20) * warm_enough * bleached * lime * up.min(1.5)
                    + 0.35 * strains
            }
            Way::Strain => strains,
            Way::Mud => 1.2 * s.mud / (s.mud + 0.45),
            Way::Graze => 0.9 * s.graze / (s.graze + 0.5 + s.grazers),
            Way::Hunt => {
                // Seizing drifting food as well, a little.
                (0.95 * s.prey / (s.prey + 0.5 + s.hunters) * (0.6 + 0.6 * c.sting)
                    + 0.25 * strains)
                    * lure
            }
            Way::Vent if VENTS.contains(&x) => 1.6,
            Way::Vent => 0.04,
        };
        let r = gain * fits - l.cost - 0.5 * self.stale * ease((at - 40.0) / 40.0);
        let r = if r > 0.0 {
            0.3 * r / (r + 0.3)
        } else {
            r.max(-0.5)
        };
        // Alike live off the same; and they stand in one another's way.
        let crowd = s.on[d.way as usize].max(0.0) * if l.swims { 1.4 } else { 1.0 } / s.room;
        // An alarm in the dark brings what eats the hunter.
        let alarm = match d.glow {
            Glow::Ring | Glow::Wave | Glow::Points => 1.0 - 0.45 * ease((0.08 - light) / 0.06),
            _ => 1.0,
        };
        let eaten = match d.way {
            Way::Light => 0.16 * s.grazers,
            Way::Hunt => 0.05 * s.hunters,
            _ => 0.17 * s.hunters,
        } * l.soft
            * alarm;
        let grown = if r > 0.0 { r * (1.0 - crowd) } else { r };
        grown - 0.03 - eaten
    }

    pub fn step(&mut self) {
        self.clock += STEP;
        self.steps += 1;
        self.weather();
        let lives: Vec<Life> = self.alive.iter().map(|b| life(&b.c)).collect();
        let n = self.alive.len();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|p, q| lives[*q].h.total_cmp(&lives[*p].h).then(p.cmp(q)));
        // What each kind met at each site, for trying its variant there.
        let mut met = vec![(1.0f32, 1.0f32, 0.0f32); n * SITES];
        let mut sites = Vec::with_capacity(SITES);
        for x in 0..SITES {
            let floor = depth(x);
            let drifting = food(x);
            // How much there is to graze and to hunt here.
            let (mut graze, mut prey) = (0.0f32, 0.0f32);
            let (mut grazers, mut hunters) = (0.0f32, 0.0f32);
            let mut on = [0.0f32; 8];
            for (i, l) in lives.iter().enumerate() {
                let (a, d) = (self.alive[i].a[x], &self.alive[i].c.body);
                if a <= 1e-6 {
                    continue;
                }
                match d.way {
                    Way::Light => graze += a * l.soft * l.h.powf(0.2),
                    Way::Hunt => {
                        hunters += a;
                        prey += 0.3 * a * l.soft;
                    }
                    w => {
                        grazers += if w == Way::Graze { a } else { 0.0 };
                        prey += a * l.soft;
                    }
                }
                on[d.way as usize] += a;
            }
            // Rain of what dies above, thinner the deeper it has to sink.
            let falls = drifting * (floor / 60.0).max(1.0).powf(-0.42);
            self.mud[x] = (self.mud[x] + 0.05 * falls + 0.02 * (graze + prey)).min(1.5) * 0.96;
            let site = Site {
                floor,
                room: self.room(x),
                ice: ease((-1.0 - self.water(x, 0.0)) / 0.7),
                drifting,
                cloud: cloudy(air(x), drifting),
                falls,
                mud: self.mud[x],
                graze,
                prey,
                grazers,
                hunters,
                on,
            };
            let (mut lit, mut in_flow) = (1.0f32, 1.0f32);
            for &i in &order {
                let a = self.alive[i].a[x];
                if a <= 1e-6 {
                    continue;
                }
                let l = &lives[i];
                let rate = self.earns(&self.alive[i].c, l, x, &site, lit, in_flow);
                met[i * SITES + x] = (lit, in_flow, rate);
                self.alive[i].a[x] = (a + a * rate).clamp(0.0, 1.5);
                if !l.swims {
                    lit *= (-0.9 * a * l.h.powf(0.3)).exp();
                    in_flow *= (-0.25 * a).exp();
                }
            }
            sites.push(site);
        }
        // A line slides: each kind against a variant of itself, where it
        // lives and by what both would earn there.
        for i in 0..n {
            let held: f32 = self.alive[i].a.iter().sum();
            if held <= 1e-4 {
                continue;
            }
            let mut to = self.alive[i].c.clone();
            Self::vary(&mut self.dice, &mut to);
            let life_of = life(&to);
            let mut better = 0.0;
            for (x, site) in sites.iter().enumerate() {
                let a = self.alive[i].a[x];
                if a > 1e-6 {
                    let (lit, in_flow, rate) = met[i * SITES + x];
                    better += a * (self.earns(&to, &life_of, x, site, lit, in_flow) - rate);
                }
            }
            better /= held;
            let lot = self.dice.roll();
            let takes = if better > 1e-6 {
                lot < better / (better + SURE)
            } else {
                better > -1e-6 && lot < BY_CHANCE
            };
            if takes {
                to.generation += 1;
                if to.has & GLOW != 0 && self.alive[i].c.has & GLOW == 0 {
                    self.first(GLOW, &to);
                }
                self.alive[i].c = to;
            }
        }
        for (being, l) in self.alive.iter_mut().zip(&lives) {
            let from = being.a.clone();
            being.total = from.iter().sum();
            for (x, held) in from.iter().enumerate() {
                if *held > 0.02 {
                    for y in x.saturating_sub(l.far)..=(x + l.far).min(SITES - 1) {
                        being.a[y] = being.a[y].max(3e-4);
                    }
                }
            }
            // Young ones drift with the currents: hot ground is found from afar.
            if being.c.body.way == Way::Vent {
                for x in VENTS {
                    being.a[x] = being.a[x].max(3e-4);
                }
            }
        }
        self.alive.retain(|b| b.total >= 2e-3);
        for weed in [true, false] {
            if !self.alive.iter().any(|b| b.c.weed == weed) {
                self.found(weed);
                self.say("The rocks are bare. A crust settles again".into());
            }
        }
        // A line parts in two; while there is room.
        for i in 0..self.alive.len() {
            let weed = self.alive[i].c.weed;
            let most = if weed { MOST_WEEDS } else { MOST_ANIMALS };
            let chance = 0.015 * self.alive[i].total.min(1.5) + 0.0015;
            if self.dice.roll() < chance
                && self.alive.iter().filter(|b| b.c.weed == weed).count() < most + 12
            {
                self.part(i);
            }
        }
        for weed in [true, false] {
            let most = if weed { MOST_WEEDS } else { MOST_ANIMALS };
            while self.alive.iter().filter(|b| b.c.weed == weed).count() > most {
                if !self.count_two_as_one(weed) {
                    break;
                }
            }
        }
        if self.by_chance && f64::from(self.dice.roll()) < STEP / 520.0 {
            let what = self.dice.one_of(&[Strike::Impact, Strike::DeadWater]);
            self.strike(what);
        }
        self.heat *= 0.995;
        self.dark *= 0.90;
        self.stale *= 0.985;
        if self.steps.is_multiple_of(10) {
            self.read();
        }
    }

    /// Writes down who was first with something.
    fn first(&mut self, bit: u32, c: &Creature) {
        if self.firsts.iter().any(|f| f.0 == bit) {
            return;
        }
        self.firsts.push((bit, self.clock, c.generation));
        let what = invented::ALL
            .iter()
            .find(|a| a.0 == bit)
            .map_or("", |a| a.1);
        self.say(format!("{} is the first with {what}", c.name));
    }

    /// A variant of a kind: every measure a few parts in a hundred from its
    /// parent's, a count one more or less. Its build stays.
    fn vary(dice: &mut Dice, c: &mut Creature) {
        let (weed, form) = (c.weed, c.body.form);
        // Where it is at home drifts.
        c.warm = (c.warm + dice.between(-0.4, 0.4)).clamp(-1.8, 31.0);
        c.deep = (c.deep + dice.between(-0.08, 0.08)).clamp(-0.7, 8.7);
        let range = |of: fn(&Dweller) -> f32| bounds(form, weed, of);
        let mut size_step = dice.between(-SLIDE, SLIDE);
        let b = &mut c.body;
        if let Some(m) = b.medusa {
            let mut roll = || dice.roll();
            let next = medusa::child_at(&m, &mut roll, 0.2);
            size_step = (next.across / m.across).ln();
            b.medusa = Some(next);
            b.tallest = next.tall();
        } else {
            b.tallest = drift(b.tallest, size_step, range(|d| d.tallest)).max(0.02);
            b.wide = drift(b.wide, dice.between(-0.03, 0.03), range(|d| d.wide));
            b.thick = drift(b.thick, dice.between(-0.03, 0.03), range(|d| d.thick));
            // Counts go by one: an arm more, a blade less.
            let lot = dice.roll();
            if b.many > 1 && !(0.04..=0.96).contains(&lot) {
                let (low, high) = range(|d| f32::from(d.many));
                let most = if matches!(form, Form::Urchin | Form::Anemone) {
                    high.min(60.0)
                } else {
                    high
                };
                let next = f32::from(b.many) + if lot < 0.5 { -1.0 } else { 1.0 };
                b.many = next.clamp(
                    low.max(2.0).min(f32::from(b.many)),
                    most.max(f32::from(b.many)),
                ) as u8;
            }
        }
        // How it feeds: seldom another way.
        let can = ways(c.has, form, weed);
        if !can.contains(&b.way) || dice.roll() < 0.015 {
            b.way = dice.one_of(&can);
        }
        // Arms and armour.
        let bare = matches!(
            form,
            Form::Jelly | Form::Cucumber | Form::SeaPig | Form::Pen
        );
        let hard = c.has & (LIME | SHELL | FIVES | GLASS | HORN) != 0 && !bare;
        let guard = dice.between(-0.03, 0.03);
        c.guard = (c.guard + guard).clamp(0.0, if hard { 1.0 } else { 0.35 });
        let stings = c.has & POLYP != 0;
        c.sting = (c.sting + dice.between(-0.03, 0.03)).clamp(0.0, if stings { 1.0 } else { 0.3 });
        // Its surface: the numbers it is grown from, and very seldom
        // another that the same process makes.
        let dim = ((c.deep - 2.7) / 2.0).clamp(0.0, 1.0);
        change_skin(b.skin, &mut b.traits, dice, size_step, dim, guard, 0.25);
        change_skin(
            b.frill,
            &mut b.frill_traits,
            dice,
            size_step,
            dim,
            0.0,
            0.25,
        );
        if dice.roll() < 0.004 {
            let to = near(b.skin);
            if !to.is_empty() {
                let old = b.traits;
                b.skin = dice.one_of(to);
                let bound = b.skin.bounds();
                b.traits = Traits {
                    scale: old.scale.clamp(bound.scale.0, bound.scale.1),
                    open: old.open.clamp(bound.open.0, bound.open.1),
                    wild: old.wild.clamp(bound.wild.0, bound.wild.1),
                    relief: old.relief.clamp(bound.relief.0, bound.relief.1),
                    count: b.skin.usual().count,
                };
                c.turns += 1;
            }
        }
        // Colour drifts; in the dusk towards red, which nothing there can
        // see, and below it colour is let go.
        let hue = [0, 1, 2].map(|_| dice.near_one(0.04));
        let dusk =
            ((c.deep - 5.0) / 1.0).clamp(0.0, 1.0) * (1.0 - ((c.deep - 7.3) / 0.8).clamp(0.0, 1.0));
        let night = ((c.deep - 7.3) / 0.8).clamp(0.0, 1.0);
        for colour in b.colours.iter_mut().chain([&mut b.tip]) {
            for k in 0..3 {
                let red = [0.36, 0.05, 0.05][k];
                let pale = [0.42, 0.38, 0.36][k];
                let v = colour[k] * hue[k];
                colour[k] =
                    (v + (red - v) * 0.03 * dusk + (pale - v) * 0.03 * night).clamp(0.015, 0.75);
            }
        }
        // Light of its own: it is tried like anything else, and kept where
        // it earns more than it costs.
        let swims = matches!(form, Form::Jelly | Form::Nautilus);
        if !weed {
            let lot = dice.roll();
            if b.glow == Glow::None {
                if lot < 0.02 {
                    b.glow = dice.one_of(&[
                        Glow::Wave,
                        Glow::Points,
                        Glow::Ring,
                        Glow::Steady,
                        Glow::Wave,
                    ]);
                    c.has |= GLOW;
                }
            } else if lot < 0.02 {
                b.glow = Glow::None;
                c.has &= !GLOW;
            } else if lot < 0.025 {
                b.glow = dice.one_of(&[Glow::Wave, Glow::Points, Glow::Ring, Glow::Steady]);
            }
        }
        b.size = if swims { Size::Swims } else { Size::Middle };
    }

    /// Gives a kind the build next to its own. It keeps its size, its
    /// colours, its light and its home. What a body of the new build must
    /// have and the old one lacked is lent by the living kind of that
    /// build nearest in size. False if there is none.
    fn rebuild(c: &mut Creature, form: Form) -> bool {
        let all = models(form, c.has, c.weed);
        let old = c.body;
        let off = |d: &&&Dweller| (d.tallest.max(0.01) / old.tallest.max(0.01)).ln().abs();
        let Some(model) = all.iter().min_by(|p, q| off(p).total_cmp(&off(q))) else {
            return false;
        };
        let weed = c.weed;
        let range = |of: fn(&Dweller) -> f32| bounds(form, weed, of);
        let into = |v: f32, (low, high): (f32, f32)| v.clamp(low, high);
        let b = &mut c.body;
        b.form = form;
        b.wide = into(old.wide, range(|d| d.wide));
        b.thick = into(old.thick, range(|d| d.thick));
        b.many = if form == Form::Star {
            // All stars come from five.
            5
        } else {
            into(f32::from(old.many), range(|d| f32::from(d.many)))
                .round()
                .max(1.0) as u8
        };
        if !all.iter().any(|d| d.skin == old.skin) {
            (b.skin, b.traits) = (model.skin, model.traits);
        }
        if !all.iter().any(|d| d.frill == old.frill) {
            (b.frill, b.frill_traits) = (model.frill, model.frill_traits);
        }
        b.medusa = model.medusa.map(|mut m| {
            // The first that swim are as small as what they bud from.
            m.across *= old.tallest.max(0.01) / m.tall().max(1e-3);
            m.within_bounds()
        });
        if let Some(m) = b.medusa {
            b.tallest = m.tall();
        }
        true
    }

    /// A line parts in two: what lives at one end of a kind's range goes
    /// its own way. Very seldom the parting line carries something new.
    fn part(&mut self, i: usize) {
        let from = self.alive[i].c.clone();
        let dice = &mut self.dice;
        let mut c = from.clone();
        c.gained = 0;
        c.generation += 1;
        c.since = self.clock;
        for (bit, _, needs, weeds, chance) in invented::ALL {
            // A line that has gone one way does not go back and take another.
            let barred = match bit {
                POLYP | FRONT => c.has & (CANALS | POLYP | FRONT | COMBS) != 0,
                CANALS => c.has & (POLYP | FRONT | COMBS) != 0,
                TUBE => c.has & (SHELL | FIVES) != 0,
                SHELL => c.has & (TUBE | FIVES) != 0,
                FIVES => c.has & (TUBE | SHELL) != 0,
                // Comb jellies part from all other animals first: see
                // docs/research/origins-of-life.md.
                COMBS => c.has & (CANALS | POLYP | FRONT) != 0,

                GUESTS => c.warm < 17.0 || c.deep > 4.2,
                MICROBES => c.has & (SHELL | TUBE) == 0,
                _ => false,
            };
            if weeds != c.weed || c.has & bit != 0 || c.has & needs != needs || barred {
                continue;
            }
            // What rebuilds the whole body comes to small bodies: the great
            // builds of animals all began in things a finger long or less.
            let whole = !forms(c.has | bit, c.weed).contains(&from.body.form);
            let small = if whole {
                (0.06 / from.body.tallest.max(0.01)).min(1.0)
            } else {
                1.0
            };
            if chance > 0.0 && dice.roll() < chance * RARE * small {
                c.has |= bit;
                c.gained = bit;
                break;
            }
        }
        // Its build: its parent's, unless that cannot be any more; seldom
        // the one next to it. Its size stays its parent's either way.
        let can = forms(c.has, c.weed);
        let next: Vec<Form> = can
            .iter()
            .copied()
            .filter(|f| *f != from.body.form && akin(*f, from.body.form))
            .collect();
        let form = if !can.contains(&from.body.form) {
            if next.is_empty() {
                dice.one_of(&can)
            } else {
                dice.one_of(&next)
            }
        } else if !next.is_empty() && dice.roll() < NEXT_BUILD {
            dice.one_of(&next)
        } else {
            from.body.form
        };
        if form != from.body.form && !Self::rebuild(&mut c, form) {
            return;
        }
        Self::vary(dice, &mut c);
        // What is new starts slight: a few stinging cells.
        if c.gained == POLYP {
            c.sting = c.sting.max(0.08);
        }
        let family = if c.gained != 0 || form != from.body.form {
            capital(&syllable(dice, false))
        } else {
            root(&from.name).to_string()
        };
        c.name = format!("{family}-{}", syllable(dice, true));
        if c.gained != 0 {
            self.first(c.gained, &c);
        } else if c.has & GLOW != 0 && from.has & GLOW == 0 {
            self.first(GLOW, &c);
        }
        // It takes what its parent held on one side of the middle of its
        // range; of a kind that lives in one place, half.
        let parent = &mut self.alive[i];
        let held: f32 = parent.a.iter().sum();
        let middle = parent
            .a
            .iter()
            .enumerate()
            .map(|(x, a)| x as f32 * a)
            .sum::<f32>()
            / held.max(1e-6);
        let low = self.dice.roll() < 0.5;
        let its = |x: usize| ((x as f32) < middle) == low;
        let side: f32 = (0..SITES).filter(|x| its(*x)).map(|x| parent.a[x]).sum();
        let mut a = vec![0.0; SITES];
        for (x, (takes, left)) in a.iter_mut().zip(&mut parent.a).enumerate() {
            let share = if side < 0.2 * held || side > 0.8 * held {
                0.5
            } else if its(x) {
                1.0
            } else {
                0.0
            };
            *takes = *left * share;
            *left -= *takes;
        }
        if c.body.way == Way::Vent {
            for x in VENTS {
                a[x] = a[x].max(0.01);
            }
        }
        parent.total = parent.a.iter().sum();
        let (parent, total) = (parent.id, a.iter().sum());
        self.ever += 1;
        self.alive.push(Being {
            id: self.ever,
            parent,
            c,
            a,
            total,
        });
    }

    /// How far two kinds are from each other, in steps of sliding, about.
    fn apart(p: &Being, q: &Being) -> f32 {
        let (c, d) = (&p.c, &q.c);
        let (b, e) = (&c.body, &d.body);
        let no = |same: bool, far: f32| if same { 0.0 } else { far };
        let mut far = no(b.form == e.form, 40.0)
            + no(b.way == e.way, 40.0)
            + 30.0 * (c.has ^ d.has).count_ones() as f32
            + no(b.skin == e.skin, 15.0)
            + no(b.glow == e.glow, 10.0)
            + no(b.medusa.map(|m| m.plan) == e.medusa.map(|m| m.plan), 40.0)
            + (b.tallest.max(0.01) / e.tallest.max(0.01)).ln().abs() / SLIDE
            + (c.warm - d.warm).abs() / 0.4
            + (c.deep - d.deep).abs() / 0.08
            + (c.guard - d.guard).abs() / 0.03
            + (c.sting - d.sting).abs() / 0.03
            + (f32::from(b.many) - f32::from(e.many)).abs();
        for k in 0..3 {
            far += (b.colours[0][k] / e.colours[0][k]).ln().abs() / 0.04;
        }
        // Those that live apart are not one, however alike.
        let (mut both, mut one, mut other) = (0.0, 0.0, 0.0);
        for x in 0..SITES {
            both += p.a[x] * q.a[x];
            one += p.a[x] * p.a[x];
            other += q.a[x] * q.a[x];
        }
        far + 30.0 * (1.0 - both / (one * other).sqrt().max(1e-9))
    }

    /// Too many kinds to keep count of: the two most alike are counted as
    /// one, the lesser with the greater. False if none could be.
    fn count_two_as_one(&mut self, weed: bool) -> bool {
        let old = |b: &Being| b.c.weed == weed && self.clock - b.c.since >= TRIED;
        let mut least = (f32::MAX, 0, 0);
        for (i, p) in self.alive.iter().enumerate().filter(|(_, p)| old(p)) {
            for (j, q) in self
                .alive
                .iter()
                .enumerate()
                .skip(i + 1)
                .filter(|(_, q)| old(q))
            {
                let far = Self::apart(p, q);
                if far < least.0 {
                    least = (far, i, j);
                }
            }
        }
        let (far, i, j) = least;
        if far == f32::MAX {
            return false;
        }
        let (keep, lose) = if self.alive[i].total >= self.alive[j].total {
            (i, j)
        } else {
            (j, i)
        };
        let gone = self.alive.remove(lose);
        let keep = if lose < keep { keep - 1 } else { keep };
        let kept = &mut self.alive[keep];
        for x in 0..SITES {
            kept.a[x] = (kept.a[x] + gone.a[x]).min(1.5);
        }
        kept.total = kept.a.iter().sum();
        true
    }

    pub fn strike(&mut self, what: Strike) {
        match what {
            Strike::Impact => {
                let before = self.alive.len();
                let mut kept = Vec::new();
                for b in &self.alive {
                    let sites = b.a.iter().filter(|a| **a > 0.02).count() as f32;
                    let narrow = 1.0 - (sites / 14.0).min(1.0);
                    // What lives by light starves first; mud feeds on.
                    let risk = match b.c.body.way {
                        Way::Garden => 0.70,
                        Way::Light => 0.40,
                        Way::Mud | Way::Vent => 0.10,
                        _ => 0.35,
                    };
                    // The large die first: they are few, slow to breed and need
                    // much. What is left after a catastrophe is small.
                    let large = ((b.c.body.tallest / 0.05).max(1.0).log10() / 2.5).min(1.0);
                    kept.push(self.dice.roll() >= risk * 0.8 + 0.2 * narrow + 0.25 * large);
                }
                let mut k = kept.into_iter();
                self.alive.retain(|_| k.next().unwrap_or(true));
                for a in self.alive.iter_mut().flat_map(|b| &mut b.a) {
                    *a *= 0.15;
                }
                self.dark = 0.95;
                self.heat -= 4.0;
                let after = self.alive.len();
                self.say(format!(
                    "An impact. {} of {before} kinds end in the dark",
                    before - after
                ));
            }
            Strike::Bleaching => {
                self.heat += 5.0;
                self.say("The sea grows hot. Corals turn white".into());
            }
            Strike::IceAge => {
                self.heat -= 8.0;
                self.say("An ice age begins".into());
            }
            Strike::DeadWater => {
                self.stale = 1.0;
                self.say("The deep water runs out of air".into());
            }
        }
    }

    fn read(&mut self) {
        let mut r = Reading {
            at: self.clock,
            weeds: 0,
            animals: 0,
            glowing: 0.0,
            guard: 0.0,
            reef: 0.0,
            largest: 0.0,
        };
        let mut held = 1e-6;
        for b in &self.alive {
            if b.c.weed {
                r.weeds += 1;
            } else {
                r.animals += 1;
                r.glowing += if b.c.body.glow == Glow::None {
                    0.0
                } else {
                    1.0
                };
                r.guard += b.total * b.c.guard;
                held += b.total;
                if b.c.has & LIME != 0 {
                    r.reef += b.total / SITES as f32;
                }
            }
            if b.total > 0.05 {
                r.largest = r.largest.max(b.c.body.tallest);
            }
        }
        r.glowing /= r.animals.max(1) as f32;
        r.guard /= held;
        self.readings.push(r);
        if self.readings.len() > 2000 {
            let mut n = 0;
            self.readings.retain(|_| {
                n += 1;
                n % 2 == 0
            });
        }
    }

    /// The kinds that hold most: first the one that leads each form and way
    /// of living, then the leader of every other family.
    pub fn leading(&self, weed: bool) -> Vec<&Being> {
        let mut all: Vec<&Being> = self.alive.iter().filter(|b| b.c.weed == weed).collect();
        all.sort_by(|a, b| b.total.total_cmp(&a.total).then(a.id.cmp(&b.id)));
        let look = |b: &Being| (b.c.body.form as u8, b.c.body.way as u8);
        let mut out: Vec<&Being> = Vec::new();
        for &b in &all {
            if !out.iter().any(|o| look(o) == look(b)) {
                out.push(b);
            }
        }
        for b in all {
            if !out.iter().any(|o| root(&o.c.name) == root(&b.c.name)) {
                out.push(b);
            }
        }
        out
    }
}

impl Creature {
    /// In words: what it is.
    pub fn describe(&self) -> String {
        let d = &self.body;
        let what = match (d.form, d.medusa.map(|m| m.plan)) {
            (_, Some(Plan::Bell)) => "jellyfish",
            (_, Some(Plan::Box)) => "box jelly",
            (_, Some(Plan::Bag)) => "bag jelly",
            (_, Some(Plan::Float)) => "sailing colony",
            (_, Some(Plan::Sailor)) => "sailing disc",
            (_, Some(Plan::Chain)) => "chain colony",
            (_, Some(Plan::Comb)) => "comb jelly",
            (Form::Kelp, _) => "kelp",
            (Form::Palm, _) if self.weed => "sea palm",
            (Form::Palm, _) => "stalked sponge",
            (Form::Blade, _) => "broad weed",
            (Form::Grass, _) => "sea grass",
            (Form::Weed, _) if self.weed => "bushy weed",
            (Form::Weed, _) => "black coral",
            (Form::Branch, _) => "branching coral",
            (Form::Dome, _) => "dome coral",
            (Form::Pillar, _) => "pillar coral",
            (Form::Table, _) => "table coral",
            (Form::Leafy, _) if self.weed => "leafy weed",
            (Form::Leafy, _) => "plate coral",
            (Form::Fan, _) => "sea fan",
            (Form::Whip, _) => "sea whip",
            (Form::Pipes, _) if self.has & POLYP != 0 => "organ pipe coral",
            (Form::Pipes, _) => "tube sponge",
            (Form::Vase, _) => "barrel sponge",
            (Form::Anemone, _) => "anemone",
            (Form::Disc, _) if self.has & FIVES != 0 => "sand dollar",
            (Form::Disc, _) => "disc coral",
            (Form::Pen, _) => "sea pen",
            (Form::Lily, _) if d.thick > 0.0 => "sea lily",
            (Form::Lily, _) => "feather star",
            (Form::Cucumber, _) if self.has & FIVES != 0 => "sea cucumber",
            (Form::Cucumber, _) => "sea slug",
            (Form::SeaPig, _) => "sea pig",
            (Form::Clam, _) => "clam",
            (Form::Shells, _) => "shell bank",
            (Form::Urchin, _) => "urchin",
            (Form::Star, _) => "sea star",
            (Form::Lumps, _) if self.weed => "crust of weed",
            (Form::Lumps, _) => "crust sponge",
            (Form::Plumes, _) if self.has & POLYP != 0 => "cup polyps",
            (Form::Plumes, _) => "tube worms",
            (Form::Nautilus, _) => "nautilus",
            (Form::Jelly, _) => "jelly",
        };
        let tall = if d.tallest >= 1.0 {
            format!("{:.1} m", d.tallest)
        } else {
            format!("{:.0} cm", d.tallest * 100.0)
        };
        let mut s = format!("{what}, {tall}");
        s += match d.glow {
            Glow::None => "",
            Glow::Steady => ", with a lure of light",
            Glow::Wave => ", light runs along it",
            Glow::Ring => ", light races around it",
            Glow::Points => ", sparks with light",
        };
        s
    }

    /// Where it lives and off what.
    pub fn home(&self) -> String {
        let way = match self.body.way {
            Way::Light => "by light",
            Way::Garden => "algae in its flesh",
            Way::Strain => "strains the water",
            Way::Mud => "eats mud",
            Way::Graze => "grazes",
            Way::Hunt => "hunts",
            Way::Vent => "fed by hot springs",
        };
        format!(
            "{way} · {:.0} degrees, {:.0} m down",
            self.warm,
            self.deep.exp()
        )
    }

    /// Its surface in words.
    pub fn surface(&self) -> String {
        let (d, t) = (&self.body, &self.body.traits);
        let mut s = format!("{:?}", d.skin).to_lowercase();
        if d.skin.bounds().counts.len() > 1 {
            s += &format!(" by {}", t.count);
        }
        s += if t.scale < 0.8 {
            ", fine"
        } else if t.scale > 1.3 {
            ", coarse"
        } else {
            ""
        };
        if self.turns > 0 {
            s += &format!(", changed {}×", self.turns);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sea::{body, skins};

    fn run(seed: u64, steps: usize) -> Sea {
        let mut sea = Sea::new(seed);
        sea.by_chance = false;
        for _ in 0..steps {
            sea.step();
        }
        sea
    }

    #[test]
    fn the_same_seed_gives_the_same_sea() {
        let what = |seed| {
            run(seed, 3000)
                .alive
                .iter()
                .map(|b| (b.id, b.c.name.clone(), b.total))
                .collect::<Vec<_>>()
        };
        assert_eq!(what(4), what(4));
        assert_ne!(what(4), what(5));
    }

    /// Many forms and ways of life arise by selection, each where it can
    /// live, all within their bounds, and every one can be grown.
    #[test]
    fn a_sea_fills_with_many_forms() {
        let (mut rich, mut glowing, mut all) = (0, 0, 0);
        for seed in 1..=5 {
            let sea = run(seed, 14_000);
            let last = sea.readings.last().expect("a reading");
            let mut count = std::collections::BTreeMap::new();
            for b in &sea.alive {
                let d = &b.c.body;
                *count
                    .entry((format!("{:?}", d.form), format!("{:?}", d.way)))
                    .or_insert(0) += 1;
                let t = &d.traits;
                let r = d.skin.bounds();
                assert!(
                    t.scale >= r.scale.0 - 1e-4 && t.scale <= r.scale.1 + 1e-4,
                    "{}",
                    b.c.name
                );
                assert!(
                    r.counts.contains(&t.count),
                    "{}: {:?} {}",
                    b.c.name,
                    d.skin,
                    t.count
                );
                let grown = body::grow(d, u64::from(b.id), 0);
                assert!(!grown.full.triangles.is_empty(), "{}", b.c.name);
                assert!(
                    grown
                        .full
                        .corners
                        .iter()
                        .all(|c| c.at.iter().all(|v| v.is_finite())),
                    "{}",
                    b.c.describe()
                );
                if b.c.weed {
                    // No weed holds ground in the dark.
                    let deep: f32 = (0..SITES)
                        .filter(|x| depth(*x) > 300.0)
                        .map(|x| b.a[x])
                        .sum();
                    assert!(deep < 0.05, "{} in the dark: {deep}", b.c.describe());
                } else {
                    all += 1;
                    glowing += usize::from(d.glow != Glow::None);
                }
            }
            println!("seed {seed}: {last:?}, {} ever\n   {count:?}", sea.ever);
            for (at, text) in &sea.log {
                println!("      {at:.0}: {text}");
            }
            rich += usize::from(count.len() >= 9);
        }
        println!("{glowing} of {all} animals give light");
        assert!(rich >= 4, "rich in {rich} of 5 seeds");
        assert!(
            glowing * 50 > all && glowing * 2 < all,
            "{glowing} of {all} glow"
        );
    }

    #[test]
    fn an_impact_ends_what_lives_by_light() {
        let mut sea = run(2, 8000);
        let before = sea.alive.len();
        sea.strike(Strike::Impact);
        println!("{before} kinds, then {}", sea.alive.len());
        assert!(sea.alive.len() < before);
    }

    /// A surface that has drifted as far as it can is still one tone.
    #[test]
    fn drifted_surfaces_can_be_drawn() {
        let sea = run(3, 6000);
        for b in sea.leading(false).into_iter().take(8) {
            let picture = skins::picture(b.c.body.skin, b.c.body.traits);
            assert_eq!(picture[0].len(), (skins::SIDE * skins::SIDE * 4) as usize);
        }
    }

    /// Nothing leaps. From one step to the next no kind is more than a
    /// slide larger or smaller than it was (two, if its line parted and slid
    /// in the same step), and none has a build that is not next to its old
    /// one, unless it has just invented what asks for a whole new body.
    #[test]
    fn nothing_leaps() {
        let mut sea = Sea::new(3);
        sea.by_chance = false;
        let mut before: std::collections::HashMap<u32, (Form, f32, u32)> =
            std::collections::HashMap::new();
        let (mut slid, mut rebuilt) = (0, 0);
        for _ in 0..8000 {
            sea.step();
            let mut now = std::collections::HashMap::new();
            for b in &sea.alive {
                let d = &b.c.body;
                now.insert(b.id, (d.form, d.tallest, b.c.has));
                let Some(&(form, tall, has)) = before.get(&b.id).or_else(|| before.get(&b.parent))
                else {
                    continue;
                };
                let swims = d.form == Form::Jelly || form == Form::Jelly;
                let by = (d.tallest / tall).ln().abs();
                assert!(
                    by <= if swims { 0.25 } else { 2.0 * SLIDE + 1e-3 }
                        || (swims && d.form != form),
                    "{} went from {tall} m to {} m in one step",
                    b.c.name,
                    d.tallest
                );
                slid += usize::from(by > 1e-6);
                if d.form != form {
                    rebuilt += 1;
                    assert!(
                        akin(d.form, form) || b.c.has != has,
                        "{}: {form:?} became {:?}",
                        b.c.name,
                        d.form
                    );
                }
            }
            before = now;
        }
        println!("{slid} slides and {rebuilt} new builds in 800 million years, none a leap");
        assert!(slid > 1000 && rebuilt > 3);
    }

    /// Things come slowly, and the great ones late.
    #[test]
    fn a_sea_takes_its_time() {
        for seed in 1..=5 {
            let mut sea = Sea::new(seed);
            sea.by_chance = false;
            let mut tall = Vec::new();
            for step in 1..=6000 {
                sea.step();
                if step % 1000 == 0 {
                    let r = sea.readings.last().expect("a reading");
                    tall.push(r.largest);
                }
            }
            println!(
                "seed {seed}: {} kinds ever; the largest by the hundred million years: {tall:.2?} m",
                sea.ever
            );
            for (bit, at, generation) in &sea.firsts {
                let what = invented::ALL
                    .iter()
                    .find(|a| a.0 == *bit)
                    .map_or("", |a| a.1);
                println!("      {at:>6.0} My, form {generation:>4} of its line: {what}");
                // Nothing is invented by a line that has hardly begun.
                assert!(
                    *generation >= 4,
                    "{what} came to form {generation} of its line"
                );
            }
            // After a hundred million years nothing stands knee-high, after
            // three hundred nothing as tall as a child.
            assert!(tall[0] < 0.35 && tall[2] < 1.1, "{tall:?}");
            // And yet it grows.
            assert!(tall[5] > 2.0 * tall[0], "{tall:?}");
            let done = |bit: u32| sea.firsts.iter().find(|f| f.0 == bit).map(|f| f.1);
            // What needs another thing first comes after it.
            for (bit, _, needs, _, _) in invented::ALL {
                if let (Some(at), Some(first)) = (done(bit), done(needs)) {
                    assert!(needs == 0 || at >= first);
                }
            }
        }
    }
}
