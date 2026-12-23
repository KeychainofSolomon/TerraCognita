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
use crate::liquid::{self, LIQUIDS};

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
    /// Not used by any row at present.
    Kind = 5,
    /// Metres above the sea.
    Height = 6,
    /// From 0, level, to 1, a cliff.
    Steep = 7,
}

const NEVER: f32 = 1.0e8;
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

const fn above(axis: Axis, from: f32, full: f32) -> Range {
    between(axis, from, full, NEVER, 2.0 * NEVER)
}

const fn below(axis: Axis, until: f32, gone: f32) -> Range {
    between(axis, -2.0 * NEVER, -NEVER, until, gone)
}

const fn between(axis: Axis, from: f32, full: f32, until: f32, gone: f32) -> Range {
    Range {
        axis,
        from,
        full,
        until,
        gone,
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Range {
    pub fn share(&self, x: f32) -> f32 {
        smoothstep(self.from, self.full, x) * (1.0 - smoothstep(self.until, self.gone, x))
    }
}

/// How a cover takes ground as its amount grows.
#[derive(Clone, Copy, Debug)]
pub enum Spread {
    /// In patches of so many metres (a power of two), more and larger ones.
    Patches(f32),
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

/// Colours from arctic over boreal, temperate and subtropical to equatorial.
pub const ZONED: [[[f32; 3]; 5]; 6] = [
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
    /// If its figures are pools: of which liquid (a row of `liquid::LIQUIDS`).
    /// The figure then takes that liquid's colour and surface.
    pub liquid: Option<usize>,
}

const PLAIN: Layer = Layer {
    name: "",
    cover: None,
    ranges: &[],
    most: 1.0,
    spread: Spread::Patches(32.0),
    pattern: Pattern::Blotches,
    size: 8.0,
    fill: 0.4,
    ground: Ink::Fixed([0.0; 3]),
    figure: Ink::Fixed([0.0; 3]),
    accent: ([0.0; 3], 0.0),
    glow: ([0.0; 3], 0.0),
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
const BASIN: Range = below(Height, 120.0, 240.0);

pub const LAYERS: &[Layer] = &[
    Layer {
        name: "bushes",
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
        ranges: &[above(Rain, 0.40, 0.70), above(Warmth, -9.0, -3.0), SOUND],
        spread: Spread::Single,
        pattern: Pattern::Crowns,
        size: 4.0,
        ground: Ink::Zoned(LEAVES, 0.5),
        figure: Ink::Zoned(LEAVES, 1.0),
        ..PLAIN
    },
    Layer {
        name: "mangrove",
        ranges: &[
            below(Height, 1.5, 4.5),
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
        cover: Some(Cover::Rock),
        ranges: &[above(Steep, 0.30, 0.85)],
        spread: Spread::Patches(8.0),
        size: 4.0,
        ground: Ink::Zoned(ROCK, 1.0),
        figure: Ink::Zoned(ROCK, 0.78),
        ..PLAIN
    },
    // Crystals in the open. Gypsum is the common kind; the others grow over
    // it where the place suits them.
    Layer {
        name: "gypsum blades",
        cover: Some(Cover::GypsumBlades),
        ranges: &[CRYSTALS, OPEN],
        spread: Spread::Patches(16.0),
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
        cover: Some(Cover::SaltPan),
        ranges: &[CRYSTALS, OPEN, below(Rain, 0.16, 0.24)],
        spread: Spread::Patches(16.0),
        pattern: Pattern::Plates,
        ground: Ink::Fixed([0.400, 0.390, 0.370]),
        figure: Ink::Fixed([0.600, 0.590, 0.560]),
        accent: ([0.480, 0.300, 0.300], 0.10),
        ..PLAIN
    },
    Layer {
        name: "sabkha",
        cover: Some(Cover::Sabkha),
        ranges: &[CRYSTALS, OPEN, below(Height, 8.0, 16.0), LEVEL],
        spread: Spread::Patches(16.0),
        pattern: Pattern::Pools,
        ground: Ink::Fixed([0.085, 0.075, 0.062]),
        figure: Ink::Fixed(LIQUIDS[liquid::QUICKSAND].body),
        liquid: Some(liquid::QUICKSAND),
        accent: ([0.480, 0.470, 0.430], 0.10),
        ..PLAIN
    },
    Layer {
        name: "quartz spires, on heights",
        cover: Some(Cover::QuartzSpires),
        ranges: &[CRYSTALS, OPEN, above(Height, 1000.0, 1400.0)],
        spread: Spread::Patches(16.0),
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
        cover: Some(Cover::QuartzSpires),
        ranges: &[CRYSTALS, OPEN, above(Steep, 0.22, 0.38)],
        spread: Spread::Patches(16.0),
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
        cover: Some(Cover::FrostNeedles),
        ranges: &[CRYSTALS, OPEN, below(Warmth, -5.0, -1.0)],
        spread: Spread::Patches(16.0),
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
        cover: Some(Cover::RedWeed),
        ranges: &[ODD, ODD_MIDDLING],
        spread: Spread::Patches(64.0),
        fill: 0.45,
        ground: Ink::Fixed([0.200, 0.028, 0.034]),
        figure: Ink::Fixed([0.120, 0.018, 0.030]),
        accent: ([0.300, 0.085, 0.060], 0.03),
        ..PLAIN
    },
    Layer {
        name: "acid flats",
        cover: Some(Cover::AcidFlats),
        ranges: &[ODD, ODD_MIDDLING, LEVEL, BASIN, above(Pocket, 0.56, 0.72)],
        most: 0.6,
        spread: Spread::Patches(64.0),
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
        cover: Some(Cover::GlassBarrens),
        ranges: &[ODD, below(Rain, 0.10, 0.30)],
        spread: Spread::Patches(64.0),
        pattern: Pattern::Cracks,
        size: 16.0,
        ground: Ink::Fixed([0.022, 0.022, 0.030]),
        figure: Ink::Fixed([0.300, 0.330, 0.340]),
        ..PLAIN
    },
    Layer {
        name: "fungal forest",
        cover: Some(Cover::FungalForest),
        ranges: &[ODD, above(Rain, 0.40, 0.60)],
        spread: Spread::Patches(64.0),
        pattern: Pattern::Crowns,
        size: 4.0,
        fill: 0.55,
        ground: Ink::Fixed([0.040, 0.032, 0.042]),
        figure: Ink::Fixed([0.100, 0.058, 0.092]),
        accent: ([0.040, 0.200, 0.190], 0.06),
        ..PLAIN
    },
    Layer {
        name: "glowmire",
        cover: Some(Cover::Glowmire),
        ranges: &[
            ODD,
            above(Rain, 0.40, 0.60),
            below(Height, 120.0, 180.0),
            LEVEL,
        ],
        spread: Spread::Patches(64.0),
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
        cover: Some(Cover::SeepHeath),
        ranges: &[
            above(Strange, 0.560, 0.620),
            below(Steep, 0.10, 0.30),
            below(Height, 300.0, 700.0),
            above(Pocket, 0.50, 0.66),
        ],
        spread: Spread::Patches(64.0),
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
        cover: Some(Cover::TarLake),
        ranges: &[
            above(Strange, 0.570, 0.630),
            LEVEL,
            above(Warmth, 6.0, 10.0),
            below(Height, 250.0, 400.0),
            above(Pocket, 0.62, 0.72),
        ],
        spread: Spread::Patches(64.0),
        pattern: Pattern::Pools,
        size: 32.0,
        fill: 0.5,
        ground: Ink::Fixed([0.010, 0.009, 0.011]),
        figure: Ink::Fixed(LIQUIDS[liquid::TAR].body),
        liquid: Some(liquid::TAR),
        glow: ([0.600, 0.260, 0.050], 0.010),
        ..PLAIN
    },
    Layer {
        name: "snow",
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
    let at = [
        c.warmth, c.rain, c.strange, c.crystal, c.pocket, c.kind, height, steep,
    ];
    LAYERS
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
    let mut ranges = Vec::new();
    let mut layers = Vec::new();
    for l in LAYERS {
        let first = ranges.len();
        for r in l.ranges {
            ranges.push(format!(
                "    Range({}u, vec4f({:?}, {:?}, {:?}, {:?})),",
                r.axis as u32, r.from, r.full, r.until, r.gone
            ));
        }
        let (patch, single) = match l.spread {
            Spread::Patches(metres) => (metres, 0),
            Spread::Single => (1.0, 1),
        };
        layers.push(format!(
            "    Layer({first}u, {}u, {:?}, {patch:?}, {single}u, {}u, {:?}, {:?}, {}, {}, vec4f({:?}, {:?}, {:?}, {:?}), vec4f({:?}, {:?}, {:?}, {:?}), {}u), // {}",
            l.ranges.len(),
            l.most,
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
    format!(
        "// Written by ground.rs when the program starts. Do not change it here.\n\
         const RANGES = array<Range, {}>(\n{}\n);\n\
         const LAYER_COUNT = {}u;\n\
         const LAYERS = array<Layer, {}>(\n{}\n);\n\
         const ZONED = array<array<vec3f, 5>, {}>(\n{}\n);\n{}",
        ranges.len(),
        ranges.join("\n"),
        layers.len(),
        layers.len(),
        layers.join("\n"),
        zoned.len(),
        zoned.join("\n"),
        liquid::shader_table(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biome::climate;
    use glam::Vec3;

    #[test]
    fn sizes_are_powers_of_two() {
        let power = |x: f32| x > 0.0 && x.log2().fract() == 0.0;
        for l in LAYERS {
            assert!(power(l.size), "{}", l.name);
            if let Spread::Patches(metres) = l.spread {
                assert!(power(metres), "{}", l.name);
            }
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
            let mut before = amounts(climate(start, 100.0), 100.0, 0.0);
            for km in 1..200 {
                let angle = km as f32 / RADIUS;
                let up = (start * angle.cos() + along * angle.sin()).normalize();
                let now = amounts(climate(up, 100.0), 100.0, 0.0);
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
