//! The rock that stands out of the ground, from the camera's feet to the
//! horizon (`tc_worldgen::outcrops`): cut on threads beside the one that
//! draws, nearest first.
//!
//! It is kept by wide squares. What stands in those near by is cut one by
//! one, finely where one may come to touch it. All of a farther square is one
//! body, in cells the wider the farther off it is, so that a cell is always
//! about as large in the picture. A thing is there for as long as it is as
//! large as a dot of it. What a square showed stays until what follows is
//! ready.

use crate::cliffs::vertices;
use glam::DVec3;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use tc_coords::WorldPos;
use tc_render::{Gpu, PatchGround, PatchSlot, PlanetRenderer};
use tc_worldgen::outcrops::{Afar, COARSE, Cutting, FINE, Outcrop, Raised, Sort};
use tc_worldgen::{PatchId, Planet};

/// How far squares are shown in which way: up to how many metres, and in
/// cells how wide. In the first, everything is cut one by one.
const LOW: [(f64, f64); 4] = [(200.0, COARSE), (700.0, 1.0), (1800.0, 1.8), (5000.0, 3.2)];
const TALL: [(f64, f64); 4] = [
    (300.0, COARSE),
    (3000.0, 1.6),
    (9000.0, 3.0),
    (30_000.0, 5.0),
];
const SLOPE: [(f64, f64); 4] = [(150.0, COARSE), (700.0, 1.6), (2200.0, 3.0), (9000.0, 5.0)];
/// The share by which a square may pass such a border before it is cut anew:
/// or whoever walks to and fro on one would have it cut at every step.
const LAG: f64 = 0.15;
/// Metres within which one is made finely, and up to which it stays so.
const TOUCHED: f64 = 120.0;
const TOUCHED_KEPT: f64 = 170.0;
/// The share of its distance that a thing must be high to be a dot in the
/// picture.
const DOT: f64 = 0.0008;
/// Seconds that one look around may take, before it looks again from where
/// the camera is by then.
const LOOKS: f64 = 0.4;

/// A wide square, and what of it.
type Key = (PatchId, Sort);

enum Made {
    /// All that stands in a square, one by one.
    Near(Key, DVec3, Vec<Raised>),
    /// One of those anew, finer or coarser.
    Again(Raised),
    /// A whole square, and which of the ways above it is cut in.
    Afar(Key, DVec3, usize, Vec<Afar>),
}

enum Job {
    Near(Key, DVec3),
    Again(Arc<Outcrop>, f64),
    Afar(Key, DVec3, usize, Cutting),
}

struct Square {
    middle: DVec3,
    /// Which of the ways above it is shown in.
    way: usize,
    /// Those of a square that is one body.
    slots: Vec<PatchSlot>,
    /// Those of one near by, by name.
    each: HashMap<(PatchId, u8), (PatchSlot, Arc<Raised>)>,
}

/// Metres that one goes before it is looked around anew.
const STEP: f64 = 12.0;

#[derive(Default)]
pub struct Outcrops {
    squares: HashMap<Key, Square>,
    looking: Option<Receiver<Made>>,
    found: bool,
    /// Where the last look that found nothing more to make was.
    done_at: Option<DVec3>,
    /// Whether the camera is where none of it is seen: under the ground, or
    /// far above it.
    shut: bool,
}

fn ways(sort: Sort) -> &'static [(f64, f64); 4] {
    match sort {
        Sort::Low => &LOW,
        Sort::Slope => &SLOPE,
        Sort::Tall => &TALL,
    }
}

/// In which way a square so many metres off is shown, if at all.
fn way(sort: Sort, far: f64, now: Option<usize>) -> Option<usize> {
    let ways = ways(sort);
    if let Some(now) = now {
        let from = if now == 0 { 0.0 } else { ways[now - 1].0 };
        if far > from * (1.0 - LAG) && far < ways[now].0 * (1.0 + LAG) {
            return Some(now);
        }
    }
    ways.iter().position(|(to, _)| far < *to)
}

fn off(o: &Outcrop, camera: DVec3) -> f64 {
    (o.middle().distance(camera) - o.reach()).max(0.0)
}

/// What is known when a look around begins.
struct Look {
    planet: Planet,
    camera: DVec3,
    wind: DVec3,
    /// Metres between the points of the drawn ground, for each metre that it
    /// is away.
    grain: f64,
    known: HashMap<Key, usize>,
    /// Those near by, and whether they are fine.
    each: Vec<(Arc<Outcrop>, bool)>,
}

impl Look {
    /// What is to be made, nearest first.
    fn jobs(&self) -> Vec<Job> {
        let (planet, camera) = (&self.planet, self.camera);
        let mut jobs: Vec<(f64, Job)> = Vec::new();
        for sort in Sort::ALL {
            let reach = planet.wide_reach(sort);
            for id in planet.wide_squares(camera.normalize(), ways(sort)[3].0 + reach, sort) {
                let key = (id, sort);
                let to = id.direction(1, 1, 2);
                let ground = planet.height(to, 200.0).value.max(0.0);
                let middle = to * (planet.radius + ground);
                let far = (middle.distance(camera) - reach).max(0.0);
                let now = self.known.get(&key).copied();
                let Some(way) = way(sort, far, now).filter(|w| Some(*w) != now) else {
                    continue;
                };
                let job = if way == 0 {
                    Job::Near(key, middle)
                } else {
                    let cutting = Cutting {
                        cell: ways(sort)[way].1,
                        least: ways(sort)[way - 1].0 * DOT,
                        spacing: (far + 0.5 * reach) * self.grain,
                    };
                    Job::Afar(key, middle, way, cutting)
                };
                jobs.push((far, job));
            }
        }
        for (o, fine) in &self.each {
            let far = off(o, camera);
            if *fine && far > TOUCHED_KEPT {
                jobs.push((far, Job::Again(o.clone(), COARSE)));
            } else if !*fine && far < TOUCHED {
                jobs.push((far, Job::Again(o.clone(), FINE)));
            }
        }
        jobs.sort_by(|a, b| a.0.total_cmp(&b.0));
        jobs.into_iter().map(|j| j.1).collect()
    }

    fn make(&self, job: &Job) -> Made {
        let planet = &self.planet;
        match job {
            Job::Near(key, middle) => {
                let all = planet.outcrops_of(key.0, key.1);
                let made = all.iter().map(|o| planet.raise(o, COARSE, self.wind));
                Made::Near(*key, *middle, made.collect())
            }
            Job::Again(o, cell) => Made::Again(planet.raise(o, *cell, self.wind)),
            Job::Afar(key, middle, way, cutting) => {
                Made::Afar(*key, *middle, *way, planet.afar(key.0, key.1, *cutting))
            }
        }
    }
}

impl Square {
    fn clear(self, renderer: &mut PlanetRenderer) {
        let each = self.each.into_values().map(|(slot, _)| slot);
        for slot in self.slots.into_iter().chain(each) {
            renderer.remove_patch(slot);
        }
    }
}

fn put(
    gpu: &Gpu,
    renderer: &mut PlanetRenderer,
    center: DVec3,
    points: &[tc_worldgen::SurfacePoint],
    triangles: &[u16],
) -> PatchSlot {
    renderer.add_patch(
        gpu,
        PatchGround {
            center: WorldPos(center),
            vertices: &vertices(points),
            triangles: Some(triangles),
            open: None,
        },
        &[],
        &[],
        true,
    )
}

impl Outcrops {
    /// Forgets all, for another world.
    pub fn clear(&mut self, renderer: &mut PlanetRenderer) {
        for (_, square) in self.squares.drain() {
            square.clear(renderer);
        }
        *self = Self::default();
    }

    /// Takes what is finished, lets go what is far, and sets out to make the
    /// next. `open`: whether the camera is under the sky at all; `grain`:
    /// metres between the points of the drawn ground for each metre that it
    /// is away.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        gpu: &Gpu,
        renderer: &mut PlanetRenderer,
        planet: &Planet,
        wind: impl Fn(DVec3) -> DVec3,
        camera: DVec3,
        open: bool,
        grain: f64,
    ) {
        let high = camera.length() - planet.radius;
        self.shut = !open || high > 1.2 * TALL[3].0;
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
        for sort in Sort::ALL {
            let most = ways(sort)[3].0 * (1.0 + LAG) + planet.wide_reach(sort);
            let far = |k: &Key, s: &mut Square| k.1 == sort && s.middle.distance(camera) > most;
            for (_, square) in self.squares.extract_if(far) {
                square.clear(renderer);
            }
        }
        let moved = self.done_at.is_none_or(|at| at.distance(camera) > STEP);
        if self.looking.is_some() || !moved || self.shut {
            return;
        }
        let look = Look {
            planet: planet.clone(),
            camera,
            wind: wind(camera.normalize()),
            grain,
            known: self.squares.iter().map(|(k, s)| (*k, s.way)).collect(),
            each: self
                .squares
                .values()
                .flat_map(|s| s.each.values())
                .map(|(_, made)| (made.plan.clone(), made.fine))
                .collect(),
        };
        let (tell, hear) = channel();
        self.looking = Some(hear);
        self.found = false;
        std::thread::spawn(move || {
            let began = std::time::Instant::now();
            let jobs = look.jobs();
            let next = AtomicUsize::new(0);
            let tell = Mutex::new(tell);
            let work = || {
                while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let made = look.make(job);
                    // (Whoever asked may be gone.)
                    let gone = tell.lock().is_ok_and(|t| t.send(made).is_err());
                    if gone || began.elapsed().as_secs_f64() > LOOKS {
                        return;
                    }
                }
            };
            // A few of the processor's cores, never most of them.
            let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
            let hands = (cores / 4).clamp(1, 4).min(jobs.len());
            std::thread::scope(|s| {
                for _ in 1..hands {
                    s.spawn(work);
                }
                work();
            });
        });
    }

    fn stand(&mut self, gpu: &Gpu, renderer: &mut PlanetRenderer, made: Made) {
        let (key, square) = match made {
            Made::Near(key, middle, all) => {
                let each = all.into_iter().map(|made| {
                    let slot = put(gpu, renderer, made.center, &made.points, &made.triangles);
                    (made.plan.id, (slot, Arc::new(made)))
                });
                let square = Square {
                    middle,
                    way: 0,
                    slots: Vec::new(),
                    each: each.collect(),
                };
                (key, square)
            }
            Made::Afar(key, middle, way, all) => {
                let slots = all
                    .iter()
                    .map(|a| put(gpu, renderer, a.center, &a.points, &a.triangles));
                let square = Square {
                    middle,
                    way,
                    slots: slots.collect(),
                    each: HashMap::new(),
                };
                (key, square)
            }
            Made::Again(made) => {
                // (Its square may be gone by now.)
                let name = made.plan.id;
                let own = self
                    .squares
                    .values_mut()
                    .find_map(|s| s.each.get_mut(&name));
                if let Some(own) = own {
                    renderer.remove_patch(own.0);
                    let slot = put(gpu, renderer, made.center, &made.points, &made.triangles);
                    *own = (slot, Arc::new(made));
                }
                return;
            }
        };
        if let Some(old) = self.squares.insert(key, square) {
            old.clear(renderer);
        }
    }

    /// Whether all that is to stand around a place does, as finely as it is
    /// to.
    pub fn settled(&self, camera: DVec3) -> bool {
        self.shut
            || self.looking.is_none()
                && (self.done_at).is_some_and(|at| at.distance(camera) <= STEP)
    }

    /// What is to be drawn.
    pub fn slots(&self) -> impl Iterator<Item = PatchSlot> + '_ {
        let open = !self.shut;
        self.squares
            .values()
            .filter(move |_| open)
            .flat_map(|s| s.slots.iter().chain(s.each.values().map(|(slot, _)| slot)))
            .copied()
    }

    /// Those that reach within so many metres of a place, made finely. What
    /// is further off nobody touches.
    pub fn near(&self, pos: DVec3, reach: f64) -> impl Iterator<Item = &Arc<Raised>> {
        self.squares
            .values()
            .flat_map(|s| s.each.values())
            .map(|(_, made)| made)
            .filter(move |made| made.fine && off(&made.plan, pos) < reach)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The farther off, the coarser; none is cut anew for a step to and fro;
    /// and beyond the last border there is nothing.
    #[test]
    fn a_square_is_shown_by_how_far_it_is() {
        for sort in Sort::ALL {
            let mut last = Some(0);
            for far in 0..4000 {
                let far = f64::from(far) * 10.0;
                let own = way(sort, far, None);
                assert!(own.is_none() || own >= last, "coarser and never finer");
                last = own.or(last);
                if let Some(own) = own {
                    assert_eq!(way(sort, far * 0.95, Some(own)), Some(own));
                    assert_eq!(way(sort, far * 1.05, Some(own)), Some(own));
                }
            }
            assert_eq!(way(sort, ways(sort)[3].0 * 1.2, Some(3)), None);
        }
    }
}
