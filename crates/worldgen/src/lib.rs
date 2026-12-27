//! Generates the planet. Knows nothing about windows, cameras or drawing.
//!
//! Everything here is a pure function of the seed, the settings and a
//! location. Nothing depends on the order or the thread in which it runs.

pub mod atlas;
pub mod bark;
pub mod beast;
pub mod biome;
pub mod colony;
pub mod cube;
pub mod descent;
pub mod drainage;
pub mod fare;
pub mod field;
pub mod flora;
pub mod glimmer;
pub mod gravity;
pub mod ground;
pub mod heavens;
pub mod leaf;
pub mod liquid;
pub mod moonland;
pub mod noise;
pub mod patch;
pub mod pattern;
pub mod plates;
pub mod sea;
pub mod seed;
pub mod strand;
pub mod terrain;
pub mod vapour;
pub mod waves;
pub mod weather;

pub use cube::{Edge, Face, PatchId};
pub use patch::{PATCH_CELLS, PatchData, SurfacePoint};
pub use terrain::Planet;

/// Changes whenever the same seed would give a different world.
pub const GENERATOR_VERSION: u32 = 6;
