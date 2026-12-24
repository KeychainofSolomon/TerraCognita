//! Selection on kinds the engine can grow.
//!
//! The sandbox in `descent` lets kinds descend by rule. Here they are
//! selected: a kind spreads where its body earns more than it costs, and
//! dies where it does not. The bodies are the same ones, so whatever wins
//! can be grown by `flora::grow` and could stand in the world.
//!
//! The land is a strip of sites from wet, warm lowland to dry, cool
//! upland. Light comes from above and the taller takes it from the
//! shorter; that alone makes height worth its cost. Fungi live on what
//! plants leave: bare ground, turf, litter, dead wood, living trunks.
//!
//! Nothing in the world uses this. It runs until stopped.

use super::fungi::{self, BARE, LITTER, TRUNK, TURF, WOOD};
use super::{
    Dice, History, Lineage, Member, afloat, builds, capital, invented, rank, root, shape, syllable,
};
use crate::flora::{Build, Feet, Form, Picture, Roots, Stand, Storey, Trunk};
use crate::seed::mix;

/// Sites along the strip.
pub const SITES: usize = 40;
/// The first sites stand in water: open water, then a marsh.
pub const FLOODED: usize = 4;
/// Of those, the sites of open water, too deep to root in.
pub const DEEP: usize = 2;
/// Million years a step.
pub const STEP: f64 = 0.1;
const MOST_PLANTS: usize = 60;
const MOST_FUNGI: usize = 40;

/// A kind, and how much of each site it holds.
#[derive(Clone, Debug)]
pub struct Being {
    pub id: u32,
    pub parent: u32,
    pub m: Member,
    pub a: Vec<f32>,
    pub total: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strike {
    Impact,
    IceAge,
    Drought,
}

/// One reading of the land, for the curves.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub at: f64,
    pub plants: usize,
    pub fungi: usize,
    pub tallest: f32,
    pub cover: f32,
}

pub struct Land {
    pub clock: f64,
    pub alive: Vec<Being>,
    /// Kinds that have died out: name and when, the last few.
    pub log: Vec<(f64, String)>,
    pub readings: Vec<Reading>,
    pub by_chance: bool,
    /// How hard this world pulls, in m/s². A heavier world bears less tree.
    pub gravity: f32,
    /// How many kinds there have ever been.
    pub ever: u32,
    soil: Vec<f32>,
    litter: Vec<f32>,
    deadwood: Vec<f32>,
    cold: f32,
    dry: f32,
    dice: Dice,
    firsts: Vec<String>,
    steps: u64,
}

/// What a body is to the land, worked out from the kind the engine grows.
/// What a body of flesh is good for. One row for each in `flesh_use`.
#[derive(Clone, Copy)]
struct Use {
    /// Water kept in the body.
    store: f32,
    /// Water it gets however dry the ground: rain caught, or mist combed.
    drink: f32,
    guard: f32,
    /// How much more light it takes than a leaf of its size.
    bright: f32,
    /// The least it earns for warmth, however cold its place.
    warm: f32,
}

impl Use {
    const NONE: Self = Self {
        store: 0.0,
        drink: 0.0,
        guard: 0.0,
        bright: 1.0,
        warm: 0.0,
    };
}

fn flesh_use(form: Form) -> Use {
    // Flesh opens its pores by night and works slowly for it.
    let none = Use {
        bright: 0.52,
        guard: 0.3,
        ..Use::NONE
    };
    match form {
        // Cactus and spurge: a season's water in the body.
        Form::Column | Form::Club | Form::Ball => Use { store: 0.5, ..none },
        // Candelabra: tall, with less in each arm.
        Form::Arms => Use { store: 0.3, ..none },
        // A dish that catches the rain.
        Form::Cup => Use {
            drink: 0.5,
            store: 0.2,
            ..none
        },
        // A net that combs water out of mist.
        Form::Veil => Use { drink: 0.6, ..none },
        // A lattice: wind goes through it, light comes in from all sides.
        Form::Cage => Use {
            bright: 0.72,
            ..none
        },
        // Flat on the ground, in the ground's own warmth.
        Form::Star => Use { warm: 0.6, ..none },
        // Nothing eats it.
        Form::Spines => Use {
            guard: 1.0,
            store: 0.25,
            ..none
        },
        _ => none,
    }
}

/// The measures of each body of flesh: how tall in metres, how wide, how
/// tall against thick, how many stems.
type Span = (f32, f32);
type FleshRow = (Form, Span, Span, Span, (u8, u8));
const FLESH: [FleshRow; 10] = [
    (Form::Column, (1.0, 14.0), (0.2, 0.4), (7.0, 20.0), (1, 1)),
    (Form::Club, (0.5, 8.0), (0.25, 0.5), (9.0, 16.0), (3, 7)),
    (Form::Ball, (0.05, 1.2), (0.4, 0.6), (8.0, 8.0), (1, 1)),
    (Form::Arms, (0.5, 9.0), (0.6, 1.1), (7.0, 14.0), (4, 7)),
    (Form::Cup, (0.2, 2.5), (0.5, 1.4), (8.0, 8.0), (1, 1)),
    (Form::Veil, (0.5, 6.0), (0.3, 0.5), (7.0, 14.0), (1, 1)),
    (Form::Cage, (0.3, 5.0), (0.38, 0.55), (9.0, 16.0), (1, 1)),
    (Form::Star, (0.05, 0.4), (0.7, 1.1), (8.0, 8.0), (1, 1)),
    (Form::Spines, (0.2, 3.0), (0.3, 0.7), (14.0, 30.0), (1, 1)),
    (Form::Jelly, (0.05, 0.5), (0.8, 1.6), (8.0, 8.0), (2, 5)),
];

/// Makes a child a body of flesh: its parent's, a little changed, or
/// another from the table.
fn flesh(c: &mut Member, from: &Member, dice: &mut Dice) {
    let was = FLESH
        .iter()
        .find(|row| from.kind.build == Build::Cap && row.0 == from.kind.form);
    let same = was.filter(|_| dice.roll() < 0.8);
    let row = *same.unwrap_or(&FLESH[dice.below(FLESH.len())]);
    let (form, tall, wide, slender, stems) = row;
    let mut keep = |was: f32, span: (f32, f32)| {
        if same.is_some() {
            (was * dice.between(0.8, 1.25)).clamp(span.0, span.1)
        } else {
            dice.between(span.0, span.1)
        }
    };
    let old = from.kind;
    let k = &mut c.kind;
    k.build = Build::Cap;
    k.form = form;
    k.tallest = keep(old.tallest, tall);
    k.slender = keep(old.slender, slender);
    let across = keep(old.crown.0, wide);
    k.crown = match form {
        Form::Ball => (across, dice.between(0.9, 1.3), 0.0),
        Form::Star => (across, 1.0, 0.0),
        Form::Veil => (across, dice.between(0.12, 0.2), 0.8),
        _ => (across, 0.0, 0.0),
    };
    k.stems = stems.0 + dice.below(usize::from(stems.1 - stems.0) + 1) as u8;
    k.storey = match k.tallest {
        t if t < 0.6 => Storey::Herb,
        t if t < 5.0 => Storey::Brush,
        _ => Storey::Under,
    };
    k.on = Stand::Floor;
    k.feet = if form == Form::Jelly {
        Feet::Wading
    } else {
        Feet::Dry
    };
    k.trunk = Trunk::NONE;
    k.bloom = ([0.0; 3], 0.0);
    if same.is_none() {
        // Green flesh, greyer or bluer by chance.
        let hue = dice.between(0.8, 1.3);
        k.foliage = [0.10 * hue, 0.17, 0.09 + 0.06 * dice.roll()];
        k.bark = k.foliage;
    }
    c.light = 0;
}

struct Body {
    /// How well it is guarded from what eats it, from 0 to 1.
    guard: f32,
    drink: f32,
    bright: f32,
    warm: f32,
    /// Metres through the trunk; 0 where there is none.
    girth: f32,
    /// How much of a dry spell the water in its trunk makes good, from 0.
    store: f32,
    h: f32,
    leaf: f32,
    crown: f32,
    thick: f32,
    sigma: f32,
    woody: bool,
    root: f32,
    /// How well its roots take the food of the soil.
    forage: f32,
    cost: f32,
}

fn body(m: &Member) -> Body {
    let k = &m.kind;
    let woody = matches!(
        k.build,
        Build::Grown | Build::Whorled | Build::Bush | Build::Cane
    ) || (k.build == Build::Rosette && k.storey != Storey::Herb);
    // Leaf held over a square metre of its ground, and how wide the crown is against its height.
    let (leaf, crown) = match k.build {
        Build::Grown => (2.0 + 9.0 * k.crown.1 * k.dense, (2.0 * k.crown.0).min(1.3)),
        Build::Whorled => (2.5 + 5.0 * k.crown.1, (2.0 * k.crown.0).min(1.0)),
        Build::Bush => (2.5 * k.dense.max(0.7), 0.9),
        Build::Cane => (1.8, 0.4),
        Build::Rosette => (2.2, 0.8),
        Build::Tuft => (1.0 + 1.6 * k.crown.2, 0.6),
        Build::Pad => (1.0, 1.0),
        _ => (0.5 + 0.2 * k.crown.0.min(3.0), 1.0),
    };
    let thick: f32 = match k.leaf {
        Picture::Needle | Picture::Tuft | Picture::Thick => 0.75,
        Picture::Blades | Picture::Feather => 0.45,
        Picture::Broad | Picture::Large | Picture::Hanging => 0.15,
        _ => 0.3,
    };
    let sigma = match m.light {
        1 => 0.85,
        2 => 0.5,
        _ => 0.15,
    };
    // What its roots reach: water by going deep, the food of the soil by
    // running wide and shallow. All root is paid for below.
    let roots = k.roots;
    let root = roots.share * (0.4 + 2.2 * roots.deep);
    let forage = roots.share * roots.wide * (1.0 - 0.6 * roots.deep);
    let stem = if woody {
        // The stout pay more for each metre than the slender.
        0.03 * k.tallest.powf(0.72) * (40.0 / k.slender.clamp(3.5, 140.0)).powf(0.5)
    } else {
        0.09 * k.tallest.powf(1.15)
    };
    // Flesh: no leaves, water in a green body. Each body has its use.
    let fleshy = !m.fungus && k.build == Build::Cap;
    let use_of = if fleshy { flesh_use(k.form) } else { Use::NONE };
    let (leaf, thick) = if fleshy { (1.3, 0.9) } else { (leaf, thick) };
    let stem = if fleshy {
        0.045 * k.tallest.powf(0.9)
    } else {
        stem * (1.0 + 0.8 * k.trunk.swell)
    };
    let cost = 0.07 * leaf * (1.0 + 0.8 * thick)
        + 0.3 * roots.share
        + 0.05 * k.trunk.thorns
        + 0.04 * roots.wall
        + 0.05 * roots.stand
        + 0.05 * roots.hang
        + stem
        + 0.004 * m.has.count_ones() as f32
        + if k.bloom.1 > 0.0 { 0.02 } else { 0.0 };
    // A trunk: how thick, in metres, and what that is good for.
    let trunk = matches!(k.build, Build::Grown | Build::Whorled)
        || (k.build == Build::Rosette && k.storey != Storey::Herb);
    let girth = if trunk { k.tallest / k.slender } else { 0.0 };
    // Water kept in the wood, by how thick the trunk is against its height.
    let store = if trunk {
        (0.12 * (40.0 / k.slender - 1.0) + 0.3 * k.trunk.swell).clamp(0.0, 0.6)
    } else {
        use_of.store
    };
    // How well it is guarded from what eats it.
    let guard = if fleshy {
        use_of.guard
    } else if trunk {
        k.trunk.thorns
    } else {
        0.3 * thick
    };
    Body {
        guard,
        drink: use_of.drink,
        bright: use_of.bright,
        warm: use_of.warm,
        girth,
        store,
        h: k.tallest,
        leaf,
        crown,
        thick,
        sigma,
        woody,
        root,
        forage,
        cost,
    }
}

impl Land {
    pub fn new(seed: u64) -> Self {
        let mut dice = Dice(mix(seed ^ 0x5e1e_c7ed));
        // The founders are the sandbox's: a mat on wet ground and a crust.
        let none = History {
            begins: 1.0,
            step: 1.0,
            events: Vec::new(),
        };
        let plants = Lineage::new(seed, none);
        let moulds = Lineage::fungi(seed, &plants);
        let mut land = Self {
            clock: 0.0,
            alive: Vec::new(),
            log: Vec::new(),
            readings: Vec::new(),
            by_chance: true,
            gravity: 9.81,
            ever: 0,
            soil: vec![0.05; SITES],
            litter: vec![0.0; SITES],
            deadwood: vec![0.0; SITES],
            cold: 0.0,
            dry: 0.0,
            dice: Dice(dice.0),
            firsts: Vec::new(),
            steps: 0,
        };
        let _ = dice.roll();
        for (founder, share) in [
            (plants.members[0].clone(), 0.2),
            (moulds.members[0].clone(), 0.1),
        ] {
            let mut m = founder;
            m.parent = None;
            m.since = 0.0;
            m.until = None;
            let mut a = vec![0.0; SITES];
            a[..4].fill(share);
            land.ever += 1;
            land.alive.push(Being {
                id: land.ever,
                parent: 0,
                m,
                a,
                total: 4.0 * share,
            });
        }
        land.say("Life reaches the land: a green mat and a rotting crust".into());
        land
    }

    fn say(&mut self, text: String) {
        self.log.push((self.clock, text));
        if self.log.len() > 60 {
            self.log.remove(0);
        }
    }

    pub fn wet(&self, x: usize) -> f32 {
        let along = x as f32 / (SITES - 1) as f32;
        (1.0 - 0.92 * along - self.dry + 0.05 * (self.clock as f32 * 0.03 + x as f32).sin())
            .clamp(0.03, 1.0)
    }

    pub fn warm(&self, x: usize) -> f32 {
        let along = x as f32 / (SITES - 1) as f32;
        25.0 - 17.0 * along - self.cold + 2.5 * (self.clock as f32 * 0.011).sin()
    }

    pub fn step(&mut self) {
        self.clock += STEP;
        self.steps += 1;
        let bodies: Vec<Option<Body>> = self
            .alive
            .iter()
            .map(|b| (!b.m.fungus).then(|| body(&b.m)))
            .collect();
        let n = self.alive.len();
        for x in 0..SITES {
            let (w, t) = (self.wet(x), self.warm(x));
            // Plants here, tallest first.
            let mut here: Vec<usize> = (0..n)
                .filter(|i| bodies[*i].is_some() && self.alive[*i].a[x] > 1e-6)
                .collect();
            here.sort_by(|p, q| {
                let (hp, hq) = (
                    bodies[*p].as_ref().map_or(0.0, |b| b.h),
                    bodies[*q].as_ref().map_or(0.0, |b| b.h),
                );
                hq.total_cmp(&hp).then(p.cmp(q))
            });
            let mut trees = 0.0;
            let mut on_trunks = 0.0;
            for i in 0..n {
                if self.alive[i].m.fungus && self.alive[i].m.light == TRUNK {
                    on_trunks += self.alive[i].a[x];
                }
            }
            let browse = 0.3 * self.readings.last().map_or(0.0, |r| r.cover.min(1.0));
            let mut light = 1.0f32;
            let mut cover = 0.0;
            let mut growth = Vec::with_capacity(here.len());
            for &i in &here {
                let b = bodies[i].as_ref().expect("a plant");
                let m = &self.alive[i].m;
                let a = self.alive[i].a[x];
                let has = |bit: u16| m.has & bit != 0;
                let pmax = (1.0 - 0.55 * b.sigma) * (1.0 - 0.35 * b.thick);
                let half = 0.03 + 0.45 * (1.0 - b.sigma);
                let earn = b.bright * pmax * light / (light + half);
                let need = b.leaf * (1.0 - 0.6 * b.thick) * (0.5 + 0.5 * light);
                let reach = 0.42 + 1.6 * b.root;
                let mut water = (3.2 * w * reach / (need + 0.05)).min(1.0);
                water = water.max(b.drink);
                water += b.store * (1.0 - water);
                if !has(invented::UPRIGHT) && w < 0.75 {
                    water *= 0.08;
                }
                let heat = (-((t - m.lives[0].0) / 8.5).powi(2)).exp().max(b.warm);
                let food = (0.45 + 0.55 * self.soil[x]) * (0.75 + 0.9 * b.forage).min(1.25);
                let mut gain = 2.0 * earn * b.leaf * water * heat * food;
                if !has(invented::SEED) && w < 0.55 {
                    gain *= 0.25;
                }
                // Something eats what is low and unguarded, the more the
                // more there is to eat. Nothing that eats is simulated.
                gain *= 1.0 - browse * (1.0 - b.guard) * (4.0 / b.h.max(4.0));
                // Standing water drowns roots that are not made for it; what
                // is made for it pays for that on dry ground; what floats
                // lives nowhere else.
                gain *= match m.kind.feet {
                    Feet::Dry if x < DEEP => 0.0,
                    // A foot held above the water drowns less.
                    Feet::Dry if x < FLOODED => 0.25 + 0.6 * m.kind.roots.stand,
                    Feet::Wading if x < DEEP => 0.15,
                    Feet::Wading if x >= FLOODED && w < 0.5 => 0.45,
                    Feet::Afloat if x >= FLOODED => 0.0,
                    _ => 1.0,
                };
                // Frost kills thin leaves; needles and thick leaves stand it.
                if t < 2.0 && b.thick < 0.5 {
                    gain *= 0.5;
                }
                let mut r = gain - b.cost;
                r = if r > 0.0 {
                    0.3 * r / (r + 0.3)
                } else {
                    r.max(-0.5)
                };
                if has(invented::FLOWER) {
                    r += 0.05 * (1.0 - a.min(1.0));
                }
                // Crowding by those of like height.
                let mut crowd = 0.0;
                for &o in &here {
                    let other = bodies[o].as_ref().expect("a plant");
                    let q = other.h / b.h;
                    if q > 0.5 && q < 2.0 {
                        crowd += self.alive[o].a[x] * other.crown;
                    }
                }
                let on_it = if b.woody && b.h > 3.0 {
                    0.3 * on_trunks
                } else {
                    0.0
                };
                // A trunk bears only so much height before it bends under
                // its own weight: with the thickness to the power of two
                // thirds, and less where the world pulls harder. The stout
                // also die more slowly.
                let mut death = 0.035 + on_it;
                if b.girth > 0.0 {
                    // Walls of root and props from the boughs hold it up.
                    let held = 1.0 + 0.35 * m.kind.roots.wall + 0.25 * m.kind.roots.hang;
                    let bears =
                        held * 48.0 * b.girth.powf(2.0 / 3.0) * (9.81 / self.gravity).cbrt();
                    death += 0.3 * (b.h / bears - 1.0).max(0.0);
                    death -= 0.012 * (1.0 - (b.h / b.girth / 45.0).min(1.0));
                }
                let grown = if r > 0.0 { r * (1.0 - crowd) } else { r };
                growth.push((i, a * (grown - death)));
                light *= (-1.2 * b.leaf * a * b.crown).exp();
                cover += a * b.crown;
                self.litter[x] += a * b.leaf * 0.02;
                if b.h > 0.5 {
                    self.deadwood[x] += a * b.h.powf(0.6) * 0.004 * if b.woody { 1.0 } else { 0.2 };
                }
                if b.woody && b.h > 3.0 {
                    trees += a;
                }
            }
            let shaded = light < 0.4;
            // Fungi here, each on what it lives on.
            let mut on = [0.0f32; 5];
            for i in 0..n {
                if self.alive[i].m.fungus {
                    on[self.alive[i].m.light as usize] += self.alive[i].a[x];
                }
            }
            for i in 0..n {
                if !self.alive[i].m.fungus {
                    continue;
                }
                let a = self.alive[i].a[x];
                if a <= 1e-6 {
                    continue;
                }
                let m = &self.alive[i].m;
                let has = |bit: u16| m.has & bit != 0;
                let heat = (-((t - m.lives[0].0) / 11.0).powi(2)).exp();
                let fed = has(fungi::invented::PARTNER);
                let damp = if fed { 1.0 } else { (w / 0.6).min(1.0) };
                let tall = (m.kind.tallest / 0.01).max(1.0).log10();
                let carry = 1.0
                    + 0.12 * tall
                    + if has(fungi::invented::STENCH) && shaded {
                        0.25
                    } else {
                        0.0
                    }
                    + if has(fungi::invented::GLOW) && shaded && w > 0.5 {
                        0.2
                    } else {
                        0.0
                    }
                    + if has(fungi::invented::SPLASH) && w > 0.6 {
                        0.15
                    } else {
                        0.0
                    }
                    - 0.02 * m.kind.tallest.powf(0.7);
                let meal = match m.light {
                    BARE => {
                        if w < 0.5 && !fed {
                            0.0
                        } else {
                            0.35 * (1.0 - cover).max(0.0)
                        }
                    }
                    TURF => self.litter[x] * if shaded { 0.3 } else { 1.0 },
                    LITTER => self.litter[x] * if shaded { 1.0 } else { 0.3 },
                    WOOD => self.deadwood[x],
                    _ => trees,
                };
                let r = 0.7 * meal / (meal + 0.4) * damp * heat * carry
                    - 0.10
                    - 0.004 * m.has.count_ones() as f32;
                let ate = a * 0.25 * damp;
                match m.light {
                    TURF | LITTER => {
                        let took = self.litter[x].min(ate);
                        self.litter[x] -= took;
                        self.soil[x] = (self.soil[x] + took * 0.5).min(1.0);
                    }
                    WOOD => {
                        let took = self.deadwood[x].min(ate * 0.5);
                        self.deadwood[x] -= took;
                        self.soil[x] = (self.soil[x] + took * 0.5).min(1.0);
                    }
                    BARE => self.soil[x] = (self.soil[x] + a * 0.004).min(1.0),
                    _ => {}
                }
                let crowd = on[m.light as usize];
                let grown = if r > 0.0 { r * (1.0 - crowd) } else { r };
                self.alive[i].a[x] = (a + a * grown).max(0.0);
            }
            for (i, da) in growth {
                self.alive[i].a[x] = (self.alive[i].a[x] + da).clamp(0.0, 1.5);
            }
            self.deadwood[x] *= 0.99;
            self.litter[x] *= 0.97;
            self.soil[x] *= 0.995;
        }
        // Spreading to neighbouring ground, and counting.
        for (i, being) in self.alive.iter_mut().enumerate() {
            let far = match &bodies[i] {
                Some(b) => {
                    1 + usize::from(being.m.has & invented::SEED != 0)
                        + usize::from(b.h > 8.0)
                        + 2 * usize::from(being.m.has & invented::FLOWER != 0)
                }
                None => 2 + usize::from(being.m.kind.tallest > 0.05),
            };
            let from = being.a.clone();
            let mut total = 0.0;
            for (x, held) in from.iter().enumerate() {
                total += held;
                if *held > 0.02 {
                    for y in x.saturating_sub(far)..=(x + far).min(SITES - 1) {
                        if being.a[y] < 3e-4 {
                            being.a[y] = 3e-4;
                        }
                    }
                }
            }
            being.total = total;
        }
        self.alive.retain(|b| b.total >= 2e-3);
        self.reseed();
        // Children.
        for i in 0..self.alive.len() {
            let chance = 0.05 * self.alive[i].total.min(1.5) + 0.004;
            if self.dice.roll() < chance {
                self.child(i);
            }
        }
        for fungus in [false, true] {
            let most = if fungus { MOST_FUNGI } else { MOST_PLANTS };
            let mut set: Vec<(f32, u32)> = self
                .alive
                .iter()
                .filter(|b| b.m.fungus == fungus)
                .map(|b| (b.total, b.id))
                .collect();
            if set.len() > most {
                set.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                let out: Vec<u32> = set[..set.len() - most].iter().map(|s| s.1).collect();
                self.alive.retain(|b| !out.contains(&b.id));
            }
        }
        if self.by_chance && f64::from(self.dice.roll()) < STEP / 320.0 {
            let what = self
                .dice
                .one_of(&[Strike::Impact, Strike::IceAge, Strike::Drought]);
            self.strike(what);
        }
        self.cold *= 0.997;
        self.dry *= 0.997;
        if self.steps.is_multiple_of(10) {
            self.read();
        }
    }

    /// Nothing must end a run: life comes ashore again.
    fn reseed(&mut self) {
        for fungus in [false, true] {
            if self.alive.iter().any(|b| b.m.fungus == fungus) {
                continue;
            }
            let fresh = Self::new(self.dice.0 ^ self.steps);
            if let Some(mut b) = fresh.alive.into_iter().find(|b| b.m.fungus == fungus) {
                self.ever += 1;
                b.id = self.ever;
                b.m.since = self.clock;
                self.alive.push(b);
                if !fungus {
                    self.say("The land is bare. A green mat comes ashore again".into());
                }
            }
        }
    }

    fn child(&mut self, i: usize) {
        let from = self.alive[i].m.clone();
        let dice = &mut self.dice;
        let mut c = from.clone();
        c.gained = 0;
        c.generation += 1;
        c.since = self.clock;
        let table: &[(u16, &str, u16, f32)] = if from.fungus {
            &fungi::invented::ALL
        } else {
            &invented::ALL
        };
        for (bit, _, needs, chance) in table {
            if c.has & bit == 0
                && c.has & needs == *needs
                && *chance > 0.0
                && dice.roll() < chance * 0.6
            {
                c.has |= bit;
                c.gained = *bit;
                break;
            }
        }
        // Where it is at home drifts.
        c.lives[0].0 = (c.lives[0].0 + dice.between(-3.0, 3.0)).clamp(-8.0, 32.0);
        c.lives[1].0 = (c.lives[1].0 + dice.between(-0.1, 0.1)).clamp(0.05, 0.95);
        // Roots come with the stem, and drift like any other measure.
        if !from.fungus && c.has & invented::STEM != 0 {
            let r = &mut c.kind.roots;
            if r.share <= 0.0 {
                *r = Roots {
                    deep: 0.3,
                    wide: 1.0,
                    share: 0.15,
                    ..Roots::NONE
                };
            }
            r.deep = (r.deep + dice.between(-0.12, 0.12)).clamp(0.0, 1.0);
            r.wide = (r.wide + dice.between(-0.25, 0.25)).clamp(0.4, 2.5);
            r.share = (r.share + dice.between(-0.05, 0.05)).clamp(0.04, 0.7);
            r.mossy = c.lives[1].0 > 0.6 || c.light == 1;
            // The odd ways of rooting come and go in steps.
            for odd in [&mut r.wall, &mut r.stand, &mut r.hang] {
                if dice.roll() < 0.12 {
                    *odd = (*odd + dice.between(-0.3, 0.35)).clamp(0.0, 1.0);
                    if *odd < 0.15 {
                        *odd = 0.0;
                    }
                }
            }
        }
        if from.fungus {
            if dice.roll() < 0.2 {
                c.light = dice.below(5) as u8;
            }
            let can = fungi::forms(c.has, c.light);
            let form = if can.contains(&from.kind.form) && dice.roll() < 0.6 {
                from.kind.form
            } else {
                dice.one_of(&can)
            };
            fungi::shape(&mut c, &from, form, dice);
            fungi::settle(&mut c);
        } else if (from.kind.build == Build::Cap && dice.roll() < 0.93)
            || (c.has & invented::SEED != 0 && rank(from.kind.storey) <= 2 && dice.roll() < 0.012)
        {
            flesh(&mut c, &from, dice);
            c.settle();
        } else {
            c.kind.form = Form::Plain;
            if dice.roll() < 0.2 {
                c.light = dice.below(3) as u8;
            }
            // One storey at a time, up or down, where its inventions let it.
            let all = [
                Storey::Herb,
                Storey::Brush,
                Storey::Under,
                Storey::Canopy,
                Storey::Giant,
            ];
            let now = rank(from.kind.storey);
            // What floats has no stem to raise: it must root in the marsh
            // as a herb before anything of its line can grow tall.
            let adrift = from.kind.feet == Feet::Afloat;
            let aim = if adrift {
                0
            } else if dice.roll() < 0.3 {
                (now + if dice.roll() < 0.65 { 1 } else { -1 }).clamp(0, 4)
            } else {
                now
            };
            let mut storey = all[aim as usize];
            let mut can = builds(c.has, storey);
            if can.is_empty() {
                storey = from.kind.storey;
                can = builds(c.has, storey);
            }
            if can.is_empty() {
                return;
            }
            let build = if can.contains(&from.kind.build) && dice.roll() < 0.7 {
                from.kind.build
            } else {
                dice.one_of(&can)
            };
            shape(&mut c, &from, storey, build, dice);
            // How thick the trunk is against its height is handed down
            // with small changes, wherever the build stays the same.
            if build == from.kind.build
                && matches!(build, Build::Grown | Build::Whorled | Build::Bush)
            {
                c.kind.slender = (from.kind.slender * dice.between(0.84, 1.19)).clamp(3.5, 140.0);
            }
            // What is odd about a trunk comes and goes in steps.
            if matches!(build, Build::Grown | Build::Whorled) {
                let t = &mut c.kind.trunk;
                if dice.roll() < 0.2 {
                    t.swell = (t.swell + dice.between(-0.25, 0.3)).clamp(0.0, 1.0);
                    t.at = (t.at + dice.between(-0.08, 0.08)).clamp(0.04, 0.4);
                    if t.swell < 0.1 {
                        t.swell = 0.0;
                    }
                }
                if dice.roll() < 0.2 {
                    t.thorns = (t.thorns + dice.between(-0.25, 0.3)).clamp(0.0, 1.0);
                    if t.thorns < 0.1 {
                        t.thorns = 0.0;
                    }
                }
            } else {
                c.kind.trunk = Trunk::NONE;
            }
            // Feet for water are kept by most children and come up now and
            // then in the rest. Floating takes its invention.
            let floats = c.has & invented::FLOAT != 0
                && (c.gained == invented::FLOAT
                    || dice.roll()
                        < if from.kind.feet == Feet::Afloat {
                            0.8
                        } else {
                            0.05
                        });
            let wades = adrift
                || dice.roll()
                    < if from.kind.feet == Feet::Wading {
                        0.85
                    } else {
                        0.06
                    };
            if floats && rank(storey) == 0 {
                afloat(&mut c, dice);
            } else if wades {
                c.kind.feet = Feet::Wading;
                if rank(storey) >= 2 {
                    c.kind.on = Stand::Shore;
                    c.kind.stilts = true;
                } else {
                    c.kind.on = Stand::Marsh;
                }
            }
            if matches!(storey, Storey::Canopy | Storey::Giant) {
                c.light = 2;
            }
            c.settle();
        }
        let family = if c.gained != 0 {
            capital(&syllable(dice, false))
        } else {
            root(&from.name).to_string()
        };
        c.name = format!("{family}-{}", syllable(dice, true));
        if c.gained != 0 {
            let name = table.iter().find(|t| t.0 == c.gained).map_or("", |t| t.1);
            let key = format!("{}{name}", if c.fungus { "f" } else { "p" });
            if !self.firsts.contains(&key) {
                self.firsts.push(key);
                let who = if c.fungus { "fungus" } else { "plant" };
                self.say(format!("{} is the first {who} with {name}", c.name));
            }
        }
        // It starts beside its parent, and is tried at the edge of its parent's ground.
        let parent = &mut self.alive[i];
        let mut best = 0;
        for x in 1..SITES {
            if parent.a[x] > parent.a[best] {
                best = x;
            }
        }
        let mut a = vec![0.0; SITES];
        let near = best.saturating_sub(1)..=(best + 1).min(SITES - 1);
        for (to, held) in a[near.clone()].iter_mut().zip(&mut parent.a[near]) {
            let share = *held * 0.1;
            *to = share + 1e-3;
            *held -= share;
        }
        let mut edge = best;
        while edge < SITES - 1 && parent.a[edge] > 0.03 {
            edge += 1;
        }
        let far = self.dice.below(SITES);
        for x in [edge, (edge + 1).min(SITES - 1), far] {
            a[x] = a[x].max(0.01);
        }
        let parent_id = parent.id;
        self.ever += 1;
        self.alive.push(Being {
            id: self.ever,
            parent: parent_id,
            m: c,
            a,
            total: 0.05,
        });
    }

    pub fn strike(&mut self, what: Strike) {
        match what {
            Strike::Impact => {
                let before = self.alive.len();
                let mut keep = Vec::new();
                for b in &self.alive {
                    let sites = b.a.iter().filter(|a| **a > 0.02).count() as f32;
                    let narrow = 1.0 - (sites / 20.0).min(1.0);
                    let large = ((b.m.kind.tallest / 0.05).max(1.0).log10() / 3.0).min(1.0);
                    let risk = if b.m.fungus {
                        0.15 + 0.2 * narrow
                    } else {
                        0.35 + 0.4 * large + 0.2 * narrow
                    };
                    keep.push(self.dice.roll() >= risk);
                }
                let mut k = keep.into_iter();
                self.alive.retain(|_| k.next().unwrap_or(true));
                for b in &mut self.alive {
                    for a in &mut b.a {
                        *a *= 0.1;
                    }
                }
                for x in 0..SITES {
                    self.deadwood[x] += 0.6;
                    self.litter[x] += 0.5;
                }
                self.cold += 6.0;
                let after = self.alive.len();
                self.say(format!(
                    "An impact. {} of {before} kinds end at once",
                    before - after
                ));
            }
            Strike::IceAge => {
                self.cold += 11.0;
                self.say("An ice age begins".into());
            }
            Strike::Drought => {
                self.dry += 0.4;
                self.say("A long drought begins".into());
            }
        }
    }

    fn read(&mut self) {
        let plants = self.alive.iter().filter(|b| !b.m.fungus);
        let tallest = plants
            .clone()
            .filter(|b| b.total > 0.05)
            .map(|b| b.m.kind.tallest)
            .fold(0.0, f32::max);
        let cover = plants.clone().map(|b| b.total).sum::<f32>() / SITES as f32;
        self.readings.push(Reading {
            at: self.clock,
            plants: plants.count(),
            fungi: self.alive.iter().filter(|b| b.m.fungus).count(),
            tallest,
            cover,
        });
        if self.readings.len() > 2000 {
            let mut n = 0;
            self.readings.retain(|_| {
                n += 1;
                n % 2 == 0
            });
        }
    }

    /// In a few words, where a plant is at home: its warmth, its water, its light.
    pub fn home(b: &Being) -> String {
        let m = &b.m;
        if m.fungus {
            return String::new();
        }
        let warmth = match m.lives[0].0 {
            t if t < 8.0 => "of the cold",
            t if t < 17.0 => "of mild country",
            _ => "of the warm",
        };
        let water = match m.kind.feet {
            Feet::Afloat => "afloat",
            Feet::Wading => "feet in water",
            Feet::Dry if m.lives[1].0 < 0.4 => "dry ground",
            Feet::Dry => "moist ground",
        };
        let light = match m.light {
            1 => ", in shade",
            0 => ", in the open",
            _ => "",
        };
        let roots = m.kind.roots;
        let tree = matches!(m.kind.build, Build::Grown | Build::Whorled);
        let odd_roots = format!(
            "{}{}{}",
            if tree && roots.wall > 0.0 {
                ", walls of root"
            } else {
                ""
            },
            if m.kind.build == Build::Grown && roots.stand > 0.0 {
                ", stands on its roots"
            } else {
                ""
            },
            if m.kind.build == Build::Grown && roots.hang > 0.0 {
                ", roots from its boughs"
            } else {
                ""
            }
        );
        let root = if roots.share <= 0.0 {
            String::new()
        } else {
            format!(
                " · roots {}, {:.0}% of it",
                if roots.deep > 0.6 {
                    "deep"
                } else if roots.deep < 0.3 {
                    "shallow"
                } else {
                    "middling"
                },
                roots.share * 100.0
            ) + &odd_roots
        };
        let trunk = if matches!(m.kind.build, Build::Grown | Build::Whorled) {
            let odd = m.kind.trunk;
            format!(
                " · trunk {:.2} m thick{}{}",
                m.kind.tallest / m.kind.slender,
                if odd.swell > 0.0 { ", swollen" } else { "" },
                if odd.thorns > 0.0 { ", thorned" } else { "" }
            )
        } else if m.kind.build == Build::Cap {
            format!(
                " · flesh: {}",
                match m.kind.form {
                    Form::Column => "a column",
                    Form::Club => "clubs",
                    Form::Ball => "a ball",
                    Form::Arms => "arms",
                    Form::Cup => "a cup for rain",
                    Form::Veil => "a veil for mist",
                    Form::Cage => "a cage",
                    Form::Star => "a star on the ground",
                    Form::Spines => "spines",
                    Form::Jelly => "jelly",
                    _ => "a body",
                }
            )
        } else {
            String::new()
        };
        format!("{warmth}, {water}{light}{root}{trunk}")
    }

    /// The kinds that hold most land, plants or fungi: first the one that
    /// leads each way of being built, so that what is shown together
    /// differs, then the leader of every family not yet shown.
    pub fn leading(&self, fungus: bool) -> Vec<&Being> {
        let mut all: Vec<&Being> = self.alive.iter().filter(|b| b.m.fungus == fungus).collect();
        all.sort_by(|a, b| b.total.total_cmp(&a.total).then(a.id.cmp(&b.id)));
        let look = |b: &Being| {
            let k = &b.m.kind;
            (
                k.build as u8,
                k.storey as u8,
                k.form as u8,
                k.feet as u8,
                k.leaf as u8,
            )
        };
        let mut looks = Vec::new();
        let mut out: Vec<&Being> = Vec::new();
        for &b in &all {
            if !looks.contains(&look(b)) {
                looks.push(look(b));
                out.push(b);
            }
        }
        let mut seen: Vec<&str> = out.iter().map(|b| root(&b.m.name)).collect();
        for b in all {
            let family = root(&b.m.name);
            if !seen.contains(&family) {
                seen.push(family);
                out.push(b);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flora::grow;

    #[test]
    fn the_same_seed_gives_the_same_history() {
        let run = |seed| {
            let mut land = Land::new(seed);
            for _ in 0..3000 {
                land.step();
            }
            land.alive
                .iter()
                .map(|b| (b.id, b.m.name.clone(), b.total))
                .collect::<Vec<_>>()
        };
        assert_eq!(run(4), run(4));
        assert_ne!(run(4), run(5));
    }

    #[test]
    fn trees_arise_by_selection_and_every_kind_can_be_grown() {
        let mut with_trees = 0;
        let mut odd = (0, 0, 0);
        for seed in 1..=5 {
            let mut land = Land::new(seed);
            land.by_chance = false;
            let mut first_tree = None;
            let mut tallest: f32 = 0.0;
            for step in 0..20_000 {
                land.step();
                let top = land.readings.last().map_or(0.0, |r| r.tallest);
                tallest = tallest.max(top);
                if first_tree.is_none() && top > 5.0 {
                    first_tree = Some(f64::from(step) * STEP);
                }
            }
            let last = land.readings.last().expect("a reading");
            println!(
                "seed {seed}: first tree {first_tree:?}; tallest ever {tallest:.1} m, now {:.1} m; {} plants, {} fungi, cover {:.2}; {} kinds ever",
                last.tallest, last.plants, last.fungi, last.cover, land.ever
            );
            with_trees += usize::from(first_tree.is_some());
            let mut thin: Vec<f32> = land
                .alive
                .iter()
                .filter(|b| matches!(b.m.kind.build, Build::Grown | Build::Whorled))
                .map(|b| b.m.kind.slender)
                .collect();
            thin.sort_by(f32::total_cmp);
            let count = |f: &dyn Fn(&&Being) -> bool| land.alive.iter().filter(f).count();
            let fleshy = count(&|b| !b.m.fungus && b.m.kind.build == Build::Cap);
            let swollen = count(&|b| b.m.kind.trunk.swell > 0.0);
            let thorned = count(&|b| b.m.kind.trunk.thorns > 0.0);
            let land_of = |flesh: bool| -> f32 {
                land.alive
                    .iter()
                    .filter(|b| !b.m.fungus && (!flesh || b.m.kind.build == Build::Cap))
                    .map(|b| b.total)
                    .sum()
            };
            let mut forms: Vec<String> = land
                .alive
                .iter()
                .filter(|b| !b.m.fungus && b.m.kind.build == Build::Cap)
                .map(|b| format!("{:?}", b.m.kind.form))
                .collect();
            forms.sort();
            forms.dedup();
            println!(
                "    {fleshy} kinds of flesh on {:.0}% of the plants' land ({}), {swollen} with a swollen trunk, {thorned} with thorns",
                100.0 * land_of(true) / land_of(false).max(1e-6),
                forms.join(" ")
            );
            let trees = |f: &dyn Fn(&Roots) -> bool| {
                land.alive
                    .iter()
                    .filter(|b| b.m.kind.build == Build::Grown && f(&b.m.kind.roots))
                    .count()
            };
            println!(
                "    forked trees: {} with walls of root, {} standing on their roots, {} with roots from the boughs",
                trees(&|r| r.wall > 0.0),
                trees(&|r| r.stand > 0.0),
                trees(&|r| r.hang > 0.0)
            );
            odd.0 += usize::from(fleshy > 0);
            odd.1 += usize::from(swollen > 0);
            odd.2 += usize::from(thorned > 0);
            if !thin.is_empty() {
                println!(
                    "    {} kinds with a trunk: height over thickness from {:.0} to {:.0}, middle {:.0}; {} under 15",
                    thin.len(),
                    thin[0],
                    thin[thin.len() - 1],
                    thin[thin.len() / 2],
                    thin.iter().filter(|s| **s < 15.0).count()
                );
            }
            for b in &land.alive {
                let v = grow(&b.m.kind, u64::from(b.id), 1);
                assert!(!v.full.triangles.is_empty(), "{}", b.m.name);
            }
        }
        assert!(with_trees >= 3, "trees in {with_trees} of 5 seeds");
        assert!(odd.0 >= 3, "flesh in {} of 5 seeds", odd.0);
        assert!(
            odd.1 >= 1 && odd.2 >= 1,
            "swollen in {}, thorned in {}",
            odd.1,
            odd.2
        );
    }

    /// By the water stand kinds with feet for it, and the warm end of the
    /// land holds kinds at home in more warmth than the cold end does.
    #[test]
    fn water_and_warmth_sort_the_kinds() {
        let (mut sorted, mut rooted) = (0, 0);
        for seed in 1..=4 {
            let mut land = Land::new(seed);
            land.by_chance = false;
            for _ in 0..12_000 {
                land.step();
            }
            let plants = || land.alive.iter().filter(|b| !b.m.fungus);
            let held = |b: &Being, sites: std::ops::Range<usize>| b.a[sites].iter().sum::<f32>();
            let (mut wet, mut all) = (0.0, 0.0);
            for b in plants() {
                let here = held(b, 0..FLOODED);
                all += here;
                if b.m.kind.feet != Feet::Dry {
                    wet += here;
                }
            }
            let home = |sites: std::ops::Range<usize>| {
                let (mut sum, mut land) = (0.0, 1e-6);
                for b in plants() {
                    let here = held(b, sites.clone());
                    sum += here * b.m.lives[0].0;
                    land += here;
                }
                sum / land
            };
            let (warm, cold) = (home(FLOODED..10), home(SITES - 10..SITES));
            let floating = plants().filter(|b| b.m.kind.feet == Feet::Afloat).count();
            let wading = plants().filter(|b| b.m.kind.feet == Feet::Wading).count();
            println!(
                "seed {seed}: by the water {:.0}% of the plant cover has feet for it; {wading} wading kinds, {floating} floating; at home in {warm:.1} degrees at the warm end, {cold:.1} at the cold",
                100.0 * wet / all.max(1e-6)
            );
            let share = |sites: std::ops::Range<usize>| {
                let (mut sum, mut land) = (0.0, 1e-6);
                for b in plants() {
                    let here = held(b, sites.clone());
                    sum += here * b.m.kind.roots.share * (0.4 + b.m.kind.roots.deep);
                    land += here;
                }
                sum / land
            };
            let (moist, dry) = (share(FLOODED..12), share(SITES - 10..SITES));
            println!("    roots, share by depth: {moist:.3} on moist ground, {dry:.3} on dry");
            rooted += usize::from(dry > moist);
            sorted += usize::from(wet > 0.5 * all && warm > cold + 3.0);
        }
        assert!(sorted >= 3, "sorted in {sorted} of 4 seeds");
        assert!(
            rooted >= 3,
            "more root on dry ground in {rooted} of 4 seeds"
        );
    }

    #[test]
    fn an_impact_ends_kinds() {
        let mut land = Land::new(2);
        land.by_chance = false;
        for _ in 0..6000 {
            land.step();
        }
        let before = land.alive.len();
        land.strike(Strike::Impact);
        println!("an impact: {before} kinds, then {}", land.alive.len());
        assert!(land.alive.len() < before);
    }
}
