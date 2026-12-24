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
//! How a child differs follows what is known of real lines; the sources are
//! in `docs/research/sea.md`:
//!
//! - **Measures change by shares,** and together: what grows larger grows
//!   coarser. Counts jump, and only to counts that occur.
//! - **There are bounds.** They are read from the living: a body of some
//!   form can go somewhat beyond the smallest and largest of its form in
//!   `dwellers.rs`, a surface as far as `skins::Bounds`. They are soft. The
//!   nearer to one, the smaller the steps towards it, and what is
//!   extreme costs something.
//! - **A place leaves its mark.** In dim water the cups of corals get smaller
//!   and stand further apart; where there are hunters, ribs and spines rise.
//! - **Light of one's own** has been invented some hundred times. So it can
//!   come up in any line of animals; seldom on a lit shore, more often in
//!   the dark and among what swims. Descendants keep it.
//!
//! Nothing in the world uses this. It runs until stopped.

use super::{Dice, capital, root, syllable};
use crate::biome::Cover;
use crate::sea::dwellers::{DWELLERS, Dweller, Form, Glow, Size, Way};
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
    mud: Vec<f32>,
    heat: f32,
    dark: f32,
    stale: f32,
    dice: Dice,
    firsts: Vec<u32>,
    steps: u64,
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

fn change_skin(skin: Skin, t: &mut Traits, dice: &mut Dice, coarser: f32, deeper: f32, guard: f32) {
    let b = skin.bounds();
    let mut near_to = |v: f32, by: f32, (l, h): (f32, f32)| {
        if h <= l {
            return l;
        }
        let at = (2.0 * (v - l) / (h - l) - 1.0).clamp(-1.0, 1.0);
        let step = by + dice.between(-0.13, 0.13);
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
        l if l < 0.05 => at.saturating_sub(1),
        l if l > 0.95 => (at + 1).min(b.counts.len() - 1),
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
            + if d.glow == Glow::None { 0.0 } else { 0.015 }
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
            mud: vec![0.1; SITES],
            heat: 0.0,
            dark: 0.0,
            stale: 0.0,
            dice: Dice(mix(seed ^ 0x0cea_4bed)),
            firsts: Vec::new(),
            steps: 0,
        };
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
            warm: 24.0,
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

    /// Degrees of the water at a depth over a site.
    pub fn water(&self, x: usize, deep: f32) -> f32 {
        warmth(
            air(x) + self.heat + 1.5 * (self.clock as f32 * 0.013).sin(),
            deep,
        )
    }

    pub fn step(&mut self) {
        self.clock += STEP;
        self.steps += 1;
        let lives: Vec<Life> = self.alive.iter().map(|b| life(&b.c)).collect();
        let n = self.alive.len();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|p, q| lives[*q].h.total_cmp(&lives[*p].h).then(p.cmp(q)));
        let mut change = vec![0.0f32; n];
        for x in 0..SITES {
            let floor = depth(x);
            let drifting = food(x);
            let cloud = cloudy(air(x), drifting);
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
            let mut lit = 1.0f32;
            let mut in_flow = 1.0f32;
            for &i in &order {
                let a = self.alive[i].a[x];
                if a <= 1e-6 {
                    continue;
                }
                let (l, c) = (&lives[i], &self.alive[i].c);
                let d = &c.body;
                if l.swims && l.at > floor * 0.95 {
                    change[i] = -0.3 * a;
                    self.alive[i].a[x] += change[i];
                    continue;
                }
                let at = if l.swims {
                    l.at
                } else {
                    (floor - l.h).max(0.3)
                };
                let t = self.water(x, at);
                let light =
                    daylight(at, cloud) * (1.0 - self.dark) * if l.swims { 1.0 } else { lit };
                // It is used to a warmth, and to a depth: pressure.
                let mut fits = (-((t - c.warm) / 5.5).powi(2)).exp();
                fits *= (-((floor.max(0.5).ln() - c.deep) / 1.7).powi(2))
                    .exp()
                    .max(if l.swims { 1.0 } else { 0.0 });
                if d.way == Way::Vent && VENTS.contains(&x) {
                    // Between hot and cold it finds the warmth it wants.
                    fits = fits.max(0.75);
                }
                let up = (l.h / 0.1).max(0.1).powf(0.16);
                let warm_enough = ((t - 16.0) / 4.0).clamp(0.0, 1.0);
                let bleached = if t > 30.5 { 0.15 } else { 1.0 };
                let strains = 0.95 * drifting.max(falls) * if l.swims { 1.0 } else { up * in_flow };
                let strains = if at > 150.0 {
                    0.95 * falls * up * in_flow * 1.5
                } else {
                    strains
                };
                let lure = match d.glow {
                    Glow::Steady if at > 120.0 => 1.3,
                    _ => 1.0,
                };
                let lime = if c.has & LIME != 0 { 1.25 } else { 1.0 };
                let gain = match d.way {
                    Way::Light => {
                        1.35 * light / (light + 0.12) * (0.65 + 0.5 * drifting) * up.min(1.7)
                    }
                    Way::Garden => {
                        1.15 * light / (light + 0.20) * warm_enough * bleached * lime * up.min(1.5)
                            + 0.35 * strains
                    }
                    Way::Strain => strains,
                    Way::Mud => 1.2 * self.mud[x] / (self.mud[x] + 0.45),
                    Way::Graze => 0.9 * graze / (graze + 0.5 + grazers),
                    Way::Hunt => {
                        // Seizing drifting food as well, a little.
                        (0.95 * prey / (prey + 0.5 + hunters) * (0.6 + 0.6 * c.sting)
                            + 0.25 * strains)
                            * lure
                    }
                    Way::Vent if VENTS.contains(&x) => 1.6,
                    Way::Vent => 0.04,
                };
                let r = gain * fits - l.cost - if at > 60.0 { 0.5 * self.stale } else { 0.0 };
                let r = if r > 0.0 {
                    0.3 * r / (r + 0.3)
                } else {
                    r.max(-0.5)
                };
                // Alike live off the same; and they stand in one another's way.
                let crowd = on[d.way as usize].max(0.0) * if l.swims { 1.4 } else { 1.0 };
                // An alarm in the dark brings what eats the hunter.
                let alarm = match d.glow {
                    Glow::Ring | Glow::Wave | Glow::Points if light < 0.05 => 0.55,
                    _ => 1.0,
                };
                let eaten = match d.way {
                    Way::Light => 0.16 * grazers,
                    Way::Hunt => 0.05 * hunters,
                    _ => 0.17 * hunters,
                } * l.soft
                    * alarm;
                let grown = if r > 0.0 { r * (1.0 - crowd) } else { r };
                self.alive[i].a[x] = (a + a * (grown - 0.03 - eaten)).clamp(0.0, 1.5);
                if !l.swims {
                    lit *= (-0.9 * a * l.h.powf(0.3)).exp();
                    in_flow *= (-0.25 * a).exp();
                }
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
        for i in 0..self.alive.len() {
            let chance = 0.05 * self.alive[i].total.min(1.5) + 0.004;
            if self.dice.roll() < chance {
                self.child(i);
            }
        }
        for weed in [true, false] {
            let most = if weed { MOST_WEEDS } else { MOST_ANIMALS };
            let mut set: Vec<(f32, u32)> = self
                .alive
                .iter()
                .filter(|b| b.c.weed == weed)
                .map(|b| {
                    // Where one way of life has many kinds, its least go
                    // first: they are the most alike.
                    let same =
                        |o: &&Being| o.c.body.form == b.c.body.form && o.c.body.way == b.c.body.way;
                    (
                        b.total / self.alive.iter().filter(same).count() as f32,
                        b.id,
                    )
                })
                .collect();
            if set.len() > most {
                set.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                let out: Vec<u32> = set[..set.len() - most].iter().map(|s| s.1).collect();
                self.alive.retain(|b| !out.contains(&b.id));
            }
        }
        if self.by_chance && f64::from(self.dice.roll()) < STEP / 260.0 {
            let what = self.dice.one_of(&[
                Strike::Impact,
                Strike::Bleaching,
                Strike::IceAge,
                Strike::DeadWater,
            ]);
            self.strike(what);
        }
        self.heat *= 0.995;
        self.dark *= 0.90;
        self.stale *= 0.985;
        if self.steps.is_multiple_of(10) {
            self.read();
        }
    }

    fn child(&mut self, i: usize) {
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
            if weeds == c.weed
                && c.has & bit == 0
                && c.has & needs == needs
                && !barred
                && chance > 0.0
                && dice.roll() < chance * 0.5
            {
                c.has |= bit;
                c.gained = bit;
                break;
            }
        }
        // Where it is at home drifts.
        c.warm = (c.warm + dice.between(-2.5, 2.5)).clamp(-1.8, 31.0);
        c.deep = (c.deep + dice.between(-0.55, 0.55)).clamp(-0.7, 8.7);
        // Its form.
        let can = forms(c.has, c.weed);
        let keep = can.contains(&from.body.form)
            && c.gained == 0
            && dice.roll()
                < if from.body.form == Form::Jelly {
                    0.97
                } else {
                    0.90
                };
        let form = if keep {
            from.body.form
        } else {
            dice.one_of(&can)
        };
        let mut size_step = dice.between(-0.32, 0.36);
        if form != from.body.form {
            // The numbers of a new form come from a living kind that has it;
            // its size and colour partly from its parent.
            let all = models(form, c.has, c.weed);
            if all.is_empty() {
                return;
            }
            let model = dice.one_of(&all);
            let old = c.body;
            c.body = *model;
            c.body.name = "";
            c.body.homes = old.homes;
            c.body.glow = old.glow;
            let mixed = |a: [f32; 3], b: [f32; 3]| [0, 1, 2].map(|k| 0.4 * a[k] + 0.6 * b[k]);
            for k in 0..3 {
                c.body.colours[k] = mixed(old.colours[k], model.colours[k]);
            }
            c.body.tip = mixed(old.tip, model.tip);
            if form != Form::Jelly {
                c.body.tallest = (old.tallest.max(0.01) * model.tallest).sqrt();
            }
            size_step *= 0.5;
        } else if let Some(m) = c.body.medusa {
            let mut roll = || dice.roll();
            let next = medusa::child(&m, &mut roll);
            size_step = (next.across / m.across).ln();
            c.body.medusa = Some(next);
            c.body.tallest = next.tall();
        }
        let weed = c.weed;
        let range = |of: fn(&Dweller) -> f32| bounds(form, weed, of);
        let b = &mut c.body;
        if b.medusa.is_none() {
            b.tallest = drift(b.tallest, size_step, range(|d| d.tallest)).max(0.02);
            b.wide = drift(b.wide, dice.between(-0.14, 0.14), range(|d| d.wide));
            b.thick = drift(b.thick, dice.between(-0.16, 0.16), range(|d| d.thick));
            // Counts jump.
            if dice.roll() < 0.22 {
                let (low, high) = range(|d| f32::from(d.many));
                b.many = if form == Form::Star {
                    // All come from five, and add whole arms.
                    dice.one_of(&[5, 5, 5, 6, 7, 10, 12, 16, 20, 24])
                } else if b.many > 1 {
                    let by = dice.between(0.72, 1.38);
                    let next = (f32::from(b.many) * by).round().clamp(low.max(1.0), high);
                    next as u8
                } else {
                    b.many
                };
            }
            if b.form == Form::Urchin || b.form == Form::Anemone {
                b.many = b.many.min(60);
            }
        }
        // How it feeds.
        let can = ways(c.has, form, weed);
        if !can.contains(&b.way) || dice.roll() < 0.12 {
            b.way = dice.one_of(&can);
        }
        // Arms and armour.
        let bare = matches!(
            form,
            Form::Jelly | Form::Cucumber | Form::SeaPig | Form::Pen
        );
        let hard = c.has & (LIME | SHELL | FIVES | GLASS | HORN) != 0 && !bare;
        let guard = dice.between(-0.13, 0.13);
        c.guard = (c.guard + guard).clamp(0.0, if hard { 1.0 } else { 0.35 });
        let stings = c.has & POLYP != 0;
        c.sting = (c.sting + dice.between(-0.13, 0.13)).clamp(0.0, if stings { 1.0 } else { 0.3 });
        if stings && from.has & POLYP == 0 {
            c.sting = 0.4;
        }
        // Its surface: the numbers it is grown from, and now and then
        // another that the same process makes.
        let dim = ((c.deep - 2.7) / 2.0).clamp(0.0, 1.0);
        change_skin(b.skin, &mut b.traits, dice, size_step, dim, guard);
        change_skin(b.frill, &mut b.frill_traits, dice, size_step, dim, 0.0);
        if form == from.body.form && dice.roll() < 0.035 {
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
        let hue = [0, 1, 2].map(|_| dice.near_one(0.16));
        let dusk =
            ((c.deep - 5.0) / 1.0).clamp(0.0, 1.0) * (1.0 - ((c.deep - 7.3) / 0.8).clamp(0.0, 1.0));
        let night = ((c.deep - 7.3) / 0.8).clamp(0.0, 1.0);
        for colour in b.colours.iter_mut().chain([&mut b.tip]) {
            for k in 0..3 {
                let red = [0.36, 0.05, 0.05][k];
                let pale = [0.42, 0.38, 0.36][k];
                let v = colour[k] * hue[k];
                colour[k] =
                    (v + (red - v) * 0.10 * dusk + (pale - v) * 0.10 * night).clamp(0.015, 0.75);
            }
        }
        // Light of its own.
        let swims = matches!(form, Form::Jelly | Form::Nautilus);
        if !weed {
            let dark = ((c.deep - 4.0) / 2.0).clamp(0.0, 1.0);
            if b.glow == Glow::None {
                let chance = 0.004 + 0.040 * dark + if swims { 0.024 } else { 0.0 };
                if dice.roll() < chance {
                    b.glow = dice.one_of(&[
                        Glow::Wave,
                        Glow::Points,
                        Glow::Ring,
                        Glow::Steady,
                        Glow::Wave,
                    ]);
                    c.has |= GLOW;
                    if c.gained == 0 {
                        c.gained = GLOW;
                    }
                }
            } else if dice.roll() < 0.012 + 0.07 * (1.0 - dark) {
                b.glow = Glow::None;
                c.has &= !GLOW;
            } else if dice.roll() < 0.05 {
                b.glow = dice.one_of(&[Glow::Wave, Glow::Points, Glow::Ring, Glow::Steady]);
            }
        }
        b.size = if swims { Size::Swims } else { Size::Middle };
        let family = if c.gained != 0 {
            capital(&syllable(dice, false))
        } else {
            root(&from.name).to_string()
        };
        c.name = format!("{family}-{}", syllable(dice, true));
        if c.gained != 0 && !self.firsts.contains(&c.gained) {
            self.firsts.push(c.gained);
            let what = invented::ALL
                .iter()
                .find(|a| a.0 == c.gained)
                .map_or("", |a| a.1);
            self.say(format!("{} is the first with {what}", c.name));
        }
        // It starts among its parent, and is tried at the edge and far off.
        let parent = &mut self.alive[i];
        let best = (0..SITES)
            .max_by(|p, q| parent.a[*p].total_cmp(&parent.a[*q]))
            .unwrap_or(0);
        let mut a = vec![0.0; SITES];
        let share = parent.a[best] * 0.1;
        parent.a[best] -= share;
        a[best] = share + 2e-3;
        let step = self.dice.one_of(&[-3i32, -2, -1, 1, 2, 3]);
        let edge = (best as i32 + step).clamp(0, SITES as i32 - 1) as usize;
        a[edge] = a[edge].max(0.01);
        let far = self.dice.below(SITES);
        a[far] = a[far].max(0.01);
        if c.body.way == Way::Vent {
            for x in VENTS {
                a[x] = 0.01;
            }
        }
        let parent = parent.id;
        self.ever += 1;
        self.alive.push(Being {
            id: self.ever,
            parent,
            c,
            a,
            total: 0.05,
        });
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
}
