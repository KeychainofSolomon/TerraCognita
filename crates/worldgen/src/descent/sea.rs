//! Selection under the sea, on bodies the engine can grow.
//!
//! The same frame as `evolve`, seen through the sea. There a strip of land
//! runs from wet to dry; here one runs from a warm shore over the edge of
//! the shelf, across the deep floor and its vents, and up to a cold shore.
//! On land everything turns on light and water. Under the sea light is gone
//! after a hundred metres, food comes from above as a thin rain, and most
//! that stands still is an animal, which can be eaten. So here:
//!
//! - One founder: a crust of cells without walls, which soaks up what is
//!   dissolved. The kingdoms part from it, each by what its cells take up:
//!   light-eaters kept in every cell make a weed; a wall and threads that
//!   soak up the dead make a rot; what keeps its cells bare stays free to
//!   swallow, to move and to feel, and is an animal. A wall is for good.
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
use crate::fare::{Chem, Fare, Flesh};
use crate::sea::dwellers::{DWELLERS, Dweller, Form, Glow, Size, Way};
use crate::sea::frame::{Allow, Frame, Ring, Worth};
use crate::sea::heat::Ages;
use crate::sea::inside::Inside;
use crate::sea::moving::Hull;
use crate::sea::pigment::{self, Bands, Pigments};
use crate::sea::senses::{self, Door, Senses};
use crate::sea::skins::{Skin, Traits};
use crate::sea::{cloudy, daylight, warmth};
use crate::seed::mix;
use crate::strand::{self, Ashore, Branch, Stuff};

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
/// Earth's pull, from the one page that may name it (`crate::gravity`).
const EARTHS: f32 = crate::gravity::EARTH as f32;
/// How often a kind that earns the same takes its parent's place.
const BY_CHANCE: f32 = 0.1;
/// How many kinds each kind of the lab stands for. An ocean holds kinds by
/// the million, and each new one is a throw of the dice for every invention;
/// the lab's strip holds some tens. With one throw each, what an ocean finds
/// in a few million years takes the lab hundreds of millions, and a chain of
/// inventions falls further behind at every link. So each new kind throws
/// this many times, for every invention alike: none is favoured over
/// another. The owner's word: "we need more dice rolls then".
const TRIES: f32 = 20.0;

/// What is walled has no doors: the owner's rule for plants, and a rot's
/// cells are shut in the same way.
const NO_DOORS: Senses = Senses {
    keen: [0.0; 6],
    feels: [0.0; 4],
};

/// How much seldomer an invention comes than its own chance says.
const RARE: f32 = 0.04;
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
    /// A stiff rod along the back: muscle that pulls on one side then bends
    /// the body, where without it it would only shorten it.
    pub const ROD: u32 = 1 << 20;
    /// Muscle in blocks down both sides, pulling one after another, so that
    /// a wave runs along the body and drives the water back.
    pub const WAVE: u32 = 1 << 21;
    /// A hind end drawn out and flattened, which the wave drives.
    pub const TAIL: u32 = 1 << 22;
    /// Light-eaters taken into every cell and kept, and a wall round each
    /// cell. From here on the line is a weed. The wall holds it up for
    /// nothing, and shuts it off from swallowing, from muscle and from
    /// nerve: so a weed has no doors.
    pub const LIGHT: u32 = 1 << 23;
    /// A wall round each cell, and threads that soak up what has died and
    /// settled. Walled like a weed and for the same price, but fed like an
    /// animal: the third kingdom.
    pub const ROT: u32 = 1 << 24;

    /// The bit, its name, what it needs first, whether it is a weed's, and
    /// the chance that a child which could invent it does.
    pub const ALL: [(u32, &str, u32, bool, f32); 25] = [
        // The kingdoms part first: see `Sea::part`.
        (LIGHT, "light-eaters kept in its cells", 0, false, 0.30),
        (ROT, "walls, and threads through the dead", 0, false, 0.08),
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
        (FRONT, "a front and a back", 0, false, 0.16),
        (TUBE, "tubes to hide in", FRONT, false, 0.08),
        (SHELL, "a shell of two valves", FRONT, false, 0.08),
        (COIL, "a coiled shell that floats", SHELL, false, 0.05),
        (FIVES, "a body on fives", FRONT, false, 0.08),
        (LEGS, "legs of water", FIVES, false, 0.05),
        (MICROBES, "microbes that feed it", FRONT, false, 0.12),
        (ROD, "a stiff rod along the back", FRONT, false, 0.08),
        (WAVE, "muscle in blocks that bends it", ROD, false, 0.08),
        (TAIL, "a tail that drives", WAVE, false, 0.10),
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
    /// Degrees it is at home in, how many degrees about that it bears, and
    /// the depth, as a natural logarithm.
    pub warm: f32,
    pub bears: f32,
    /// How used it is to poison in what it eats, from 0 to 1. What eats
    /// the poisonous grows used to it, at a price.
    pub used: f32,
    pub deep: f32,
    /// Its inside, as the four elements: see `sea::inside`. Its earth is
    /// how armoured it is.
    pub inside: Inside,
    /// Poison in its flesh and what it does to skin: the same record as on
    /// land, `crate::fare`.
    pub chem: Chem,
    /// What its food brought it last: how much of the warm stuff of
    /// colour, and how much poison. Not inherited; a child has it from
    /// what it eats.
    pub fed: (f32, f32),
    /// How many times its surface has turned into another.
    pub turns: u32,
    /// What colours it: see `sea::pigment`.
    pub pig: Pigments,
    /// Its six doors: see `sea::senses`. A weed has none.
    pub senses: Senses,
}

/// What was tried and what came of it, counted.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    /// Variants tried against their parents; those that would earn more;
    /// those that took the parent's place.
    pub tried: u64,
    pub better: u64,
    pub took: u64,
    /// Lines that parted.
    pub parted: u64,
    /// For each invention, in the order of `invented::ALL`: partings in
    /// which the line had what it needs first and was of the right
    /// kingdom; of those, how many were barred by what the line already
    /// is, were too young, had not the inside for it, missed the throw,
    /// and made it.
    pub gates: [[u32; 6]; 25],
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
    /// Counts for measuring what holds a sea back; nothing reads them but
    /// the tests. See [`Tally`].
    pub tally: Tally,
    pub ever: u32,
    /// What was invented first: the invention, when, and by the how
    /// manieth form of its line.
    pub firsts: Vec<(u32, f64, u32)>,
    /// The world's ages of warmth and cold, and what they make of this
    /// step: degrees about the middle, and metres the sea stands lower.
    pub ages: Ages,
    pub age: f32,
    pub level: f32,
    /// The world it lies on, its sun, and for each site how much of the
    /// equator's sunshine it gets through a year and by how many degrees
    /// its water swings.
    pub world: World,
    sun: crate::heavens::sun::Sun,
    sunshine: Vec<f32>,
    swing: Vec<f32>,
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
    /// The sun's light at the surface, the swing of the water through
    /// the year, and how hard the waves pull at what stands here.
    sun: f32,
    swing: f32,
    wave: f32,
    drifting: f32,
    cloud: f32,
    falls: f32,
    mud: f32,
    graze: f32,
    prey: f32,
    grazers: f32,
    hunters: f32,
    on: [f32; 8],
    /// The same of what is small enough for cracks and undersides.
    on_low: [f32; 8],
    /// The same of what is afloat in the water above.
    afloat: [f32; 8],
    /// The colour of the ground here, with what grows on it.
    back: Bands,
    /// The share of the time it lies out of the water: nothing, for all
    /// but the strand.
    out: f32,
    /// How used to poison those are that graze here, and those that hunt:
    /// against them a poison guards the less.
    used: (f32, f32),
    /// Food here that poison keeps from a mouth not used to it: of weeds,
    /// and of prey.
    kept: (f32, f32),
    /// How keen the eyes are of those that hunt here: colour counts only
    /// by who looks.
    sees: f32,
}

/// From 0 to 1 as `t` goes from 0 to 1, without a corner. Nothing that a
/// kind earns turns on a border: small steps find every border and stop
/// just beyond it.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Sites at each end of the strip that the tide leaves dry for a share of
/// the time: the strand. The outermost lies highest.
pub const STRAND: usize = 4;

/// How high a site of the strand lies, as a share of how far the tide
/// rises above its middle; and far below for all the sea.
pub fn level(x: usize) -> f32 {
    let from_shore = x.min(SITES - 1 - x);
    if from_shore < STRAND {
        [0.8, 0.4, 0.0, -0.4][from_shore]
    } else {
        -100.0
    }
}

/// Metres down at a site: strand, shelf, slope, deep floor, slope, shelf,
/// strand.
pub fn depth(x: usize) -> f32 {
    let from_shore = x.min(SITES - 1 - x);
    // On the strand: the water that stands there while the tide is in.
    if from_shore < STRAND {
        return [0.15, 0.3, 0.5, 0.8][from_shore];
    }
    let far = (from_shore - STRAND) as f32 / (23 - STRAND) as f32;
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

/// The world a sea lies on. Earth's values are settings like any others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct World {
    /// How hard it pulls, in metres per second, every second.
    /// Its pull, as every world carries it: see `crate::gravity`.
    pub pull: crate::gravity::Pull,
    /// Tilt of its axis, in radians: the strength of its seasons.
    pub tilt: f32,
    /// Years the world was old when the lab begins. Its sun was fainter
    /// then, and grows brighter as the lab runs (`heavens::sun`).
    pub began: f64,
    /// How bright its sun is today, against Earth's.
    pub star: f32,
    /// How deep that sun's light goes into clear water, against the light
    /// of Earth's sun. Water swallows red first: the light of a red sun is
    /// gone after a few metres.
    pub reach: f32,
    /// How far the tide rises above its middle, in metres. Without a
    /// tide a world has a waterline and no strand.
    pub tide: f32,
}

impl World {
    pub fn earth() -> Self {
        Self {
            pull: crate::gravity::Pull::EARTH,
            tilt: 0.409,
            began: 3.7e9,
            star: 1.0,
            reach: 1.0,
            tide: 1.0,
        }
    }
}

/// What a line may do with its frame, from what it has invented. An
/// invention draws no body: it lets measures leave where they were held.
pub fn allowed(has: u32, weed: bool) -> Allow {
    let got = |bits: u32| has & bits != 0;
    let mut a = Allow::CRUST;
    if weed {
        if got(HOLDFAST) {
            // It holds on, rises and bears blades.
            (a.rings, a.blades, a.buds) = (2, true, 3);
            (a.long, a.slender) = (3.0, 40.0);
        }
        if got(BLADDER) {
            (a.rings, a.pieces, a.long, a.slender) = (3, 12, 60.0, 400.0);
        }
        if got(ROOTS) {
            a.rings = 3;
        }
        return a;
    }
    if got(CANALS) {
        // Water is drawn through it: it may be a cup or a pipe.
        (a.hollow, a.long, a.slender, a.buds) = (1.0, 3.0, 6.0, 3);
    }
    if got(GLASS) {
        (a.slender, a.rings) = (25.0, 1);
    }
    if got(POLYP) {
        // A mouth with a ring of stinging arms around it, and a gut.
        a.rings = 2;
        a.around = (1, 12);
        a.hollow = a.hollow.max(0.6);
        (a.long, a.slender) = (2.0, 8.0);
    }
    if got(COLONY) {
        a.buds = 4;
    }
    if got(BELL) {
        // Set free, a polyp may tip over and hang mouth down: a bell.
        a.stands = (-1.0, 1.0);
        a.hollow = 1.0;
    }
    if got(LIME | HORN) {
        (a.long, a.slender) = (6.0, 30.0);
    }
    // Whatever can lay down hard stuff can harden its outgrowths: spines,
    // horns, plates, claws.
    a.hard = got(LIME | HORN | GLASS | SHELL | FIVES);
    if got(HORN) {
        (a.pieces, a.feathers, a.jointed) = (16, true, true);
    }
    if got(COMBS) {
        a.rings = a.rings.max(1);
        a.around = (1, 8);
        (a.long, a.slender) = (1.5, 5.0);
    }
    if got(FRONT) {
        // Two sides, a head and a tail. It may lie down and stretch.
        a.around = (2, 2);
        a.stands = (0.0, 1.0);
        (a.pieces, a.rings, a.blades) = (20, 3, true);
        (a.long, a.slender) = (3.0, 40.0);
    }
    if got(TUBE) {
        a.feathers = true;
    }
    if got(SHELL) {
        a.coil = 3.5;
    }
    if got(FIVES) {
        // A skeleton of plates under the skin, and sides that can become
        // more than two again: three, four, five and on, one at a time.
        a.around = (2, 9);
        a.jointed = true;
    }
    a
}

/// The ways something with such a body can live.
fn ways(has: u32, f: &Frame, weed: bool) -> Vec<Way> {
    if weed {
        return vec![Way::Light];
    }
    if has & ROT != 0 {
        return vec![Way::Mud];
    }
    let limbs = f.rings.iter().any(|r| r.count > 0);
    // What has neither mouth nor canals takes what is dissolved in the
    // water through its skin, and nothing else can: a mouth or a canal is
    // skin given up for it. So the first way of living is never crowded
    // out by those that came from it, and the simple stay.
    if has & (CANALS | POLYP | FRONT | COMBS) == 0 {
        return vec![Way::Soak];
    }
    let mut can = vec![Way::Strain];
    // To hunt it must seize: combs, stinging arms, or the arms of a body
    // with a head.
    if has & COMBS != 0 || (limbs && has & (POLYP | FRONT) != 0) {
        can.push(Way::Hunt);
    }
    // To graze or to eat its way through mud it must move, and on the
    // ground: what is afloat cannot.
    if has & (FRONT | LEGS) != 0 && has & (BELL | COMBS | COIL) == 0 {
        can.extend([Way::Graze, Way::Mud]);
    }
    if has & GUESTS != 0 {
        can.push(Way::Garden);
    }
    if has & MICROBES != 0 {
        can.push(Way::Vent);
    }
    can
}

/// Surfaces that one can turn into, because the same process makes both.
/// Whether a build can grow a surface. A surface is not a coat put on: it
/// is what a way of growing leaves behind. Pores and pipes are the outside
/// of a body that pumps water through itself; cups are the mouths of
/// polyps; scales and scutes are laid down in the skin of an animal that
/// has a fore end and something hard to make them of. So a sponge does
/// not come to wear scales, nor a fish the pores of a sponge. (The owner:
/// "a sponge wont develop reptilian-type skin pattern", "or a fish
/// conversely wont have sponge skin".)
fn fits(skin: Skin, has: u32, weed: bool) -> bool {
    use Skin::*;
    let hard = has & (LIME | HORN | GLASS | SHELL | FIVES) != 0;
    let front = has & FRONT != 0;
    match skin {
        // What any soft thing can have: bare, warted, coloured, banded.
        Plain | Warts | Pigment | Rings | Maze | Mesh | Net => true,
        // The blade of a weed and its veins.
        Blade | Veins => weed,
        // What lies on a rock and grows at its edge.
        Crust | Gills => !front,
        // Floats and blisters.
        Bubbles => !front,
        // Pores, sieves, pipes, cells: a body that water is pumped through.
        // Only a sponge has them, and the first crust it came from: not
        // what has polyps or combs, and nothing walled.
        Sponge | Sieve | Tubes | Honeycomb => !weed && !front && has & (POLYP | COMBS | ROT) == 0,
        // The mouths and columns of polyps, and a bell's own skin.
        Cups | Column | Petals | Bell => !weed && !front && has & (POLYP | BELL | COMBS) != 0,
        Glass => has & GLASS != 0,
        Shell => has & (SHELL | LIME) != 0,
        // A box of plates grown edge to edge.
        Test | Plates => has & (LIME | FIVES | SHELL) != 0,
        // Outgrowths of something hard.
        Knobs | Thorns | Barbs => hard,
        // Scales and scutes: laid down in the skin of what goes about.
        Scutes | Flakes => front && hard,
        // A coat in pieces with joints between.
        Joints => has & LEGS != 0 || (front && hard),
    }
}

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

/// What a body is to the sea: read off its frame, for the world it is on.
struct Life {
    h: f32,
    cost: f32,
    /// How much of it can be eaten, and how much its poison and its sting
    /// keep off what would eat it.
    soft: f32,
    guards: f32,
    swims: bool,
    moves: bool,
    /// Metres down, of its own if it swims.
    at: f32,
    far: usize,
    w: Worth,
    /// Metres its inside may lie from the water, in water of 10 degrees.
    breathes: f32,
    /// How tall it may stand before it buckles under its own weight, in
    /// metres; and how readily it gives way to the water's pull in place
    /// of breaking.
    buckles: f32,
    gives: f32,
    /// How fast it can multiply at best, a step.
    quick: f32,
    /// How much of it finds room in cracks and under stones, where the
    /// large cannot follow.
    hidden: f32,
    /// What it throws back of each colour, how much of it lets light
    /// through, and how much of the sun's burning its skin keeps out.
    throws: Bands,
    clear: f32,
    shield: f32,
    /// How much of a bell it is: hollow, and hanging mouth down.
    stroke: f32,
    /// How fast it is for what it is, from 0, still, towards 1: by its
    /// shape and its strength. Only what goes one end first has a speed.
    fast: f32,
    /// What its inside is worth, element by element.
    ins: Inside,
    /// What it is made of and how thick it stands, for `strand::stands`.
    stuff: Stuff,
    across: f32,
}

/// How much of the warm stuff its food brings it. Only what lives by light
/// makes it; it is passed on by being eaten, thinner at every remove, and
/// what feeds on microbes of the hot ground gets next to none.
fn supply(way: Way) -> f32 {
    match way {
        Way::Light | Way::Graze | Way::Garden => 1.0,
        Way::Strain => 0.8,
        Way::Hunt => 0.7,
        Way::Soak => 0.35,
        Way::Mud => 0.3,
        Way::Vent => 0.05,
    }
}

/// How strong what it makes itself to poison or to sting is. That, and not
/// what it has gathered, is what colours it.
fn chemistry(c: &Creature) -> f32 {
    (c.chem.poison + 0.5 * c.chem.sting).min(1.0)
}

/// How wide a body's mouth is, from 0, none, to 1. A weed has none; a
/// crust soaks up what it lives on, and a body that pumps takes water in
/// by many small pores. A mouth comes with a gut: the one opening of a sac,
/// and later the fore end of a gut that runs through. How wide follows
/// from what it takes: what hunts swallows large things whole; what
/// catches drift opens wide for it; what grazes rasps with a small one.
fn mouth_of(has: u32, way: Way, weed: bool) -> f32 {
    if weed || has & (POLYP | FRONT | COMBS) == 0 {
        return 0.0;
    }
    match way {
        Way::Hunt => 0.9,
        Way::Strain | Way::Garden => 0.7,
        Way::Mud => 0.55,
        _ => 0.4,
    }
}

/// How far the build of a body lets each element go. These are the grades
/// of bodies: cells together; a body that pumps; two layers with a hollow
/// that digests; three layers, where blood, gut and muscle can become all
/// they can be. Hard stuff is what lets earth be more than a skin.
fn most_inside(has: u32, weed: bool) -> Inside {
    let earth = if has & (LIME | SHELL | FIVES | GLASS | HORN) != 0 {
        1.0
    } else {
        0.35
    };
    let (water, fire, wind) = if weed || has & ROT != 0 {
        // Sap, and next to nothing of what an animal burns and moves by.
        (0.3, 0.05, 0.05)
    } else if has & FRONT != 0 {
        (1.0, 1.0, 1.0)
    } else if has & (POLYP | COMBS) != 0 {
        (0.3, 0.4, 0.4)
    } else if has & CANALS != 0 {
        (0.2, 0.12, 0.2)
    } else {
        (0.12, 0.12, 0.15)
    };
    Inside {
        earth,
        water,
        fire,
        wind,
    }
}

/// Whether a body's inside has grown far enough for an invention: a gut
/// needs some fire, a body that swims some wind, a head all three, hard
/// stuff a skin to lay it into.
fn grown_to(ins: &Inside, bit: u32) -> bool {
    let (earth, water, fire, wind) = match bit {
        // To pump, hairs that beat together.
        CANALS => (0.0, 0.0, 0.0, 0.04),
        // A hollow that digests, and arms that move.
        POLYP => (0.0, 0.0, 0.04, 0.03),
        COMBS => (0.0, 0.0, 0.0, 0.10),
        BELL => (0.0, 0.0, 0.0, 0.12),
        // A head: it moves towards its food and takes it in.
        FRONT => (0.0, 0.0, 0.04, 0.05),
        LIME | HORN | GLASS | SHELL => (0.18, 0.0, 0.0, 0.0),
        FIVES => (0.18, 0.15, 0.0, 0.0),
        LEGS => (0.0, 0.15, 0.0, 0.20),
        // A rod is cells swollen tight in a sheath; the blocks are muscle
        // and the nerves that fire them in turn.
        ROD => (0.05, 0.10, 0.0, 0.0),
        WAVE | TAIL => (0.0, 0.0, 0.0, 0.25),
        _ => (0.0, 0.0, 0.0, 0.0),
    };
    ins.earth >= earth && ins.water >= water && ins.fire >= fire && ins.wind >= wind
}

/// The poison a kind carries: its own, and of what its food brought as much
/// as it is used to. What is gathered costs nothing to make.
fn carried(c: &Creature) -> Chem {
    Chem {
        // It can keep only what it can bear.
        poison: (c.chem.poison + 0.5 * c.fed.1 * c.used).min(1.0),
        ..c.chem
    }
}

/// How much its poison and its sting keep off one who eats it, when those
/// that eat there are this used to poison. Being used to poison is no help
/// against a sting.
fn keeps_off(chem: &Chem, used: f32) -> f32 {
    Chem {
        poison: chem.poison * (1.0 - used),
        ..*chem
    }
    .guards()
}

/// What a mouthful of it gives, against soft flesh with nothing in it.
fn food_in(soft: f32, chem: &Chem) -> f32 {
    let flesh = Flesh {
        soft,
        rich: 0.0,
        dust: 0.0,
    };
    Fare::of(&flesh, chem).food / 0.5
}

/// Its colours, as they follow from what it is made of. Of one kind some
/// are a little darker and some a little warmer; tips and young growth
/// show most of what is vivid in it.
fn paint(c: &mut Creature) {
    let p = c.pig;
    let chemistry = chemistry(c);
    let within = |v: Bands| v.map(|x| x.clamp(0.015, 0.9));
    if c.weed {
        let of = |dense: f32, warm: f32| {
            within(
                Pigments {
                    dense: dense.clamp(0.05, 1.0),
                    warm: warm.min(1.0),
                    ..p
                }
                .throws_as_weed(chemistry),
            )
        };
        c.body.colours = [
            of(p.dense, p.warm),
            of(p.dense + 0.15, p.warm),
            of(p.dense, p.warm + 0.25),
        ];
        // Young growth is paler, and shows more of what the weed makes.
        c.body.tip = within(p.at_tips().throws_as_weed(p.tips_show(chemistry)));
        return;
    }
    let food = c.fed.0;
    // Clear flesh is drawn as glass: the water seen through it.
    let glass = |v: Bands| {
        let t = 0.7 * p.clear;
        within([0, 1, 2].map(|k| v[k] + ([0.16, 0.26, 0.30][k] - v[k]) * t))
    };
    let of = |dark: f32, warm: f32, screen: f32| {
        glass(
            Pigments {
                dark: dark.min(1.0),
                warm: warm.min(1.0),
                screen: screen.min(1.0),
                ..p
            }
            .throws(food, chemistry),
        )
    };
    c.body.colours = [
        of(p.dark, p.warm, p.screen),
        of(p.dark + 0.15, p.warm, p.screen),
        of(p.dark, p.warm + 0.2, p.screen),
    ];
    // The ends of its outgrowths hold more of what is vivid in it.
    c.body.tip = glass(p.at_tips().throws(food, p.tips_show(chemistry)));
}

/// What those that stand at a site leave of the light and of the flow to
/// something of a height. Each takes by how much taller it is: one far
/// taller all it can, an equal half, one far lower nothing. So a little
/// more height is always a little more light, and no one takes all.
fn left(stands: &[(f32, f32, f32)], h: f32) -> (f32, f32) {
    let (mut light, mut flow) = (0.0, 0.0);
    let own = h.powi(4);
    for (tall, takes_light, takes_flow) in stands {
        let over = tall.powi(4) / (tall.powi(4) + own);
        light += takes_light * over;
        flow += takes_flow * over;
    }
    ((-light).exp(), (-flow).exp())
}

fn frame_of(c: &Creature) -> Frame {
    c.body.frame.unwrap_or(Frame::CRUST)
}

fn life(c: &Creature, world: &World) -> Life {
    let d = &c.body;
    let w = frame_of(c).worth();
    let ins = c.inside.worth();
    let h = w.high.max(0.005);
    let swims = !c.weed && c.has & (BELL | COMBS | COIL) != 0;
    let moves = !c.weed && c.has & (FRONT | LEGS) != 0;
    // Only a skeleton makes a body hard; a thick skin does not.
    let hard = if c.has & (LIME | SHELL | FIVES | GLASS | HORN) != 0 {
        c.inside.earth
    } else {
        0.0
    };
    // What it costs to be: its bulk, and every part it keeps up.
    let across = 1.6 * w.bulk.cbrt();
    let size = match d.way {
        _ if swims => 0.020 * across.min(30.0).powf(0.45),
        Way::Light => 0.040 * across.powf(0.5),
        _ => 0.050 * across.powf(0.8),
    };
    let f = frame_of(c);
    let rings = f.rings.iter().filter(|r| r.count > 0).count() as f32;
    let limbs: f32 = f
        .rings
        .iter()
        .map(|r| f32::from(r.count) * f32::from(f.around.max(1)) * f32::from(r.over))
        .sum();
    let odd = strain(d.skin, &d.traits) + strain(d.frill, &d.frill_traits);
    // Standing: a column buckles under its own weight in water at a height
    // that goes with the cube root of its stiffness times the square of
    // its foot, over its weight in water and the world's pull.
    let stiff = 3.0e5 * (1.0 + 2.0e4 * hard) * if c.has & GLASS != 0 { 1.5 } else { 1.0 };
    let heavy = if c.weed && c.has & BLADDER != 0 {
        // Gas carries it.
        4.0
    } else {
        40.0 + 1500.0 * hard
    };
    // The one formula for both sides of the waterline. Here in water; on
    // the strand it is asked again with the share of time out of it.
    let stuff = Stuff {
        stiff,
        dense: 1000.0 + heavy,
    };
    let buckles = strand::stands(stuff, 2.0 * w.foot, world.pull.get() as f32, 0.0);
    // Hard armour is a weight to carry for what moves, and to keep afloat
    // for what swims; chambers of gas take most of it.
    let pull = (world.pull.get() as f32) / EARTHS;
    let carries = if swims {
        0.12 * hard * pull * if c.has & COIL != 0 { 0.3 } else { 1.0 }
    } else if moves {
        0.05 * hard * pull
    } else {
        0.0
    };
    // How deep the inside may lie and still be fed: fluids carry inwards
    // (water), and breath is drawn in (wind). A body that draws the sea
    // through itself is all gill.
    let breathes = if c.weed {
        f32::MAX
    } else {
        0.03 * (1.0 + 7.0 * ins.water)
            * (1.0 + ins.wind)
            * if c.has & CANALS != 0 { 1.5 } else { 1.0 }
    };
    Life {
        h,
        cost: 0.10
            + size
            + c.inside.cost()
            // Doors cost upkeep whether they are used or not.
            + 0.3 * c.senses.cost()
            // To be used to poison is upkeep: it is broken down or walled off.
            + 0.06 * c.used
            + if d.glow == Glow::None { 0.0 } else { 0.04 }
            + 0.003 * c.has.count_ones() as f32
            + 0.004 * rings
            + 0.0006 * limbs
            // Hard stuff is dearer to lay down than flesh.
            + 0.6 * w.hard_bulk.cbrt().powf(0.8) * 0.05
            + carries
            + 0.03 * odd
            + c.pig.cost(c.fed.0, c.weed),
        soft: 1.0 - 0.85 * c.inside.earth,
        guards: carried(c).guards(),
        swims,
        moves,
        at: c.deep.exp(),
        far: if swims {
            6
        } else if moves {
            5
        } else if d.way == Way::Light {
            2
        } else {
            4
        },
        w,
        breathes,
        buckles,
        gives: if c.weed {
            2000.0
        } else {
            1.0 + 9.0 * (1.0 - hard)
        },
        // The small multiply faster: by about the fourth root of bulk.
        // And what burns hotter lives faster.
        quick: (0.3 * (0.1 / h).powf(0.12)).clamp(0.16, 0.5) * (1.0 + 0.4 * ins.fire),
        hidden: 1.0 - ease((h - 0.02) / 0.06),
        throws: c.pig.throws(c.fed.0, chemistry(c)),
        clear: c.pig.see_through(hard),
        stroke: f.hollow * (0.5 - 0.5 * f.stands).clamp(0.0, 1.0),
        fast: if moves {
            let wide = f.long * f.girth;
            let hull = Hull {
                long: f.long,
                wide,
                high: wide * f.flat,
                fore: f.fore,
                aft: f.aft,
                rough: (w.extent / f.long.max(1e-4) - 1.0).clamp(0.0, 3.0),
            };
            // Its strength: what it has of muscle and nerve, by its bulk,
            // and how much of that reaches the water. What creeps or rows
            // with small limbs uses little of its body. A wave along the
            // whole trunk uses most of it, and a tail gives the wave a
            // blade to push with.
            let drives = if c.has & TAIL != 0 {
                6.0
            } else if c.has & WAVE != 0 {
                3.0
            } else if c.has & ROD != 0 {
                // With a rod even plain muscle bends the body a little.
                1.5
            } else {
                1.0
            };
            let lengths = hull.speed(drives * ins.wind * w.bulk);
            // Against what a middling body of the lab does: eight lengths.
            lengths / (lengths + 8.0)
        } else {
            0.0
        },
        ins,
        stuff,
        across: 2.0 * w.foot,
        // A hard coat keeps the sun out as well.
        shield: 1.0 - (1.0 - c.pig.shields(c.fed.0, hard)) * (1.0 - 0.8 * hard),
    }
}

impl Sea {
    /// A sea on a world like Earth.
    pub fn new(seed: u64) -> Self {
        Self::on(seed, World::earth())
    }

    /// A sea on a world of one's choosing.
    pub fn on(seed: u64, world: World) -> Self {
        // The strip runs from the warm shore towards the cold one as from
        // the equator to 55 degrees. Through a year the far sites get
        // less sunshine, and their water swings more.
        let heat = crate::sea::heat::Settings::earth(6_371_000.0, f64::from(world.tilt));
        let most = crate::sea::heat::sunshine_of_year(0.0, heat.tilt);
        let (mut sunshine, mut swing) = (Vec::new(), Vec::new());
        for x in 0..SITES {
            let lat = f64::from(Self::latitude(x));
            sunshine.push((crate::sea::heat::sunshine_of_year(lat.sin(), heat.tilt) / most) as f32);
            let up = glam::DVec3::new(lat.cos(), lat.sin(), 0.0);
            let through: Vec<f64> = (0..12)
                .map(|m| {
                    crate::sea::heat::surface(up, f64::from(m) / 12.0, &heat, &|_| false, &|_| 0.0)
                })
                .collect();
            let (low, high) = through
                .iter()
                .fold((f64::MAX, f64::MIN), |(l, h), t| (l.min(*t), h.max(*t)));
            swing.push((0.5 * (high - low)) as f32);
        }
        let mut sea = Self {
            clock: 0.0,
            alive: Vec::new(),
            log: Vec::new(),
            readings: Vec::new(),
            by_chance: true,
            tally: Tally::default(),
            ever: 0,
            firsts: Vec::new(),
            ages: Ages::earth(seed),
            age: 0.0,
            level: 0.0,
            world,
            sun: crate::heavens::sun::Sun::new(seed, Default::default()),
            sunshine,
            swing,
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
        sea.found();
        sea.say("A crust covers the first rocks".into());
        sea
    }

    /// How far a site lies from the equator, in radians.
    fn latitude(x: usize) -> f32 {
        x as f32 / (SITES - 1) as f32 * 0.96
    }

    /// The sun's light at the surface of a site, against Earth's at the
    /// equator today: by the sun's age, and by the latitude.
    fn sunlight(&self, x: usize) -> f32 {
        let now = self.sun.at_age(self.world.began + self.clock * 1.0e6).light as f32;
        self.world.star * now * self.sunshine[x]
    }

    /// A crust as the living ones are: their surface and colours.
    fn crust(weed: bool) -> Dweller {
        let like: Vec<&Dweller> = DWELLERS
            .iter()
            .filter(|d| d.form == Form::Lumps && (d.way == Way::Light) == weed)
            .collect();
        let mut body = *like[if weed { like.len() - 1 } else { 0 }];
        (body.name, body.homes) = ("", &[(Cover::SeaFloor, 1.0)]);
        body.frame = Some(Frame::CRUST);
        if !weed {
            body.way = Way::Soak;
        }
        body.tallest = Frame::CRUST.worth().extent;
        body
    }

    /// The first crust: many cells of the one kind that was there, bare
    /// of walls. Everything else in the lab comes from it.
    fn found(&mut self) {
        let weed = false;
        let body = Self::crust(weed);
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
            bears: 5.5,
            used: 0.0,
            deep: 1.2,
            inside: Inside::FIRST,
            chem: Chem::NONE,
            fed: (supply(body.way), 0.0),
            turns: 0,
            pig: Pigments::FIRST,
            senses: Senses::FIRST,
        };
        let mut c = c;
        paint(&mut c);
        let mut a = vec![0.0; SITES];
        a[STRAND..STRAND + 8].fill(0.1);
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

    /// Kinds that hold ground on the highest site of the strand: far
    /// enough up to be handed to the lab of the land, each as the record
    /// both labs understand. What is walled: weeds, and rots, which the
    /// land knows as fungi. The door ashore has no branch for animals yet.
    pub fn ashore(&self) -> Vec<Ashore> {
        self.alive
            .iter()
            .filter(|b| {
                (b.c.weed || b.c.has & ROT != 0) && (b.a[0] > 0.05 || b.a[SITES - 1] > 0.05)
            })
            .map(|b| Ashore {
                branch: if b.c.weed {
                    Branch::Plant
                } else {
                    Branch::Fungus
                },
                size: b.c.body.tallest,
                warm: b.c.warm,
                chem: carried(&b.c),
                from: Some(b.id),
            })
            .collect()
    }

    /// How many kinds hold ground on each level of the strand, lowest
    /// first, both shores together.
    pub fn on_the_strand(&self) -> [usize; STRAND] {
        let mut n = [0; STRAND];
        for (k, count) in n.iter_mut().enumerate() {
            let (x, y) = (STRAND - 1 - k, SITES - STRAND + k);
            *count = self
                .alive
                .iter()
                .filter(|b| b.a[x] > 0.05 || b.a[y] > 0.05)
                .count();
        }
        n
    }

    /// The share of the time a site lies out of the water: by the one
    /// formula for the shore, `strand::under`.
    fn out(&self, x: usize) -> f32 {
        1.0 - strand::under(level(x) * self.world.tide.max(0.0), self.world.tide)
    }

    /// Degrees of the air over a site, with the world's ages in it.
    fn air_at(&self, x: usize) -> f32 {
        air(x) + self.age + self.heat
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
    ///
    /// Everything a body earns or pays follows from its frame and from the
    /// place: nothing here knows what kind of thing it is.
    fn earns(&self, c: &Creature, l: &Life, x: usize, s: &Site, lit: f32, in_flow: f32) -> f32 {
        let d = &c.body;
        if l.swims && l.at > s.floor * 0.95 {
            return -0.3;
        }
        let pull = (self.world.pull.get() as f32) / EARTHS;
        let at = if l.swims {
            l.at
        } else {
            (s.floor - l.h).max(0.3)
        };
        let t = self.water(x, at);
        // Light: the sun's at this latitude, through ice, through cloudy
        // water and all the water above.
        let light = s.sun
            * daylight(at / self.world.reach, s.cloud)
            * (1.0 - self.dark)
            * (1.0 - 0.9 * s.ice)
            * if l.swims { 1.0 } else { lit };
        // Which colours of it are left down here.
        let colours = pigment::daylight(at / self.world.reach, s.cloud);
        // Warmth: it bears so many degrees about the one it is at home in.
        // Where the water swings through the year it meets both ends. What
        // bears much does nothing quite as well.
        let swing = s.swing * (-at / 60.0).exp();
        let bears = |t: f32| (-((t - c.warm) / c.bears).powi(2)).exp();
        let mut fits = 0.5 * (bears(t - swing) + bears(t + swing));
        // Out of the water it meets the air, which swings far more.
        if s.out > 0.0 {
            let (air, wide) = (self.air_at(x), 2.0 * s.swing + 4.0);
            fits += s.out * (0.5 * (bears(air - wide) + bears(air + wide)) - fits);
        }
        fits *= (5.5 / c.bears).min(1.4).sqrt();
        // Pressure, not depth: the same weight of water lies less deep on a
        // world that pulls harder.
        fits *= (-(((s.floor.max(0.5) * pull).ln() - c.deep) / 1.7).powi(2))
            .exp()
            .max(if l.swims { 1.0 } else { 0.0 });
        if d.way == Way::Vent && VENTS.contains(&x) {
            // Between hot and cold it finds the warmth it wants.
            fits = fits.max(0.75);
        }
        // Water runs faster the further from the ground, and no faster
        // beyond a few metres. What rises above the water gains nothing by
        // it: it lies on top.
        let up = (l.h.min(s.floor) / 0.1).max(0.1).powf(0.16).min(1.7);
        // Its doors, and whether there is light enough to see by.
        let keen = |door: Door| c.senses.keen[door as usize];
        let bright = ease(light * 4.0);
        let warm_enough = ((t - 16.0) / 4.0).clamp(0.0, 1.0);
        let bleached = 1.0 - 0.85 * ease((t - 29.5) / 2.0);
        // What it holds out to comb the water with, against its bulk. A
        // body that draws water through itself needs no arms for it.
        let combs = l.w.catches / l.w.bulk.powf(2.0 / 3.0);
        // Hairs that beat and a body that pumps bring more water past: wind.
        let catches = (if c.has & CANALS != 0 { 0.95 } else { 0.6 } + 0.6 * combs / (combs + 2.0))
            * (1.0 + 0.4 * l.ins.wind);
        // Near the top food drifts by; far down only what falls is left.
        let above = 0.95 * s.drifting.max(s.falls) * if l.swims { 1.0 } else { up * in_flow };
        let below = 0.95 * s.falls * up * in_flow * 1.5;
        // A bell beats: water is driven out of its hollow and drawn in past
        // the arms that hang from it. The more hollow and the more turned
        // over, the more of the water it works. (A stand-in until moving
        // is reckoned.)
        let beats = if l.swims { 0.8 + 0.6 * l.stroke } else { 1.0 };
        let strains = (above + (below - above) * ease((at - 100.0) / 100.0)) * catches * beats;
        let lure = match d.glow {
            Glow::Steady => 1.0 + 0.3 * ease((at - 80.0) / 80.0),
            _ => 1.0,
        };
        let limy = c.has & (LIME | SHELL) != 0;
        let lime = if c.has & LIME != 0 { 1.25 } else { 1.0 };
        // Its face to the light, against its bulk.
        let leaf = l.w.lit / l.w.bulk.powf(2.0 / 3.0);
        let leaves = 0.7 + 0.5 * leaf / (leaf + 4.0);
        // What it can seize with, against its own length.
        let grasp = l.w.reach / l.w.extent.max(1e-3);
        let seizes = (0.6 + 0.5 * grasp / (grasp + 4.0)) * (1.0 + 0.4 * l.ins.wind);
        let walks = (0.85
            + 0.3 * l.w.legs as f32 / (l.w.legs as f32 + 6.0)
            + if c.has & LEGS != 0 { 0.1 } else { 0.0 })
            * (1.0 + 0.4 * l.ins.wind);
        let gain = match d.way {
            Way::Light => {
                // What its catching stuff takes of the colours that are left.
                let light = light * c.pig.catches(colours);
                // It begins on the ground, small, and must live through
                // that: however near the light its top comes, a weed
                // cannot rise from ground that lies in the dark.
                let ground = s.sun
                    * daylight(s.floor / self.world.reach, s.cloud)
                    * (1.0 - self.dark)
                    * (1.0 - 0.9 * s.ice);
                let young = if l.swims {
                    1.0
                } else {
                    ground / (ground + 0.02)
                };
                1.35 * light / (light + 0.12) * young * (0.65 + 0.5 * s.drifting) * up * leaves
            }
            Way::Garden => {
                // The algae in its flesh get what its own colours let in.
                let light = light * c.pig.lets_in();
                1.15 * light / (light + 0.20) * warm_enough * bleached * lime * up.min(1.5) * leaves
                    + 0.35 * strains
            }
            Way::Strain => strains,
            // A rot does not go to the mud: its threads lie in it.
            Way::Mud if c.has & ROT != 0 => 0.8 * s.mud / (s.mud + 0.45),
            Way::Mud => 1.2 * s.mud / (s.mud + 0.45) * walks,
            Way::Graze => {
                // Used to poison, it eats what others must leave.
                let graze = s.graze + c.used * s.kept.0;
                0.9 * graze / (graze + 0.5 + s.grazers) * walks
            }
            Way::Hunt => {
                // With eyes it finds more where there is light; by smell
                // and by the stir of the water, anywhere.
                let finds = 1.0
                    + 0.35 * keen(Door::Eye) * bright
                    + 0.2 * keen(Door::Nose)
                    + 0.1 * keen(Door::Ear)
                    + 0.1 * keen(Door::Body);
                let prey = (s.prey + c.used * s.kept.1) * finds;
                // Seizing drifting food as well, a little.
                (0.95 * prey / (prey + 0.5 + s.hunters) * (0.6 + 0.6 * c.chem.sting)
                    * seizes
                    // What is fast runs its prey down.
                    * (0.8 + 0.5 * l.fast)
                    / 0.85
                    + 0.25 * strains)
                    * lure
            }
            Way::Vent if VENTS.contains(&x) => 1.6,
            Way::Vent => 0.04,
            // What is dissolved is taken by the skin: the more skin to the
            // bulk, the better. Thin, flat and frilled bodies do it best.
            Way::Soak => {
                let skin = l.w.surface / l.w.bulk.powf(2.0 / 3.0);
                0.5 * (0.4 + 0.6 * s.drifting) * skin / (skin + 6.0)
                    * 2.0
                    * (1.0 + 0.3 * l.ins.wind)
            }
        };
        // Fire ripens: what eats draws the more from its food.
        let gain = if c.weed {
            gain
        } else {
            gain * (1.0 + 0.45 * l.ins.fire)
        };
        // The strand. A skin keeps water in by its earth, and a crack
        // stays wet; what is thin dries first.
        let holds = 1.0
            - (1.0 - 0.9 * l.ins.earth)
                * (1.0 - 0.6 * l.hidden)
                * (0.6 + 0.4 * (-l.w.thick / 0.01).exp());
        // While the tide is out, what feeds from the water does not feed.
        // What lives by light does, as far as it stays wet; what walks
        // does, as far as it can carry and move itself in air.
        let gain = if s.out > 0.0 {
            let in_air = match d.way {
                Way::Light => holds,
                Way::Garden => 0.5 * holds,
                Way::Graze | Way::Mud | Way::Hunt if l.moves => l.ins.wind.min(l.ins.earth),
                _ => 0.0,
            };
            gain * (1.0 - s.out * (1.0 - in_air))
        } else {
            gain
        };
        let mut cost = l.cost + 0.5 * self.stale * ease((at - 40.0) / 40.0);
        // Breath. Warm water holds less air and a warm body needs more, so
        // the inside of a thick body smothers in warm water first. In cold
        // water bodies may be thick: the giants of polar seas.
        if l.breathes < f32::MAX {
            // What burns hotter needs more air.
            let needs = 1.6f32.powf((t - 10.0) / 10.0) * (1.0 + 0.8 * l.ins.fire);
            let air = 1.0 - 0.44 * (t + 2.0) / 32.0;
            let may = l.breathes * air / needs;
            cost += 0.3 * ease((l.w.thick / may - 0.6) / 1.4);
        }
        // The sun burns what lies bare in the top metres of clear water. A
        // body with algae in its flesh has theirs to lose as well.
        let burns = s.sun
            * pigment::burning(at / self.world.reach, s.cloud)
            * (1.0 - self.dark)
            * (1.0 - 0.9 * s.ice)
            * if l.swims { 1.0 } else { lit };
        // Out of the water nothing stands between it and the sun.
        let burns = burns + s.out * (s.sun * (1.0 - self.dark) - burns);
        if s.out > 0.0 {
            // It dries: the more in warm air and sun, the less the better
            // its skin holds water.
            let dries = (0.5 + 0.5 * s.sun) * 1.6f32.powf((self.air_at(x) - 15.0) / 10.0);
            cost += 0.25 * s.out * (1.0 - holds) * dries;
            // And it must hold its breath, or draw it from the air: the
            // hotter it burns, the shorter it can.
            if !c.weed {
                cost += 0.12 * s.out * (0.4 + l.ins.fire) * (1.0 - l.ins.wind);
            }
        }
        cost += 0.06
            * burns
            * (1.0 - l.shield)
            * (1.0 - 0.7 * l.hidden)
            * if d.way == Way::Garden { 2.0 } else { 1.0 };
        // Lime is laid down easily in warm water, with effort in cold, and
        // dissolves in the deepest.
        if limy {
            cost +=
                0.02 * (1.0 + 1.2 * ease((14.0 - t) / 12.0) + 2.0 * ease((at - 3000.0) / 1500.0));
        }
        let mut lost = 0.0;
        if !l.swims {
            // Standing too tall for its foot and its stuff, it buckles.
            // In air it weighs all of what it is; in water only what it
            // has over the water's own.
            let may = if s.out > 0.0 {
                strand::stands(l.stuff, l.across, self.world.pull.get() as f32, s.out)
            } else {
                l.buckles
            };
            cost += 0.3 * ease((l.w.stands / may - 0.7) / 0.6);
            // Waves reach down some metres and pull at what stands in
            // them: by its side face and its height, against its foot.
            // What bends gives way; what is stiff breaks.
            // What can move creeps into shelter when the sea is rough.
            let pulled = s.wave * l.w.lever / l.gives * if l.moves { 0.3 } else { 1.0 };
            lost += 0.25 * ease((pulled / 300.0).max(1e-6).ln() / 30.0f32.ln());
            // Under ice the shallows are scraped bare.
            lost += 0.3 * s.ice * ease((15.0 - s.floor) / 10.0) * (1.0 - 0.7 * l.hidden);
        }
        // Poison and sting are paid for out of what it earns.
        let r = gain * fits * (1.0 - c.chem.toll()) - cost;
        let r = if r > 0.0 {
            l.quick * r / (r + l.quick)
        } else {
            r.max(-0.5)
        };
        // Alike live off the same; and they stand in one another's way. The
        // small have the cracks and the undersides to themselves: a third
        // of the ground, where the large cannot crowd them out.
        let way = d.way as usize;
        // What is afloat has the water above the ground to itself, and of
        // that there is the more the deeper the sea: shallows hold little
        // open water, the deep a great deal.
        let crowd = if l.swims {
            s.afloat[way] / (s.floor / 40.0).clamp(0.25, 4.0)
        } else {
            (l.hidden * s.on_low[way] / 0.35 + (1.0 - l.hidden) * s.on[way]).max(0.0) / s.room
        };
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
            // Poison guards the less, the more used to it those are that
            // eat here.
            * (1.0 - keeps_off(&carried(c), if c.weed { s.used.0 } else { s.used.1 }))
            // What is fast gets away.
            * (1.0 - 0.3 * l.fast)
            // What sees or feels a hunter coming is taken less often, as
            // far as it can answer: draw in, let go, flee. That is wind.
            * (1.0
                - (0.35 * keen(Door::Eye) * bright
                    + 0.2 * keen(Door::Ear)
                    + 0.15 * keen(Door::Body))
                    * (0.3 + 0.7 * l.ins.wind))
            // What hunts from the sea does not reach it while it lies dry.
            * (1.0 - 0.8 * s.out)
            * alarm
            * (1.0 - 0.8 * l.hidden)
            // Hard points that stand out as far as the body is long make it
            // twice as hard to swallow.
            * (1.0 - 0.5 * l.w.armed / (l.w.armed + 0.5 * l.w.extent.max(1e-3)))
            // What is not seen is found less often. By day that is a
            // matter of the light left down here; in the dark, of the blue
            // lamps that hunters carry. Weeds are found without eyes.
            * if c.weed {
                1.0
            } else {
                let day = colours.map(|b| b * s.sun * (1.0 - self.dark) * (1.0 - 0.9 * s.ice));
                let lamps = 0.02 * ease((at - 100.0) / 200.0);
                let behind = if l.swims { None } else { Some(s.back) };
                // On the ground clear flesh hides little: its gut and its
                // shadow lie under it.
                let clear = if l.swims { l.clear } else { 0.3 * l.clear };
                // And only as far as those that hunt here have eyes.
                1.0 + (1.2 * pigment::seen(l.throws, clear, day, lamps, behind) - 0.6) * s.sees
            };
        let grown = if r > 0.0 { r * (1.0 - crowd) } else { r };
        grown - 0.03 - eaten - lost
    }

    pub fn step(&mut self) {
        self.clock += STEP;
        self.steps += 1;
        self.weather();
        let lives: Vec<Life> = self.alive.iter().map(|b| life(&b.c, &self.world)).collect();
        let n = self.alive.len();
        // What each kind earned at each site, and who stood there, for
        // trying its variant among them.
        let mut met = vec![0.0f32; n * SITES];
        let mut sites = Vec::with_capacity(SITES);
        let mut standing = Vec::with_capacity(SITES);
        let mut brought = Vec::with_capacity(SITES);
        for x in 0..SITES {
            let floor = depth(x);
            let drifting = food(x);
            // How much there is to graze and to hunt here.
            let (mut graze, mut prey) = (0.0f32, 0.0f32);
            let (mut grazers, mut hunters) = (0.0f32, 0.0f32);
            let (mut on, mut on_low, mut afloat) = ([0.0f32; 8], [0.0f32; 8], [0.0f32; 8]);
            // How used to poison the eaters here are, and what poison alone
            // keeps from them.
            let (mut used, mut kept) = ((0.0f32, 0.0f32), (0.0f32, 0.0f32));
            let mut sees = 0.0f32;
            // What the weeds and the prey here hand on to who eats them.
            let (mut weeds_bring, mut prey_brings) = ((0.0f32, 0.0f32), (0.0f32, 0.0f32));
            // What grows on the ground colours it.
            let (mut grown, mut cover) = ([0.0f32; 3], 0.0f32);
            for (i, l) in lives.iter().enumerate() {
                let (a, d) = (self.alive[i].a[x], &self.alive[i].c.body);
                if a <= 1e-6 {
                    continue;
                }
                if d.way == Way::Light {
                    cover += a;
                    for (sum, c) in grown.iter_mut().zip(d.colours[0]) {
                        *sum += a * c;
                    }
                }
                // What it is to one who eats it: how much a mouthful gives,
                // less what its poison and sting keep off; and what it
                // hands on with the mouthful.
                let c = &self.alive[i].c;
                let chem = carried(c);
                let all = a * food_in(l.soft, &chem);
                let worth = all * (1.0 - l.guards);
                // What only its poison keeps off: there for a mouth that is
                // used to it.
                let locked = all * (l.guards - keeps_off(&chem, 1.0));
                match d.way {
                    Way::Light => {
                        let worth = worth * l.h.powf(0.2);
                        graze += worth;
                        kept.0 += locked * l.h.powf(0.2);
                        // Whatever lives by light holds the warm stuff.
                        weeds_bring.0 += worth * (0.5 + 0.5 * c.pig.warm);
                        weeds_bring.1 += worth * chem.poison;
                    }
                    w => {
                        let worth = if w == Way::Hunt { 0.3 * worth } else { worth };
                        hunters += if w == Way::Hunt { a } else { 0.0 };
                        grazers += if w == Way::Graze { a } else { 0.0 };
                        used.0 += if w == Way::Graze { a * c.used } else { 0.0 };
                        used.1 += if w == Way::Hunt { a * c.used } else { 0.0 };
                        sees += if w == Way::Hunt {
                            a * c.senses.keen[Door::Eye as usize]
                        } else {
                            0.0
                        };
                        prey += worth;
                        kept.1 += if w == Way::Hunt { 0.3 * locked } else { locked };
                        prey_brings.0 += worth * c.pig.held(c.fed.0);
                        prey_brings.1 += worth * chem.poison;
                    }
                }
                // Open water is a room of its own: what is afloat stands
                // in the way of what is afloat, and not of the ground.
                if l.swims {
                    afloat[d.way as usize] += a;
                } else {
                    on[d.way as usize] += a;
                    on_low[d.way as usize] += a * l.hidden;
                }
            }
            // Rain of what dies above, thinner the deeper it has to sink. On a
            // world that pulls harder it sinks faster, and more of it arrives.
            let pull = (self.world.pull.get() as f32) / EARTHS;
            let falls = drifting * (floor / pull / 60.0).max(1.0).powf(-0.42);
            self.mud[x] = (self.mud[x] + 0.05 * falls + 0.02 * (graze + prey)).min(1.5) * 0.96;
            let site = Site {
                floor,
                room: self.room(x),
                ice: ease((-1.0 - self.water(x, 0.0)) / 0.7),
                sun: self.sunlight(x),
                swing: self.swing[x],
                // Waves are higher where the world pulls less, and reach
                // down some metres.
                wave: (-floor / 8.0).exp() / pull,
                drifting,
                cloud: cloudy(air(x), drifting),
                falls,
                mud: self.mud[x],
                graze,
                prey,
                grazers,
                hunters,
                on,
                on_low,
                afloat,
                out: self.out(x),
                used: (used.0 / grazers.max(1e-6), used.1 / hunters.max(1e-6)),
                kept,
                sees: sees / hunters.max(1e-6),
                back: {
                    let share = 0.7 * cover.min(1.0);
                    [0, 1, 2].map(|k| {
                        pigment::GROUND[k] * (1.0 - share) + grown[k] / cover.max(1e-6) * share
                    })
                },
            };
            // Who stands here: how tall, and how much of the light and of
            // the flow each takes from what is lower.
            let stands: Vec<(f32, f32, f32)> = lives
                .iter()
                .zip(&self.alive)
                .filter(|(l, b)| !l.swims && b.a[x] > 1e-6)
                .map(|(l, b)| {
                    let h = l.h.min(floor);
                    (h, 0.9 * b.a[x] * h.powf(0.3), 0.25 * b.a[x])
                })
                .collect();
            for (i, l) in lives.iter().enumerate() {
                let a = self.alive[i].a[x];
                if a <= 1e-6 {
                    continue;
                }
                let (lit, in_flow) = left(&stands, l.h.min(floor));
                let rate = self.earns(&self.alive[i].c, l, x, &site, lit, in_flow);
                met[i * SITES + x] = rate;
                self.alive[i].a[x] = (a + a * rate).clamp(0.0, 1.5);
            }
            sites.push(site);
            standing.push(stands);
            brought.push((
                (
                    weeds_bring.0 / graze.max(1e-6),
                    weeds_bring.1 / graze.max(1e-6),
                ),
                (
                    prey_brings.0 / prey.max(1e-6),
                    prey_brings.1 / prey.max(1e-6),
                ),
            ));
        }
        // What each kind's food brought it, over all the places it lives.
        for being in &mut self.alive {
            let way = being.c.body.way;
            if way != Way::Graze && way != Way::Hunt {
                being.c.fed = (supply(way), 0.0);
                continue;
            }
            let (mut warm, mut poison, mut held) = (0.0, 0.0, 0.0);
            for (x, a) in being.a.iter().enumerate().filter(|(_, a)| **a > 1e-6) {
                let (weeds, prey) = brought[x];
                let from = if way == Way::Graze { weeds } else { prey };
                warm += a * from.0;
                poison += a * from.1;
                held += a;
            }
            if held > 0.0 {
                being.c.fed = (warm / held, poison / held);
            }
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
            let life_of = life(&to, &self.world);
            let mut better = 0.0;
            for (x, site) in sites.iter().enumerate() {
                let a = self.alive[i].a[x];
                if a > 1e-6 {
                    // Among all that stand there, its own kind too: so a
                    // little taller is a little more light.
                    let (lit, in_flow) = left(&standing[x], life_of.h.min(site.floor));
                    better +=
                        a * (self.earns(&to, &life_of, x, site, lit, in_flow) - met[i * SITES + x]);
                }
            }
            better /= held;
            self.tally.tried += 1;
            self.tally.better += u64::from(better > 1e-6);
            let lot = self.dice.roll();
            let takes = if better > 1e-6 {
                lot < better / (better + SURE)
            } else {
                better > -1e-6 && lot < BY_CHANCE
            };
            if takes {
                self.tally.took += 1;
                to.generation += 1;
                if to.has & GLOW != 0 && self.alive[i].c.has & GLOW == 0 {
                    self.first(GLOW, &to);
                }
                self.alive[i].c = to;
                continue;
            }
            // Use it or lose it. The same kind with one outgrowth fewer in
            // one of its rings: where that earns it no less, the outgrowth
            // was doing nothing, and it goes. One at a time, so that a ring
            // of sixty that are of no use is long in going, and a ring that
            // feeds or carries its owner is never touched. (The owner: "the
            // parts that don't do ANYTHING should be culled.")
            let mut less = self.alive[i].c.clone();
            let Some(frame) = &mut less.body.frame else {
                continue;
            };
            let rings: Vec<usize> = (0..frame.rings.len())
                .filter(|k| frame.rings[*k].count > 0)
                .collect();
            if rings.is_empty() {
                continue;
            }
            let k = rings[((self.dice.roll() * rings.len() as f32) as usize).min(rings.len() - 1)];
            // The smallest step there is: where the ring repeats along the
            // trunk, one repeat fewer; else one outgrowth fewer; and the
            // ring itself goes only with its last.
            if frame.rings[k].count == 1 && frame.rings[k].over > 1 {
                frame.rings[k].over -= 1;
            } else {
                frame.rings[k].count -= 1;
                if frame.rings[k].count == 0 {
                    frame.rings[k] = Ring::NONE;
                }
            }
            let life_of = life(&less, &self.world);
            let mut worse = 0.0;
            for (x, site) in sites.iter().enumerate() {
                let a = self.alive[i].a[x];
                if a > 1e-6 {
                    let (lit, in_flow) = left(&standing[x], life_of.h.min(site.floor));
                    worse += a
                        * (met[i * SITES + x] - self.earns(&less, &life_of, x, site, lit, in_flow));
                }
            }
            if worse <= 1e-6 * held {
                less.generation += 1;
                self.alive[i].c = less;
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
        // The single cells never went away. The lab does not follow them,
        // but all its crusts came from them, and where no crust is left
        // one forms again: seldom, some ten million years apart. Bodies of
        // many cells have arisen from single ones many times over.
        {
            let crusts = self.alive.iter().any(|b| b.c.has & !GLOW == 0);
            let none = self.alive.is_empty();
            if none || (!crusts && f64::from(self.dice.roll()) < STEP / 12.0) {
                self.found();
                if none {
                    self.say("The rocks are bare. A crust settles again".into());
                }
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
    /// parent's, a count one more or less, within what its line may do.
    fn vary(dice: &mut Dice, c: &mut Creature) {
        let weed = c.weed;
        // Where it is at home drifts, and how much it bears.
        c.warm = (c.warm + dice.between(-0.4, 0.4)).clamp(-1.8, 31.0);
        c.deep = (c.deep + dice.between(-0.08, 0.08)).clamp(-0.7, 8.7);
        c.bears = (c.bears * dice.near_one(0.04)).clamp(2.5, 12.0);
        if !weed {
            c.used = (c.used + dice.between(-0.03, 0.03)).clamp(0.0, 1.0);
        }
        // Arms and armour.
        let hard = c.has & (LIME | SHELL | FIVES | GLASS | HORN) != 0;
        // Its inside: the four elements, each a little off. Without hard
        // stuff to lay down, earth is a skin and no more.
        let earth = c.inside.earth;
        c.inside = {
            let mut roll = || dice.roll();
            c.inside.slide(&mut roll, &most_inside(c.has, weed))
        };
        let guard = c.inside.earth - earth;
        let stings = c.has & POLYP != 0;
        // Poison and sting descend as on land. Without stinging cells a
        // skin can only do so much.
        c.chem = {
            let mut roll = || dice.roll();
            c.chem.child(&mut roll)
        };
        c.chem.sting = c.chem.sting.min(if stings { 1.0 } else { 0.3 });
        // Its frame.
        let allow = allowed(c.has, weed);
        let old = frame_of(c);
        let mut frame = {
            let mut roll = || dice.roll();
            old.slide(&mut roll, SLIDE, &allow)
        };
        frame.hard = if hard { c.inside.earth } else { 0.0 };
        // Its doors: each a little more or less keen; one that is shut
        // opens seldom, and only a crack.
        if !weed && c.has & ROT == 0 {
            let mut roll = || dice.roll();
            c.senses = senses::child(&c.senses, &mut roll).within(c.inside.worth().wind);
        }
        frame.eye = c.senses.keen[Door::Eye as usize];
        let size_step = (frame.long / old.long).ln();
        let b = &mut c.body;
        b.frame = Some(frame);
        b.tallest = frame.worth().extent.max(0.01);
        // How it feeds: seldom another way.
        let can = ways(c.has, &frame, weed);
        if !can.contains(&b.way) || dice.roll() < 0.015 {
            b.way = dice.one_of(&can);
        }
        if let Some(frame) = &mut b.frame {
            frame.mouth = mouth_of(c.has, b.way, weed);
            frame.tail = if c.has & TAIL != 0 { 1.0 } else { 0.0 };
        }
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
        // A surface is made by a way of growing, and a body can only wear
        // what its build can make: see `fits`. One that no longer can, since
        // its build has changed under it, moves to the nearest that it can.
        // A soft body with a fore end and nothing on it, lying: a worm, a
        // sea cucumber. Its skin is muscle under a slime, and makes warts,
        // rings and colour and nothing else. (The owner's law: such builds
        // "should naturally select" a skin like their own.)
        let worm = c.has & FRONT != 0
            && !hard
            && b.frame
                .is_some_and(|f| f.stands < 0.5 && f.rings.iter().all(|r| r.count == 0));
        let soft = [Skin::Warts, Skin::Rings, Skin::Pigment];
        let wears =
            |s: Skin| fits(s, c.has, weed) && (!worm || s == Skin::Plain || soft.contains(&s));
        let misfit = !wears(b.skin);
        if misfit || dice.roll() < 0.012 {
            let mut to: Vec<Skin> = near(b.skin).iter().copied().filter(|s| wears(*s)).collect();
            // With nothing near that it can make, it falls back on what
            // its build makes first: a sponge its pores, a worm its warts
            // and rings, anything else bare skin.
            if to.is_empty() && misfit {
                if worm {
                    to.extend(soft);
                } else if wears(Skin::Sponge) && c.has & CANALS != 0 {
                    to.push(Skin::Sponge);
                } else {
                    to.push(Skin::Plain);
                }
            }
            if !to.is_empty() {
                let old = b.traits;
                b.skin = dice.one_of(&to);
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
        // What colours it slides like any other measure. Nothing here says
        // which colour suits which water: that follows from what each stuff
        // costs and what it is good for there.
        c.pig = {
            let mut roll = || dice.roll();
            c.pig.slide(&mut roll, weed)
        };
        let b = &mut c.body;
        // Light of its own: it is tried like anything else, and kept where
        // it earns more than it costs.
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
        let swims = !weed && c.has & (BELL | COMBS | COIL) != 0;
        b.size = if swims { Size::Swims } else { Size::Middle };
        paint(c);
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
        // How large a body it is: by its bulk, not by how far a thin crust
        // has spread.
        let size = 1.6 * frame_of(&from).worth().bulk.cbrt();
        self.tally.parted += 1;
        let gates = &mut self.tally.gates;
        for (k, (bit, _, needs, weeds, chance)) in invented::ALL.into_iter().enumerate() {
            // A line that has gone one way does not go back and take another.
            let barred = match bit {
                POLYP | FRONT => c.has & (CANALS | POLYP | FRONT | COMBS) != 0,
                CANALS => c.has & (POLYP | FRONT | COMBS) != 0,
                TUBE => c.has & (SHELL | FIVES | WAVE) != 0,
                SHELL => c.has & (TUBE | FIVES | WAVE) != 0,
                FIVES => c.has & (TUBE | SHELL | WAVE) != 0,
                COIL => c.has & WAVE != 0,
                // A wave runs along a body that can bend from end to end.
                // What lives in a shell or a tube, is wound in a coil, or
                // is a box of plates, cannot; and what swims by a wave does
                // not come to wind itself up or shut itself in.
                WAVE | TAIL => {
                    c.has & (SHELL | TUBE | FIVES | COIL) != 0 || {
                        // Nor does one run along a ball or a dome: it needs
                        // a body that lies, and is longer than it is wide.
                        let f = frame_of(&from);
                        f.girth > 0.6 || f.stands > 0.3
                    }
                }
                // Comb jellies part from all other animals first: see
                // docs/research/origins-of-life.md.
                COMBS => c.has & (CANALS | POLYP | FRONT) != 0,

                // The kingdoms part in the first crust, before anything
                // else is built on it; and only where there is light does
                // a light-eater pay for its keep.
                LIGHT => c.has & !GLOW != 0 || c.deep > 4.2,
                ROT => c.has & !GLOW != 0,
                GUESTS => c.warm < 17.0 || c.deep > 4.2,
                MICROBES => c.has & (SHELL | TUBE) == 0,
                _ => false,
                // What has walled its cells builds nothing an animal builds.
            } || (c.has & ROT != 0 && bit != GLOW);
            if weeds != c.weed || c.has & bit != 0 || c.has & needs != needs {
                continue;
            }
            gates[k][0] += 1;
            if barred {
                gates[k][1] += 1;
                continue;
            }
            // Nothing is invented by a line that has hardly begun: however
            // many throws it has, it must first have lived as what it is.
            if c.generation < 4 {
                gates[k][2] += 1;
                continue;
            }
            // An invention is what an inside has grown up to, not a gift.
            if !grown_to(&c.inside.worth(), bit) {
                gates[k][3] += 1;
                continue;
            }
            // What lays the whole body out anew comes to small bodies: the
            // great builds of animals all began in things a finger long or
            // less.
            let whole = bit & (POLYP | FRONT | COMBS | CANALS | FIVES) != 0;
            let small = if whole {
                (0.06 / size.max(0.01)).min(1.0)
            } else {
                1.0
            };
            // As many tries as the kinds this one stands for: see `TRIES`.
            let once = (chance * RARE * small).clamp(0.0, 1.0);
            if chance > 0.0 && dice.roll() < 1.0 - (1.0 - once).powf(TRIES) {
                gates[k][5] += 1;
                c.has |= bit;
                c.gained = bit;
                break;
            }
            gates[k][4] += 1;
        }
        // What is new starts slight. Nothing of the body is redrawn: the
        // invention lets it change from here on, by the same small steps.
        let mut frame = frame_of(&c);
        match c.gained {
            // It greens, and its doors close: the body is as it was.
            LIGHT => {
                let (frame, tallest) = (c.body.frame, c.body.tallest);
                c.body = Self::crust(true);
                (c.body.frame, c.body.tallest) = (frame, tallest);
                c.weed = true;
                c.pig = Pigments::FIRST_WEED;
                c.senses = NO_DOORS;
            }
            ROT => c.senses = NO_DOORS,
            // A few stinging stubs around a mouth.
            POLYP => {
                c.chem.sting = c.chem.sting.max(0.08);
                frame.rings[0] = Ring {
                    count: 3,
                    long: 0.25,
                    ..Ring::NONE
                };
            }
            // A first blade, no longer than the crust is wide.
            HOLDFAST => {
                frame.rings[0] = Ring {
                    count: 2,
                    long: 1.2,
                    stout: 0.2,
                    flat: 1.0,
                    lean: 0.8,
                    ..Ring::NONE
                };
            }
            // Two short arms that beat.
            COMBS => {
                frame.rings[0] = Ring {
                    count: 2,
                    long: 0.4,
                    lean: -0.6,
                    ..Ring::NONE
                };
            }
            _ => {}
        }
        c.body.frame = Some(frame.within(&allowed(c.has, c.weed)));
        Self::vary(dice, &mut c);
        let family = if c.gained != 0 {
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
        let mut far = no(b.way == e.way, 40.0)
            + 30.0 * (c.has ^ d.has).count_ones() as f32
            + no(b.skin == e.skin, 15.0)
            + no(b.glow == e.glow, 10.0)
            + frame_of(c).apart(&frame_of(d), SLIDE)
            + (c.warm - d.warm).abs() / 0.4
            + (c.deep - d.deep).abs() / 0.08
            + c.inside.apart(&d.inside)
            + c.chem.apart(&d.chem);
        let (m, n) = (&c.pig, &d.pig);
        for (one, other) in [
            (m.dark, n.dark),
            (m.warm, n.warm),
            (m.ruddy, n.ruddy),
            (m.bound, n.bound),
            (m.tips, n.tips),
            (m.odd, n.odd),
            (m.pale, n.pale),
            (m.clear, n.clear),
            (m.screen, n.screen),
            (m.dense, n.dense),
            (m.kind, n.kind),
        ] {
            far += (one - other).abs() / 0.03;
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
                r.guard += b.total * b.c.inside.earth;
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
        let body = frame_of(self).name();
        let what = if self.weed {
            format!("weed: {body}")
        } else if self.has & ROT != 0 {
            format!("rot: {body}")
        } else {
            body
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

    /// What it is to one who eats or touches it, in words.
    pub fn fare(&self) -> String {
        let soft = 1.0 - 0.85 * self.inside.earth;
        let f = Fare::of(
            &Flesh {
                soft,
                rich: 0.0,
                dust: 0.0,
            },
            &carried(self),
        );
        format!("{}; {}", f.eaten(), f.touched())
    }

    /// Its eyes, in words: the four steps of sight, read off how keen.
    pub fn sight(&self) -> &'static str {
        match self.senses.keen[Door::Eye as usize] {
            k if k <= 0.0 => "no eyes",
            k if k < 0.15 => "a patch of skin that tells light from dark",
            k if k < 0.4 => "cups that tell where light comes from",
            k if k < 0.7 => "eyes that see shapes",
            _ => "eyes that see sharply",
        }
    }

    /// Its mouth, in words.
    pub fn mouth(&self) -> &'static str {
        let wide = self.body.frame.map_or(0.0, |f| f.mouth);
        if wide <= 0.0 {
            "no mouth: it takes in through its skin or its pores"
        } else if self.has & FRONT != 0 {
            "a mouth at the fore end, a vent behind"
        } else {
            "one opening, mouth and vent in one"
        }
    }

    /// Its inside, in words.
    pub fn inside(&self) -> &'static str {
        self.inside.name()
    }

    /// Its colour in white light, in a word or two.
    pub fn colour(&self) -> &'static str {
        self.pig.name(self.fed.0, chemistry(self), self.weed)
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
            Way::Soak => "soaks up what is dissolved",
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

/// Bodies for a sheet of pictures (`examples/frames.rs`): what leads after
/// 800 million years in a sea on Earth, on a world that pulls two and a
/// half times as hard, and on one that pulls a quarter as hard.
pub fn sheet() -> Vec<(Dweller, String)> {
    let mut out = Vec::new();
    for (name, pull) in [("Earth", EARTHS), ("heavy", 25.0), ("light", 2.5)] {
        let mut sea = Sea::on(
            3,
            World {
                pull: crate::gravity::Pull(f64::from(pull)),
                ..World::earth()
            },
        );
        sea.by_chance = false;
        for _ in 0..8000 {
            sea.step();
        }
        let mut both: Vec<&Being> = sea.leading(false).into_iter().take(11).collect();
        both.extend(sea.leading(true).into_iter().take(5));
        // And what has a tail, whether it leads or not, to be looked at.
        let leads = both.clone();
        both.extend(
            sea.alive
                .iter()
                .filter(|b| b.c.has & TAIL != 0 && !leads.iter().any(|l| std::ptr::eq(*l, *b)))
                .take(4),
        );
        for b in both {
            out.push((
                b.c.body,
                format!(
                    "{name}: {}{}, {} · {}",
                    if b.c.has & TAIL != 0 { "TAILED " } else { "" },
                    b.c.describe(),
                    b.c.colour(),
                    b.c.home()
                ),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sea::{body, skins};

    fn run_on(seed: u64, steps: usize, world: World) -> Sea {
        let mut sea = Sea::on(seed, world);
        sea.by_chance = false;
        for _ in 0..steps {
            sea.step();
        }
        sea
    }

    fn run(seed: u64, steps: usize) -> Sea {
        run_on(seed, steps, World::earth())
    }

    /// What a body is, without its numbers: "a column, tentacles".
    fn build_of(c: &Creature) -> String {
        frame_of(c)
            .name()
            .split(", ")
            .map(|part| {
                let words: Vec<&str> = part.split(' ').collect();
                // "a stalk of 7 pieces" is a stalk; "12 arms" are arms.
                if words[0] == "a" {
                    words[1]
                } else {
                    words[words.len() - 1]
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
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

    /// Many bodies and ways of life arise by selection, each where it can
    /// live, and every one can be grown within its budget.
    #[test]
    fn a_sea_fills_with_many_bodies() {
        let (mut rich, mut glowing, mut all) = (0, 0, 0);
        for seed in 1..=5 {
            let sea = run(seed, 14_000);
            let last = sea.readings.last().expect("a reading");
            let mut count = std::collections::BTreeMap::new();
            for b in &sea.alive {
                let d = &b.c.body;
                *count
                    .entry((build_of(&b.c), format!("{:?}", d.way)))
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
                let (full, simple) = (
                    grown.full.triangles.len() / 3,
                    grown.simple.triangles.len() / 3,
                );
                assert!(
                    full > 8 && full <= 2100 && simple <= 460,
                    "{}: {full} and {simple} triangles",
                    b.c.describe()
                );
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
            for b in sea.leading(false).into_iter().take(6) {
                println!("      {} · {}", b.c.describe(), b.c.home());
            }
            rich += usize::from(count.len() >= 9);
        }
        println!("{glowing} of {all} animals give light");
        assert!(rich >= 4, "rich in {rich} of 5 seeds");
        assert!(
            glowing * 100 > all && glowing * 2 < all,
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

    /// Nothing leaps. From one step to the next no kind's trunk is more
    /// than a slide longer or shorter than it was (two, if its line parted
    /// and slid in the same step), and no count of it is more than one
    /// (or two) off. What an invention adds is a stub.
    #[test]
    fn nothing_leaps() {
        let mut sea = Sea::new(1);
        let mut before: std::collections::HashMap<u32, (Frame, u32)> =
            std::collections::HashMap::new();
        let (mut slid, mut counted, mut born) = (0, 0, 0);
        for step in 0..15_000u64 {
            // Three seas, one after the other.
            if step % 5000 == 0 {
                sea = Sea::new(1 + step / 5000);
                sea.by_chance = false;
                before.clear();
            }
            sea.step();
            let mut now = std::collections::HashMap::new();
            for b in &sea.alive {
                let f = frame_of(&b.c);
                now.insert(b.id, (f, b.c.has));
                let Some(&(was, has)) = before.get(&b.id).or_else(|| before.get(&b.parent)) else {
                    continue;
                };
                let by = (f.long / was.long).ln().abs();
                assert!(
                    by <= 2.0 * SLIDE + 1e-3,
                    "{}: {} m to {} m in one step",
                    b.c.name,
                    was.long,
                    f.long
                );
                slid += usize::from(by > 1e-6);
                let off = |a: u8, b: u8| a.abs_diff(b);
                assert!(
                    off(f.pieces, was.pieces) <= 2
                        && off(f.buds, was.buds) <= 2
                        && off(f.sides, was.sides) <= 2
                );
                // Its sides go by one; to have two sides at all is what a
                // front and a back means.
                assert!(off(f.around, was.around) <= 2, "{}", b.c.name);
                assert!((f.stands - was.stands).abs() <= 0.09 && (f.coil - was.coil).abs() <= 0.11);
                counted += usize::from(
                    f.around != was.around || f.pieces != was.pieces || f.buds != was.buds,
                );
                for (r, w) in f.rings.iter().zip(&was.rings) {
                    if w.count == 0 && r.count > 0 {
                        born += 1;
                        // A ring is born short: a stub, half of the ring
                        // it copies, or the first blade or arms of an
                        // invention, no longer than the body is wide.
                        let longest = was
                            .rings
                            .iter()
                            .filter(|o| o.count > 0)
                            .map(|o| o.long)
                            .fold(0.0, f32::max);
                        assert!(
                            r.long <= (0.56 * longest).max(0.06) || b.c.has != has,
                            "{}: a ring of {} from nothing",
                            b.c.name,
                            r.long
                        );
                    } else {
                        assert!(
                            off(r.count, w.count) <= 2 && off(r.over, w.over) <= 2,
                            "{}: {w:?} became {r:?}; pieces {} to {}, around {} to {}, has {has:b} to {:b}",
                            b.c.name,
                            was.pieces,
                            f.pieces,
                            was.around,
                            f.around,
                            b.c.has
                        );
                        // A ring that is lost and one begun in its place
                        // within one step are two small things, not one
                        // great one: the new ring is a single stub.
                        let begun = r.count == 1 && r.long <= 0.06 + 1e-4;
                        if r.count > 0 && !begun {
                            assert!(
                                (r.long / w.long).ln().abs() <= 2.0 * SLIDE + 1e-3,
                                "{}: {w:?} became {r:?}",
                                b.c.name
                            );
                        }
                    }
                }
            }
            before = now;
        }
        println!(
            "{slid} slides of length, {counted} changes of a count, {born} rings born, in three seas of 500 million years: none a leap"
        );
        assert!(slid > 1000 && born > 3);
    }

    /// One crust, and three kingdoms out of it. A weed and a rot come
    /// from the first crust and from nothing later; what is walled has no
    /// doors and builds nothing an animal builds; and a wall is not
    /// taken down again.
    #[test]
    fn the_kingdoms_part() {
        let animals = CANALS | COMBS | POLYP | FRONT;
        for seed in 1..=5 {
            let mut sea = Sea::new(seed);
            sea.by_chance = false;
            assert_eq!(sea.alive.len(), 1, "one founder");
            assert!(!sea.alive[0].c.weed && sea.alive[0].c.has == 0);
            let (mut weed, mut rot, mut animal) = (None, None, None);
            let mut walled = std::collections::HashSet::new();
            for _ in 0..6000 {
                sea.step();
                for b in &sea.alive {
                    let c = &b.c;
                    assert_eq!(c.weed, c.has & LIGHT != 0);
                    if c.weed || c.has & ROT != 0 {
                        walled.insert(b.id);
                        assert_eq!(c.has & animals, 0, "{} is walled", c.name);
                        assert!(c.senses.keen.iter().all(|k| *k == 0.0));
                        assert!(c.has & (LIGHT | ROT) != (LIGHT | ROT));
                    } else {
                        assert!(!walled.contains(&b.parent), "{} lost its wall", c.name);
                    }
                    if c.weed {
                        weed.get_or_insert(sea.clock);
                    } else if c.has & ROT != 0 {
                        rot.get_or_insert(sea.clock);
                    } else if c.has & animals != 0 {
                        animal.get_or_insert(sea.clock);
                    }
                }
            }
            let count =
                |f: &dyn Fn(&Creature) -> bool| sea.alive.iter().filter(|b| f(&b.c)).count();
            println!(
                "sea {seed}: first weed at {:.0} My, first rot at {}, first built animal at {:.0} My; \
                 after 600 My {} weeds, {} rots, {} animals",
                weed.expect("a weed"),
                rot.map_or("never".into(), |t: f64| format!("{t:.0} My")),
                animal.expect("an animal"),
                count(&|c| c.weed),
                count(&|c| c.has & ROT != 0),
                count(&|c| !c.weed && c.has & ROT == 0),
            );
            assert!(count(&|c| c.weed) > 3);
        }
    }

    /// A measurement, not a check: where a sea's tries go. Run with
    /// `--ignored --nocapture`.
    #[test]
    #[ignore]
    fn what_holds_a_sea_back() {
        for seed in 1..=3 {
            let mut sea = Sea::new(seed);
            sea.by_chance = false;
            let mut at = [(0u64, 0u64, 0u64); 5];
            let mut full = 0;
            for step in 0..10_000 {
                sea.step();
                if sea.alive.iter().filter(|b| !b.c.weed).count() >= MOST_ANIMALS {
                    full += 1;
                }
                if (step + 1) % 2000 == 0 {
                    at[step / 2000] = (sea.tally.tried, sea.tally.better, sea.tally.took);
                }
            }
            println!("\nsea {seed}, 1000 million years");
            let mut last = (0, 0, 0);
            for (k, now) in at.iter().enumerate() {
                let (tried, better, took) = (now.0 - last.0, now.1 - last.1, now.2 - last.2);
                println!(
                    "  {:>4}-{:<4} My: {tried} variants tried, {:.1}% would earn more, {:.1}% took over",
                    k * 200,
                    (k + 1) * 200,
                    100.0 * better as f32 / tried as f32,
                    100.0 * took as f32 / tried as f32
                );
                last = *now;
            }
            println!(
                "  {} lines parted, {} kinds ever; the animals stood at their most ({MOST_ANIMALS}) in {:.0}% of steps",
                sea.tally.parted,
                sea.ever,
                full as f32 / 100.0
            );
            println!(
                "  invention: could / barred / too young / inside not grown / missed the throw / made"
            );
            for (k, (_, name, ..)) in invented::ALL.iter().enumerate() {
                let g = sea.tally.gates[k];
                let have = sea
                    .alive
                    .iter()
                    .filter(|b| b.c.has & invented::ALL[k].0 != 0)
                    .count();
                println!(
                    "  {name:>34}: {:>6} / {:>6} / {:>5} / {:>6} / {:>6} / {:>3}   held now by {have}",
                    g[0], g[1], g[2], g[3], g[4], g[5]
                );
            }
            let mut sizes: Vec<f32> = sea
                .alive
                .iter()
                .filter(|b| !b.c.weed)
                .map(|b| b.c.body.tallest)
                .collect();
            sizes.sort_by(f32::total_cmp);
            let gens: Vec<u32> = sea.alive.iter().map(|b| b.c.generation).collect();
            println!(
                "  animals: smallest {:.3} m, middle {:.3} m, largest {:.2} m; changes taken along a line: {} to {}",
                sizes[0],
                sizes[sizes.len() / 2],
                sizes[sizes.len() - 1],
                gens.iter().min().expect("a kind"),
                gens.iter().max().expect("a kind")
            );
            let mut ways = std::collections::BTreeMap::new();
            for b in sea.alive.iter().filter(|b| !b.c.weed) {
                *ways.entry(format!("{:?}", b.c.body.way)).or_insert(0) += 1;
            }
            println!("  ways of living: {ways:?}");
            // How long and how upright the bodies with a fore end are.
            for (what, bits) in [("a front and a back", FRONT), ("a rod", ROD)] {
                let mut of: Vec<(f32, f32, u32)> = sea
                    .alive
                    .iter()
                    .filter(|b| b.c.has & bits != 0)
                    .map(|b| {
                        let f = frame_of(&b.c);
                        (f.girth, f.stands, b.c.has)
                    })
                    .collect();
                of.sort_by(|a, b| a.0.total_cmp(&b.0));
                if of.is_empty() {
                    continue;
                }
                let lying = of.iter().filter(|f| f.1 <= 0.3).count();
                let long = of.iter().filter(|f| f.0 <= 0.6).count();
                let both = of.iter().filter(|f| f.0 <= 0.6 && f.1 <= 0.3).count();
                let boxed = of
                    .iter()
                    .filter(|f| f.2 & (SHELL | TUBE | FIVES | COIL) != 0)
                    .count();
                println!(
                    "  with {what}: {} kinds; width to length from {:.2} over {:.2} to {:.2}; {lying} lie, {long} are longer than wide by two thirds, {both} both; {boxed} are shelled, tubed or on fives",
                    of.len(),
                    of[0].0,
                    of[of.len() / 2].0,
                    of[of.len() - 1].0
                );
            }
        }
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
                    tall.push(sea.readings.last().expect("a reading").largest);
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
            let done = |bit: u32| sea.firsts.iter().find(|f| f.0 == bit).map(|f| f.1);
            // What needs another thing first comes after it.
            for (bit, _, needs, _, _) in invented::ALL {
                if let (Some(at), Some(first)) = (done(bit), done(needs)) {
                    assert!(needs == 0 || at >= first);
                }
            }
            // After a hundred million years nothing stands waist-high. (It
            // was knee-high, 0.6 m, until each kind was given twenty throws
            // of the dice: see `TRIES`. The owner knows.)
            assert!(tall[0] < 1.0, "{tall:?}");
        }
    }

    /// The simple stay. Small things have the cracks to themselves and
    /// multiply fastest, so crusts live on beside all that came from them,
    /// and other great builds can still begin in them late.
    #[test]
    fn the_simple_stay() {
        let (mut kept, mut fronts) = (0, 0);
        for seed in 1..=5 {
            let sea = run(seed, 10_000);
            let simple = sea
                .alive
                .iter()
                .filter(|b| !b.c.weed && b.c.has & (POLYP | FRONT | COMBS | CANALS) == 0)
                .count();
            let small = sea
                .alive
                .iter()
                .filter(|b| !b.c.weed && frame_of(&b.c).worth().high < 0.05)
                .count();
            let front = sea.alive.iter().filter(|b| b.c.has & FRONT != 0).count();
            let polyp = sea.alive.iter().filter(|b| b.c.has & POLYP != 0).count();
            println!(
                "seed {seed}: of {} animal kinds {simple} are still crusts, {small} under 5 cm; {polyp} with polyps, {front} with a front and a back",
                sea.alive.iter().filter(|b| !b.c.weed).count()
            );
            kept += usize::from(simple > 0);
            fronts += usize::from(front > 0);
        }
        assert!(kept >= 4, "crusts stayed in {kept} of 5 seas");
        assert!(fronts >= 3, "a front and a back in {fronts} of 5 seas");
    }

    /// The same body on other worlds, and the same sea. Where the world
    /// pulls harder a body may stand less tall before it buckles, armour
    /// weighs more on what moves, and food sinks deeper; where it pulls
    /// less, waves are higher. In cold water bodies may be thick.
    #[test]
    fn worlds_leave_their_mark() {
        let on = |pull: f32| World {
            pull: crate::gravity::Pull(f64::from(pull)),
            ..World::earth()
        };
        let sea = run(1, 200);
        let mut column = sea
            .alive
            .iter()
            .find(|b| !b.c.weed)
            .expect("an animal")
            .c
            .clone();
        column.has |= POLYP | LIME;
        column.inside.earth = 0.6;
        column.body.frame = Some(Frame {
            long: 1.2,
            girth: 0.05,
            ..Frame::CRUST
        });
        let (heavy, earth, light) = (
            life(&column, &on(25.0)),
            life(&column, &on(EARTHS)),
            life(&column, &on(2.5)),
        );
        println!(
            "a stony column with a foot of 3 cm may stand {:.1} m where the world pulls 25, {:.1} m at EARTHS, {:.1} m at 2.5",
            heavy.buckles, earth.buckles, light.buckles
        );
        assert!(heavy.buckles < earth.buckles && earth.buckles < light.buckles);
        // What crawls in armour pays for its weight by the world's pull.
        column.has = FRONT | SHELL;
        assert!(life(&column, &on(25.0)).cost > life(&column, &on(2.5)).cost);
        // Whole seas: told, not asked, for three seas are few.
        let tallest = |pull: f32| {
            let mut sum = 0.0;
            for seed in 1..=3 {
                let sea = run_on(seed, 6000, on(pull));
                let mut high: Vec<f32> = sea
                    .alive
                    .iter()
                    .filter(|b| b.total > 0.05)
                    .map(|b| life(&b.c, &sea.world))
                    .filter(|l| !l.swims && !l.moves)
                    .map(|l| l.w.stands)
                    .collect();
                high.sort_by(|a, b| b.total_cmp(a));
                sum += high.iter().take(8).sum::<f32>() / 8.0;
            }
            sum / 3.0
        };
        println!(
            "the eight tallest that stand, on average of three seas: {:.2} m where the world pulls 25, {:.2} m at EARTHS, {:.2} m at 2.5",
            tallest(25.0),
            tallest(EARTHS),
            tallest(2.5)
        );
        // Breath: the same thick body, at home in each water, earns less in
        // warm water than in cold.
        let earns_at = |x: usize| {
            let mut thick = sea
                .alive
                .iter()
                .find(|b| !b.c.weed)
                .expect("an animal")
                .c
                .clone();
            thick.body.frame = Some(Frame {
                long: 0.12,
                girth: 2.0,
                ..Frame::CRUST
            });
            thick.warm = sea.water(x, depth(x));
            thick.deep = depth(x).ln();
            let site = Site {
                floor: depth(x),
                room: 1.0,
                ice: 0.0,
                sun: 1.0,
                swing: 0.0,
                wave: 0.0,
                drifting: 0.5,
                cloud: 0.2,
                falls: 0.5,
                mud: 0.3,
                graze: 0.0,
                prey: 0.0,
                grazers: 0.0,
                hunters: 0.0,
                on: [0.0; 8],
                on_low: [0.0; 8],
                afloat: [0.0; 8],
                out: 0.0,
                used: (0.0, 0.0),
                kept: (0.0, 0.0),
                sees: 1.0,
                back: pigment::GROUND,
            };
            (
                sea.water(x, depth(x)),
                sea.earns(&thick, &life(&thick, &sea.world), x, &site, 1.0, 1.0),
            )
        };
        let ((warm_water, in_warm), (cold_water, in_cold)) = (earns_at(2), earns_at(SITES - 3));
        println!(
            "a crust 12 cm thick earns {in_warm:.3} a step in water of {warm_water:.0} degrees and {in_cold:.3} in water of {cold_water:.0}"
        );
        assert!(in_cold > in_warm);
        // Whole seas again: told, not asked.
        let (mut cold, mut warm) = ((0.0f32, 0.0f32), (0.0f32, 0.0f32));
        for seed in 1..=5 {
            let sea = run(seed, 6000);
            for b in sea.alive.iter().filter(|b| !b.c.weed && b.total > 0.02) {
                let thick = frame_of(&b.c).worth().thick / life(&b.c, &sea.world).breathes;
                let to = if b.c.warm < 10.0 {
                    &mut cold
                } else if b.c.warm > 20.0 {
                    &mut warm
                } else {
                    continue;
                };
                *to = (to.0 + thick, to.1 + 1.0);
            }
        }
        println!(
            "how thick animals are, against what their kind of body can breathe through: {:.2} in water under 10 degrees ({} kinds), {:.2} over 20 ({} kinds)",
            cold.0 / cold.1.max(1.0),
            cold.1,
            warm.0 / warm.1.max(1.0),
            warm.1
        );
    }

    /// Colour is not told what to be. Each stuff costs something and is
    /// good for something, and where that is, it is kept.
    #[test]
    fn colour_has_its_reasons() {
        let sea = run(1, 600);
        let site = |x: usize, cloud: f32| Site {
            floor: depth(x),
            room: 1.0,
            ice: 0.0,
            sun: 1.0,
            swing: 0.0,
            wave: 0.0,
            drifting: 0.5,
            cloud,
            falls: 0.5,
            mud: 0.3,
            graze: 0.0,
            prey: 0.0,
            grazers: 0.3,
            hunters: 0.3,
            on: [0.0; 8],
            on_low: [0.0; 8],
            afloat: [0.0; 8],
            out: 0.0,
            used: (0.0, 0.0),
            kept: (0.0, 0.0),
            sees: 1.0,
            back: pigment::GROUND,
        };
        let at_home = |from: &Creature, x: usize, pig: Pigments| {
            let mut c = from.clone();
            c.pig = pig;
            c.warm = sea.water(x, depth(x));
            c.deep = depth(x).ln();
            c
        };
        let earns = |c: &Creature, x: usize, cloud: f32| {
            sea.earns(c, &life(c, &sea.world), x, &site(x, cloud), 1.0, 1.0)
        };
        let shallow = (0..SITES)
            .min_by(|a, b| depth(*a).total_cmp(&depth(*b)))
            .unwrap();
        let deep = (0..SITES)
            .min_by(|a, b| {
                (depth(*a) - 30.0)
                    .abs()
                    .total_cmp(&(depth(*b) - 30.0).abs())
            })
            .unwrap();
        println!(
            "the shallow site lies {:.1} m down, the deeper {:.0} m",
            depth(shallow),
            depth(deep)
        );
        // A weed: in cloudy water some way down the red kind earns more
        // than the green; and more of the stuff pays in the dim and not
        // in the bright.
        let weed = &sea.alive.iter().find(|b| b.c.weed).expect("a weed").c;
        let of = |kind: f32, dense: f32| Pigments {
            kind,
            dense,
            ..Pigments::FIRST_WEED
        };
        let (green, red) = (
            earns(&at_home(weed, deep, of(0.0, 0.5)), deep, 0.6),
            earns(&at_home(weed, deep, of(1.0, 0.5)), deep, 0.6),
        );
        println!(
            "a weed at {:.0} m in cloudy water: green earns {green:.3}, red {red:.3}",
            depth(deep)
        );
        assert!(red > green);
        let thin_or_dense = |x: usize| {
            earns(&at_home(weed, x, of(0.0, 0.9)), x, 0.3)
                - earns(&at_home(weed, x, of(0.0, 0.3)), x, 0.3)
        };
        println!(
            "dense catching stuff against thin: {:+.3} in the shallows, {:+.3} deeper",
            thin_or_dense(shallow),
            thin_or_dense(deep)
        );
        assert!(thin_or_dense(deep) > thin_or_dense(shallow));
        // An animal: the body's own dark pays in the top metres, where the
        // sun burns, and is only a cost further down.
        let animal = &sea.alive.iter().find(|b| !b.c.weed).expect("an animal").c;
        let dark_or_not = |x: usize| {
            let dark = Pigments {
                dark: 0.6,
                ..Pigments::FIRST
            };
            let bare = Pigments {
                dark: 0.0,
                ..Pigments::FIRST
            };
            earns(&at_home(animal, x, dark), x, 0.1) - earns(&at_home(animal, x, bare), x, 0.1)
        };
        println!(
            "dark against bare: {:+.3} in the shallows, {:+.3} deeper",
            dark_or_not(shallow),
            dark_or_not(deep)
        );
        assert!(dark_or_not(shallow) > dark_or_not(deep));
        // Whole seas: told, not asked.
        let sea = run(2, 6000);
        let mut told = std::collections::BTreeMap::new();
        for b in sea.alive.iter().filter(|b| b.total > 0.02) {
            let where_ = if b.c.weed {
                "weeds"
            } else if b.c.deep.exp() < 30.0 {
                "animals above 30 m"
            } else if b.c.deep.exp() < 300.0 {
                "animals from 30 to 300 m"
            } else {
                "animals below 300 m"
            };
            *told.entry((where_, b.c.colour())).or_insert(0) += 1;
        }
        for ((place, colour), n) in told {
            println!("{place}: {n} {colour}");
        }
    }

    #[test]
    #[ignore = "a look, not a check"]
    fn those_afloat() {
        for seed in [1, 5, 6] {
            let sea = run(seed, 12_000);
            let afloat: Vec<&Being> = sea
                .alive
                .iter()
                .filter(|b| b.total > 0.02 && life(&b.c, &sea.world).swims)
                .collect();
            let bells = afloat
                .iter()
                .filter(|b| frame_of(&b.c).stands < -0.5)
                .count();
            println!(
                "seed {seed}: {} kinds afloat of {}, {bells} of them bells",
                afloat.len(),
                sea.alive.len()
            );
            for b in afloat.iter().take(4) {
                println!(
                    "    {}, {} · {} · holds {:.2}, stands {:.2}",
                    b.c.describe(),
                    b.c.colour(),
                    b.c.home(),
                    b.total,
                    frame_of(&b.c).stands
                );
            }
        }
    }

    /// As on land: poison costs growth and guards against what eats, so
    /// it is kept where a kind is eaten and lost where it is not.
    #[test]
    fn poison_is_kept_where_it_is_eaten() {
        let sea = run(1, 600);
        let x = 4;
        let site = |hunters: f32| Site {
            floor: depth(x),
            room: 1.0,
            ice: 0.0,
            sun: 1.0,
            swing: 0.0,
            wave: 0.0,
            drifting: 0.5,
            cloud: 0.2,
            falls: 0.5,
            mud: 0.3,
            graze: 0.0,
            prey: 0.0,
            grazers: 0.0,
            hunters,
            on: [0.0; 8],
            on_low: [0.0; 8],
            afloat: [0.0; 8],
            out: 0.0,
            used: (0.0, 0.0),
            kept: (0.0, 0.0),
            sees: 1.0,
            back: pigment::GROUND,
        };
        // A body too large for cracks, at home here.
        let mut plain = sea
            .alive
            .iter()
            .find(|b| !b.c.weed)
            .expect("an animal")
            .c
            .clone();
        plain.body.frame = Some(Frame {
            long: 0.3,
            ..Frame::CRUST
        });
        plain.warm = sea.water(x, depth(x));
        plain.deep = depth(x).ln();
        (plain.chem, plain.fed, plain.used) = (Chem::NONE, (0.5, 0.0), 0.0);
        let mut armed = plain.clone();
        armed.chem.poison = 0.4;
        let pays = |hunters: f32| {
            let earns =
                |c: &Creature| sea.earns(c, &life(c, &sea.world), x, &site(hunters), 1.0, 1.0);
            earns(&armed) - earns(&plain)
        };
        println!(
            "poison against none: {:+.3} where much hunts, {:+.3} where nothing does",
            pays(1.5),
            pays(0.0)
        );
        assert!(pays(1.5) > 0.0 && pays(0.0) < 0.0);
        // Where those that hunt have grown used to poison, it guards
        // little, and no longer pays.
        let mut among_the_used = site(1.5);
        among_the_used.used = (0.0, 0.9);
        let there = |c: &Creature| sea.earns(c, &life(c, &sea.world), x, &among_the_used, 1.0, 1.0);
        println!(
            "and where those that hunt are used to it: {:+.3}",
            there(&armed) - there(&plain)
        );
        assert!(there(&armed) - there(&plain) < 0.3 * pays(1.5));
        // What eats the poisonous carries poison it did not make.
        let mut eater = plain.clone();
        eater.fed = (0.5, 0.6);
        // What is not used to poison keeps none of it; what is, keeps it.
        assert!(carried(&eater).poison == 0.0);
        eater.used = 0.9;
        assert!(carried(&eater).poison > 0.25 && eater.chem.poison == 0.0);
        // Whole seas: told, not asked.
        for seed in 1..=3 {
            let sea = run(seed, 6000);
            let all: Vec<&Being> = sea.alive.iter().filter(|b| b.total > 0.02).collect();
            let count = |from: f32| all.iter().filter(|b| carried(&b.c).poison >= from).count();
            let gathered = all
                .iter()
                .filter(|b| b.c.chem.poison < 0.15 && carried(&b.c).poison >= 0.15)
                .count();
            let stings = all.iter().filter(|b| b.c.chem.sting >= 0.2).count();
            let eaters: Vec<f32> = all
                .iter()
                .filter(|b| matches!(b.c.body.way, Way::Graze | Way::Hunt))
                .map(|b| b.c.used)
                .collect();
            println!(
                "    {} kinds graze or hunt; how used to poison they are, on average: {:.2}; armour of the animals: {:.2}",
                eaters.len(),
                eaters.iter().sum::<f32>() / eaters.len().max(1) as f32,
                sea.readings.last().map_or(0.0, |r| r.guard)
            );
            println!(
                "seed {seed}: of {} kinds {} sicken or worse, {} are poisonous, {} deadly; {} of them by what they ate alone; {} sting",
                all.len(),
                count(0.15),
                count(0.45),
                count(0.75),
                gathered,
                stings
            );
        }
    }

    /// The strand is a place: it asks more the higher it lies, and what it
    /// asks, a body can answer by degrees.
    #[test]
    fn the_strand_asks_by_degrees() {
        let sea = run(1, 600);
        let x = STRAND;
        let site = |out: f32| Site {
            floor: 0.3,
            room: 1.0,
            ice: 0.0,
            sun: 1.0,
            swing: 2.0,
            wave: 0.0,
            drifting: 0.5,
            cloud: 0.2,
            falls: 0.5,
            mud: 0.3,
            graze: 0.0,
            prey: 0.0,
            // Nothing eats here: a skin is weighed for what it holds.
            grazers: 0.0,
            hunters: 0.0,
            on: [0.0; 8],
            on_low: [0.0; 8],
            afloat: [0.0; 8],
            back: pigment::GROUND,
            out,
            used: (0.0, 0.0),
            kept: (0.0, 0.0),
            sees: 1.0,
        };
        // A weed too large for cracks, at home in this water.
        let mut bare = sea
            .alive
            .iter()
            .find(|b| b.c.weed)
            .expect("a weed")
            .c
            .clone();
        bare.body.frame = Some(Frame {
            long: 0.3,
            ..Frame::CRUST
        });
        bare.warm = sea.water(x, 0.3);
        bare.deep = 0.5f32.ln();
        bare.inside = Inside::FIRST;
        let mut tough = bare.clone();
        tough.inside.earth = 0.35;
        let earns =
            |c: &Creature, out: f32| sea.earns(c, &life(c, &sea.world), x, &site(out), 1.0, 1.0);
        // The higher, the less it earns; never by a jump.
        let mut before = earns(&bare, 0.0);
        for k in 1..=20 {
            let now = earns(&bare, k as f32 / 20.0);
            assert!(
                now <= before + 1e-4 && before - now < 0.08,
                "{before} then {now}"
            );
            before = now;
        }
        // A skin that holds water costs under water and pays out of it.
        let pays = |out: f32| earns(&tough, out) - earns(&bare, out);
        println!(
            "a tough skin against a bare one: {:+.3} under water, {:+.3} half the time out, {:+.3} four fifths out",
            pays(0.0),
            pays(0.5),
            pays(0.8)
        );
        assert!(pays(0.0) < 0.0 && pays(0.8) > 0.0);
        // The sites themselves: out of the water the more the higher.
        let outs: Vec<f32> = (0..=STRAND).map(|x| sea.out(x)).collect();
        println!("out of the water, from the highest site down: {outs:.2?}");
        assert!(outs.windows(2).all(|w| w[0] > w[1]) && outs[STRAND] == 0.0);
        // Whole seas: told, not asked.
        for seed in 1..=3 {
            let sea = run(seed, 6000);
            let up = sea.ashore();
            println!(
                "seed {seed}: kinds on the strand, lowest level first: {:?}; far enough up to go ashore: {}{}",
                sea.on_the_strand(),
                up.len(),
                up.first().map_or(String::new(), |a| format!(
                    ", the first {:.2} m, at home in {:.0} degrees",
                    a.size, a.warm
                ))
            );
            let mut grades = std::collections::BTreeMap::new();
            for b in sea.alive.iter().filter(|b| !b.c.weed) {
                *grades.entry(b.c.inside()).or_insert(0) += 1;
            }
            println!("    insides of its animals: {grades:?}");
        }
    }

    #[test]
    #[ignore = "a look, not a check"]
    fn why_no_heads() {
        for seed in [2, 3, 5] {
            let sea = run(seed, 10_000);
            let front: Vec<_> = sea.firsts.iter().filter(|f| f.0 == FRONT).collect();
            println!("seed {seed}: a front first at {front:?}");
            for b in sea
                .alive
                .iter()
                .filter(|b| !b.c.weed && b.c.has & (POLYP | FRONT | COMBS | CANALS) == 0)
            {
                let w = b.c.inside.worth();
                println!(
                    "    crust {:.2} m, holds {:.2}: fire {:.2} wind {:.2} water {:.2}; may invent a front: {}",
                    b.c.body.tallest,
                    b.total,
                    w.fire,
                    w.wind,
                    w.water,
                    grown_to(&w, FRONT)
                );
            }
        }
    }

    /// A door pays only where there is something for it: an eye in the
    /// light, where much hunts, on a body that can answer; in the dark it
    /// is a cost. An ear pays in the dark as well.
    #[test]
    fn a_door_pays_where_there_is_something_for_it() {
        // Much hunted: a door is weighed against its upkeep.
        const HUNTED: f32 = 6.0;
        let sea = run(1, 600);
        let x = SITES / 2;
        let site = |sun: f32, hunters: f32| Site {
            floor: 5.0,
            room: 1.0,
            ice: 0.0,
            sun,
            swing: 2.0,
            wave: 0.0,
            drifting: 0.5,
            cloud: 0.2,
            falls: 0.5,
            mud: 0.3,
            graze: 0.5,
            prey: 0.0,
            grazers: 0.0,
            hunters,
            on: [0.0; 8],
            on_low: [0.0; 8],
            afloat: [0.0; 8],
            back: pigment::GROUND,
            out: 0.0,
            used: (0.0, 0.0),
            kept: (0.0, 0.0),
            sees: 1.0,
        };
        let mut blind = sea
            .alive
            .iter()
            .find(|b| !b.c.weed)
            .expect("an animal")
            .c
            .clone();
        blind.warm = sea.water(x, 5.0);
        blind.deep = 5f32.ln();
        blind.senses.keen = [0.0, 0.0, 0.0, 0.3, 0.3, 0.0];
        // One that can answer what it sees, and one that cannot.
        let mut still = blind.clone();
        still.inside = Inside::FIRST;
        blind.inside = Inside {
            earth: 0.3,
            water: 0.6,
            fire: 0.6,
            wind: 0.6,
        };
        let with = |c: &Creature, door: Door| {
            let mut c = c.clone();
            c.senses.keen[door as usize] = 0.5;
            c
        };
        let earns = |c: &Creature, sun: f32, hunters: f32| {
            sea.earns(c, &life(c, &sea.world), x, &site(sun, hunters), 1.0, 1.0)
        };
        let pays = |c: &Creature, sun: f32, hunters: f32| {
            earns(c, sun, hunters) - earns(&blind, sun, hunters)
        };
        let (eyed, hearing) = (with(&blind, Door::Eye), with(&blind, Door::Ear));
        let rooted = earns(&with(&still, Door::Eye), 1.0, HUNTED) - earns(&still, 1.0, HUNTED);
        println!(
            "an eye: {:+.4} hunted in the light, {:+.4} hunted in the dark, {:+.4} in the light with nothing hunting, {rooted:+.4} on a body that cannot answer; an ear: {:+.4} hunted in the dark",
            pays(&eyed, 1.0, HUNTED),
            pays(&eyed, 0.0, HUNTED),
            pays(&eyed, 1.0, 0.0),
            pays(&hearing, 0.0, HUNTED),
        );
        assert!(rooted < pays(&eyed, 1.0, HUNTED));
        assert!(pays(&eyed, 1.0, HUNTED) > 0.0);
        assert!(pays(&eyed, 0.0, HUNTED) < 0.0);
        assert!(pays(&eyed, 1.0, 0.0) < 0.0);
        assert!(pays(&hearing, 0.0, HUNTED) > 0.0);
        // No door runs ahead of the nerves behind it.
        let keen = Senses {
            keen: [1.0; 6],
            feels: [0.0; 4],
        };
        let (none, some, all) = (keen.within(0.0), keen.within(0.3), keen.within(1.0));
        assert!(none.keen[0] <= 0.15 && none.keen[5] == 0.0 && none.keen[3] == 1.0);
        assert!(some.keen[0] > none.keen[0] && some.keen[0] < 0.7);
        assert!(all.keen == [1.0; 6]);
    }

    #[test]
    #[ignore = "a look, not a check"]
    fn when_eyes_open() {
        for seed in 1..=5 {
            let mut sea = Sea::on(seed, World::earth());
            // Sight in the skin, cups, shapes, sharp: when each is first there.
            let steps = [0.0f32, 0.15, 0.4, 0.7];
            let mut first = [None::<usize>; 4];
            for step in 1..=10_000 {
                sea.step();
                if step % 20 != 0 {
                    continue;
                }
                let keenest = sea
                    .alive
                    .iter()
                    .map(|b| b.c.senses.keen[Door::Eye as usize])
                    .fold(0.0f32, f32::max);
                for (at, from) in first.iter_mut().zip(steps) {
                    if at.is_none() && keenest > from {
                        *at = Some(step);
                    }
                }
            }
            let my = |at: Option<usize>| at.map(|s| s as f32 * 0.1);
            let head = sea.firsts.iter().find(|f| f.0 == FRONT).map(|f| f.1);
            println!(
                "seed {seed}: sight in the skin at {:?} My, cups {:?}, shapes {:?}, sharp {:?}; a head first at {head:?}",
                my(first[0]),
                my(first[1]),
                my(first[2]),
                my(first[3]),
            );
        }
    }

    #[test]
    #[ignore = "a look, not a check"]
    fn who_is_fast() {
        for seed in 1..=3 {
            let sea = run(seed, 12_000);
            let of = |moves: bool| {
                let them: Vec<_> = sea
                    .alive
                    .iter()
                    .filter(|b| !b.c.weed && (b.c.has & (FRONT | LEGS) != 0) == moves)
                    .collect();
                let n = them.len().max(1) as f32;
                let mean =
                    |f: &dyn Fn(&Creature) -> f32| them.iter().map(|b| f(&b.c)).sum::<f32>() / n;
                (
                    them.len(),
                    mean(&|c| 1.0 / frame_of(c).girth),
                    mean(&|c| life(c, &sea.world).fast),
                    them.iter()
                        .map(|b| life(&b.c, &sea.world).fast)
                        .fold(0.0f32, f32::max),
                    mean(&|c| frame_of(c).aft),
                )
            };
            for (bit, name) in [(ROD, "a rod"), (WAVE, "the wave"), (TAIL, "a tail")] {
                let them: Vec<_> = sea.alive.iter().filter(|b| b.c.has & bit != 0).collect();
                let n = them.len().max(1) as f32;
                println!(
                    "    {name}: {} kinds, first at {:?} My, {:.1} times as long as wide, hind end {:.2}, fast {:.2}",
                    them.len(),
                    sea.firsts.iter().find(|f| f.0 == bit).map(|f| f.1),
                    them.iter().map(|b| 1.0 / frame_of(&b.c).girth).sum::<f32>() / n,
                    them.iter().map(|b| frame_of(&b.c).aft).sum::<f32>() / n,
                    them.iter()
                        .map(|b| life(&b.c, &sea.world).fast)
                        .sum::<f32>()
                        / n,
                );
            }
            let animals: Vec<_> = sea.alive.iter().filter(|b| !b.c.weed).collect();
            let parts = |c: &Creature| {
                frame_of(c)
                    .rings
                    .iter()
                    .map(|r| u32::from(r.count))
                    .sum::<u32>()
                    * u32::from(frame_of(c).around.max(1))
            };
            println!(
                "    outgrowths a body: mean {:.0}, most {}",
                animals.iter().map(|b| parts(&b.c) as f32).sum::<f32>()
                    / animals.len().max(1) as f32,
                animals.iter().map(|b| parts(&b.c)).max().unwrap_or(0),
            );
            let (m, s) = (of(true), of(false));
            println!(
                "seed {seed}: {} that move: {:.1} times as long as wide, hind end {:.2}, fast {:.2} (most {:.2}); {} that do not: {:.1} times, hind end {:.2}",
                m.0, m.1, m.4, m.2, m.3, s.0, s.1, s.4
            );
        }
    }

    #[test]
    #[ignore = "a look, not a check"]
    fn who_senses() {
        for seed in 1..=5 {
            let sea = run(seed, 10_000);
            let animals: Vec<_> = sea.alive.iter().filter(|b| !b.c.weed).collect();
            let mean = |door: Door, deep: bool| {
                let of: Vec<f32> = animals
                    .iter()
                    .filter(|b| (b.c.deep > 150f32.ln()) == deep)
                    .map(|b| b.c.senses.keen[door as usize])
                    .collect();
                (of.iter().sum::<f32>() / of.len().max(1) as f32, of.len())
            };
            let (lit, n) = mean(Door::Eye, false);
            let (dark, m) = mean(Door::Eye, true);
            let cups = animals
                .iter()
                .filter(|b| b.c.senses.keen[0] >= 0.15)
                .count();
            let sharp: Vec<_> = animals
                .iter()
                .filter(|b| b.c.senses.keen[0] >= 0.7)
                .collect();
            let wind = animals.iter().map(|b| b.c.inside.worth().wind).sum::<f32>()
                / animals.len().max(1) as f32;
            println!(
                "    sharp eyes: {}, of them with a head {}; mean wind {wind:.2}; first sharp-eyed: {:?}",
                sharp.len(),
                sharp.iter().filter(|b| b.c.has & FRONT != 0).count(),
                sharp
                    .first()
                    .map(|b| (b.c.describe(), b.c.inside.worth().wind)),
            );
            let keenest = animals
                .iter()
                .map(|b| b.c.senses.keen[0])
                .fold(0.0f32, f32::max);
            println!(
                "seed {seed}: eye {lit:.2} above 150 m ({n}), {dark:.2} below ({m}); {cups} with eyes to draw, keenest {keenest:.2}; ear {:.2}/{:.2} nose {:.2}/{:.2} tongue {:.2} body {:.2} mind {:.2}",
                mean(Door::Ear, false).0,
                mean(Door::Ear, true).0,
                mean(Door::Nose, false).0,
                mean(Door::Nose, true).0,
                (mean(Door::Tongue, false).0 + mean(Door::Tongue, true).0) / 2.0,
                (mean(Door::Body, false).0 + mean(Door::Body, true).0) / 2.0,
                (mean(Door::Mind, false).0 + mean(Door::Mind, true).0) / 2.0,
            );
        }
    }

    #[test]
    #[ignore = "a look, not a check"]
    fn odd_bodies() {
        let all = sheet();
        for k in [9usize, 21, 28, 29, 12, 3] {
            let (d, what) = &all[k];
            let f = d.frame.expect("a frame");
            println!("{k}: {what}");
            println!(
                "    long {:.3} girth {:.2} fore {:.2} aft {:.2} swell {:.2} flat {:.2} sides {} pieces {} pinch {:.2} stands {:.2} coil {:.2} around {} hollow {:.2} buds {} orders {} spread {:.2} shrink {:.2} plane {:.2}",
                f.long,
                f.girth,
                f.fore,
                f.aft,
                f.swell,
                f.flat,
                f.sides,
                f.pieces,
                f.pinch,
                f.stands,
                f.coil,
                f.around,
                f.hollow,
                f.buds,
                f.orders,
                f.spread,
                f.shrink,
                f.plane
            );
            for r in f.rings.iter().filter(|r| r.count > 0) {
                println!("    {r:?}");
            }
        }
    }
}
