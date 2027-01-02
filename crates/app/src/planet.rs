//! The planet as the application sees it: being generated, drawn and visited.

pub mod ears;

use crate::camera::{Camera, EYE_HEIGHT, FLOATS, Place, WADING};
use crate::config::Terrain;
use glam::DVec3;
use std::collections::HashMap;
use tc_coords::{LocalFrame, WorldPos};
use tc_render::Asked;
use tc_render::{
    Conditions, DrawPatch, Gpu, GroundPoint, MoonView, PatchSlot, PatchVertex, PlanetRenderer,
    PlantInstance, PlantShapes, RubbleView, SeaShapes, SeaWave, SmallLamp, UnderView, wgpu,
};
use tc_streaming::{Plan, Settings, Streamer};
use tc_worldgen::biome::{self, Cover};
use tc_worldgen::caves::Cause;
use tc_worldgen::flora;
use tc_worldgen::heavens::air::Air;
use tc_worldgen::heavens::stranger::{Stranger, Watched, looked_at};
use tc_worldgen::heavens::sun::{Sun, SunSettings};
use tc_worldgen::heavens::{self, Heavens, Sky};
use tc_worldgen::sea::{
    self,
    dwellers::{Size, kinds},
};
use tc_worldgen::trunks::{self, Standing, Touch};
use tc_worldgen::warmth::{Moment, Spot, Stuff, Under, Warmth};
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

/// Where to look at light under trees. See `find_wood`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wood {
    Dense,
    /// Single trees on open ground.
    Sparse,
    Fungal,
}

/// Metres that a walker steps up without climbing.
const STEP: f64 = 0.7;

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
    /// Shadows, hollows and mist.
    pub shading: tc_render::Shading,
    /// What glows on each patch, and lights what is around it.
    lamps: HashMap<PatchId, Vec<SmallLamp>>,
    /// What those shine with that live near by.
    shining: Vec<SmallLamp>,
    damp: tc_render::Damp,
    /// What of each patch has bark to touch, with its middle and how far it
    /// all reaches.
    trunks: HashMap<PatchId, (DVec3, f64, Vec<Standing>)>,
    /// Whether the eye is so deep that no ground is drawn.
    hides_ground: bool,
    /// Whether this is the world beneath.
    pub below: bool,
    /// How many times as much water as on most days runs through the caves, if
    /// someone has set it by hand (`TC_FLOOD`).
    pub flood_by_hand: Option<f64>,
    /// How far the water stands over its usual height in the cave one is in,
    /// as it rises and falls.
    flood_now: f64,
    flooded_at: f64,
    /// How warm the air is there, in degrees.
    warm_below: f64,
    /// Parts left out while the benchmark measures what each costs.
    pub skip: tc_render::Skip,
    air: tc_render::AirView,
    /// Wind and storms.
    pub weather: Weather,
    /// How cloudy: 1 as on Earth, 0 for none.
    pub clouds: f32,
    /// How much falls from the clouds: 1 as nature has it, 0 for none.
    pub rain: f32,
    /// The weather asked for around the camera.
    pub asked: Asked,
    /// Metres a second: the wind blown by hand, to see what it does.
    pub blown: Option<f64>,
    /// The art direction for colour and light: one of `tc_render::LOOKS`.
    pub look: usize,
    /// The retro look: one of `tc_render::RETRO`, or none.
    pub retro: Option<usize>,
    /// The share of that look's lines that is drawn (see `ease.rs`).
    pub lines: f32,

    /// Metres per second.
    pub wind: f64,
    /// Seconds since the program started: moves the waves.
    pub time: f64,
    /// Who watches the light that stands in no chart.
    pub watched: Watched,
    /// Seconds of the world's own time, which can run faster: moves sun, moon and tides.
    clock: f64,
    waves: WaveField,
    gravity: f64,
    /// The moon that this world is, by its place in the table; none for the planet.
    pub moon: Option<usize>,
    /// The moon that we are on while this planet paints its portrait: it is
    /// too near to be drawn, or to shine on anything.
    pub left_for: Option<usize>,
    /// Where the planet stands, if this is a moon.
    home: Option<heavens::HomeNow>,
    /// The planet's radius, whichever world this is.
    home_radius: f64,
    pub renderer: PlanetRenderer,
    pub viewpoints: Vec<Viewpoint>,
    /// A low spot before mountains, and the direction towards them in degrees.
    pub valley: (DVec3, f64),
    /// A spot at the waterline, and the direction of the sea.
    pub beach: (DVec3, f64),
    settings: Settings,
    streamer: Streamer,
    /// The clock at which ground near running lava was last asked anew.
    lava_asked: f64,
    /// How many rocks have been brought down in play: each is another.
    fallen: u64,
    /// Metres that the wind has carried each sheet of cloud, lowest first,
    /// and the moment up to which that is summed.
    drifts: [DVec3; 3],
    drifted: f64,
    /// Metres that the wind has carried the skin of the water.
    skims: DVec3,
    /// The ash last worked out, with the place and the moment it was for:
    /// it changes slowly, and going back through past eruptions costs.
    ash_kept: std::cell::Cell<Option<(DVec3, f64, tc_worldgen::volcano::Ash)>>,
    /// The fires that burn now within sight of their smoke, with the place
    /// and the moment they were looked up for.
    burning_kept: std::cell::RefCell<Option<Afar>>,
    /// The strokes of lightning that have been handed to the fires: by what
    /// each is known, when it began and where it stands.
    strokes_seen: std::collections::HashMap<u64, (f64, DVec3)>,
    /// Those that are shown now: where, and seconds since.
    strokes_shown: Vec<(WorldPos, f32)>,
    /// The worker that looks for them, while it is at it.
    burning_asked: std::cell::RefCell<Option<std::sync::mpsc::Receiver<Afar>>>,
    /// How the ground holds: where and when it was last asked, and the answer.
    /// The storms of this moment. A picture asks for them a dozen times over,
    /// and each has the way behind it to be looked at.
    vent_kept: std::cell::RefCell<Option<(f64, DVec3, DVec3, tc_render::VentView)>>,
    storms_kept: std::cell::RefCell<Option<(f64, std::sync::Arc<[weather::Storm]>)>>,
    steady_kept: std::cell::RefCell<Option<(DVec3, f64, Asked, String)>>,
    /// The past weather last worked out, and the moment it was for.
    #[allow(clippy::type_complexity)]
    past_kept: std::cell::RefCell<Option<(f64, std::sync::Arc<Vec<tc_render::PastView>>)>>,
    /// Held for as long as this world is: the thread that steps the lava
    /// ends when it is let go.
    lava_runs: std::sync::Arc<()>,
    /// Pieces of cliff that time has worked on.
    cliffs: crate::cliffs::Cliffs,
    outcrops: crate::outcrops::Outcrops,
    falls: crate::falls::Falls,
    fires: crate::fires::Fires,
    airs: crate::airs::AirAround,
    /// What gives shade and glow round the camera.
    around: crate::warmth::Surroundings,
    slots: HashMap<PatchId, PatchSlot>,
    plan: Plan,
    /// Whether a lamp shines under water where it is dark.
    pub lamp: bool,
    /// The beasts at large, once somebody has come near the ground.
    pub wildlife: Option<crate::wildlife::Wildlife>,
    /// Whether there are any.
    pub beasts: bool,
    /// This body's gate, and what is seen through it.
    doorway: crate::gates::Doorway,
    /// Where the eye was in the last picture, and when.
    eye_was: Option<(DVec3, f64)>,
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
        twigs: Vec::new(),
        clumps: flora::CLUMPS,
        leaves: (flora::LEAF_TEXTURE, flora::leaf_texture()),
        barks: (tc_worldgen::bark::SIDE, tc_worldgen::bark::textures()),
    };
    for variant in flora::variants() {
        // (Twigs come last, so that they can be left off.)
        let mut full = variant.full.clone();
        full.add(&variant.twigs);
        shapes.twigs.push(variant.twigs.triangles.len() as u32);
        let forms = [&full, &variant.simple].map(|shape| {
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
    // Last those of the far wood: one form each.
    for shape in flora::clumps() {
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
        shapes.forms.push([form; 2]);
        shapes.twigs.push(0);
    }
    // Triangle corners are stored in pairs of bytes; the list must end on four.
    if shapes.triangles.len() % 2 == 1 {
        shapes.triangles.push(0);
    }
    shapes
}

/// How hard it rains or snows at a place, from 0 to 1, from the reach of the
/// storms (the middle of each, how far it reaches as an angle, and its
/// strength): the weather map as it is drawn is not asked. `rain` is the
/// climate's: in deserts little of what falls reaches the ground.
pub(crate) fn storm_rain(
    storms: impl Iterator<Item = (DVec3, f64, f64)>,
    up: DVec3,
    rain: f32,
) -> f64 {
    let falls = storms
        .map(|(center, reach, strength)| {
            let within = 1.0 - up.angle_between(center) / reach;
            strength * (within / 0.5).clamp(0.0, 1.0)
        })
        .fold(0.0, f64::max);
    falls * f64::from(rain / 0.22).clamp(0.0, 1.0)
}

/// The fires found afar: about where, when by the clock, and which.
type Afar = (DVec3, f64, Vec<tc_worldgen::burns::Burn>);

/// How warm the sea of a planet is at its surface, as a picture for drawing.
fn sea_warmth(planet: &Planet) -> (u32, u32, Vec<u8>, [f32; 2]) {
    let (wide, high, all) = sea::heat::Table::of(planet).picture();
    (wide, high, all, [sea::heat::LOWEST, sea::heat::HIGHEST])
}

/// What lies under the weather of a planet, as its storms feel it: land or
/// sea, the sea's warmth, the land's height. Storms live and die by it.
fn under_the_weather(planet: &Planet) -> weather::Under {
    let warmth = sea::heat::Table::of(planet);
    weather::Under::new(96, 48, &|up| {
        // Broadly: a storm does not feel a single peak.
        let height = planet.height(up, 20_000.0).value;
        weather::Feels {
            land: height > 0.0,
            warmth: warmth.at(up),
            height: height.max(0.0) as f32,
        }
    })
}

/// What lives in the sea and the ground it lives on, for drawing. How warm the
/// sea is comes later, with its planet (`PlanetRenderer::set_sea_warmth`).
fn sea_shapes() -> SeaShapes {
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
        warmth: {
            let (wide, high, all) = sea::heat::Table::no_picture();
            (wide, high, all, [sea::heat::LOWEST, sea::heat::HIGHEST])
        },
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
        stone: [0; 4],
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
        // Two stay free, one for the window and one for the graphics system,
        // and the rest give way to them: with one, and all as urgent, the
        // card stood waiting for a third of every picture.
        workers: (cores - 2).max(1),
        settle_in: crate::platform::give_way,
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

/// What a fungus lights about it: the larger ones, each in its own colour.
pub(crate) fn fungus_lamp(plant: &flora::Plant, center: glam::DVec3) -> Option<SmallLamp> {
    if plant.kind().build != flora::Build::Cap || plant.height < 1.1 {
        return None;
    }
    let foot = center + glam::Vec3::from(plant.offset).as_dvec3();
    let color = glam::Vec3::from(tc_worldgen::fruit::light_of(plant.stone));
    let tall = plant.height.min(14.0);
    Some(SmallLamp {
        // Under the cap.
        at: WorldPos(foot + foot.normalize() * f64::from(plant.height * 0.62)),
        reach: 5.0 + 2.4 * tall,
        color: color * 0.40 * (2.0 + 1.9 * tall),
    })
}

/// A torch's flame at a moment: it breathes, trembles, and now and then ducks, and
/// burns redder when it is low. As in the cave lab.
struct Flame {
    color: glam::Vec3,
    /// Metres that its middle is off its place.
    sways: DVec3,
}

impl Flame {
    fn at(time: f64) -> Self {
        // (Waves whose lengths share no measure, so that nothing comes round again.)
        let wave = |pace: f64, from: f64| (time * pace + from).sin();
        let breath = 0.055 * wave(2.1, 0.0)
            + 0.045 * wave(5.27, 1.0) * wave(0.61, 0.4)
            + 0.035 * wave(11.9, 2.0)
            + 0.025 * wave(23.3, 0.7) * wave(1.31, 0.2);
        let ducks = ((wave(0.37, 0.0) * wave(0.231, 1.0) - 0.72).max(0.0) * 1.5).min(0.4);
        let strong = (1.0 + breath - ducks) as f32;
        Self {
            color: glam::Vec3::new(1.0, 0.70 * strong.powf(0.35), 0.40 * strong.powf(0.9)) * strong,
            sways: DVec3::new(
                0.012 * wave(3.3, 0.0) + 0.006 * wave(9.1, 1.0),
                0.010 * wave(4.1, 2.0) + 0.006 * wave(12.7, 0.3),
                0.012 * wave(2.7, 1.3) + 0.006 * wave(8.3, 2.2),
            ),
        }
    }
}

/// The plants of a patch whose cover glows, as small lamps.
fn lamps_of(patch: &PatchData) -> Vec<SmallLamp> {
    let up = patch.center.normalize();
    patch
        .plants
        .iter()
        .filter_map(|plant| {
            if plant.stone[3] > 0 && plant.kind().build == flora::Build::Cap {
                return fungus_lamp(plant, patch.center);
            }
            // Plants of open ground have no row.
            let (color, share) = tc_worldgen::ground::LAYERS
                .get(usize::from(plant.row))?
                .glow;
            (share > 0.0 && plant.kind().build == flora::Build::Cap).then(|| SmallLamp {
                // Under the cap.
                at: WorldPos(
                    patch.center
                        + glam::Vec3::from(plant.offset).as_dvec3()
                        + up * f64::from(plant.height * 0.62),
                ),
                reach: 6.0 + 3.0 * plant.height,
                color: glam::Vec3::from(color) * (3.0 + 2.2 * plant.height),
            })
        })
        .collect()
}

/// A clump of far wood, as the card has it: see `plant_point` in planet.wgsl.
fn clump(c: &flora::Clump) -> (u16, PlantInstance) {
    let root = |v: f32| (v.clamp(0.0, 1.0).sqrt() * 255.0).round() as u8;
    let [r, g, b] = c.leaves.map(root);
    let instance = PlantInstance {
        offset: c.offset,
        height: c.height,
        turn: c.turn,
        warmth: c.warmth,
        rain: c.rain,
        row_and_tint: f32::from(c.row) + c.tint * 0.99,
        reach: (1u32 << c.step) as f32,
        clad: 4.0 + (c.reach / c.height / 100.0).min(0.9),
        stone: [r, g, b, 0],
    };
    let shape = flora::KINDS.len() * flora::VARIANTS + flora::clump_shape(c);
    (shape as u16, instance)
}

/// A plant, or what is drawn as one, as the card has it.
pub(crate) fn instance(plant: &flora::Plant) -> (u16, PlantInstance) {
    let instance = PlantInstance {
        offset: plant.offset,
        height: plant.height,
        turn: plant.turn,
        warmth: plant.warmth,
        rain: plant.rain,
        row_and_tint: f32::from(plant.row) + plant.tint * 0.99,
        reach: plant.reach(),
        clad: if plant.far {
            2.0
        } else if plant.kind().stiff() {
            // Stone does not bend, nor wood that is dead and down.
            3.0
        } else {
            f32::from(u8::from(plant.clad))
        },
        // (A tree has no stone's colour to carry: in its place, what fire
        // has to climb by on it. See `fires::ladder`.)
        stone: if plant.stone[3] == 0 && plant.height >= 2.5 {
            let [begin, ready] = crate::fires::ladder(plant.shape);
            [begin, ready, 0, 0]
        } else {
            plant.stone
        },
    };
    (plant.shape, instance)
}

/// Metres within which fires that burn are looked for, for their smoke and
/// their ash. (The smoke towers of great fires have been seen from more
/// than 200 km; a fire's smoke here stands 4 km at the most, which the round
/// of the world hides beyond some 230 km.)
const SMOKE_SEEN: f64 = 120_000.0;

/// Metres that a volcano's smoke is carried at the most before it is let
/// go. Under the ash of a great eruption it was dark by day 110 km off for
/// eighteen hours, and dark 400 km off three hours after it began.
const VOLCANO_TRAIL: f64 = 500_000.0;

/// Metres that the wind has carried a fire's smoke: for as long as it has
/// burnt, and it hangs on as long again and more; from 2 km, so that the
/// sky is dark before a fire from the first, to 150 km.
fn smoke_trail(fire: &tc_worldgen::burns::Burn) -> f64 {
    let burnt = fire.lasts * fire.share * 31_557_600.0;
    (3.0 * 5.0 * burnt).clamp(2000.0, 150_000.0)
}

/// Where the sun stands when the world's clock reads zero. The almanac
/// (`--almanac`) makes its sky from the same.
pub const SUN_AT_START: DVec3 = DVec3::new(0.62, 0.24, 0.75);

/// What is taken along from one world to make another: a moon, or the one
/// beneath it.
pub struct Going {
    planet: Planet,
    settings: Settings,
    /// The world one leaves, and its radius.
    from: Planet,
    radius: f64,
    heavens: Heavens,
    sky_size: f64,
    wind: f64,
    squares: f32,
    exposure: tc_render::Exposure,
    shading: tc_render::Shading,
    look: usize,
    retro: Option<usize>,
    clock: f64,
    warm: f64,
    towards: DVec3,
}

/// Metres of rock over one from which on the world above is let go.
const LEAVES: f64 = 70.0;

/// Where in a cave to go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InCave {
    Mouth,
    Passage,
    Hall,
    /// Before a wall that is written on.
    Writing,
    /// In a hall where fungi grow.
    Grown,
    /// On the shore of its greatest lake.
    Lake,
    /// At the foot of its highest fall.
    Fall,
    /// In a certain hall of it.
    Room(usize),
    /// The so-and-so-largest of its dry rooms far down.
    Dry(usize),
    /// The so-and-so-largest of its rooms that is of a country.
    Country(tc_worldgen::countries::Country, usize),
}

/// What draws a world, perhaps still being made: this waits for it.
pub type Drawing<'a> = Box<dyn FnOnce() -> PlanetRenderer + 'a>;

/// What a helping thread has made. Should it have failed, so does the caller.
pub fn joined<T>(by: std::thread::ScopedJoinHandle<T>) -> T {
    by.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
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
        Self::with_drawing(gpu, format, planet, settings, sky, sky_size, wind, None)
    }

    /// The same, with what draws it if that is made already (`drawing`).
    #[allow(clippy::too_many_arguments)]
    pub fn with_drawing(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        mut planet: Planet,
        settings: Settings,
        sky: heavens::Settings,
        sky_size: f64,
        wind: f64,
        renderer: Option<Drawing>,
    ) -> Self {
        // (The stars are this world's, whatever seed the settings came with.)
        let seed = planet.seed;
        let heavens = Heavens::new(heavens::Settings { seed, ..sky }, SUN_AT_START);
        planet.floods = heavens.at(0.0).often_floods();
        let mut world = Self::build(
            gpu, format, planet, settings, heavens, sky_size, wind, renderer,
        );
        crate::boot::stage("Putting up the gate", || world.dress(gpu, Vec::new()));
        crate::boot::stage("Finding a place to stand", || world.find_places());
        world
    }

    /// A moon as a world of its own, with the settings and the time of the
    /// planet it goes round.
    pub fn on_moon(gpu: &Gpu, format: wgpu::TextureFormat, home: Going, moon: usize) -> Self {
        let mut world = Self::build(
            gpu,
            format,
            home.planet,
            home.settings,
            home.heavens,
            home.sky_size,
            home.wind,
            None,
        );
        world.moon = Some(moon);
        world.doorway = crate::gates::Doorway::on_moon(&world.planet, &home.from);
        world.dress(gpu, Vec::new());
        world.home_radius = home.radius;
        world.squares = home.squares;
        world.exposure = home.exposure;
        // Shadows of the land as at home, but no mist without air.
        world.shading = tc_render::Shading {
            mist: 0.0,
            ..home.shading
        };
        (world.look, world.retro) = (home.look, home.retro);
        // Neither air nor cloud.
        (world.clouds, world.rain) = (0.0, 0.0);
        world.skip = tc_render::Skip {
            air: true,
            clouds: true,
            ..Default::default()
        };
        world.set_clock(home.clock);
        world
    }

    /// The world beneath `home`, as a world of its own, with its settings and
    /// its time. See `tc_worldgen::beneath`.
    pub fn beneath(gpu: &Gpu, format: wgpu::TextureFormat, home: Going) -> Self {
        let (planet, settings) = (home.planet, home.settings);
        let mut world = Self::build(
            gpu,
            format,
            planet,
            settings,
            home.heavens,
            home.sky_size,
            1.5,
            None,
        );
        world.below = true;
        world.warm_below = home.warm;
        world.home_radius = home.radius;
        world.squares = home.squares;
        world.exposure = home.exposure;
        world.shading = tc_render::Shading {
            mist: 0.0,
            shadows: 0.0,
            ..home.shading
        };
        (world.look, world.retro) = (home.look, home.retro);
        (world.clouds, world.rain) = (0.0, 0.0);
        world.skip = tc_render::Skip {
            air: true,
            clouds: true,
            ..Default::default()
        };
        world.set_clock(home.clock);
        world.viewpoints = vec![Viewpoint {
            name: "The world beneath",
            camera: world.shore_below(home.towards),
        }];
        world
    }

    /// What the world beneath this one needs to be made, on whatever thread.
    pub fn going(&self, terrain: &Terrain) -> Going {
        self.going_to(self.planet.beneath(), terrain)
    }

    /// What another world needs to know of this one.
    pub fn going_to(&self, planet: Planet, terrain: &Terrain) -> Going {
        let mut settings = streaming_settings(&planet, terrain);
        // The world one leaves keeps some of the memory.
        settings.max_patches /= 2;
        Going {
            planet,
            settings,
            from: self.planet.clone(),
            radius: self.planet.radius,
            heavens: self.heavens.clone(),
            sky_size: self.sky_size,
            wind: self.wind,
            squares: self.squares,
            exposure: self.exposure,
            shading: self.shading,
            look: self.look,
            retro: self.retro,
            clock: self.clock,
            // By the rock's own heat at that depth, and the sea that carries
            // most of it off: as a lake in a deep cave (`Cave::warmth`).
            warm: {
                let up = DVec3::Z;
                let deep = tc_worldgen::beneath::DOWN;
                let mean = 14.0;
                let rock = self.planet.warmth_below(up, mean, deep);
                let water = mean + self.planet.pull().get() * deep / 4186.0;
                rock + (water - rock) * 0.88
            },
            towards: DVec3::new(0.3, 0.4, 0.866).normalize(),
        }
    }

    /// Whether all ground for where one stands is there.
    pub fn is_ready(&self) -> bool {
        !self.plan.draw.is_empty() && self.plan.missing == 0
    }

    /// Whether a place lies under the water at the foot of a deep cave: there
    /// is the door to the world beneath.
    pub fn in_a_sump(&self, pos: WorldPos) -> bool {
        !self.below
            && self.cliffs.cave(pos.0).is_some_and(|cave| {
                let p = cave.local(pos.0);
                p.z < -300.0 && cave.under_water(p)
            })
    }

    /// Whether there is neither sky nor weather here: on a moon, and in the
    /// world beneath.
    fn no_sky(&self) -> bool {
        self.moon.is_some() || self.below
    }

    /// A shore below, near a direction, to arrive at: looking over the water.
    pub fn shore_below(&self, towards: DVec3) -> Camera {
        let radius = self.planet.radius;
        let (a, b) = {
            let a = towards.any_orthonormal_vector();
            (a, towards.cross(a))
        };
        let high = |d: DVec3| self.planet.height(d, 8.0).value;
        let found = (0..40_000u32).find_map(|k| {
            let (r, t) = (22.0 * f64::from(k).sqrt(), f64::from(k) * 2.399_963);
            let d = (towards + (a * t.cos() + b * t.sin()) * (r / radius)).normalize();
            let here = high(d);
            if !(1.5..7.0).contains(&here) {
                return None;
            }
            // Water one way, for a good while, and a way out behind.
            (0..8u32).find_map(|n| {
                let t = f64::from(n) * std::f64::consts::FRAC_PI_4;
                let way = a * t.cos() + b * t.sin();
                let on = |m: f64| high((d + way * (m / radius)).normalize());
                (on(40.0) < -0.5 && on(120.0) < -2.0 && on(300.0) < -2.0 && on(-30.0) > 1.0)
                    .then_some((d, way))
            })
        });
        let (d, way) = found.unwrap_or((towards, a));
        let frame = LocalFrame::on_sphere(d, radius);
        let yaw = way.dot(frame.east).atan2(way.dot(frame.north)).to_degrees();
        Camera::new(
            &frame,
            frame.at(0.0, 0.0, self.true_height(d) + EYE_HEIGHT),
            yaw,
            4.0,
            5.0,
        )
    }

    /// All that draws a world, before there is one. Takes seconds the first time
    /// on a computer, and may be done on a thread.
    pub fn drawing(gpu: &Gpu, format: wgpu::TextureFormat) -> PlanetRenderer {
        let (plants, sea) = std::thread::scope(|scope| {
            let sea = scope.spawn(sea_shapes);
            (plant_shapes(), sea.join())
        });
        let sea = sea.unwrap_or_else(|e| std::panic::resume_unwind(e));
        let triangles = PatchData::triangles();
        PlanetRenderer::new(gpu, format, &triangles, &ground_text(), &plants, &sea)
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        planet: Planet,
        settings: Settings,
        heavens: Heavens,
        sky_size: f64,
        wind: f64,
        renderer: Option<Drawing>,
    ) -> Self {
        // The card's programs hang on no planet, and take as long as all else
        // together: so they are made beside it.
        let (renderer, under, lava_runs) = std::thread::scope(|scope| {
            // (Whoever began with it before there was a planet waits for it.)
            let drawing: Drawing = renderer.unwrap_or_else(|| {
                let drawing = scope.spawn(|| Self::drawing(gpu, format));
                Box::new(|| joined(drawing))
            });
            let under = crate::boot::stage("Looking where storms may live", || {
                under_the_weather(&planet)
            });
            let lava_runs = crate::boot::stage("Letting the lava run", || run_lava(&planet));
            (drawing(), under, lava_runs)
        });
        renderer.set_sea_warmth(gpu, &sea_warmth(&planet));
        let gravity = planet.gravity;
        let weather = Weather::new(weather::Settings {
            seed: planet.seed,
            day: heavens.settings.day,
            radius: planet.radius,
        })
        .over(under);
        let sky = heavens.at(0.0);
        let sun = sky.sun;
        let doorway = crate::gates::Doorway::on_world(&planet);
        Self {
            weather,
            clouds: 1.0,
            rain: 1.0,
            asked: Asked::default(),
            blown: None,
            planet: planet.clone(),
            sun,
            heavens,
            sky,
            watched: Watched::default(),
            sky_size,
            squares: 180.0,
            exposure: Default::default(),
            shading: Default::default(),
            lamps: HashMap::new(),
            shining: Vec::new(),
            damp: Default::default(),
            trunks: HashMap::new(),
            hides_ground: false,
            below: false,
            flood_by_hand: std::env::var("TC_FLOOD").ok().and_then(|t| t.parse().ok()),
            flood_now: 0.0,
            flooded_at: 0.0,
            warm_below: 0.0,
            skip: Default::default(),
            air: air_view(&planet.pull().air(Air::like_earth(planet.radius))),
            look: 0,
            retro: None,
            lines: 1.0,

            wind,
            time: 0.0,
            clock: 0.0,
            waves: WaveField::new(planet.seed, gravity),
            gravity,
            moon: None,
            left_for: None,
            home: None,
            home_radius: planet.radius,
            renderer,
            viewpoints: Vec::new(),
            valley: (DVec3::Z, 0.0),
            beach: (DVec3::Z, 0.0),
            settings,
            lava_runs,
            streamer: Streamer::new(planet, settings),
            lava_asked: f64::NEG_INFINITY,
            fallen: 0,
            drifts: [DVec3::ZERO; 3],
            drifted: f64::NAN,
            skims: DVec3::ZERO,
            ash_kept: std::cell::Cell::new(None),
            burning_kept: std::cell::RefCell::new(None),
            strokes_seen: std::collections::HashMap::new(),
            strokes_shown: Vec::new(),
            burning_asked: std::cell::RefCell::new(None),
            vent_kept: std::cell::RefCell::new(None),
            storms_kept: std::cell::RefCell::new(None),
            steady_kept: std::cell::RefCell::new(None),
            past_kept: std::cell::RefCell::new(None),
            cliffs: Default::default(),
            outcrops: Default::default(),
            falls: Default::default(),
            fires: Default::default(),
            airs: Default::default(),
            around: Default::default(),
            slots: HashMap::new(),
            plan: Plan::default(),
            lamp: true,
            wildlife: None,
            beasts: true,
            doorway,
            eye_was: None,
            swimming: Default::default(),
            sea_warmth_due: false,
        }
    }

    /// The number that tells a moon's face apart from the others', times ten.
    pub fn moon_salt(&self, moon: usize) -> u32 {
        (self.planet.seed % 97) as u32 * 17 + moon as u32 * 130
    }

    /// Where the planet stands in the sky, if this is one of its moons.
    pub fn home_now(&self) -> Option<heavens::HomeNow> {
        self.home
    }

    pub fn clock(&self) -> f64 {
        self.clock
    }

    /// The pull at a place at this moment, in m/s²: the world's own, with
    /// what the moons and the sun add or take. See `tc_worldgen::gravity`.
    pub fn pull_at(&self, pos: WorldPos) -> f64 {
        self.planet
            .pull()
            .felt(self.planet.radius, pos.0.normalize(), &self.sky.pulls)
    }

    /// Sets the world's time, in seconds since its first morning.
    pub fn set_clock(&mut self, clock: f64) {
        // A leap in time: the ground near lava is asked for anew at once.
        // Time merely passing does not do that, or it would be asked for
        // with every picture.
        if (clock - self.clock).abs() > 600.0 {
            self.lava_asked = f64::NEG_INFINITY;
        }
        self.clock = clock;
        // Lava lies as far as it has run by now, for all who make ground.
        self.planet.set_years(clock / 31_557_600.0);
        self.sky = match self.moon {
            Some(moon) => {
                let (sky, home) = self.heavens.from_moon(moon, clock);
                self.home = Some(home);
                sky
            }
            None => self.heavens.at(clock),
        };
        self.sun = self.sky.sun;
    }

    /// Towards the light that stands in no chart, from an eye, and as long as it is bright. (A
    /// little brighter while it hangs. It has its own light: no shadow puts it out.)
    fn stranger(&self, eye: WorldPos) -> glam::Vec3 {
        if self.no_sky() {
            return glam::Vec3::ZERO;
        }
        let now = self.stranger_now();
        let bright = 3.0 + 1.5 * now.hangs;
        let at = self.watched.place(now.at, self.time);
        ((at - eye.0).normalize() * bright).as_vec3()
    }

    /// Where it should be, watched or not.
    fn stranger_now(&self) -> tc_worldgen::heavens::stranger::Now {
        Stranger::new(&self.heavens, self.planet.gate().up).at(self.clock)
    }

    /// Tells whether one who is in this world looks at that light now: near enough along his
    /// sight, by night, and with no hill before it. (Clouds are not asked.) Call it once a
    /// frame for each; `who` is a number of his own, and `sight` the degrees that his
    /// picture is high.
    pub fn watches(&mut self, who: u64, eye: WorldPos, forward: DVec3, sight: f64) {
        let truth = self.stranger_now().at;
        let up = eye.0.normalize();
        let to = (self.watched.place(truth, self.time) - eye.0).normalize();
        let already = self.watched.watches(who);
        let looks = !self.no_sky()
            && looked_at(forward, to, sight, already)
            && self.sun.dot(up) < -0.05
            && self.darkness(eye) < 0.5
            && (0..10).all(|k| {
                let at = eye.0 + to * 60.0 * 2.0_f64.powi(k);
                self.planet.height(at.normalize(), 60.0).value < at.length() - self.planet.radius
            });
        self.watched.looks(who, looks, truth, self.time);
    }

    /// Whether stars stand over a place that the star chart tells of: on the planet and
    /// under its open sky. (A moon's sky is turned another way.)
    pub fn charted(&self) -> bool {
        !self.no_sky()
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
        if let Some(home) = self.home {
            // Only the planet covers the sun here for long.
            let to = home.center - pos.0;
            let apart = to.angle_between(self.sun);
            let disc = (self.home_radius / to.length()).asin();
            let sun = self.heavens.sun_size();
            return ((apart - disc + sun) / (2.0 * sun)).clamp(0.0, 1.0);
        }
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

    /// How much mist lies in the air here, by the climate, the hour and the
    /// weather, and the height of the land that it lies on: valleys fill, and a
    /// peak stands out of it.
    fn mist(&self, up: DVec3) -> (f32, f32) {
        const APART: f64 = 25_000.0;
        let floor = (self.broad_ground(up)).min(self.planet.unwatered(up, 2000.0).value.max(0.0));
        let here = self.planet.climate(up, floor as f32);
        let east = up.cross(DVec3::Y).try_normalize().unwrap_or(DVec3::X);
        let north = up.cross(east);
        let sea = (0..8)
            .filter(|k| {
                let (s, c) = (f64::from(*k) * std::f64::consts::FRAC_PI_4).sin_cos();
                let at = up + (east * s + north * c) * (APART / self.planet.radius);
                self.planet.unwatered(at.normalize(), 5000.0).value < 0.0
            })
            .count();
        let sun = |clock: f64| self.heavens.sun_at(clock).dot(up);
        let air = tc_worldgen::weather::Air {
            warmth: f64::from(here.warmth) + self.heavens.season_warmth(up, self.clock),
            rain: f64::from(here.rain),
            sea: sea as f64 / 8.0,
            floor,
            sun: sun(self.clock),
            rises: sun(self.clock + 600.0) > sun(self.clock),
            wind: self.breeze(up).length(),
            falls: f64::from(self.rain),
        };
        (air.mist() as f32, floor as f32)
    }

    /// Metres above the sea of the land around a place, broadly taken: the
    /// mean of five points some 30 km apart, each without detail finer than
    /// 60 km. A plateau counts, a peak does not. Clouds ride up by it.
    fn broad_ground(&self, up: DVec3) -> f64 {
        const APART: f64 = 30_000.0;
        let east = up.cross(DVec3::Y).try_normalize().unwrap_or(DVec3::X);
        let north = up.cross(east);
        let step = APART / self.planet.radius;
        [DVec3::ZERO, east, -east, north, -north]
            .iter()
            .map(|d| {
                let at = (up + *d * step).normalize();
                self.planet.height(at, 2.0 * APART).value.max(0.0)
            })
            .sum::<f64>()
            / 5.0
    }

    /// The first time from now at which the sun stands at a height over a
    /// place, given by its sine, on its way up or down. By night the green
    /// moon must be up as well, if there is such a night within a year.
    pub fn clock_when(&self, up: DVec3, height: f64, rising: bool) -> f64 {
        let step = 300.0;
        let sine = |c: f64| self.heavens.at(c).sun.dot(up);
        let times = |i: u32| self.clock + f64::from(i) * step;
        let fits = |c: f64| {
            let (now, next) = (sine(c), sine(c + step));
            let passes = (now - height) * (next - height) <= 0.0;
            let moon = || {
                let sky = self.heavens.at(c);
                sky.moons.first().is_none_or(|m| {
                    let towards = (m.center - up * self.planet.radius).normalize();
                    (0.25..0.85).contains(&towards.dot(up)) && m.lit > 0.4
                })
            };
            passes && (next > now) == rising && (height >= 0.0 || moon())
        };
        (0..100_000)
            .map(times)
            .find(|c| fits(*c))
            .unwrap_or(self.clock)
    }

    /// High on the way to the mountains, looking at them: for judging how
    /// their shadows fall.
    pub fn slope(&self) -> Camera {
        let (foot, yaw) = self.valley;
        let frame = LocalFrame::on_sphere(foot, self.planet.radius);
        let (s, c) = yaw.to_radians().sin_cos();
        let on =
            (foot + (frame.north * c + frame.east * s) * (9.0e3 / self.planet.radius)).normalize();
        let own = LocalFrame::on_sphere(on, self.planet.radius);
        let ground = self.true_height(on);
        Camera::new(&own, own.at(0.0, 0.0, ground + 700.0), yaw, -9.0, 50.0)
    }

    /// A spot in a clearing of a wood, or of a forest of fungi, looking
    /// towards the evening sun: for judging light under trees.
    pub fn find_wood(&self, kind: Wood) -> Option<Camera> {
        let r = self.planet.radius;
        let level = (0..PatchId::MAX_LEVEL).find(|l| {
            let widest = PatchId::spacing(*l, PATCH_CELLS) * f64::from(PATCH_CELLS) * r;
            widest <= flora::widest_patch(r) * 1.01
        })?;
        (0..20_000)
            .map(|i| {
                let y = 1.0 - (2.0 * f64::from(i) + 1.0) / 20_000.0;
                let flat = (1.0 - y * y).sqrt();
                let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
                DVec3::new(flat * c, y, flat * s)
            })
            .filter(|d| {
                let h = self.height(*d, 500.0);
                (30.0..900.0).contains(&h)
            })
            .filter(|d| {
                let c = self.planet.climate(*d, self.height(*d, 500.0) as f32);
                let mild = (6.0..22.0).contains(&c.warmth) && c.strange < 0.3;
                match kind {
                    Wood::Dense => mild && c.warmth < 18.0 && c.rain > 0.55,
                    Wood::Sparse => mild && (0.36..0.66).contains(&c.rain),
                    Wood::Fungal => c.strange > 0.66 && c.rain > 0.62 && c.pocket < 0.45,
                }
            })
            .find_map(|d| {
                let id = PatchId::containing(d, level);
                let patch = PatchData::generate(&self.planet, id);
                let caps = patch
                    .plants
                    .iter()
                    .filter(|p| p.kind().build == flora::Build::Cap)
                    .count();
                let enough = match kind {
                    Wood::Dense => patch.plants.len() >= 60,
                    Wood::Sparse => (6..34).contains(&patch.plants.len()),
                    Wood::Fungal => caps >= 25,
                };
                if !enough {
                    return None;
                }
                // In the widest gap near the middle of the patch.
                let up = patch.center.normalize();
                let frame = LocalFrame::on_sphere(up, r);
                let trunks: Vec<DVec3> = patch
                    .plants
                    .iter()
                    .map(|p| glam::Vec3::from(p.offset).as_dvec3())
                    .collect();
                let gap = |at: DVec3| {
                    trunks
                        .iter()
                        .map(|t| (*t - at - up * (*t - at).dot(up)).length())
                        .fold(f64::MAX, f64::min)
                };
                let spot = (-10..=10)
                    .flat_map(|a| (-10..=10).map(move |b| (a, b)))
                    .map(|(a, b)| {
                        frame.east * f64::from(a) * 1.5 + frame.north * f64::from(b) * 1.5
                    })
                    .max_by(|a, b| gap(*a).total_cmp(&gap(*b)))
                    .filter(|spot| gap(*spot) > 5.5)?;
                let stand = (patch.center + spot).normalize();
                let own = LocalFrame::on_sphere(stand, r);
                let ground = self.height(stand, FINEST_SPACING).max(0.0);
                // Single trees are looked at with the light from the side.
                let aside = if kind == Wood::Sparse { 65.0 } else { 0.0 };
                Some(Camera::new(
                    &own,
                    own.at(0.0, 0.0, ground + EYE_HEIGHT),
                    self.sun_yaw(&own) + aside,
                    if aside > 0.0 { 1.0 } else { 6.0 },
                    5.0,
                ))
            })
    }

    /// Three metres from the trunk of a well-grown tree of a kind, with the
    /// morning sun from the side: for judging its bark.
    pub fn find_trunk(&self, kind: &str) -> Option<Camera> {
        let wanted = flora::KINDS.iter().find(|k| k.name == kind)?;
        let r = self.planet.radius;
        let level = (0..PatchId::MAX_LEVEL).find(|l| {
            let widest = PatchId::spacing(*l, PATCH_CELLS) * f64::from(PATCH_CELLS) * r;
            widest <= flora::widest_patch(r) * 1.01
        })?;
        let within = |span: [f32; 4], x: f32| (span[1]..span[2]).contains(&x);
        (0..40_000)
            .map(|i| {
                let y = 1.0 - (2.0 * f64::from(i) + 1.0) / 40_000.0;
                let flat = (1.0 - y * y).sqrt();
                let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
                DVec3::new(flat * c, y, flat * s)
            })
            .filter(|d| {
                let h = self.height(*d, 500.0);
                let c = self.planet.climate(*d, h as f32);
                (5.0..2500.0).contains(&h)
                    && within(wanted.warmth, c.warmth)
                    && within(wanted.rain, c.rain)
                    && c.rain > 0.5
                    && c.strange < 0.35
            })
            .take(300)
            .find_map(|d| {
                let id = PatchId::containing(d, level);
                let patch = PatchData::generate(&self.planet, id);
                let tree = patch
                    .plants
                    .iter()
                    .find(|p| p.kind().name == kind && p.height > 0.6 * wanted.tallest)?;
                let foot = patch.center + glam::Vec3::from(tree.offset).as_dvec3();
                let up = foot.normalize();
                let frame = LocalFrame::on_sphere(up, r);
                let trunk = 0.5 * f64::from(tree.height / wanted.slender);
                let yaw = self.sun_yaw(&frame) + 40.0;
                let (s, c) = yaw.to_radians().sin_cos();
                let ahead = frame.north * c + frame.east * s;
                let stand = (foot - ahead * (2.6 + 2.2 * trunk)).normalize();
                let own = LocalFrame::on_sphere(stand, r);
                let ground = self.height(stand, FINEST_SPACING).max(0.0);
                let eye = own.at(0.0, 0.0, ground + EYE_HEIGHT);
                Some(Camera::new(&own, eye, yaw, 4.0, 2.0))
            })
    }

    /// Heading of the evening sun, a little to its side.
    fn sun_yaw(&self, frame: &LocalFrame) -> f64 {
        let sky = self.heavens.at(self.clock_when(frame.up, 0.17, true));
        sky.sun
            .dot(frame.east)
            .atan2(sky.sun.dot(frame.north))
            .to_degrees()
            + 25.0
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
        self.wildlife = None;
        self.ash_kept.set(None);
        *self.vent_kept.borrow_mut() = None;
        *self.storms_kept.borrow_mut() = None;
        *self.steady_kept.borrow_mut() = None;
        self.past_kept.take();
        // The weather is this planet's: its seed, and what lies under it.
        self.weather = Weather::new(weather::Settings {
            seed,
            ..self.weather.settings
        })
        .over(under_the_weather(&self.planet));
        self.sea_warmth_due = true;
        self.streamer = Streamer::new(self.planet.clone(), self.settings);
        for (_, slot) in self.slots.drain() {
            self.renderer.remove_patch(slot);
        }
        self.lamps.clear();
        self.trunks.clear();
        self.cliffs.clear(&mut self.renderer);
        self.outcrops.clear(&mut self.renderer);
        self.falls.clear(&mut self.renderer);
        self.fires.clear(&mut self.renderer);
        self.renderer.forget_shade();
        self.plan = Plan::default();
        self.find_places();
    }

    /// Collects finished ground, drops forgotten ground and decides what to
    /// draw. Call once per frame. `now` is a clock in seconds.
    pub fn update(&mut self, gpu: &Gpu, camera: WorldPos, now: f64) {
        self.lava(camera, now);
        self.drift_clouds(camera, now);
        self.update_with(gpu, camera, now, UPLOADS_PER_FRAME);
    }

    /// What the beasts are to be asked for, seen from there.
    pub fn asks_beasts(&self, eye: WorldPos, forward: DVec3, now: f64) -> crate::wildlife::Asked {
        let up = eye.0.normalize();
        let going = match self.eye_was {
            Some((was, then)) if now > then => (eye.0 - was) / (now - then),
            _ => DVec3::ZERO,
        };
        crate::wildlife::Asked {
            at: now,
            hour: self.local_time(eye) as f32,
            eye: eye.0,
            forward,
            high: self.place(eye).height,
            going,
            wind: self.breeze(up),
            warmer: Moment::new(
                &self.planet,
                &self.heavens,
                self.clock,
                up,
                eye.0.length() - self.planet.radius,
                self.overhead(up),
            )
            .swing(),
            season: self.heavens.season_warmth(up, self.clock),
            year: self.heavens.years(self.clock),
            den: self
                .cliffs
                .cave(eye.0)
                .filter(|_| self.darkness(eye) > 0.3)
                .and_then(|cave| {
                    let flood = (self.flood_now > 0.15).then(|| cave.foot() + self.flood_now);
                    let mut den = crate::dens::Den::next_to(cave, eye.0)?;
                    den.flood = flood;
                    Some(den)
                }),
        }
    }

    /// The beasts of this moment: takes over those that are ready and asks
    /// for the next. Call once per frame; `now` is a clock in seconds.
    pub fn beasts(&mut self, gpu: &Gpu, eye: WorldPos, forward: DVec3, now: f64) {
        let asked = self.asks_beasts(eye, forward, now);
        self.eye_was = Some((eye.0, now));
        // Nor does anyone see them from deep under the ground.
        let up = eye.0.normalize();
        let over_sea = eye.0.length() - self.planet.radius;
        // (In a hole high in a cliff, as the great bird's lair is, one is under the
        // ground and yet in the open.)
        let in_wall = (self.cliffs.at(eye.0)).is_some_and(|h| h.wall.cave.is_none());
        let buried = !in_wall && self.planet.height(up, 12.0).value - over_sea > 60.0;
        let near = asked.high < crate::wildlife::TOO_HIGH && !buried || asked.den.is_some();
        if self.below || self.moon.is_some() || !self.beasts || !near {
            self.shining.clear();
            self.damp = Default::default();
            self.show(Default::default(), eye);
            return;
        }
        let wildlife = self
            .wildlife
            .get_or_insert_with(|| crate::wildlife::Wildlife::new(&self.planet));
        let (skins, new) = wildlife.turn(asked);
        let herd = std::mem::take(&mut wildlife.last.herd);
        if new {
            self.shining = std::mem::take(&mut wildlife.last.lamps);
            self.damp = wildlife.last.damp;
        }
        let born = wildlife.last.known > 0;
        if let Some(skins) = skins {
            self.dress(gpu, skins);
        }
        if new || !born {
            self.show(herd, eye);
        } else {
            self.look_through(eye);
        }
    }

    /// What light those make that live near by, and what air it is there.
    pub fn shone_on(&mut self, lamps: Vec<SmallLamp>, damp: tc_render::Damp) {
        self.shining = lamps;
        self.damp = damp;
    }

    /// Tells the renderer what the gate's arch and these beasts look like.
    pub fn dress(&mut self, gpu: &Gpu, beasts: Vec<tc_render::Kind>) {
        let mut all = vec![self.doorway.arch(self.planet.seed)];
        all.extend(beasts);
        self.renderer.set_beasts(gpu, &all);
    }

    /// Puts these beasts into the picture, and the gate where it stands.
    pub fn show(&mut self, mut herd: tc_render::Herd, eye: WorldPos) {
        if herd.bodies.is_empty() && herd.many.is_empty() && herd.dyed.is_empty() {
            herd.from = eye.0;
        }
        // (The world beneath has no gate.)
        let arch = self.doorway.placed(herd.from, self.planet.radius);
        if let Some(arch) = arch.filter(|_| !self.below) {
            herd.many.push((crate::gates::ARCH, vec![arch]));
        }
        self.renderer.set_herd(herd);
        self.look_through(eye);
    }

    /// The middle of the gate's mouth, how wide that is to its rim, and east,
    /// up and north where it stands.
    pub fn gate(&self) -> (DVec3, f64, [DVec3; 3]) {
        let gate = &self.doorway;
        (
            gate.middle(self.planet.radius),
            gate.mouth_radius(),
            gate.bearings(),
        )
    }

    /// Where someone comes out, and how he then heads and moves, who goes into
    /// this world's gate at `from`, counted from the middle of its mouth.
    pub fn beyond_gate(&self, there: &PlanetWorld, from: DVec3, camera: &Camera) -> Camera {
        let (middle, mouth, _) = there.gate();
        let turn = |v: DVec3| self.doorway.through(&there.doorway, from, v);
        let at = middle + turn(from).0.normalize_or_zero() * mouth * 1.02;
        let up = at.normalize();
        // On his feet, not in the floor.
        let floor = there.planet.radius + there.true_height(up) + crate::camera::EYE_HEIGHT;
        let at = up * at.length().max(floor);
        camera.carried(WorldPos(at), up, |v| turn(v).1)
    }

    /// The mouth of the gate as it is seen from there.
    fn look_through(&mut self, eye: WorldPos) {
        let mouth = if self.below {
            None
        } else {
            (self.doorway).mouth(&self.planet, &self.heavens, self.clock, eye.0)
        };
        self.renderer.set_mouth(mouth);
    }

    /// To beasts of that kind, or of any: a camera twelve metres off, on foot.
    pub fn beast_watch(
        &self,
        pos: WorldPos,
        kind: Option<tc_worldgen::beast::acts::Kind>,
    ) -> Option<(Camera, String)> {
        let near = pos.0.normalize();
        let (up, kind) = crate::wildlife::found(&self.planet, near, kind)?;
        let camera = self.stand_before(&Some(up), 12.0)?;
        Some((
            camera,
            format!("{}s live here", crate::wildlife::name(kind)),
        ))
    }

    /// So many metres south of a place on the ground, looking at it.
    pub fn stand_before(&self, place: &Option<DVec3>, metres: f64) -> Option<Camera> {
        let up = (*place)?;
        let frame = LocalFrame::on_sphere(up, self.planet.radius);
        let stand = (up - frame.north * (metres / self.planet.radius)).normalize();
        let frame = LocalFrame::on_sphere(stand, self.planet.radius);
        let eye = self.true_height(stand) + EYE_HEIGHT;
        let down = (eye - self.true_height(up) - 0.6)
            .atan2(metres)
            .to_degrees();
        let at = frame.at(0.0, 0.0, eye);
        Some(Camera::new(&frame, at, 0.0, -down, 4.0))
    }

    /// How many beasts there are, what they cost, and how the nearest is.
    pub fn beasts_note(&self) -> String {
        match &self.wildlife {
            Some(w) if self.beasts && w.last.known > 0 => format!(
                "{} beasts about, {} known. {}",
                w.last.alive, w.last.known, w.last.note
            ),
            _ => String::new(),
        }
    }

    /// Lets the clouds go with the wind for the time since the last frame.
    /// Each sheet goes with the weather's wind at its own height, where the
    /// camera stands: the same wind that bends a volcano's plume and drives
    /// the sea. The way is summed, so that a change of wind turns the clouds
    /// and does not throw them across the sky.
    fn drift_clouds(&mut self, camera: WorldPos, now: f64) {
        let passed = (now - self.drifted).clamp(0.0, 0.25);
        self.drifted = now;
        if passed.is_nan() || passed <= 0.0 || self.no_sky() {
            return;
        }
        let up = camera.0.normalize();
        let storms = self.storms();
        let rough = self.rough(up);
        let (reach, lift) = (self.planet.pull().reach(), self.broad_ground(up));
        for (way, high) in self.drifts.iter_mut().zip(tc_render::CLOUD_SHEETS) {
            let high = f64::from(high) * reach + lift;
            *way += self.weather.wind_at(up, &storms, high, rough) * passed;
        }
        // A twentieth of the wind above it.
        self.skims =
            (self.skims + self.breeze(up) * (0.05 * passed)).rem_euclid(DVec3::splat(1024.0));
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
                        river: v.river,
                        mud: v.mud,
                        blown: v.blown,
                        burnt: v.burnt,
                    })
                })
                .collect();
            let plants: Vec<(u16, PlantInstance)> = (p.plants.iter().map(instance))
                .chain(p.wood.iter().map(clump))
                .collect();
            let full = flora::cells_across(self.planet.radius, p.id)
                .is_some_and(|cells| cells <= flora::FULL_WITHIN);
            let life: Vec<(u16, PlantInstance)> = p.life.iter().map(sea_instance).collect();
            let ground = tc_render::PatchGround {
                center: WorldPos(p.center),
                vertices: &vertices,
                triangles: p.triangles.as_deref(),
                open: p.open.as_ref().map(|o| o.1.as_slice()),
            };
            let slot = self.renderer.add_patch(gpu, ground, &plants, &life, full);
            self.cliffs
                .ground_came(p.id, slot, p.open.as_ref().map(|o| &o.0));
            // Ground made anew takes the place of what stood there.
            if let Some(old) = self.slots.insert(p.id, slot) {
                self.renderer.remove_patch(old);
            }
            // (The finest ground only: nobody touches a tree from afar.)
            let near = flora::cells_across(self.planet.radius, p.id)
                .is_some_and(|c| c <= flora::HERBS_WITHIN);
            let trunks: Vec<Standing> = if near {
                let all = p.plants.iter();
                all.filter_map(|q| Standing::of(q, p.center)).collect()
            } else {
                Vec::new()
            };
            if trunks.is_empty() {
                self.trunks.remove(&p.id);
            } else {
                let far = trunks
                    .iter()
                    .map(|t| t.foot.distance(p.center) + f64::from(t.reach.max(t.tall)) * 1.15);
                let reach = far.fold(0.0, f64::max) + 2.0;
                self.trunks.insert(p.id, (p.center, reach, trunks));
            }
            let lamps = lamps_of(&p);
            if !lamps.is_empty() {
                self.lamps.insert(p.id, lamps);
            }
        }
        self.hides_ground = self.under_the_ground(camera) > LEAVES;
        self.plan = self.streamer.plan(self.over_the_floor(camera), now);
        for id in &self.plan.forget {
            self.lamps.remove(id);
            self.trunks.remove(id);
            self.cliffs.ground_went(*id);
            if let Some(slot) = self.slots.remove(id) {
                self.renderer.remove_patch(slot);
            }
        }
        let weather = &self.weather;
        self.cliffs.update(
            gpu,
            &mut self.renderer,
            &self.planet,
            |up| weather.belt_wind(up),
            camera.0,
        );
        self.flood_the_cave(gpu, camera, now);
        // What is solid here stands in the wind.
        let up = camera.0.normalize();
        let blows = self.breeze(up);
        let high = camera.0.length() - self.planet.radius - self.planet.height(up, 30.0).value;
        let high = if self.no_sky() { f64::MAX } else { high };
        let open = !self.no_sky();
        self.falls
            .update(gpu, &mut self.renderer, &self.planet, camera.0, open);
        self.strike(camera);
        self.fires.take_in(gpu, &mut self.renderer, self.time);
        // (A stroke may have lit one: its smoke and ash are asked for anew,
        // not when what is known of fires afar is a minute and a half old.)
        if self.fires.struck_now(self.time)
            && let Some(kept) = self.burning_kept.borrow_mut().as_mut()
        {
            kept.1 = f64::MIN;
        }
        if self.fires.due(now) {
            // (The trees that stand close by: fire climbs each for itself.)
            let trees: Vec<(DVec3, f32, f32, u16)> = (self.trunks.values())
                .flat_map(|(_, _, all)| all.iter().map(|t| (t.foot, t.tall, t.reach, t.shape)))
                .filter(|t| t.1 >= 2.5)
                .collect();
            let radius = self.planet.radius;
            let storms = (self.storms().iter())
                .map(|s| (s.center, s.radius / radius, s.strength))
                .collect();
            // (Rain that is asked for falls on a fire as a storm's does:
            // steady rain some 6 mm an hour, a thunderstorm's hard.)
            let falls = f64::from(self.rain)
                * match self.asked {
                    Asked::Rain => 0.6,
                    Asked::Thunderstorm => 1.0,
                    _ => 0.0,
                };
            let sun = self.heavens.sun_at(self.clock - 7200.0);
            let sky = crate::fires::Sky { storms, falls, sun };
            self.fires.update(&self.planet, camera.0, now, trees, sky);
        }
        self.outcrops.update(
            gpu,
            &mut self.renderer,
            &self.planet,
            |up| self.weather.belt_wind(up),
            camera.0,
            open,
            0.75 / (self.settings.quality * f64::from(PATCH_CELLS)),
        );
        let (planet, cliffs, outcrops) = (&self.planet, &self.cliffs, &self.outcrops);
        let solid = || tc_worldgen::solid::Solid {
            planet: planet.clone(),
            pieces: cliffs.pieces().collect(),
            caves: cliffs.caves().to_vec(),
            rocks: planet.rocks_near(up, 75.0),
            outcrops: outcrops.near(camera.0, 75.0).cloned().collect(),
        };
        self.airs.update(
            gpu,
            &mut self.renderer,
            camera.0,
            high,
            blows,
            cliffs.count() + outcrops.near(camera.0, 40.0).count(),
            solid,
        );
        if high < 400.0 {
            self.around.update(camera.0, solid);
        }
    }

    /// Lava that is running or cooling changes the ground: what lies
    /// within sight of the camera is asked anew, every few seconds while
    /// it runs and seldom while it only cools. `now` is a clock in seconds.
    /// Whether the lava that runs is as it should be at this moment: gives
    /// how many steps it is still behind.
    pub fn lava_owed(&self) -> usize {
        let _ = &self.lava_runs;
        self.planet.live().advance(&self.planet, 0)
    }

    /// The way to this body's gate from where the watcher stands; and,
    /// if `go` is set, the watcher set down some metres short of it,
    /// looking along the line through it. Every world and every moon
    /// that can be stood on has one gate; the world's and the moon's
    /// lead to each other. Going through is not built yet.
    pub fn gate_watch(&self, pos: WorldPos, go: bool) -> (Option<Camera>, String) {
        let site = *self.planet.gate();
        let (far, bearing) = site.from(pos.0.normalize(), self.planet.radius);
        let leads = match self.moon {
            None => "the gate on the moon".to_string(),
            Some(_) => "the gate on the world".to_string(),
        };
        if !go && far > 30.0 {
            const WINDS: [&str; 8] = [
                "north",
                "north-east",
                "east",
                "south-east",
                "south",
                "south-west",
                "west",
                "north-west",
            ];
            let wind = WINDS[((bearing + 22.5) / 45.0) as usize % 8];
            let how_far = if far >= 10_000.0 {
                format!("{:.0} km", far / 1000.0)
            } else if far >= 1000.0 {
                format!("{:.1} km", far / 1000.0)
            } else {
                format!("{far:.0} m")
            };
            return (
                None,
                format!(
                    "The gate lies {how_far} to the {wind} ({bearing:.0} degrees). It leads to {leads}. Press B again to be taken there"
                ),
            );
        }
        let frame = LocalFrame::on_sphere(site.up, self.planet.radius);
        // The line through runs north; stand to the south, looking north.
        let camera = Camera::new(
            &frame,
            frame.at(0.0, -8.5, site.floor + EYE_HEIGHT),
            0.0,
            0.0,
            5.0,
        );
        (
            Some(camera),
            format!(
                "The gate. Its mouth is {:.1} m wide and shows the far place. Walk into it to go there. It leads to {leads}",
                site.gate.mouth * 2.0
            ),
        )
    }

    /// Something in play brings a rock of the belt down: one of its
    /// unlisted rocks, 300 m across, to strike 40 km east of where the
    /// watcher stands, as slowly and at as shallow a slant as the belt
    /// sends them. Gives what to tell the watcher. The ground changes when
    /// it strikes; nothing of its flight is drawn yet.
    pub fn bring_down(&mut self, up: DVec3) -> String {
        use tc_worldgen::falls::{Fall, Fate, Sky};
        use tc_worldgen::rubble::Rubble;
        let rubble = Rubble::of(&self.heavens);
        self.fallen += 1;
        let make = rubble.loose(&self.heavens, 300.0, self.fallen);
        let pull = self.planet.pull();
        let sky = Sky::of(pull);
        let east = DVec3::Y.cross(up).normalize_or(DVec3::X);
        let target = (up + east * (40_000.0 / self.planet.radius)).normalize();
        let fall = Fall::onto(
            make,
            None,
            Rubble::lands_at(&self.heavens),
            self.years(),
            target,
            std::f64::consts::FRAC_PI_2,
            20f64.to_radians(),
            pull,
            sky,
            self.planet.radius,
        );
        let seconds = fall.flight(pull, sky).lasts();
        let story = self.planet.strike(&fall, sky);
        let what = make.origin.name();
        match (story.fate, story.crater) {
            (Fate::Strikes { .. }, Some(c)) => format!(
                "A rock falls: {what}, 300 m. In {seconds:.0} s it strikes 40 km east of here and digs a crater {:.1} km wide and {:.0} m deep",
                c.width / 1000.0,
                c.depth
            ),
            (Fate::Bursts { at, .. }, _) => format!(
                "A rock falls: {what}, 300 m. In {seconds:.0} s it bursts {:.0} km up, east of here, and digs nothing",
                at / 1000.0
            ),
            _ => format!("A rock falls: {what}, 300 m"),
        }
    }

    fn lava(&mut self, camera: WorldPos, now: f64) {
        let years = self.years();
        self.planet.set_years(years);
        // Ground that a fall from the sky has dug is made anew, as ground
        // that lava has run over is.
        for (middle, reach) in self.planet.fallen().take_changed(years) {
            self.streamer.refresh(middle, reach);
        }
        self.planet.live().watch(camera.0.normalize());
        let Some(flows) = self.planet.flows() else {
            return;
        };
        let since = now - self.lava_asked;
        if (0.0..3.0).contains(&since) {
            return;
        }
        let up = camera.0.normalize();
        let within = 200_000.0 / self.planet.radius;
        let mut asked = false;
        // Lava that runs as a liquid: the ground under it was stepped on.
        for (middle, reach) in self.planet.live().take_changed() {
            if middle.angle_between(up) < reach + within {
                self.streamer.refresh(middle, reach);
                asked = true;
            }
        }
        for (middle, reach, running) in flows.changing(years) {
            if middle.angle_between(up) < reach + within
                && (running || !(0.0..30.0).contains(&since))
            {
                self.streamer.refresh(middle, reach);
                asked = true;
            }
        }
        if asked || since < 0.0 {
            self.lava_asked = now;
        }
    }

    /// Waits until everything for this camera position is ready.
    pub fn settle(&mut self, gpu: &Gpu, camera: WorldPos) {
        // Whoever waits for long says for what; and nobody waits for ever.
        let began = std::time::Instant::now();
        let mut told = 1;
        loop {
            self.update_with(gpu, camera, 0.0, 64);
            let high = camera.0.length()
                - self.planet.radius
                - self.planet.height(camera.0.normalize(), 30.0).value;
            let cliffs = self.cliffs.settled(&self.planet, camera.0, 700.0)
                && (self.no_sky()
                    || self.outcrops.settled(camera.0)
                        && self.falls.settled(camera.0)
                        && self.airs.settled(camera.0, high));
            let waited = began.elapsed().as_secs();
            if waited > 60 * told {
                told += 1;
                let what = format!(
                    "waiting for {waited} s: {} patches missing, {} late, cliffs {}",
                    self.plan.missing,
                    self.plan.late,
                    if cliffs { "ready" } else { "not ready" }
                );
                eprintln!("{what}");
                assert!(waited < 1800, "{what}");
            }
            // (Asking takes in what a worker has found.)
            let _ = self.burning_afar(camera.0.normalize());
            let fires = self.fires.settled() && self.burning_asked.borrow().is_none();
            if self.plan.missing == 0 && self.plan.late == 0 && cliffs && fires {
                // Once more, with a later clock, so that nothing is still fading in.
                self.update_with(gpu, camera, 1.0e6, usize::MAX);
                return;
            }
            // The ground goes to the card in portions, each waited for. All of
            // it at once is more than a gigabyte, and Windows takes a card
            // that is busy with that for one that hangs.
            gpu.queue.submit([]);
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    /// The nearest things that glow, on the patches being drawn.
    /// And whether the last of them is the torch that one carries.
    fn lights(&self, camera: WorldPos) -> (Vec<SmallLamp>, bool) {
        const FARTHEST: f64 = 160.0;
        // What lives under the sky shines only when there is little light, as
        // its own flesh does (`fs_plant`): by the same rule.
        let high = self.sun.dot(camera.0.normalize());
        let day = ((high + 0.05) / 0.31).clamp(0.0, 1.0);
        let dusk = (1.0 - day * day * (3.0 - 2.0 * day)) as f32;
        let mut near: Vec<(f64, SmallLamp)> = self
            .plan
            .draw
            .iter()
            .filter_map(|s| self.lamps.get(&s.id))
            .flatten()
            .filter(|_| dusk > 0.02)
            .map(|l| SmallLamp {
                color: l.color * dusk,
                ..*l
            })
            .chain(self.cliffs.lamps().copied())
            .chain(self.shining.iter().copied())
            // Fire lights what is about it, and never steadily: each
            // stretch of flames trembles for itself. Beside the sun it is
            // worth little (see `fires.rs`).
            .chain(
                self.fires
                    .lamps()
                    .iter()
                    .enumerate()
                    .map(|(k, (l, by_day))| {
                        let tremble = Flame::at(self.time * 1.7 + k as f64 * 7.3).color.x;
                        SmallLamp {
                            color: l.color * tremble * (dusk + (1.0 - dusk) * by_day),
                            ..*l
                        }
                    }),
            )
            .map(|l| (l.at.0.distance(camera.0), l))
            .filter(|(away, _)| *away < FARTHEST)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(tc_render::MAX_LIGHTS - 1);
        // The last few fade, so that none goes out at once.
        let end = near.last().map_or(FARTHEST, |l| l.0.min(FARTHEST));
        let mut all: Vec<SmallLamp> = near
            .into_iter()
            .map(|(away, mut l)| {
                l.color *= ((end - away) / (0.25 * end)).clamp(0.02, 1.0) as f32;
                l
            })
            .collect();
        // Whoever walks where no light comes carries one.
        let dark = self.darkness(camera) as f32;
        if dark > 0.02 {
            let up = camera.0.normalize();
            let side = up.any_orthonormal_vector();
            let flame = Flame::at(self.time);
            all.push(SmallLamp {
                // (Held out to one side, so that what is cut shows its shade.)
                at: camera.offset(up * 0.30 + side * 0.65 + flame.sways),
                reach: 44.0,
                color: flame.color * 17.0 * dark,
            });
        }
        (all, dark > 0.02)
    }

    /// Lights and water around a camera, now.
    pub fn conditions(&self, camera: WorldPos) -> Conditions {
        let (lights, torch) = self.lights(camera);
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
            // The one we stand on is not in the sky.
            .filter(|(i, _)| self.moon != Some(*i) && self.left_for != Some(*i))
            .map(|(i, (m, now))| MoonView {
                center: WorldPos(now.center),
                radius: m.radius as f32,
                turn: [now.turn.x_axis, now.turn.y_axis, now.turn.z_axis].map(|a| a.as_vec3()),
                lit: now.lit as f32,
                air: m.row.air as f32,
                water: m.row.water as f32,
                ice: m.row.ice as f32,
                fire: m.fire() as f32,
                seed: self.moon_salt(i) as f32 * 0.1,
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
            shading: self.shading,
            lights,
            burning: self.fires.burning().to_vec(),
            // Hot air trembles over each knot of flames close by, the
            // higher and the more the greater its flames.
            heat: (self.fires.lamps().iter())
                .filter(|(l, _)| l.reach <= 60.0)
                .map(|(l, _)| (l.at, 0.3 * l.reach, (l.color.x / 30.0).clamp(0.2, 1.0)))
                .collect(),
            // And over ground that the sun has made much hotter than the
            // air: from 4 degrees more, fully at 14, and only where the
            // ground is hot to the touch. (By the world's own warmth: bare
            // ground at noon in its deserts comes to some 43 degrees under
            // air of 32.)
            // (Not beside a fire: that is the fire's own air, told above.)
            steams: self.fires.steams().to_vec(),
            struck: (self.fires.stroke(self.time).into_iter())
                .chain(self.strokes_shown.iter().copied())
                .take(tc_render::STRUCK)
                .collect(),
            mirage: if self
                .fires
                .nearest_flames(camera.0)
                .is_some_and(|f| f.1 < 300.0)
            {
                0.0
            } else {
                self.warmth(camera).map_or(0.0, |w| {
                    let much = (((w.ground - w.air - 4.0) / 10.0).clamp(0.0, 1.0)
                        * ((w.ground - 30.0) / 10.0).clamp(0.0, 1.0))
                        as f32;
                    if std::env::var_os("TC_FIRE_SAY").is_some() {
                        eprintln!(
                            "ground {:.0}, air {:.0}: trembles {much:.2}",
                            w.ground, w.air
                        );
                    }
                    much
                })
            },
            torch,
            dark: self.darkness(camera) as f32,
            deep: self.wonder(camera) as f32,
            roof: if self.below {
                tc_worldgen::beneath::ROOF as f32
            } else {
                0.0
            },
            drowned: self.drowned(camera),
            damp: self.damp,
            // (And the steam of a fire on which it rains, which lies in the
            // air about it as mist does: up to half again a damp day's.)
            mist: {
                let (much, floor) = self.mist(up);
                (much + 1.5 * self.fires.steamy(camera.0) as f32, floor)
            },
            lake: (self.cliffs.cave(camera.0))
                .filter(|_| !self.below)
                .and_then(|cave| crate::dens::lake(cave, camera.0, self.planet.radius))
                // (Under a flood there is no lake: `cave_water`.)
                .filter(|lake| f64::from(lake.high) > f64::from(self.drowned(camera).1) + 0.2),
            skip: self.skip,
            sky_size: self.sky_size as f32,
            squares: self.squares,
            weather: self.weather_view(self.broad_ground(up) as f32),
            pull: self.planet.pull().get() as f32,
            fall: self.fall(camera),
            vent: self.vent(camera),
            moons,
            rubble: RubbleView {
                axis: self.sky.orbit_axis.as_vec3(),
                // Repeats after a hundred orbits, where the rings of rocks fit again.
                gone_around: around.rem_euclid(turn * 100.0) as f32,
            },
            turn: self.sky.turn,
            stars: self.heavens.stars.salt,
            stranger: self.stranger(camera),
            look: self.look,
            retro: self.retro,
            lines: self.lines,

            body: self.moon.map(|i| {
                let m = &self.heavens.moons[i];
                tc_render::BodyView {
                    seed: self.moon_salt(i) as f32 * 0.1,
                    radius: m.radius as f32,
                    air: m.row.air as f32,
                    water: m.row.water as f32,
                    ice: m.row.ice as f32,
                    fire: m.fire() as f32,
                }
            }),
            home: self.home_view(camera),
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
            breeze: self.breeze(up).as_vec3(),
            skims: self.skims.as_vec3(),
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

    /// The planet, for drawing: below us, or a portrait in the sky.
    fn home_view(&self, camera: WorldPos) -> tc_render::HomeView {
        let mut view = tc_render::HomeView {
            center: WorldPos(DVec3::ZERO),
            radius: self.home_radius as f32,
            right: glam::Vec3::ZERO,
            up: glam::Vec3::ZERO,
            lit: 0.0,
        };
        if let Some(home) = self.home {
            let to = home.center - camera.0;
            let half = crate::away::half_angle(self.home_radius, to.length()).tan();
            // The same axes as the view that the portrait is painted by.
            let right = to.normalize().cross(DVec3::Y).normalize();
            let up = right.cross(to.normalize());
            view.center = WorldPos(home.center);
            view.right = (right / half).as_vec3();
            view.up = (up / half).as_vec3();
            view.lit = home.lit as f32;
        }
        view
    }

    /// The wind along the ground at a place, in m/s.
    fn storms(&self) -> std::sync::Arc<[weather::Storm]> {
        if let Some((clock, storms)) = &*self.storms_kept.borrow()
            && *clock == self.clock
        {
            return storms.clone();
        }
        let storms: std::sync::Arc<[weather::Storm]> = self.weather.storms(self.clock).into();
        *self.storms_kept.borrow_mut() = Some((self.clock, storms.clone()));
        storms
    }

    pub fn breeze(&self, up: DVec3) -> DVec3 {
        // The wind of this ground at the height where it is felt, with its
        // gusts: slack in a wood, hard on a shore, never even.
        let rough = self.rough(up);
        let (swell, swing) = self.weather.gust(up, self.clock, rough);
        let even = self.weather.wind_at(up, &self.storms(), 10.0, rough);
        let wind = (even * swing.cos() + up.cross(even) * swing.sin()) * swell;
        if let Some(fast) = self.blown {
            return even.try_normalize().unwrap_or(DVec3::Y.cross(up)) * fast;
        }
        // A thunderstorm that was asked for brings its own wind.
        if self.asked == Asked::Thunderstorm && wind.length() < 13.0 {
            return wind.try_normalize().unwrap_or(DVec3::Y.cross(up)) * 13.0;
        }
        wind
    }

    /// How rough the ground at a place is to the wind, as a length in metres.
    fn rough(&self, up: DVec3) -> f64 {
        let height = self.planet.height(up, 500.0).value;
        let here = self.planet.climate(up, height.max(0.0) as f32);
        tc_worldgen::weather::roughness(height, f64::from(here.rain))
    }

    /// The world's own time in years, as its volcanoes count it.
    fn years(&self) -> f64 {
        self.clock / 31_557_600.0
    }

    /// The ash over a place, from whatever makes it: what falls, what lies,
    /// and what has become a layer in the ground. Volcanoes and fires that
    /// burn now; and what two of them let fall at once adds up (the owner:
    /// "if a volcano erupts while a wildfire's going it should add to the
    /// intensity of ash rains", "two sources of ash add up").
    fn ash(&self, up: DVec3) -> tc_worldgen::volcano::Ash {
        let mut ash = self.ash_of_volcanoes(up);
        let burnt = self.ash_of_fires(up);
        ash.falls = (ash.falls + burnt).min(1.0);
        // (A fire's ash is light and little: a dusting while it falls.)
        ash.lies = (ash.lies + 0.25 * burnt).min(1.0);
        ash
    }

    /// Lets the strokes of lightning come to ground that are due about the
    /// eye (`strokes.rs`): each is handed to the fires once, the moment it
    /// begins, and shown as a bolt for as long as it lasts. A storm is as
    /// charged as it rains hard there (the weather's storms, as the fires
    /// are told of them, or a thunderstorm that was asked for), and not at
    /// all where it is cold: lightning is made by ice aloft over warm air.
    fn strike(&mut self, camera: WorldPos) {
        let radius = self.planet.radius;
        let time = self.time;
        let storms: Vec<(DVec3, f64, f64)> = (self.storms().iter())
            .map(|s| (s.center, s.radius / radius, s.strength))
            .collect();
        let thunder = match self.asked {
            Asked::Thunderstorm => f64::from(self.rain),
            _ => 0.0,
        };
        let smooth = |a: f64, b: f64, x: f64| {
            let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        self.strokes_shown.clear();
        if storms.is_empty() && thunder <= 0.0 {
            self.strokes_seen.clear();
            return;
        }
        let planet = &self.planet;
        let (heavens, clock) = (&self.heavens, self.clock);
        let all = crate::strokes::about(radius, camera.0, time, |at| {
            let high = planet.height(at, 30.0).value.max(0.0);
            let here = planet.climate(at, high as f32);
            let warm = f64::from(here.warmth) + heavens.season_warmth(at, clock);
            let storm = storm_rain(storms.iter().copied(), at, here.rain);
            smooth(0.62, 0.92, storm).max(thunder) * smooth(4.0, 12.0, warm)
        });
        self.strokes_seen
            .retain(|_, s| s.0 > time - 3.0 * crate::strokes::BEAT);
        for stroke in all {
            if stroke.began > time {
                continue;
            }
            let place = if let Some(known) = self.strokes_seen.get(&stroke.id) {
                known.1
            } else {
                let high = self.planet.height(stroke.at, 2.0).value.max(0.0);
                let place = stroke.at * (radius + high);
                self.strokes_seen.insert(stroke.id, (stroke.began, place));
                self.fires.strike(stroke.at);
                place
            };
            let since = time - stroke.began;
            if since < crate::strokes::SHOWN {
                self.strokes_shown.push((WorldPos(place), since as f32));
            }
        }
        let near = |s: &(WorldPos, f32)| s.0.0.distance_squared(camera.0);
        self.strokes_shown
            .sort_by(|a, b| near(a).total_cmp(&near(b)));
        self.strokes_shown.truncate(tc_render::STRUCK);
    }

    /// The fires that burn now as far off as their smoke is seen and their
    /// ash falls. One sees the smoke of a great fire from 200 km and more;
    /// here they are looked for within `SMOKE_SEEN`. The same for a minute
    /// and a half of the world's time and eight kilometres about: to look
    /// takes some 90 ms, which is too long to do often.
    fn burning_afar(&self, up: DVec3) -> Vec<tc_worldgen::burns::Burn> {
        use std::sync::mpsc::TryRecvError;
        let mut asked = self.burning_asked.borrow_mut();
        let mut kept = self.burning_kept.borrow_mut();
        match asked.as_ref().map(|hear| hear.try_recv()) {
            Some(Ok(found)) => (*kept, *asked) = (Some(found), None),
            Some(Err(TryRecvError::Disconnected)) => *asked = None,
            Some(Err(TryRecvError::Empty)) | None => {}
        }
        let fresh = kept.as_ref().is_some_and(|(at, when, _)| {
            (self.clock - when).abs() < 90.0 && at.distance(up) * self.planet.radius < 8000.0
        });
        if !fresh && asked.is_none() {
            // (By a worker: the picture does not wait for it. Until it is
            // back, what was found last holds.)
            let (tell, hear) = std::sync::mpsc::channel();
            *asked = Some(hear);
            let (planet, clock) = (self.planet.clone(), self.clock);
            std::thread::spawn(move || {
                let began = std::time::Instant::now();
                let all = planet.burning_near(up, SMOKE_SEEN);
                if std::env::var_os("TC_FIRE_SAY").is_some() {
                    eprintln!(
                        "fires afar: {} in {:.1} ms",
                        all.len(),
                        began.elapsed().as_secs_f64() * 1e3
                    );
                }
                let _ = tell.send((up, clock, all));
            });
        }
        let Some((_, _, all)) = &*kept else {
            return Vec::new();
        };
        let sun = self.heavens.sun_at(self.clock - 7200.0);
        // (A fire is as fierce as the hour lets it be, and one that rain
        // has made damp is less fierce by as much, for
        // its smoke and its ash as for its flames; one that rain has put
        // out smokes no more.)
        (all.iter())
            .map(|burn| (burn, self.fires.damp(burn)))
            .filter(|(_, damp)| *damp < 1.0)
            .map(|(burn, damp)| {
                let mut burn = burn.clone();
                burn.hot *= (1.0 - damp) * crate::fires::by_the_hour(sun.dot(burn.at));
                burn
            })
            .collect()
    }

    /// How thickly the ash of the fires that burn now falls at a place, from
    /// 0 to 1: under their smoke and before the wind of each, ever thinner
    /// and wider, as far as the wind has carried the smoke since the fire
    /// began; the more the hotter and the greater the fire. Several add up.
    fn ash_of_fires(&self, up: DVec3) -> f64 {
        let radius = self.planet.radius;
        let mut falls = 0.0;
        let storms = self.storms();
        for fire in self.burning_afar(up) {
            let run = f64::from(fire.reach[0]) * fire.share;
            if run < 15.0 {
                continue;
            }
            // (Before the wind that carries its smoke now.)
            let high = 300.0 + 3800.0 * fire.hot * (run / 600.0).min(1.0);
            let aloft = self.smoke_winds(fire.at, fire.before(), high, &storms).1;
            let before = aloft.normalize_or(fire.before());
            let flat = ((up - fire.at) * radius).reject_from(fire.at);
            let trail = smoke_trail(&fire);
            let (mut along, mut aside) = (flat.dot(before), flat.reject_from(before).length());
            // (Where its trail bends, the ash falls under the bend: see
            // `smoke_bend`.)
            let (was, turned) = self.smoke_bend(fire.at, aloft);
            if turned > 0.0 && turned < trail {
                let past = flat - before * turned;
                let beyond = past.dot(was);
                if along > turned || beyond > 0.0 {
                    let off = past.reject_from(was).length();
                    if along > turned || off < aside {
                        (along, aside) = (turned + beyond.max(0.0), off);
                    }
                }
            }
            if along < -0.8 * run || along > trail {
                continue;
            }
            let wide = 0.6 * run + 0.22 * along.max(0.0);
            let within = (1.0 - ((aside - 0.6 * wide) / (0.4 * wide)).clamp(0.0, 1.0))
                * ((along + 0.8 * run) / (0.6 * run)).clamp(0.0, 1.0)
                * (1.0 - (along / trail).clamp(0.0, 1.0));
            let great = (run / 600.0).min(1.0);
            falls += (0.25 + 0.55 * fire.hot) * (0.3 + 0.7 * great) * within;
        }
        falls.min(1.0)
    }

    /// The ash of volcanoes over a place. Each eruption's ash lies where the
    /// wind of its own days put it, and stays for as long as this place
    /// lets it (see `lingers`).
    fn ash_of_volcanoes(&self, up: DVec3) -> tc_worldgen::volcano::Ash {
        let Some(volcanoes) = self.planet.volcanoes() else {
            return Default::default();
        };
        // The same within thirty metres and a second of the world's time.
        if let Some((at, when, ash)) = self.ash_kept.get()
            && (self.clock - when).abs() < 1.0
            && at.distance(up) * self.planet.radius < 30.0
        {
            return ash;
        }
        let height = self.true_height(up);
        let here = self.planet.climate(up, height.max(0.0) as f32);
        let slope = 1.0
            - self
                .planet
                .normal(up, self.planet.height(up, 30.0))
                .dot(up)
                .clamp(0.0, 1.0);
        let storms = self.storms();
        let reach = |s: &tc_worldgen::weather::Storm| s.radius / self.planet.radius;
        let raining = storm_rain(
            storms.iter().map(|s| (s.center, reach(s), s.strength)),
            up,
            here.rain,
        );
        let site = tc_worldgen::lingers::Site {
            rain: f64::from(here.rain),
            raining,
            steep: ((slope - 0.05) / 0.15).clamp(0.0, 1.0),
            growth: here.growth(),
            wind: self
                .weather
                .wind_at(up, &storms, 10.0, self.rough(up))
                .length(),
        };
        // The weather can be asked for any moment, a past one too.
        let wind_at = |place: DVec3, years: f64| {
            let clock = years * 31_557_600.0;
            self.weather
                .wind_at(place, &self.weather.storms(clock), 10.0, self.rough(place))
        };
        let ash = volcanoes.ash_with(up, self.planet.radius, self.years(), &wind_at, &site);
        self.ash_kept.set(Some((up, self.clock, ash)));
        ash
    }

    /// The nearest living volcano, as it is to be shown: where the floor of
    /// its crater is, and how much it smokes and glows.
    fn vent(&self, camera: WorldPos) -> tc_render::VentView {
        // Which one it is and how it does is the same for a second of the
        // world's time and some way about; where it lies from here is not.
        if let Some((when, about, at, view)) = &*self.vent_kept.borrow()
            && (self.clock - when).abs() < 1.0
            && about.distance(camera.0) < 200.0
        {
            return tc_render::VentView {
                at: (*at - camera.0).as_vec3(),
                ..*view
            };
        }
        let (at, view) = self.vent_afresh(camera);
        *self.vent_kept.borrow_mut() = Some((self.clock, camera.0, at, view));
        view
    }

    fn vent_afresh(&self, camera: WorldPos) -> (DVec3, tc_render::VentView) {
        let up = camera.0.normalize();
        let when = self.years();
        let fire = self.fire_smokes(camera);
        let Some((volcanoes, (which, away))) = self
            .planet
            .volcanoes()
            .and_then(|v| Some((v, v.in_sight(up, when)?)))
        else {
            return fire.unwrap_or_default();
        };
        let m = &volcanoes.mounts[which];
        let mood = m.mood(when);
        // Beyond this its plume is below the horizon or a speck.
        if away > 600_000.0 + 1000.0 * mood.crown {
            return fire.unwrap_or_default();
        }
        // There is one plume to show. A fire that burns close by has it,
        // unless a volcano smokes in earnest nearer than a day's walk.
        if let Some(fire) = fire
            && (away > 20_000.0 || mood.smoke < 0.05)
        {
            return fire;
        }
        let high = if mood.column > 0.0 {
            (mood.column * 1000.0) as f32
        } else {
            (250.0 + 1800.0 * mood.smoke) as f32
        };
        // The wind at its foot and at the height its plume reaches.
        let storms = self.storms();
        let rough = self.rough(m.at);
        let wind = self.weather.wind_at(m.at, &storms, 10.0, rough);
        // Where its vent opens: the pit or the mound in its crater.
        let at = volcanoes.vent(which);
        let floor = self.planet.height(at, 30.0).value;
        use tc_worldgen::volcano::Within;
        let wide = volcanoes.shape(which).map_or(0.0, |s| match s.inner.kind {
            Within::Lake => 0.6 * s.inner.wide,
            Within::Pit => 0.5 * s.inner.wide,
            // Below 0 tells the drawing that it is a mound.
            Within::Dome => -s.inner.wide,
        });
        let at = at * (self.planet.radius + floor);
        let view = tc_render::VentView {
            at: (at - camera.0).as_vec3(),
            wide: wide as f32,
            smoke: mood.smoke as f32,
            glow: mood.glow as f32,
            high,
            ash: mood.ash as f32,
            crown: (mood.crown * 1000.0) as f32,
            wind: wind.as_vec3(),
            wind_high: self
                .weather
                .wind_at(m.at, &storms, f64::from(high), rough)
                .as_vec3(),
            // An eruption's cloud goes with the wind for as long as it has
            // lasted; steam is gone within a quarter of an hour.
            trail: (wind.length()
                * m.erupting(when)
                    .map_or(900.0 * mood.smoke, |e| (when - e.when) * 31_557_600.0))
            .min(VOLCANO_TRAIL) as f32,
            // (A volcano's trail is not bent yet.)
            was: glam::Vec3::ZERO,
            turned: 0.0,
        };
        (at, view)
    }

    /// The winds that carry a fire's smoke: at the ground and at the height
    /// it reaches, in m/s along the ground. The weather's, as they blow now;
    /// at the ground half the weather's and half the way the fire is driven,
    /// for the fire draws its own air.
    fn smoke_winds(
        &self,
        at: DVec3,
        before: DVec3,
        high: f64,
        storms: &[tc_worldgen::weather::Storm],
    ) -> (DVec3, DVec3) {
        let rough = self.rough(at);
        let flat = |w: DVec3| w.reject_from(at);
        let low = flat(self.weather.wind_at(at, storms, 10.0, rough));
        let aloft = flat(self.weather.wind_at(at, storms, high, rough));
        let low = (low + before * low.length().max(2.0)) * 0.5;
        let low = if low.length() < 1.0 {
            before * 2.0
        } else {
            low
        };
        let aloft = if aloft.length() < 1.5 {
            low * 1.5
        } else {
            aloft
        };
        (low, aloft)
    }

    /// Where a fire's trail of smoke bends: the way its older smoke lies, a
    /// length of 1, and metres along the trail at which it turns that way;
    /// nothing and 0 if it does not. `aloft`: the wind that carries its
    /// smoke now.
    ///
    /// What it gave off more than an hour ago lies where the steady wind of
    /// the belts has carried it, which is what blows there when no storm
    /// turns the wind; what is newer lies the way the wind blows now. So
    /// its trail bends where a storm has turned the wind (the owner:
    /// "especially if winds change"). Not where the two go nearly the same
    /// way.
    fn smoke_bend(&self, at: DVec3, aloft: DVec3) -> (DVec3, f64) {
        let steady = self.weather.belt_wind(at).reject_from(at);
        let (was, turned) = match (steady.try_normalize(), aloft.try_normalize()) {
            (Some(was), Some(now)) if steady.length() > 1.0 && was.dot(now) < 0.97 => {
                (was, aloft.length() * 3600.0)
            }
            _ => (DVec3::ZERO, 0.0),
        };
        // (For pictures: turned by so many degrees after so many metres.)
        match std::env::var("TC_SMOKE_TURN").ok().and_then(|t| {
            let (by, at) = t.split_once(',')?;
            Some((by.parse::<f64>().ok()?, at.parse::<f64>().ok()?))
        }) {
            Some((by, far)) => (
                glam::DQuat::from_axis_angle(at, by.to_radians()) * aloft.normalize_or_zero(),
                far,
            ),
            None => (was, turned),
        }
    }

    /// The smoke of the greatest fire that burns near, told as a volcano's
    /// is (`VentView`), so that it is drawn, shades the land, darkens the
    /// weather under it and lets ash fall by the one way there is for smoke
    /// (`falling.wgsl`). The owner: "dont we already have a different type of
    /// smoke like how it vents from volcanos", "adjust that code for general
    /// wildfire smoke". What differs is only what is told: it leaves from
    /// the middle of what burns, as wide as that is; it does not glow as a
    /// crater does; it is grey, between steam and ash; it stands as high as
    /// the fire is hot and great; and it goes the way the fire is driven.
    fn fire_smokes(&self, camera: WorldPos) -> Option<(DVec3, tc_render::VentView)> {
        let up = camera.0.normalize();
        let radius = self.planet.radius;
        // The one whose smoke is most to the eye: the hotter and greater,
        // and the nearer.
        let weighs = |b: &tc_worldgen::burns::Burn| {
            b.hot * f64::from(b.reach[0]) * b.share / (1.0 + b.at.distance(up) * radius / 20_000.0)
        };
        let fire =
            (self.burning_afar(up).into_iter()).max_by(|a, b| weighs(a).total_cmp(&weighs(b)))?;
        // Metres it has run before the wind: its flames lie from where it
        // began to there.
        let run = f64::from(fire.reach[0]) * fire.share;
        if run < 15.0 {
            return None;
        }
        let before = fire.before();
        let middle = (fire.at + before * (0.55 * run / radius)).normalize();
        let at = middle * (radius + self.planet.height(middle, 30.0).value.max(0.0));
        // A small fire's smoke stands some hundreds of metres, a great hot
        // one's some kilometres.
        let great = (run / 600.0).min(1.0);
        let high = 300.0 + 3800.0 * fire.hot * great;
        let storms = self.storms();
        // Rain on it: less smoke, and whiter, as steam is.
        let wet = storm_rain(
            storms
                .iter()
                .map(|s| (s.center, s.radius / radius, s.strength)),
            middle,
            self.planet.climate(middle, 0.0).rain,
        );
        // Its smoke goes where the weather's wind goes now, which is not
        // always where the fire was driven when it began, and is another
        // wind aloft than at the ground: so it is not one straight trail
        // for all its days (the owner: "shouldn't it be a bit less uniform?
        // especially if winds change"). Where the air hardly moves, it
        // keeps to the way the fire is driven.
        let (low, aloft) = self.smoke_winds(middle, before, high, &storms);
        let (was, turned) = self.smoke_bend(middle, aloft);
        let view = tc_render::VentView {
            at: (at - camera.0).as_vec3(),
            wide: (0.45 * run).clamp(8.0, 350.0) as f32,
            // (Rain on a fierce fire boils away: its column stands as before,
            // only whiter. On a weak one it thins the smoke.)
            smoke: ((0.45 + 0.55 * fire.hot)
                * (0.35 + 0.65 * great)
                * (1.0 - 0.6 * wet * (1.0 - fire.hot))) as f32,
            // (Its flames light its smoke from below, as a crater's glow
            // does: by night that is what one sees of a fire from afar.)
            // (Below nought: a glow with no molten rock under it.)
            glow: -((0.25 + 0.5 * fire.hot) * great) as f32,
            high: high as f32,
            ash: ((0.55 + 0.25 * fire.hot) * (1.0 - 0.6 * wet)) as f32,
            crown: 0.0,
            wind: low.as_vec3(),
            wind_high: aloft.as_vec3(),
            trail: smoke_trail(&fire) as f32,
            was: was.as_vec3(),
            turned: turned as f32,
        };
        Some((at, view))
    }

    /// How warm it is at a place, now: by the sun and the shade, the wind as
    /// it blows just there, the ground, the depth of a cave, and lava near by.
    /// Everything that needs a temperature asks this.
    pub fn warmth(&self, pos: WorldPos) -> Option<Warmth> {
        if self.no_sky() {
            return None;
        }
        let up = pos.0.normalize();
        let over_sea = pos.0.length() - self.planet.radius;
        let (ground, river, blown) = self.planet.ground_water_and_sand(up, self.finest());
        let now = Moment::new(
            &self.planet,
            &self.heavens,
            self.clock,
            up,
            over_sea.max(0.0),
            self.overhead(up),
        );
        let (open, glow) = self.around.at(pos.0);
        let falls = ground.slope.length() / self.planet.radius;
        let blows = self.breeze(up).length();
        let under = self.cliffs.cave(pos.0).and_then(|cave| {
            let p = cave.local(pos.0);
            let air = cave.air(p);
            let roof = ground.value - over_sea;
            (air.free > -2.5 && roof > 0.0).then(|| Under {
                roof,
                shut: cave.fades(air.way),
                over_mouth: p.z,
                // (Where none runs, some of the cool still comes over.)
                washed: cave.washed(air.flow),
            })
        });
        let spot = Spot {
            faces: self.planet.normal(up, ground),
            stuff: Stuff::of_ground(
                blown,
                now.rain,
                falls,
                now.year_here(),
                river.map_or(99.0, |w| -w.deep),
            ),
            open,
            wind: self.airs.at(pos.0).map_or(blows, |a| a.length() * blows),
            high: over_sea - ground.value.max(0.0),
            under,
            glow,
        };
        let mut own = now.at(&spot);
        let lava = f64::from(self.planet.heat(up));
        if lava > 0.0 && under.is_none() {
            own.ground = tc_worldgen::warmth::of_lava(lava, own.ground);
        }
        // And a fire that burns near: the nearest of its flames.
        if under.is_none()
            && let Some((flames, away, fierce)) = self.fires.nearest_flames(pos.0)
        {
            own = tc_worldgen::warmth::of_fire(own, flames, away, fierce);
        }
        Some(own)
    }

    /// The share of the sky under cloud at a place.
    fn overhead(&self, up: DVec3) -> f64 {
        if matches!(
            self.asked,
            Asked::Rain | Asked::Thunderstorm | Asked::Snow | Asked::Ashfall
        ) {
            return 1.0;
        }
        let storm = self
            .storms()
            .iter()
            .map(|s| {
                s.strength * (1.0 - s.center.angle_between(up) * self.planet.radius / s.radius)
            })
            .fold(0.0, f64::max);
        let rain = f64::from(self.planet.climate(up, 0.0).rain);
        ((0.05 + 0.6 * rain).max(storm.min(1.0)) * f64::from(self.clouds)).clamp(0.0, 1.0)
    }

    /// How warm it is at a place, in words.
    pub fn warmth_note(&self, pos: WorldPos) -> String {
        let Some(w) = self.warmth(pos) else {
            return String::new();
        };
        if pos.0.length() - self.planet.radius > 12.0 * self.planet.pull().air_thins() {
            return "No air up here".into();
        }
        let sun = match w.sun {
            s if s > 350.0 => "in the sun",
            s if s > 25.0 => "in shade or low light",
            _ => "in the dark",
        };
        format!(
            "Air {:.0}\u{b0}, ground {:.0}\u{b0}, feels like {:.0}\u{b0}, {sun}",
            w.air, w.ground, w.feels
        )
    }

    /// What falls around a camera, and as what.
    fn fall(&self, camera: WorldPos) -> tc_render::FallView {
        let up = camera.0.normalize();
        let height = (camera.0.length() - self.planet.radius).max(0.0);
        let here = self.planet.climate(up, height as f32);
        // In deserts little of what falls reaches the ground.
        let dry = (here.rain / 0.22).clamp(0.0, 1.0);
        let asked = self.asked != Asked::AsItComes;
        tc_render::FallView {
            strength: self.rain
                * if asked { 1.0 } else { dry }
                * (1.0 - self.darkness(camera) as f32),
            asked: self.asked,
            warmth: match self.asked {
                Asked::Snow => here.warmth.min(-4.0),
                Asked::Rain | Asked::Thunderstorm => here.warmth.max(12.0),
                _ => self.warmth(camera).map_or(here.warmth, |w| w.air as f32),
            },
            season: self.heavens.season_warmth(DVec3::Y, self.clock) as f32,
            ash: if self.asked == Asked::Ashfall {
                (0.8, 0.9)
            } else {
                let ash = self.ash(up);
                (ash.falls as f32, ash.lies as f32)
            },
        }
    }

    /// The nearest cave to `pos`, or the nearest that a certain cause made;
    /// passing over so many. Whoever goes there stands before its mouth, in
    /// a passage, or at the edge of its largest hall. With what it is.
    pub fn cave_watch(
        &self,
        pos: WorldPos,
        cause: Option<Cause>,
        over: usize,
        spot: InCave,
    ) -> Option<(Camera, String)> {
        let up = pos.0.normalize();
        let radius = self.planet.radius;
        let (a, b) = {
            let a = up.any_orthonormal_vector();
            (a, up.cross(a))
        };
        // Outwards, like seeds in a sunflower, one to a square or so.
        let mut seen = std::collections::HashSet::new();
        // Lava is asked where it lies; the others are looked for.
        let mut flows: Vec<DVec3> = match (cause, self.planet.flows()) {
            (Some(Cause::Lava), Some(flows)) => flows.tubes(up, f64::MAX, self.planet.years()),
            _ => Vec::new(),
        };
        flows.sort_by(|a, b| a.distance(up).total_cmp(&b.distance(up)));
        let mut squares = flows
            .into_iter()
            .chain((0..60_000u32).map(|k| {
                let (turn, out) = (f64::from(k) * 2.39996, 1250.0 * f64::from(k).sqrt());
                (up + (a * turn.cos() + b * turn.sin()) * (out / radius)).normalize()
            }))
            // Not in this country: then anywhere, the nearer side first.
            .chain((0..200_000u32).map(|k| {
                let high = 1.0 - 2.0 * (f64::from(k) + 0.5) / 200_000.0;
                let (turn, flat) = (f64::from(k) * 2.39996, (1.0 - high * high).sqrt());
                up * high + (a * turn.cos() + b * turn.sin()) * flat
            }))
            .map(Planet::cave_square)
            .filter(|id| seen.insert(*id));
        // Many at a time, for whoever asks waits for the answer.
        let planet = &self.planet;
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get());
        let mut found: Vec<std::sync::Arc<tc_worldgen::caves::Cave>> = Vec::new();
        while found.len() <= over {
            let some: Vec<_> = squares.by_ref().take(hands * 24).collect();
            if some.is_empty() {
                break;
            }
            let parts: Vec<Vec<_>> = std::thread::scope(|scope| {
                let jobs: Vec<_> = some
                    .chunks(24)
                    .map(|part| {
                        scope.spawn(|| {
                            part.iter()
                                .filter_map(|id| planet.cave_in(*id))
                                .filter(|c| cause.is_none_or(|own| own == c.cause))
                                .filter(|c| {
                                    spot != InCave::Writing
                                        || !tc_worldgen::scratches::sites(c).is_empty()
                                })
                                .filter(|c| {
                                    // (These are of great caves only.)
                                    use tc_worldgen::countries::Country as C;
                                    match spot {
                                        InCave::Room(n) => c.halls.len() > n,
                                        InCave::Country(
                                            C::LakeShore | C::FloodZone | C::Sour,
                                            _,
                                        ) => !c.halls.is_empty(),
                                        _ => true,
                                    }
                                })
                                .filter(|c| {
                                    !matches!(spot, InCave::Lake | InCave::Fall)
                                        || c.halls.iter().any(|h| h.lake > 0.0)
                                })
                                .filter(|c| {
                                    let hall = c.heart();
                                    spot != InCave::Grown
                                        || hall.high > 5.0
                                            && hall.half > 5.0
                                            && tc_worldgen::hollows::overgrown(c, hall.at) > 0.7
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                jobs.into_iter()
                    .map(|job| job.join().unwrap_or_default())
                    .collect()
            });
            found.extend(parts.into_iter().flatten());
        }
        let cave = found.get(over)?.clone();
        self.stand_in(&cave, spot, up)
    }

    /// Someone who stands in a cave, at a sort of place.
    pub fn stand_in(
        &self,
        cave: &std::sync::Arc<tc_worldgen::caves::Cave>,
        spot: InCave,
        up: DVec3,
    ) -> Option<(Camera, String)> {
        let radius = self.planet.radius;
        let (stand, to) = match spot {
            InCave::Mouth => {
                let mut stand = DVec3::new(2.0, -13.0, 0.0);
                let to = cave.world(stand).normalize();
                stand.z = self.planet.height(to, self.finest()).value - cave.base;
                (stand, DVec3::new(0.0, 6.0, 0.0))
            }
            InCave::Grown => {
                // From where the way comes in, a little inside.
                let hall = cave.heart();
                let from = cave.knots[hall.from];
                let way = (from.at - hall.at).with_z(0.0).normalize_or(DVec3::X);
                let mut stand = hall.at + way * 0.72 * hall.half;
                stand.z = hall.at.z;
                (stand, hall.at - way * 0.5 * hall.half)
            }
            InCave::Lake => {
                let hall = cave
                    .halls
                    .iter()
                    .filter(|h| h.lake > 0.0)
                    .max_by(|a, b| a.half.total_cmp(&b.half))?;
                // Where on its shore one stands the freest.
                let on = |k: u32| {
                    let a = f64::from(k) * std::f64::consts::FRAC_PI_8;
                    hall.at
                        + DVec3::new(a.cos(), a.sin(), 0.0) * 0.86 * hall.half
                        + DVec3::Z * 0.07 * hall.high
                };
                let best = (0..16u32).max_by(|a, b| {
                    let free = |k: u32| cave.air(on(k) + DVec3::Z * 2.0).free;
                    free(*a).total_cmp(&free(*b))
                })?;
                (on(best), hall.at + DVec3::Z * 0.16 * hall.high)
            }
            InCave::Country(which, nth) => {
                if which == tc_worldgen::countries::Country::Skylight {
                    let open = cave.halls.iter().position(|h| h.shape.open)?;
                    return self.stand_in(cave, InCave::Room(open), up);
                }
                // The rooms of that country, the widest first; else a passage.
                let of = |p: DVec3| {
                    let p = p + DVec3::Z * 0.6;
                    cave.place(p, &cave.air(p)).country()
                };
                let mut rooms: Vec<(usize, usize)> = (0..cave.halls.len())
                    .map(|k| {
                        let stands = cave.stands(k);
                        let own = stands.iter().filter(|s| of(s.0) == which).count();
                        (if own * 2 > stands.len() { own } else { 0 }, k)
                    })
                    .filter(|r| r.0 > 0)
                    .collect();
                rooms.sort_by(|a, b| {
                    let half = |r: &(usize, usize)| cave.halls[r.1].half;
                    half(b).total_cmp(&half(a))
                });
                if let Some(room) = rooms.get(nth) {
                    return self.stand_in(cave, InCave::Room(room.1), up);
                }
                let k = (1..cave.knots.len())
                    .filter(|k| {
                        let knot = &cave.knots[*k];
                        !knot.shaft && knot.half > 1.6 && of(knot.at) == which
                    })
                    .nth(nth * 7)?;
                let (at, from) = (cave.knots[k].at, cave.knots[cave.knots[k].from].at);
                (at, from + DVec3::Z)
            }
            InCave::Dry(nth) => {
                let mut dry: Vec<usize> = (0..cave.halls.len())
                    .filter(|k| cave.halls[*k].lake <= 0.0 && cave.halls[*k].at.z < -400.0)
                    .collect();
                dry.sort_by(|a, b| cave.halls[*b].half.total_cmp(&cave.halls[*a].half));
                return self.stand_in(cave, InCave::Room(*dry.get(nth)?), up);
            }
            InCave::Room(which) => {
                // From the highest place to stand, over all of it.
                let hall = cave.halls.get(which)?;
                if hall.shape.hewn {
                    hall.shape.along(hall)
                } else if hall.shape.open {
                    // From its edge, up to the hole.
                    let mut stand = hall.at + DVec3::Y * 0.72 * hall.half;
                    while cave.air(stand + DVec3::Z * 0.4).free <= 0.0
                        && stand.z < hall.at.z + hall.high
                    {
                        stand.z += 0.4;
                    }
                    (stand, hall.at + DVec3::Z * 0.62 * hall.high)
                } else {
                    let (stand, _) = cave
                        .stands(which)
                        .into_iter()
                        .max_by(|a, b| a.1.total_cmp(&b.1))
                        .unwrap_or((hall.at, 0.0));
                    let over = hall.at - (stand - hall.at).with_z(0.0) * 0.6;
                    (stand, over + DVec3::Z * 0.22 * hall.high)
                }
            }
            InCave::Fall => {
                let foot = (1..cave.knots.len())
                    .filter(|k| cave.knots[*k].shaft && cave.knots[*k].flow > 0.0)
                    .filter(|k| cave.knots[*k].bed > 0.0 && cave.knots[*k].half > 2.5)
                    .max_by(|a, b| {
                        let high =
                            |k: usize| cave.knots[cave.knots[k].from].at.z - cave.knots[k].at.z;
                        high(*a).total_cmp(&high(*b))
                    })?;
                let k = cave.knots[foot];
                (
                    k.at - DVec3::X * 0.72 * k.half + DVec3::Z * 0.4,
                    k.at + DVec3::X * 0.3 * k.half + DVec3::Z * 0.7 * k.half,
                )
            }
            InCave::Passage | InCave::Hall => {
                let end = match spot {
                    InCave::Passage => cave
                        .knots
                        .iter()
                        .position(|k| k.way > 62.0)
                        .unwrap_or(cave.knots.len() - 1),
                    _ => {
                        let heart = cave.heart();
                        cave.knots.iter().position(|k| k == heart)?
                    }
                };
                let to = cave.knots[end];
                let mut from = cave.knots[to.from];
                if spot == InCave::Passage {
                    from = cave.knots[cave.knots[from.from].from];
                }
                (from.at, to.at + DVec3::Z * 0.12 * to.high)
            }
            InCave::Writing => {
                let sites = tc_worldgen::scratches::sites(cave);
                let site = sites.first()?.0;
                let mut stand = site.middle - site.into * 2.0;
                stand.z -= 1.45;
                (stand, site.middle - DVec3::Z * 1.0)
            }
        };
        let feet = cave.world(stand);
        // (Where the roof is low, one ducks.)
        let low = cave.air(stand + DVec3::Z * 0.4).high * 0.6;
        let high = if spot == InCave::Mouth {
            EYE_HEIGHT
        } else {
            EYE_HEIGHT.min(low.max(0.3))
        };
        let pos = WorldPos(feet + feet.normalize() * high);
        let frame = LocalFrame::on_sphere(feet.normalize(), radius);
        let towards = cave.world(to + DVec3::Z * 1.0) - pos.0;
        let level = towards.dot(frame.east).hypot(towards.dot(frame.north));
        let camera = Camera::new(
            &frame,
            pos,
            towards
                .dot(frame.east)
                .atan2(towards.dot(frame.north))
                .to_degrees(),
            towards.dot(frame.up).atan2(level).to_degrees(),
            4.0,
        );
        let note = format!(
            "{}: {:.0} m of passages, {:.0} km from where you were",
            cave.name(),
            cave.length(),
            cave.origin.normalize().angle_between(up) * radius / 1000.0
        );
        Some((camera, note))
    }

    /// A place to stand and look at a volcano, the nearest to `pos` of a
    /// sort: any (0), one with the sea on some sides and land on others
    /// (1), or one with the sea all round (2). With what it is, in words.
    pub fn volcano_watch(&self, pos: WorldPos, which: u8) -> Option<(Camera, String)> {
        let up = pos.0.normalize();
        let when = self.years();
        let volcanoes = self.planet.volcanoes()?;
        let radius = self.planet.radius;
        // The ground on a ring just outside its foot, by compass bearing.
        let ring = |m: &tc_worldgen::volcano::Mount, reach: f64| -> [f64; 16] {
            let frame = LocalFrame::on_sphere(m.at, radius);
            std::array::from_fn(|k| {
                let t = k as f64 * std::f64::consts::TAU / 16.0;
                let d = (m.at
                    + (frame.east * t.sin() + frame.north * t.cos()) * (1.2 * reach / radius))
                    .normalize();
                self.planet.height(d, 500.0).value
            })
        };
        let mut sorted: Vec<(usize, f64)> = volcanoes
            .mounts
            .iter()
            .enumerate()
            .filter(|(i, m)| m.born < when && when < m.dies && volcanoes.shape(*i).is_some())
            .map(|(i, m)| (i, m.at.angle_between(up)))
            .collect();
        sorted.sort_by(|a, b| a.1.total_cmp(&b.1));
        let (i, heights) = sorted.iter().find_map(|&(i, _)| {
            let m = &volcanoes.mounts[i];
            let shape = volcanoes.shape(i)?;
            let top = self.planet.height(m.at, 500.0).value;
            let heights = ring(m, shape.reach);
            let wet = heights.iter().filter(|h| **h < 0.0).count();
            let fits = match which {
                0 => top > 100.0 && wet < 16,
                1 => top > 400.0 && (4..=11).contains(&wet),
                _ => top > 100.0 && wet == 16,
            };
            fits.then_some((i, heights))
        })?;
        let m = &volcanoes.mounts[i];
        let shape = volcanoes.shape(i)?;
        // From where the land outside it stands highest, walking in until
        // there is ground to stand on.
        let best = (0..16).max_by(|a, b| heights[*a].total_cmp(&heights[*b]))?;
        let bearing = best as f64 * std::f64::consts::TAU / 16.0;
        let frame = LocalFrame::on_sphere(m.at, radius);
        let towards = frame.east * bearing.sin() + frame.north * bearing.cos();
        let spot = (0..40)
            .map(|k| {
                (m.at + towards * ((1.4 - 0.03 * f64::from(k)) * shape.reach / radius)).normalize()
            })
            .find(|d| self.true_height(*d) > 3.0)?;
        let here = LocalFrame::on_sphere(spot, radius);
        let camera = Camera::new(
            &here,
            here.at(0.0, 0.0, self.true_height(spot) + EYE_HEIGHT),
            bearing.to_degrees() + 180.0,
            6.0,
            5.0,
        );
        let rock = match m.silica() {
            s if s < 53.0 => "runny dark melt",
            s if s < 63.0 => "grey middling melt",
            _ => "stiff pale melt",
        };
        let wakes = match m.next(when) {
            Some(e) if e.when - when < 1.0 => "erupts within the year".to_string(),
            Some(e) => format!("next erupts in {:.0} years", e.when - when),
            None => "will not erupt again".to_string(),
        };
        Some((
            camera,
            format!(
                "A volcano of {rock}, {:.0} m above its foot; {wakes}",
                shape.rise
            ),
        ))
    }

    /// A place on land where it rains or snows hard, inside the nearest storm
    /// that has one; and the weather that it reads for this.
    pub fn storm_watch(&self, gpu: &Gpu, pos: WorldPos) -> Option<Camera> {
        let up = pos.0.normalize();
        let map = self.renderer.weather_sheet(gpu);
        let mut storms = self.storms().to_vec();
        storms.retain(|s| s.strength > 0.4);
        storms.sort_by(|a, b| {
            a.center
                .angle_between(up)
                .total_cmp(&b.center.angle_between(up))
        });
        let spot = storms.iter().find_map(|storm| {
            let frame = LocalFrame::on_sphere(storm.center, self.planet.radius);
            let reach = storm.radius / self.planet.radius;
            (0..600)
                .map(|i| {
                    // Evenly spread over the storm, like seeds in a sunflower.
                    let (turn, out) = (f64::from(i) * 2.39996, (f64::from(i) / 600.0).sqrt());
                    (storm.center
                        + (frame.east * turn.cos() + frame.north * turn.sin()) * reach * out)
                        .normalize()
                })
                .filter(|d| map.falls(d.as_vec3()) > 0.85)
                .filter_map(|d| {
                    let height = self.true_height(d);
                    let here = self.planet.climate(d, height as f32);
                    // Open country, where the sky can be seen, but no desert.
                    (height > 5.0 && here.rain > 0.2).then_some((d, here.rain))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(d, _)| d)
        })?;
        let frame = LocalFrame::on_sphere(spot, self.planet.radius);
        let height = self.true_height(spot) + EYE_HEIGHT;
        Some(Camera::new(
            &frame,
            frame.at(0.0, 0.0, height),
            0.0,
            6.0,
            5.0,
        ))
    }

    /// The weather now, for drawing.
    fn weather_view(&self, lift: f32) -> tc_render::WeatherView {
        let r = self.planet.radius;
        let (past, past_clock) = self.past_weather();
        tc_render::WeatherView {
            clock: self.clock,
            seed: self.planet.seed,
            cells: self.weather.cells as f32,
            belt_pace: (weather::BELT_WIND / r) as f32,
            cloudiness: self.clouds,
            lift,
            drifts: self.drifts.map(|d| d.as_vec3()),
            storms: self.storm_views(self.clock),
            past,
            past_clock,
        }
    }

    /// The storms of a moment, for drawing.
    fn storm_views(&self, clock: f64) -> Vec<tc_render::StormView> {
        let r = self.planet.radius;
        let storms = if clock == self.clock {
            self.storms()
        } else {
            self.weather.storms(clock).into()
        };
        storms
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
            .collect()
    }

    /// The storms as they stood at the past moments from which the map of
    /// what has fallen is drawn (`lingers::PAST`), and the moment they were
    /// worked out for. They are kept for a quarter hour of the world's time:
    /// what fell over hours and days does not change sooner.
    fn past_weather(&self) -> (std::sync::Arc<Vec<tc_render::PastView>>, f64) {
        if let Some((clock, past)) = &*self.past_kept.borrow()
            && (self.clock - clock).abs() < 900.0
        {
            return (past.clone(), *clock);
        }
        use tc_worldgen::lingers::{PAST, past_share};
        let past = std::sync::Arc::new(
            PAST.iter()
                .map(|&(ago, stands_for)| {
                    let clock = self.clock - ago * 3600.0;
                    tc_render::PastView {
                        clock,
                        share: past_share(ago, stands_for).map(|s| s as f32),
                        storms: self.storm_views(clock),
                    }
                })
                .collect::<Vec<_>>(),
        );
        *self.past_kept.borrow_mut() = Some((self.clock, past.clone()));
        (past, self.clock)
    }

    /// How firmly the ground at a place holds, and what weakens it: its
    /// shape and stone, what grows on it, what has fallen on it in the last
    /// weeks and what blows. Worked out afresh when one has moved a metre or
    /// ten minutes of the world's time have passed.
    pub fn ground_note(&self, pos: WorldPos) -> String {
        use tc_worldgen::{lingers, steady};
        let up = pos.0.normalize();
        if let Some((at, when, asked, note)) = &*self.steady_kept.borrow()
            && *asked == self.asked
            && (self.clock - when).abs() < 600.0
            && at.distance(up) * self.planet.radius < 1.0
        {
            return note.clone();
        }
        let height = self.true_height(up);
        if height < self.tide(up) {
            return String::new();
        }
        let shape = self.planet.shape(up);
        let mut place = steady::Place {
            lean: shape.lean,
            hard: shape.hard,
            face: shape.face,
            growth: 0.0,
            wet: 0.0,
            snow: 0.0,
            ash: 0.0,
            wind: 0.0,
        };
        // The moons' weather is not known here, only their pull.
        if !self.no_sky() {
            let here = self.planet.climate(up, height.max(0.0) as f32);
            // The warmth that the picture goes by, and what falls if it was
            // asked for. A weather that was asked for has been so for as
            // long as anyone remembers, as on the map of what has fallen.
            let view = self.fall(pos);
            let warmth = f64::from(view.warmth);
            let asked = match self.asked {
                Asked::AsItComes => None,
                Asked::Rain | Asked::Thunderstorm | Asked::Snow => Some(1.0),
                _ => Some(0.0),
            };
            let past = self.past_weather().0;
            let fell = std::array::from_fn(|i| {
                asked.unwrap_or_else(|| {
                    let storms = past[i].storms.iter();
                    let storms = storms.map(|s| {
                        (
                            s.center.as_dvec3(),
                            f64::from(s.radius),
                            f64::from(s.strength),
                        )
                    });
                    storm_rain(storms, up, here.rain)
                })
            });
            // One kind falls: snow about freezing and below, else rain. What
            // fell when it was colder or warmer than now is not told apart.
            if warmth < 0.75 {
                let lies = lingers::left(&fell, lingers::melts_in(warmth));
                place.snow = 1.0 - (-lies / lingers::SOAKS[1]).exp();
            } else {
                place.wet = lingers::soaked(&fell);
            }
            place.ash = f64::from(view.ash.1);
            let storms = self.storms();
            place.wind = self
                .weather
                .wind_at(up, &storms, 10.0, self.rough(up))
                .length();
        }
        let mut note = steady::note(&place, self.planet.pull());
        // Whoever stands on a ledge with nothing under it weighs on it.
        if let Some((juts, thick, hard)) = self
            .cliffs
            .at(pos.0)
            .and_then(|rock| rock.lip(pos.0 - up * EYE_HEIGHT))
        {
            let lip = steady::Lip {
                juts,
                thick,
                hard,
                wet: place.wet,
                // Eighty kilograms, borne by half a metre of its width.
                bears: 160.0,
                wind: place.wind,
            };
            note += &format!(
                "\nUnder you is an overhang: it juts {juts:.0} m, is {thick:.0} m thick, and holds {:.1} times over with you on it",
                steady::lip(&lip, self.planet.pull())
            );
        }
        *self.steady_kept.borrow_mut() = Some((up, self.clock, self.asked, note.clone()));
        note
    }

    /// How much fell on a place at each of the past moments, from 0 to 1.
    fn fell(&self, up: DVec3, rain: f32) -> [f64; tc_worldgen::lingers::PAST.len()] {
        let past = self.past_weather().0;
        std::array::from_fn(|i| match self.asked {
            Asked::AsItComes => storm_rain(
                past[i].storms.iter().map(|s| {
                    (
                        s.center.as_dvec3(),
                        f64::from(s.radius),
                        f64::from(s.strength),
                    )
                }),
                up,
                rain,
            ),
            Asked::Rain | Asked::Thunderstorm => 1.0,
            _ => 0.0,
        })
    }

    /// How many times as much water as on most days runs through the caves
    /// under a place now: by the rain of the last days, frost and thaw.
    pub fn runs_under(&self, up: DVec3) -> f64 {
        if let Some(times) = self.flood_by_hand {
            return times;
        }
        let height = self.planet.height(up, 60.0).value.max(0.0);
        let here = self.planet.climate(up, height as f32);
        let season = |clock: f64| self.heavens.season_warmth(up, clock);
        let now = season(self.clock);
        tc_worldgen::lingers::underground(
            &self.fell(up, here.rain),
            f64::from(here.warmth) + now,
            f64::from(here.warmth) - tc_worldgen::frost::seasons(up),
            season(self.clock + 5.0 * 86_400.0) > now,
        )
    }

    /// Lets the water in the cave one is in rise or fall to where it belongs.
    fn flood_the_cave(&mut self, gpu: &Gpu, camera: WorldPos, now: f64) {
        let cave = self.cliffs.cave(camera.0).filter(|c| c.deep).cloned();
        let Some(cave) = cave else {
            self.flood_now = 0.0;
            self.cliffs.floods(gpu, &mut self.renderer, None, camera.0);
            return;
        };
        let to = cave.floods(self.runs_under(cave.origin.normalize()), self.planet.pull());
        // As fast as one can still watch it, when set by hand.
        let passed = (now - self.flooded_at).max(0.0);
        self.flooded_at = now;
        self.flood_now += (to - self.flood_now).clamp(-1.5 * passed, 1.5 * passed);
        let level = (self.flood_now > 0.15).then(|| (cave.clone(), cave.foot() + self.flood_now));
        // (Only where one could see it.)
        let level = level.filter(|(c, z)| (c.local(camera.0).z - z).abs() < 220.0);
        self.cliffs.floods(gpu, &mut self.renderer, level, camera.0);
    }

    /// For the drawing: how deep an eye is under the water of a cave, and how
    /// high its flood stands.
    fn drowned(&self, eye: WorldPos) -> (f32, f32) {
        let Some(cave) = self.cliffs.cave(eye.0) else {
            return (0.0, -1.0e9);
        };
        let flood = if self.flood_now > 0.15 {
            cave.base + cave.foot() + self.flood_now
        } else {
            -1.0e9
        };
        let high = eye.0.length() - self.planet.radius;
        // (No water without air over it: not in the rock beside a lake.)
        let over = self
            .cave_water(cave, eye.0)
            .filter(|_| cave.air(cave.local(eye.0)).free > 0.0)
            .map_or(0.0, |level| (level - high).max(0.0));
        (over as f32, flood as f32)
    }

    /// How high water stands at a place in a cave, over the sea: a lake's, or
    /// a flood's.
    fn cave_water(&self, cave: &tc_worldgen::caves::Cave, pos: DVec3) -> Option<f64> {
        let flood = (self.flood_now > 0.15).then(|| cave.foot() + self.flood_now);
        let p = cave.local(pos);
        let lake = cave
            .halls
            .iter()
            .filter(|h| h.lake > 0.0 && (p - h.at).with_z(0.0).length() < 0.94 * h.half)
            .find(|h| p.z < h.at.z + h.high && p.z > h.at.z - h.lake - 6.0)
            .map(|h| h.level);
        let z = flood.into_iter().chain(lake).reduce(f64::max)?;
        Some(cave.base + z)
    }

    /// Wind at a place, and the nearest storm, in words.
    pub fn weather_note(&self, pos: WorldPos) -> String {
        if self.moon.is_some() {
            return format!(
                "No air, no weather. Things weigh {:.0}% of what they do at home",
                100.0 * self.planet.gravity / self.heavens.settings.gravity
            );
        }
        if self.below {
            return format!(
                "The world beneath: {:.0}\u{b0} and full of water, by the heat of the rock and the sea that carries it off. No sky; the air hardly stirs",
                self.warm_below
            );
        }
        let up = pos.0.normalize();
        let storms = self.storms();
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
            "{}\nWind of the weather: {:.0} m/s from the {from}",
            self.warmth_note(pos),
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
        // The nearest volcano that is fed today, and how near it is to going off.
        let when = self.years();
        if let Some((away, m)) = self.planet.volcanoes().and_then(|v| {
            v.mounts
                .iter()
                .filter(|m| m.born < when && when < m.dies)
                .map(|m| (m.at.angle_between(up) * self.planet.radius, m))
                .min_by(|a, b| a.0.total_cmp(&b.0))
        }) {
            note += &format!("\nNearest volcano: {:.0} km away, ", away / 1000.0);
            note += &match (m.erupting(when), m.next(when)) {
                (Some(e), _) => format!("erupting, its column {:.0} km high", m.column(&e)),
                (None, Some(next)) => {
                    use tc_worldgen::volcano::Unrest;
                    let signs = m.signs(when);
                    let state = match signs.unrest {
                        Unrest::Quiet => "quiet".to_string(),
                        Unrest::Stirring => {
                            format!(
                                "stirring: {:.0} slow quakes a day far down",
                                signs.deep_quakes
                            )
                        }
                        Unrest::Swelling => {
                            format!("swelling: the ground has risen {:.2} m", signs.risen)
                        }
                        Unrest::Restless | Unrest::Imminent => format!(
                            "{}: {:.0} small quakes a day, the ground risen {:.2} m, sharp gas",
                            if signs.unrest == Unrest::Imminent {
                                "about to erupt"
                            } else {
                                "restless"
                            },
                            signs.quakes,
                            signs.risen
                        ),
                        Unrest::Dead | Unrest::Erupting => String::new(),
                    };
                    format!(
                        "{state}\n  ({:.0}% full, erupts in {})",
                        100.0 * m.fill(when),
                        match next.when - when {
                            y if y >= 2.0 => format!("{y:.0} years"),
                            y => format!("{:.0} days", y * 365.25),
                        }
                    )
                }
                (None, None) => "at rest for good".into(),
            };
        }
        note
    }

    /// What to call the ground below a position: its zone and cover.
    pub fn biome(&self, pos: WorldPos) -> String {
        let up = pos.0.normalize();
        if let Some(land) = self.planet.moon_land() {
            let inside = (0..7).rev().any(|size| {
                land.craters(up, size)
                    .any(|c| up.distance(c.middle) < c.size * 0.9 && c.fresh > 0.3)
            });
            let ground = if land.plains(up) > 0.5 {
                "dark plain of old lava"
            } else {
                "bright highland of dust"
            };
            return format!("{ground}{}", if inside { ", inside a crater" } else { "" });
        }
        if self.below {
            let high = self.planet.height(up, 4.0).value;
            return match () {
                () if high < 0.0 => "Sea of the world beneath",
                () if high < 4.0 => "Its shore",
                () if high > tc_worldgen::beneath::ROOF => "A pillar that holds the roof",
                () => "Floor of the world beneath",
            }
            .into();
        }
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
        let (_, river, blown) = self.planet.ground_water_and_sand(up, self.finest());
        let here = self
            .planet
            .climate(up, height as f32)
            .beside_water(river.map_or(-40.0, |w| w.deep as f32));
        // So is what the wind has made.
        if let Some(name) = self.planet.sands().and_then(|s| s.name(up, blown)) {
            return name.into();
        }
        // Fresh water is a country of its own.
        let falls = self.planet.height(up, self.finest()).slope.length() / self.planet.radius;
        if let Some(name) = river
            .and_then(|w| tc_worldgen::fresh::name(&w, falls, biome::zone(here.warmth), here.rain))
        {
            return name;
        }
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

    /// Metres of rock over someone in a cave; nought in the open.
    pub fn under_the_ground(&self, pos: WorldPos) -> f64 {
        if self.no_sky() {
            return 0.0;
        }
        // (Asked of the world and not of the ground that is loaded: that goes.)
        let up = pos.0.normalize();
        let high = pos.0.length() - self.planet.radius;
        let over = |spacing| (self.planet.height(up, spacing).value - high).max(0.0);
        // Told roughly, and asked again as it is by whoever might be in the
        // open after all: in a gully, or at the foot of a bank.
        let roughly = over(60.0);
        if (0.5..40.0).contains(&roughly) {
            over(2.0)
        } else {
            roughly
        }
        // (Whoever is that far down is in a cave, whether it stands already or
        // not: so the ground above is not asked for first and then let go.)
    }

    pub fn draw_list(&self) -> Vec<DrawPatch> {
        // (Nobody sees the ground from deep under it.)
        let hidden = self.hides_ground;
        self.plan
            .draw
            .iter()
            .filter(move |_| !hidden)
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
            .chain(
                self.cliffs
                    .slots()
                    .chain(self.outcrops.slots())
                    .map(|slot| DrawPatch {
                        slot,
                        morph: [1.0e30, 2.0e30],
                        fade: 0.0,
                    }),
            )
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

    /// The bark nearest to a place within so many metres, of all that stands
    /// about, bent as the wind bends it now; and whose it is. For whoever
    /// leans, perches or climbs: see `tc_worldgen::trunks`.
    pub fn bark_near(&self, at: DVec3, within: f32) -> Option<(Standing, Touch)> {
        let breeze = self.breeze(at.normalize());
        let wind = |at: DVec3| match self.airs.at(at) {
            Some(share) => ((share * breeze.length()).as_vec3(), true),
            None => (breeze.as_vec3(), false),
        };
        let air = trunks::Air {
            wind: &wind,
            seconds: self.time.rem_euclid(4096.0) as f32,
        };
        self.trunks
            .values()
            .filter(|(middle, reach, _)| {
                middle.distance_squared(at) < (reach + f64::from(within)).powi(2)
            })
            .flat_map(|(_, _, all)| all)
            .chain(self.cliffs.trunks())
            .filter_map(|t| Some((*t, t.touch(at, within, &air)?)))
            .min_by(|a, b| a.1.away.total_cmp(&b.1.away))
    }

    /// Metres of ice on a river that runs so fast at such a height, by the
    /// air of the season: number for number as `river_ice` in `planet.wgsl`.
    pub fn river_ice(&self, up: DVec3, height: f64, fast: f64) -> f64 {
        let climate = self.planet.climate(up, height.max(0.0) as f32);
        let air = f64::from(climate.warmth) + self.heavens.season_warmth(up, self.clock);
        tc_worldgen::frost::on_water(air, fast)
    }

    /// Whether a plate of the ice is missing at a place, on water that stands
    /// so high.
    pub fn ice_gone(&self, up: DVec3, level: f64) -> bool {
        tc_worldgen::frost::gone(up * (self.planet.radius + level)) < 0.0
    }

    /// How much of the sea is ice at a place, over a floor so high: as drawn.
    pub fn sea_ice(&self, up: DVec3, height: f64) -> f64 {
        let season = self.heavens.season_warmth(DVec3::Y, self.clock);
        tc_worldgen::frost::on_sea(up, height, season)
    }

    /// Which way is up at a position, and how high it is above the ground.
    ///
    /// This is the true ground, whatever detail happens to be on screen.
    pub fn place(&self, pos: WorldPos) -> Place {
        let up = pos.0.normalize();
        // Among rock with an inside it matters how high one is: the floor is
        // the one under one's feet, not the top of the roof above.
        let mut wall = false;
        let (plain, river) = self.planet.ground_and_water(up, self.finest());
        let rock = self.cliffs.at(pos.0);
        let in_rock = rock.is_some();
        let bottom = match rock {
            Some(rock) => {
                let feet = pos.0 - up * EYE_HEIGHT;
                match rock.floor(feet, STEP, EYE_HEIGHT) {
                    // Where the hillside falls below the piece, it goes on.
                    Some(above) => (feet.length() - self.planet.radius + above)
                        .max(plain.value.min(rock.wall.lowest(self.planet.radius))),
                    None => {
                        wall = true;
                        feet.length() - self.planet.radius
                    }
                }
            }
            None => plain.value,
        };
        // In a cave, and at its mouth, the floor is the cave's.
        let (bottom, in_cave) = match self.cliffs.cave(pos.0) {
            Some(cave) if !in_rock => {
                let feet = pos.0 - up * EYE_HEIGHT;
                let high = feet.length() - self.planet.radius;
                match cave.floor(feet, plain.value, STEP, EYE_HEIGHT) {
                    Some(above) => (high + above, high + above < plain.value - 0.3),
                    None => {
                        wall = true;
                        (high, high < plain.value)
                    }
                }
            }
            _ => (bottom, false),
        };
        // Rocks: one stands on them, or they are in the way.
        let mut bottom = bottom;
        if !in_cave && !self.no_sky() {
            let feet = pos.0 - up * EYE_HEIGHT;
            let high = feet.length() - self.planet.radius;
            if high < bottom + 12.0 {
                for rock in self.planet.rocks_near(up, 16.0) {
                    match rock.floor(feet, STEP, EYE_HEIGHT) {
                        Some(over) => bottom = bottom.max(high + over),
                        None => wall = true,
                    }
                }
                for rock in self.outcrops.near(pos.0, 2.0) {
                    match rock.floor(feet, STEP, EYE_HEIGHT) {
                        Some(over) => bottom = bottom.max(high + over),
                        None => wall = true,
                    }
                }
            }
        }
        // Dead wood that lies: one stands on it, or it is in the way.
        if !in_cave && self.moon.is_none() {
            let feet = pos.0 - up * EYE_HEIGHT;
            let high = feet.length() - self.planet.radius;
            if high < bottom + 12.0 {
                let near = (self.trunks.values())
                    .filter(|(middle, reach, _)| {
                        middle.distance_squared(pos.0) < (reach + 2.0).powi(2)
                    })
                    .flat_map(|(_, _, all)| all);
                for wood in near {
                    match wood.floor(feet, STEP, EYE_HEIGHT) {
                        Some(over) => bottom = bottom.max(high + over),
                        None => wall = true,
                    }
                }
            }
        }
        let mut push = DVec3::ZERO;
        // Bark, and the flesh of great fungi: as they are drawn, bent as the
        // wind bends them. Felt from the knee up: one steps over roots.
        if self.moon.is_none() && pos.0.length() - self.planet.radius < bottom + 60.0 {
            let feet = pos.0 - up * EYE_HEIGHT;
            const ROUND: f64 = 0.24;
            for high in [0.45, 1.0, EYE_HEIGHT] {
                if let Some((_, bark)) = self.bark_near(feet + up * high, ROUND as f32) {
                    let by = (ROUND - f64::from(bark.away)).min(0.5);
                    if by > push.length() {
                        push = bark.faces.as_dvec3() * by;
                    }
                }
            }
        }
        let mut lid = FLOATS;
        let mut ground = bottom;
        let tide = self.tide(up);
        // (No water runs through a piece of rock with an inside.)
        let river = match river {
            Some(w) if !in_rock && !in_cave => {
                // Ice that bears one is ground.
                let ice = if self.ice_gone(up, bottom + w.deep) {
                    0.0
                } else {
                    self.river_ice(up, bottom, w.runs.length())
                };
                if ice > tc_worldgen::frost::BEARS && w.deep > 0.0 {
                    bottom += w.deep;
                }
                bottom
                    + if ice > tc_worldgen::frost::BEARS {
                        0.0
                    } else {
                        w.deep
                    }
            }
            _ => f64::MIN,
        };
        ground = ground.max(bottom);
        // Lakes under the ground, and floods.
        let pool = in_cave
            .then(|| self.cliffs.cave(pos.0))
            .flatten()
            .and_then(|cave| self.cave_water(cave, pos.0))
            .filter(|level| *level > bottom);
        if let Some(level) = pool {
            ground = level;
        }
        let in_river = river > bottom && river > tide;
        if in_river {
            ground = river;
        } else if ground < tide && !in_cave {
            // Counted from the waves; far from them, their exact height is of no use.
            let sea = up * self.planet.radius;
            let near = (pos.0.length() - self.planet.radius).abs() < 200.0;
            // Ice that bears one is ground, and lets no wave through. Whoever
            // is under it has the bottom of the sea below, and the ice above.
            let ice = self.sea_ice(up, ground - tide);
            if ice > 0.5 && !self.ice_gone(up, tide) {
                if pos.0.length() - self.planet.radius < tide - 0.3 {
                    lid = -tc_worldgen::frost::SEA_ICE - FLOATS;
                } else {
                    bottom = tide;
                }
            }
            ground = tide
                + if near && ice <= 0.5 {
                    (1.0 - ice) * self.waves.height(sea, self.time, self.wind, tide - ground)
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
            // One wades in a river, and swims where it is deep; to dive in
            // one there is no view of its inside yet.
            floor: if in_river {
                (above - depth).max(0.35)
            } else {
                above - depth
            },
            depth,
            lid,
            wall,
            push,
        }
    }

    /// How far someone is under the spell of the deep: from 0 to 1.
    pub fn wonder(&self, pos: WorldPos) -> f64 {
        if self.below {
            return 1.0;
        }
        self.cliffs
            .cave(pos.0)
            .filter(|_| self.darkness(pos) > 0.0)
            .map_or(0.0, |cave| cave.wonder(cave.local(pos.0)))
    }

    /// How dark it is around someone: 1 deep in a cave, 0 under the sky.
    pub fn darkness(&self, pos: WorldPos) -> f64 {
        if self.below {
            return 1.0;
        }
        let Some(cave) = self.cliffs.cave(pos.0) else {
            return 0.0;
        };
        let up = pos.0.normalize();
        cave.dark(pos.0, self.height(up, self.finest()))
    }

    /// Where to look from. The same as `pos`, except while only coarse ground
    /// is ready that would cover the camera: then just above that.
    pub fn eye(&self, pos: WorldPos) -> WorldPos {
        let up = pos.0.normalize();
        match self.spacing_below(pos) {
            // (Under a roof there is no ground to come out of.)
            _ if self.darkness(pos) > 0.0 => pos,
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
    ///
    /// And whoever goes down into a deep cave leaves the world above: the
    /// further down, the less of it is asked for, as if one rose from it. The
    /// owner: the caves "start to act as a loading screen for that world,
    /// while loading out the world above". On the way up it comes back by the
    /// same measure, before one is there.
    fn over_the_floor(&self, pos: WorldPos) -> WorldPos {
        let under = self.under_the_ground(pos);
        if under > LEAVES {
            let share = ((under - LEAVES) / 300.0).min(1.0);
            return pos.offset(pos.0.normalize() * (under + 60_000.0 * share * share));
        }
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
        // (Under the water of a cave there is no sea.)
        if here.depth <= 0.0 || here.height >= 0.0 || self.darkness(camera) > 0.5 {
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
        let (ground, river) = self.planet.ground_and_water(direction, self.finest());
        (ground.value + river.map_or(0.0, |w| w.deep.max(0.0))).max(0.0)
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
        all.extend(self.old_fires_to_see(&at));
        all
    }

    /// What has become of old volcanoes: one of each sort worth a visit, in
    /// daylight, seen from the south.
    fn old_fires_to_see(&self, at: &dyn Fn(DVec3, f64, f64, f64, f64) -> Camera) -> Vec<Viewpoint> {
        use tc_worldgen::old_fires::{Old, Stage};
        let Some(fires) = self.planet.old_fires() else {
            return Vec::new();
        };
        let r = self.planet.radius;
        // How far off, how high and how steeply down it is looked at.
        let of = |name, stage: Stage, fits: &dyn Fn(&Old) -> f64, look: [f64; 3]| {
            let seen = |o: &&Old| {
                o.stage() == stage && (0.35..0.9).contains(&o.at.dot(self.sun)) && fits(o) > 0.0
            };
            let one = (fires.all.iter())
                .filter(seen)
                .max_by(|a, b| fits(a).total_cmp(&fits(b)))?;
            let north = (DVec3::Y - one.at * one.at.y).normalize();
            let [off, height, pitch] = look;
            let stand = (one.at - north * (off / r)).normalize();
            Some(Viewpoint {
                name,
                camera: at(stand, height, 0.0, pitch, off * 0.2),
            })
        };
        let dry = |o: &Old| {
            if o.foot > 40.0 && o.foot < 1500.0 {
                1.0
            } else {
                0.0
            }
        };
        [
            of(
                "Tower of an old volcano",
                Stage::Neck,
                &|o| dry(o) * (30.0 - (o.age - 11.0).abs()),
                [1300.0, 60.0, 4.0],
            ),
            of(
                "Volcano cut open",
                Stage::Cut,
                &|o| dry(o) * o.rise,
                [17_000.0, 2200.0, -5.0],
            ),
            of(
                "Ring of hills",
                Stage::Ring,
                &|o| dry(o) * (100.0 - (o.age - 42.0).abs()) * o.reach,
                [14_000.0, 5000.0, -20.0],
            ),
            of(
                "Reef and lagoon",
                Stage::Atoll,
                &|o| 60.0 - (o.age - 22.0).abs(),
                [26_000.0, 9000.0, -19.0],
            ),
        ]
        .into_iter()
        .flatten()
        .collect()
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

/// Starts the thread that steps the lava of a world's eruptions up to the
/// world's time, and gives what keeps it going: it ends when that is let
/// go.
fn run_lava(planet: &Planet) -> std::sync::Arc<()> {
    let held = std::sync::Arc::new(());
    let seen = std::sync::Arc::downgrade(&held);
    let planet = planet.clone();
    let _ = std::thread::Builder::new()
        .name("Letting the lava run".into())
        .spawn(move || {
            while seen.strong_count() > 0 {
                if planet.live().advance(&planet, 200) == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
            }
        });
    held
}

#[cfg(test)]
mod tests {
    /// Whoever climbs a tree holds on to where `trunks::sway` says the bark
    /// is; the card draws it where `sway` in the drawing code does. When one
    /// is changed, so must the other be: this tells of it.
    #[test]
    fn both_sways_are_the_same() {
        let drawn = include_str!("../../render/src/planet.wgsl");
        let from = drawn.find("fn sway(").expect("the drawing code sways");
        let drawn = &drawn[from..from + drawn[from..].find("\n}").unwrap()];
        let felt = include_str!("../../worldgen/src/trunks.rs");
        let from = felt.find("pub fn sway(").expect("bark sways");
        let felt = &felt[from..from + felt[from..].find("\n}").unwrap()];
        for number in [
            "391.0", "1103.0", "1630.0", "2609.0", "0.35", "0.15", "0.37", "97.0", "0.025", "0.40",
            "5.3", "1.2", "20.0", "18.0",
        ] {
            assert!(drawn.contains(number), "{number} is no longer drawn");
            assert!(felt.contains(number), "{number} is not felt");
        }
    }
}
