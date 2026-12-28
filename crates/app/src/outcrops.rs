//! The rock that stands out of the ground around the camera
//! (`tc_worldgen::outcrops`): cut on a thread beside the one that draws,
//! nearest first; roughly where it is seen from afar, and finely where one
//! may come to touch it.

use crate::cliffs::vertices;
use glam::DVec3;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_coords::WorldPos;
use tc_render::{Gpu, PatchGround, PatchSlot, PlanetRenderer};
use tc_worldgen::outcrops::{Outcrop, Raised};
use tc_worldgen::{PatchId, Planet};

/// Metres within which they stand at all, and beyond which they are let go.
const SEEN: f64 = 700.0;
const KEPT: f64 = 850.0;
/// The same for the great ones, which stand out from afar.
const TALL_SEEN: f64 = 4000.0;
const TALL_KEPT: f64 = 4600.0;
/// Metres within which they are made finely, and up to which they stay so.
const FINE: f64 = 120.0;
const FINE_KEPT: f64 = 170.0;
/// Metres over the ground from which none are made.
const LOW: f64 = 900.0;
/// Seconds that one look around may take, before it looks again from where
/// the camera is by then.
const LOOKS: f64 = 0.4;

type Name = (PatchId, u8);

#[derive(Default)]
pub struct Outcrops {
    standing: HashMap<Name, (PatchSlot, Arc<Raised>)>,
    looking: Option<Receiver<Raised>>,
    found: bool,
    /// Where the last look that found nothing more to make was.
    done_at: Option<DVec3>,
}

fn off(o: &Outcrop, camera: DVec3) -> f64 {
    (o.middle().distance(camera) - o.reach()).max(0.0)
}

impl Outcrops {
    /// Forgets all, for another world.
    pub fn clear(&mut self, renderer: &mut PlanetRenderer) {
        for (_, (slot, _)) in self.standing.drain() {
            renderer.remove_patch(slot);
        }
        *self = Self::default();
    }

    /// Takes what is finished, lets go what is far, and sets out to make the
    /// next. `high`: metres that the camera is over the ground.
    pub fn update(
        &mut self,
        gpu: &Gpu,
        renderer: &mut PlanetRenderer,
        planet: &Planet,
        wind: impl Fn(DVec3) -> DVec3,
        camera: DVec3,
        high: f64,
    ) {
        while let Some(looking) = &self.looking {
            match looking.try_recv() {
                Ok(made) => {
                    self.found = true;
                    self.stand(gpu, renderer, made);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.looking = None;
                    if !self.found {
                        self.done_at = Some(camera);
                    }
                }
            }
        }
        self.standing.retain(|_, (slot, made)| {
            let kept = if made.plan.tall.is_some() {
                TALL_KEPT
            } else {
                KEPT
            };
            let near = off(&made.plan, camera) < kept && high < 2.0 * LOW;
            if !near {
                renderer.remove_patch(*slot);
            }
            near
        });
        let moved = self.done_at.is_none_or(|at| at.distance(camera) > 12.0);
        if self.looking.is_some() || !moved || high > LOW {
            return;
        }
        let known: HashMap<Name, bool> = self
            .standing
            .iter()
            .map(|(name, (_, made))| (*name, made.fine))
            .collect();
        let (planet, blows) = (planet.clone(), wind(camera.normalize()));
        let (tell, hear) = channel();
        self.looking = Some(hear);
        self.found = false;
        std::thread::spawn(move || {
            let began = std::time::Instant::now();
            let tall = planet.tall_near(camera.normalize(), TALL_SEEN);
            let mut all: Vec<(f64, bool, Arc<Outcrop>)> = planet
                .outcrops_near(camera.normalize(), SEEN)
                .into_iter()
                .map(|o| (SEEN, o))
                .chain(tall.into_iter().map(|o| (TALL_SEEN, o)))
                .filter_map(|(seen, o)| {
                    let far = off(&o, camera);
                    let fine = match known.get(&o.id) {
                        Some(true) if far < FINE_KEPT => return None,
                        Some(false) if far > FINE => return None,
                        _ => far < FINE,
                    };
                    (far < seen).then_some((far, fine, o))
                })
                .collect();
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, fine, plan) in all {
                // (Whoever asked may be gone.)
                if tell.send(planet.raise(&plan, fine, blows)).is_err()
                    || began.elapsed().as_secs_f64() > LOOKS
                {
                    return;
                }
            }
        });
    }

    fn stand(&mut self, gpu: &Gpu, renderer: &mut PlanetRenderer, made: Raised) {
        let slot = renderer.add_patch(
            gpu,
            PatchGround {
                center: WorldPos(made.center),
                vertices: &vertices(&made.points),
                triangles: Some(&made.triangles),
                open: None,
            },
            &[],
            &[],
            true,
        );
        let name = made.plan.id;
        if let Some((old, _)) = self.standing.insert(name, (slot, Arc::new(made))) {
            renderer.remove_patch(old);
        }
    }

    /// Whether all that is to stand around a place does, as finely as it is
    /// to.
    pub fn settled(&self, camera: DVec3, high: f64) -> bool {
        high > LOW || self.looking.is_none() && self.done_at.is_some_and(|at| at == camera)
    }

    /// What is to be drawn.
    pub fn slots(&self) -> impl Iterator<Item = PatchSlot> + '_ {
        self.standing.values().map(|(slot, _)| *slot)
    }

    /// Those that reach within so many metres of a place, made finely. What
    /// is further off nobody touches.
    pub fn near(&self, pos: DVec3, reach: f64) -> impl Iterator<Item = &Arc<Raised>> {
        self.standing
            .values()
            .map(|(_, made)| made)
            .filter(move |made| made.fine && off(&made.plan, pos) < reach)
    }

    pub fn count(&self) -> usize {
        self.standing.len()
    }
}
