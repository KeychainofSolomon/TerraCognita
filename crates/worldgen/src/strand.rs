//! The strand: where the sea ends and the land begins.
//!
//! It is a place and not an event. A body is never "a land plant" or "a
//! land animal": the share of its time that it is out of the water slides,
//! by small steps, like everything else. See `docs/strand.md`.
//!
//! This file belongs to no one lab. It holds the three things that the lab
//! of the sea and the lab of the land must have in common, each once:
//!
//! 1. **The place**: [`under`], the share of the time a level on the shore
//!    is under water.
//! 2. **What air asks of a body**, as formulas that are the same on both
//!    sides of the waterline. The first is [`stands`].
//! 3. **What crosses**: [`Ashore`], the record by which a kind is handed
//!    from one lab to the other.
//!
//! A lab adds to its own reckoning; it does not write these again.

use crate::fare::Chem;

/// The share of the time a level on the shore is under water, from 0 to 1.
///
/// `level` is metres above the middle of the tide; `tide` is how far the
/// water rises above that middle, in metres. The water is taken to rise
/// and fall evenly, as one wave. With two moons it does not: when the sky
/// gives the tide's true course at a shore, this body is replaced and
/// nothing that calls it changes.
pub fn under(level: f32, tide: f32) -> f32 {
    if tide <= 0.0 {
        return if level < 0.0 { 1.0 } else { 0.0 };
    }
    (level / tide).clamp(-1.0, 1.0).acos() / std::f32::consts::PI
}

/// Water weighs this much, in kilograms a cubic metre.
const WATER: f32 = 1000.0;

/// What a column is made of, as far as standing goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stuff {
    /// How stiff: the force over an area that stretches it to twice its
    /// length, in pascals. Wood along the grain is some ten thousand
    /// million; a green stem with its strands of fibre some two thousand
    /// million; soft flesh held taut only by its sap far less.
    pub stiff: f32,
    /// How much a cubic metre of it weighs, in kilograms.
    pub dense: f32,
}

impl Stuff {
    /// A green stem with this much of it wood, from 0 to 1. (Round values
    /// from general knowledge, not looked up.)
    pub fn stem(wood: f32) -> Self {
        let wood = wood.clamp(0.0, 1.0);
        Self {
            stiff: 2.0e9 + 8.0e9 * wood,
            dense: 1000.0 - 400.0 * wood,
        }
    }
}

/// How tall a column of one thickness stands before it bends under its
/// own weight, in metres.
///
/// `across` is its thickness in metres; `gravity` the world's pull in
/// metres a second, every second; `out` the share of its time it is out
/// of the water, from 0 to 1. Under water a body weighs only what it
/// weighs more than the water it pushes aside, which for living stuff is
/// little: so the same column stands far taller in the sea, and a strand
/// is where that help is withdrawn by degrees.
///
/// This is Greenhill's result of 1881 for a column that buckles under its
/// own weight: the height goes with the stiffness over the weight, and
/// the thickness squared, all to the power of a third. McMahon showed in
/// 1973 that record trees follow it in shape. It says where a column
/// fails, not where a plant stops: see [`MARGIN`]. Sources in
/// `docs/strand.md`.
pub fn stands(stuff: Stuff, across: f32, gravity: f32, out: f32) -> f32 {
    let out = out.clamp(0.0, 1.0);
    // What it weighs for its bulk: all of it in air, in water only what it
    // has over the water's own. Never quite nothing: nothing floats so
    // exactly that it could stand for ever.
    let afloat = (stuff.dense - WATER).max(0.02 * WATER);
    let heavy = out * stuff.dense + (1.0 - out) * afloat;
    let half = 0.5 * across.max(0.0);
    (1.96 * stuff.stiff * half * half / (heavy * gravity.max(0.01))).cbrt()
}

/// How many times taller a column could stand than living stems let
/// themselves grow. Record trees stand well short of the height at which
/// they would buckle, by a factor usually given as two to four; whether
/// that is a margin kept against wind, or only shows that water and not
/// weight sets a tree's height, is argued. Here it stands in for wind,
/// which nothing reads yet; when the labs read wind, the wind takes its
/// place.
pub const MARGIN: f32 = 4.0;

/// Which great branch of life a kind belongs to, for what crosses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    /// Lives by light.
    Plant,
    /// Lives on what is dead or on what lives.
    Fungus,
}

/// A kind that comes ashore, as one lab hands it to the other. Neither
/// lab's own records appear in it: only what both understand. The lab
/// that receives it gives it the smallest body it knows and lets it slide
/// from there.
#[derive(Clone, Debug, PartialEq)]
pub struct Ashore {
    pub branch: Branch,
    /// How large it is, in metres.
    pub size: f32,
    /// The warmth it is at home in, in degrees.
    pub warm: f32,
    /// What it carries in its flesh.
    pub chem: Chem,
    /// Its number in the lab it comes from, if it comes from one.
    pub from: Option<u32>,
}

impl Ashore {
    /// The green film that the land lab has begun with so far: what it
    /// hands itself while no sea hands it anything.
    pub const MAT: Self = Self {
        branch: Branch::Plant,
        size: 0.02,
        warm: 14.0,
        chem: Chem::NONE,
        from: None,
    };
    /// The rotting crust, likewise.
    pub const CRUST: Self = Self {
        branch: Branch::Fungus,
        size: 0.02,
        warm: 14.0,
        chem: Chem::NONE,
        from: None,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_is_under_water_for_a_share_of_the_time() {
        assert_eq!(under(-3.0, 2.0), 1.0);
        assert_eq!(under(3.0, 2.0), 0.0);
        assert!((under(0.0, 2.0) - 0.5).abs() < 1e-6);
        // By degrees, and never the other way.
        let mut before = 1.0;
        let mut level = -2.0f32;
        while level <= 2.0 {
            let now = under(level, 2.0);
            assert!(now <= before + 1e-6, "{level}: {before} then {now}");
            before = now;
            level += 0.05;
        }
        // A world without tide has a line and no strand.
        assert_eq!(under(0.1, 0.0), 0.0);
        assert_eq!(under(-0.1, 0.0), 1.0);
    }

    #[test]
    fn a_column_stands_as_the_formula_says() {
        let wood = Stuff::stem(1.0);
        let tree = stands(wood, 1.0, (crate::gravity::EARTH as f32), 1.0);
        // A trunk a metre through: some ninety metres before it buckles,
        // so some twenty with the margin trees keep.
        assert!((80.0..110.0).contains(&tree), "{tree}");
        // Twice as thick stands taller by the cube root of four.
        let stout = stands(wood, 2.0, (crate::gravity::EARTH as f32), 1.0);
        assert!((stout / tree - 4f32.cbrt()).abs() < 1e-3);
        // A heavier world bears less: eight times the pull, half the height.
        let heavy = stands(wood, 1.0, 8.0 * (crate::gravity::EARTH as f32), 1.0);
        assert!((tree / heavy - 2.0).abs() < 1e-3);
        // Wood stands taller than a soft stem of the same thickness.
        assert!(tree > 1.5 * stands(Stuff::stem(0.0), 1.0, (crate::gravity::EARTH as f32), 1.0));
    }

    #[test]
    fn water_carries_what_stands_in_it() {
        let soft = Stuff::stem(0.0);
        let mut before = stands(soft, 0.02, (crate::gravity::EARTH as f32), 1.0);
        let dry = before;
        let mut out = 1.0f32;
        while out > 0.0 {
            out -= 0.05;
            let now = stands(soft, 0.02, (crate::gravity::EARTH as f32), out);
            assert!(now >= before, "less water, yet taller: {out}");
            before = now;
        }
        // Wholly in the water it stands several times as tall.
        assert!(before > 3.0 * dry, "{before} against {dry}");
    }
}
