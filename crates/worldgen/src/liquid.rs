//! Everything that is liquid, as one table.
//!
//! A row says what a liquid looks like and how it moves. The sea, and every
//! pool that the ground table lays out, are drawn with one surface routine
//! that reads this table: a mirror for the sky, ripples, bubbles.
//!
//! How lively a liquid is follows from how thick it is, by one rule for all
//! ([`Liquid::lively`]): water ripples in the lightest air, tar barely moves.
//!
//! Not yet: a liquid as a body that fills a hollow to a level, with a depth
//! and a shore. That needs hollows in the land. The table is made so that
//! only the body has to be added.

#[derive(Clone, Copy, Debug)]
pub struct Liquid {
    pub name: &'static str,
    /// Its own colour, seen from straight above.
    pub body: [f32; 3],
    /// How well its surface mirrors the sky, from 0 to 1.
    pub mirror: f32,
    /// How thick it is, in times the thickness of water.
    pub thickness: f32,
    /// How much of its surface is breaking bubbles at any moment, from 0 to 1.
    pub bubbles: f32,
    /// What its bubbles and vents give off as light at night.
    pub glow: [f32; 3],
}

impl Liquid {
    /// From 1, as lively as water, towards 0: how strongly it ripples and
    /// how fast its ripples and bubbles move. Each tenfold in thickness
    /// takes away as much again.
    pub fn lively(&self) -> f32 {
        1.0 / (1.0 + self.thickness.max(1.0).log10())
    }
}

pub const SEA: usize = 0;
pub const SWAMP: usize = 1;
pub const ACID: usize = 2;
pub const TAR: usize = 3;
pub const MIRE: usize = 4;
pub const QUICKSAND: usize = 5;

pub const LIQUIDS: [Liquid; 6] = [
    Liquid {
        name: "sea water",
        body: [0.010, 0.036, 0.040],
        mirror: 1.0,
        thickness: 1.0,
        bubbles: 0.0,
        glow: [0.0; 3],
    },
    Liquid {
        name: "swamp water",
        body: [0.016, 0.034, 0.036],
        mirror: 0.9,
        thickness: 1.5,
        bubbles: 0.02,
        glow: [0.0; 3],
    },
    // Strong acid is some twenty times as thick as water, and fizzes where it eats the ground.
    Liquid {
        name: "acid",
        body: [0.045, 0.190, 0.170],
        mirror: 0.8,
        thickness: 22.0,
        bubbles: 0.30,
        glow: [0.0; 3],
    },
    // Asphalt: so thick that it only creeps. Gas from below raises slow, wide bubbles.
    Liquid {
        name: "tar",
        body: [0.010, 0.009, 0.011],
        mirror: 0.7,
        thickness: 3.0e6,
        bubbles: 0.10,
        glow: [0.600, 0.260, 0.050],
    },
    Liquid {
        name: "mire water",
        body: [0.008, 0.016, 0.022],
        mirror: 0.85,
        thickness: 4.0,
        bubbles: 0.06,
        glow: [0.020, 0.200, 0.160],
    },
    // Sand held up by water: a liquid for as long as it is disturbed.
    Liquid {
        name: "quicksand",
        body: [0.150, 0.125, 0.085],
        mirror: 0.25,
        thickness: 2000.0,
        bubbles: 0.01,
        glow: [0.0; 3],
    },
];

/// The table as text for the drawing code. See `ground::shader_table`.
pub fn shader_table() -> String {
    let rows: Vec<String> = LIQUIDS
        .iter()
        .map(|l| {
            format!(
                "    Liquid(vec4f({:?}, {:?}, {:?}, {:?}), vec4f({:?}, {:?}, 0.0, 0.0), vec4f({:?}, {:?}, {:?}, 0.0)), // {}",
                l.body[0], l.body[1], l.body[2], l.mirror, l.lively(), l.bubbles, l.glow[0], l.glow[1], l.glow[2], l.name
            )
        })
        .collect();
    format!(
        "const LIQUID_COUNT = {}u;\nconst LIQUIDS = array<Liquid, {}>(\n{}\n);\n",
        rows.len(),
        rows.len(),
        rows.join("\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thicker_liquids_are_less_lively() {
        assert_eq!(LIQUIDS[SEA].lively(), 1.0);
        let by_thickness = [SEA, SWAMP, MIRE, ACID, QUICKSAND, TAR];
        for pair in by_thickness.windows(2) {
            assert!(LIQUIDS[pair[0]].thickness < LIQUIDS[pair[1]].thickness);
            assert!(LIQUIDS[pair[0]].lively() > LIQUIDS[pair[1]].lively());
        }
        assert!(LIQUIDS[TAR].lively() < 0.15);
    }
}
