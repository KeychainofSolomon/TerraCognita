//! The planet as the application sees it: being generated, drawn and visited.

use crate::camera::{Camera, EYE_HEIGHT, Place, WADING};
use crate::config::Terrain;
use glam::DVec3;
use std::collections::HashMap;
use tc_coords::{LocalFrame, WorldPos};
use tc_render::{
    Conditions, DrawPatch, Gpu, GroundPoint, MoonView, PatchSlot, PatchVertex, PlanetRenderer,
    PlantInstance, PlantShapes, RubbleView, SeaShapes, SeaWave, UnderView, wgpu,
};
use tc_streaming::{Plan, Settings, Streamer};
use tc_worldgen::biome::{self, Cover};
use tc_worldgen::flora;
use tc_worldgen::heavens::air::Air;
use tc_worldgen::heavens::sun::{Sun, SunSettings};
use tc_worldgen::heavens::{self, Heavens, Sky};
use tc_worldgen::sea::{
    self,
    dwellers::{Size, kinds},
};
use tc_worldgen::waves::{WaveField, weight};
use tc_worldgen::weather::{self, StormKind, Weather};
use tc_worldgen::{PATCH_CELLS, PatchData, PatchId, Planet};

/// Patches handed to the graphics card per frame, to keep frames even.
const UPLOADS_PER_FRAME: usize = 24;
/// Finest ground: a point about every 60 cm on an Earth-sized planet.
const FINEST_SPACING: f64 = 0.7;

/// The viewpoint that waits for a night with the moon high.
pub const MOON_WATCH: &str = "Moon";

pub struct Viewpoint {
    pub name: &'static str,
    pub camera: Camera,
}

pub struct PlanetWorld {
    pub planet: Planet,
    /// Direction to the sun, now.
    pub sun: DVec3,
    pub heavens: Heavens,
    /// Sun, moon and tides, now.
    pub sky: Sky,
    /// Sun and moon are drawn this many times larger than they are.
    pub sky_size: f64,
    /// So many squares of the ground's pattern fit into the height of the picture.
    pub squares: f32,
    /// Glow of what dazzles, and eyes that adapt.
    pub exposure: tc_render::Exposure,
    /// Parts left out while the benchmark measures what each costs.
    pub skip: tc_render::Skip,
    air: tc_render::AirView,
    /// Wind and storms.
    pub weather: Weather,
    /// How cloudy: 1 as on Earth, 0 for none.
    pub clouds: f32,
    /// The art direction for colour and light: one of `tc_render::LOOKS`.
    pub look: usize,
    /// The retro look: one of `tc_render::RETRO`, or none.
    pub retro: Option<usize>,

    /// Metres per second.
    pub wind: f64,
    /// Seconds since the program started: moves the waves.
    pub time: f64,
    /// Seconds of the world's own time, which can run faster: moves sun, moon and tides.
    clock: f64,
    waves: WaveField,
    gravity: f64,
    pub renderer: PlanetRenderer,
    pub viewpoints: Vec<Viewpoint>,
    /// A low spot before mountains, and the direction towards them in degrees.
    pub valley: (DVec3, f64),
    /// A spot at the waterline, and the direction of the sea.
    pub beach: (DVec3, f64),
    settings: Settings,
    streamer: Streamer,
    slots: HashMap<PatchId, PatchSlot>,
    plan: Plan,
    /// Whether a lamp shines under water where it is dark.
    pub lamp: bool,
    /// What swims around a place, for as long as the eye stays near it.
    swimming: std::cell::RefCell<Option<Swimming>>,
    /// A new world has come and the drawing has not yet been told how warm
    /// its sea is.
    sea_warmth_due: bool,
}

/// Swimmers, and the place they were looked up from.
type Swimming = (WorldPos, Vec<(u16, PlantInstance)>);

/// Metres from which swimmers are drawn.
const SWIMMERS_FROM: f64 = 60.0;

/// Chooses how fine and how much ground to keep.
/// What the drawing code is told about the covers of the ground.
fn ground_text() -> tc_render::GroundText {
    let (amounts, seats) = tc_worldgen::ground::shader_sums();
    tc_render::GroundText {
        tables: tc_worldgen::ground::shader_table(),
        amounts,
        seats,
    }
}

/// The shapes of plants, as the drawing code takes them.
fn plant_shapes() -> PlantShapes {
    let mut shapes = PlantShapes {
        corners: Vec::new(),
        triangles: Vec::new(),
        forms: Vec::new(),
        leaves: (flora::LEAF_TEXTURE, flora::leaf_texture()),
    };
    for variant in flora::variants() {
        let forms = [&variant.full, &variant.simple].map(|shape| {
            let form = (
                shapes.triangles.len() as u32,
                shape.triangles.len() as u32,
                shapes.corners.len() as i32,
            );
            shapes.corners.extend(shape.corners.iter().map(|c| {
                [
                    c.at[0],
                    c.at[1],
                    c.at[2],
                    c.part,
                    c.on_card[0],
                    c.on_card[1],
                    c.tint[0],
                    c.tint[1],
                    c.tint[2],
                ]
            }));
            shapes.triangles.extend(&shape.triangles);
            form
        });
        shapes.forms.push(forms);
    }
    // Triangle corners are stored in pairs of bytes; the list must end on four.
    if shapes.triangles.len() % 2 == 1 {
        shapes.triangles.push(0);
    }
    shapes
}

/// How warm the sea of a planet is at its surface, as a picture for drawing.
fn sea_warmth(planet: &Planet) -> (u32, u32, Vec<u8>, [f32; 2]) {
    let (wide, high, all) = sea::heat::Table::of(planet).picture();
    (wide, high, all, [sea::heat::LOWEST, sea::heat::HIGHEST])
}

/// What lives in the sea and the ground it lives on, for drawing.
fn sea_shapes(planet: &Planet) -> SeaShapes {
    let mut shapes = SeaShapes {
        ground: {
            let (amounts, seats) = tc_worldgen::ground::shader_sums_of(sea::BEDS);
            tc_render::GroundText {
                tables: tc_worldgen::ground::shader_table_of(sea::BEDS),
                amounts,
                seats,
            }
        },
        corners: Vec::new(),
        triangles: Vec::new(),
        forms: Vec::new(),
        skins: (sea::skins::SIDE, sea::skins::textures()),
        warmth: sea_warmth(planet),
    };
    for body in sea::body::all() {
        let forms = [&body.full, &body.simple].map(|shape| {
            let form = (
                shapes.triangles.len() as u32,
                shape.triangles.len() as u32,
                shapes.corners.len() as i32,
            );
            shapes.corners.extend(shape.corners.iter().map(|c| {
                let ([x, y, z], [u, v], [r, g, b]) = (c.at, c.on_card, c.tint);
                [x, y, z, c.part, u, v, r, g, b]
            }));
            shapes.triangles.extend(&shape.triangles);
            form
        });
        shapes.forms.push(forms);
    }
    if shapes.triangles.len() % 2 == 1 {
        shapes.triangles.push(0);
    }
    shapes
}

/// One that lives in the sea, for drawing. Its reach is in metres.
fn sea_instance(p: &flora::Plant) -> (u16, PlantInstance) {
    let kind = &kinds()[usize::from(p.shape) / sea::body::VARIANTS];
    let reach = match kind.size {
        Size::Large => 150.0,
        Size::Middle => 62.0,
        Size::Small => 30.0,
        // Giants loom from further off.
        Size::Swims => SWIMMERS_FROM as f32 + p.height,
    };
    let instance = PlantInstance {
        offset: p.offset,
        height: p.height,
        turn: p.turn,
        warmth: p.warmth,
        rain: p.rain,
        row_and_tint: p.tint * 0.99,
        reach,
        clad: 0.0,
    };
    (p.shape, instance)
}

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

/// The air's numbers, for drawing.
fn air_view(air: &Air) -> tc_render::AirView {
    let table = air.table();
    tc_render::AirView {
        clear: air.clear.as_vec3(),
        ozone: air.ozone.as_vec3(),
        ozone_height: air.ozone_height as f32,
        ozone_reach: air.ozone_reach as f32,
        dust: air.dust as f32,
        forward: air.forward as f32,
        height: air.height as f32,
        dust_height: air.dust_height as f32,
        day: table.map(|(sun, sky)| (sun.as_vec3(), sky.as_vec3())),
    }
}

impl PlanetWorld {
    pub fn new(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        planet: Planet,
        settings: Settings,
        sky: heavens::Settings,
        sky_size: f64,
        wind: f64,
    ) -> Self {
        let gravity = sky.gravity;
        let weather = Weather::new(weather::Settings {
            seed: planet.seed,
            day: sky.day,
            radius: planet.radius,
        });
        let heavens = Heavens::new(sky, DVec3::new(0.62, 0.24, 0.75));
        let sky = heavens.at(0.0);
        let sun = sky.sun;
        let mut world = Self {
            weather,
            clouds: 1.0,
            planet: planet.clone(),
            sun,
            heavens,
            sky,
            sky_size,
            squares: 180.0,
            exposure: Default::default(),
            skip: Default::default(),
            air: air_view(&Air::like_earth(planet.radius)),
            look: 0,
            retro: None,

            wind,
            time: 0.0,
            clock: 0.0,
            waves: WaveField::new(planet.seed, gravity),
            gravity,
            renderer: PlanetRenderer::new(
                gpu,
                format,
                &PatchData::triangles(),
                &ground_text(),
                &plant_shapes(),
                &sea_shapes(&planet),
            ),
            viewpoints: Vec::new(),
            valley: (DVec3::Z, 0.0),
            beach: (DVec3::Z, 0.0),
            settings,
            streamer: Streamer::new(planet, settings),
            slots: HashMap::new(),
            plan: Plan::default(),
            lamp: true,
            swimming: Default::default(),
            sea_warmth_due: false,
        };
        world.find_places();
        world
    }

    pub fn clock(&self) -> f64 {
        self.clock
    }

    /// Sets the world's time, in seconds since its first morning.
    pub fn set_clock(&mut self, clock: f64) {
        self.clock = clock;
        self.sky = self.heavens.at(clock);
        self.sun = self.sky.sun;
    }

    /// Hour of the day at a place, by the sun: 12 is noon.
    pub fn local_time(&self, pos: WorldPos) -> f64 {
        let angle = pos.0.x.atan2(pos.0.z) - self.sun.x.atan2(self.sun.z);
        (12.0 + angle * 24.0 / std::f64::consts::TAU).rem_euclid(24.0)
    }

    /// Height of the tide at a place now, in metres above the average sea.
    pub fn tide(&self, direction: DVec3) -> f64 {
        self.sky.tide(direction)
    }

    /// Share of the sun that the moon leaves uncovered at a place, from 0 to 1.
    pub fn daylight(&self, pos: WorldPos) -> f64 {
        self.heavens.sun_share(&self.sky, pos.0, self.sky_size)
    }

    /// The next night with the green moon high over the ground viewpoint: a camera
    /// that looks at it, and the time.
    pub fn moon_watch(&self) -> (Camera, f64) {
        let spot = self.valley.0;
        let frame = LocalFrame::on_sphere(spot, self.planet.radius);
        let clock = (1..6000)
            .map(|i| self.clock + f64::from(i) * 600.0)
            .find(|c| {
                let sky = self.heavens.at(*c);
                let Some(first) = sky.moons.first() else {
                    return false;
                };
                let moon = (first.center - spot * self.planet.radius).normalize();
                moon.dot(spot) > 0.45 && sky.sun.dot(spot) < -0.25 && first.lit > 0.35
            })
            .unwrap_or(self.clock);
        let sky = self.heavens.at(clock);
        let ground = self.height(spot, FINEST_SPACING).max(0.0);
        let eye = frame.at(0.0, 0.0, ground + EYE_HEIGHT);
        let to_moon = sky
            .moons
            .first()
            .map_or(spot, |m| (m.center - eye.0).normalize());
        let yaw = to_moon
            .dot(frame.east)
            .atan2(to_moon.dot(frame.north))
            .to_degrees();
        let pitch = to_moon.dot(spot).asin().to_degrees();
        (Camera::new(&frame, eye, yaw, pitch, 5.0), clock)
    }

    /// Metres from the camera within which plants stand as objects: as far
    /// as the ground is sure to be fine enough to carry them.
    pub fn plants_end(&self) -> f32 {
        let widest = flora::widest_patch(self.planet.radius);
        (0.8 * self.settings.quality * widest) as f32
    }

    /// Replaces the world by the one belonging to another seed.
    pub fn regenerate(&mut self, seed: u64) {
        self.set_clock(0.0);
        let old = &self.planet;
        self.planet = Planet::new(seed, old.radius, old.sea, old.gravity);
        self.waves = WaveField::new(seed, self.gravity);
        self.swimming.take();
        self.sea_warmth_due = true;
        self.streamer = Streamer::new(self.planet.clone(), self.settings);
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
        if std::mem::take(&mut self.sea_warmth_due) {
            self.renderer.set_sea_warmth(gpu, &sea_warmth(&self.planet));
        }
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
                        climate: v.climate,
                    })
                })
                .collect();
            let plants: Vec<(u16, PlantInstance)> = p
                .plants
                .iter()
                .map(|plant| {
                    let instance = PlantInstance {
                        offset: plant.offset,
                        height: plant.height,
                        turn: plant.turn,
                        warmth: plant.warmth,
                        rain: plant.rain,
                        row_and_tint: f32::from(plant.row) + plant.tint * 0.99,
                        reach: if plant.far {
                            flora::FAR_REACH
                        } else {
                            plant.kind().reach
                        },
                        clad: if plant.far {
                            2.0
                        } else {
                            f32::from(u8::from(plant.clad))
                        },
                    };
                    (plant.shape, instance)
                })
                .collect();
            let full = flora::cells_across(self.planet.radius, p.id)
                .is_some_and(|cells| cells <= flora::FULL_WITHIN);
            let life: Vec<(u16, PlantInstance)> = p.life.iter().map(sea_instance).collect();
            let slot =
                self.renderer
                    .add_patch(gpu, WorldPos(p.center), &vertices, &plants, full, &life);
            self.slots.insert(p.id, slot);
        }
        self.plan = self.streamer.plan(self.over_the_floor(camera), now);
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

    /// Lights and water around a camera, now.
    pub fn conditions(&self, camera: WorldPos) -> Conditions {
        let turn = std::f64::consts::TAU;
        let up = camera.0.normalize();
        // Each wave's share here is worked out once, and not for every pixel.
        let mut waves: Vec<SeaWave> = self
            .waves
            .around(camera.0, self.time, self.wind)
            .iter()
            .map(|w| SeaWave {
                k: w.k.as_vec3(),
                along: (w.k - up * w.k.dot(up)).as_vec3(),
                amplitude: (w.amplitude * weight(w.k, up)) as f32,
                phase: w.phase as f32,
            })
            .filter(|w| w.amplitude > 1.0e-5)
            .collect();
        waves.sort_by(|a, b| a.k.length_squared().total_cmp(&b.k.length_squared()));
        let moons = self
            .heavens
            .moons
            .iter()
            .zip(&self.sky.moons)
            .enumerate()
            .map(|(i, (m, now))| MoonView {
                center: WorldPos(now.center),
                radius: m.radius as f32,
                turn: [now.turn.x_axis, now.turn.y_axis, now.turn.z_axis].map(|a| a.as_vec3()),
                lit: now.lit as f32,
                air: m.row.air as f32,
                water: m.row.water as f32,
                ice: m.row.ice as f32,
                fire: m.fire() as f32,
                seed: (self.planet.seed % 97) as f32 * 1.7 + i as f32 * 13.0,
            })
            .collect();
        let around = self
            .heavens
            .moons
            .first()
            .map_or(0.0, |m| m.orbit.mean_motion)
            * self.clock;
        Conditions {
            highest: self.planet.highest_ground(),
            plants_end: self.plants_end(),
            sun: self.sky.sun,
            sun_radius: (self.heavens.sun_size() * self.sky_size) as f32,
            sun_look: self.sun_view(),
            air: self.air,
            exposure: self.exposure,
            skip: self.skip,
            sky_size: self.sky_size as f32,
            squares: self.squares,
            weather: self.weather_view(),
            moons,
            rubble: RubbleView {
                axis: self.sky.orbit_axis.as_vec3(),
                // Repeats after a hundred orbits, where the rings of rocks fit again.
                gone_around: around.rem_euclid(turn * 100.0) as f32,
            },
            turn: self.sky.turn,
            look: self.look,
            retro: self.retro,

            pulls: self
                .sky
                .pulls
                .iter()
                .map(|p| (p.towards.as_vec3(), p.height as f32))
                .collect(),
            clock: (self.clock * 2.0e-6).rem_euclid(1000.0) as f32,
            waves,
            wind: self.wind as f32,
            seconds: self.time.rem_euclid(4096.0) as f32,
            breeze: self
                .weather
                .wind(up, &self.weather.storms(self.clock))
                .as_vec3(),
            surf: (self.time * 0.115).fract() as f32,
            swash: (self.time * 0.72).rem_euclid(turn) as f32,
            under: self.under(camera),
        }
    }

    /// The face of the sun now, for drawing.
    fn sun_view(&self) -> tc_render::SunView {
        let star = Sun::new(self.planet.seed, SunSettings::default());
        let tilt = self.heavens.settings.tilt;
        tc_render::SunView {
            color: glam::Vec3::new(1.0, 0.80, 0.50),
            activity: star.activity(self.clock) as f32,
            pole: Sun::pole(self.sky.turn, tilt).as_vec3(),
            // One unit a day, begun anew after four years.
            clock: (self.clock / 86_400.0).rem_euclid(1461.0) as f32,
            spots: star
                .spots(self.clock, self.sky.turn, tilt)
                .iter()
                .map(|s| (s.towards.as_vec3(), s.size as f32))
                .collect(),
        }
    }

    /// The weather now, for drawing.
    fn weather_view(&self) -> tc_render::WeatherView {
        let r = self.planet.radius;
        tc_render::WeatherView {
            clock: self.clock,
            seed: self.planet.seed,
            cells: self.weather.cells as f32,
            belt_pace: (weather::BELT_WIND / r) as f32,
            cloudiness: self.clouds,
            storms: self
                .weather
                .storms(self.clock)
                .iter()
                .take(tc_render::MAX_STORMS)
                .map(|s| tc_render::StormView {
                    center: s.center.as_vec3(),
                    radius: (s.radius / r) as f32,
                    strength: s.strength as f32,
                    turn: s.turn as f32,
                    age_days: (s.age / 86_400.0) as f32,
                    eye: s.kind == StormKind::Tropical,
                    wind: s.wind as f32,
                })
                .collect(),
        }
    }

    /// Wind at a place, and the nearest storm, in words.
    pub fn weather_note(&self, pos: WorldPos) -> String {
        let up = pos.0.normalize();
        let storms = self.weather.storms(self.clock);
        let wind = self.weather.wind(up, &storms);
        let east = DVec3::Y.cross(up).normalize_or_zero();
        let north = up.cross(east);
        // Winds are named after where they come from.
        const NAMES: [&str; 8] = [
            "north",
            "north-east",
            "east",
            "south-east",
            "south",
            "south-west",
            "west",
            "north-west",
        ];
        let bearing = (-wind.dot(east))
            .atan2(-wind.dot(north))
            .to_degrees()
            .rem_euclid(360.0);
        let from = NAMES[((bearing + 22.5) / 45.0) as usize % 8];
        let mut note = format!(
            "Wind of the weather: {:.0} m/s from the {from}",
            wind.length()
        );
        let nearest = storms
            .iter()
            .filter(|s| s.strength > 0.2)
            .map(|s| (s.center.angle_between(up) * self.planet.radius, s))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((away, s)) = nearest {
            let kind = match s.kind {
                StormKind::Tropical => "tropical storm",
                StormKind::Frontal => "storm",
            };
            note += &format!(
                "\nNearest {kind}: {:.0} km away, {:.0} km wide",
                away / 1000.0,
                2.0 * s.radius / 1000.0
            );
        }
        note
    }

    /// What to call the ground below a position: its zone and cover.
    pub fn biome(&self, pos: WorldPos) -> String {
        let up = pos.0.normalize();
        let height = self.height(up, self.finest());
        if height < self.tide(up) {
            let floor = self.sea_floor(up);
            return if self.place(pos).height < 0.0 {
                floor
            } else {
                format!("Sea; below: {floor}")
            };
        }
        let slope = 1.0
            - self
                .planet
                .normal(up, self.planet.height(up, 30.0))
                .dot(up)
                .clamp(0.0, 1.0);
        let steep = ((slope - 0.05) / 0.15).clamp(0.0, 1.0);
        let here = biome::climate(up.as_vec3(), height as f32);
        let steep = (steep * steep * (3.0 - 2.0 * steep)) as f32;
        let liquids = tc_worldgen::ground::liquids(here, (height - self.tide(up)) as f32, steep);
        let name = biome::name(
            biome::zone(here.warmth),
            biome::cover(here, (height - self.tide(up)) as f32, steep),
            height as f32,
        );
        if liquids.is_empty() {
            name
        } else {
            format!("{name}, with pools of {}", liquids.join(" and "))
        }
    }

    /// Height of the larger waves from trough to crest, in metres.
    pub fn wave_height(&self) -> f64 {
        self.waves.typical_height(self.wind)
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
        let bottom = self.height(up, self.finest());
        let mut ground = bottom;
        let tide = self.tide(up);
        if ground < tide {
            // Counted from the waves; far from them, their exact height is of no use.
            let sea = up * self.planet.radius;
            let near = (pos.0.length() - self.planet.radius).abs() < 200.0;
            ground = tide
                + if near {
                    self.waves.height(sea, self.time, self.wind, tide - ground)
                } else {
                    0.0
                };
        }
        let depth = ground - bottom;
        // Under water one may come closer to the ground than one's own height.
        let above = if depth > WADING { 0.4 } else { EYE_HEIGHT };
        Place {
            up,
            height: pos.0.length() - self.planet.radius - ground,
            floor: above - depth,
            depth,
        }
    }

    /// Where to look from. The same as `pos`, except while only coarse ground
    /// is ready that would cover the camera: then just above that.
    pub fn eye(&self, pos: WorldPos) -> WorldPos {
        let up = pos.0.normalize();
        match self.spacing_below(pos) {
            Some(shown) if shown > self.finest() * 1.5 => {
                let mut ground = self.height(up, shown);
                if self.place(pos).height >= 0.0 {
                    ground = ground.max(self.tide(up));
                }
                let ground = ground + shown * 0.05 + EYE_HEIGHT;
                pos.offset(up * (self.planet.radius + ground - pos.0.length()).max(0.0))
            }
            _ => pos,
        }
    }

    /// For choosing how fine the ground must be: under water one is as near
    /// to the floor as one would be to land, though the patches count from
    /// the surface.
    fn over_the_floor(&self, pos: WorldPos) -> WorldPos {
        let here = self.place(pos);
        if here.height >= 0.0 {
            return pos;
        }
        let bottom = self.height(here.up, self.finest()).min(0.0);
        pos.offset(here.up * -bottom)
    }

    /// The world under the sea, if a camera is in it.
    fn under(&self, camera: WorldPos) -> Option<UnderView> {
        let here = self.place(camera);
        if here.depth <= 0.0 || here.height >= 0.0 {
            return None;
        }
        let mut kept = self.swimming.borrow_mut();
        if !kept
            .as_ref()
            .is_some_and(|(at, _)| at.0.distance(camera.0) < 4.0)
        {
            let all = sea::place::swimmers(&self.planet, camera.0, SWIMMERS_FROM + 4.0);
            *kept = Some((camera, all.iter().map(sea_instance).collect()));
        }
        let (from, swimmers) = kept.clone()?;
        let air = sea::climate_of(&self.planet, here.up);
        Some(UnderView {
            depth: -here.height as f32,
            food: sea::cloudy(air.warmth, air.rain),
            lamp: self.lamp,
            swimmers,
            from,
        })
    }

    /// The sea floor in a direction: its climate at the surface, its depth
    /// and how steep it is, all counted as the table of beds does.
    fn floor_at(&self, up: DVec3, spacing: f64) -> (biome::Climate, f32, f32) {
        let h = self.planet.height(up, spacing);
        let slope = 1.0 - self.planet.normal(up, h).dot(up).clamp(0.0, 1.0);
        let steep = ((slope - 0.05) / 0.15).clamp(0.0, 1.0) as f32;
        (sea::climate_of(&self.planet, up), -h.value as f32, steep)
    }

    /// What the floor of the sea is called there.
    fn sea_floor(&self, up: DVec3) -> String {
        let (air, depth, steep) = self.floor_at(up, 30.0);
        let name = sea::name(air, depth.max(0.1), steep);
        let warmth = sea::warmth(air.warmth, depth.max(0.0));
        format!("{name}, {depth:.0} m down, {warmth:.0} degrees")
    }

    /// The spot where a bed lies fullest, near a depth, by day if it is to
    /// be lit; and the way the floor falls from there, in degrees.
    fn find_bed(&self, want: Cover, depth: f32, lit: bool) -> Option<(DVec3, f64)> {
        let row = sea::BEDS.iter().position(|b| b.cover == Some(want))?;
        let full = |d: DVec3, spacing: f64| {
            let (air, here, steep) = self.floor_at(d, spacing);
            if here < 1.0 {
                return -1.0;
            }
            let share = sea::amounts(air, here, steep)[row] / sea::BEDS[row].most;
            // Where another lies on top of it, that one gives the place its name.
            let other = if sea::cover(air, here, steep) == want {
                0.0
            } else {
                0.6
            };
            share - other - 0.35 * (here / depth).ln().abs()
        };
        let best = (0..16_000)
            .map(|i| {
                let y = 1.0 - (2.0 * f64::from(i) + 1.0) / 16_000.0;
                let r = (1.0 - y * y).sqrt();
                let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
                DVec3::new(r * c, y, r * s)
            })
            .filter(|d| !lit || (0.45..0.95).contains(&d.dot(self.sun)))
            .map(|d| (full(d, 3000.0), d))
            .max_by(|a, b| a.0.total_cmp(&b.0))?;
        // Closer and closer around it; the last time where the bed's own
        // band of the lie of the land runs.
        let mut at = best.1;
        for reach in [40.0e3, 8.0e3, 1.6e3, 250.0] {
            let frame = LocalFrame::on_sphere(at, self.planet.radius);
            let last = reach < 300.0;
            at = (0..500)
                .map(|i| {
                    let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
                    let far = reach * (f64::from(i) / 500.0).sqrt() / self.planet.radius;
                    (at + (frame.east * c + frame.north * s) * far).normalize()
                })
                .map(|d| {
                    let mut score = full(d, if last { 2.0 } else { reach * 0.02 });
                    if last {
                        let (air, here, steep) = self.floor_at(d, 2.0);
                        let bands = tc_worldgen::ground::bands_of(
                            sea::BEDS,
                            &sea::amounts(air, here.max(0.1), steep),
                        );
                        let spot = (d * self.planet.radius)
                            .rem_euclid(DVec3::splat(1024.0))
                            .as_vec3();
                        let lie = tc_worldgen::ground::lie_of_the_land(spot);
                        let (from, wide) = bands[row];
                        let inside = (lie - from).min(from + wide - lie);
                        score += (inside * 4.0).clamp(-1.0, 0.6);
                    }
                    (score, d)
                })
                .max_by(|a, b| a.0.total_cmp(&b.0))?
                .1;
        }
        let frame = LocalFrame::on_sphere(at, self.planet.radius);
        let down = (0..16)
            .map(|k| f64::from(k) * 22.5)
            .min_by(|a, b| {
                let there = |yaw: f64| {
                    let (s, c) = yaw.to_radians().sin_cos();
                    let ahead = (frame.north * c + frame.east * s) * (25.0 / self.planet.radius);
                    self.height((at + ahead).normalize(), 2.0)
                };
                there(*a).total_cmp(&there(*b))
            })
            .unwrap_or(0.0);
        Some((at, down))
    }

    fn height(&self, direction: DVec3, spacing: f64) -> f64 {
        self.planet.height(direction, spacing).value
    }

    /// Ground above sea level in a direction from the centre, in full detail.
    pub fn true_height(&self, direction: DVec3) -> f64 {
        self.height(direction, self.finest()).max(0.0)
    }

    /// A place on a beach in daylight, and the direction of the sea in degrees.
    fn find_beach(&self) -> (DVec3, f64) {
        let r = self.planet.radius;
        let mut best = (f64::MIN, DVec3::Z, 0.0);
        for i in 0..4000 {
            let y = 1.0 - (2.0 * f64::from(i) + 1.0) / 4000.0;
            let flat = (1.0 - y * y).sqrt();
            let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
            let start = DVec3::new(flat * c, y, flat * s);
            if !(0.18..0.6).contains(&start.dot(self.sun))
                || y.abs() > 0.6
                || !(2.0..500.0).contains(&self.height(start, 5_000.0))
            {
                continue;
            }
            let frame = LocalFrame::on_sphere(start, r);
            for k in 0..8 {
                let yaw = f64::from(k) * 45.0;
                let (s, c) = yaw.to_radians().sin_cos();
                let ahead = frame.north * c + frame.east * s;
                let at = |m: f64| (start + ahead * (m / r)).normalize();
                // Counted from the water as it stands on the first morning.
                let tide = self.tide(start);
                let height = |m: f64| self.height(at(m), self.finest()) - tide;
                let Some(wet) = (1..12)
                    .map(|n| f64::from(n) * 5_000.0)
                    .find(|m| height(*m) < 0.0)
                else {
                    continue;
                };
                // Close in on the waterline.
                let (mut dry, mut wet) = (wet - 5_000.0, wet);
                if height(dry) < 0.0 {
                    continue;
                }
                for _ in 0..24 {
                    let middle = (dry + wet) * 0.5;
                    if height(middle) < 0.0 {
                        wet = middle
                    } else {
                        dry = middle
                    }
                }
                let stand = dry - 14.0;
                if !(0.35..5.0).contains(&height(stand)) {
                    continue;
                }
                // Water that deepens steadily, open sea beyond, some land behind,
                // and the sun ahead rather than behind.
                let deepens = [40.0, 90.0, 160.0, 400.0]
                    .iter()
                    .filter(|m| height(dry + **m) < -0.018 * **m)
                    .count() as f64;
                let open = [2.0e3, 6.0e3, 15.0e3]
                    .iter()
                    .filter(|m| height(dry + **m) < -5.0)
                    .count() as f64;
                let score = deepens * 2.0
                    + open
                    + ahead.dot(self.sun) * 1.5
                    + (height(dry - 300.0) / 40.0).clamp(-1.0, 1.0);
                if score > best.0 {
                    best = (score, at(stand), yaw);
                }
            }
        }
        (best.1, best.2)
    }

    fn find_places(&mut self) {
        self.beach = self.find_beach();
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
        // `above` the floor of the sea.
        let under =
            |name: &'static str, want: Cover, depth: f32, lit: bool, above: f64, pitch: f64| {
                let (spot, yaw) = self.find_bed(want, depth, lit)?;
                let frame = LocalFrame::on_sphere(spot, r);
                let floor = self.height(spot, self.finest());
                let eye = frame.at(0.0, 0.0, floor + above.min(-floor * 0.7));
                Some(Viewpoint {
                    name,
                    camera: Camera::new(&frame, eye, yaw, pitch, 4.0),
                })
            };
        let frame = LocalFrame::on_sphere(peaks, r);
        let south = |metres: f64| (peaks - frame.north * (metres / r)).normalize();
        let (foot, yaw) = self.valley;
        let mut all = vec![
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
            Viewpoint {
                name: "Beach",
                camera: at(self.beach.0, EYE_HEIGHT, self.beach.1, -3.0, 5.0),
            },
            // Replaced by `moon_watch` when it is chosen.
            Viewpoint {
                name: MOON_WATCH,
                camera: at(foot, EYE_HEIGHT, yaw, 30.0, 5.0),
            },
        ];
        all.extend(
            [
                under("Coral reef", Cover::Reef, 9.0, true, 2.2, -10.0),
                under("Kelp forest", Cover::Kelp, 15.0, true, 3.0, 6.0),
                under("Hot vents", Cover::Vents, 2400.0, false, 2.0, -12.0),
            ]
            .into_iter()
            .flatten(),
        );
        all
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
