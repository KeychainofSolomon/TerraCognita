//! The planet as the application sees it: being generated, drawn and visited.

use crate::camera::{Camera, EYE_HEIGHT, Place};
use crate::config::Terrain;
use glam::DVec3;
use std::collections::HashMap;
use tc_coords::{LocalFrame, WorldPos};
use tc_render::{DrawPatch, Gpu, GroundPoint, PatchSlot, PatchVertex, PlanetRenderer, wgpu};
use tc_streaming::{Plan, Settings, Streamer};
use tc_worldgen::{PATCH_CELLS, PatchData, PatchId, Planet};

/// Patches handed to the graphics card per frame, to keep frames even.
const UPLOADS_PER_FRAME: usize = 24;
/// Finest ground: a point about every 60 cm on an Earth-sized planet.
const FINEST_SPACING: f64 = 0.7;

pub struct Viewpoint {
    pub name: &'static str,
    pub camera: Camera,
}

pub struct PlanetWorld {
    pub planet: Planet,
    pub sun: DVec3,
    pub renderer: PlanetRenderer,
    pub viewpoints: Vec<Viewpoint>,
    /// A low spot before mountains, and the direction towards them in degrees.
    pub valley: (DVec3, f64),
    settings: Settings,
    streamer: Streamer,
    slots: HashMap<PatchId, PatchSlot>,
    plan: Plan,
}

/// Chooses how fine and how much ground to keep.
pub fn streaming_settings(planet: &Planet, terrain: &Terrain) -> Settings {
    let max_level = (0..PatchId::MAX_LEVEL)
        .find(|l| PatchId::spacing(*l, PATCH_CELLS) * planet.radius <= FINEST_SPACING)
        .unwrap_or(PatchId::MAX_LEVEL);
    let side = PATCH_CELLS as usize + 1;
    let patch_bytes = (side * side + 4 * side) * size_of::<PatchVertex>();
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    Settings {
        max_level,
        quality: terrain.quality,
        max_patches: (terrain.memory_mb as usize) * 1024 * 1024 / patch_bytes,
        // One core stays free, so that the window remains responsive.
        workers: (cores - 1).max(1),
    }
}

impl PlanetWorld {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat, planet: Planet, settings: Settings) -> Self {
        let mut world = Self {
            planet,
            sun: DVec3::new(0.62, 0.24, 0.75).normalize(),
            renderer: PlanetRenderer::new(gpu, format, &PatchData::triangles()),
            viewpoints: Vec::new(),
            valley: (DVec3::Z, 0.0),
            settings,
            streamer: Streamer::new(planet, settings),
            slots: HashMap::new(),
            plan: Plan::default(),
        };
        world.find_places();
        world
    }

    /// Replaces the world by the one belonging to another seed.
    pub fn regenerate(&mut self, seed: u64) {
        self.planet.seed = seed;
        self.streamer = Streamer::new(self.planet, self.settings);
        for (_, slot) in self.slots.drain() {
            self.renderer.remove_patch(slot);
        }
        self.plan = Plan::default();
        self.find_places();
    }

    /// Collects finished ground, drops forgotten ground and decides what to
    /// draw. Call once per frame. `now` is a clock in seconds.
    pub fn update(&mut self, gpu: &Gpu, camera: WorldPos, now: f64) {
        self.update_with(gpu, camera, now, UPLOADS_PER_FRAME);
    }

    fn update_with(&mut self, gpu: &Gpu, camera: WorldPos, now: f64, uploads: usize) {
        for p in self.streamer.take_finished(uploads) {
            let vertices: Vec<PatchVertex> = p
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
                    })
                })
                .collect();
            let slot = self.renderer.add_patch(gpu, WorldPos(p.center), &vertices);
            self.slots.insert(p.id, slot);
        }
        self.plan = self.streamer.plan(camera, now);
        for id in &self.plan.forget {
            if let Some(slot) = self.slots.remove(id) {
                self.renderer.remove_patch(slot);
            }
        }
    }

    /// Waits until everything for this camera position is ready.
    pub fn settle(&mut self, gpu: &Gpu, camera: WorldPos) {
        loop {
            self.update_with(gpu, camera, 0.0, usize::MAX);
            if self.plan.missing == 0 && self.plan.late == 0 {
                // Once more, with a later clock, so that nothing is still fading in.
                self.update_with(gpu, camera, 1.0e6, usize::MAX);
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    pub fn draw_list(&self) -> Vec<DrawPatch> {
        self.plan
            .draw
            .iter()
            .filter_map(|s| {
                let slot = *self.slots.get(&s.id)?;
                // Whole faces have no parent to blend into.
                let morph = s.morph.map(|m| m.min(1.0e30) as f32);
                let morph = if morph[1] > morph[0] {
                    morph
                } else {
                    [1.0e30, 2.0e30]
                };
                Some(DrawPatch {
                    slot,
                    morph,
                    fade: s.fade as f32,
                })
            })
            .collect()
    }

    pub fn patches_kept(&self) -> usize {
        self.streamer.patch_count()
    }

    /// Places where visible detail is not ready yet.
    pub fn late(&self) -> usize {
        self.plan.late
    }

    pub fn patches_missing(&self) -> usize {
        self.plan.missing
    }

    /// Distance between ground points right below a position, in metres.
    pub fn spacing_below(&self, pos: WorldPos) -> Option<f64> {
        let level = self.streamer.level_at(pos.0.normalize())?;
        Some(PatchId::spacing(level, PATCH_CELLS) * self.planet.radius)
    }

    fn finest(&self) -> f64 {
        PatchId::spacing(self.settings.max_level, PATCH_CELLS) * self.planet.radius
    }

    /// Which way is up at a position, and how high it is above the ground.
    ///
    /// This is the true ground, whatever detail happens to be on screen.
    pub fn place(&self, pos: WorldPos) -> Place {
        let up = pos.0.normalize();
        let ground = self.height(up, self.finest()).max(0.0);
        Place {
            up,
            height: pos.0.length() - self.planet.radius - ground,
            floor: EYE_HEIGHT,
        }
    }

    /// Where to look from. The same as `pos`, except while only coarse ground
    /// is ready that would cover the camera: then just above that.
    pub fn eye(&self, pos: WorldPos) -> WorldPos {
        let up = pos.0.normalize();
        match self.spacing_below(pos) {
            Some(shown) if shown > self.finest() * 1.5 => {
                let ground = self.height(up, shown).max(0.0) + shown * 0.05 + EYE_HEIGHT;
                pos.offset(up * (self.planet.radius + ground - pos.0.length()).max(0.0))
            }
            _ => pos,
        }
    }

    fn height(&self, direction: DVec3, spacing: f64) -> f64 {
        self.planet.height(direction, spacing).value
    }

    /// Ground above sea level in a direction from the centre, in full detail.
    pub fn true_height(&self, direction: DVec3) -> f64 {
        self.height(direction, self.finest()).max(0.0)
    }

    fn find_places(&mut self) {
        let peaks = self.find_mountains();
        self.valley = self.find_valley(peaks);
        self.viewpoints = self.list_viewpoints(peaks);
    }

    fn list_viewpoints(&self, peaks: DVec3) -> Vec<Viewpoint> {
        let r = self.planet.radius;
        // `height` is measured from the ground.
        let at = |direction: DVec3, height: f64, yaw: f64, pitch: f64, speed: f64| {
            let frame = LocalFrame::on_sphere(direction, r);
            let ground = self.height(direction.normalize(), FINEST_SPACING).max(0.0);
            Camera::new(
                &frame,
                frame.at(0.0, 0.0, ground + height),
                yaw,
                pitch,
                speed,
            )
        };
        let frame = LocalFrame::on_sphere(peaks, r);
        let south = |metres: f64| (peaks - frame.north * (metres / r)).normalize();
        let (foot, yaw) = self.valley;
        vec![
            Viewpoint {
                name: "Globe",
                camera: at(DVec3::new(0.05, 0.30, 0.95), r * 1.45, 0.0, -90.0, r * 0.6),
            },
            Viewpoint {
                name: "Edge of night",
                camera: at(DVec3::new(-0.80, 0.18, 0.62), r, 25.0, -90.0, r * 0.4),
            },
            Viewpoint {
                name: "Mountains",
                camera: at(south(890.0e3), 700.0e3, 0.0, -44.0, 280.0e3),
            },
            Viewpoint {
                name: "Airliner",
                camera: at(south(60.0e3), 11.0e3, 0.0, -14.0, 2.0e3),
            },
            Viewpoint {
                name: "Ground",
                camera: at(foot, EYE_HEIGHT, yaw, 4.0, 5.0),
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
                    self.height((d + *a * 0.03).normalize(), 40_000.0)
                        .max(-500.0)
                })
                .sum();
            near + self.height(d, 40_000.0)
        };
        (0..3000)
            .map(|i| {
                let y = 1.0 - (2.0 * f64::from(i) + 1.0) / 3000.0;
                let r = (1.0 - y * y).sqrt();
                let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
                DVec3::new(r * c, y, r * s)
            })
            .filter(|d| (0.25..0.75).contains(&d.dot(self.sun)) && d.y.abs() < 0.55)
            .map(|d| (score(d), d))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(DVec3::Z, |(_, d)| d)
    }

    /// A low spot near some mountains, and the direction of the highest view from it.
    fn find_valley(&self, near: DVec3) -> (DVec3, f64) {
        let r = self.planet.radius;
        let frame = LocalFrame::on_sphere(near, r);
        let mut best = (f64::MIN, near, 0.0);
        for i in 0..900 {
            let (row, column) = (f64::from(i / 30) - 14.5, f64::from(i % 30) - 14.5);
            let spot =
                (near + (frame.east * column + frame.north * row) * (26.0e3 / r)).normalize();
            let here = self.height(spot, 300.0);
            // Green lowland rather than snow.
            if !(15.0..1600.0).contains(&here) {
                continue;
            }
            let local = LocalFrame::on_sphere(spot, r);
            for k in 0..12 {
                let yaw = f64::from(k) * 30.0;
                let (s, c) = yaw.to_radians().sin_cos();
                let ahead =
                    |m: f64| (spot + (local.north * c + local.east * s) * (m / r)).normalize();
                // Tall things in front, and nothing right before one's nose.
                let steepest = [4.0e3, 6.0e3, 9.0e3, 13.0e3]
                    .iter()
                    .map(|m| (self.height(ahead(*m), 300.0) - here) / m)
                    .fold(f64::MIN, f64::max);
                let close = [300.0, 1000.0, 2000.0]
                    .iter()
                    .map(|m| (self.height(ahead(*m), 100.0) - here) / m)
                    .fold(0.0, f64::max);
                let score = steepest - 1.5 * close - here / 40_000.0;
                if score > best.0 {
                    best = (score, spot, yaw);
                }
            }
        }
        (best.1, best.2)
    }
}
