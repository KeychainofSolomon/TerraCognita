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
use super::{Dice, History, Lineage, Member, capital, invented, root, syllable};
use crate::flora::{Build, Feet, Form, Picture, Roots, Stand, Storey, Trunk};
use crate::leaf::Leaf;
use crate::seed::mix;

/// Sites along the strip.
pub const SITES: usize = 40;
/// The first sites stand in water: open water, then a marsh.
pub const FLOODED: usize = 4;
/// Of those, the sites of open water, too deep to root in.
pub const DEEP: usize = 2;
/// What water stands on a site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Water {
    None,
    /// Standing water that can be rooted in.
    Marsh,
    /// Too deep to root in.
    Open,
}

/// One place of the land: what it is like, and which places lie next to it.
#[derive(Clone, Debug)]
pub struct Site {
    /// How wet, from 0 to 1, before droughts and the slow swing of the climate.
    pub wet: f32,
    /// Degrees, before ice ages and the slow swing.
    pub warm: f32,
    pub water: Water,
    /// The sites a plant here can spread to in one step.
    pub near: Vec<usize>,
}

/// The land the lab runs on. This is the door through which the world
/// comes in: the lab asks a site what it is like and which sites lie near,
/// and nothing else. Today it is a made-up strip. With geology it becomes a
/// sample of a world's real places; a continent that parts is sites that
/// stop being near each other, and a change of climate is their numbers
/// changing while the lab runs.
#[derive(Clone, Debug)]
pub struct Ground {
    pub sites: Vec<Site>,
}

impl Ground {
    /// A strip from open water over marsh to ground that grows drier and colder.
    pub fn strip() -> Self {
        let sites = (0..SITES)
            .map(|x| {
                let along = x as f32 / (SITES - 1) as f32;
                Site {
                    wet: 1.0 - 0.92 * along,
                    warm: 25.0 - 17.0 * along,
                    water: if x < DEEP {
                        Water::Open
                    } else if x < FLOODED {
                        Water::Marsh
                    } else {
                        Water::None
                    },
                    near: [x.checked_sub(1), (x + 1 < SITES).then_some(x + 1)]
                        .into_iter()
                        .flatten()
                        .collect(),
                }
            })
            .collect();
        Self { sites }
    }

    /// Every site within so many steps of one, itself first, nearest first.
    pub fn within(&self, from: usize, far: usize) -> Vec<usize> {
        let mut found = vec![from];
        let mut edge = 0;
        for _ in 0..far {
            let end = found.len();
            for k in edge..end {
                for &next in &self.sites[found[k]].near {
                    if !found.contains(&next) {
                        found.push(next);
                    }
                }
            }
            edge = end;
        }
        found
    }
}

/// Million years a step.
pub const STEP: f64 = 0.01;
const MOST_PLANTS: usize = 60;
const MOST_FUNGI: usize = 40;

/// A kind, and how much of each site it holds.
#[derive(Clone, Debug)]
pub struct Being {
    pub id: u32,
    pub parent: u32,
    pub m: Member,
    /// A plant's body as numbers. Its build is read off these.
    pub plan: Plan,
    /// A plant's leaf, as numbers of its own.
    pub leaf: Leaf,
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
    /// The land itself. See [`Ground`].
    pub ground: Ground,
    /// What is to befall the land, and when on its clock: the world's own
    /// history, once there is one. Each is struck when its time comes.
    pub events: Vec<(f64, Strike)>,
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
/// A plant's body as numbers that slide. Nothing here is picked: what the
/// grower is asked to make ("a bush", "a tree") is read off these by
/// [`read_off`], and is only a name for where they stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// Metres.
    pub tall: f32,
    /// How many times as tall as its stem is thick.
    pub slender: f32,
    /// How wide it spreads for its height, from 0 to 1.
    pub wide: f32,
    /// How much of its height bears leaves, from 0 to 1.
    pub deep: f32,
    /// How flat its leaves lie, from 0 (upright) to 1 (a rosette).
    pub splay: f32,
    /// How large one spray of leaves is for the plant's size, from 0 to 1.
    pub spray: f32,
    pub stems: u8,
    /// How much of the stem is wood, from 0 to 1. A line has none until it
    /// comes to a woody stem, and then a thin ring.
    pub wood: f32,
}

impl Plan {
    /// The first plant on land: a film on wet ground.
    pub const FIRST: Self = Self {
        tall: 0.02,
        // A film has no stem. When its line comes to stand, its first
        // stalks are thin, not posts.
        slender: 40.0,
        wide: 0.6,
        deep: 0.3,
        splay: 0.5,
        spray: 0.5,
        stems: 1,
        wood: 0.0,
    };

    /// How tall a body of this make can stand at all. Rules that forbid:
    /// without standing leaves a plant is a film; without wood, a herb.
    pub fn may_stand(&self, has: u16) -> f32 {
        if has & invented::UPRIGHT == 0 {
            0.04
        } else {
            0.5 * (1.0 + 40.0 * self.wood).powf(1.5)
        }
    }
}

/// The most a size may change from parent to child, as a share.
pub const SLIDE: f32 = 0.06;
/// The most a share (from 0 to 1) may change from parent to child.
pub const SHIFT: f32 = 0.04;
/// How much seldomer a new way of building comes than the sandbox had it.
const SELDOM: f32 = 0.003;

/// How unlike two kinds of plant are, in steps a child could take: about
/// one for each slide or shift between them.
fn unlike(a: &Being, b: &Being) -> f32 {
    let (p, q) = (a.plan, b.plan);
    let (k, l) = (&a.m.kind, &b.m.kind);
    (p.tall / q.tall).ln().abs() / SLIDE
        + (p.slender / q.slender).ln().abs() / SLIDE
        + ((p.wide - q.wide).abs()
            + (p.deep - q.deep).abs()
            + (p.splay - q.splay).abs()
            + (p.wood - q.wood).abs()
            + (p.spray - q.spray).abs()
            + (k.roots.share - l.roots.share).abs()
            + (k.roots.deep - l.roots.deep).abs())
            / SHIFT
        + f32::from(p.stems.abs_diff(q.stems))
        + (a.m.lives[0].0 - b.m.lives[0].0).abs()
        + (a.m.lives[1].0 - b.m.lives[1].0).abs() / 0.03
        + 20.0 * (a.m.has ^ b.m.has).count_ones() as f32
        + if k.feet == l.feet { 0.0 } else { 20.0 }
        + 0.3 * a.leaf.apart(&b.leaf)
        + if a.m.light == b.m.light { 0.0 } else { 10.0 }
}

/// Reads off a plan what the grower is to make. The plan's numbers pass
/// over these borders smoothly; only the name changes.
fn read_off(m: &mut Member, p: &Plan, leaf: &Leaf) {
    let has = m.has;
    let k = &mut m.kind;
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t.clamp(0.0, 1.0);
    k.tallest = p.tall;
    k.slender = p.slender.clamp(3.5, 140.0);
    k.stems = p.stems;
    // A spray of leaves grows with the plant, but not as fast.
    k.spray = (p.tall.powf(0.6) * l(0.25, 0.9, p.spray)).clamp(0.02, 4.0);
    k.form = Form::Plain;
    // The world still draws leaves from its sheet of sixteen. Which of them
    // comes nearest is a name read off the leaf, as a build is off the plan.
    k.leaf = if k.feet == Feet::Afloat {
        Picture::Vine
    } else if leaf.narrow > 14.0 && leaf.long > 0.15 {
        Picture::Blades
    } else if leaf.narrow > 10.0 {
        Picture::Needle
    } else if leaf.leaflets >= 6 {
        Picture::Frond
    } else if leaf.leaflets >= 1 {
        if leaf.palm > 0.6 {
            Picture::Feather
        } else {
            Picture::Pinnate
        }
    } else if leaf.long < 0.006 {
        Picture::Twiggy
    } else if leaf.thick > 0.65 {
        Picture::Thick
    } else if leaf.droop > 0.6 {
        Picture::Hanging
    } else if leaf.long > 0.15 {
        Picture::Large
    } else {
        Picture::Broad
    };
    k.storey = match p.tall {
        t if t < 0.5 => Storey::Herb,
        t if t < 4.0 => Storey::Brush,
        t if t < 12.0 => Storey::Under,
        t if t < 35.0 => Storey::Canopy,
        _ => Storey::Giant,
    };
    // "Woody" and "tree" are names for the grower. Nothing in what a plant
    // earns turns on them: see `body`.
    let woody = p.wood >= 0.12;
    let tree = woody && p.tall >= 3.0;
    (k.build, k.crown) = if k.feet == Feet::Afloat {
        (Build::Pad, (l(3.0, 5.0, p.wide), l(0.6, 1.0, p.deep), 0.0))
    } else if has & invented::UPRIGHT == 0 {
        (Build::Mound, (l(1.5, 4.0, p.wide), 0.0, 0.0))
    } else if !woody && p.tall >= 2.0 {
        // A great herb: canes if slender, else a stem with its leaves on top.
        if p.slender > 70.0 {
            (Build::Cane, (l(0.15, 0.32, p.wide), 0.0, 0.0))
        } else {
            (
                Build::Rosette,
                (l(0.45, 0.9, p.wide), 0.0, l(0.82, 0.58, p.deep)),
            )
        }
    } else if !woody {
        if k.leaf == Picture::Blades {
            (Build::Tuft, (l(0.7, 1.0, p.wide), 0.0, 1.0))
        } else if p.splay > 0.55 {
            (Build::Rosette, (l(0.45, 0.9, p.wide), 0.0, 0.0))
        } else {
            (
                Build::Tuft,
                (
                    l(0.2, 1.0, p.wide),
                    l(0.05, 0.3, p.deep),
                    l(0.3, 1.0, 1.8 * p.splay),
                ),
            )
        }
    } else if !tree {
        if p.slender > 70.0 && p.wide < 0.35 {
            (Build::Cane, (l(0.15, 0.32, p.wide), 0.0, 0.0))
        } else {
            (Build::Bush, (l(0.45, 1.0, p.wide), 0.0, 0.0))
        }
    } else if has & invented::FORK != 0 && (has & invented::WHORL == 0 || p.deep < 0.6) {
        (
            Build::Grown,
            (
                l(0.11, 0.32, p.wide),
                l(0.09, 0.32, p.deep),
                l(0.88, 0.55, p.deep),
            ),
        )
    } else if has & invented::WHORL != 0 {
        (
            Build::Whorled,
            (
                l(0.10, 0.24, p.wide),
                l(0.24, 0.44, p.deep),
                l(0.66, 0.48, p.deep),
            ),
        )
    } else {
        // A stem that does not branch, with its leaves at the top.
        (
            Build::Rosette,
            (l(0.45, 0.9, p.wide), 0.0, l(0.82, 0.58, p.deep)),
        )
    };
    if k.build == Build::Whorled {
        k.stems = 1;
    }
    let wading = k.feet == Feet::Wading;
    k.stilts = wading && tree;
    k.on = match k.feet {
        Feet::Afloat => Stand::Marsh,
        Feet::Wading if tree => Stand::Shore,
        Feet::Wading => Stand::Marsh,
        Feet::Dry if p.tall < 4.0 => Stand::Floor,
        Feet::Dry => Stand::Trees,
    };
    k.climbs = has & invented::CLIMB != 0 && k.build == Build::Mound;
    if !matches!(k.build, Build::Grown | Build::Whorled) {
        k.trunk = Trunk::NONE;
    }
}

struct Body {
    /// How well it is guarded from what eats it, from 0 to 1.
    guard: f32,
    /// How much of its stem is wood: wood is what stands stiff.
    wood: f32,
    /// Metres through the trunk; 0 where there is none.
    girth: f32,
    /// How much of a dry spell the water in its trunk makes good, from 0.
    store: f32,
    h: f32,
    leaf: f32,
    crown: f32,
    /// From its leaf: the light it takes, the water it loses, how it
    /// stands frost. See [`Leaf::worth`].
    takes: f32,
    thirst: f32,
    hardy: f32,
    sigma: f32,
    /// How far its stem is wood, from 0 to 1.
    woody: f32,
    root: f32,
    /// How well its roots take the food of the soil.
    forage: f32,
    cost: f32,
}

fn body(m: &Member, plan: &Plan, foliage: &Leaf) -> Body {
    let k = &m.kind;
    // How far its stem is wood, by degrees: a rule that turned on a border
    // would park every line just short of it.
    let woody = ((plan.wood - 0.05) / 0.3).clamp(0.0, 1.0);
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
    // What its leaf is good for, reckoned from the leaf's own numbers.
    let worth = foliage.worth();
    // How much of a spray is green: scales on a twig leave most of it
    // bare. More and larger leaves fill it, and then no more is gained.
    let fill =
        (f32::from(foliage.many) * worth.area / (0.5 * k.spray * k.spray).max(1e-8)).min(1.0);
    let leaf = leaf * (0.2 + 0.8 * fill);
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
    // Wood is paid for by its bulk, the stout more for each metre than the
    // slender; a soft stem costs little when low and much when tall.
    let stem = woody * 0.03 * k.tallest.powf(0.72) * (40.0 / k.slender.clamp(3.5, 140.0)).powf(0.8)
        + (1.0 - woody) * 0.09 * k.tallest.powf(1.15);
    let stem = stem * (1.0 + 0.8 * k.trunk.swell);
    let cost = 0.07 * leaf * (0.55 + 0.45 * worth.cost)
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
    // Whatever stands has a stem that must bear it.
    let girth = if m.has & invented::UPRIGHT != 0 && k.feet != Feet::Afloat {
        k.tallest / k.slender
    } else {
        0.0
    };
    // Water kept in the wood, by how thick the trunk is against its height.
    let store = if trunk {
        (0.12 * (40.0 / k.slender - 1.0) + 0.3 * k.trunk.swell).clamp(0.0, 0.6)
    } else {
        0.0
    };
    // How well it is guarded from what eats it.
    let guard = (worth.guard + if trunk { k.trunk.thorns } else { 0.0 }).min(1.0);
    Body {
        guard,
        wood: plan.wood,
        girth,
        store,
        h: k.tallest,
        leaf,
        crown,
        takes: worth.takes,
        thirst: worth.thirst,
        hardy: worth.hardy,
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
            ground: Ground::strip(),
            events: Vec::new(),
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
            let plan = Plan::FIRST;
            if !m.fungus {
                read_off(&mut m, &plan, &Leaf::FIRST);
            }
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
                plan,
                leaf: Leaf::FIRST,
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
        (self.ground.sites[x].wet - self.dry + 0.05 * (self.clock as f32 * 0.03 + x as f32).sin())
            .clamp(0.03, 1.0)
    }

    pub fn warm(&self, x: usize) -> f32 {
        self.ground.sites[x].warm - self.cold + 2.5 * (self.clock as f32 * 0.011).sin()
    }

    pub fn step(&mut self) {
        self.clock += STEP;
        self.steps += 1;
        let bodies: Vec<Option<Body>> = self
            .alive
            .iter()
            .map(|b| (!b.m.fungus).then(|| body(&b.m, &b.plan, &b.leaf)))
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
                let pmax = (1.0 - 0.55 * b.sigma) * b.takes;
                let half = 0.03 + 0.45 * (1.0 - b.sigma);
                let earn = pmax * light / (light + half);
                let need = b.leaf * b.thirst * (0.5 + 0.5 * light);
                let reach = 0.42 + 1.6 * b.root;
                let mut water = (3.2 * w * reach / (need + 0.05)).min(1.0);
                water += b.store * (1.0 - water);
                if !has(invented::UPRIGHT) && w < 0.75 {
                    water *= 0.08;
                }
                let heat = (-((t - m.lives[0].0) / 8.5).powi(2)).exp();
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
                gain *= match (m.kind.feet, self.ground.sites[x].water) {
                    (Feet::Dry, Water::Open) => 0.0,
                    // A foot held above the water drowns less.
                    (Feet::Dry, Water::Marsh) => 0.25 + 0.6 * m.kind.roots.stand,
                    (Feet::Wading, Water::Open) => 0.15,
                    (Feet::Wading, Water::None) if w < 0.5 => 0.45,
                    (Feet::Afloat, Water::None) => 0.0,
                    _ => 1.0,
                };
                // Frost kills thin leaves; needles and thick leaves stand it.
                if t < 2.0 {
                    gain *= 0.4 + 0.6 * b.hardy;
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
                    // The nearer in height, the more they are in each
                    // other's way. No edge to it: a rule with an edge
                    // parks every plant just beyond the edge.
                    let apart = (other.h / b.h).ln() / 0.5;
                    crowd += self.alive[o].a[x] * other.crown * (-apart * apart).exp();
                }
                // Fungi of the trunk take the more the more trunk there is.
                let trunk = b.woody * ((b.h - 1.0) / 5.0).clamp(0.0, 1.0);
                let on_it = 0.3 * on_trunks * trunk;
                // A trunk bears only so much height before it bends under
                // its own weight: with the thickness to the power of two
                // thirds, and less where the world pulls harder. The stout
                // also die more slowly.
                let mut death = 0.035 + on_it;
                if b.girth > 0.0 {
                    // Walls of root and props from the boughs hold it up.
                    let held = 1.0 + 0.35 * m.kind.roots.wall + 0.25 * m.kind.roots.hang;
                    // Wood stands stiff; a soft stem of the same thickness bears less.
                    let bears = held
                        * (12.0 + 36.0 * b.wood)
                        * b.girth.powf(2.0 / 3.0)
                        * (9.81 / self.gravity).cbrt();
                    death += 0.3 * (b.h / bears - 1.0).max(0.0);
                    death -= 0.012 * b.woody * (1.0 - (b.h / b.girth / 45.0).min(1.0));
                }
                let grown = if r > 0.0 { r * (1.0 - crowd) } else { r };
                growth.push((i, a * (grown - death)));
                light *= (-1.2 * b.leaf * a * b.crown).exp();
                cover += a * b.crown;
                self.litter[x] += a * b.leaf * 0.02;
                if b.h > 0.5 {
                    self.deadwood[x] += a * b.h.powf(0.6) * 0.004 * (0.2 + 0.8 * b.woody);
                }
                trees += a * b.woody * ((b.h - 1.0) / 5.0).clamp(0.0, 1.0);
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
        let ground = &self.ground;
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
                    for y in ground.within(x, far) {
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
            let chance = 0.10 * self.alive[i].total.min(1.5) + 0.008;
            if self.dice.roll() < chance {
                self.child(i);
            }
        }
        // The lab holds only so many kinds of plant. When there are more,
        // the two most alike are taken for one: the smaller stand is counted
        // to the larger. (Dropping the smallest instead lets one line's
        // near-twins crowd every other line out of the count.)
        loop {
            let plants: Vec<usize> = (0..self.alive.len())
                .filter(|i| !self.alive[*i].m.fungus)
                .collect();
            if plants.len() <= MOST_PLANTS {
                break;
            }
            let mut closest = (f32::MAX, 0, 0);
            for (n, &i) in plants.iter().enumerate() {
                for &j in &plants[n + 1..] {
                    let apart = unlike(&self.alive[i], &self.alive[j]);
                    if apart < closest.0 {
                        closest = (apart, i, j);
                    }
                }
            }
            let (_, i, j) = closest;
            let (keep, gone) = if self.alive[i].total >= self.alive[j].total {
                (i, j)
            } else {
                (j, i)
            };
            let stand = self.alive[gone].a.clone();
            for (to, from) in self.alive[keep].a.iter_mut().zip(stand) {
                *to = (*to + from).min(1.5);
            }
            self.alive[keep].total += self.alive[gone].total;
            self.alive.remove(gone);
        }
        // Fungi keep the rule they had: the smallest stands go.
        let mut fungi: Vec<(f32, u32)> = self
            .alive
            .iter()
            .filter(|b| b.m.fungus)
            .map(|b| (b.total, b.id))
            .collect();
        if fungi.len() > MOST_FUNGI {
            fungi.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let out: Vec<u32> = fungi[..fungi.len() - MOST_FUNGI]
                .iter()
                .map(|s| s.1)
                .collect();
            self.alive.retain(|b| !out.contains(&b.id));
        }
        while self.events.first().is_some_and(|e| e.0 <= self.clock) {
            let (_, what) = self.events.remove(0);
            self.strike(what);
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
        let mut plan = self.alive[i].plan;
        let mut leaf = self.alive[i].leaf;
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
                && dice.roll() < chance * if from.fungus { 0.6 } else { SELDOM }
            {
                c.has |= bit;
                c.gained = *bit;
                break;
            }
        }
        if from.fungus {
            c.lives[0].0 = (c.lives[0].0 + dice.between(-3.0, 3.0)).clamp(-8.0, 32.0);
            c.lives[1].0 = (c.lives[1].0 + dice.between(-0.1, 0.1)).clamp(0.05, 0.95);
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
        } else {
            // A plant's child is its parent, a little changed. Three paces:
            // sizes and shares slide; counts jump by one; and a new way of
            // building, drawn above, comes seldom and as its smallest form.
            let slide = |was: f32, dice: &mut Dice| {
                if dice.roll() < 0.6 {
                    was * dice.between(1.0 - SLIDE, 1.0 + SLIDE)
                } else {
                    was
                }
            };
            let shift = |was: f32, dice: &mut Dice| {
                if dice.roll() < 0.6 {
                    (was + dice.between(-SHIFT, SHIFT)).clamp(0.0, 1.0)
                } else {
                    was
                }
            };
            plan.tall = slide(plan.tall, dice);
            plan.slender = slide(plan.slender, dice).clamp(3.5, 140.0);
            plan.spray = shift(plan.spray, dice);
            plan.wide = shift(plan.wide, dice);
            plan.deep = shift(plan.deep, dice);
            plan.splay = shift(plan.splay, dice);
            if dice.roll() < 0.06 {
                plan.stems = if dice.roll() < 0.5 {
                    plan.stems.saturating_sub(1).max(1)
                } else {
                    (plan.stems + 1).min(7)
                };
            }
            // Wood: none before the woody stem, then a thin ring that may thicken.
            if c.has & invented::STEM == 0 {
                plan.wood = 0.0;
            } else if c.gained == invented::STEM {
                plan.wood = 0.02;
            } else {
                plan.wood = shift(plan.wood, dice).max(0.01);
            }
            plan.tall = plan.tall.clamp(0.01, plan.may_stand(c.has).min(130.0));
            // Where it is at home drifts.
            c.lives[0].0 = (c.lives[0].0 + dice.between(-1.0, 1.0)).clamp(-8.0, 32.0);
            c.lives[1].0 = (c.lives[1].0 + dice.between(-0.03, 0.03)).clamp(0.05, 0.95);
            if dice.roll() < 0.05 {
                // Open, either, shade: one step along that row.
                c.light = match (c.light, dice.roll() < 0.5) {
                    (0, _) | (1, _) => 2,
                    (_, true) => 0,
                    (_, false) => 1,
                };
            }
            let k = &mut c.kind;
            // Roots come with the stem, as a thread, and slide like the rest.
            if c.has & invented::STEM != 0 {
                let r = &mut k.roots;
                if r.share <= 0.0 {
                    *r = Roots {
                        deep: 0.3,
                        wide: 1.0,
                        share: 0.02,
                        ..Roots::NONE
                    };
                }
                r.deep = shift(r.deep, dice);
                r.wide = slide(r.wide, dice).clamp(0.4, 2.5);
                r.share = (r.share + dice.between(-0.015, 0.015)).clamp(0.01, 0.7);
                r.mossy = c.lives[1].0 > 0.6 || c.light == 1;
                // The odd ways of rooting begin small and slide; below a
                // tenth they are not there.
                for odd in [&mut r.wall, &mut r.stand, &mut r.hang] {
                    if *odd > 0.0 {
                        *odd = shift(*odd, dice);
                        if *odd < 0.1 {
                            *odd = 0.0;
                        }
                    } else if dice.roll() < 0.01 {
                        *odd = 0.1 + SHIFT;
                    }
                }
            }
            // What is odd about a trunk, likewise.
            let t = &mut k.trunk;
            for odd in [&mut t.swell, &mut t.thorns] {
                if *odd > 0.0 {
                    *odd = shift(*odd, dice);
                    if *odd < 0.1 {
                        *odd = 0.0;
                    }
                } else if plan.wood >= 0.2 && dice.roll() < 0.01 {
                    *odd = 0.1 + SHIFT;
                }
            }
            t.at = (t.at + dice.between(-0.02, 0.02)).clamp(0.04, 0.4);
            // Feet: one step at a time between dry ground, standing water
            // and floating. What floats is small and has no wood; a line
            // must root again before it can rise.
            let floats = c.has & invented::FLOAT != 0;
            k.feet = match k.feet {
                Feet::Dry if dice.roll() < 0.03 => Feet::Wading,
                Feet::Wading if dice.roll() < 0.03 => Feet::Dry,
                Feet::Wading
                    if floats && plan.tall < 0.3 && plan.wood < 0.05 && dice.roll() < 0.1 =>
                {
                    Feet::Afloat
                }
                Feet::Afloat if dice.roll() < 0.05 => Feet::Wading,
                same => same,
            };
            if k.feet == Feet::Afloat {
                plan.tall = plan.tall.min(0.3);
                plan.wood = plan.wood.min(0.05);
            }
            // Flowers begin as a few, and become more.
            if c.has & invented::FLOWER == 0 {
                k.bloom = ([0.0; 3], 0.0);
            } else if c.gained == invented::FLOWER {
                k.bloom = (
                    [
                        dice.between(0.3, 1.0),
                        dice.between(0.2, 0.9),
                        dice.between(0.2, 1.0),
                    ],
                    0.05,
                );
                k.flower = Picture::Bloom;
            } else {
                k.bloom.1 = (k.bloom.1 + dice.between(-0.03, 0.04)).clamp(0.02, 1.0);
                k.bloom.0 = k
                    .bloom
                    .0
                    .map(|c| (c + dice.between(-0.02, 0.02)).clamp(0.05, 1.0));
            }
            // Its leaf, by the leaf's own rule of descent.
            leaf = leaf.child(&mut || dice.roll());
            k.foliage = k
                .foliage
                .map(|c| (c * dice.between(0.98, 1.02)).clamp(0.2, 1.7));
            k.bend = (k.bend * dice.between(0.95, 1.05)).clamp(0.02, 0.35);
            k.dense = (k.dense * dice.between(0.97, 1.03)).clamp(0.6, 1.3);
            read_off(&mut c, &plan, &leaf);
            if matches!(c.kind.storey, Storey::Canopy | Storey::Giant) {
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
        // A child differs so little that it cannot start as a handful
        // beside its parent: it would be gone before the difference told.
        // It is half of its parent's stand, everywhere the parent grows,
        // and the two then live or die by what they earn. It is also tried
        // at the edge of the parent's ground and at one place far off.
        let parent = &mut self.alive[i];
        let mut a = vec![0.0; SITES];
        for (to, held) in a.iter_mut().zip(&mut parent.a) {
            *held *= 0.5;
            *to = *held;
        }
        let best = (0..SITES)
            .max_by(|x, y| a[*x].total_cmp(&a[*y]))
            .unwrap_or(0);
        // The nearest ground it does not hold yet, and the next after it.
        let reach = self.ground.within(best, SITES);
        let far = self.dice.below(SITES);
        let tried: Vec<usize> = reach
            .into_iter()
            .filter(|x| a[*x] <= 0.015)
            .take(2)
            .chain([far])
            .collect();
        for x in tried {
            a[x] = a[x].max(0.01);
        }
        let born: f32 = a.iter().sum();
        parent.total *= 0.5;
        let parent_id = parent.id;
        self.ever += 1;
        self.alive.push(Being {
            id: self.ever,
            parent: parent_id,
            m: c,
            plan,
            leaf,
            a,
            total: born,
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

    /// In words, what a plant is, without its leaf: the grower's name for
    /// where its numbers stand, and how tall.
    pub fn what(b: &Being) -> String {
        let k = &b.m.kind;
        let name = match (k.build, k.storey) {
            (Build::Pad, _) => "floating plant",
            (Build::Mound, _) => "mat",
            (Build::Tuft, _) => "tuft",
            (Build::Rosette, Storey::Herb) => "rosette",
            (Build::Rosette, _) => "stem with a crown of leaves",
            (Build::Cane, _) => "canes",
            (Build::Bush, _) => "bush",
            (Build::Whorled, _) => "tree with rings of boughs",
            (Build::Grown, _) => "forked tree",
            _ => "plant",
        };
        let tall = match k.tallest {
            t if t >= 10.0 => format!("{t:.0} m"),
            t if t >= 1.0 => format!("{t:.1} m"),
            t if t >= 0.01 => format!("{:.0} cm", t * 100.0),
            t => format!("{:.0} mm", t * 1000.0),
        };
        format!(
            "{name}, {tall}{}",
            if k.bloom.1 > 0.0 { ", in flower" } else { "" }
        )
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

    /// Runs a land and hands every kind that ever lived, once, to `seen`
    /// together with its parent's plan and inventions where the parent is known.
    fn follow(
        land: &mut Land,
        steps: u32,
        mut seen: impl FnMut(&Land, &Being, Option<&(Plan, u16, Leaf)>),
    ) {
        let mut known: std::collections::HashMap<u32, (Plan, u16, Leaf)> = Default::default();
        for _ in 0..steps {
            land.step();
            let fresh: Vec<&Being> = land
                .alive
                .iter()
                .filter(|b| !b.m.fungus && !known.contains_key(&b.id))
                .collect();
            for b in &fresh {
                seen(land, b, known.get(&b.parent));
            }
            let add: Vec<(u32, (Plan, u16, Leaf))> = fresh
                .iter()
                .map(|b| (b.id, (b.plan, b.m.has, b.leaf)))
                .collect();
            known.extend(add);
        }
    }

    /// No child leaps: it is its parent with a little changed.
    #[test]
    fn no_child_leaps() {
        let mut land = Land::new(3);
        land.by_chance = false;
        let mut children = 0u32;
        follow(&mut land, 12_000, |_, b, parent| {
            let Some((was, had, leaf)) = parent else {
                return;
            };
            children += 1;
            let p = b.plan;
            let name = &b.m.name;
            for (now, before, what) in [
                (p.tall, was.tall, "height"),
                (p.slender, was.slender, "slenderness"),
            ] {
                let by = now / before;
                // Height may also be held down by what the body can stand.
                assert!(
                    by <= 1.0 + SLIDE + 1e-4 && (by >= 1.0 - SLIDE - 1e-4 || what == "height"),
                    "{name}: {what} from {before} to {now}"
                );
            }
            for (now, before, what) in [
                (p.wide, was.wide, "width"),
                (p.deep, was.deep, "depth"),
                (p.splay, was.splay, "splay"),
                (p.wood, was.wood, "wood"),
                (p.spray, was.spray, "spray"),
            ] {
                assert!(
                    (now - before).abs() <= SHIFT + 1e-4,
                    "{name}: {what} from {before} to {now}"
                );
            }
            assert!(p.stems.abs_diff(was.stems) <= 1, "{name}: stems");
            assert!(
                b.leaf.greatest_step(leaf) <= 1.0001,
                "{name}: its leaf leaps from {leaf:?} to {:?}",
                b.leaf
            );
            assert!(
                (b.m.has & !had).count_ones() <= 1,
                "{name}: more than one new way of building"
            );
        });
        println!("{children} children, none of them a leap");
        assert!(children > 1000);
    }

    /// Trees do not spring out of the dirt: many kinds lie between the first
    /// film, the first plant taller than a hand, and the first tree. And
    /// every kind can be grown.
    #[test]
    fn a_tree_is_a_long_way_from_a_film() {
        let mut with_trees = 0;
        for seed in 1..=5 {
            let mut land = Land::new(seed);
            land.by_chance = false;
            let mut hand: Option<(f64, u32)> = None;
            let mut tree: Option<(f64, u32)> = None;
            let mut firsts: Vec<(u16, f64)> = Vec::new();
            let mut tallest: f32 = 0.0;
            follow(&mut land, 40_000, |land, b, _| {
                tallest = tallest.max(b.plan.tall);
                if hand.is_none() && b.plan.tall > 0.1 {
                    hand = Some((land.clock, b.m.generation));
                }
                if tree.is_none() && b.plan.tall > 5.0 {
                    tree = Some((land.clock, b.m.generation));
                }
                if b.m.gained != 0 && !firsts.iter().any(|f| f.0 == b.m.gained) {
                    firsts.push((b.m.gained, land.clock));
                }
            });
            let last = land.readings.last().expect("a reading");
            println!(
                "seed {seed}: taller than a hand after {hand:.0?} (million years, kinds in its line); a tree after {tree:.0?}; tallest ever {tallest:.1} m, now {:.1} m; {} plants, {} fungi; {} kinds ever",
                last.tallest, last.plants, last.fungi, land.ever
            );
            println!(
                "    first: {}",
                firsts
                    .iter()
                    .map(|(bit, at)| format!("{} at {at:.0}", invented::name(*bit)))
                    .collect::<Vec<_>>()
                    .join("; ")
            );
            let mut builds: Vec<String> = land
                .alive
                .iter()
                .filter(|b| !b.m.fungus)
                .map(|b| format!("{:?}", b.m.kind.build))
                .collect();
            builds.sort();
            let mut counted: Vec<(String, usize)> = Vec::new();
            for b in builds {
                match counted.last_mut() {
                    Some(last) if last.0 == b => last.1 += 1,
                    _ => counted.push((b, 1)),
                }
            }
            println!("    alive at the end, by what the grower makes: {counted:?}");
            if let Some((_, kinds)) = hand {
                assert!(
                    kinds >= 15,
                    "seed {seed}: a hand's height after only {kinds} kinds"
                );
            }
            if let Some((_, kinds)) = tree {
                assert!(kinds >= 60, "seed {seed}: a tree after only {kinds} kinds");
                with_trees += 1;
            }
            for b in &land.alive {
                let v = grow(&b.m.kind, u64::from(b.id), 1);
                assert!(!v.full.triangles.is_empty(), "{}", b.m.name);
            }
        }
        println!("trees in {with_trees} of 5 seeds");
    }

    /// By the water stand kinds with feet for it, and the warm end of the
    /// land holds kinds at home in more warmth than the cold end does.
    #[test]
    fn water_and_warmth_sort_the_kinds() {
        let (mut sorted, mut rooted, mut grown_roots, mut thrifty) = (0, 0, 0, 0);
        for seed in 1..=4 {
            let mut land = Land::new(seed);
            land.by_chance = false;
            for _ in 0..40_000 {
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
            // Leaves, by where their kinds stand: how much water a leaf
            // loses for its area, and how well it stands frost.
            let leaves = |sites: std::ops::Range<usize>| {
                let (mut thirst, mut hardy, mut long, mut land) = (0.0, 0.0, 0.0, 1e-6);
                for b in plants() {
                    let here = held(b, sites.clone());
                    let w = b.leaf.worth();
                    thirst += here * w.thirst;
                    hardy += here * w.hardy;
                    long += here * b.leaf.long;
                    land += here;
                }
                (thirst / land, hardy / land, long / land)
            };
            let (wet_leaf, dry_leaf) = (leaves(FLOODED..12), leaves(SITES - 10..SITES));
            println!(
                "    leaves on moist warm ground: thirst {:.2}, frost-hardy {:.2}, {:.1} cm long; on dry cold ground: thirst {:.2}, frost-hardy {:.2}, {:.1} cm long",
                wet_leaf.0,
                wet_leaf.1,
                wet_leaf.2 * 100.0,
                dry_leaf.0,
                dry_leaf.1,
                dry_leaf.2 * 100.0
            );
            thrifty += usize::from(dry_leaf.0 < wet_leaf.0);
            let (moist, dry) = (share(FLOODED..12), share(SITES - 10..SITES));
            println!("    roots, share by depth: {moist:.3} on moist ground, {dry:.3} on dry");
            // Only where roots have come to something: early on a line has
            // a thread of root on any ground.
            if dry.max(moist) > 0.25 {
                grown_roots += 1;
                rooted += usize::from(dry > moist);
            }
            sorted += usize::from(wet > 0.5 * all && warm > cold + 3.0);
        }
        assert!(sorted >= 3, "sorted in {sorted} of 4 seeds");
        println!("leaves lose less water on dry ground than on moist in {thrifty} of 4 seeds");
        // Measured, not demanded: since the lab moves by small steps this
        // comes out in most seeds and not in all, run by run.
        println!(
            "more root on dry ground in {rooted} of the {grown_roots} seeds where roots have grown"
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
