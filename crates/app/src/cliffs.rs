//! The pieces of cliff with an inside (`tc_worldgen::walls`) around the
//! camera: made on a thread beside the one that draws, nearest first, and let
//! go when they are far behind.

use glam::DVec3;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_coords::WorldPos;
use tc_render::{Gpu, GroundPoint, PatchGround, PatchSlot, PatchVertex, PlanetRenderer};
use tc_worldgen::walls::Hewn;
use tc_worldgen::{PatchId, Planet};

/// Metres within which they are made, and beyond which they are let go.
const MADE_WITHIN: f64 = 2500.0;
const KEPT_WITHIN: f64 = 4000.0;

/// Metres up from which none are made: they would be specks.
const MADE_BELOW: f64 = 6000.0;

/// What a look around gave: the nearest piece that was missing, if any.
type Found = Option<Hewn>;

#[derive(Default)]
pub struct Cliffs {
    standing: HashMap<PatchId, (PatchSlot, Arc<Hewn>)>,
    /// Ground that is to be left open where pieces stand: which patch, and
    /// which pieces it needs before it is.
    open: HashMap<PatchId, (PatchSlot, Vec<PatchId>)>,
    /// The look around that is under way.
    looking: Option<Receiver<Found>>,
    /// Where the last look that found nothing more to make was, from the
    /// planet's centre.
    done_at: Option<DVec3>,
}

impl Cliffs {
    /// Forgets all, for another world. What was drawn is taken away.
    pub fn clear(&mut self, renderer: &mut PlanetRenderer) {
        for (_, (slot, _)) in self.standing.drain() {
            renderer.remove_patch(slot);
        }
        *self = Self::default();
    }

    /// A patch of ground has come. `walls` stand on it.
    pub fn ground_came(&mut self, id: PatchId, slot: PatchSlot, walls: Option<&Vec<PatchId>>) {
        match walls {
            Some(walls) => self.open.insert(id, (slot, walls.clone())),
            None => self.open.remove(&id),
        };
    }

    pub fn ground_went(&mut self, id: PatchId) {
        self.open.remove(&id);
    }

    /// Takes what is finished, lets go what is far, and sets out to make the
    /// next. `wind` tells which wind blows most at a place.
    pub fn update(
        &mut self,
        gpu: &Gpu,
        renderer: &mut PlanetRenderer,
        planet: &Planet,
        wind: impl Fn(DVec3) -> DVec3,
        camera: DVec3,
    ) {
        if let Some(looking) = &self.looking {
            match looking.try_recv() {
                Ok(Some(made)) => {
                    self.looking = None;
                    self.stand(gpu, renderer, made);
                }
                Ok(None) => {
                    self.looking = None;
                    self.done_at = Some(camera);
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    // It failed at this one place: not again and again.
                    self.looking = None;
                    self.done_at = Some(camera);
                }
            }
        }
        self.standing.retain(|_, (slot, made)| {
            let near = made.center.distance(camera) < KEPT_WITHIN;
            if !near {
                renderer.remove_patch(*slot);
            }
            near
        });
        for (slot, walls) in self.open.values() {
            let all = walls.iter().all(|w| self.standing.contains_key(w));
            renderer.set_open(*slot, all);
        }
        let high = camera.length() - planet.radius;
        let moved = self.done_at.is_none_or(|at| at.distance(camera) > 150.0);
        if self.looking.is_none() && moved && high < MADE_BELOW {
            let known: Vec<PatchId> = self.standing.keys().copied().collect();
            let (planet, blows) = (planet.clone(), wind(camera.normalize()));
            let (tell, hear) = channel();
            self.looking = Some(hear);
            std::thread::spawn(move || {
                let missing = planet
                    .walls_near(camera.normalize(), MADE_WITHIN)
                    .into_iter()
                    .filter(|w| !known.contains(&w.id))
                    .min_by(|a, b| {
                        let far = |w: &tc_worldgen::walls::Wall| w.middle().distance(camera);
                        far(a).total_cmp(&far(b))
                    });
                // Whoever asked may be gone; then nobody listens.
                let _ = tell.send(missing.map(|w| planet.hew(&w, blows)));
            });
        }
    }

    /// Whether every piece within so many metres stands.
    pub fn settled(&self, planet: &Planet, camera: DVec3, within: f64) -> bool {
        if camera.length() - planet.radius >= MADE_BELOW {
            return true;
        }
        planet
            .walls_near(camera.normalize(), within)
            .iter()
            .all(|w| self.standing.contains_key(&w.id))
            || self.looking.is_none() && self.done_at.is_some_and(|at| at.distance(camera) < 150.0)
    }

    fn stand(&mut self, gpu: &Gpu, renderer: &mut PlanetRenderer, made: Hewn) {
        let vertices: Vec<PatchVertex> = made
            .points
            .iter()
            .map(|v| {
                PatchVertex::from(GroundPoint {
                    offset: v.offset,
                    normal: v.normal,
                    height: v.height,
                    parent_offset: v.parent_offset,
                    parent_normal: v.parent_normal,
                    parent_height: v.parent_height,
                    climate: v.climate,
                    river: v.river,
                    mud: v.mud,
                    blown: v.blown,
                })
            })
            .collect();
        let slot = renderer.add_patch(
            gpu,
            PatchGround {
                center: WorldPos(made.center),
                vertices: &vertices,
                triangles: Some(&made.triangles),
                open: None,
            },
            &[],
            &[],
            false,
        );
        if let Some((old, _)) = self.standing.insert(made.wall.id, (slot, Arc::new(made))) {
            renderer.remove_patch(old);
        }
    }

    /// What is to be drawn.
    pub fn slots(&self) -> impl Iterator<Item = PatchSlot> + '_ {
        self.standing.values().map(|(slot, _)| *slot)
    }

    pub fn count(&self) -> usize {
        self.standing.len()
    }

    /// The piece that takes the ground's place at a position.
    pub fn at(&self, pos: DVec3) -> Option<&Hewn> {
        self.standing
            .values()
            .map(|(_, made)| &**made)
            .find(|made| made.wall.holds(pos))
    }
}
