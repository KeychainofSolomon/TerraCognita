//! The floor of the sea: its water, its ground and what to call a place.
//!
//! It works as the land does. [`BEDS`] is a table of covers like
//! `ground::LAYERS`, read by the same routines and painted by the same
//! drawing code: every cover has an amount, from smooth ranges, and takes its
//! band of the lie of the land. What the numbers of a place mean is carried
//! over from the air to the water:
//!
//! | On land | Under the sea |
//! |---|---|
//! | Warmth of the air at that height | Warmth of the water at that depth |
//! | Rain | Food: how much lives and drifts in the water. On Earth the wet belts of the air and the green belts of the sea lie near one another, and so do deserts and clear blue water |
//! | Height, above zero | Height, below zero |
//! | Steep | The same. Steep ground is bare of mud, so things can hold on to it |
//! | Pocket | Where rock comes through on level ground |
//! | Strange | Where the rock is hot: vents. Where the light is going, odd water |
//! | Crystal | Where metal settles out of the water: nodules |
//!
//! Light is not a range of its own: it follows from the depth.
//!
//! What lives here is in `dwellers.rs`, how it is grown in `body.rs`, where
//! it stands in `place.rs`. The figures come from `docs/research/sea.md`.

use crate::biome::{Climate, Cover};
use crate::flora::Stand;
use crate::ground::{
    Axis::*, Ink, Layer, PLAIN, Pattern, ROCK, Range, above, amounts_of, below, between, smoothstep,
};

pub mod body;
pub mod dwellers;
pub mod frame;
pub mod heat;
pub mod inside;
pub mod limbs;
pub mod medusa;
pub mod moving;
pub mod pigment;
pub mod place;
pub mod senses;
pub mod skins;

/// Metres down to which wind and waves keep the water mixed, so that it is
/// as warm as at the top.
pub const MIXED: f32 = 40.0;
/// Below that the warmth is lost over so many metres.
pub const COOLS_OVER: f32 = 260.0;
/// Degrees: all deep water is about this cold, whatever the climate above.
/// It sank at the poles.
pub const DEEP_WARMTH: f32 = 2.5;
/// Sea water freezes a little below this.
pub const FREEZING: f32 = -1.8;

/// Warmth of the water at a depth, where the air at sea level has the warmth
/// `air`. `water_warmth` in `sea.wgsl` is the same; the two must stay alike.
pub fn warmth(air: f32, depth: f32) -> f32 {
    let top = air.max(FREEZING);
    let deep = top.min(DEEP_WARMTH);
    deep + (top - deep) * libm::expf(-(depth - MIXED).max(0.0) / COOLS_OVER)
}

/// The climate at the sea's surface in a direction: as the land reckons it,
/// but for the warmth, which is the sea's own (`heat`): by the sunshine of
/// its latitude and by the currents that the winds drive along its shores.
pub fn climate_of(planet: &crate::terrain::Planet, up: glam::DVec3) -> Climate {
    Climate {
        warmth: heat::Table::of(planet).at(up),
        ..crate::biome::climate(up.as_vec3(), 0.0, planet.pull())
    }
}

/// The climate of the air at sea level, carried down to the floor.
pub fn water(air: Climate, depth: f32) -> Climate {
    Climate {
        warmth: warmth(air.warmth, depth),
        ..air
    }
}

/// How cloudy the water is, from 0 to 1. Food clouds it; but warm water lies
/// on top of cold as oil does, nothing stirs up what has sunk, and so the
/// warmest seas are the clearest.
pub fn cloudy(air: f32, food: f32) -> f32 {
    food * (1.0 - 0.72 * smoothstep(17.0, 25.0, air))
}

/// Share of daylight that is left at a depth, for the colour that reaches
/// furthest. `food` clouds the water.
pub fn daylight(depth: f32, food: f32) -> f32 {
    libm::expf(-depth * (0.026 + 0.075 * food))
}

/// Ground soft enough to root or to dig in, and level enough to hold it.
const SOFT: Range = below(Steep, 0.10, 0.30);
/// Rock on level ground.
const HARD: Range = above(Pocket, 0.40, 0.52);
const MUDDY: Range = below(Pocket, 0.50, 0.64);
const BED: Layer = Layer {
    stand: Stand::Sea,
    kin: 0.30,
    edge: 0.6,
    ..PLAIN
};

pub const BEDS: &[Layer] = &[
    // The wide plains first: a place is named after the last row that leads.
    Layer {
        name: "ooze",
        cover: Some(Cover::Ooze),
        seat: 0.22,
        ranges: &[below(Height, -2300.0, -1500.0), SOFT],
        most: 0.95,
        pattern: Pattern::Blotches,
        size: 4.0,
        fill: 0.35,
        ground: Ink::Fixed([0.215, 0.195, 0.165]),
        figure: Ink::Fixed([0.180, 0.160, 0.132]),
        ..BED
    },
    Layer {
        name: "nodules",
        cover: Some(Cover::Nodules),
        seat: 0.62,
        ranges: &[
            above(Crystal, 0.55, 0.65),
            below(Height, -3600.0, -3000.0),
            SOFT,
        ],
        most: 0.80,
        pattern: Pattern::Crowns,
        size: 0.25,
        fill: 0.45,
        ground: Ink::Fixed([0.130, 0.105, 0.080]),
        figure: Ink::Fixed([0.026, 0.022, 0.020]),
        ..BED
    },
    Layer {
        name: "sea pens",
        cover: Some(Cover::PenField),
        seat: 0.34,
        ranges: &[between(Height, -2300.0, -1500.0, -110.0, -60.0), SOFT],
        most: 0.40,
        pattern: Pattern::Blotches,
        size: 2.0,
        fill: 0.3,
        ground: Ink::Fixed([0.110, 0.098, 0.080]),
        figure: Ink::Fixed([0.088, 0.078, 0.064]),
        ..BED
    },
    // ---- In the dusk and the dark.
    Layer {
        name: "sponge garden",
        cover: Some(Cover::SpongeGarden),
        seat: 0.68,
        ranges: &[between(Height, -520.0, -330.0, -75.0, -42.0)],
        most: 0.42,
        pattern: Pattern::Blotches,
        size: 1.0,
        fill: 0.35,
        ground: Ink::Fixed([0.115, 0.100, 0.085]),
        figure: Ink::Fixed([0.180, 0.105, 0.045]),
        ..BED
    },
    Layer {
        name: "cold coral",
        cover: Some(Cover::ColdCoral),
        seat: 0.86,
        ranges: &[
            between(Height, -1500.0, -1000.0, -240.0, -150.0),
            between(Warmth, 2.4, 3.2, 12.0, 14.5),
        ],
        most: 0.50,
        pattern: Pattern::Crowns,
        size: 1.0,
        fill: 0.4,
        ground: Ink::Fixed([0.170, 0.155, 0.140]),
        figure: Ink::Fixed([0.330, 0.290, 0.260]),
        ..BED
    },
    Layer {
        name: "polar garden",
        cover: Some(Cover::PolarGarden),
        seat: 0.77,
        ranges: &[
            between(Height, -700.0, -450.0, -32.0, -16.0),
            below(Warmth, -0.8, 0.8),
        ],
        most: 0.60,
        pattern: Pattern::Blotches,
        size: 1.0,
        fill: 0.4,
        ground: Ink::Fixed([0.120, 0.115, 0.115]),
        figure: Ink::Fixed([0.300, 0.250, 0.170]),
        ..BED
    },
    Layer {
        name: "maerl",
        cover: Some(Cover::Maerl),
        seat: 0.40,
        ranges: &[
            between(Height, -85.0, -55.0, -20.0, -12.0),
            between(Warmth, 2.0, 6.0, 20.0, 25.0),
            SOFT,
        ],
        most: 0.35,
        pattern: Pattern::Blotches,
        size: 0.5,
        fill: 0.5,
        ground: Ink::Fixed([0.190, 0.120, 0.120]),
        figure: Ink::Fixed([0.240, 0.090, 0.120]),
        ..BED
    },
    Layer {
        name: "shell bed",
        cover: Some(Cover::ShellBed),
        seat: 0.12,
        ranges: &[
            between(Height, -46.0, -28.0, -1.6, -0.6),
            above(Rain, 0.30, 0.48),
            above(Warmth, -1.0, 2.0),
            SOFT,
        ],
        most: 0.24,
        edge: 0.3,
        pattern: Pattern::Blotches,
        size: 0.5,
        fill: 0.45,
        ground: Ink::Fixed([0.085, 0.080, 0.078]),
        figure: Ink::Fixed([0.040, 0.044, 0.062]),
        accent: ([0.360, 0.340, 0.310], 0.12),
        ..BED
    },
    Layer {
        name: "seagrass meadow",
        cover: Some(Cover::Seagrass),
        seat: 0.30,
        ranges: &[
            between(Height, -36.0, -18.0, -1.4, -0.5),
            above(Warmth, 2.0, 6.0),
            SOFT,
            MUDDY,
        ],
        most: 0.70,
        pattern: Pattern::Streaks,
        size: 1.0,
        ground: Ink::Fixed([0.060, 0.085, 0.036]),
        figure: Ink::Fixed([0.038, 0.095, 0.026]),
        ..BED
    },
    Layer {
        name: "wrack",
        cover: Some(Cover::Wrack),
        seat: 0.93,
        ranges: &[
            between(Height, -7.0, -4.0, -0.8, -0.2),
            between(Warmth, -1.0, 2.0, 17.0, 20.0),
            above(Rain, 0.20, 0.36),
            HARD,
        ],
        most: 0.75,
        pattern: Pattern::Blotches,
        size: 1.0,
        fill: 0.55,
        ground: Ink::Fixed([0.070, 0.062, 0.040]),
        figure: Ink::Fixed([0.055, 0.045, 0.018]),
        ..BED
    },
    Layer {
        name: "kelp forest",
        cover: Some(Cover::Kelp),
        seat: 0.72,
        ranges: &[
            between(Height, -42.0, -26.0, -3.5, -1.5),
            between(Warmth, -1.6, 1.0, 17.0, 20.5),
            above(Rain, 0.26, 0.42),
            HARD,
        ],
        most: 0.85,
        pattern: Pattern::Blotches,
        size: 2.0,
        fill: 0.5,
        ground: Ink::Fixed([0.080, 0.062, 0.048]),
        figure: Ink::Fixed([0.120, 0.052, 0.058]),
        ..BED
    },
    Layer {
        name: "coral reef",
        cover: Some(Cover::Reef),
        seat: 0.82,
        ranges: &[
            between(Height, -70.0, -34.0, -1.6, -0.5),
            above(Warmth, 18.0, 21.0),
            below(Rain, 0.78, 1.05),
        ],
        most: 0.72,
        pattern: Pattern::Crowns,
        size: 1.0,
        fill: 0.5,
        ground: Ink::Fixed([0.210, 0.165, 0.130]),
        figure: Ink::Fixed([0.200, 0.110, 0.090]),
        accent: ([0.300, 0.110, 0.180], 0.10),
        ..BED
    },
    // Odd water where the light is going, as odd soil is on land. Nothing on Earth
    // is quite like it.
    Layer {
        name: "glow garden",
        cover: Some(Cover::GlowGarden),
        seat: 0.58,
        ranges: &[
            above(Strange, 0.545, 0.610),
            between(Height, -520.0, -300.0, -48.0, -24.0),
        ],
        most: 0.60,
        pattern: Pattern::Blotches,
        size: 2.0,
        fill: 0.4,
        ground: Ink::Fixed([0.050, 0.044, 0.070]),
        figure: Ink::Fixed([0.034, 0.062, 0.080]),
        glow: ([0.030, 0.300, 0.260], 0.05),
        ..BED
    },
    Layer {
        name: "cold seep",
        cover: Some(Cover::ColdSeep),
        seat: 0.06,
        ranges: &[
            above(Pocket, 0.52, 0.64),
            between(Height, -2200.0, -1600.0, -320.0, -200.0),
            SOFT,
        ],
        most: 0.40,
        edge: 0.2,
        pattern: Pattern::Pools,
        size: 8.0,
        fill: 0.3,
        // Water so salt that it lies in hollows as a lake under the sea.
        ground: Ink::Fixed([0.085, 0.080, 0.078]),
        figure: Ink::Fixed([0.012, 0.022, 0.026]),
        accent: ([0.420, 0.420, 0.400], 0.10),
        ..BED
    },
    Layer {
        name: "vents",
        cover: Some(Cover::Vents),
        seat: 0.95,
        ranges: &[
            above(Strange, 0.560, 0.620),
            between(Height, -4600.0, -3800.0, -1300.0, -800.0),
        ],
        most: 0.55,
        edge: 0.35,
        pattern: Pattern::Cracks,
        size: 4.0,
        ground: Ink::Fixed([0.034, 0.030, 0.030]),
        figure: Ink::Fixed([0.260, 0.130, 0.030]),
        accent: ([0.300, 0.240, 0.060], 0.14),
        glow: ([0.500, 0.110, 0.020], 0.012),
        ..BED
    },
    Layer {
        name: "sea rock",
        cover: Some(Cover::SeaRock),
        seat: 0.97,
        edge: 0.3,
        ranges: &[above(Steep, 0.30, 0.85)],
        size: 4.0,
        ground: Ink::Zoned(ROCK, 0.75),
        figure: Ink::Zoned(ROCK, 0.52),
        ..BED
    },
];

/// The covers of the sea floor at a place, each from 0 to its `most`. `air`
/// is the climate at sea level.
pub fn amounts(air: Climate, depth: f32, steep: f32) -> Vec<f32> {
    amounts_of(BEDS, water(air, depth), -depth, steep)
}

/// The cover that leads at a place, by the same rule as on land: the topmost
/// one that takes at least half of what it can.
pub fn cover(air: Climate, depth: f32, steep: f32) -> Cover {
    amounts(air, depth, steep)
        .iter()
        .zip(BEDS)
        .rev()
        .find(|(a, l)| **a >= 0.5 * l.most)
        .and_then(|(_, l)| l.cover)
        .unwrap_or(Cover::SeaFloor)
}

/// How far down a place lies, in a word: sunlight ends the first, and the
/// last trace of it the second.
pub fn zone(depth: f32) -> &'static str {
    match depth {
        d if d < 200.0 => "sunlit",
        d if d < 1000.0 => "twilight",
        d if d < 4000.0 => "midnight",
        d if d < 6000.0 => "abyssal",
        _ => "hadal",
    }
}

/// What to call a place on the sea floor.
pub fn name(air: Climate, depth: f32, steep: f32) -> String {
    let there = warmth(air.warmth, depth);
    let what = match cover(air, depth, steep) {
        Cover::Wrack => "Wrack shore",
        Cover::Seagrass if there > 18.0 => "Turtle grass meadow",
        Cover::Seagrass => "Eelgrass meadow",
        Cover::Kelp => "Kelp forest",
        Cover::Reef => "Coral reef",
        Cover::ShellBed => "Shell bed",
        Cover::Maerl => "Maerl bed",
        Cover::SpongeGarden => "Sponge garden",
        Cover::ColdCoral => "Cold-water coral",
        Cover::PolarGarden => "Polar garden",
        Cover::PenField => "Sea pen field",
        Cover::Ooze if depth > 6000.0 => "Trench floor",
        Cover::Ooze => "Plain of ooze",
        Cover::Nodules => "Nodule field",
        Cover::Vents => "Hot vents",
        Cover::ColdSeep => "Cold seep, with pools of brine",
        Cover::GlowGarden => "Glow garden",
        Cover::SeaRock => "Rock face",
        _ if depth < 60.0 => "Sand",
        _ => "Mud",
    };
    format!("{what}, {} sea", zone(depth))
}

/// The floor under every cover: sand where waves reach, mud below, pale ooze
/// far out. `silt` in `sea.wgsl` is the same rule.
pub fn is_sand(depth: f32) -> f32 {
    1.0 - smoothstep(35.0, 140.0, depth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground::{Spread, seated_of};
    use crate::terrain::Planet;
    use glam::DVec3;

    #[test]
    fn beds_follow_the_rules_of_the_ground_table() {
        let (low, high) = seated_of(BEDS);
        assert_eq!(low.len() + high.len(), BEDS.len(), "all lie in bands");
        for (i, a) in BEDS.iter().enumerate() {
            assert_eq!(a.spread, Spread::Patches);
            assert!(a.size.log2().fract() == 0.0, "{}", a.name);
            assert!(a.seat > 0.0 && a.seat < 1.0 && a.seat != 0.5);
            for r in a.ranges {
                assert!(
                    r.from < r.full && r.full <= r.until && r.until < r.gone,
                    "{}",
                    a.name
                );
            }
            for b in &BEDS[..i] {
                assert!(a.seat != b.seat, "{} and {}", a.name, b.name);
            }
        }
    }

    #[test]
    fn water_cools_with_depth_and_is_cold_everywhere_below() {
        assert_eq!(warmth(28.0, 10.0), 28.0);
        assert!(warmth(28.0, 300.0) > 8.0 && warmth(28.0, 300.0) < 16.0);
        for air in [-15.0, 5.0, 28.0] {
            assert!(warmth(air, 4000.0) < 3.0);
            assert!(warmth(air, 0.0) >= FREEZING);
        }
        assert!(daylight(200.0, 0.1) < 0.01);
        assert!(daylight(20.0, 0.1) > 0.4);
        assert!(daylight(20.0, 0.8) < 0.25);
    }

    /// Every bed is found somewhere in the sea of the first world, and
    /// each where its like is on Earth.
    #[test]
    fn every_bed_occurs_in_its_place() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let mut found = std::collections::BTreeMap::new();
        let mut sea = 0;
        for k in 0..60_000 {
            let y = 1.0 - 2.0 * (f64::from(k) + 0.5) / 60_000.0;
            let turn = f64::from(k) * 2.399_963_229_728_653;
            let r = (1.0 - y * y).sqrt();
            let d = DVec3::new(r * turn.cos(), y, r * turn.sin());
            let h = planet.height(d, 2000.0);
            if h.value >= 0.0 {
                continue;
            }
            sea += 1;
            let slope = 1.0 - planet.normal(d, h).dot(d).clamp(0.0, 1.0);
            let steep = (((slope - 0.05) / 0.15) as f32).clamp(0.0, 1.0);
            let air = climate_of(&planet, d);
            let depth = -h.value as f32;
            let what = cover(air, depth, steep);
            let there = warmth(air.warmth, depth);
            match what {
                Cover::Reef => assert!(there > 18.0 && depth < 70.0),
                Cover::Kelp => assert!(there < 20.0 && depth < 42.0),
                Cover::Ooze => assert!(depth > 1500.0),
                Cover::Seagrass => assert!(depth < 36.0),
                _ => {}
            }
            found.entry(format!("{what:?}")).or_insert((0, d)).0 += 1;
        }
        for (what, (n, d)) in &found {
            println!(
                "{what}: {:.2}% of the sea floor, for one at {d:.4}",
                100.0 * f64::from(*n) / f64::from(sea)
            );
        }
        for l in BEDS {
            let what = format!("{:?}", l.cover.expect("every bed has a name"));
            // Steep ground is not seen at this spacing.
            assert!(
                found.contains_key(&what) || what == "SeaRock",
                "no {what} in the sea"
            );
        }
    }
}
