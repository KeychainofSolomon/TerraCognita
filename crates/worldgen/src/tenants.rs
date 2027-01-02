//! Who lives in what beasts built: the ants of a hill, the termites of a
//! mound, the mole under its heaps, the bees of a comb, the birds of a nest,
//! and the great bird in its lair.
//!
//! Where the homes are is said elsewhere (`homes.rs`, `walls/lair.rs`); here
//! they are only asked for, and peopled. So a home that is moved, or a new one
//! that is laid by those rules, has its tenants without anyone seeing to it.
//!
//! - **What is small** (`tenants/small.rs`) goes by formula: where each ant is
//!   follows from the moment alone, and nothing is kept from one to the next.
//!   It walks on the very hill that is drawn (`trunks::Standing::touch`).
//! - **Birds** (`tenants/birds.rs`) have a mind of a few states: one of a pair
//!   sits, the other stands by, goes out and comes home, and both leave when
//!   somebody comes too close. They fly on a way that is laid out clear of the
//!   ground before they leave, and how they hold their wings on it follows from
//!   its bends and its climbs (`beast/flier.rs`, `beast/wings.rs`).
//! - **The great bird** lives alone in its lair. While its egg lies there a male
//!   flies over the land about it (`tenants/patrol.rs`), and who has no business
//!   there is chased off (`tenants/rivals.rs`).
//! - **What goes on about them** they take notice of, each by a rule that can be
//!   asked from outside (`ants_out`, `bees_fly`, `goes_out`): night, cold, wind, rain
//!   that falls now, and a great bird in the air over a smaller one's nest. Which of
//!   it is wired and which is owed, `heeds.rs` tells.
//!
//! Their hours, and who is shy, come from the table of all that lives
//! (`lives/table.rs`). Nothing here is drawn; `app/src/tenants.rs` does that.

pub mod birds;
pub mod bodies;
mod patrol;
mod rivals;
pub mod small;

use crate::flora::{Home, KINDS, OPEN_GROUND, Plant, VARIANTS};
use crate::homes::Piece;
use crate::seed::mix;
use crate::terrain::Planet;
use glam::{DVec3, Quat, Vec3};

pub use birds::{Fowl, Nest, Shown, Wardrobe};
pub use small::{House, Member, Small};

/// The moment, and who is about.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    /// Seconds; and the hour of the day there, from 0 to 24.
    pub at: f64,
    pub hour: f64,
    /// Degrees that it is warmer now than over a whole year, by season and
    /// hour; and by the season alone.
    pub warmer: f64,
    pub season: f64,
    /// Years that have gone, told for the northern half: whole at the start of each
    /// spring.
    pub year: f64,
    /// Metres a second of wind; millimetres of rain that fall in an hour.
    pub wind: f64,
    pub rain: f64,
    /// The eye, from the planet's middle; and how fast it goes over the ground,
    /// if it is somebody on foot.
    pub eye: DVec3,
    pub walks: Option<f64>,
}

fn unit(x: u64) -> f64 {
    (mix(x) >> 11) as f64 / (1u64 << 53) as f64
}

/// The `k`-th lot of somebody, from 0 to 1.
fn lot(seed: u64, k: u64) -> f64 {
    unit(seed ^ mix(k.wrapping_add(1)))
}

fn smooth(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// East and north.
fn ways(up: DVec3) -> (DVec3, DVec3) {
    let mut east = up.cross(DVec3::Y);
    if east.length_squared() < 1.0e-4 {
        east = up.cross(DVec3::X);
    }
    let east = east.normalize();
    (east, up.cross(east))
}

/// Turned so that its front points one way and its back up another.
fn turned(ahead: Vec3, up: Vec3) -> Quat {
    let side = ahead.cross(up).normalize_or(Vec3::Z);
    let up = side.cross(ahead).normalize_or(Vec3::Y);
    Quat::from_mat3(&glam::Mat3::from_cols(up.cross(side), up, side)).normalize()
}

/// A piece as the plant that it is drawn as, standing on the origin.
fn drawn(home: Home, form: u8, tall: f32, turn: f32) -> Plant {
    let kind = KINDS.iter().position(|k| k.home == home).unwrap_or(0);
    Plant {
        offset: [0.0; 3],
        height: tall,
        turn,
        shape: (kind * VARIANTS + usize::from(form).min(VARIANTS - 1)) as u16,
        row: OPEN_GROUND,
        warmth: 0.0,
        rain: 0.0,
        tint: 0.0,
        clad: false,
        far: false,
        stone: [0; 4],
    }
}

fn foot(planet: &Planet, piece: &Piece) -> DVec3 {
    piece.to * (planet.radius + piece.high)
}

/// Degrees over the whole year at a place.
fn mean(planet: &Planet, at: DVec3) -> f64 {
    let high = at.length() - planet.radius;
    f64::from(planet.climate(at.normalize(), high as f32).warmth)
}

#[cfg(test)]
mod tests;
