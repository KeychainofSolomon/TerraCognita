//! Plants that descend from one another.
//!
//! A sandbox: nothing in the world uses this yet. It answers one question,
//! asked on 24 December 2026: if every kind of plant descends from another
//! and differs from it by a few of the numbers plants are grown from, does
//! a world get a flora of its own?
//!
//! It is descent by rule, not evolution simulated:
//!
//! - There is one founder, a mat on wet low ground.
//! - The land is a list of places: how warm, how wet, how high on the lie
//!   of the land, which storey, in the open or under trees. A place under
//!   trees only exists where trees stand.
//! - Where a place stands empty, a kind that lives near it may have a
//!   child that takes it. The child differs a little from its parent.
//! - Now and then a child invents something: leaves that stand, a woody
//!   stem, whorls, forking, seeds, flowers, blades, floating, climbing.
//!   Only its descendants have it. Without a stem nothing is taller than a
//!   herb; without seeds nothing leaves wet low ground.
//! - A kind that holds no place any more dies out. A catastrophe kills
//!   many at once, the large and the particular first.
//!
//! Everything follows from the seed, the same on every run.

use crate::flora::{Build, Feet, Form, Kind, Picture, Stand, Storey, share};
use crate::seed::mix;

pub mod evolve;
pub mod fungi;
pub mod sea;

/// What a line of plants has invented.
pub mod invented {
    /// Leaves that stand up from the ground.
    pub const UPRIGHT: u16 = 1;
    /// A woody stem: bushes, canes, and fronds on a trunk.
    pub const STEM: u16 = 1 << 1;
    /// One straight trunk with rings of boughs.
    pub const WHORL: u16 = 1 << 2;
    /// A trunk that forks into limbs.
    pub const FORK: u16 = 1 << 3;
    /// Seeds: life away from wet low ground.
    pub const SEED: u16 = 1 << 4;
    pub const FLOWER: u16 = 1 << 5;
    /// Narrow blades that close over the ground: grass.
    pub const BLADE: u16 = 1 << 6;
    /// Leaves that lie on water.
    pub const FLOAT: u16 = 1 << 7;
    /// Climbing other plants.
    pub const CLIMB: u16 = 1 << 8;
    /// Living off the fungi of the forest floor, and no longer off light.
    /// It is not drawn by lot like the others: see `Lineage::child`.
    pub const THIEF: u16 = 1 << 9;

    /// Each invention: its name, what it needs first, and the chance that
    /// a child which could invent it does.
    pub const ALL: [(u16, &str, u16, f32); 10] = [
        (UPRIGHT, "standing leaves", 0, 0.30),
        (STEM, "a woody stem", UPRIGHT, 0.14),
        (WHORL, "whorls", STEM, 0.09),
        (FORK, "forking", UPRIGHT, 0.35),
        (SEED, "seeds", STEM, 0.07),
        (FLOWER, "flowers", SEED, 0.06),
        (BLADE, "blades", UPRIGHT, 0.03),
        (FLOAT, "floating leaves", UPRIGHT, 0.03),
        (CLIMB, "climbing", UPRIGHT, 0.03),
        (THIEF, "living off fungi", UPRIGHT, 0.0),
    ];

    pub fn name(bit: u16) -> &'static str {
        ALL.iter().find(|a| a.0 == bit).map_or("", |a| a.1)
    }
}

/// One kind in the family tree.
#[derive(Clone, Debug)]
pub struct Member {
    /// As the grower takes it. Its `name` is empty; see `name` here.
    pub kind: Kind,
    pub name: String,
    pub parent: Option<usize>,
    /// Million years before today: when it split off, and when it died out.
    pub since: f64,
    pub until: Option<f64>,
    /// What it has, of [`invented`], and what it invented itself.
    pub has: u16,
    pub gained: u16,
    /// How many splits lie between it and the founder.
    pub generation: u32,
    /// How well it holds a place against others.
    pub vigour: f32,
    /// How much single plants of it differ in height, as a share.
    pub spread: f32,
    /// Where it lives: middle and half-width for warmth, rain and lie.
    pub lives: [(f32, f32); 3],
    /// 0: in the open. 1: under trees. 2: either.
    pub light: u8,
    /// The name of its leaf colour, if a forebear's leaves took one on
    /// that the place asks for, as blue spruces and copper beeches did.
    pub sport: &'static str,
    /// The name of its bark, likewise.
    pub rind: &'static str,
    /// It is a fungus. Then `light` is what it lives on, and `sport` the
    /// name of its colour.
    pub fungus: bool,
    /// A fungus that gives light at night.
    pub glows: bool,
    /// A plant without green, and the colour it has instead.
    pub pale: Option<[f32; 3]>,
    /// Something out of the ordinary about it, after a living plant.
    pub odd: &'static str,
}

/// Something that happens to all plants at once.
#[derive(Clone, Copy, Debug)]
pub struct Event {
    /// Million years before today.
    pub at: f64,
    /// From 0 to 1.
    pub severity: f32,
    pub name: &'static str,
}

#[derive(Clone, Debug)]
pub struct History {
    /// Million years before today at which plants reach the land.
    pub begins: f64,
    /// Million years between two looks at the world.
    pub step: f64,
    pub events: Vec<Event>,
}

impl History {
    /// This world's: life takes the land 540 million years before today
    /// (4,000 on the shared clock), a flood of lava, and the two falls.
    pub fn usual() -> Self {
        Self {
            begins: 540.0,
            step: 5.0,
            events: vec![
                Event {
                    at: 400.0,
                    severity: 0.35,
                    name: "a flood of lava",
                },
                Event {
                    at: 250.0,
                    severity: 0.8,
                    name: "the two falls",
                },
            ],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Lineage {
    pub members: Vec<Member>,
    pub history: History,
}

/// A place a plant can hold.
#[derive(Clone, Copy, Debug)]
struct Place {
    at: [f32; 3],
    storey: Storey,
    shaded: bool,
    /// Its climate, as a number, shared by all storeys there.
    cell: usize,
}

const WARMTHS: [f32; 5] = [-6.0, 4.0, 12.0, 20.0, 27.0];
const RAINS: [f32; 5] = [0.15, 0.32, 0.50, 0.70, 0.90];
const LIES: [f32; 3] = [0.12, 0.50, 0.88];
/// The size of one step between places, along each of the three.
const STEPS: [f32; 3] = [8.0, 0.18, 0.38];
/// The narrowest and widest a kind's home can be, along each.
const WIDTHS: [(f32, f32); 3] = [(5.0, 13.0), (0.08, 0.24), (0.15, 0.48)];
/// A kind holds a place it suits at least this well.
const HOLDS: f32 = 0.3;
/// Kinds alive at once, at most: beyond it, the one that holds least goes.
const MOST_ALIVE: usize = 64;

struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = mix(self.0.wrapping_add(0x9e37_79b9_7f4a_7c15));
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.roll() * n as f32) as usize).min(n.saturating_sub(1))
    }

    fn one_of<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }

    /// A number near one, as often above as below.
    fn near_one(&mut self, by: f32) -> f32 {
        libm::expf(self.between(-by, by))
    }
}

fn rank(storey: Storey) -> i32 {
    match storey {
        Storey::Herb => 0,
        Storey::Brush => 1,
        Storey::Under => 2,
        Storey::Canopy => 3,
        Storey::Giant => 4,
    }
}

fn places() -> Vec<Place> {
    let mut all = Vec::new();
    for (w, warmth) in WARMTHS.iter().enumerate() {
        for (r, rain) in RAINS.iter().enumerate() {
            for (l, lie) in LIES.iter().enumerate() {
                let cell = (w * RAINS.len() + r) * LIES.len() + l;
                let at = [*warmth, *rain, *lie];
                let mut put = |storey, shaded| {
                    all.push(Place {
                        at,
                        storey,
                        shaded,
                        cell,
                    });
                };
                put(Storey::Herb, false);
                put(Storey::Brush, false);
                // Where it is too dry, no tree stands, and nothing under one.
                if *rain >= 0.3 {
                    // A small tree can stand alone; a great one grows
                    // out of small ones.
                    put(Storey::Under, false);
                    put(Storey::Canopy, false);
                    put(Storey::Herb, true);
                    put(Storey::Brush, true);
                    put(Storey::Under, true);
                }
                if *rain >= 0.5 && *warmth > 0.0 {
                    put(Storey::Giant, false);
                }
            }
        }
    }
    all
}

/// The builds a line can make for a storey, with what it has invented.
fn builds(has: u16, storey: Storey) -> Vec<Build> {
    use invented::*;
    let mut can = Vec::new();
    let got = |bit: u16| has & bit != 0;
    match storey {
        Storey::Herb => {
            can.push(Build::Mound);
            if got(UPRIGHT) {
                can.extend([Build::Tuft, Build::Rosette]);
            }
        }
        Storey::Brush => {
            if got(STEM) {
                can.extend([Build::Bush, Build::Cane, Build::Rosette]);
            }
        }
        Storey::Under => {
            if got(STEM) {
                can.extend([Build::Cane, Build::Rosette]);
            }
            if got(WHORL) {
                can.push(Build::Whorled);
            }
            if got(FORK) {
                can.push(Build::Grown);
            }
        }
        Storey::Canopy | Storey::Giant => {
            if got(WHORL) {
                can.push(Build::Whorled);
            }
            if got(FORK) {
                can.push(Build::Grown);
            }
        }
    }
    can
}

/// The leaves a line can make.
fn leaves(has: u16, build: Build) -> Vec<Picture> {
    use invented::*;
    let got = |bit: u16| has & bit != 0;
    let mut can = match build {
        Build::Mound => vec![Picture::Twiggy],
        Build::Rosette => vec![Picture::Frond],
        Build::Tuft => vec![Picture::Frond, Picture::Twiggy],
        _ => vec![Picture::Frond, Picture::Twiggy, Picture::Needle],
    };
    if got(STEM) && !matches!(build, Build::Mound | Build::Rosette) {
        can.extend([Picture::Needle, Picture::Feather, Picture::Tuft]);
    }
    if got(SEED) && build != Build::Rosette {
        can.extend([Picture::Broad, Picture::Pinnate, Picture::Thick]);
    }
    if got(FLOWER) && build != Build::Rosette {
        can.extend([Picture::Large, Picture::Hanging, Picture::Vine]);
    }
    if got(CLIMB) && build == Build::Mound {
        can.push(Picture::Vine);
    }
    if got(BLADE) && matches!(build, Build::Tuft | Build::Cane) {
        // Blades are what a grass is: it seldom gives them up.
        can = vec![Picture::Blades; 3];
        can.push(Picture::Hanging);
    }
    can
}

/// A range for the grower from a middle and a half-width.
fn span(lives: (f32, f32)) -> [f32; 4] {
    let (m, h) = lives;
    [m - 1.6 * h, m - 0.7 * h, m + 0.7 * h, m + 1.6 * h]
}

fn light_span(light: u8) -> [f32; 4] {
    match light {
        0 => [-2.0, -1.0, 0.30, 0.55],
        1 => [0.42, 0.68, 998.0, 999.0],
        _ => [-999.0, -998.0, 998.0, 999.0],
    }
}

impl Member {
    fn suits(&self, place: &Place) -> f32 {
        if self.kind.storey != place.storey {
            return 0.0;
        }
        let cover = if place.shaded { 0.8 } else { 0.1 };
        share(self.kind.warmth, place.at[0])
            * share(self.kind.rain, place.at[1])
            * share(self.kind.lie, place.at[2])
            * share(self.kind.shade, cover)
    }

    /// How wide its home is, against a usual one.
    fn breadth(&self) -> f32 {
        (0..3)
            .map(|k| self.lives[k].1 / (0.5 * (WIDTHS[k].0 + WIDTHS[k].1)))
            .sum::<f32>()
            / 3.0
    }

    /// How hard it holds a place it suits. The particular beat the
    /// general where both can live. The taller of a storey takes the
    /// light, except where cold or drought punish what stands up.
    fn hold(&self, place: &Place) -> f32 {
        let usual = match self.kind.storey {
            Storey::Herb => 0.5,
            Storey::Brush => 3.0,
            Storey::Under => 10.0,
            Storey::Canopy => 30.0,
            Storey::Giant => 75.0,
        };
        let reach = libm::powf(self.kind.tallest / usual, 0.14);
        let harsh = place.at[0] < 0.0 || place.at[1] < 0.2;
        self.vigour / self.breadth().sqrt() * if harsh { 1.0 / reach } else { reach }
    }

    /// Writes where it lives into the ranges the grower and the world read.
    fn settle(&mut self) {
        use invented::SEED;
        if self.has & SEED == 0 {
            // Without seeds a plant needs wet ground to breed on.
            let [_, rain, lie] = &mut self.lives;
            rain.0 = rain.0.max(0.62);
            rain.1 = rain.1.min(0.16);
            lie.0 = lie.0.min(0.22);
            lie.1 = lie.1.min(0.26);
        }
        for (lives, width) in self.lives.iter_mut().zip(WIDTHS) {
            lives.1 = lives.1.clamp(width.0, width.1);
        }
        self.kind.warmth = span(self.lives[0]);
        self.kind.rain = span(self.lives[1]);
        self.kind.lie = span(self.lives[2]);
        self.kind.shade = light_span(self.light);
    }

    pub fn alive_at(&self, at: f64) -> bool {
        self.since >= at && self.until.is_none_or(|u| u < at)
    }

    /// In words: what it is.
    pub fn describe(&self) -> String {
        if self.fungus {
            return self.describe_fungus();
        }
        let k = &self.kind;
        if k.build == Build::Cap {
            let what = match k.form {
                Form::Ball => "barrel",
                Form::Club => "candelabra",
                _ => "column",
            };
            let tall = if k.tallest >= 1.0 {
                format!("{:.1} m", k.tallest)
            } else {
                format!("{:.0} cm", k.tallest * 100.0)
            };
            return if self.odd.is_empty() {
                format!("succulent {what}, {tall}")
            } else {
                format!("succulent {what}, {}, {tall}", self.odd)
            };
        }
        if self.pale.is_some() {
            return format!(
                "ghost plant, {}, no green, {:.0} cm",
                self.sport,
                k.tallest * 100.0
            );
        }
        let leaf = match k.leaf {
            Picture::Broad => "broad leaves",
            Picture::Needle => "needles",
            Picture::Pinnate => "paired leaflets",
            Picture::Hanging => "hanging blades",
            Picture::Tuft => "tufts of needles",
            Picture::Large => "large leaves",
            Picture::Thick => "thick leaves",
            Picture::Feather => "feathered leaves",
            Picture::Blades => "blades",
            Picture::Frond => "fronds",
            Picture::Vine => "overlapping leaves",
            Picture::Twiggy => "tiny leaves",
            _ => "leaves",
        };
        let what = match (k.build, k.storey) {
            (Build::Mound, _) if k.tallest < 0.06 => "mat",
            (Build::Mound, _) => "carpet",
            (Build::Tuft, _) if k.leaf == Picture::Blades => "grass",
            (Build::Tuft, _) => "herb",
            (Build::Rosette, Storey::Herb) => "ground fern",
            (Build::Rosette, _) => "frond tree",
            (Build::Bush, _) => "bush",
            (Build::Cane, _) => "cane",
            (Build::Pad, _) => "floating plant",
            (Build::Whorled, Storey::Giant) => "giant whorl tree",
            (Build::Whorled, _) => "whorl tree",
            (Build::Grown, Storey::Giant) => "giant forked tree",
            (Build::Grown, _) => "forked tree",
            _ => "plant",
        };
        let tall = if k.tallest >= 10.0 {
            format!("{:.0} m", k.tallest)
        } else if k.tallest >= 1.0 {
            format!("{:.1} m", k.tallest)
        } else {
            format!("{:.0} cm", k.tallest * 100.0)
        };
        let bloom = if k.bloom.1 > 0.0 { ", in flower" } else { "" };
        let sport = if self.sport.is_empty() {
            String::new()
        } else {
            format!("{} ", self.sport)
        };
        let wooden = matches!(
            k.build,
            Build::Grown | Build::Whorled | Build::Bush | Build::Cane
        ) || (k.build == Build::Rosette && k.storey != Storey::Herb);
        let rind = if !wooden || self.rind.is_empty() || self.rind == "brown" {
            String::new()
        } else {
            format!(", {} bark", self.rind)
        };
        let odd = if self.odd.is_empty() {
            String::new()
        } else {
            format!(", {}", self.odd)
        };
        format!("{what}, {sport}{leaf}{bloom}{rind}{odd}, {tall}")
    }
}

const ONSETS: [&str; 16] = [
    "b", "d", "f", "g", "h", "k", "l", "m", "n", "r", "s", "t", "v", "th", "sh", "br",
];
const VOWELS: [&str; 8] = ["a", "e", "i", "o", "u", "ae", "ia", "ou"];
const ENDS: [&str; 8] = ["", "", "n", "l", "r", "s", "th", "m"];

fn syllable(dice: &mut Dice, end: bool) -> String {
    let mut s = String::from(dice.one_of(&ONSETS));
    s += dice.one_of(&VOWELS);
    if end {
        s += dice.one_of(&ENDS);
    }
    s
}

/// The family part of a name: kinds that share it share an invention.
fn root(name: &str) -> &str {
    name.split('-').next().unwrap_or(name)
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// A colour for flowers: bright, and of any hue.
fn bright(dice: &mut Dice) -> [f32; 3] {
    let hue = dice.roll() * 6.0;
    let wave = |shift: f32| {
        let x = (hue + shift).rem_euclid(6.0);
        (2.0 - (x - 3.0).abs()).clamp(0.0, 1.0)
    };
    let pale = dice.between(0.05, 0.55);
    [wave(3.0), wave(1.0), wave(5.0)].map(|c| pale + (0.95 - pale) * c)
}

/// When a colour of leaf fits: warmth, rain, lie, in shade, and storey.
type Fits = fn(f32, f32, f32, bool, Storey) -> bool;

/// Leaf colours other than green, as tints on the green of the place,
/// each with the place that asks for it. All are known from living
/// plants, and so are the reasons.
const LEAVES: [(&str, [f32; 3], Fits); 10] = [
    // A coat of wax against drought, frost and hard light.
    ("blue", [0.55, 0.85, 1.35], |warm, wet, _, shaded, _| {
        !shaded && (wet < 0.4 || warm < 4.0)
    }),
    // Hairs that throw the light back, where it is dry and bare.
    ("silver", [1.15, 1.10, 1.45], |_, wet, high, shaded, _| {
        !shaded && wet < 0.4 && high > 0.4
    }),
    // Red pigment as a screen against too much light: in the open, in
    // cold, and on poor high ground.
    ("copper", [1.30, 0.55, 0.40], |warm, _, high, shaded, _| {
        !shaded && (warm < 8.0 || high > 0.6)
    }),
    ("bronze", [1.05, 0.72, 0.40], |_, wet, _, shaded, _| {
        !shaded && wet < 0.55
    }),
    // Young leaves flushed red, as trees of the wet tropics have.
    ("wine-red", [1.45, 0.38, 0.42], |warm, wet, _, _, storey| {
        warm > 18.0 && wet > 0.5 && storey != Storey::Herb
    }),
    // Under trees: red beneath the leaf, or so dark that no light is lost.
    ("purple", [0.95, 0.42, 0.85], |_, _, _, shaded, _| shaded),
    ("near-black", [0.34, 0.30, 0.34], |_, wet, _, shaded, _| {
        shaded && wet > 0.45
    }),
    // A blue sheen from the build of the leaf itself, in the deepest
    // shade of warm wet forest, on low plants only.
    (
        "peacock-blue",
        [0.40, 0.80, 1.60],
        |warm, wet, _, shaded, storey| shaded && warm > 16.0 && wet > 0.6 && storey == Storey::Herb,
    ),
    // Little green: a plant can afford it only in full light.
    ("golden", [1.45, 1.20, 0.35], |_, wet, _, shaded, _| {
        !shaded && wet > 0.3
    }),
    ("lime", [1.10, 1.35, 0.45], |_, wet, _, shaded, _| {
        !shaded && wet > 0.45
    }),
];

/// When a bark fits: warmth, rain, in shade.
type Suits = fn(f32, f32, bool) -> bool;

/// Barks, each with its colour and the place that asks for it.
const RINDS: [(&str, [f32; 3], Suits); 9] = [
    ("brown", [0.085, 0.068, 0.052], |_, _, _| true),
    ("dark", [0.045, 0.038, 0.034], |_, wet, _| wet > 0.45),
    // White throws back the low sun that would crack a frozen trunk.
    ("white", [0.62, 0.60, 0.56], |warm, _, shaded| {
        warm < 7.0 && !shaded
    }),
    // Green bark does the work of leaves where leaves cost too much water.
    ("green", [0.24, 0.30, 0.11], |warm, wet, _| {
        wet < 0.36 && warm > 8.0
    }),
    // Thick and furrowed, where grass burns under the trees.
    ("thick red", [0.19, 0.098, 0.06], |warm, wet, shaded| {
        warm > 8.0 && wet > 0.25 && wet < 0.6 && !shaded
    }),
    ("thick grey", [0.20, 0.19, 0.17], |warm, wet, _| {
        warm > 4.0 && wet < 0.6
    }),
    // Shed in sheets, and with it whatever tried to grow on it.
    ("peeling red", [0.33, 0.09, 0.05], |warm, wet, _| {
        warm > 14.0 && wet > 0.5
    }),
    ("peeling orange", [0.36, 0.20, 0.06], |warm, wet, _| {
        warm > 16.0 && wet > 0.6
    }),
    // Thin and smooth, in shade, where nothing burns.
    ("smooth grey", [0.30, 0.29, 0.27], |warm, wet, shaded| {
        shaded || (wet > 0.5 && warm < 18.0)
    }),
];

/// What a plant is asked of to take on an oddity: warmth, rain, lie, in
/// shade, and itself.
type Asks = fn(f32, f32, f32, bool, &Member) -> bool;

fn forked(m: &Member) -> bool {
    m.kind.build == Build::Grown && rank(m.kind.storey) >= 2
}

/// Out of the ordinary, each after a living plant, each with the place
/// that makes it worth having and what it does to the body.
type Does = fn(&mut Member, &mut Dice);

const ODDITIES: [(&str, Asks, Does); 13] = [
    // The walking palm and the mangrove: roots that prop the trunk over
    // mud and flood.
    (
        "on stilt roots",
        |_, wet, lie, _, m| forked(m) && wet > 0.6 && lie < 0.35,
        |m, _| m.kind.stilts = true,
    ),
    // The baobab and the bottle tree: a season's water in the trunk.
    (
        "bottle trunk",
        |warm, wet, _, shaded, m| forked(m) && warm > 14.0 && wet < 0.42 && !shaded,
        |m, dice| {
            m.kind.slender = dice.between(6.5, 10.0);
            m.kind.tallest = m.kind.tallest.min(24.0);
            m.kind.crown = (dice.between(0.24, 0.32), 0.10, 0.86);
        },
    ),
    // The dragon tree and the thorn tree: a flat crown over bare limbs.
    (
        "umbrella crown",
        |warm, wet, _, shaded, m| forked(m) && warm > 12.0 && wet < 0.5 && !shaded,
        |m, dice| {
            m.kind.crown = (dice.between(0.28, 0.34), 0.06, 0.93);
            m.kind.bend = 0.22;
        },
    ),
    // The sandbox tree: a trunk set with spines, and pods that burst and
    // throw their seeds like shot.
    (
        "spined trunk, pods that burst like shot",
        |warm, wet, _, _, m| forked(m) && warm > 18.0 && wet > 0.5,
        |m, _| m.rind = "spined grey",
    ),
    // The banyan and the strangler: roots let down from the boughs
    // become trunks.
    (
        "many trunks from hanging roots",
        |warm, wet, _, _, m| {
            forked(m) && m.kind.storey != Storey::Under && warm > 18.0 && wet > 0.55
        },
        |m, dice| {
            m.kind.stems = dice.one_of(&[3, 3, 4]);
            m.kind.stilts = true;
            m.kind.crown.0 = m.kind.crown.0.max(0.26);
        },
    ),
    // Cactus and spurge: no leaves, water in green flesh.
    (
        "water in its flesh, no leaves",
        |warm, wet, _, shaded, m| {
            m.has & invented::SEED != 0
                && wet < 0.42
                && warm > 6.0
                && !shaded
                && rank(m.kind.storey) <= 2
        },
        |m, dice| {
            let k = &mut m.kind;
            k.build = Build::Cap;
            k.form = dice.one_of(&[Form::Column, Form::Club, Form::Club, Form::Ball]);
            k.foliage = [0.10, 0.17, 0.09].map(|c| c * dice.between(0.8, 1.3));
            k.bark = k.foliage;
            match k.form {
                Form::Ball => {
                    k.tallest = dice.between(0.05, 0.9);
                    k.crown = (dice.between(0.4, 0.6), dice.between(0.9, 1.3), 0.0);
                    k.storey = Storey::Herb;
                }
                Form::Club => {
                    k.tallest = dice.between(1.5, 10.0);
                    k.crown = (dice.between(0.25, 0.5), 0.0, 0.0);
                    k.slender = dice.between(9.0, 16.0);
                    k.stems = dice.one_of(&[3, 4, 5, 7]);
                    k.storey = if k.tallest > 5.0 {
                        Storey::Under
                    } else {
                        Storey::Brush
                    };
                }
                _ => {
                    k.tallest = dice.between(1.0, 12.0);
                    k.slender = dice.between(9.0, 20.0);
                    k.stems = 1;
                    k.storey = if k.tallest > 5.0 {
                        Storey::Under
                    } else {
                        Storey::Brush
                    };
                }
            }
            k.bloom = ([0.0; 3], 0.0);
            m.sport = "";
        },
    ),
    // The corpse flowers: one huge bloom from the ground, and nothing else.
    (
        "one giant flower, no leaves",
        |warm, wet, _, shaded, m| {
            m.has & invented::FLOWER != 0
                && m.kind.storey == Storey::Herb
                && shaded
                && warm > 18.0
                && wet > 0.6
        },
        |m, dice| {
            let k = &mut m.kind;
            k.build = Build::Tuft;
            k.leaf = Picture::Vine;
            k.tallest = dice.between(0.5, 3.0);
            k.crown = (0.25, dice.between(0.35, 0.6), 0.12);
            k.bloom = ([0.42, 0.05, 0.08], 1.0);
            k.flower = dice.one_of(&[Picture::Spike, Picture::Bloom]);
        },
    ),
    // Sundew and pitcher plant: on ground too poor to feed it, it eats.
    (
        "traps insects",
        |_, wet, lie, shaded, m| {
            m.kind.storey == Storey::Herb
                && m.kind.build != Build::Mound
                && wet > 0.7
                && lie < 0.3
                && !shaded
        },
        |m, dice| {
            m.kind.build = Build::Rosette;
            m.kind.leaf = Picture::Frond;
            m.kind.tallest = dice.between(0.08, 0.5);
            m.kind.crown = (0.8, 0.0, 0.0);
            m.kind.foliage = [1.35, 0.62, 0.50];
        },
    ),
    // Giant lobelia, grass tree, puya: a rosette on a trunk, in cold and
    // on heights, that flowers once with a spire.
    (
        "a rosette on a trunk that flowers once",
        |warm, _, lie, shaded, m| {
            m.has & invented::STEM != 0
                && m.kind.storey == Storey::Brush
                && !shaded
                && (warm < 8.0 || lie > 0.65)
        },
        |m, dice| {
            let k = &mut m.kind;
            k.build = Build::Rosette;
            k.leaf = dice.one_of(&[Picture::Blades, Picture::Thick]);
            k.tallest = dice.between(2.0, 6.5);
            k.crown = (dice.between(0.3, 0.5), 0.0, dice.between(0.55, 0.75));
        },
    ),
    // Agave, aloe, houseleek and the stone plants: water in fat leaves
    // set in a rosette.
    (
        "fat leaves in a rosette",
        |warm, wet, _, shaded, m| {
            m.has & invented::SEED != 0
                && rank(m.kind.storey) <= 1
                && wet < 0.45
                && warm > 2.0
                && !shaded
        },
        |m, dice| {
            let k = &mut m.kind;
            k.build = Build::Rosette;
            k.leaf = Picture::Thick;
            k.tallest = if k.storey == Storey::Herb {
                dice.between(0.05, 0.9)
            } else {
                dice.between(1.0, 3.5)
            };
            k.crown = (dice.between(0.6, 1.0), 0.0, 0.0);
            k.foliage = [0.75, 1.0, 0.95].map(|c| c * dice.between(0.85, 1.15));
        },
    ),
    // Welwitschia: two leaves, for a thousand years.
    (
        "two leaves for all its life",
        |warm, wet, _, shaded, m| {
            m.has & invented::SEED != 0
                && m.kind.storey == Storey::Herb
                && wet < 0.25
                && warm > 14.0
                && !shaded
        },
        |m, dice| {
            m.kind.build = Build::Mound;
            m.kind.leaf = Picture::Large;
            m.kind.tallest = dice.between(0.3, 0.6);
            m.kind.crown = (dice.between(2.5, 4.0), 0.0, 0.0);
        },
    ),
    // Orchids and tank plants: a place in the light without a trunk of
    // one's own.
    (
        "lives on the boughs of trees",
        |warm, wet, _, shaded, m| {
            m.has & invented::SEED != 0
                && m.kind.storey == Storey::Herb
                && shaded
                && warm > 14.0
                && wet > 0.6
        },
        |m, dice| {
            m.kind.build = Build::Rosette;
            m.kind.leaf = Picture::Frond;
            m.kind.tallest = dice.between(0.2, 0.8);
            m.kind.crown = (0.8, 0.0, 0.0);
        },
    ),
    // The boojum: a tapering spire set with twigs.
    (
        "a tapering spire set with twigs",
        |warm, wet, _, shaded, m| {
            m.kind.build == Build::Whorled && wet < 0.4 && warm > 10.0 && !shaded
        },
        |m, dice| {
            m.kind.crown = (0.05, 0.42, 0.5);
            m.kind.slender = dice.between(18.0, 28.0);
            m.kind.tallest = m.kind.tallest.min(18.0);
            m.kind.spray = 0.9;
        },
    ),
];

/// Gives a child its body: what it keeps of its parent's, and what drifts.
fn shape(child: &mut Member, parent: &Member, storey: Storey, build: Build, dice: &mut Dice) {
    use invented::*;
    let same = parent.kind.build == build && parent.kind.storey == storey;
    let old = parent.kind;
    let k = &mut child.kind;
    k.storey = storey;
    k.build = build;
    k.on = match storey {
        Storey::Herb | Storey::Brush => Stand::Floor,
        _ => Stand::Trees,
    };
    // Kept when the body stays the same, with a drift; new otherwise.
    let keep = |was: f32, low: f32, high: f32, by: f32, dice: &mut Dice| {
        if same {
            (was * dice.near_one(by)).clamp(low, high)
        } else {
            dice.between(low, high)
        }
    };
    let (low, high) = match (build, storey) {
        (Build::Mound, _) => (0.02, 0.30),
        (Build::Tuft, _) => (0.10, 2.2),
        (Build::Rosette, Storey::Herb) => (0.30, 1.6),
        (Build::Rosette, Storey::Brush) => (1.6, 5.0),
        (Build::Rosette, _) => (5.0, 12.0),
        (Build::Bush, _) => (0.5, 4.5),
        (Build::Cane, Storey::Brush) => (2.0, 7.0),
        (Build::Cane, _) => (7.0, 16.0),
        (_, Storey::Under) => (5.0, 15.0),
        (_, Storey::Giant) => (55.0, 100.0),
        _ => (14.0, 48.0),
    };
    k.tallest = keep(old.tallest, low, high, 0.35, dice);
    match build {
        Build::Grown => {
            let stout = storey == Storey::Giant;
            k.slender = if stout {
                keep(old.slender, 12.0, 32.0, 0.2, dice)
            } else {
                keep(old.slender, 26.0, 85.0, 0.2, dice)
            };
            k.crown = (
                keep(old.crown.0, 0.11, 0.32, 0.25, dice),
                keep(old.crown.1, 0.09, 0.32, 0.25, dice),
                keep(old.crown.2, 0.55, 0.88, 0.10, dice),
            );
            k.spray = keep(old.spray, 1.2, 3.6, 0.2, dice);
            k.bend = keep(old.bend, 0.04, 0.32, 0.3, dice);
            k.stems = if dice.roll() < 0.1 {
                dice.one_of(&[2, 3])
            } else if same {
                old.stems
            } else {
                1
            };
        }
        Build::Whorled => {
            k.slender = keep(old.slender, 40.0, 110.0, 0.2, dice);
            k.crown = (
                keep(old.crown.0, 0.10, 0.24, 0.2, dice),
                keep(old.crown.1, 0.24, 0.44, 0.15, dice),
                keep(old.crown.2, 0.48, 0.66, 0.08, dice),
            );
            k.spray = keep(old.spray, 2.0, 4.0, 0.2, dice);
            k.stems = 1;
        }
        Build::Cane => {
            k.slender = keep(old.slender, 80.0, 140.0, 0.15, dice);
            k.crown = (keep(old.crown.0, 0.15, 0.32, 0.2, dice), 0.0, 0.0);
            k.spray = keep(old.spray, 1.4, 3.0, 0.2, dice);
            k.stems = if same {
                old.stems
            } else {
                dice.one_of(&[3, 4, 5, 6, 7])
            };
        }
        Build::Bush => {
            k.crown = (keep(old.crown.0, 0.45, 1.0, 0.2, dice), 0.0, 0.0);
            k.spray = keep(old.spray, 0.35, 1.2, 0.2, dice);
            k.stems = if same {
                old.stems
            } else {
                dice.one_of(&[2, 3, 4, 5])
            };
        }
        Build::Rosette => {
            let heart = if storey == Storey::Herb {
                0.0
            } else {
                keep(old.crown.2, 0.58, 0.82, 0.1, dice)
            };
            k.crown = (keep(old.crown.0, 0.45, 0.9, 0.2, dice), 0.0, heart);
        }
        Build::Tuft => {
            k.crown = (
                keep(old.crown.0, 0.2, 1.0, 0.25, dice),
                keep(old.crown.1.max(0.05), 0.05, 0.3, 0.25, dice),
                keep(old.crown.2, 0.3, 1.0, 0.2, dice),
            );
        }
        _ => {
            k.crown = (keep(old.crown.0, 1.5, 4.0, 0.2, dice), 0.0, 0.0);
        }
    }
    k.dense = if same {
        (old.dense * dice.near_one(0.25)).clamp(0.6, 1.3)
    } else {
        dice.between(0.7, 1.2)
    };
    k.hang = if dice.roll() < 0.1 {
        dice.between(0.4, 1.0)
    } else {
        old.hang
    };
    // Leaves: mostly the parent's, if the child can still make them.
    let can = leaves(child.has, build);
    k.leaf = if can.contains(&old.leaf) && dice.roll() < 0.72 {
        old.leaf
    } else {
        dice.one_of(&can)
    };
    if build == Build::Tuft && k.leaf == Picture::Blades {
        k.crown = (k.crown.0.max(0.7), 0.0, 1.0);
    }
    // Colour drifts. Now and then leaves or bark take on, at one stroke,
    // what the place asks for; descendants keep it while they stay.
    k.foliage = old
        .foliage
        .map(|c| (c + dice.between(-0.07, 0.07)).clamp(0.30, 1.60));
    let wooden = matches!(
        build,
        Build::Grown | Build::Whorled | Build::Bush | Build::Cane
    ) || (build == Build::Rosette && storey != Storey::Herb);
    let (warm, wet, high) = (child.lives[0].0, child.lives[1].0, child.lives[2].0);
    let shaded = child.light == 1;
    // A colour that its new place does not ask for is mostly lost again.
    let still = LEAVES
        .iter()
        .any(|l| l.0 == child.sport && (l.2)(warm, wet, high, shaded, storey));
    if !child.sport.is_empty() && !still && dice.roll() < 0.75 {
        child.sport = "";
        k.foliage = [0.8, 0.92, 0.7].map(|c: f32| c + dice.between(-0.1, 0.1));
    }
    if dice.roll() < 0.11 {
        let fits: Vec<(&'static str, [f32; 3])> = LEAVES
            .iter()
            .filter(|l| (l.2)(warm, wet, high, shaded, storey))
            .map(|l| (l.0, l.1))
            .collect();
        if !fits.is_empty() {
            (child.sport, k.foliage) = dice.one_of(&fits);
        }
    }
    k.bark = old
        .bark
        .map(|c| (c * dice.near_one(0.12)).clamp(0.03, 0.65));
    let suits = RINDS
        .iter()
        .any(|r| r.0 == child.rind && (r.2)(warm, wet, shaded));
    if wooden && (child.gained & STEM != 0 || !suits || dice.roll() < 0.2) {
        let fits: Vec<(&'static str, [f32; 3])> = RINDS
            .iter()
            .filter(|r| (r.2)(warm, wet, shaded))
            .map(|r| (r.0, r.1))
            .collect();
        (child.rind, k.bark) = dice.one_of(&fits);
    }
    if child.has & FLOWER != 0 {
        let colour = if old.bloom.1 > 0.0 && dice.roll() < 0.7 {
            old.bloom
                .0
                .map(|c| (c + dice.between(-0.1, 0.1)).clamp(0.05, 1.0))
        } else {
            bright(dice)
        };
        k.bloom = (colour, dice.between(0.3, 1.0));
        k.flower = if old.bloom.1 > 0.0 && dice.roll() < 0.7 {
            old.flower
        } else {
            dice.one_of(&[
                Picture::Bloom,
                Picture::Bloom,
                Picture::Spike,
                Picture::Twiggy,
            ])
        };
    } else {
        k.bloom = ([0.0; 3], 0.0);
    }
    k.climbs = child.has & CLIMB != 0 && build == Build::Mound;
    k.feet = Feet::Dry;
    child.spread = (parent.spread * dice.near_one(0.3)).clamp(0.08, 0.5);
}

/// A floating plant, for a line that has just learnt to float.
fn afloat(child: &mut Member, dice: &mut Dice) {
    let k = &mut child.kind;
    k.build = Build::Pad;
    k.storey = Storey::Herb;
    k.on = Stand::Marsh;
    k.feet = Feet::Afloat;
    k.tallest = dice.between(0.08, 0.2);
    k.crown = (dice.between(3.0, 5.0), dice.between(0.6, 1.0), 0.0);
    k.leaf = Picture::Vine;
}

impl Lineage {
    pub fn new(seed: u64, history: History) -> Self {
        let mut dice = Dice(mix(seed ^ 0x1ea6_e5ee_d000));
        let places = places();
        let founder_name = capital(&syllable(&mut dice, true));
        let mut founder = Member {
            kind: Kind {
                name: "",
                on: Stand::Floor,
                storey: Storey::Herb,
                build: Build::Mound,
                common: 0.3,
                tallest: 0.03,
                crown: (3.0, 0.0, 0.0),
                leaf: Picture::Twiggy,
                foliage: [0.62, 0.80, 0.60],
                reach: 0.2,
                ..crate::flora::KINDS[0]
            },
            name: founder_name,
            parent: None,
            since: history.begins,
            until: None,
            has: 0,
            gained: 0,
            generation: 0,
            vigour: 1.0,
            spread: 0.2,
            lives: [(14.0, 9.0), (0.8, 0.14), (0.15, 0.2)],
            light: 0,
            sport: "",
            rind: "",
            fungus: false,
            glows: false,
            pale: None,
            odd: "",
        };
        founder.kind.bloom = ([0.0; 3], 0.0);
        founder.kind.stems = 1;
        founder.kind.stilts = false;
        founder.kind.bare = false;
        founder.kind.climbs = false;
        founder.kind.feet = Feet::Dry;
        founder.kind.hang = 0.0;
        founder.settle();
        let mut tree = Self {
            members: vec![founder],
            history,
        };
        let mut at = tree.history.begins;
        while at > 0.0 {
            let next = (at - tree.history.step).max(0.0);
            for event in tree.history.events.clone() {
                if event.at <= at && event.at > next {
                    tree.strike(&event, &mut dice);
                }
            }
            tree.spread(&places, next, &mut dice);
            tree.thin(&places, next, &mut dice);
            at = next;
        }
        tree
    }

    pub fn alive(&self, at: f64) -> Vec<usize> {
        (0..self.members.len())
            .filter(|i| self.members[*i].alive_at(at))
            .collect()
    }

    fn living(&self) -> Vec<usize> {
        (0..self.members.len())
            .filter(|i| self.members[*i].until.is_none())
            .collect()
    }

    /// For every place that exists: who holds it, if anyone. One kind
    /// holds a place; a second that does the same job loses it.
    fn held(&self, places: &[Place]) -> Vec<Option<Option<usize>>> {
        let living = self.living();
        // Shade exists where trees stand.
        let cells = WARMTHS.len() * RAINS.len() * LIES.len();
        let mut wooded = vec![false; cells];
        for place in places {
            if place.storey == Storey::Canopy
                && living
                    .iter()
                    .any(|i| self.members[*i].suits(place) >= HOLDS)
            {
                wooded[place.cell] = true;
            }
        }
        places
            .iter()
            .map(|place| {
                let needs_wood = place.shaded || place.storey == Storey::Giant;
                if needs_wood && !wooded[place.cell] {
                    return None;
                }
                let mut best: Option<(usize, f32)> = None;
                for i in &living {
                    let m = &self.members[*i];
                    let suits = m.suits(place);
                    if suits >= HOLDS {
                        let strength = suits * m.hold(place);
                        if best.is_none_or(|b| strength > b.1) {
                            best = Some((*i, strength));
                        }
                    }
                }
                Some(best.map(|b| b.0))
            })
            .collect()
    }

    /// How far a place lies from a kind's home, in steps.
    fn away(member: &Member, place: &Place) -> f32 {
        let climate: f32 = (0..3)
            .map(|k| {
                ((place.at[k] - member.lives[k].0).abs() - member.lives[k].1 * 0.7).max(0.0)
                    / STEPS[k]
            })
            .sum();
        let storey = (rank(place.storey) - rank(member.kind.storey)).abs() as f32;
        let light = match (member.light, place.shaded) {
            (0, true) | (1, false) => 0.6,
            _ => 0.0,
        };
        climate + storey + light
    }

    /// A child of `parent` for `place`, if it can be made.
    fn child(&self, parent: usize, place: &Place, at: f64, dice: &mut Dice) -> Option<Member> {
        use invented::*;
        let from = &self.members[parent];
        let mut child = from.clone();
        child.parent = Some(parent);
        child.since = at;
        child.until = None;
        child.generation = from.generation + 1;
        child.gained = 0;
        // An invention, perhaps.
        for (bit, _, needs, chance) in ALL {
            if child.has & bit == 0 && child.has & needs == needs && dice.roll() < chance {
                child.has |= bit;
                child.gained = bit;
                break;
            }
        }
        // Its home moves towards the place.
        for k in 0..3 {
            let pull = dice.between(0.55, 1.0);
            child.lives[k].0 += (place.at[k] - child.lives[k].0) * pull;
            child.lives[k].1 *= dice.near_one(0.25);
        }
        // Trees make the shade; they do not choose it.
        let tree = matches!(place.storey, Storey::Canopy | Storey::Giant);
        child.light = if tree || dice.roll() < 0.15 {
            2
        } else {
            u8::from(place.shaded)
        };
        // One storey at a time.
        if (rank(place.storey) - rank(from.kind.storey)).abs() > 1 {
            return None;
        }
        // What lives off fungi cannot go back into the light, nor grow up.
        let ghostly = place.shaded && place.storey == Storey::Herb;
        if from.pale.is_some() && !ghostly {
            return None;
        }
        // On the forest floor a herb may give up its green and take what
        // it needs from the fungi there.
        let turns = from.pale.is_none()
            && ghostly
            && child.gained == 0
            && child.has & UPRIGHT != 0
            && dice.roll() < 0.05;
        if turns {
            child.has |= THIEF;
            child.gained = THIEF;
        }
        if child.gained == FLOAT {
            afloat(&mut child, dice);
            child.lives[2] = (0.1, WIDTHS[2].0);
        } else {
            let can = builds(child.has, place.storey);
            if can.is_empty() {
                return None;
            }
            let build = if can.contains(&from.kind.build) && dice.roll() < 0.7 {
                from.kind.build
            } else {
                dice.one_of(&can)
            };
            shape(&mut child, from, place.storey, build, dice);
            // Out of the ordinary: kept while the place still asks for
            // it, taken on now and then where a place does.
            let (warm, wet, high) = (child.lives[0].0, child.lives[1].0, child.lives[2].0);
            let shaded = child.light == 1;
            let kept = ODDITIES
                .iter()
                .find(|o| o.0 == from.odd && (o.1)(warm, wet, high, shaded, &child));
            child.odd = "";
            if let Some(odd) = kept {
                child.odd = odd.0;
                (odd.2)(&mut child, dice);
            } else if dice.roll() < 0.18 {
                let fits: Vec<usize> = (0..ODDITIES.len())
                    .filter(|o| (ODDITIES[*o].1)(warm, wet, high, shaded, &child))
                    .collect();
                if !fits.is_empty() {
                    let odd = ODDITIES[dice.one_of(&fits)];
                    child.odd = odd.0;
                    (odd.2)(&mut child, dice);
                }
            }
            if child.has & THIEF != 0 {
                let k = &mut child.kind;
                k.build = Build::Tuft;
                k.leaf = Picture::Spike;
                k.tallest = dice.between(0.08, 0.35);
                k.crown = (dice.between(0.12, 0.25), 0.1, 0.95);
                k.bloom = ([0.0; 3], 0.0);
                if turns || dice.roll() < 0.15 {
                    let (name, colour) = dice.one_of(&[
                        ("white", [0.80, 0.78, 0.72]),
                        ("pink", [0.80, 0.50, 0.52]),
                        ("blood-red", [0.55, 0.07, 0.07]),
                        ("waxy yellow", [0.80, 0.68, 0.25]),
                        ("violet", [0.45, 0.30, 0.60]),
                    ]);
                    child.sport = name;
                    child.pale = Some(colour);
                }
                child.light = 1;
            }
        }
        child.vigour =
            (from.vigour * dice.near_one(0.18) * if child.gained != 0 { 1.12 } else { 1.0 })
                .clamp(0.5, 2.5);
        child.settle();
        // A name: the family's, or a new family's with an invention.
        let family = if child.gained != 0 {
            capital(&syllable(dice, false))
        } else {
            root(&from.name).to_string()
        };
        child.name = format!("{family}-{}", syllable(dice, true));
        (child.suits(place) >= HOLDS).then_some(child)
    }

    /// Children take places that stand empty, and a few contest full ones.
    fn spread(&mut self, places: &[Place], at: f64, dice: &mut Dice) {
        let mut born = 0;
        for attempt in 0..9 {
            if born >= 3 {
                break;
            }
            let held = self.held(places);
            // Six tries at empty places, three at any.
            let wanted: Vec<usize> = (0..places.len())
                .filter(|p| match &held[*p] {
                    None => false,
                    Some(who) => attempt >= 6 || who.is_none(),
                })
                .collect();
            if wanted.is_empty() {
                continue;
            }
            let place = &places[dice.one_of(&wanted)];
            let living = self.living();
            let near: Vec<(usize, f32)> = living
                .iter()
                .filter_map(|i| {
                    let away = Self::away(&self.members[*i], place);
                    (away <= 2.4).then(|| (*i, libm::expf(-1.4 * away)))
                })
                .collect();
            let total: f32 = near.iter().map(|n| n.1).sum();
            if total <= 0.0 {
                continue;
            }
            let mut lot = dice.roll() * total;
            let mut parent = near[0].0;
            for (i, weight) in &near {
                parent = *i;
                lot -= weight;
                if lot <= 0.0 {
                    break;
                }
            }
            if let Some(child) = self.child(parent, place, at, dice) {
                self.members.push(child);
                born += 1;
            }
        }
    }

    /// Kinds that hold no place any more die out.
    fn thin(&mut self, places: &[Place], at: f64, dice: &mut Dice) {
        let held = self.held(places);
        let mut holds = vec![0u32; self.members.len()];
        for i in held.iter().flatten().flatten() {
            holds[*i] += 1;
        }
        let mut living = self.living();
        // What floats holds water, which is not among the places.
        living.retain(|i| self.members[*i].kind.build != Build::Pad);
        for i in &living {
            if holds[*i] == 0 && dice.roll() < 0.6 && self.living().len() > 1 {
                self.members[*i].until = Some(at);
            }
        }
        // Too many: those that hold least go, the older first.
        living.retain(|i| self.members[*i].until.is_none());
        living.sort_by_key(|i| (holds[*i], *i));
        let over = self.living().len().saturating_sub(MOST_ALIVE);
        for i in living.into_iter().take(over) {
            self.members[i].until = Some(at);
        }
    }

    /// A catastrophe: the large and the particular die first.
    fn strike(&mut self, event: &Event, dice: &mut Dice) {
        let living = self.living();
        let mut risk: Vec<(usize, f32)> = living
            .iter()
            .map(|i| {
                let m = &self.members[*i];
                let large = 0.18 * rank(m.kind.storey) as f32;
                let particular = 0.3 * (1.0 / m.breadth() - 0.8);
                (
                    *i,
                    event.severity * (0.4 + large + particular).clamp(0.15, 1.25),
                )
            })
            .collect();
        risk.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        // The two hardiest always come through.
        for (i, chance) in risk.into_iter().skip(2) {
            if dice.roll() < chance {
                self.members[i].until = Some(event.at);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flora::grow;

    #[test]
    fn the_same_seed_gives_the_same_tree() {
        let a = Lineage::new(7, History::usual());
        let b = Lineage::new(7, History::usual());
        assert_eq!(a.members.len(), b.members.len());
        for (x, y) in a.members.iter().zip(&b.members) {
            assert_eq!(x.name, y.name);
            assert_eq!(x.kind.tallest, y.kind.tallest);
            assert_eq!(x.until, y.until);
        }
        let c = Lineage::new(8, History::usual());
        let names = |t: &Lineage| t.members.iter().map(|m| m.name.clone()).collect::<Vec<_>>();
        assert_ne!(names(&a), names(&c));
    }

    #[test]
    fn every_kind_descends_from_the_founder_and_can_be_grown() {
        for seed in 1..=6 {
            let tree = Lineage::new(seed, History::usual());
            let alive = tree.alive(0.0);
            println!(
                "seed {seed}: {} kinds in all, {} alive today",
                tree.members.len(),
                alive.len()
            );
            assert!(alive.len() >= 2 && tree.members.len() < 600);
            for (i, m) in tree.members.iter().enumerate() {
                // A parent is older than its child, and had what the
                // child has, but for what the child invented.
                if let Some(p) = m.parent {
                    let parent = &tree.members[p];
                    assert!(p < i && parent.since >= m.since);
                    assert_eq!(m.has & !m.gained, parent.has);
                } else {
                    assert_eq!(i, 0);
                }
                // What it is built as, its line has invented.
                assert!(
                    m.kind.build == Build::Pad
                        || !m.odd.is_empty()
                        || m.pale.is_some()
                        || builds(m.has, m.kind.storey).contains(&m.kind.build),
                    "{}: {:?}",
                    m.name,
                    m.kind.build
                );
                let v = grow(&m.kind, 1000 + i as u64, 1);
                let triangles = v.full.triangles.len() / 3;
                assert!(
                    triangles > 0 && triangles <= 1400,
                    "{}: {triangles}",
                    m.name
                );
                assert!(
                    v.full
                        .corners
                        .iter()
                        .all(|c| c.at.iter().all(|x| x.is_finite()))
                );
            }
        }
    }

    #[test]
    fn a_catastrophe_thins_the_flora() {
        let mut quiet = History::usual();
        quiet.events.clear();
        let (mut with, mut without) = (0, 0);
        for seed in 1..=6 {
            let struck = Lineage::new(seed, History::usual());
            let spared = Lineage::new(seed, quiet.clone());
            // Right after the two falls, against the same moment without them.
            with += struck.alive(249.0).len();
            without += spared.alive(249.0).len();
        }
        println!("alive after the falls: {with}; without them: {without}");
        assert!(with < without);
    }
}
