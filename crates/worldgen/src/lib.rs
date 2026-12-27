//! Generates the planet. Knows nothing about windows, cameras or drawing.
//!
//! Everything here is a pure function of the seed, the settings and a
//! location. Nothing depends on the order or the thread in which it runs.

pub mod airs;
pub mod almanac;
pub mod atlas;
pub mod bark;
pub mod beast;
pub mod biome;
pub mod built;
pub mod caves;
pub mod colony;
pub mod crags;
pub mod cube;
pub mod descent;
pub mod drainage;
pub mod falls;
pub mod fare;
pub mod field;
pub mod flora;
pub mod flowing;
pub mod flows;
pub mod fresh;
pub mod gate;
pub mod glimmer;
pub mod gravity;
pub mod ground;
pub mod heavens;
pub mod hewn;
pub(crate) mod hollows;
pub mod leaf;
pub mod lingers;
pub mod liquid;
pub mod moonland;
pub mod noise;
pub mod patch;
pub mod pattern;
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
pub mod steady;
pub mod strand;
pub mod terrain;
pub mod vapour;
pub mod tongue;
pub mod volcano;
pub mod walls;
pub mod waves;
pub mod weather;
pub mod within;

pub use cube::{Edge, Face, PatchId};
pub use patch::{PATCH_CELLS, PatchData, SurfacePoint};
pub use terrain::Planet;

/// Changes whenever the same seed would give a different world.
pub const GENERATOR_VERSION: u32 = 12;
