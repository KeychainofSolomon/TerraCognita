//! Solid, or open? The one place that answers it.
//!
//! The world is made of several things: the ground, pieces of cliff with an
//! inside, caves. Whatever acts on all that it can touch, such as the wind,
//! must not have to know of them one by one. It asks here. Whoever builds
//! something new and solid adds it here, once, and it stands in the wind.

use crate::caves::Cave;
use crate::terrain::Planet;
use crate::walls::Hewn;
use glam::DVec3;
use std::sync::Arc;

/// All that is solid around a place.
#[derive(Clone)]
pub struct Solid {
    pub planet: Planet,
    pub pieces: Vec<Arc<Hewn>>,
    pub caves: Vec<Arc<Cave>>,
    pub rocks: Vec<crate::boulders::Loose>,
}

impl Solid {
    /// Metres that a place, given from the planet's centre, stands over the
    /// ground of the country there; below nought under it.
    pub fn over(&self, pos: DVec3) -> f64 {
        let far = pos.length();
        far - self.planet.radius - self.planet.height(pos / far, 2.0).value.max(0.0)
    }

    /// Metres from a place to what is solid, below nought within it. `over`
    /// is what [`Self::over`] says there: many places over one another
    /// share it.
    pub fn free(&self, pos: DVec3, over: f64) -> f64 {
        // A piece of cliff stands in the ground's place.
        let mut free = self
            .pieces
            .iter()
            .filter(|p| p.wall.cave.is_none())
            .find_map(|p| p.free(pos))
            .unwrap_or(over);
        // And what is hollow is open, whatever lies over it.
        for cave in &self.caves {
            if free < 3.0 && cave.near(pos) {
                free = free.max(cave.air(cave.local(pos)).free);
            }
        }
        // Loose rocks stand on it all.
        for rock in &self.rocks {
            free = free.min(rock.free(pos));
        }
        free
    }
}
