//! Generates the planet. Knows nothing about windows, cameras or drawing.
//!
//! Everything here is a pure function of the seed, the settings and a
//! location. Nothing depends on the order or the thread in which it runs.

pub mod airs;
pub mod almanac;
pub mod aquifer;
pub mod atlas;
pub mod bark;
pub mod beast;
pub mod beneath;
pub mod biome;
pub mod boulders;
pub mod built;
pub mod caves;
pub mod cavewater;
pub mod chamber;
pub mod colony;
pub mod congruence;
pub mod countries;
pub mod crags;
pub mod cube;
pub mod delve;
pub mod descent;
pub mod dice;
pub mod drainage;
pub mod erosion;
pub mod fairy;
pub mod falls;
pub mod fare;
pub mod field;
pub mod flora;
pub mod flowing;
pub mod flows;
pub mod fresh;
pub mod frost;
pub mod fruit;
pub mod gate;
pub mod glimmer;
pub mod gravity;
pub mod ground;
pub mod heavens;
pub mod hewn;
pub mod hollows;
pub mod laws;
pub mod leaf;
pub mod lingers;
pub mod liquid;
pub mod lives;
pub mod moonland;
pub mod noise;
pub(crate) mod oases;
pub mod patch;
pub mod pattern;
mod physics;
pub mod pieces;
pub mod plates;
pub mod reckoning;
pub mod rivers;
pub mod rock;
pub mod rubble;
pub mod running;
pub mod sands;
pub mod scratches;
pub mod sea;
pub mod seed;
pub mod solid;
pub mod sound;
pub mod steady;
pub mod stopwatch;
pub mod strand;
pub mod terrain;
pub mod tongue;
pub mod trunks;
pub mod vapour;
pub mod volcano;
pub mod walls;
pub mod warmth;
pub mod waves;
pub mod weather;
pub mod within;

pub use cube::{Edge, Face, PatchId};
pub use patch::{PATCH_CELLS, PatchData, SurfacePoint};
pub use terrain::Planet;

/// Changes whenever the same seed would give a different world.
pub const GENERATOR_VERSION: u32 = 17;
