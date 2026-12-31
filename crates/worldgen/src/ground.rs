//! Everything that lies or grows on the ground, as one table.
//!
//! A row says where a cover lives, what it looks like and how it spreads.
//! Nothing else decides this: the drawing code receives the table as text
//! ([`shader_table`]) and the panel's name for a place reads it too
//! ([`cover`]). A new kind of ground is a new row.
//!
//! The rule that keeps borders away: a cover is never chosen. It has an
//! *amount* between 0 and 1, the product of smooth ranges over the climate
//! and the terrain. Where the ranges of two covers overlap, both are there.

use crate::biome::{Climate, Cover};
use crate::flora::Stand;
use crate::liquid::{self, LIQUIDS};
use glam::Vec3;

/// What a range looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Degrees, at the height of the place.
    Warmth = 0,
    Rain = 1,
    /// How far the soil is from ordinary: minerals that ordinary plants bear
    /// badly and others thrive on. It stands in for bedrock until geology gives it.
    Strange = 2,
    Crystal = 3,
    Pocket = 4,
    /// What has made the soil odd: see `atlas::Causes`.
    Kind = 5,
    /// Metres above the sea.
    Height = 6,
    /// From 0, level, to 1, a cliff.
    Steep = 7,
}

pub(crate) const NEVER: f32 = 1.0e8;
/// What the drawing code is told where a row has no liquid.
const NO_LIQUID: usize = 99;

/// Rises from nothing at `from` to all at `full`, stays, and falls again
/// from `until` to nothing at `gone`.
#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub axis: Axis,
    pub from: f32,
    pub full: f32,
    pub until: f32,
    pub gone: f32,
}

pub(crate) const fn above(axis: Axis, from: f32, full: f32) -> Range {
    between(axis, from, full, NEVER, 2.0 * NEVER)
}

pub(crate) const fn below(axis: Axis, until: f32, gone: f32) -> Range {
    between(axis, -2.0 * NEVER, -NEVER, until, gone)
}

pub(crate) const fn between(axis: Axis, from: f32, full: f32, until: f32, gone: f32) -> Range {
    Range {
        axis,
        from,
        full,
        until,
        gone,
    }
}

pub(crate) fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Range {
    pub fn share(&self, x: f32) -> f32 {
        smoothstep(self.from, self.full, x) * (1.0 - smoothstep(self.until, self.gone, x))
    }
}

/// How a cover takes ground as its amount grows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spread {
    /// As its band of the lie of the land, which widens. See [`Layer::seat`].
    Patches,
    /// As single figures of its pattern, more and more of them.
    Single,
}

/// The shapes a cover is drawn with. All are sized in metres, grow with
/// distance only up to a limit, and then melt into their average colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// Blotches of the figure colour.
    Blotches = 0,
    /// Blotches that lie flat and smooth: water, tar, quicksand.
    Pools = 1,
    /// Round figures lit from the sun's side, with a shadow: crowns, caps, spires.
    Crowns = 2,
    /// Thin strokes that all lean one way.
    Streaks = 3,
    /// Plates with raised seams.
    Plates = 4,
    /// Thin lines along cracks.
    Cracks = 5,
}

/// A colour: fixed, or one that changes with warmth (see [`ZONED`]), times a strength.
#[derive(Clone, Copy, Debug)]
pub enum Ink {
    Fixed([f32; 3]),
    Zoned(usize, f32),
}

pub const LEAVES: usize = 0;
pub const REEDS: usize = 1;
pub const ROCK: usize = 2;
pub const GRASS: usize = 3;
pub const SAND: usize = 4;
pub const STRAW: usize = 5;
pub const EARTH: usize = 6;

/// Colours from arctic over boreal, temperate and subtropical to equatorial.
pub const ZONED: [[[f32; 3]; 5]; 7] = [
    [
        [0.085, 0.078, 0.052],
        [0.016, 0.046, 0.034],
        [0.026, 0.068, 0.026],
        [0.036, 0.080, 0.022],
        [0.014, 0.082, 0.028],
    ],
    [
        [0.070, 0.060, 0.038],
        [0.055, 0.060, 0.032],
        [0.040, 0.070, 0.030],
        [0.050, 0.085, 0.028],
        [0.030, 0.085, 0.030],
    ],
    [
        [0.120, 0.125, 0.135],
        [0.115, 0.110, 0.105],
        [0.125, 0.115, 0.100],
        [0.170, 0.120, 0.085],
        [0.110, 0.095, 0.080],
    ],
    [
        [0.085, 0.078, 0.052],
        [0.070, 0.085, 0.045],
        [0.050, 0.110, 0.035],
        [0.135, 0.125, 0.045],
        [0.075, 0.135, 0.035],
    ],
    [
        [0.150, 0.150, 0.155],
        [0.160, 0.150, 0.130],
        [0.210, 0.170, 0.115],
        [0.290, 0.165, 0.075],
        [0.250, 0.120, 0.065],
    ],
    [
        [0.120, 0.115, 0.090],
        [0.130, 0.120, 0.075],
        [0.165, 0.150, 0.075],
        [0.200, 0.160, 0.070],
        [0.185, 0.150, 0.060],
    ],
    // Earth: dark peat, grey forest soil, brown earth, red-brown, and the
    // red earth of the hot wet tropics. Until geology gives the rock it
    // weathered from, climate alone decides it.
    [
        [0.052, 0.046, 0.040],
        [0.068, 0.056, 0.044],
        [0.062, 0.043, 0.027],
        [0.100, 0.052, 0.028],
        [0.120, 0.044, 0.024],
    ],
];

/// One cover. Rows are painted in order, later ones over earlier ones.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub name: &'static str,
    /// What the panel calls a place where this leads, if anything.
    pub cover: Option<Cover>,
    /// Where it lives.
    pub ranges: &'static [Range],
    /// The greatest share of the ground it ever takes.
    pub most: f32,
    pub spread: Spread,
    /// Where it lies. All covers of a place read one shared field, the lie
    /// of the land, from 0 (low, sheltered, damp) to 1 (high, exposed, dry),
    /// and share it out in bands: those seated below one half from the low
    /// end upwards in the order of their seats, those above from the high
    /// end downwards, each as wide as its amount. Open ground keeps the
    /// middle. So covers nest around hollows and rises and never cut across
    /// each other. No two rows that spread in patches may share a seat.
    pub seat: f32,
    /// How its rim runs: 0 crisp, as glass, salt and liquids; 1 feathered,
    /// as plants and drifted sand.
    pub edge: f32,
    /// How far its colours lean to the hue and brightness of the ground it
    /// lies on, from 0 to 1. Dust and light are shared by all that lies
    /// together; only snow keeps nearly all of its own.
    pub kin: f32,
    pub pattern: Pattern,
    /// Size of the pattern's figures in metres, a power of two.
    pub size: f32,
    /// Share of a patch that the figures take.
    pub fill: f32,
    pub ground: Ink,
    pub figure: Ink,
    /// Single squares of another colour, and their share.
    pub accent: ([f32; 3], f32),
    /// Single squares that shine at night, and their share.
    pub glow: ([f32; 3], f32),
    /// What stands on it as plants, where the camera is near enough. Its
    /// painted figures are then the same plants seen from far.
    pub stand: Stand,
    /// If its figures are pools: of which liquid (a row of `liquid::LIQUIDS`).
    /// The figure then takes that liquid's colour and surface.
    pub liquid: Option<usize>,
}

pub(crate) const PLAIN: Layer = Layer {
    name: "",
    cover: None,
    ranges: &[],
    most: 1.0,
    spread: Spread::Patches,
    seat: 0.5,
    edge: 0.5,
    kin: 0.35,
    pattern: Pattern::Blotches,
    size: 8.0,
    fill: 0.4,
    ground: Ink::Fixed([0.0; 3]),
    figure: Ink::Fixed([0.0; 3]),
    accent: ([0.0; 3], 0.0),
    glow: ([0.0; 3], 0.0),
    stand: Stand::Nothing,
    liquid: None,
};

use Axis::*;

const LEVEL: Range = below(Steep, 0.06, 0.16);
const CRYSTALS: Range = above(Crystal, 0.58, 0.72);
const OPEN: Range = below(Rain, 0.45, 0.55);
const WOODED: Range = above(Rain, 0.45, 0.55);
const ODD: Range = above(Strange, 0.535, 0.605);
const ODD_MIDDLING: Range = between(Rain, 0.10, 0.30, 0.40, 0.60);
/// Ordinary plants thin out as the soil turns.
const SOUND: Range = below(Strange, 0.540, 0.620);
/// What has made the soil odd (`atlas::Causes`): fire; the oil of buried mud;
/// rock of the deep, or ages of rain. Where two causes meet, so do the kinds.
const FIRE: Range = below(Kind, 0.46, 0.66);
const OIL: Range = between(Kind, 0.14, 0.30, 0.68, 0.84);
const DEEP: Range = above(Kind, 0.34, 0.54);
const BASIN: Range = below(Height, 120.0, 240.0);

pub const LAYERS: &[Layer] = &[
    Layer {
        name: "bushes",
        stand: Stand::Floor,
        ranges: &[between(Rain, 0.15, 0.30, 0.42, 0.60), SOUND],
        most: 0.22,
        spread: Spread::Single,
        pattern: Pattern::Crowns,
        size: 2.0,
        ground: Ink::Zoned(LEAVES, 0.5),
        figure: Ink::Zoned(LEAVES, 0.8),
        ..PLAIN
    },
    Layer {
        name: "marsh",
        stand: Stand::Marsh,
        seat: 0.08,
        edge: 0.35,
        kin: 0.35,
        cover: Some(Cover::Swamp),
        ranges: &[
            above(Rain, 0.44, 0.64),
            LEVEL,
            below(Height, 100.0, 220.0),
            above(Pocket, 0.38, 0.62),
        ],
        most: 0.85,
        pattern: Pattern::Pools,
        fill: 0.5,
        ground: Ink::Zoned(REEDS, 1.0),
        figure: Ink::Fixed(LIQUIDS[liquid::SWAMP].body),
        liquid: Some(liquid::SWAMP),
        ..PLAIN
    },
    Layer {
        name: "tidal flats",
        seat: 0.09,
        edge: 0.35,
        kin: 0.35,
        cover: Some(Cover::Tidal),
        ranges: &[
            below(Height, 1.5, 4.5),
            LEVEL,
            above(Rain, 0.18, 0.34),
            above(Warmth, -9.0, -5.0),
        ],
        most: 0.85,
        pattern: Pattern::Pools,
        ground: Ink::Fixed([0.075, 0.066, 0.050]),
        figure: Ink::Fixed(LIQUIDS[liquid::SEA].body),
        liquid: Some(liquid::SEA),
        accent: ([0.045, 0.095, 0.032], 0.35),
        ..PLAIN
    },
    Layer {
        name: "trees",
        stand: Stand::Trees,
        ranges: &[above(Rain, 0.40, 0.70), above(Warmth, -9.0, -3.0), SOUND],
        spread: Spread::Single,
        pattern: Pattern::Crowns,
        size: 4.0,
        // Under trees lies earth, and what has fallen on it.
        ground: Ink::Zoned(EARTH, 0.75),
        figure: Ink::Zoned(LEAVES, 1.0),
        ..PLAIN
    },
    Layer {
        name: "mangrove",
        stand: Stand::Shore,
        ranges: &[
            // The ground that the tide covers and bares: its feet stand in
            // water when the tide is in.
            between(Height, -1.0, -0.3, 1.2, 2.5),
            LEVEL,
            above(Rain, 0.18, 0.34),
            above(Warmth, 13.0, 17.0),
        ],
        most: 0.45,
        spread: Spread::Single,
        pattern: Pattern::Crowns,
        size: 4.0,
        ground: Ink::Fixed([0.040, 0.045, 0.038]),
        figure: Ink::Zoned(LEAVES, 1.0),
        ..PLAIN
    },
    Layer {
        name: "bare rock",
        seat: 0.92,
        edge: 0.30,
        kin: 0.45,
        cover: Some(Cover::Rock),
        ranges: &[above(Steep, 0.30, 0.85)],
        size: 4.0,
        ground: Ink::Zoned(ROCK, 1.0),
        figure: Ink::Zoned(ROCK, 0.78),
        ..PLAIN
    },
    // Crystals in the open. Gypsum is the common kind; the others grow over
    // it where the place suits them.
    Layer {
        name: "gypsum blades",
        seat: 0.70,
        edge: 0.30,
        kin: 0.40,
        cover: Some(Cover::GypsumBlades),
        ranges: &[CRYSTALS, OPEN],
        pattern: Pattern::Crowns,
        size: 2.0,
        fill: 0.3,
        ground: Ink::Fixed([0.250, 0.225, 0.170]),
        figure: Ink::Fixed([0.520, 0.400, 0.210]),
        accent: ([0.110, 0.140, 0.100], 0.04),
        ..PLAIN
    },
    Layer {
        name: "salt pan",
        seat: 0.14,
        edge: 0.15,
        kin: 0.30,
        cover: Some(Cover::SaltPan),
        ranges: &[CRYSTALS, OPEN, below(Rain, 0.16, 0.24)],
        pattern: Pattern::Plates,
        ground: Ink::Fixed([0.400, 0.390, 0.370]),
        figure: Ink::Fixed([0.600, 0.590, 0.560]),
        accent: ([0.480, 0.300, 0.300], 0.10),
        ..PLAIN
    },
    Layer {
        name: "sabkha",
        seat: 0.10,
        edge: 0.25,
        kin: 0.35,
        cover: Some(Cover::Sabkha),
        ranges: &[CRYSTALS, OPEN, below(Height, 8.0, 16.0), LEVEL],
        pattern: Pattern::Pools,
        ground: Ink::Fixed([0.085, 0.075, 0.062]),
        figure: Ink::Fixed(LIQUIDS[liquid::QUICKSAND].body),
        liquid: Some(liquid::QUICKSAND),
        accent: ([0.480, 0.470, 0.430], 0.10),
        ..PLAIN
    },
    Layer {
        name: "quartz spires, on heights",
        seat: 0.85,
        edge: 0.30,
        kin: 0.35,
        cover: Some(Cover::QuartzSpires),
        ranges: &[CRYSTALS, OPEN, above(Height, 1000.0, 1400.0)],
        pattern: Pattern::Crowns,
        size: 2.0,
        fill: 0.2,
        ground: Ink::Fixed([0.120, 0.115, 0.125]),
        figure: Ink::Fixed([0.560, 0.580, 0.620]),
        accent: ([0.300, 0.230, 0.400], 0.03),
        ..PLAIN
    },
    Layer {
        name: "quartz spires, on slopes",
        seat: 0.80,
        edge: 0.30,
        kin: 0.35,
        cover: Some(Cover::QuartzSpires),
        ranges: &[CRYSTALS, OPEN, above(Steep, 0.22, 0.38)],
        pattern: Pattern::Crowns,
        size: 2.0,
        fill: 0.2,
        ground: Ink::Fixed([0.120, 0.115, 0.125]),
        figure: Ink::Fixed([0.560, 0.580, 0.620]),
        accent: ([0.300, 0.230, 0.400], 0.03),
        ..PLAIN
    },
    Layer {
        name: "frost needles",
        seat: 0.62,
        edge: 0.50,
        kin: 0.30,
        cover: Some(Cover::FrostNeedles),
        ranges: &[CRYSTALS, OPEN, below(Warmth, -5.0, -1.0)],
        pattern: Pattern::Streaks,
        size: 1.0,
        ground: Ink::Fixed([0.300, 0.330, 0.360]),
        figure: Ink::Fixed([0.560, 0.660, 0.720]),
        ..PLAIN
    },
    Layer {
        name: "crystal glade",
        cover: Some(Cover::CrystalGlade),
        ranges: &[above(Crystal, 0.74, 0.80), WOODED],
        most: 0.35,
        spread: Spread::Single,
        pattern: Pattern::Crowns,
        size: 2.0,
        ground: Ink::Fixed([0.030, 0.060, 0.040]),
        figure: Ink::Fixed([0.180, 0.420, 0.300]),
        accent: ([0.520, 0.640, 0.560], 0.03),
        ..PLAIN
    },
    // Odd soil. Each of these is what an ordinary kind of ground becomes on
    // it, by the same rules of rain, warmth and terrain: desert turns to glass
    // barrens, steppe and grassland to red weed, forest to fungal forest, swamp
    // to glowmire, basin floors to acid flats. Seeps gather in warm lowland.
    Layer {
        name: "red weed",
        seat: 0.40,
        edge: 0.70,
        kin: 0.40,
        cover: Some(Cover::RedWeed),
        ranges: &[DEEP, ODD, ODD_MIDDLING],
        fill: 0.45,
        ground: Ink::Fixed([0.150, 0.040, 0.036]),
        figure: Ink::Fixed([0.095, 0.026, 0.030]),
        accent: ([0.300, 0.085, 0.060], 0.03),
        ..PLAIN
    },
    Layer {
        name: "acid flats",
        seat: 0.06,
        edge: 0.15,
        kin: 0.35,
        cover: Some(Cover::AcidFlats),
        ranges: &[
            FIRE,
            ODD,
            ODD_MIDDLING,
            LEVEL,
            BASIN,
            above(Pocket, 0.50, 0.66),
        ],
        most: 0.6,
        pattern: Pattern::Pools,
        fill: 0.44,
        ground: Ink::Fixed([0.230, 0.200, 0.075]),
        figure: Ink::Fixed(LIQUIDS[liquid::ACID].body),
        liquid: Some(liquid::ACID),
        accent: ([0.400, 0.380, 0.280], 0.03),
        ..PLAIN
    },
    Layer {
        name: "glass barrens",
        seat: 0.20,
        edge: 0.12,
        kin: 0.50,
        cover: Some(Cover::GlassBarrens),
        ranges: &[FIRE, ODD, below(Rain, 0.10, 0.30)],
        pattern: Pattern::Cracks,
        size: 16.0,
        ground: Ink::Fixed([0.052, 0.050, 0.056]),
        figure: Ink::Fixed([0.150, 0.160, 0.165]),
        ..PLAIN
    },
    Layer {
        name: "fungal forest",
        stand: Stand::Caps,
        seat: 0.30,
        edge: 0.60,
        kin: 0.40,
        cover: Some(Cover::FungalForest),
        ranges: &[DEEP, ODD, above(Rain, 0.40, 0.60), above(Warmth, 1.0, 5.0)],
        pattern: Pattern::Crowns,
        size: 4.0,
        fill: 0.55,
        ground: Ink::Fixed([0.040, 0.032, 0.042]),
        figure: Ink::Fixed([0.100, 0.058, 0.092]),
        accent: ([0.040, 0.200, 0.190], 0.06),
        // The caps shine from beneath at night, and light what is near them.
        glow: ([0.024, 0.230, 0.200], 0.006),
        ..PLAIN
    },
    // Where it is too cold for the caps, on the same worn-out wet soil: moss, and
    // the bare columns that stood there before there were trees.
    Layer {
        name: "land before trees",
        stand: Stand::Before,
        seat: 0.33,
        edge: 0.80,
        kin: 0.45,
        cover: Some(Cover::BeforeTrees),
        ranges: &[
            above(Strange, 0.550, 0.615),
            DEEP,
            above(Rain, 0.34, 0.50),
            below(Warmth, 2.0, 5.0),
        ],
        size: 4.0,
        fill: 0.09,
        ground: Ink::Fixed([0.046, 0.058, 0.028]),
        figure: Ink::Fixed([0.070, 0.066, 0.034]),
        ..PLAIN
    },
    Layer {
        name: "glowmire",
        seat: 0.04,
        edge: 0.25,
        kin: 0.35,
        cover: Some(Cover::Glowmire),
        ranges: &[
            DEEP,
            ODD,
            above(Rain, 0.40, 0.60),
            below(Height, 120.0, 180.0),
            LEVEL,
        ],
        pattern: Pattern::Pools,
        fill: 0.44,
        ground: Ink::Fixed([0.020, 0.036, 0.040]),
        figure: Ink::Fixed(LIQUIDS[liquid::MIRE].body),
        liquid: Some(liquid::MIRE),
        glow: ([0.020, 0.200, 0.160], 0.07),
        ..PLAIN
    },
    Layer {
        name: "seep heath",
        seat: 0.12,
        edge: 0.55,
        kin: 0.40,
        cover: Some(Cover::SeepHeath),
        ranges: &[
            OIL,
            above(Strange, 0.560, 0.620),
            below(Steep, 0.10, 0.30),
            below(Height, 300.0, 700.0),
            above(Pocket, 0.50, 0.66),
        ],
        pattern: Pattern::Pools,
        fill: 0.44,
        ground: Ink::Fixed([0.090, 0.076, 0.060]),
        figure: Ink::Fixed(LIQUIDS[liquid::TAR].body),
        liquid: Some(liquid::TAR),
        accent: ([0.160, 0.070, 0.030], 0.10),
        glow: ([0.600, 0.260, 0.050], 0.004),
        ..PLAIN
    },
    Layer {
        name: "tar lake",
        seat: 0.02,
        edge: 0.10,
        kin: 0.30,
        cover: Some(Cover::TarLake),
        ranges: &[
            OIL,
            above(Strange, 0.570, 0.630),
            LEVEL,
            above(Warmth, 6.0, 10.0),
            below(Height, 250.0, 400.0),
            above(Pocket, 0.62, 0.72),
        ],
        pattern: Pattern::Pools,
        size: 32.0,
        fill: 0.5,
        ground: Ink::Fixed([0.046, 0.039, 0.032]),
        figure: Ink::Fixed(LIQUIDS[liquid::TAR].body),
        liquid: Some(liquid::TAR),
        glow: ([0.600, 0.260, 0.050], 0.010),
        ..PLAIN
    },
    Layer {
        name: "snow",
        seat: 0.97,
        edge: 0.45,
        kin: 0.08,
        cover: Some(Cover::Ice),
        ranges: &[below(Warmth, -14.0, -5.0), below(Steep, 0.55, 0.90)],
        fill: 0.35,
        ground: Ink::Fixed([0.56, 0.58, 0.57]),
        figure: Ink::Fixed([0.47, 0.51, 0.54]),
        ..PLAIN
    },
];

/// The amount of every cover at a place, each from 0 to its `most`.
pub fn amounts(c: Climate, height: f32, steep: f32) -> Vec<f32> {
    amounts_of(LAYERS, c, height, steep)
}

/// The same for any table of covers.
pub fn amounts_of(layers: &[Layer], c: Climate, height: f32, steep: f32) -> Vec<f32> {
    let at = [
        c.warmth, c.rain, c.strange, c.crystal, c.pocket, c.kind, height, steep,
    ];
    layers
        .iter()
        .map(|l| {
            l.ranges
                .iter()
                .fold(l.most, |a, r| a * r.share(at[r.axis as usize]))
        })
        .collect()
}

/// The cover that leads at a place: the topmost one that takes at least half
/// of what it can. `None` on ordinary open ground and under ordinary trees.
pub fn cover(c: Climate, height: f32, steep: f32) -> Option<Cover> {
    let amounts = amounts(c, height, steep);
    let leads = |i: usize| amounts[i] >= 0.5 * LAYERS[i].most;
    for i in (0..LAYERS.len()).rev() {
        if !leads(i) {
            continue;
        }
        if let Some(cover) = LAYERS[i].cover {
            return Some(cover);
        }
    }
    None
}

/// The liquids that lie in pools on the ground at a place, most first.
pub fn liquids(c: Climate, height: f32, steep: f32) -> Vec<&'static str> {
    let amounts = amounts(c, height, steep);
    let mut found: Vec<(f32, &'static str)> = Vec::new();
    for (i, l) in LAYERS.iter().enumerate() {
        if let Some(which) = l.liquid {
            let name = LIQUIDS[which].name;
            if amounts[i] >= 0.25 * l.most && !found.iter().any(|f| f.1 == name) {
                found.push((amounts[i], name));
            }
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().map(|f| f.1).collect()
}

/// The band of the lie of the land that each row takes at a place, as where
/// it starts and how wide it is, given the amounts there. Rows that do not
/// spread in patches get no band. The drawing code shares the ground out by
/// the same steps (`land_color` in `planet.wgsl`); the two must stay alike.
pub fn bands(amounts: &[f32]) -> Vec<(f32, f32)> {
    bands_of(LAYERS, amounts)
}

/// The same for any table of covers.
pub fn bands_of(layers: &[Layer], amounts: &[f32]) -> Vec<(f32, f32)> {
    let (low, high) = seated_of(layers);
    let total: f32 = low.iter().chain(&high).map(|i| amounts[*i]).sum();
    let fit = 1.0 / total.max(1.0);
    let mut bands = vec![(0.0, 0.0); amounts.len()];
    let mut edge = 0.0;
    for i in low {
        bands[i] = (edge, amounts[i] * fit);
        edge += amounts[i] * fit;
    }
    let mut edge = 1.0;
    for i in high {
        edge -= amounts[i] * fit;
        bands[i] = (edge, amounts[i] * fit);
    }
    bands
}

fn fract(v: Vec3) -> Vec3 {
    v - v.floor()
}

/// The drawing code's `random3`, number for number.
fn random3(p: Vec3) -> Vec3 {
    let mut q = fract(p * Vec3::new(0.1031, 0.1030, 0.0973));
    q += Vec3::splat(q.dot(Vec3::new(q.y, q.x, q.z) + 33.33));
    fract((Vec3::new(q.x, q.x, q.y) + Vec3::new(q.y, q.x, q.x)) * Vec3::new(q.z, q.y, q.x))
}

/// The drawing code's `ground_blotches`: soft blotches fixed to the ground,
/// `per_metre` to the metre, repeating every 1024 m.
fn ground_blotches(place: Vec3, per_metre: f32) -> f32 {
    let p = place * per_metre;
    let period = 1024.0 * per_metre;
    let q = p - (p / period).floor() * period;
    let i = q.floor();
    let f = q - i;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let mut sum = 0.0;
    for c in 0..8u32 {
        let o = Vec3::new((c & 1) as f32, ((c >> 1) & 1) as f32, (c >> 2) as f32);
        let mut cell = i + o;
        cell -= (cell / period).floor() * period;
        let w = (Vec3::ONE - u) * (Vec3::ONE - o) + u * o;
        sum += random3(cell + 0.5).x * w.x * w.y * w.z;
    }
    sum
}

/// How closed the cover of plants over the earth is, from 0 to 1: more with
/// rain, less under trees (unless it is wet or cold there) and on slopes. `closed_cover` in `planet.wgsl` is
/// the same rule; the two must stay alike.
pub fn closed_cover(rain: f32, warmth: f32, shade: f32, steep: f32) -> f32 {
    // Under trees the floor is bare where it is dry: needles and leaves lie
    // there. Where it is wet it is green all the same, with fern and moss.
    // In the cold woods of the north it is green as well: moss lies there
    // as a carpet, and low heath in it.
    let green = smoothstep(0.50, 0.78, rain).max(1.0 - smoothstep(0.0, 7.0, warmth));
    let litter = 0.8 * shade * (1.0 - 0.8 * green);
    smoothstep(0.10, 0.42, rain) * (1.0 - litter) * (1.0 - smoothstep(0.3, 0.9, steep))
}

/// The pattern by which a cover that is not closed breaks up: the cover
/// lies where this is below how closed it is, and earth shows elsewhere.
/// `thatch` in `planet.wgsl` is the same; the two must stay alike.
pub fn thatch(place: Vec3) -> f32 {
    smoothstep(
        0.3,
        0.7,
        0.6 * ground_blotches(place, 0.125) + 0.4 * ground_blotches(place + 47.0, 0.5),
    )
}

/// How much a kind of plant leads at a place, from 0 to 1: every kind has
/// stretches of a few hundred metres where it stands thick, and others
/// where it is scarce. `which` tells the kinds apart.
pub fn grove(place: Vec3, which: f32) -> f32 {
    let apart = Vec3::new(which * 173.0, which * 59.0, which * 311.0);
    smoothstep(0.2, 0.8, ground_blotches(place + apart, 1.0 / 256.0))
}

/// The lie of the land at a place: the same field that the drawing code
/// shares the ground out by (`lie_of_the_land` in `planet.wgsl`), so that
/// what stands on a cover stands inside its band. `place` is the position on
/// the planet in metres, repeating every 1024 m. The two must stay alike.
pub fn lie_of_the_land(place: Vec3) -> f32 {
    let blot = |shift: f32, per_metre: f32| ground_blotches(place + shift, per_metre) - 0.5;
    let lobes = Vec3::new(blot(91.0, 0.03125), 0.0, blot(-57.0, 0.03125));
    let crumbs = Vec3::new(blot(23.0, 0.125), 0.0, blot(-141.0, 0.125));
    let bent = place + lobes * 56.0 + crumbs * 10.0;
    smoothstep(0.15, 0.85, ground_blotches(bent, 1.0 / 128.0))
}

/// The rows that spread in patches, in the order in which they take their
/// bands of the lie of the land: those seated low, from the lowest up; and
/// those seated high, from the highest down.
pub fn seated() -> (Vec<usize>, Vec<usize>) {
    seated_of(LAYERS)
}

/// The same for any table of covers.
pub fn seated_of(layers: &[Layer]) -> (Vec<usize>, Vec<usize>) {
    let mut rows: Vec<usize> = (0..layers.len())
        .filter(|i| layers[*i].spread == Spread::Patches)
        .collect();
    rows.sort_by(|a, b| layers[*a].seat.total_cmp(&layers[*b].seat));
    let high = rows.split_off(rows.partition_point(|i| layers[*i].seat < 0.5));
    (rows, high.into_iter().rev().collect())
}

fn vec3(c: [f32; 3]) -> String {
    format!("vec3f({:?}, {:?}, {:?})", c[0], c[1], c[2])
}

fn ink(i: Ink) -> String {
    match i {
        Ink::Fixed(c) => format!("vec4f({:?}, {:?}, {:?}, -1.0)", c[0], c[1], c[2]),
        Ink::Zoned(which, strength) => format!("vec4f({strength:?}, 0.0, 0.0, {:?})", which as f32),
    }
}

/// The table as text for the drawing code, which is put in front of
/// `planet.wgsl`. The types it uses are declared there.
pub fn shader_table() -> String {
    shader_table_of(LAYERS)
}

/// The same for any table of covers.
pub fn shader_table_of(table: &[Layer]) -> String {
    let mut ranges = Vec::new();
    let mut layers = Vec::new();
    for l in table {
        let first = ranges.len();
        for r in l.ranges {
            ranges.push(format!(
                "    Range({}u, vec4f({:?}, {:?}, {:?}, {:?})),",
                r.axis as u32, r.from, r.full, r.until, r.gone
            ));
        }
        let single = u32::from(l.spread == Spread::Single);
        // 0: nothing stands on it. 1: plants do. 2: trees, which shade the ground.
        let stands = match l.stand {
            Stand::Nothing => 0,
            Stand::Trees => 2,
            _ => 1,
        };
        layers.push(format!(
            "    Layer({first}u, {}u, {:?}, {:?}, {:?}, {:?}, {single}u, {stands}u, {}u, {:?}, {:?}, {}, {}, vec4f({:?}, {:?}, {:?}, {:?}), vec4f({:?}, {:?}, {:?}, {:?}), {}u), // {}",
            l.ranges.len(),
            l.most,
            l.seat,
            l.edge,
            l.kin,
            l.pattern as u32,
            l.size,
            l.fill,
            ink(l.ground),
            ink(l.figure),
            l.accent.0[0],
            l.accent.0[1],
            l.accent.0[2],
            l.accent.1,
            l.glow.0[0],
            l.glow.0[1],
            l.glow.0[2],
            l.glow.1,
            l.liquid.unwrap_or(NO_LIQUID),
            l.name,
        ));
    }
    let zoned: Vec<String> = ZONED
        .iter()
        .map(|z| {
            let c: Vec<String> = z.iter().map(|c| vec3(*c)).collect();
            format!("    array<vec3f, 5>({}),", c.join(", "))
        })
        .collect();
    let (low, high) = seated_of(table);
    let list = |rows: &[usize]| {
        let rows: Vec<String> = rows.iter().map(|i| format!("{i}u")).collect();
        format!("array<u32, {}>({})", rows.len(), rows.join(", "))
    };
    format!(
        "// Written by ground.rs when the program starts. Do not change it here.\n\
         const LOW_COUNT = {}u;\nconst LOW = {};\n\
         const HIGH_COUNT = {}u;\nconst HIGH = {};\n\
         const RANGE_COUNT = {}u;\n\
         const RANGES = array<Range, {}>(\n{}\n);\n\
         const LAYER_COUNT = {}u;\n\
         const LAYERS = array<Layer, {}>(\n{}\n);\n\
         const ZONED_COUNT = {}u;\n\
         const ZONED = array<array<vec3f, 5>, {}>(\n{}\n);\n{}",
        low.len(),
        list(&low),
        high.len(),
        list(&high),
        ranges.len(),
        ranges.len(),
        ranges.join("\n"),
        layers.len(),
        layers.len(),
        layers.join("\n"),
        zoned.len(),
        zoned.len(),
        zoned.join("\n"),
        liquid::shader_table(),
    )
}

/// The two sums that every pixel of ground does over the whole table, written
/// out row by row, with the numbers in them: first the amounts, then the seats.
/// The same sums stand as loops in `planet.wgsl`, between the same marks.
pub fn shader_sums() -> (String, String) {
    shader_sums_of(LAYERS)
}

/// The same for any table of covers.
pub fn shader_sums_of(layers: &[Layer]) -> (String, String) {
    let mut amounts = String::new();
    let mut wooded = "0.0".to_string();
    for (i, l) in layers.iter().enumerate() {
        let mut product = format!("{:?}", l.most);
        for r in l.ranges {
            let x = format!("at[{}]", r.axis as u32);
            product += &format!(
                " * smoothstep({:?}, {:?}, {x}) * (1.0 - smoothstep({:?}, {:?}, {x}))",
                r.from, r.full, r.until, r.gone
            );
        }
        amounts += &format!("    amounts[{i}] = {product};\n");
        if l.spread != Spread::Single {
            amounts += &format!("    total += amounts[{i}];\n");
        }
        if l.stand == Stand::Trees {
            wooded += &format!(" + amounts[{i}]");
        }
    }
    amounts += &format!("    var wooded = {wooded};\n");
    let (low, high) = seated_of(layers);
    let mut seats = "    var last_edge = 0.0;\n".to_string();
    for i in low {
        let edge = layers[i].edge;
        seats += &format!(
            "    starts[{i}] = edge_low;
    if (amounts[{i}] >= 0.002) {{
        edge_low += amounts[{i}] * fit;
        rims[{i}] = vec2f(0.0, {edge:?});
        if (last < 99u) {{
            let softer = max({edge:?}, last_edge);
            rims[last].y = softer;
            rims[{i}].x = softer;
        }}
        last = {i}u;
        last_edge = {edge:?};
    }}\n"
        );
    }
    seats += "    var edge_high = 1.0;\n    last = 99u;\n";
    for i in high {
        let edge = layers[i].edge;
        seats += &format!(
            "    starts[{i}] = edge_high;
    if (amounts[{i}] >= 0.002) {{
        edge_high -= amounts[{i}] * fit;
        starts[{i}] = edge_high;
        rims[{i}] = vec2f({edge:?}, 0.0);
        if (last < 99u) {{
            let softer = max({edge:?}, last_edge);
            rims[last].x = softer;
            rims[{i}].y = softer;
        }}
        last = {i}u;
        last_edge = {edge:?};
    }}\n"
        );
    }
    (amounts, seats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biome::climate;

    #[test]
    fn every_patch_cover_has_a_seat_of_its_own() {
        let (low, high) = seated();
        let all: Vec<usize> = low.iter().chain(&high).copied().collect();
        for (n, i) in all.iter().enumerate() {
            let seat = LAYERS[*i].seat;
            assert!(
                seat > 0.0 && seat < 1.0 && seat != 0.5,
                "{}",
                LAYERS[*i].name
            );
            for j in &all[..n] {
                assert!(
                    LAYERS[*j].seat != seat,
                    "{} and {}",
                    LAYERS[*i].name,
                    LAYERS[*j].name
                );
            }
        }
        // Liquids lie lowest of all, snow highest.
        let lowest = low
            .iter()
            .take_while(|i| LAYERS[**i].liquid.is_some())
            .count();
        assert!(lowest >= 3);
        assert_eq!(LAYERS[high[0]].name, "snow");
        // Nothing that spreads in patches is left without a seat.
        let patches = LAYERS
            .iter()
            .filter(|l| l.spread == Spread::Patches)
            .count();
        assert_eq!(all.len(), patches);
    }

    #[test]
    fn sizes_are_powers_of_two() {
        let power = |x: f32| x > 0.0 && x.log2().fract() == 0.0;
        for l in LAYERS {
            assert!(power(l.size), "{}", l.name);
            assert!((0.0..=1.0).contains(&l.edge) && (0.0..=1.0).contains(&l.kin));
            for r in l.ranges {
                assert!(
                    r.from < r.full && r.full <= r.until && r.until < r.gone,
                    "{}",
                    l.name
                );
            }
        }
    }

    /// The test against hard edges: along lines across the planet, at one
    /// height and on level ground, no cover's amount may change by more than
    /// a little from one kilometre to the next. Only the terrain itself
    /// (a coast, a cliff) may draw a sharp line.
    #[test]
    fn no_cover_has_a_hard_edge() {
        const RADIUS: f32 = 6_371.0; // kilometres
        let mut worst = (0.0_f32, "");
        let mut state = 7_u64;
        let mut random = || {
            state = crate::seed::mix(state);
            (state >> 40) as f32 / (1u64 << 24) as f32 - 0.5
        };
        for _ in 0..400 {
            let start = Vec3::new(random(), random(), random()).normalize();
            let along = start
                .cross(Vec3::new(random(), random(), random()))
                .normalize();
            let mut before = amounts(
                climate(start, 100.0, crate::gravity::Pull::EARTH),
                100.0,
                0.0,
            );
            for km in 1..200 {
                let angle = km as f32 / RADIUS;
                let up = (start * angle.cos() + along * angle.sin()).normalize();
                let now = amounts(climate(up, 100.0, crate::gravity::Pull::EARTH), 100.0, 0.0);
                for i in 0..now.len() {
                    let change = (now[i] - before[i]).abs();
                    if change > worst.0 {
                        worst = (change, LAYERS[i].name);
                    }
                }
                before = now;
            }
        }
        println!(
            "fastest change: {} by {:.3} in one kilometre",
            worst.1, worst.0
        );
        assert!(
            worst.0 < 0.30,
            "{} changes by {:.2} within one kilometre",
            worst.1,
            worst.0
        );
    }
}
