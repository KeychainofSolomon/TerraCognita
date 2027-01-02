//! Repeatable randomness.
//!
//! There is no random-number generator that hands out one number after another,
//! because its results would depend on who asks first. Numbers are looked up by
//! address instead.

/// Scrambles 64 bits (the SplitMix64 finaliser).
#[inline]
pub const fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// Parts of the generator. Each has its own independent randomness, so adding
/// one later does not disturb the others. Never renumber these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub enum Subsystem {
    Continents = 1,
    ContinentWarp = 2,
    MountainBelts = 3,
    Mountains = 4,
    Hills = 5,
    Ranges = 6,
    Rolling = 7,
    Roughness = 8,
    Waves = 9,
    Moon = 10,
    Weather = 11,
    Plates = 12,
    Flora = 13,
    /// The sun. Not used yet: the sun still borrows from the moon's, and
    /// changing that changes its look, which is for the astronomical line to do.
    Sun = 14,
    /// How the layers of rock lie.
    Rock = 15,
    /// What falls from the sky, and the great rocks of the belt it falls from.
    /// (First numbered 15 on its own branch; the layers of rock took 15 on
    /// the branch it was joined into on the same day, so it moved up.)
    Falls = 16,
    /// Where the world's gates stand.
    Gates = 17,
    /// Where rivers wind.
    Rivers = 18,
    /// What the wind lays down and takes.
    Sands = 19,
    /// What wears the land between rivers. See `erosion.rs`.
    Wash = 20,
    /// What the sea drowned. See `coasts.rs`.
    Coasts = 21,
    /// Folds in the rock and in the land. See `folds.rs`.
    Folds = 22,
    /// Fields of small volcanoes. See `cones.rs`.
    Cones = 23,
    /// Where dead wood lies. See `deadwood.rs`.
    Deadwood = 24,
    /// Where ponds stand. See `ponds.rs`.
    Ponds = 25,
    /// What beasts build. See `homes.rs`.
    Homes = 26,
    /// The lairs of the great bird. See `walls/lair.rs`.
    Lairs = 27,
    /// Where fire went through. See `burns.rs`.
    Burns = 28,
    /// Where beasts are born. (The numbers between are left to other lines.)
    Beasts = 40,
    /// Which stars a world has over it. See `heavens/stars.rs`.
    Stars = 41,
}

/// The seed for one part of one world.
pub const fn derive(world_seed: u64, subsystem: Subsystem, index: u64) -> u64 {
    const STEP: u64 = 0x9e37_79b9_7f4a_7c15;
    let a = mix(world_seed.wrapping_add(STEP));
    let b = mix(a ^ (subsystem as u64).wrapping_mul(STEP));
    mix(b.wrapping_add(index.wrapping_mul(STEP)))
}

const STEPS: [u64; 3] = [
    0x9e37_79b9_7f4a_7c15,
    0xc2b2_ae3d_27d4_eb4f,
    0x1656_67b1_9e37_79f9,
];

/// Address of a point on a whole-number grid. Pass it through [`mix`] for random bits.
#[inline]
pub const fn lattice(seed: u64, x: i64, y: i64, z: i64) -> u64 {
    seed.wrapping_add((x as u64).wrapping_mul(STEPS[0]))
        .wrapping_add((y as u64).wrapping_mul(STEPS[1]))
        .wrapping_add((z as u64).wrapping_mul(STEPS[2]))
}

/// What to add to an address for each corner of a grid cell, numbered in binary: z, y, x.
pub const CORNERS: [u64; 8] = {
    let mut out = [0; 8];
    let mut i = 0;
    while i < 8 {
        out[i] = lattice(0, (i & 1) as i64, (i >> 1 & 1) as i64, (i >> 2) as i64);
        i += 1;
    }
    out
};
