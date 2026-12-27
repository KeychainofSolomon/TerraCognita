//! What a rock from the sky is made of.
//!
//! Mostly of what the world already knows. The belt is the rubble of the
//! old moon, which had ground like the world's: so a piece of its crust
//! carries the covers and minerals of the ground table ([`crate::ground`]),
//! picked by the very rule that says where each lives on the world
//! ([`ground::amounts`]), for the place on the old moon that the piece came
//! from. Nothing is listed twice: add a mineral to the ground table and
//! rocks from the sky can carry it.
//!
//! Beside that, a short table of what only the sky brings ([`SKY`]): the
//! iron of a broken world's heart and the things that grow in it. Each is a
//! real thing found in meteorites; see `docs/research/what-falls.md`,
//! section 11.
//!
//! Left out: rock kinds (the world has no table of rock yet: geology step
//! 5; until then stone is the ground table's "bare rock"); how deep in a
//! body each thing lies.

use crate::biome::{Climate, Cover};
use crate::flora::Stand;
use crate::ground::{self, Ink, LAYERS, ZONED};
use crate::liquid::LIQUIDS;
use crate::seed::mix;

/// Where in the old moon a rock came from, or what kind of body from the
/// sun's realm it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The old moon's ground and the rock just under it.
    Crust,
    /// The stone between its crust and its heart: most of it.
    Mantle,
    /// Where its stone met its iron.
    Seam,
    /// Its heart of iron.
    Core,
    /// From the sun's realm: stone that never melted, with its first grains.
    FirstStone,
    /// From the sun's realm: dark, soft stone with tar and water in it.
    Coaly,
    /// A comet: ice with tar and dust.
    Comet,
}

impl Origin {
    /// Kilograms per cubic metre, as a whole body. The sun's-realm kinds
    /// are as `docs/research/what-falls.md` has them; the old moon's stone
    /// is the old moon's own.
    pub fn heaviness(self) -> f64 {
        match self {
            Origin::Crust => 2900.0,
            Origin::Mantle => 3344.0,
            Origin::Seam => 5500.0,
            Origin::Core => 7800.0,
            Origin::FirstStone => 3300.0,
            Origin::Coaly => 2200.0,
            Origin::Comet => 600.0,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Origin::Crust => "crust of the old moon",
            Origin::Mantle => "stone of the old moon",
            Origin::Seam => "stone and iron of the old moon",
            Origin::Core => "iron of the old moon's heart",
            Origin::FirstStone => "stone of the sun's realm",
            Origin::Coaly => "dark stone of the sun's realm",
            Origin::Comet => "comet",
        }
    }
}

/// One thing that only the sky brings.
#[derive(Clone, Copy, Debug)]
pub struct SkyStuff {
    pub name: &'static str,
    /// In plain words, what it is and how it shows.
    pub what: &'static str,
    pub colour: [f32; 3],
    /// What it gives off as light at night; none of these glow of
    /// themselves.
    pub glow: [f32; 3],
    /// Whether the blow of a fall makes it, rather than the rock bringing it.
    pub made_by_the_blow: bool,
}

pub const SKY_IRON: usize = 0;
pub const BRONZE_KNOTS: usize = 1;
pub const TIN_WHITE_PLATES: usize = 2;
pub const SKY_GEMS: usize = 3;
pub const SHOCK_DIAMOND: usize = 4;
pub const SKY_LODESTONE: usize = 5;
pub const FORBIDDEN_CRYSTAL: usize = 6;
pub const FIRST_GRAINS: usize = 7;
pub const STAR_GRIT: usize = 8;
pub const SKY_TAR: usize = 9;
pub const DEEP_BLUE_STONE: usize = 10;
pub const METAL_BEADS: usize = 11;

/// What only the sky brings. Rows are added at the end.
pub const SKY: [SkyStuff; 12] = [
    SkyStuff {
        name: "sky iron",
        what: "Iron with nickel, in two kinds grown through each other over millions of years of slow cooling. Cut and etched it shows a woven pattern of crossing bands that no forge can make (kamacite and taenite)",
        colour: [0.21, 0.205, 0.20],
        glow: [0.0; 3],
        made_by_the_blow: false,
    },
    SkyStuff {
        name: "bronze knots",
        what: "Round knots of iron and sulphur in sky iron, bronze-brown and dull (troilite)",
        colour: [0.30, 0.22, 0.12],
        glow: [0.0; 3],
        made_by_the_blow: false,
    },
    SkyStuff {
        name: "tin-white plates",
        what: "Brittle plates of iron, nickel and phosphorus in sky iron. Wet, they give up their phosphorus, which everything that lives needs and the ground is short of (schreibersite)",
        colour: [0.62, 0.60, 0.52],
        glow: [0.0; 3],
        made_by_the_blow: false,
    },
    SkyStuff {
        name: "sky gems",
        what: "Clear yellow-green crystals as large as a thumb, set in sky iron like glass in lead: from where a world's stone met its iron (olivine in pallasite)",
        colour: [0.30, 0.33, 0.10],
        glow: [0.0; 3],
        made_by_the_blow: false,
    },
    SkyStuff {
        name: "shock diamond",
        what: "Black grit harder than diamond's common kind, made where a blow struck the soot in a rock: in bodies that have been hit, and under great craters (lonsdaleite)",
        colour: [0.045, 0.045, 0.05],
        glow: [0.0; 3],
        made_by_the_blow: true,
    },
    SkyStuff {
        name: "sky lodestone",
        what: "Iron and nickel in even layers, one atom thick, which only tens of millions of years of cooling can lay down. A strong magnet that keeps its pull (tetrataenite)",
        colour: [0.40, 0.40, 0.42],
        glow: [0.0; 3],
        made_by_the_blow: false,
    },
    SkyStuff {
        name: "forbidden crystal",
        what: "Grains of metal whose pattern has five-fold order, which no crystal can have and which never repeats. Made by a blow between two bodies, and found in one fall only (icosahedrite)",
        colour: [0.55, 0.50, 0.38],
        glow: [0.0; 3],
        made_by_the_blow: false,
    },
    SkyStuff {
        name: "first grains",
        what: "Round beads of stone the size of a millet seed, packed like roe: drops that froze before there were worlds, and pale crumbs older still (chondrules and their white inclusions)",
        colour: [0.42, 0.40, 0.36],
        glow: [0.0; 3],
        made_by_the_blow: false,
    },
    SkyStuff {
        name: "star grit",
        what: "Dust finer than flour, hard as diamond, blown out of stars that died before the sun was lit (silicon carbide and its kin)",
        colour: [0.20, 0.26, 0.24],
        glow: [0.0; 3],
        made_by_the_blow: false,
    },
    SkyStuff {
        name: "sky tar",
        what: "Black, crumbling stuff that smells of pitch: carbon joined in the ways life uses, made without life",
        colour: [0.035, 0.032, 0.03],
        glow: [0.0; 3],
        made_by_the_blow: false,
    },
    SkyStuff {
        name: "deep-blue stone",
        what: "Veins of blue to violet glassy stone in shocked rock: common green stone squeezed into the form it has hundreds of kilometres down in a world (ringwoodite)",
        colour: [0.12, 0.16, 0.48],
        glow: [0.0; 3],
        made_by_the_blow: true,
    },
    SkyStuff {
        name: "metal beads",
        what: "Beads of metal from a grain of sand to a pea, frozen drops of the body that fell, rich in nickel and in the heavy metals the world's own crust has lost (spherules)",
        colour: [0.26, 0.25, 0.24],
        glow: [0.0; 3],
        made_by_the_blow: true,
    },
];

/// One thing a rock holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Matter {
    /// A row of the ground table, [`ground::LAYERS`]: what lies on ground.
    Ground(usize),
    /// A row of [`LIQUIDS`], frozen.
    Frozen(usize),
    /// A row of [`SKY`].
    Sky(usize),
}

impl Matter {
    pub fn name(self) -> String {
        match self {
            Matter::Ground(i) => LAYERS[i].name.to_string(),
            Matter::Frozen(i) => format!("frozen {}", LIQUIDS[i].name),
            Matter::Sky(i) => SKY[i].name.to_string(),
        }
    }

    /// Its colour, as the tables it comes from have it.
    pub fn colour(self) -> [f32; 3] {
        let ink = |ink: Ink| match ink {
            Ink::Fixed(c) => c,
            // A colour that goes with warmth: the temperate one.
            Ink::Zoned(set, strength) => ZONED[set][2].map(|v| v * strength),
        };
        match self {
            Matter::Ground(i) => {
                // A cover is a ground with figures on it: both, by the
                // share the figures take.
                let l = &LAYERS[i];
                let (g, f) = (ink(l.ground), ink(l.figure));
                let fill = l.fill.clamp(0.0, 1.0);
                [0, 1, 2].map(|k| g[k] * (1.0 - fill) + f[k] * fill)
            }
            // Ice of a liquid: its colour, paler.
            Matter::Frozen(i) => LIQUIDS[i].body.map(|v| 0.35 + 0.65 * v),
            Matter::Sky(i) => SKY[i].colour,
        }
    }

    /// Whether it was alive where it lay: what is left is its dead soil.
    pub fn was_alive(self) -> bool {
        let Matter::Ground(i) = self else {
            return false;
        };
        let l = &LAYERS[i];
        l.stand != Stand::Nothing
            || matches!(
                l.cover,
                Some(Cover::RedWeed | Cover::Glowmire | Cover::SeepHeath | Cover::Tidal)
            )
    }
}

/// How much of a rock is one thing.
#[derive(Clone, Copy, Debug)]
pub struct Share {
    pub matter: Matter,
    /// Of 1; a rock's shares add up to 1.
    pub share: f32,
}

/// The row of the ground table with a name.
pub fn ground_row(name: &str) -> Option<usize> {
    LAYERS.iter().position(|l| l.name == name)
}

/// A number from 0 to 1 that belongs to a seed and a purpose.
fn dice(seed: u64, purpose: u64) -> f32 {
    (mix(seed ^ purpose.wrapping_mul(0x9e37_79b9_7f4a_7c15)) >> 40) as f32 / (1u64 << 24) as f32
}

/// Metres: how deep the ground's skin of soil, crystals and what grew
/// there lay over the old moon's stone.
const SKIN: f32 = 25.0;

/// What a rock of a width (in metres) holds, greatest share first. The same
/// seed, origin and width always give the same.
pub fn contents(origin: Origin, seed: u64, width: f64) -> Vec<Share> {
    let d = |purpose| dice(seed, purpose);
    let stone = ground_row("bare rock").map_or(Matter::Sky(FIRST_GRAINS), Matter::Ground);
    let mut held: Vec<(Matter, f32)> = Vec::new();
    match origin {
        Origin::Crust => {
            // The place on the old moon this piece was ground of: green for
            // the most part, dry in places, and all of it soil that the
            // world's own plants bear badly.
            let home = Climate {
                warmth: -12.0 + 40.0 * d(1),
                rain: d(2).powf(0.7),
                pocket: d(3),
                strange: 0.35 + 0.65 * d(4),
                kind: d(5),
                crystal: d(6),
            };
            let height = 2500.0 * d(7) * d(7);
            let steep = d(8) * d(8);
            // What lay there, by the rule that says what lies anywhere.
            for (row, amount) in ground::amounts(home, height, steep).into_iter().enumerate() {
                let l = &LAYERS[row];
                if l.name.is_empty() || amount < 0.02 {
                    continue;
                }
                // Pools are carried as their liquid, frozen.
                let matter = l.liquid.map_or(Matter::Ground(row), Matter::Frozen);
                held.push((matter, amount));
            }
            // What lay on the ground is a skin some metres deep. Under it
            // is stone: a small piece can be nearly half skin, a great one
            // hardly any.
            let most = (2.0 * SKIN / width as f32).clamp(0.002, 0.45);
            let skin: f32 = held.iter().map(|h| h.1).sum();
            if skin > 0.0 {
                for h in &mut held {
                    h.1 *= most / skin.max(most);
                }
            }
            let skin: f32 = held.iter().map(|h| h.1).sum();
            held.push((stone, 1.0 - skin));
        }
        Origin::Mantle => {
            held.push((stone, 0.90 + 0.08 * d(1)));
            held.push((Matter::Sky(SKY_GEMS), 0.01 + 0.06 * d(2)));
            if d(3) < 0.3 {
                held.push((Matter::Sky(SHOCK_DIAMOND), 2.0e-5 + 4.0e-5 * d(4)));
            }
            if d(5) < 0.2 {
                held.push((Matter::Sky(DEEP_BLUE_STONE), 0.0005 + 0.0015 * d(6)));
            }
        }
        Origin::Seam => {
            held.push((Matter::Sky(SKY_IRON), 0.40 + 0.25 * d(1)));
            held.push((Matter::Sky(SKY_GEMS), 0.25 + 0.20 * d(2)));
            held.push((Matter::Sky(BRONZE_KNOTS), 0.02 + 0.03 * d(3)));
            held.push((Matter::Sky(TIN_WHITE_PLATES), 0.01 + 0.02 * d(4)));
            held.push((stone, 0.05));
        }
        Origin::Core => {
            held.push((Matter::Sky(SKY_IRON), 0.86 + 0.08 * d(1)));
            held.push((Matter::Sky(BRONZE_KNOTS), 0.02 + 0.05 * d(2)));
            held.push((Matter::Sky(TIN_WHITE_PLATES), 0.01 + 0.03 * d(3)));
            if d(4) < 0.5 {
                held.push((Matter::Sky(SKY_LODESTONE), 0.002 + 0.01 * d(5)));
            }
            if d(6) < 0.25 {
                held.push((Matter::Sky(SHOCK_DIAMOND), 1.0e-5 + 4.0e-5 * d(7)));
            }
            if d(8) < 0.03 {
                held.push((Matter::Sky(FORBIDDEN_CRYSTAL), 1.0e-6));
            }
        }
        Origin::FirstStone => {
            held.push((Matter::Sky(FIRST_GRAINS), 0.55 + 0.2 * d(1)));
            held.push((stone, 0.15));
            held.push((Matter::Sky(SKY_IRON), 0.03 + 0.15 * d(2)));
            held.push((Matter::Sky(BRONZE_KNOTS), 0.03 + 0.03 * d(3)));
            held.push((Matter::Sky(STAR_GRIT), 5.0e-6));
        }
        Origin::Coaly => {
            held.push((Matter::Sky(FIRST_GRAINS), 0.35 + 0.2 * d(1)));
            held.push((Matter::Sky(SKY_TAR), 0.03 + 0.05 * d(2)));
            held.push((Matter::Frozen(crate::liquid::SEA), 0.05 + 0.10 * d(3)));
            held.push((Matter::Sky(STAR_GRIT), 5.0e-6));
            held.push((stone, 0.3));
        }
        Origin::Comet => {
            held.push((Matter::Frozen(crate::liquid::SEA), 0.45 + 0.2 * d(1)));
            held.push((Matter::Sky(SKY_TAR), 0.15 + 0.1 * d(2)));
            held.push((Matter::Sky(FIRST_GRAINS), 0.2));
            held.push((Matter::Sky(STAR_GRIT), 5.0e-6));
        }
    }
    // The same thing twice is one thing; shares add up to 1.
    let mut merged: Vec<(Matter, f32)> = Vec::new();
    for (matter, share) in held {
        match merged.iter_mut().find(|m| m.0 == matter) {
            Some(m) => m.1 += share,
            None => merged.push((matter, share)),
        }
    }
    let all: f32 = merged.iter().map(|m| m.1).sum();
    merged.sort_by(|a, b| b.1.total_cmp(&a.1));
    merged
        .into_iter()
        .map(|(matter, share)| Share {
            matter,
            share: share / all,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Origin; 7] = [
        Origin::Crust,
        Origin::Mantle,
        Origin::Seam,
        Origin::Core,
        Origin::FirstStone,
        Origin::Coaly,
        Origin::Comet,
    ];

    #[test]
    fn shares_add_up_and_come_out_the_same() {
        for origin in ALL {
            for seed in 0..200 {
                let c = contents(origin, seed, 60.0);
                let sum: f32 = c.iter().map(|s| s.share).sum();
                assert!((sum - 1.0).abs() < 1e-4, "{origin:?} {seed}: {sum}");
                assert!(c.windows(2).all(|w| w[0].share >= w[1].share));
                assert!(c.iter().all(|s| s.share > 0.0));
                let again = contents(origin, seed, 60.0);
                assert_eq!(c.len(), again.len());
                assert!(
                    c.iter()
                        .zip(&again)
                        .all(|(a, b)| a.matter == b.matter && a.share == b.share)
                );
            }
        }
    }

    #[test]
    fn crust_carries_what_the_ground_table_holds_and_no_two_pieces_alike() {
        // Over many pieces of crust: most of the ground table's minerals
        // turn up, and living covers as what is left of them.
        let mut seen = std::collections::BTreeSet::new();
        let mut alive = 0;
        for seed in 0..600 {
            for s in contents(Origin::Crust, seed, 60.0) {
                seen.insert(s.matter.name());
                if s.matter.was_alive() {
                    alive += 1;
                }
            }
        }
        for wanted in [
            "bare rock",
            "gypsum blades",
            "salt pan",
            "frost needles",
            "glass barrens",
        ] {
            assert!(
                seen.contains(wanted),
                "no piece of crust carries {wanted}: {seen:?}"
            );
        }
        assert!(seen.len() >= 10, "{seen:?}");
        assert!(alive > 100);
        // Stone is always the most of a piece.
        let stone = Matter::Ground(ground_row("bare rock").unwrap());
        for seed in 0..100 {
            let c = contents(Origin::Crust, seed, 60.0);
            assert!(c.iter().find(|s| s.matter == stone).unwrap().share >= 0.5);
            // A great piece is nearly all stone.
            let great = contents(Origin::Crust, seed, 5000.0);
            assert!(great.iter().find(|s| s.matter == stone).unwrap().share > 0.98);
        }
    }

    #[test]
    fn iron_is_iron_and_stone_is_stone() {
        for seed in 0..50 {
            assert_eq!(
                contents(Origin::Core, seed, 60.0)[0].matter,
                Matter::Sky(SKY_IRON)
            );
            // Where stone met iron, either may be the most.
            let seam = contents(Origin::Seam, seed, 60.0)[0].matter;
            assert!(seam == Matter::Sky(SKY_IRON) || seam == Matter::Sky(SKY_GEMS));
            assert!(matches!(
                contents(Origin::Mantle, seed, 60.0)[0].matter,
                Matter::Ground(_)
            ));
        }
        // The forbidden crystal is as rare as it should be.
        let with = (0..2000)
            .filter(|s| {
                contents(Origin::Core, *s, 60.0)
                    .iter()
                    .any(|c| c.matter == Matter::Sky(FORBIDDEN_CRYSTAL))
            })
            .count();
        assert!(with > 20 && with < 120, "{with}");
    }

    #[test]
    fn every_colour_is_a_colour() {
        for i in 0..LAYERS.len() {
            assert!(
                Matter::Ground(i)
                    .colour()
                    .iter()
                    .all(|v| (0.0..=1.0).contains(v))
            );
        }
        for (i, _) in SKY.iter().enumerate() {
            assert!(
                Matter::Sky(i)
                    .colour()
                    .iter()
                    .all(|v| (0.0..=1.0).contains(v))
            );
            assert!(!SKY[i].what.is_empty());
        }
        for i in 0..LIQUIDS.len() {
            assert!(
                Matter::Frozen(i)
                    .colour()
                    .iter()
                    .all(|v| (0.0..=1.0).contains(v))
            );
        }
    }
}
