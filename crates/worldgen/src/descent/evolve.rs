//! Selection on kinds the engine can grow.
//!
//! The sandbox in `descent` lets kinds descend by rule. Here they are
//! selected: a kind spreads where its body earns more than it costs, and
//! dies where it does not. The bodies are the same ones, so whatever wins
//! can be grown by `flora::grow` and could stand in the world.
//!
//! The land is a strip of sites from wet, warm lowland to dry, cool
//! upland. Light comes from above and the taller takes it from the
//! shorter, by how much taller it is; that alone makes height worth its
//! cost. Fungi live on what plants leave: bare ground, turf, litter, dead
//! wood, living trunks. And some live at the roots of living plants, as
//! partners: see [`Met::threads`].
//!
//! **How selection acts.** What a body earns in a place is one question,
//! [`earns`], asked of what it meets there ([`Met`]). Each step a kind of
//! plant is tried against one variant of itself in its own place, among the
//! same neighbours; what would earn more may take its place (a line
//! slides). A new kind is made only when a line parts in two by where it
//! lives, and only a parting line may carry a new way of building. This is
//! the ocean line's way; see `docs/life.md`.
//!
//! Nothing in the world uses this. It runs until stopped.

use super::fungi::{self, BARE, LITTER, ROOTS, TRUNK, TURF, WOOD};
use super::{Dice, History, Lineage, Member, capital, invented, root, syllable};
use crate::fare::{Chem, Fare, Flesh};
use crate::flora::{Build, Feet, Form, Picture, Roots, Stand, Storey, Trunk};
use crate::leaf::Leaf;
use crate::seed::mix;
use crate::strand::{self, Ashore, Branch, Stuff};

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
    /// The share of the ground here that has lately been cleared and is
    /// being taken again, from 0 to 1. A step of the lab is so long that
    /// every piece of ground is cleared many times in it, by a fallen
    /// tree, a fire, a flood: so clearing is no event here but a share of
    /// the ground that always stands open.
    pub open: f32,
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
                    open: 1.0 / 6.0,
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
    /// What it carries in its flesh.
    pub chem: Chem,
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
    /// When a fungus first lived at the roots of plants, on the lab's clock.
    pub partnered: Option<f64>,
    /// How many kinds of plant there have ever been.
    pub ever_plants: u32,
    /// When plants with roots first held a third of the land that is not
    /// open water, on the lab's clock. The world cools after it.
    pub covered: Option<f64>,
    soil: Vec<f32>,
    litter: Vec<f32>,
    deadwood: Vec<f32>,
    cold: f32,
    dry: f32,
    dice: Dice,
    firsts: Vec<String>,
    steps: u64,
    /// What the lab makes of a plant and of a fungus that comes ashore,
    /// before it gives it its numbers.
    patterns: [Member; 2],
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
    /// How many times a stem forks on its way up. None until a line comes
    /// to forking, and then once.
    pub forks: u8,
    /// How alike the two arms of a fork are, from 0 (one leads, and the
    /// other is a side twig) to 1 (two equal arms).
    pub even: f32,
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
        forks: 0,
        even: 0.5,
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
const SELDOM: f32 = 0.03;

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
            + (p.even - q.even).abs()
            + (k.roots.share - l.roots.share).abs()
            + (k.roots.deep - l.roots.deep).abs())
            / SHIFT
        + f32::from(p.stems.abs_diff(q.stems))
        + 3.0 * f32::from(p.forks.abs_diff(q.forks))
        + (a.m.lives[0].0 - b.m.lives[0].0).abs()
        + (a.m.lives[1].0 - b.m.lives[1].0).abs() / 0.03
        + 20.0 * (a.m.has ^ b.m.has).count_ones() as f32
        + if k.feet == l.feet { 0.0 } else { 20.0 }
        + 0.3 * a.leaf.apart(&b.leaf)
        + 0.3 * a.chem.apart(&b.chem)
        + if a.m.light == b.m.light { 0.0 } else { 10.0 }
        + 30.0 * (1.0 - together(&a.a, &b.a))
}

/// How far two kinds hold the same ground, from 0 (they live apart) to 1.
/// Kinds that live apart are not one, however alike.
fn together(a: &[f32], b: &[f32]) -> f32 {
    let (mut both, mut one, mut other) = (0.0, 0.0, 0.0);
    for (p, q) in a.iter().zip(b) {
        both += p * q;
        one += p * p;
        other += q * q;
    }
    both / (one * other).sqrt().max(1e-9)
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
    k.forks = p.forks;
    k.even = p.even;
    // A leaf's tint does not move by itself: it once did, with neither
    // cost nor use, and wandered to the colour of bark. A leaf's colour is
    // from where the plant is at home, until colour has numbers of its own.
    k.foliage = [1.0; 3];
    // A spray of leaves grows with the plant, but not as fast. And it is
    // never smaller than the leaf it must show: a card that shows a piece
    // of a leaf shows a square.
    k.spray = (p.tall.powf(0.6) * l(0.25, 0.9, p.spray))
        .max(1.25 * leaf.long)
        .clamp(0.02, 4.0);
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
    } else if p.forks >= 1 && !tree {
        // Whatever stands and forks, soft or woody, below a tree: stems
        // that fork, with their leaves on the last twigs.
        (Build::Bush, (l(0.45, 1.0, p.wide), 0.0, 0.0))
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
    if k.build == Build::Bush {
        // The sprays of a bush cover its crown: each is a bough, a third
        // as long as the bush is tall or more.
        k.spray = k.spray.max(0.34 * p.tall).min(4.0);
    }
    // A stem is green while it is soft and takes the colour of bark as it
    // turns to wood.
    let barked = ((p.wood - 0.02) / 0.2).clamp(0.0, 1.0);
    k.bark = [0, 1, 2].map(|c| l([0.060, 0.115, 0.035][c], [0.085, 0.068, 0.052][c], barked));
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
    /// The share of what it earns that goes into poison and sting.
    toll: f32,
    cost: f32,
}

fn body(m: &Member, plan: &Plan, foliage: &Leaf, chem: &Chem) -> Body {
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
        (foliage.leaves_borne(k.spray) * worth.area / (0.5 * k.spray * k.spray).max(1e-8)).min(1.0);
    // A stem that forks bears more twigs, and so more leaf.
    let leaf = leaf * (0.2 + 0.8 * fill) * (1.0 + 0.1 * f32::from(plan.forks));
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
    // The same of a soft stem: a stem is paid for by its bulk, whatever it
    // is made of. Else how thick a soft stem is would cost nothing, and
    // drift.
    let stout = (40.0 / k.slender.clamp(3.5, 140.0)).powf(0.8);
    let stem =
        (woody * 0.014 * k.tallest.powf(1.2) + (1.0 - woody) * 0.09 * k.tallest.powf(1.15)) * stout;
    // Every fork is more stem.
    let stem = stem * (1.0 + 0.8 * k.trunk.swell) * (1.0 + 0.1 * f32::from(plan.forks));
    let cost = 0.07 * leaf * (0.55 + 0.45 * worth.cost)
        + 0.3 * roots.share
        + 0.05 * k.trunk.thorns
        + 0.04 * roots.wall
        + 0.05 * roots.stand
        + 0.05 * roots.hang
        + stem
        + 0.004 * m.has.count_ones() as f32
        // Twigs are paid for too: a spray of small leaves needs many.
        + 0.003 * (foliage.twigs_borne(k.spray) - 1.0)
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
    let guard = (worth.guard + if trunk { k.trunk.thorns } else { 0.0 } + chem.guards()).min(1.0);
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
        toll: chem.toll(),
        cost,
    }
}

/// A variant that earns this much more a step than the kind it comes from
/// takes its place every other time; one that gains less, more seldom.
const SURE: f32 = 0.004;
/// How often a variant that earns the same takes the kind's place.
const BY_CHANCE: f32 = 0.1;
/// How often a line of plants parts in two, for a kind that holds one site
/// wholly.
const PARTS: f32 = 0.0015;
/// Million years a parted line is left alone before it can be counted as
/// one with another.
const TRIED: f64 = 2.0;
/// By how many times as tall a neighbour must be, as a logarithm, to
/// stand mostly over a plant.
const OVER: f32 = 0.15;

/// How much a layer of leaf dims the light under it: with one square
/// metre of leaf over each of ground, to about six tenths. (A rule of
/// thumb for canopies, from general knowledge; not looked up.)
const DIMS: f32 = 0.5;

/// A stand of one kind of plant at a site, as a neighbour meets it.
#[derive(Clone, Copy, Debug)]
struct Stood {
    /// Metres tall.
    h: f32,
    /// The leaf it holds over the ground: what it shades with.
    shade: f32,
    /// The ground its crowns take.
    crowd: f32,
}

/// What a plant meets at a site: the place, and the others there. It is
/// the same for every body asked about, one that stands or one that is
/// only thought of, and a kind's own stand is among the others.
#[derive(Clone, Debug)]
struct Met {
    wet: f32,
    warm: f32,
    water: Water,
    soil: f32,
    /// How much is eaten of what is low and unguarded.
    browse: f32,
    /// Fungi that live on trunks here.
    on_trunks: f32,
    /// Fungi that live at roots here. Their threads reach what no root
    /// does and free what the plant needs from bare rock; the plant pays
    /// them in sugar. So on poor ground a plant earns more with them, and
    /// on rich ground, where it could have found its own, a little less.
    /// The oldest plants of Earth's land had them before they had roots.
    threads: f32,
    /// How hard the world pulls, in m/s².
    gravity: f32,
    /// The share of the ground that stands open: see [`Site::open`].
    open: f32,
    stands: Vec<Stood>,
}

/// The share of what a plant earns that goes to the fungi at its roots,
/// where they hold all the ground: about a tenth, as measured in living
/// plants (a tenth to a fifth).
const SUGAR: f32 = 0.1;

/// How far a neighbour stands over a plant, from not at all to wholly, by
/// how many times as tall it is. Of an equal, half. There is no edge to
/// it: a plant a finger taller than its neighbour does not take all of its
/// light.
fn over(times_as_tall: f32) -> f32 {
    1.0 / (1.0 + (-times_as_tall.ln() / OVER).exp())
}

impl Met {
    /// The light left at a height, from 0 to 1.
    fn light(&self, h: f32) -> f32 {
        let above: f32 = self.stands.iter().map(|s| s.shade * over(s.h / h)).sum();
        (-DIMS * above).exp()
    }
}

/// How soon a body of this height is grown, against one a hand high.
fn soon(h: f32) -> f32 {
    (0.1 / h.max(0.1)).sqrt()
}

/// What a body earns in a place, for each part of the ground it holds
/// there, in a step: what it grows by, less what of it dies. This is the
/// lab's one reckoning. Everything that bears on a plant bears on it here.
///
/// `held` is how much of the site the kind holds.
fn earns(b: &Body, m: &Member, held: f32, met: &Met) -> f32 {
    // A kind stands where it earns: in the closed stand, among its
    // neighbours, or on the ground that has lately been cleared, in full
    // light. Its stand gathers on whichever pays it better, so what it
    // earns at a site is the better of the two; and each ground holds only
    // its share of the site (see `earns_on`).
    let closed = earns_on(b, m, held, met, false);
    if met.open <= 0.0 {
        return closed;
    }
    // On cleared ground what counts is who is grown first. A large body
    // takes long to grow: what it earns there is weighed by how soon it is
    // grown, fully for what is a hand high. (That the time to be grown
    // goes with size is well founded; the weight, the root of the height,
    // is a rule of thumb.)
    closed.max(soon(b.h) * earns_on(b, m, held, met, true))
}

/// What a body earns on one kind of ground at a site: the closed stand,
/// or ground lately cleared.
fn earns_on(b: &Body, m: &Member, held: f32, met: &Met, cleared: bool) -> f32 {
    let has = |bit: u16| m.has & bit != 0;
    let (w, t) = (met.wet, met.warm);
    let light = if cleared { 1.0 } else { met.light(b.h) };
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
    let partner = met.threads / (met.threads + 0.3);
    let soil = met.soil + (1.0 - met.soil) * 0.6 * partner;
    let food = (0.45 + 0.55 * soil) * (0.75 + 0.9 * b.forage).min(1.25);
    let mut gain =
        2.0 * earn * b.leaf * water * heat * food * (1.0 - b.toll) * (1.0 - SUGAR * partner);
    if !has(invented::SEED) && w < 0.55 {
        gain *= 0.25;
    }
    // Something eats what is low and unguarded, the more the more there
    // is to eat. Nothing that eats is simulated.
    gain *= 1.0 - met.browse * (1.0 - b.guard) * (4.0 / b.h.max(4.0));
    // Standing water drowns roots that are not made for it; what is made
    // for it pays for that on dry ground; what floats lives nowhere else.
    gain *= match (m.kind.feet, met.water) {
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
        r += 0.05 * (1.0 - held.min(1.0));
    }
    // Crowding by those of like height: the nearer in height, the more
    // they are in each other's way. No edge to it.
    let mut crowd = 0.0;
    for s in &met.stands {
        let apart = (s.h / b.h).ln() / 0.5;
        crowd += s.crowd * (-apart * apart).exp();
    }
    // Each ground holds only its share of the site: the same stands are
    // the more crowded the less ground is theirs. Cleared ground is not
    // yet full, by half.
    crowd *= if cleared {
        0.5 / met.open.max(0.02)
    } else {
        1.0 / (1.0 - met.open).max(0.02)
    };
    // Fungi of the trunk take the more the more trunk there is.
    let trunk = b.woody * ((b.h - 1.0) / 5.0).clamp(0.0, 1.0);
    let on_it = 0.3 * met.on_trunks * trunk;
    // A trunk bears only so much height before it bends under its own
    // weight: with the thickness to the power of two thirds, and less where
    // the world pulls harder. The stout also die more slowly.
    let mut death = 0.035 + on_it;
    if b.girth > 0.0 {
        // Walls of root and props from the boughs hold it up.
        let held_up = 1.0 + 0.35 * m.kind.roots.wall + 0.25 * m.kind.roots.hang;
        // Wood stands stiff; a soft stem of the same thickness bears less.
        // The same formula the sea uses, with nothing here carried by
        // water: see `strand::stands`.
        let bears = held_up * strand::stands(Stuff::stem(b.wood), b.girth, met.gravity, 1.0)
            / strand::MARGIN;
        death += 0.3 * (b.h / bears - 1.0).max(0.0);
        death -= 0.012 * b.woody * (1.0 - (b.h / b.girth / 45.0).min(1.0));
    }
    let grown = if r > 0.0 { r * (1.0 - crowd) } else { r };
    grown - death
}

impl Land {
    /// A land on a world of Earth's pull.
    pub fn new(seed: u64) -> Self {
        Self::under(seed, crate::gravity::Pull::EARTH)
    }

    /// A land on a world of the given pull.
    pub fn under(seed: u64, pull: crate::gravity::Pull) -> Self {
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
            gravity: pull.get() as f32,
            ever: 0,
            covered: None,
            partnered: None,
            ever_plants: 0,
            soil: vec![0.05; SITES],
            litter: vec![0.0; SITES],
            deadwood: vec![0.0; SITES],
            cold: 0.0,
            dry: 0.0,
            dice: Dice(dice.0),
            firsts: Vec::new(),
            steps: 0,
            patterns: [plants.members[0].clone(), moulds.members[0].clone()],
        };
        let _ = dice.roll();
        // Nothing begins on the land. What lives there came ashore; while
        // no sea hands the lab anything, it hands itself a mat and a crust.
        land.arrive(&Ashore::MAT);
        land.arrive(&Ashore::CRUST);
        land.say("Life reaches the land: a green mat and a rotting crust".into());
        land
    }

    /// A kind comes ashore. This is the door by which life reaches the
    /// land: the lab is handed a record that says only what both sides of
    /// the waterline understand, gives it the smallest body it knows, and
    /// sets it down at the wet end of the land. From there it slides.
    /// Returns its id.
    pub fn arrive(&mut self, who: &Ashore) -> u32 {
        let fungus = who.branch == Branch::Fungus;
        let mut m = self.patterns[usize::from(fungus)].clone();
        let mut plan = Plan::FIRST;
        plan.tall = who.size.clamp(0.01, plan.may_stand(m.has));
        m.lives[0].0 = who.warm;
        if !fungus {
            read_off(&mut m, &plan, &Leaf::FIRST);
        }
        m.parent = None;
        m.since = self.clock;
        m.until = None;
        let share = 0.1;
        let mut a = vec![0.0; SITES];
        a[..FLOODED].fill(share);
        self.ever += 1;
        if !fungus {
            self.ever_plants += 1;
        }
        self.alive.push(Being {
            id: self.ever,
            parent: 0,
            m,
            plan,
            leaf: Leaf::FIRST,
            chem: who.chem,
            a,
            total: FLOODED as f32 * share,
        });
        self.ever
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
            .map(|b| (!b.m.fungus).then(|| body(&b.m, &b.plan, &b.leaf, &b.chem)))
            .collect();
        let n = self.alive.len();
        // What every kind met at every site and earned there, for trying
        // its variant in its place.
        let mut met_at: Vec<Met> = Vec::with_capacity(SITES);
        let mut earned = vec![(0.0f32, 0.0f32); n * SITES];
        for x in 0..SITES {
            let (w, t) = (self.wet(x), self.warm(x));
            let here: Vec<usize> = (0..n)
                .filter(|i| bodies[*i].is_some() && self.alive[*i].a[x] > 1e-6)
                .collect();
            let (mut on_trunks, mut threads) = (0.0, 0.0);
            for i in 0..n {
                if self.alive[i].m.fungus {
                    match self.alive[i].m.light {
                        TRUNK => on_trunks += self.alive[i].a[x],
                        ROOTS => threads += self.alive[i].a[x],
                        _ => {}
                    }
                }
            }
            let met = Met {
                wet: w,
                warm: t,
                water: self.ground.sites[x].water,
                soil: self.soil[x],
                browse: 0.3 * self.readings.last().map_or(0.0, |r| r.cover.min(1.0)),
                on_trunks,
                threads,
                gravity: self.gravity,
                open: self.ground.sites[x].open,
                stands: here
                    .iter()
                    .map(|&i| {
                        let b = bodies[i].as_ref().expect("a plant");
                        let a = self.alive[i].a[x];
                        Stood {
                            h: b.h,
                            shade: a * b.leaf * b.crown,
                            crowd: a * b.crown,
                        }
                    })
                    .collect(),
            };
            let mut trees = 0.0;
            let mut cover = 0.0;
            let mut growth = Vec::with_capacity(here.len());
            for &i in &here {
                let b = bodies[i].as_ref().expect("a plant");
                let a = self.alive[i].a[x];
                let rate = earns(b, &self.alive[i].m, a, &met);
                earned[i * SITES + x] = (a, rate);
                growth.push((i, a * rate));
                cover += a * b.crown;
                self.litter[x] += a * b.leaf * 0.02;
                if b.h > 0.5 {
                    self.deadwood[x] += a * b.h.powf(0.6) * 0.004 * (0.2 + 0.8 * b.woody);
                }
                trees += a * b.woody * ((b.h - 1.0) / 5.0).clamp(0.0, 1.0);
            }
            // The light that reaches the ground.
            if threads > 0.02 && self.partnered.is_none() {
                self.partnered = Some(self.clock);
            }
            let shaded = met.light(0.005) < 0.4;
            met_at.push(met);
            // Fungi here, each on what it lives on.
            let mut on = [0.0f32; fungi::ON.len()];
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
                    // The sugar of the plants that stand here.
                    ROOTS => 0.6 * cover,
                    _ => trees,
                };
                // Something eats soft flesh that is not guarded, as with
                // plants. Nothing that eats is simulated.
                let chem = &self.alive[i].chem;
                let eaten = 0.03 * Self::flesh(&self.alive[i]).soft * (1.0 - chem.guards());
                let r = 0.7 * meal / (meal + 0.4) * damp * heat * carry * (1.0 - chem.toll())
                    - 0.085
                    - eaten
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
                    // Threads break rock.
                    ROOTS => self.soil[x] = (self.soil[x] + a * 0.006).min(1.0),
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
        // A line slides in place: each kind of plant is tried against one
        // variant of itself, among the same neighbours, its own kind one
        // of them. What would earn more may take the kind's place.
        for i in 0..n {
            if bodies[i].is_none() {
                continue;
            }
            let held: f32 = (0..SITES).map(|x| earned[i * SITES + x].0).sum();
            if held <= 1e-4 {
                continue;
            }
            let (mut m, mut plan, mut leaf, mut chem) = (
                self.alive[i].m.clone(),
                self.alive[i].plan,
                self.alive[i].leaf,
                self.alive[i].chem,
            );
            Self::vary(&mut self.dice, &mut m, &mut plan, &mut leaf, &mut chem, 0);
            let b = body(&m, &plan, &leaf, &chem);
            let mut better = 0.0;
            for (x, met) in met_at.iter().enumerate() {
                let (a, rate) = earned[i * SITES + x];
                if a > 1e-6 {
                    better += a * (earns(&b, &m, a, met) - rate);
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
                m.generation += 1;
                let being = &mut self.alive[i];
                being.m = m;
                being.plan = plan;
                being.leaf = leaf;
                being.chem = chem;
            }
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
        // A fungus has children as it had. A line of plants parts in two,
        // while there is room.
        for i in 0..self.alive.len() {
            if self.alive[i].m.fungus {
                let chance = 0.10 * self.alive[i].total.min(1.5) + 0.008;
                if self.dice.roll() < chance {
                    self.child(i);
                }
            } else {
                let chance = PARTS * self.alive[i].total.min(1.5) + 0.1 * PARTS;
                if self.dice.roll() < chance
                    && self.alive.iter().filter(|b| !b.m.fungus).count() < MOST_PLANTS + 12
                {
                    self.part(i);
                }
            }
        }
        // The lab holds only so many kinds of plant. When there are more,
        // the two most alike are counted as one.
        while self.alive.iter().filter(|b| !b.m.fungus).count() > MOST_PLANTS {
            if !self.count_two_as_one() {
                break;
            }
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
        for (fungus, who) in [(false, Ashore::MAT), (true, Ashore::CRUST)] {
            if self.alive.iter().any(|b| b.m.fungus == fungus) {
                continue;
            }
            self.arrive(&who);
            if !fungus {
                self.say("The land is bare. A green mat comes ashore again".into());
            }
        }
    }

    /// A variant of a plant: itself, a little changed. Sizes slide by a
    /// share, shares shift by a step, counts jump by one. `new` is a way of
    /// building it has just come to, if any; that starts as its smallest
    /// form.
    fn vary(
        dice: &mut Dice,
        c: &mut Member,
        plan: &mut Plan,
        leaf: &mut Leaf,
        chem: &mut Chem,
        new: u16,
    ) {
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
        // Forking: not before a line comes to it, then once, and after that
        // one more or one fewer at a time. How alike the arms are slides.
        if c.has & invented::FORK == 0 {
            plan.forks = 0;
        } else if new == invented::FORK {
            plan.forks = 1;
        } else if dice.roll() < 0.06 {
            plan.forks = if dice.roll() < 0.5 {
                plan.forks.saturating_sub(1)
            } else {
                (plan.forks + 1).min(3)
            };
        }
        plan.even = shift(plan.even, dice);
        // Wood: none before the woody stem, then a thin ring that may thicken.
        if c.has & invented::STEM == 0 {
            plan.wood = 0.0;
        } else if new == invented::STEM {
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
            Feet::Wading if floats && plan.tall < 0.3 && plan.wood < 0.05 && dice.roll() < 0.1 => {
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
        } else if new == invented::FLOWER {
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
        *leaf = leaf.child(&mut || dice.roll());
        // What is in its flesh, likewise.
        *chem = chem.child(&mut || dice.roll());
        k.bend = (k.bend * dice.between(0.95, 1.05)).clamp(0.02, 0.35);
        k.dense = (k.dense * dice.between(0.97, 1.03)).clamp(0.6, 1.3);
        read_off(c, plan, leaf);
        if matches!(c.kind.storey, Storey::Canopy | Storey::Giant) {
            c.light = 2;
        }
        c.settle();
    }

    /// A line of plants parts in two: what lives at one end of a kind's
    /// range goes its own way, and from then on slides under the conditions
    /// of its own place. Very seldom the parting line carries a new way of
    /// building.
    fn part(&mut self, i: usize) {
        let from = self.alive[i].m.clone();
        let mut plan = self.alive[i].plan;
        let mut leaf = self.alive[i].leaf;
        let mut chem = self.alive[i].chem;
        let dice = &mut self.dice;
        let mut c = from.clone();
        c.gained = 0;
        c.generation += 1;
        c.since = self.clock;
        for (bit, _, needs, chance) in &invented::ALL {
            if c.has & bit == 0
                && c.has & needs == *needs
                && *chance > 0.0
                && dice.roll() < chance * SELDOM
            {
                c.has |= bit;
                c.gained = *bit;
                break;
            }
        }
        let new = c.gained;
        Self::vary(dice, &mut c, &mut plan, &mut leaf, &mut chem, new);
        let family = if c.gained != 0 {
            capital(&syllable(dice, false))
        } else {
            root(&from.name).to_string()
        };
        c.name = format!("{family}-{}", syllable(dice, true));
        if c.gained != 0 {
            let name = invented::name(c.gained);
            let key = format!("p{name}");
            if !self.firsts.contains(&key) {
                self.firsts.push(key);
                self.say(format!("{} is the first plant with {name}", c.name));
            }
        }
        // It takes what its parent held on one side of the middle of its
        // range; of a kind that lives in one place, half.
        let low = self.dice.roll() < 0.5;
        let parent = &mut self.alive[i];
        let held: f32 = parent.a.iter().sum();
        let middle = parent
            .a
            .iter()
            .enumerate()
            .map(|(x, a)| x as f32 * a)
            .sum::<f32>()
            / held.max(1e-6);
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
        parent.total = parent.a.iter().sum();
        let (parent_id, total) = (parent.id, a.iter().sum());
        self.ever += 1;
        self.ever_plants += 1;
        self.alive.push(Being {
            id: self.ever,
            parent: parent_id,
            m: c,
            plan,
            leaf,
            chem,
            a,
            total,
        });
    }

    /// Too many kinds of plant to keep count of: the two most alike are
    /// counted as one, the lesser with the greater. A line that has only
    /// just parted is left alone. False if none could be.
    fn count_two_as_one(&mut self) -> bool {
        let old: Vec<usize> = (0..self.alive.len())
            .filter(|i| {
                let b = &self.alive[*i];
                !b.m.fungus && self.clock - b.m.since >= TRIED
            })
            .collect();
        let mut closest = (f32::MAX, 0, 0);
        for (n, &i) in old.iter().enumerate() {
            for &j in &old[n + 1..] {
                let apart = unlike(&self.alive[i], &self.alive[j]);
                if apart < closest.0 {
                    closest = (apart, i, j);
                }
            }
        }
        let (apart, i, j) = closest;
        if apart == f32::MAX {
            return false;
        }
        let (keep, gone) = if self.alive[i].total >= self.alive[j].total {
            (i, j)
        } else {
            (j, i)
        };
        let stand = self.alive[gone].a.clone();
        for (to, from) in self.alive[keep].a.iter_mut().zip(stand) {
            *to = (*to + from).min(1.5);
        }
        self.alive[keep].total = self.alive[keep].a.iter().sum();
        self.alive.remove(gone);
        true
    }

    /// A fungus has a child. Fungi keep the way they had: their turn to
    /// slide comes with the ladder.
    fn child(&mut self, i: usize) {
        let from = self.alive[i].m.clone();
        let (plan, leaf) = (self.alive[i].plan, self.alive[i].leaf);
        let dice = &mut self.dice;
        let mut c = from.clone();
        c.gained = 0;
        c.generation += 1;
        c.since = self.clock;
        let table = &fungi::invented::ALL;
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
        c.lives[0].0 = (c.lives[0].0 + dice.between(-3.0, 3.0)).clamp(-8.0, 32.0);
        c.lives[1].0 = (c.lives[1].0 + dice.between(-0.1, 0.1)).clamp(0.05, 0.95);
        if dice.roll() < 0.2 {
            c.light = dice.below(fungi::ON.len()) as u8;
        }
        let can = fungi::forms(c.has, c.light);
        let form = if can.contains(&from.kind.form) && dice.roll() < 0.6 {
            from.kind.form
        } else {
            dice.one_of(&can)
        };
        fungi::shape(&mut c, &from, form, dice);
        fungi::settle(&mut c);
        let chem = self.alive[i].chem.child(&mut || dice.roll());
        let family = if c.gained != 0 {
            capital(&syllable(dice, false))
        } else {
            root(&from.name).to_string()
        };
        c.name = format!("{family}-{}", syllable(dice, true));
        if c.gained != 0 {
            let name = table.iter().find(|t| t.0 == c.gained).map_or("", |t| t.1);
            let key = format!("f{name}");
            if !self.firsts.contains(&key) {
                self.firsts.push(key);
                self.say(format!("{} is the first fungus with {name}", c.name));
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
            chem,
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
        if self.covered.is_none() {
            let (mut land, mut held) = (0, 0);
            for (x, site) in self.ground.sites.iter().enumerate() {
                if site.water == Water::Open {
                    continue;
                }
                land += 1;
                let rooted: f32 = plants
                    .clone()
                    .filter(|b| b.m.kind.roots.share > 0.0)
                    .map(|b| b.a[x])
                    .sum();
                held += usize::from(rooted >= 0.5);
            }
            if 3 * held >= land {
                self.covered = Some(self.clock);
            }
        }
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

    /// What of a kind's body bears on eating it and breathing by it.
    pub fn flesh(b: &Being) -> Flesh {
        let has = |bit: u16| b.m.has & bit != 0;
        if b.m.fungus {
            use fungi::invented::{BALL, JELLY, LASTING};
            let crust = b.m.kind.tallest < 0.03;
            Flesh {
                soft: if has(LASTING) {
                    0.1
                } else if has(JELLY) {
                    0.9
                } else if crust {
                    0.3
                } else {
                    0.7
                },
                rich: 0.0,
                // All fungi cast spores; a ball that bursts casts a cloud.
                dust: if has(BALL) {
                    0.9
                } else if crust {
                    0.2
                } else {
                    0.5
                },
            }
        } else {
            let k = &b.m.kind;
            Flesh {
                soft: (1.0 - 0.5 * b.leaf.thick - 0.5 * b.leaf.stiff).clamp(0.05, 1.0),
                rich: (if has(invented::SEED) { 0.3 } else { 0.0 } + 0.4 * k.bloom.1).min(1.0),
                // A stand-in until multiplying has its own numbers: seed
                // plants without flowers cast pollen on the wind, flowers
                // give theirs to what visits them.
                dust: if has(invented::FLOWER) {
                    0.15
                } else if has(invented::SEED) {
                    0.6
                } else if has(invented::UPRIGHT) {
                    0.35
                } else {
                    0.15
                },
            }
        }
    }

    /// What a kind is to one who meets it. Reckoned when asked.
    pub fn fare(b: &Being) -> Fare {
        Fare::of(&Self::flesh(b), &b.chem)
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

    /// Runs a land and hands every kind of plant alive, after every step,
    /// to `seen`, together with what it was a step before: itself, or, for
    /// a line that has just parted, the kind it parted from.
    fn follow(
        land: &mut Land,
        steps: u32,
        mut seen: impl FnMut(&Land, &Being, Option<&(Plan, u16, Leaf, Chem)>),
    ) {
        let mut known: std::collections::HashMap<u32, (Plan, u16, Leaf, Chem)> = Default::default();
        for _ in 0..steps {
            land.step();
            let mut now = std::collections::HashMap::new();
            for b in land.alive.iter().filter(|b| !b.m.fungus) {
                now.insert(b.id, (b.plan, b.m.has, b.leaf, b.chem));
            }
            for b in land.alive.iter().filter(|b| !b.m.fungus) {
                // A line that parts does so from its parent as the parent
                // stands after this step's sliding.
                let before = known.get(&b.id).or_else(|| now.get(&b.parent));
                seen(land, b, before);
            }
            known = now;
        }
    }

    /// Nothing leaps: from one step to the next a kind is itself, a little
    /// changed, and a line that parts is its parent, a little changed.
    #[test]
    fn no_child_leaps() {
        let mut land = Land::new(3);
        land.by_chance = false;
        let mut changes = 0u32;
        follow(&mut land, 12_000, |_, b, before| {
            let Some((was, had, leaf, chem)) = before else {
                return;
            };
            assert!(b.chem.greatest_step(chem) <= 1.0001, "its chemistry leaps");
            if b.plan != *was || b.leaf != *leaf {
                changes += 1;
            }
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
            assert!(p.forks.abs_diff(was.forks) <= 1, "{name}: forks");
            assert!(
                (p.even - was.even).abs() <= SHIFT + 1e-4,
                "{name}: evenness"
            );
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
        println!(
            "{changes} changes, none of them a leap; {} kinds ever",
            land.ever
        );
        assert!(changes > 1000);
    }

    /// What lives on the land came ashore: the founders arrive through
    /// one door, and another record through the same door gives another
    /// founder.
    #[test]
    fn life_reaches_the_land_through_one_door() {
        let mut land = Land::new(2);
        assert_eq!(land.alive.len(), 2);
        assert!(
            land.alive
                .iter()
                .all(|b| b.parent == 0 && b.plan.tall == 0.02)
        );
        let id = land.arrive(&Ashore {
            branch: Branch::Plant,
            size: 0.03,
            warm: 9.0,
            chem: Chem {
                poison: 0.5,
                ..Chem::NONE
            },
            from: Some(7),
        });
        let b = land.alive.iter().find(|b| b.id == id).expect("it arrived");
        assert!(!b.m.fungus);
        assert_eq!(
            (b.plan.tall, b.m.lives[0].0, b.chem.poison),
            (0.03, 9.0, 0.5)
        );
        // It stands at the wet end and nowhere else.
        assert!(b.a[..FLOODED].iter().all(|a| *a > 0.0));
        assert!(b.a[FLOODED..].iter().all(|a| *a == 0.0));
        let v = grow(&b.m.kind, u64::from(b.id), 1);
        assert!(!v.full.triangles.is_empty());
    }

    /// What being small is good for: with ground that has lately been
    /// cleared, a low plant under tall neighbours earns more than without,
    /// and a tall one earns less.
    #[test]
    fn a_land_grows_under_its_worlds_pull() {
        use crate::gravity::Pull;
        assert_eq!(Land::new(1).gravity, Pull::EARTH.get() as f32);
        let heavy = Land::under(1, Pull(2.0 * crate::gravity::EARTH));
        assert_eq!(heavy.gravity, 2.0 * crate::gravity::EARTH as f32);
        // The same stem stands less tall there, by the cube root of the pull.
        let wood = Stuff::stem(1.0);
        let here = strand::stands(wood, 0.3, Land::new(1).gravity, 1.0);
        let there = strand::stands(wood, 0.3, heavy.gravity, 1.0);
        assert!(
            (here / there - 2.0f32.cbrt()).abs() < 0.01,
            "{here} {there}"
        );
    }

    #[test]
    fn the_small_live_on_cleared_ground() {
        let land = Land::new(1);
        let b = land.alive.iter().find(|b| !b.m.fungus).expect("a plant");
        let mut m = b.m.clone();
        m.has |= invented::UPRIGHT | invented::STEM | invented::SEED;
        let of = |tall: f32, wood: f32, slender: f32| {
            let plan = Plan {
                tall,
                wood,
                slender,
                ..b.plan
            };
            // A leaf worth having, set closely on its twig.
            let leaf = Leaf {
                long: 0.06,
                many: 8,
                ..b.leaf
            };
            let mut m = m.clone();
            read_off(&mut m, &plan, &leaf);
            (body(&m, &plan, &leaf, &Chem::NONE), m)
        };
        let met = |open: f32| Met {
            wet: 0.8,
            warm: m.lives[0].0,
            water: Water::None,
            soil: 0.5,
            browse: 0.0,
            on_trunks: 0.0,
            threads: 0.0,
            gravity: crate::gravity::EARTH as f32,
            open,
            // A closed stand of trees ten metres tall.
            stands: vec![Stood {
                h: 10.0,
                shade: 4.0,
                crowd: 0.5,
            }],
        };
        let (low, low_m) = of(0.15, 0.0, 30.0);
        let (tall, tall_m) = of(10.0, 0.6, 14.0);
        // Under the trees a low plant earns little; with cleared ground
        // it earns more.
        assert!(earns(&low, &low_m, 0.1, &met(0.3)) > earns(&low, &low_m, 0.1, &met(0.0)));
        // The closed stand has less ground for it, and is the more crowded.
        assert!(
            earns_on(&tall, &tall_m, 0.1, &met(0.3), false)
                <= earns_on(&tall, &tall_m, 0.1, &met(0.0), false)
        );
        // On cleared ground itself the low is grown long before the tall:
        // the same earnings count ten times as much for a body a hand
        // high as for one of ten metres.
        assert!((soon(0.1) / soon(10.0) - 10.0).abs() < 1e-3);
    }

    /// Fungi at the roots pay on poor ground and cost on rich; and a land
    /// comes to have them.
    #[test]
    fn partners_at_the_roots() {
        let land = Land::new(1);
        let b = land.alive.iter().find(|b| !b.m.fungus).expect("a plant");
        let body = body(&b.m, &b.plan, &b.leaf, &b.chem);
        let met = |soil: f32, threads: f32| Met {
            wet: 0.8,
            warm: b.m.lives[0].0,
            water: Water::Marsh,
            soil,
            browse: 0.0,
            on_trunks: 0.0,
            threads,
            gravity: crate::gravity::EARTH as f32,
            open: 0.0,
            stands: Vec::new(),
        };
        let earns = |soil: f32, threads: f32| earns(&body, &b.m, 0.1, &met(soil, threads));
        let (poor, poor_with) = (earns(0.05, 0.0), earns(0.05, 0.6));
        let (rich, rich_with) = (earns(1.0, 0.0), earns(1.0, 0.6));
        println!(
            "the first mat on bare rock earns {poor:.3}, with fungi at its roots {poor_with:.3}; \
             on the best soil {rich:.3}, with them {rich_with:.3}"
        );
        assert!(poor_with > poor + 0.01);
        assert!(rich_with < rich);
        for seed in 1..=3 {
            let mut land = Land::new(seed);
            for _ in 0..40_000 {
                land.step();
            }
            let at_roots = land
                .alive
                .iter()
                .filter(|b| b.m.fungus && b.m.light == ROOTS)
                .count();
            let fungi = land.alive.iter().filter(|b| b.m.fungus).count();
            println!(
                "land {seed}: fungi at roots first after {} million years; after {:.0}, {at_roots} of {fungi} kinds of fungus live there",
                land.partnered.map_or("no".into(), |t| format!("{t:.0}")),
                land.clock
            );
            assert!(land.partnered.is_some());
        }
    }

    /// Poison is paid for, and pays only where something eats: with
    /// nothing eating, a poisonous body earns less than a harmless one;
    /// where much is eaten, more.
    #[test]
    fn poison_pays_only_where_something_eats() {
        let land = Land::new(1);
        let b = land.alive.iter().find(|b| !b.m.fungus).expect("a plant");
        let strong = Chem {
            poison: 0.8,
            late: 0.3,
            sting: 0.0,
        };
        let (plain, armed) = (
            body(&b.m, &b.plan, &b.leaf, &Chem::NONE),
            body(&b.m, &b.plan, &b.leaf, &strong),
        );
        let met = |browse: f32| Met {
            wet: 0.9,
            warm: b.m.lives[0].0,
            water: Water::None,
            soil: 0.5,
            browse,
            on_trunks: 0.0,
            threads: 0.0,
            gravity: crate::gravity::EARTH as f32,
            open: 0.0,
            stands: Vec::new(),
        };
        let (safe, grazed) = (met(0.0), met(0.9));
        assert!(earns(&armed, &b.m, 0.1, &safe) < earns(&plain, &b.m, 0.1, &safe));
        assert!(earns(&armed, &b.m, 0.1, &grazed) > earns(&plain, &b.m, 0.1, &grazed));
    }

    /// Light has no edge: a plant that grows past its neighbour gains
    /// light by degrees, and of an equal neighbour half the shade falls
    /// on it.
    #[test]
    fn light_has_no_edge() {
        let met = Met {
            wet: 0.5,
            warm: 15.0,
            water: Water::None,
            soil: 0.5,
            browse: 0.0,
            on_trunks: 0.0,
            threads: 0.0,
            gravity: crate::gravity::EARTH as f32,
            open: 0.0,
            stands: vec![Stood {
                h: 2.0,
                shade: 1.0,
                crowd: 0.5,
            }],
        };
        let mut before = met.light(1.0);
        let mut h = 1.0f32;
        while h < 4.0 {
            h *= 1.01;
            let now = met.light(h);
            assert!(now >= before, "light falls with height at {h}");
            assert!(now - before < 0.03, "light leaps at {h}: {before} to {now}");
            before = now;
        }
        let (under, level, above) = (met.light(0.2), met.light(2.0), met.light(20.0));
        assert!((level - (-0.5 * DIMS).exp()).abs() < 1e-4);
        assert!(under < (-0.95 * DIMS).exp() && above > 0.99);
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
                    firsts.push((b.m.gained, b.m.since));
                }
            });
            let last = land.readings.last().expect("a reading");
            println!(
                "seed {seed}: taller than a hand after {hand:.0?} (million years, changes in its line); a tree after {tree:.0?}; tallest ever {tallest:.1} m, now {:.1} m; {} plants, {} fungi; {} kinds of plant ever; rooted plants hold a third of the land from {:.0?}",
                last.tallest, last.plants, last.fungi, land.ever_plants, land.covered
            );
            let mut tall: Vec<f32> = land
                .alive
                .iter()
                .filter(|b| !b.m.fungus)
                .map(|b| b.plan.tall)
                .collect();
            tall.sort_by(f32::total_cmp);
            println!(
                "    heights at the end, least to greatest by fifths: {:?}",
                (0..=5)
                    .map(|n| format!("{:.2}", tall[(n * (tall.len() - 1)) / 5]))
                    .collect::<Vec<_>>()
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
            let forking = |n: u8| {
                land.alive
                    .iter()
                    .filter(|b| !b.m.fungus && b.plan.forks == n)
                    .count()
            };
            let slender: Vec<f32> = land
                .alive
                .iter()
                .filter(|b| !b.m.fungus)
                .map(|b| b.plan.slender)
                .collect();
            println!(
                "    stems that fork not at all, once, twice, three times: {} {} {} {}; times as tall as thick, least to greatest: {:.0} to {:.0}",
                forking(0),
                forking(1),
                forking(2),
                forking(3),
                slender.iter().copied().fold(f32::MAX, f32::min),
                slender.iter().copied().fold(0.0, f32::max),
            );
            for fungus in [false, true] {
                let of: Vec<Fare> = land
                    .alive
                    .iter()
                    .filter(|b| b.m.fungus == fungus)
                    .map(Land::fare)
                    .collect();
                let share = |test: &dyn Fn(&Fare) -> bool| {
                    100 * of.iter().filter(|f| test(f)).count() / of.len().max(1)
                };
                println!(
                    "    {}: {}% sicken or worse, {}% poisonous or deadly, {}% sting, {}% foul the air; {}% nourishing or better",
                    if fungus { "fungi" } else { "plants" },
                    share(&|f| f.poison >= 0.15),
                    share(&|f| f.poison >= 0.45),
                    share(&|f| f.touch >= 0.2),
                    share(&|f| f.air >= 0.2),
                    share(&|f| f.food >= 0.4),
                );
            }
            if let Some((_, kinds)) = hand {
                assert!(
                    kinds >= 15,
                    "seed {seed}: a hand's height after only {kinds} changes"
                );
            }
            if let Some((_, kinds)) = tree {
                assert!(
                    kinds >= 60,
                    "seed {seed}: a tree after only {kinds} changes"
                );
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
