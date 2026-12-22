//! The planet as the application sees it: being generated, drawn and visited.

use crate::camera::{Camera, Place};
use glam::DVec3;
use rayon::prelude::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use tc_coords::{LocalFrame, WorldPos};
use tc_render::{Gpu, PatchVertex, PlanetRenderer, wgpu};
use tc_worldgen::{PATCH_CELLS, PatchData, PatchId, Planet};

/// Patches handed to the graphics card per frame, to keep frames even.
const UPLOADS_PER_FRAME: usize = 48;
/// The ground is still coarse, so stay clear of it. Goes away with adaptive detail.
const LOWEST_FLIGHT: f64 = 5_000.0;

struct ReadyPatch {
    center: WorldPos,
    vertices: Vec<PatchVertex>,
}

fn prepare(planet: &Planet, id: PatchId) -> ReadyPatch {
    let p = PatchData::generate(planet, id);
    let vertices = p
        .points
        .iter()
        .map(|v| PatchVertex::new(v.offset, v.normal, v.height))
        .collect();
    ReadyPatch {
        center: WorldPos(p.center),
        vertices,
    }
}

/// Generation running in the background. Dropping it stops the work.
struct Generation {
    ready: Receiver<ReadyPatch>,
    cancel: Arc<AtomicBool>,
}

impl Generation {
    fn start(planet: Planet, level: u8, nearest_to: DVec3) -> Self {
        let mut ids: Vec<PatchId> = PatchId::all(level).collect();
        // What the camera faces comes first. This changes the order, never the result.
        ids.sort_by(|a, b| {
            let facing = |id: &PatchId| id.direction(1, 1, 2).dot(nearest_to);
            facing(b).total_cmp(&facing(a))
        });
        let (send, ready) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        for id in ids {
            let (send, cancel) = (send.clone(), cancel.clone());
            rayon::spawn_fifo(move || {
                if !cancel.load(Ordering::Relaxed) {
                    // The receiver is gone if the world was replaced; nothing to do then.
                    let _ = send.send(prepare(&planet, id));
                }
            });
        }
        Self { ready, cancel }
    }
}

impl Drop for Generation {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

pub struct Viewpoint {
    pub name: &'static str,
    pub camera: Camera,
}

pub struct PlanetWorld {
    pub planet: Planet,
    pub sun: DVec3,
    pub renderer: PlanetRenderer,
    pub viewpoints: Vec<Viewpoint>,
    level: u8,
    generation: Option<Generation>,
}

impl PlanetWorld {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat, planet: Planet, level: u8) -> Self {
        let mut world = Self {
            planet,
            sun: DVec3::new(0.62, 0.24, 0.75).normalize(),
            renderer: PlanetRenderer::new(gpu, format, &PatchData::triangles()),
            viewpoints: Vec::new(),
            level,
            generation: None,
        };
        world.viewpoints = world.find_viewpoints();
        world
    }

    pub fn patches_wanted(&self) -> usize {
        6 << (2 * self.level)
    }

    /// Distance between ground points, in metres.
    pub fn spacing(&self) -> f64 {
        PatchId::spacing(self.level, PATCH_CELLS) * self.planet.radius
    }

    /// Replaces the world by the one belonging to another seed.
    pub fn regenerate(&mut self, seed: u64, camera: &Camera) {
        self.planet.seed = seed;
        self.viewpoints = self.find_viewpoints();
        self.renderer.clear();
        self.generate_in_background(camera);
    }

    pub fn generate_in_background(&mut self, camera: &Camera) {
        self.generation = Some(Generation::start(self.planet, self.level, camera.pos.0));
    }

    /// Generates everything before returning.
    pub fn generate_now(&mut self, gpu: &Gpu) {
        let ids: Vec<PatchId> = PatchId::all(self.level).collect();
        let ready: Vec<ReadyPatch> = ids
            .par_iter()
            .map(|id| prepare(&self.planet, *id))
            .collect();
        for p in ready {
            self.renderer.add_patch(gpu, p.center, &p.vertices);
        }
    }

    /// Collects finished patches. Call once per frame.
    pub fn collect(&mut self, gpu: &Gpu) {
        if let Some(g) = &self.generation {
            for p in g.ready.try_iter().take(UPLOADS_PER_FRAME) {
                self.renderer.add_patch(gpu, p.center, &p.vertices);
            }
            if self.renderer.patch_count() == self.patches_wanted() {
                self.generation = None;
            }
        }
    }

    /// Which way is up at a position, and how high it is above the ground.
    pub fn place(&self, pos: WorldPos) -> Place {
        let up = pos.0.normalize();
        let ground = self.planet.height(up, self.spacing()).value.max(0.0);
        Place {
            up,
            height: pos.0.length() - self.planet.radius - ground,
            floor: LOWEST_FLIGHT,
        }
    }

    fn find_viewpoints(&self) -> Vec<Viewpoint> {
        let at = |direction: DVec3, height: f64, yaw: f64, pitch: f64| {
            let frame = LocalFrame::on_sphere(direction, self.planet.radius);
            Camera::new(&frame, frame.at(0.0, 0.0, height), yaw, pitch, height * 0.4)
        };
        let r = self.planet.radius;
        let globe = DVec3::new(0.05, 0.30, 0.95);
        let night = DVec3::new(-0.80, 0.18, 0.62);
        let peaks = self.find_mountains();
        // Stand back from the mountains, away from the sun, so that they are lit from the side.
        let frame = LocalFrame::on_sphere(peaks, r);
        let back = |degrees: f64, height: f64, pitch: f64| {
            let from = (peaks - frame.north * degrees.to_radians()).normalize();
            at(from, height, 0.0, pitch)
        };
        vec![
            Viewpoint {
                name: "Globe",
                camera: at(globe, r * 1.45, 0.0, -90.0),
            },
            Viewpoint {
                name: "Edge of night",
                camera: at(night, r * 1.0, 25.0, -90.0),
            },
            Viewpoint {
                name: "Mountains",
                camera: back(8.0, 700.0e3, -44.0),
            },
            Viewpoint {
                name: "Horizon",
                camera: back(5.0, 160.0e3, -16.0),
            },
        ]
    }

    /// The most mountainous place in daylight, among a few thousand candidates.
    fn find_mountains(&self) -> DVec3 {
        let score = |d: DVec3| {
            let frame = LocalFrame::on_sphere(d, 1.0);
            let around = [frame.north, frame.east, -frame.north, -frame.east];
            let near: f64 = around
                .iter()
                .map(|a| {
                    self.planet
                        .height((d + *a * 0.03).normalize(), 40_000.0)
                        .value
                        .max(-500.0)
                })
                .sum();
            near + self.planet.height(d, 40_000.0).value
        };
        (0..3000)
            .map(|i| {
                let y = 1.0 - (2.0 * f64::from(i) + 1.0) / 3000.0;
                let r = (1.0 - y * y).sqrt();
                let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
                DVec3::new(r * c, y, r * s)
            })
            .filter(|d| (0.25..0.75).contains(&d.dot(self.sun)) && d.y.abs() < 0.75)
            .map(|d| (score(d), d))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(DVec3::Z, |(_, d)| d)
    }
}

/// Leaves one processor core free, so that the window stays responsive.
pub fn start_workers() {
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    let result = rayon::ThreadPoolBuilder::new()
        .num_threads((cores - 1).max(1))
        .thread_name(|i| format!("worldgen {i}"))
        .build_global();
    if let Err(e) = result {
        tracing::warn!("worker threads: {e}");
    }
}
