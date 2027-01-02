//! Draws a planet from patches of ground.
//!
//! This part does not know how the ground was made. It is handed finished
//! patches and draws whatever it has.

use crate::target::{Clock, Drawn, Lens, SceneTarget, UniformBlock, pipeline};
use crate::{Gpu, GroundText, View, Way};
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Mat4, Vec3, Vec4};
use tc_coords::WorldPos;
use wgpu::util::DeviceExt;

/// One point of ground, packed into 52 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct PatchVertex {
    offset: [f32; 3],
    height: f32,
    normal: [i16; 2],
    parent_normal: [i16; 2],
    /// Difference to the parent patch: x, y, z and height, as 16-bit floats.
    parent: [u16; 4],
    /// Warmth at sea level, rain, strangeness and crystal, each from 0 to 1 over 16 bits.
    climate: [u16; 4],
    /// Pocket and kind, then a volcano's rock and its freshness, each from 0
    /// to 1 over 8 bits.
    climate_more: [u8; 4],
    /// The silica of a volcano's rock and how hot lava is there; then how
    /// much the old floor shows in place of layers of rock, and how much the
    /// rock is a sea floor's (`tc_worldgen::rock::Beds`). Each from 0 to 1
    /// over 8 bits.
    rock: [u8; 4],
    /// Metres to add to the height to get the place among the layers of
    /// rock: what the folds add here.
    beds: f32,
    /// Metres of river water over the ground, and which way it runs in
    /// metres a second, as 16-bit floats.
    river: [u16; 4],
    /// How much silt it carries; how much of the steps in the rock the ground
    /// is too coarse to hold; how black fire has left it; one that is free. From 0 to 1 over 8 bits.
    mud: [u8; 4],
    /// From 1, all blown sand, to -1, only stones left by the wind.
    blown: f32,
}

/// A point of ground as it is handed over, in metres.
#[derive(Clone, Copy, Debug)]
pub struct GroundPoint {
    /// From the patch centre.
    pub offset: [f32; 3],
    pub normal: [f32; 3],
    /// Above sea level.
    pub height: f32,
    /// The same spot on the coarser patch that this one refines, as a difference.
    pub parent_offset: [f32; 3],
    pub parent_normal: [f32; 3],
    pub parent_height: f32,
    /// Warmth at sea level in degrees, rain, strangeness, crystal, pocket, kind;
    /// then how much the ground is a volcano's rock, and how fresh.
    /// and the silica of that rock.
    /// and how hot lava is there; then how the rock lies: metres that its
    /// folds add to the height, how much the old floor shows, how much it is
    /// a sea floor's; and how much of their steps the ground cannot hold.
    pub climate: [f32; 14],
    /// Metres of river water over the ground, below nought how far the
    /// ground stands out of it; then which way it runs, in metres a second.
    pub river: [f32; 4],
    /// How much silt that water carries, from 0 to 1.
    pub mud: f32,
    /// From 1, all blown sand, to -1, only stones left by the wind.
    pub blown: f32,
    /// From 0 to 1: how black fire has left the ground.
    pub burnt: f32,
}

impl From<GroundPoint> for PatchVertex {
    fn from(p: GroundPoint) -> Self {
        let [x, y, z] = p.parent_offset;
        Self {
            offset: p.offset,
            height: p.height,
            normal: pack_direction(p.normal.into()),
            parent_normal: pack_direction(p.parent_normal.into()),
            parent: [x, y, z, p.parent_height].map(|v| half::f16::from_f32(v).to_bits()),
            // Warmth runs from -30 to 40 degrees.
            climate: [
                (p.climate[0] + 30.0) / 70.0,
                p.climate[1],
                p.climate[2],
                p.climate[3],
            ]
            .map(|v| (v.clamp(0.0, 1.0) * 65535.0).round() as u16),
            climate_more: [p.climate[4], p.climate[5], p.climate[6], p.climate[7]]
                .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8),
            rock: [
                (p.climate[8].clamp(0.0, 1.0) * 255.0).round() as u8,
                (p.climate[9].clamp(0.0, 1.0) * 255.0).round() as u8,
                (p.climate[11].clamp(0.0, 1.0) * 255.0).round() as u8,
                (p.climate[12].clamp(0.0, 1.0) * 255.0).round() as u8,
            ],
            beds: p.climate[10],
            mud: [p.mud, p.climate[13], p.burnt, 0.0]
                .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8),
            blown: p.blown,
            river: p.river.map(|v| half::f16::from_f32(v).to_bits()),
        }
    }
}

/// Which patch to draw, and how far it has grown out of its parent's shape.
#[derive(Clone, Copy, Debug)]
pub struct DrawPatch {
    pub slot: PatchSlot,
    /// Own shape closer than the first distance, the parent's beyond the second.
    pub morph: [f32; 2],
    /// Lower limit for the parent's share, from 0 to 1.
    pub fade: f32,
}

/// One plant on a patch, as the graphics card gets it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct PlantInstance {
    /// Metres from the patch centre to its foot.
    pub offset: [f32; 3],
    /// Metres tall.
    pub height: f32,
    /// Radians it is turned about its own axis.
    pub turn: f32,
    /// Warmth in degrees and rain where it stands, for its colours.
    pub warmth: f32,
    pub rain: f32,
    /// Its row of the ground table, plus a fraction that tells it from its neighbours.
    pub row_and_tint: f32,
    /// How far it is drawn, as a share of the distance that trees are.
    pub reach: f32,
    /// 1 if a climber grows up its trunk. 2 if it is a tuft of the far
    /// layer of grass: drawn wide, and only from some way off. 3 if it is
    /// stone, which no wind bends. From 4 on a clump of far wood: the hundredths
    /// tell how far out it reaches, in its own heights.
    pub clad: f32,
    /// The colour of a loose rock, as the root of each part; and 255 if it
    /// has one.
    pub stone: [u8; 4],
}

/// The shapes that plants are drawn with, all in one list of corners and
/// one of triangles.
pub struct PlantShapes {
    /// Place of each corner in a plant one unit tall, what part of the
    /// plant it belongs to, where in the leaf texture it lies, and its tint.
    pub corners: Vec<[f32; 9]>,
    /// The leaf texture: pixels along its side, and its pictures from full
    /// size down, each half the last, as red, green, blue and solidity.
    pub leaves: (u32, Vec<Vec<u8>>),
    /// The pictures of bark: pixels along their side, and each from full
    /// size down. See `bark.rs` in the world generator.
    pub barks: (u32, Vec<Vec<Vec<u8>>>),
    pub triangles: Vec<u16>,
    /// For every shape, in full and simplified: its first triangle corner in
    /// the list, how many, and the corner number that its own count from.
    pub forms: Vec<[(u32, u32, i32); 2]>,
    /// For every shape, how many of the last corners in its full form's list are
    /// those of twigs: a grown tree has them, all else none.
    pub twigs: Vec<u32>,
    /// How many of the last shapes are those of far wood.
    pub clumps: usize,
}

/// Metres within which a grown tree is drawn with every twig and leaf; beyond,
/// it is its simple form. (The owner: "let 'em show properly within a range of
/// about 170m", "past that lofi it".) A patch of trees changes as one, when its
/// nearest edge is so far off.
pub const TWIGS_WITHIN: f64 = 170.0;

/// The plants of one patch on the graphics card.
struct Plants {
    instances: wgpu::Buffer,
    /// Runs of plants drawn in one call: their shape, the first of them,
    /// how many, how far they are drawn as a share of the trees' distance,
    /// and the height of the tallest in metres.
    runs: Vec<(u16, u32, u32, f32, f32)>,
    /// Whether they are near enough to be drawn in full.
    full: bool,
    /// How far the furthest of them is seen, as a share of how far trees are.
    reach: f32,
}

/// Bytes between the places of two patches in the buffer that plants read
/// them from: what graphics cards ask for.
const PLACE_STEP: u64 = 256;

/// Refers to a patch held by the renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatchSlot(usize);

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PatchInstance {
    offset: [f32; 3],
    morph: [f32; 2],
    fade: f32,
}

/// Folds a direction onto a square, so that two small numbers describe it.
fn pack_direction(n: Vec3) -> [i16; 2] {
    let n = n / (n.x.abs() + n.y.abs() + n.z.abs());
    let sign = |v: f32| if v < 0.0 { -1.0 } else { 1.0 };
    let (x, y) = if n.z >= 0.0 {
        (n.x, n.y)
    } else {
        ((1.0 - n.y.abs()) * sign(n.x), (1.0 - n.x.abs()) * sign(n.y))
    };
    [x, y].map(|v| (v * 32767.0).round() as i16)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_proj: Mat4,
    cam_x: Vec4,
    cam_y: Vec4,
    cam_z: Vec4,
    sun: Vec4,
    /// Planet centre as seen from the camera; w is the radius.
    center: Vec4,
    /// x: camera height above sea level, y: angle of one pixel, z and w: the planet's turn.
    misc: Vec4,
    moon: Vec4,
    moon_count: Vec4,
    ring: Vec4,
    heights: Vec4,
    pulls: [Vec4; MAX_PULLS],
    /// Number of waves, wind, surf phase, swash phase.
    sea: Vec4,
    /// Camera position, repeating every 1024 m: anchors small patterns to the ground.
    anchor: Vec4,
    /// How many times 1024 m lie between it and the planet's middle.
    turns: Vec4,
    skims: Vec4,
    /// x: seconds for what moves on water.
    ticks: Vec4,
    /// The wind along the ground at the camera, in m/s; w: its speed.
    breeze: Vec4,
    sun_look: Vec4,
    sun_pole: Vec4,
    sun_counts: Vec4,
    spots: [Vec4; MAX_SPOTS],
    /// 1 for what is left out: clouds, air, what lies on the ground.
    skip: Vec4,
    /// What the air is made of, see air.rs, and what tint the look gives it.
    air: [Vec4; 3],
    air_tint: Vec4,
    /// Sunlight on the ground for each height of the sun, then sky light.
    day: [Vec4; 64],
    fall: Vec4,
    body: Vec4,
    body_more: Vec4,
    vent: Vec4,
    vent_wind: Vec4,
    vent_high: Vec4,
    drifts: [Vec4; 3],
    vent_more: Vec4,
    /// The water in a cave: how deep the eye is under it, and how high its
    /// flood stands over the sea.
    drowned: Vec4,
    home: Vec4,
    home_x: Vec4,
    home_y: Vec4,
    look: [Vec4; 16],
    lights: [Vec4; 2 * MAX_LIGHTS],
    moons: [[Vec4; 5]; MAX_MOONS],
    waves: [[Vec4; 3]; MAX_WAVES],
    airs: [Vec4; 4],
    /// See [`crate::falls::Falls::sprays`].
    sprays: [Vec4; 5 * crate::falls::SPRAYS],
    lake: Vec4,
    damp: Vec4,
    burning: [Vec4; MAX_BURNING],
    burning_way: [Vec4; MAX_BURNING],
    burning_reach: [Vec4; 32],
    burning_more: [Vec4; MAX_BURNING],
    burning_far: Vec4,
    vent_was: Vec4,
    struck: [Vec4; STRUCK],
}

/// So many strokes of lightning that the program tells of are drawn at once.
pub const STRUCK: usize = 4;

/// So many fires that burn now are shown on the ground at once.
pub const MAX_BURNING: usize = 4;

/// A fire that burns now, for the ground behind its front (`burning_here`).
#[derive(Clone, Copy, Debug)]
pub struct Burning {
    /// Where it began.
    pub at: WorldPos,
    /// Which way the wind drives it.
    pub before: Vec3,
    /// The share of its reach it has run, and how hot it is.
    pub share: f32,
    pub hot: f32,
    /// Metres it will run along 32 ways round, the first before the wind.
    pub reach: [f32; 32],
    /// Seconds its whole run lasts.
    pub seconds: f32,
    /// Metres its flames stand on the ground, and metres up to which they
    /// light the branches of a tree.
    pub flame: f32,
    pub climbs: f32,
    /// Seconds that what stands there burns with flames.
    pub burns: f32,
}

const MAX_WAVES: usize = 72;
const MAX_MOONS: usize = 4;
/// Cells of the box of moving air.
const AIRS: [u32; 3] = [40, 40, 24];
/// Drops or flakes around the eye at most.
const DROPS: u32 = 16000;
/// A glow, 26 pieces of trunk and 4 twigs of 7 pieces.
const BOLT_CORNERS: u32 = 6 * (1 + 26 + 9 * 7 + 9 * 4);
/// Flashes at once: 108 of storms, 26 of a volcano's column, and the one
/// that the program tells of (`Conditions::struck`). See
/// `flash` in falling.wgsl.
const FLASHES: u32 = 108 + 26 + STRUCK as u32;
/// Bytes kept for the tables; they take about a tenth of it.
const TABLES_ROOM: u64 = 65_536;
const MAX_PULLS: usize = 6;
const MAX_SPOTS: usize = 10;
/// Small lamps that light what is around them.
pub const MAX_LIGHTS: usize = 12;

/// One of the waves that make up the sea.
#[derive(Clone, Copy, Debug)]
pub struct SeaWave {
    /// Direction of travel, times 2 pi over the wavelength.
    pub k: Vec3,
    /// `k` without its upward part.
    pub along: Vec3,
    /// Height of the crest around the camera, in metres.
    pub amplitude: f32,
    /// Phase at the camera, now.
    pub phase: f32,
}

/// One moon, as it stands in the sky.
#[derive(Clone, Copy, Debug)]
pub struct MoonView {
    pub center: WorldPos,
    pub radius: f32,
    /// Its frame; z points at the planet.
    pub turn: [Vec3; 3],
    /// Lit share of its face.
    pub lit: f32,
    /// Air at its ground in bar, share under water and under ice.
    pub air: f32,
    pub water: f32,
    pub ice: f32,
    /// How volcanic it is, from 0 to 1.
    pub fire: f32,
    /// A number of its own, so that no two moons have the same face.
    pub seed: f32,
}

/// A moon that is the world below.
#[derive(Clone, Copy, Debug)]
pub struct BodyView {
    /// The same number as in its `MoonView`.
    pub seed: f32,
    pub radius: f32,
    pub air: f32,
    pub water: f32,
    pub ice: f32,
    pub fire: f32,
}

/// The planet that all moons circle.
#[derive(Clone, Copy, Debug)]
pub struct HomeView {
    pub center: WorldPos,
    pub radius: f32,
    /// Right and up in its portrait, each divided by the tangent of half the
    /// portrait's angle. Zero while we stand on it.
    pub right: Vec3,
    pub up: Vec3,
    /// Lit share of its face.
    pub lit: f32,
}

/// The last of the rubble from the old moon: a faint ring.
#[derive(Clone, Copy, Debug)]
pub struct RubbleView {
    pub axis: Vec3,
    /// How far it has gone around, in radians.
    pub gone_around: f32,
}

/// The sun as it stands in the sky, besides its place and size.
#[derive(Clone, Debug)]
pub struct SunView {
    /// Its colour in the middle of the disc.
    pub color: Vec3,
    /// From 0, quiet, to 1: many spots, flames and streamers.
    pub activity: f32,
    pub pole: Vec3,
    /// For its boiling and streamers.
    pub clock: f32,
    /// Direction from the middle of the sun, and radius as a share of the sun's.
    pub spots: Vec<(Vec3, f32)>,
}

/// The air, in numbers. From `tc_worldgen::heavens::air`.
#[derive(Clone, Copy, Debug)]
pub struct AirView {
    /// Share of light that clear air scatters, and that ozone swallows.
    pub clear: Vec3,
    pub ozone: Vec3,
    /// The layer of ozone: height of its middle, and half its thickness.
    pub ozone_height: f32,
    pub ozone_reach: f32,
    pub dust: f32,
    /// How strongly dust throws light forwards.
    pub forward: f32,
    pub height: f32,
    pub dust_height: f32,
    /// For 32 heights of the sun: light from the sun, and from the sky.
    pub day: [(Vec3, Vec3); 32],
}

/// Parts of the picture that can be left out, to measure what each costs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Skip {
    pub clouds: bool,
    pub air: bool,
    /// What lies on the ground: its covers and their patterns.
    pub ground: bool,
    /// Trees, bushes, grass.
    pub plants: bool,
    /// A volcano's smoke, and its shadow.
    pub smoke: bool,
}

/// The water in the air of a room of a cave: see `vapour.rs`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Damp {
    /// How many degrees its rock is colder than what makes its air leave water.
    pub dew: f32,
    /// Grams of drops to a cubic metre: right over its water, and everywhere.
    pub over_water: f32,
    pub all_round: f32,
}

/// The lake in a room of a cave.
#[derive(Clone, Copy, Debug)]
pub struct Lake {
    /// The middle of its face, metres to its shore, and how high it stands over
    /// the sea.
    pub at: WorldPos,
    pub half: f32,
    pub high: f32,
}

/// Something near by that glows and lights what is around it.
#[derive(Clone, Copy, Debug)]
pub struct SmallLamp {
    pub at: WorldPos,
    /// Metres that its light reaches.
    pub reach: f32,
    pub color: Vec3,
}

/// Lights and water of a planet at one moment.
#[derive(Clone, Debug)]
pub struct Conditions {
    /// If the eye is under water. The world under the sea is then drawn
    /// instead of the one above.
    pub under: Option<crate::UnderView>,
    /// Metres: the highest mountains to allow for when deciding what is
    /// behind the horizon.
    pub highest: f64,
    pub sun: DVec3,
    /// Angular radius of the sun's disc as it is drawn.
    pub sun_radius: f32,
    pub sun_look: SunView,
    pub air: AirView,
    pub exposure: crate::Exposure,
    pub shading: crate::Shading,
    /// The nearest things that glow; at most `MAX_LIGHTS` are used.
    pub lights: Vec<SmallLamp>,
    /// The fires that burn near; at most `MAX_BURNING` are used.
    pub burning: Vec<Burning>,
    /// Hot air over fire, through which what lies behind trembles: where
    /// the foot of each such column is, metres that it stands high, and
    /// how strong it is, from 0 to 1. The nearest eight are shown.
    pub heat: Vec<(WorldPos, f32, f32)>,
    /// How much the air trembles over hot ground far off, from 0 to 1.
    pub mirage: f32,
    /// Steam that stands over fire on which it rains: bodies of mist as a
    /// fall's spray is one, each with its middle. They take the places
    /// that the falls near by leave free.
    pub steams: Vec<(WorldPos, crate::Spray)>,
    /// A stroke of lightning that the program itself has let come to ground
    /// (one that may light a fire): where, and seconds since. It is drawn
    /// as the storms' own are, so that what is seen is what has happened.
    pub struck: Vec<(WorldPos, f32)>,
    /// Whether the last of them is a torch in the hand, which throws shadows.
    pub torch: bool,
    /// How dark it is around the eye: 1 deep in a cave.
    pub dark: f32,
    /// How far the eye is under the spell of the deep, from 0 to 1.
    pub deep: f32,
    /// In the world beneath: metres from its sea to its roof. Else nought.
    pub roof: f32,
    /// In a cave: metres of water over the eye, nought if none; and how high
    /// over the sea its flood stands, far below all if there is none.
    pub drowned: (f32, f32),
    /// Metres over the sea that the lake stands in the room of a cave one is in.
    pub lake: Option<Lake>,
    /// The air of that room.
    pub damp: Damp,
    /// How much mist lies in the low air here, 1 being a damp and mild day's,
    /// and the height of the land that it lies on, in metres.
    pub mist: (f32, f32),
    pub skip: Skip,
    /// The moon is drawn this many times larger than it is.
    pub sky_size: f32,
    pub weather: crate::weather::WeatherView,
    /// The pull of the world below at its ground, in m/s²: the planet's, or
    /// that of the moon stood on. See `tc_worldgen::gravity`.
    pub pull: f32,
    /// If the world below is a moon.
    pub body: Option<BodyView>,
    /// The planet, whether we stand on it or on one of its moons.
    pub home: HomeView,
    /// Rain and snow.
    pub fall: crate::FallView,
    /// The volcano whose smoke and fire are shown.
    pub vent: crate::VentView,
    /// The ground's pattern is made of squares; so many fit into the height of the picture.
    pub squares: f32,
    /// Greatest first.
    pub moons: Vec<MoonView>,
    pub rubble: RubbleView,
    /// How far the planet has turned against the stars, in radians.
    pub turn: f64,
    /// The number that this world's stars are made from: see `heavens/stars.rs`.
    pub stars: u32,
    /// Towards the light that stands in no chart, as long as it is bright; nought where it
    /// is not to be seen. See `heavens/stranger.rs`.
    pub stranger: Vec3,
    /// Every body that raises a tide: its direction from the planet's centre,
    /// and the greatest rise of the sea under it, in metres.
    pub pulls: Vec<(Vec3, f32)>,
    /// Which of `LOOKS` to draw with.
    pub look: usize,
    /// The retro look: one of `RETRO`, or none.
    pub retro: Option<usize>,
    /// The share of that look's lines that is drawn, up to 1: fewer on a
    /// card that cannot keep the pace.
    pub lines: f32,
    /// For clouds that drift.
    pub clock: f32,
    /// Longest first.
    pub waves: Vec<SeaWave>,
    /// Metres per second.
    pub wind: f32,
    /// Seconds that pass as the viewer's do, for what moves on water; repeating.
    pub seconds: f32,
    /// The weather's wind along the ground at the camera, in m/s.
    pub breeze: glam::Vec3,
    /// Metres that the wind has carried the skin of the water, modulo 1024.
    pub skims: glam::Vec3,
    /// Metres from the camera within which plants stand as objects. Beyond,
    /// they are the figures painted on the ground.
    pub plants_end: f32,
    /// How far lines of surf have rolled in, from 0 to 1, repeating.
    pub surf: f32,
    /// Water running up the beach and back, from 0 to 2 pi, repeating.
    pub swash: f32,
}

/// Leaves and bark on the graphics card.
struct PlantPictures {
    leaves: wgpu::TextureView,
    leaves_look: wgpu::Sampler,
    barks: wgpu::TextureView,
    barks_look: wgpu::Sampler,
}

/// The ground of a patch, as it is handed over.
pub struct PatchGround<'a> {
    pub center: WorldPos,
    pub vertices: &'a [PatchVertex],
    /// Its own triangles, where the shared ones would show teeth.
    pub triangles: Option<&'a [u16]>,
    /// The same with squares left out where a piece of cliff stands
    /// (`PlanetRenderer::set_open`).
    pub open: Option<&'a [u16]>,
}

struct Patch {
    center: WorldPos,
    /// Metres from the centre to the farthest point.
    reach: f64,
    vertices: wgpu::Buffer,
    /// Its own triangles, where the shared ones would show teeth.
    triangles: Option<wgpu::Buffer>,
    /// Its triangles where a piece of cliff takes the place of some of it,
    /// and whether that piece stands.
    open: Option<wgpu::Buffer>,
    opened: bool,
    /// How many corners its own list has, if it is no square of ground: then
    /// it is always drawn whole.
    loose: Option<u32>,
    plants: Option<Plants>,
    /// Its lowest and highest ground, in metres from the average sea.
    heights: (f64, f64),
    life: Option<crate::sea::Life>,
}

impl Patch {
    /// How many corners that list has; `shared` is how many the shared one has.
    fn corners(&self, shared: u32) -> u32 {
        match &self.open {
            Some(open) if self.opened => (open.size() / 2) as u32,
            _ => self.loose.unwrap_or(shared),
        }
    }

    /// The list of triangles that is drawn, if not the shared one.
    fn list(&self) -> Option<&wgpu::Buffer> {
        self.open
            .as_ref()
            .filter(|_| self.opened)
            .or(self.triangles.as_ref())
    }
}

/// Triangles of a patch's top, without the curtains at its edges, from every
/// point to only its corners. `count`: how many indices a whole patch has.
fn coarse_patches(gpu: &Gpu, count: usize) -> (wgpu::Buffer, Vec<std::ops::Range<u32>>, u32) {
    // Six for each cell of the top, and six for each cell of four edges.
    let cells = (1..256u32)
        .find(|c| (6 * c * c + 24 * c) as usize == count)
        .expect("a patch is a square with four curtains");
    let row = cells as u16 + 1;
    let (mut all, mut parts) = (Vec::new(), Vec::new());
    for k in 0..=cells.trailing_zeros() {
        let step = 1u16 << k;
        let first = all.len() as u32;
        for j in (0..cells as u16).step_by(step.into()) {
            for i in (0..cells as u16).step_by(step.into()) {
                let a = j * row + i;
                let (b, c, d) = (a + step, a + step * row + step, a + step * row);
                all.extend([a, b, c, a, c, d]);
            }
        }
        parts.push(first..all.len() as u32);
    }
    let buffer = gpu
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("coarse patches"),
            contents: bytemuck::cast_slice(&all),
            usage: wgpu::BufferUsages::INDEX,
        });
    (buffer, parts, cells)
}

/// The second step of the retro look: a small picture, enlarged and dithered.
struct Retro {
    format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    settings: wgpu::Buffer,
    /// The small picture, for its size.
    small: Option<((u32, u32), wgpu::TextureView, wgpu::BindGroup)>,
}

impl Retro {
    fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let module = device.create_shader_module(wgpu::include_wgsl!("retro.wgsl"));
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("retro"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("retro"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("retro"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_retro"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_retro"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        Self {
            format,
            pipeline,
            layout,
            // Hard pixel edges: no blending between neighbours.
            sampler: device.create_sampler(&wgpu::SamplerDescriptor::default()),
            settings: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("retro"),
                size: 16 * 19,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            small: None,
        }
    }

    /// Makes sure there is a small picture of this size to draw into.
    fn prepare(&mut self, gpu: &Gpu, size: (u32, u32), style: &crate::look::RetroStyle) {
        let mut numbers = [Vec4::ZERO; 19];
        numbers[0] = Vec4::new(size.0 as f32, size.1 as f32, style.steps, style.way as f32);
        numbers[1] = Vec3::from(style.ink).extend(style.lines_strength);
        numbers[2] = Vec3::from(style.paper).extend(style.middle);
        for (slot, colour) in numbers[3..].iter_mut().zip(crate::look::SIXTEEN) {
            *slot = Vec3::from(colour).extend(1.0);
        }
        gpu.queue
            .write_buffer(&self.settings, 0, bytemuck::bytes_of(&numbers));
        if self.small.as_ref().is_some_and(|s| s.0 == size) {
            return;
        }
        let view = gpu
            .device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("retro"),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("retro"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.settings.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        self.small = Some((size, view, bind));
    }
}

pub struct PlanetRenderer {
    globals: UniformBlock,
    airs: crate::airs::AirsBox,
    pipelines: Pipelines,
    /// Of the ground, of plants, and of figures.
    layouts: [wgpu::PipelineLayout; 3],
    figures: crate::figures::Figures,
    falls: crate::falls::Falls,
    /// The sheets of fires that burn: hung up and drawn as falling water is.
    fires: crate::falls::Falls,
    ground: GroundText,
    indices: wgpu::Buffer,
    index_count: u32,
    /// The top of a patch in every second, fourth, ... point, for the maps of
    /// the land; where each begins and ends; and the cells along a side.
    coarse: (wgpu::Buffer, Vec<std::ops::Range<u32>>, u32),
    patches: Vec<Option<Patch>>,
    /// Buffers of forgotten patches, ready to be filled again.
    spare: Vec<wgpu::Buffer>,
    offsets: wgpu::Buffer,
    drawn: usize,
    develop: crate::develop::Develop,
    retro: Retro,
    weather: crate::weather::WeatherMap,
    plant_corners: wgpu::Buffer,
    plant_triangles: wgpu::Buffer,
    plant_forms: Vec<[(u32, u32, i32); 2]>,
    plant_twigs: Vec<u32>,
    plant_clumps: usize,
    plant_calls: usize,
    /// Where each patch with plants lies from the camera, one after another.
    plant_places: wgpu::Buffer,
    plant_leaves: PlantPictures,
    plant_places_layout: wgpu::BindGroupLayout,
    plant_places_bind: wgpu::BindGroup,
    plants_drawn: usize,
    shade: crate::shade::Shade,
    /// Draws the land from above, and plants as the light sees them.
    land_heights: wgpu::RenderPipeline,
    plant_shadows: wgpu::RenderPipeline,
    rock_shadows: wgpu::RenderPipeline,
    mist: crate::mist::Mist,
    /// The world under the sea.
    sea: crate::sea::Sea,
    /// Those that live near by.
    beasts: Option<crate::beasts::Beasts>,
    mouth: crate::gate::Mouth,
    /// The planet's drawing code, for all that is drawn with it.
    module: wgpu::ShaderModule,
}

fn plant_places(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    pictures: &PlantPictures,
    patches: u64,
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("places of patches with plants"),
        size: patches * PLACE_STEP,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("places of patches with plants"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &buffer,
                    offset: 0,
                    size: wgpu::BufferSize::new(16),
                }),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&pictures.leaves),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&pictures.leaves_look),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: wgpu::BindingResource::TextureView(&pictures.barks),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: wgpu::BindingResource::Sampler(&pictures.barks_look),
            },
        ],
    });
    (buffer, bind)
}

/// Puts the tables of covers, zones and liquids into the graphics card's
/// memory. The card does that itself, from the text of the table, so that
/// nothing has to be packed by hand here.
fn tables(gpu: &Gpu, ground_table: &str) -> wgpu::Buffer {
    let device = &gpu.device;
    let label = Some("tables");
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label,
        source: wgpu::ShaderSource::Wgsl(
            format!(
                "{ground_table}\n{}\n{}",
                include_str!("tables.wgsl"),
                include_str!("tables_fill.wgsl")
            )
            .into(),
        ),
    });
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label,
        size: TABLES_ROOM,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
    });
    let fill = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label,
        layout: None,
        module: &module,
        entry_point: Some("cs_fill"),
        compilation_options: Default::default(),
        cache: None,
    });
    let bind = |layout: &wgpu::BindGroupLayout| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label,
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        })
    };
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&fill);
        pass.set_bind_group(0, &bind(&fill.get_bind_group_layout(0)), &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    gpu.queue.submit([encoder.finish()]);
    buffer
}

/// What draws the ground, the sky and the plants.
struct Pipelines {
    /// The ground under the sky; loose pieces and caves; a moon's; and the
    /// world's beneath. Each program holds only what it needs.
    ground: wgpu::RenderPipeline,
    rock: wgpu::RenderPipeline,
    moon: wgpu::RenderPipeline,
    deep: wgpu::RenderPipeline,
    sky: wgpu::RenderPipeline,
    plants: wgpu::RenderPipeline,
    /// The same plants, drawn first without colour: see [`Drawn::PlantOutlines`].
    plant_outlines: wgpu::RenderPipeline,
    drops: wgpu::RenderPipeline,
    bolts: wgpu::RenderPipeline,
    flash: wgpu::RenderPipeline,
    figures: wgpu::RenderPipeline,
    /// Water that falls.
    sheets: wgpu::RenderPipeline,
    /// What the air tears out of it.
    pieces: wgpu::RenderPipeline,
    /// Fire that burns: the sheets of its flames.
    flames: wgpu::RenderPipeline,
    /// The same, their edges: laid thinly over what is behind them.
    flame_edges: wgpu::RenderPipeline,
}

/// The drawing code of the planet in one way of drawing.
fn shader_module(gpu: &Gpu, ground: &GroundText, way: Way) -> wgpu::ShaderModule {
    let text = [
        &ground.tables,
        include_str!("tables.wgsl"),
        &way.shader(include_str!("planet.wgsl"), ground),
        include_str!("gravity.wgsl"),
        include_str!("air.wgsl"),
        include_str!("clouds.wgsl"),
        include_str!("sun.wgsl"),
        include_str!("moons.wgsl"),
        include_str!("falling.wgsl"),
        include_str!("mood.wgsl"),
        include_str!("shade.wgsl"),
        include_str!("mist.wgsl"),
        include_str!("beasts.wgsl"),
        include_str!("gate.wgsl"),
        include_str!("figures.wgsl"),
        include_str!("falls.wgsl"),
        include_str!("fires.wgsl"),
    ]
    .join("\n");
    let checks = wgpu::ShaderRuntimeChecks {
        force_loop_bounding: way.guarded,
        ..Default::default()
    };
    // Safety: every loop of these shaders counts up to a fixed end.
    unsafe {
        gpu.device.create_shader_module_trusted(
            wgpu::ShaderModuleDescriptor {
                label: Some("planet"),
                source: wgpu::ShaderSource::Wgsl(text.into()),
            },
            checks,
        )
    }
}

/// How the corners of the ground and of its patches lie in memory.
const CORNERS_0: [wgpu::VertexAttribute; 12] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32, 2 => Snorm16x2, 3 => Snorm16x2, 4 => Float16x4,
    8 => Unorm16x4, 9 => Unorm8x4, 10 => Unorm8x4, 11 => Float32, 12 => Float16x4, 13 => Unorm8x4,
    14 => Float32
];
const CORNERS_1: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![5 => Float32x3, 6 => Float32x2, 7 => Float32];
const CORNERS_2: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x4, 3 => Float32x2, 4 => Float32x3];
const CORNERS_3: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4, 5 => Float32x2, 6 => Unorm8x4];

fn ground_buffers() -> [Option<wgpu::VertexBufferLayout<'static>>; 2] {
    [
        Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<PatchVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &CORNERS_0,
        }),
        Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<PatchInstance>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &CORNERS_1,
        }),
    ]
}

/// How the corners of plants and the plants themselves lie in memory.
fn plant_buffers() -> [Option<wgpu::VertexBufferLayout<'static>>; 2] {
    [
        Some(wgpu::VertexBufferLayout {
            array_stride: 36,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &CORNERS_2,
        }),
        Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<PlantInstance>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &CORNERS_3,
        }),
    ]
}

impl Pipelines {
    fn new(
        gpu: &Gpu,
        layout: &wgpu::PipelineLayout,
        plant_layout: &wgpu::PipelineLayout,
        figure_layout: &wgpu::PipelineLayout,
        module: &wgpu::ShaderModule,
    ) -> Self {
        let light = crate::develop::LIGHT;
        let (buffers, plant_buffers) = (ground_buffers(), plant_buffers());
        let make = |stages, buffers: &[_], sky| {
            let drawn = if sky { Drawn::Sky } else { Drawn::Solid };
            pipeline(gpu, light, layout, module, stages, buffers, drawn)
        };
        let water = [
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<crate::FallCorner>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &crate::falls::CORNERS,
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: 16,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &crate::falls::PLACES,
            }),
        ];
        let water = |stages, drawn| pipeline(gpu, light, layout, module, stages, &water, drawn);
        let torn = [
            Some(wgpu::VertexBufferLayout {
                array_stride: 12,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &crate::falls::KIT,
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<crate::Piece>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &crate::falls::PIECES,
            }),
        ];
        let falling = |stages, drawn| pipeline(gpu, light, layout, module, stages, &[], drawn);
        let planted = |stages, drawn| {
            pipeline(
                gpu,
                light,
                plant_layout,
                module,
                stages,
                &plant_buffers,
                drawn,
            )
        };
        let figures = || {
            pipeline(
                gpu,
                light,
                figure_layout,
                module,
                ("vs_figure", "fs_figure"),
                &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<crate::FigureCorner>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &crate::figures::CORNERS,
                })],
                Drawn::BothSides,
            )
        };
        // Each is a program of its own for the card, and to translate one takes
        // up to seconds: so they are made side by side.
        let outlines = ("vs_plant", "fs_plant_outline");
        std::thread::scope(|scope| {
            let ground = scope.spawn(|| make(("vs_ground", "fs_ground"), &buffers, false));
            let rock = scope.spawn(|| make(("vs_ground", "fs_rock"), &buffers, false));
            let moon = scope.spawn(|| make(("vs_ground", "fs_moon"), &buffers, false));
            let deep = scope.spawn(|| make(("vs_ground", "fs_deep"), &buffers, false));
            let sky = scope.spawn(|| make(("vs_sky", "fs_sky"), &[], true));
            let drops = scope.spawn(|| falling(("vs_drop", "fs_drop"), Drawn::Veil));
            let bolts = scope.spawn(|| falling(("vs_bolt", "fs_bolt"), Drawn::Light));
            let flash = scope.spawn(|| falling(("vs_flash", "fs_flash"), Drawn::Flash));
            let figures = scope.spawn(figures);
            let sheets = scope.spawn(|| water(("vs_fall", "fs_fall"), Drawn::BothSides));
            let flames = scope.spawn(|| water(("vs_flame", "fs_flame"), Drawn::BothSides));
            let flame_edges = scope.spawn(|| water(("vs_flame", "fs_flame_edge"), Drawn::Veil));
            let pieces = scope.spawn(|| {
                let stages = ("vs_piece", "fs_piece");
                pipeline(gpu, light, layout, module, stages, &torn, Drawn::BothSides)
            });
            let plant_outlines = scope.spawn(|| planted(outlines, Drawn::PlantOutlines));
            let plants = scope.spawn(|| planted(("vs_plant", "fs_plant"), Drawn::PlantColours));
            Self {
                ground: made(ground),
                rock: made(rock),
                moon: made(moon),
                deep: made(deep),
                sky: made(sky),
                drops: made(drops),
                bolts: made(bolts),
                flash: made(flash),
                figures: made(figures),
                sheets: made(sheets),
                pieces: made(pieces),
                flames: made(flames),
                flame_edges: made(flame_edges),
                plant_outlines: made(plant_outlines),
                plants: made(plants),
            }
        })
    }
}

/// What a helping thread has made. Should it have failed, so does the caller,
/// with the same words.
fn made<T>(by: std::thread::ScopedJoinHandle<T>) -> T {
    by.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
}

impl PlanetRenderer {
    /// Hangs a portrait of the planet into the sky. See `HomeView`.
    pub fn set_portrait(&mut self, gpu: &Gpu, portrait: &wgpu::TextureView) {
        self.weather.set_portrait(gpu, portrait);
    }

    /// The weather of the last picture, for the program to look at.
    pub fn weather_sheet(&self, gpu: &Gpu) -> crate::WeatherSheet {
        self.weather.read(gpu)
    }

    /// Draws in another way from now on. The picture stays the same.
    /// The skins of creatures, people and hands, each in a place of its own.
    pub fn set_skin(&mut self, gpu: &Gpu, slot: usize, side: u32, dots: &[[f32; 3]]) {
        self.figures.set_skin(gpu, slot, side, dots);
    }

    pub fn has_skin(&self, slot: usize) -> bool {
        self.figures.has_skin(slot)
    }

    /// The bodies to draw from now on.
    pub fn set_figures(&mut self, gpu: &Gpu, figures: &[crate::Figure]) {
        self.figures.prepare(gpu, figures);
    }

    /// Hangs up a waterfall under a name, or in place of what has that name.
    pub fn add_fall(&mut self, gpu: &Gpu, name: u64, fall: &crate::Fall) {
        self.falls.add(gpu, name, fall);
    }

    pub fn remove_fall(&mut self, name: u64) {
        self.falls.remove(name);
    }

    /// Hangs up the flames of a fire under a name, or in place of what has
    /// that name: sheets whose corners say how far along the front they are
    /// (metres), how high (a share of the flames' height), how tall the
    /// flames are (metres) and a number of the fire's own; then how fiercely
    /// it burns there, and which sheet it is.
    pub fn add_fire(&mut self, gpu: &Gpu, name: u64, flames: &crate::Fall) {
        self.fires.add(gpu, name, flames);
    }

    pub fn remove_fire(&mut self, name: u64) {
        self.fires.remove(name);
    }

    pub fn set_way(&mut self, gpu: &Gpu, way: Way) {
        let [layout, plants, figures] = &self.layouts;
        self.module = shader_module(gpu, &self.ground, way);
        self.pipelines = Pipelines::new(gpu, layout, plants, figures, &self.module);
        if let Some(beasts) = &mut self.beasts {
            beasts.forget_pipes();
        }
        self.dress_beasts(gpu);
    }

    /// Who may be drawn from now on; and by `set_herd` where they are.
    pub fn set_beasts(&mut self, gpu: &Gpu, kinds: &[crate::Kind]) {
        // The ways of drawing are kept: to make them stops the picture.
        let before = self.beasts.take();
        self.beasts = Some(crate::beasts::Beasts::new(gpu, kinds, before));
        self.dress_beasts(gpu);
    }

    pub fn set_herd(&mut self, herd: crate::Herd) {
        if let Some(beasts) = &mut self.beasts {
            beasts.herd = herd;
        }
    }

    /// Corners of beasts in the last picture.
    pub fn beasts_drawn(&self) -> u32 {
        self.beasts.as_ref().map_or(0, |b| b.count())
    }

    /// The mouth of a gate, if one is near enough to be seen.
    /// Shows this in the mouth of the gate from now on, or, without it, a
    /// place made up to be like it.
    pub fn set_behind(&mut self, behind: Option<&crate::Behind>) {
        self.mouth.open(behind);
    }

    /// Keeps the light of the picture drawn last as one side of what lies
    /// behind another world's gate.
    pub fn keep_light(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        behind: &crate::Behind,
        side: u32,
    ) {
        self.develop.keep(encoder, behind.light(), side);
    }

    pub fn set_mouth(&mut self, view: Option<crate::MouthView>) {
        self.mouth.view = view;
    }

    fn dress_beasts(&mut self, gpu: &Gpu) {
        let module = &self.module;
        if self.beasts.as_ref().is_none_or(|b| b.lacks_pipes()) {
            self.mouth.set_pipes(
                gpu,
                module,
                [
                    &self.globals.bind_layout,
                    &self.weather.layout,
                    &self.shade.layout,
                ],
            );
        }
        if let Some(beasts) = &mut self.beasts {
            let loose = gpu
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("shadows of beasts"),
                    bind_group_layouts: &[
                        Some(&self.globals.bind_layout),
                        Some(&self.shade.map_layout),
                    ],
                    immediate_size: 0,
                });
            if beasts.lacks_pipes() {
                beasts.set_shade(gpu, &loose, module);
                beasts.set_pipe(gpu, &self.layouts[1], module);
            }
            beasts.bind(
                gpu,
                &self.plant_places_layout,
                &self.plant_places,
                (&self.plant_leaves.leaves, &self.plant_leaves.leaves_look),
            );
        }
    }

    /// `triangles` lists the corners of every triangle; all patches share it.
    /// `ground` tells `planet.wgsl` about the covers of the ground.
    pub fn new(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        triangles: &[u16],
        ground: &GroundText,
        shapes: &PlantShapes,
        sea: &crate::SeaShapes,
    ) -> Self {
        let mut globals = UniformBlock::new(gpu, size_of::<Globals>());
        let airs = crate::airs::AirsBox::new(gpu, &mut globals, AIRS);
        let tables = tables(gpu, &ground.tables);
        // Besides its numbers, the planet reads the weather map.
        let weather = crate::weather::WeatherMap::new(gpu);
        let shade = crate::shade::Shade::new(gpu, &tables);
        let layout_of = |groups: &[Option<&wgpu::BindGroupLayout>]| {
            gpu.device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("planet"),
                    bind_group_layouts: groups,
                    immediate_size: 0,
                })
        };
        // Plants also read where their patch lies, one place per patch.
        let plant_places_layout =
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("places of patches with plants"),
                    entries: &[
                        wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::VERTEX,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: true,
                                min_binding_size: wgpu::BufferSize::new(16),
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 1,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Texture {
                                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                                view_dimension: wgpu::TextureViewDimension::D2,
                                multisampled: false,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 2,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                            count: None,
                        },
                        // Numbers 3 to 5 of this group belong to the mist.
                        wgpu::BindGroupLayoutEntry {
                            binding: 6,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Texture {
                                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                                view_dimension: wgpu::TextureViewDimension::D2Array,
                                multisampled: false,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 7,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                            count: None,
                        },
                    ],
                });
        // One layout for all that is drawn into the scene. There were two,
        // the ground's without the places of plants, and the picture went
        // from one to the other and back between ground, plants and sky.
        // On Direct3D 12 the rain, the first thing after that to read the
        // shadows' maps, then lost the device: on a real card as on the
        // test machine. With one layout nothing is switched.
        let plant_layout = layout_of(&[
            Some(&globals.bind_layout),
            Some(&weather.layout),
            Some(&plant_places_layout),
            Some(&shade.layout),
        ]);
        let layout = plant_layout.clone();
        let figures = crate::figures::Figures::new(gpu);
        let figure_layout = layout_of(&[
            Some(&globals.bind_layout),
            Some(&weather.layout),
            Some(&figures.layout),
            Some(&shade.layout),
        ]);
        // The leaf texture, with its smaller copies. Pixels stay hard-edged
        // up close, as the look asks; between copies it blends.
        let picture = |label, side: u32, all: &[&Vec<Vec<u8>>]| {
            let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: side,
                    height: side,
                    depth_or_array_layers: all.len() as u32,
                },
                mip_level_count: all[0].len() as u32,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            for (layer, sizes) in all.iter().enumerate() {
                for (level, pixels) in sizes.iter().enumerate() {
                    let wide = side >> level;
                    gpu.queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &texture,
                            mip_level: level as u32,
                            origin: wgpu::Origin3d {
                                z: layer as u32,
                                ..Default::default()
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        pixels,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(4 * wide),
                            rows_per_image: Some(wide),
                        },
                        wgpu::Extent3d {
                            width: wide,
                            height: wide,
                            depth_or_array_layers: 1,
                        },
                    );
                }
            }
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(if all.len() > 1 {
                    wgpu::TextureViewDimension::D2Array
                } else {
                    wgpu::TextureViewDimension::D2
                }),
                ..Default::default()
            })
        };
        let look = |label, address| {
            gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some(label),
                address_mode_u: address,
                address_mode_v: address,
                mag_filter: wgpu::FilterMode::Nearest,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            })
        };
        let barks: Vec<_> = shapes.barks.1.iter().collect();
        let plant_leaves = PlantPictures {
            leaves: picture("leaves", shapes.leaves.0, &[&shapes.leaves.1]),
            leaves_look: look("leaves", wgpu::AddressMode::ClampToEdge),
            barks: picture("barks", shapes.barks.0, &barks),
            // Bark goes around and up a trunk without end.
            barks_look: look("barks", wgpu::AddressMode::Repeat),
        };
        let (plant_places, plant_places_bind) =
            plant_places(gpu, &plant_places_layout, &plant_leaves, 64);
        let module = shader_module(gpu, ground, Way::usual_on(gpu.info.backend));
        let (buffers, plant_buffers) = (ground_buffers(), plant_buffers());
        let fixed = |label, contents: &[u8], usage| {
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents,
                    usage,
                })
        };
        // The maps that shade is read from.
        let map_pipeline = |stages: (&str, &str),
                            layout: &wgpu::PipelineLayout,
                            buffers: &[Option<wgpu::VertexBufferLayout>],
                            color: Option<wgpu::TextureFormat>,
                            depth_compare| {
            let targets: Vec<_> = color.iter().map(|f| Some((*f).into())).collect();
            gpu.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(stages.0),
                    layout: Some(layout),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some(stages.0),
                        compilation_options: Default::default(),
                        buffers,
                    },
                    primitive: Default::default(),
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: crate::shade::PLANT_DEPTH_FORMAT,
                        depth_write_enabled: Some(true),
                        depth_compare: Some(depth_compare),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some(stages.1),
                        compilation_options: Default::default(),
                        targets: &targets,
                    }),
                    multiview_mask: None,
                    cache: None,
                })
        };
        let on_maps = layout_of(&[Some(&globals.bind_layout), Some(&shade.map_layout)]);
        let plants_on_maps = layout_of(&[
            Some(&globals.bind_layout),
            Some(&shade.map_layout),
            Some(&plant_places_layout),
        ]);
        let less = wgpu::CompareFunction::Less;
        let rocks = ("vs_rock_shade", "fs_rock_shade");
        let plants = ("vs_plant_shade", "fs_plant_shade");
        let (
            pipelines,
            sea,
            mist,
            land_heights,
            rock_shadows,
            plant_shadows,
            develop,
            retro,
            mouth,
            beasts,
        ) = std::thread::scope(|scope| {
            let land_heights = scope.spawn(|| {
                map_pipeline(
                    ("vs_land", "fs_land"),
                    &on_maps,
                    &buffers,
                    Some(crate::shade::LAND_FORMAT),
                    wgpu::CompareFunction::Greater,
                )
            });
            let rock_shadows = scope.spawn(|| map_pipeline(rocks, &on_maps, &buffers, None, less));
            let plant_shadows =
                scope.spawn(|| map_pipeline(plants, &plants_on_maps, &plant_buffers, None, less));
            let mist = scope.spawn(|| {
                crate::mist::Mist::new(gpu, &module, |own| {
                    layout_of(&[
                        Some(&globals.bind_layout),
                        Some(&weather.layout),
                        Some(own),
                        Some(&shade.layout),
                    ])
                })
            });
            let sea = scope.spawn(|| {
                crate::sea::Sea::new(
                    gpu,
                    &globals.bind_layout,
                    &shade.layout,
                    &weather.layout,
                    sea,
                    &buffers,
                    &plant_buffers,
                )
            });
            let develop = scope.spawn(|| crate::develop::Develop::new(gpu, format));
            let retro = scope.spawn(|| Retro::new(gpu, format));
            let mouth = scope.spawn(|| {
                let mut mouth = crate::gate::Mouth::new(gpu);
                let groups = [&globals.bind_layout, &weather.layout, &shade.layout];
                mouth.set_pipes(gpu, &module, groups);
                mouth
            });
            let beasts = scope.spawn(|| {
                let mut beasts = crate::beasts::Beasts::none(gpu);
                beasts.set_shade(gpu, &on_maps, &module);
                beasts.set_pipe(gpu, &plant_layout, &module);
                beasts
            });
            let pipelines = Pipelines::new(gpu, &layout, &plant_layout, &figure_layout, &module);
            (
                pipelines,
                made(sea),
                made(mist),
                made(land_heights),
                made(rock_shadows),
                made(plant_shadows),
                made(develop),
                made(retro),
                made(mouth),
                made(beasts),
            )
        });
        Self {
            airs,
            pipelines,
            layouts: [layout, plant_layout, figure_layout],
            falls: Default::default(),
            fires: Default::default(),
            figures,
            ground: ground.clone(),
            shade,
            land_heights,
            plant_shadows,
            rock_shadows,
            mist,
            sea,
            beasts: Some(beasts),
            mouth,
            module,
            plant_corners: fixed(
                "plant corners",
                bytemuck::cast_slice(&shapes.corners),
                wgpu::BufferUsages::VERTEX,
            ),
            plant_triangles: fixed(
                "plant triangles",
                bytemuck::cast_slice(&shapes.triangles),
                wgpu::BufferUsages::INDEX,
            ),
            plant_forms: shapes.forms.clone(),
            plant_twigs: shapes.twigs.clone(),
            plant_clumps: shapes.clumps,
            plant_calls: 0,
            plant_places,
            plant_leaves,
            plant_places_layout,
            plant_places_bind,
            plants_drawn: 0,
            indices: gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("patch triangles"),
                    contents: bytemuck::cast_slice(triangles),
                    usage: wgpu::BufferUsages::INDEX,
                }),
            index_count: triangles.len() as u32,
            coarse: coarse_patches(gpu, triangles.len()),
            patches: Vec::new(),
            spare: Vec::new(),
            offsets: offsets_buffer(gpu, 64),
            drawn: 0,
            develop,
            retro,
            weather,
            globals,
        }
    }

    /// The warmth of another planet's sea (see `SeaShapes::warmth`).
    pub fn set_sea_warmth(&self, gpu: &Gpu, picture: &(u32, u32, Vec<u8>, [f32; 2])) {
        self.sea.set_warmth(gpu, picture);
    }

    /// The moving air round the eye, or none.
    pub fn set_airs(&mut self, gpu: &Gpu, airs: Option<&crate::AirsData>) {
        self.airs.set(gpu, airs);
    }

    pub fn add_patch(
        &mut self,
        gpu: &Gpu,
        ground: PatchGround,
        plants: &[(u16, PlantInstance)],
        life: &[(u16, PlantInstance)],
        plants_in_full: bool,
    ) -> PatchSlot {
        let PatchGround {
            center,
            vertices,
            triangles,
            open,
        } = ground;
        let bytes: &[u8] = bytemuck::cast_slice(vertices);
        let buffer = match self.spare.pop() {
            Some(b) if b.size() == bytes.len() as u64 => b,
            _ => gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("patch"),
                size: bytes.len() as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
        };
        gpu.queue.write_buffer(&buffer, 0, bytes);
        let far = |v: &PatchVertex| Vec3::from(v.offset).length();
        let reach = f64::from(vertices.iter().map(far).fold(0.0, f32::max));
        // Plants come sorted by how far they are drawn and by shape; each
        // run of one shape and one reach is one drawing.
        let plants = (!plants.is_empty()).then(|| {
            let mut runs: Vec<(u16, u32, u32, f32, f32)> = Vec::new();
            for (k, (shape, plant)) in plants.iter().enumerate() {
                match runs.last_mut() {
                    Some(run) if run.0 == *shape && run.3 == plant.reach => {
                        run.2 += 1;
                        run.4 = run.4.max(plant.height);
                    }
                    _ => runs.push((*shape, k as u32, 1, plant.reach, plant.height)),
                }
            }
            let all: Vec<PlantInstance> = plants.iter().map(|p| p.1).collect();
            Plants {
                instances: gpu
                    .device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("plants"),
                        contents: bytemuck::cast_slice(&all),
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
                reach: runs.iter().map(|r| r.3).fold(0.0, f32::max),
                runs,
                full: plants_in_full,
            }
        });
        let list = |t: &[u16]| {
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("a patch's own triangles"),
                    contents: bytemuck::cast_slice(t),
                    usage: wgpu::BufferUsages::INDEX,
                })
        };
        let patch = Some(Patch {
            center,
            reach,
            vertices: buffer,
            loose: triangles
                .map(|t| t.len() as u32)
                .filter(|n| *n != self.index_count),
            triangles: triangles.map(list),
            open: open.map(list),
            opened: false,
            plants,
            heights: vertices
                .iter()
                .fold((f64::MAX, f64::MIN), |(low, high), v| {
                    let h = f64::from(v.height);
                    (low.min(h), high.max(h))
                }),
            life: crate::sea::Life::new(gpu, life),
        });
        match self.patches.iter().position(Option::is_none) {
            Some(i) => {
                self.patches[i] = patch;
                PatchSlot(i)
            }
            None => {
                self.patches.push(patch);
                PatchSlot(self.patches.len() - 1)
            }
        }
    }

    /// Whether a patch is left open where a piece of cliff stands.
    pub fn set_open(&mut self, slot: PatchSlot, open: bool) {
        if let Some(p) = &mut self.patches[slot.0]
            && p.opened != open
        {
            p.opened = open;
        }
    }

    pub fn remove_patch(&mut self, slot: PatchSlot) {
        if let Some(p) = self.patches[slot.0].take() {
            self.spare.push(p.vertices);
        }
    }

    /// Forgets what was worked out about the land's shadows, for another world.
    pub fn forget_shade(&mut self) {
        self.shade.forget();
    }

    /// Draws plants where they are (`colours` false), or their colours where they are
    /// the nearest thing. Many cards of leaves lie behind one another, and only the
    /// front one is coloured. Tells how many calls and plants that were.
    fn draw_plants(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        planted: &[&Patch],
        view: &View,
        conditions: &Conditions,
        colours: bool,
    ) -> (usize, usize) {
        let (mut calls, mut drawn) = (0, 0);
        if planted.is_empty() {
            return (calls, drawn);
        }
        // The last shapes are those of far wood.
        let clumps = self.plant_forms.len() - self.plant_clumps;
        pass.set_pipeline(if colours {
            &self.pipelines.plants
        } else {
            &self.pipelines.plant_outlines
        });
        pass.set_index_buffer(self.plant_triangles.slice(..), wgpu::IndexFormat::Uint16);
        pass.set_vertex_buffer(0, self.plant_corners.slice(..));
        for (k, p) in planted.iter().enumerate() {
            let Some(plants) = &p.plants else { continue };
            let place = (k as u64 * PLACE_STEP) as u32;
            pass.set_bind_group(2, &self.plant_places_bind, &[place]);
            pass.set_vertex_buffer(1, plants.instances.slice(..));
            // Metres from the camera to the nearest of the patch.
            let near = p.center.relative_to(view.pos).0.length() as f64 - p.reach;
            for (shape, first, count, reach, _) in &plants.runs {
                // Nothing is drawn beyond the reach of its kind.
                let ends = f64::from(reach * conditions.plants_end);
                // Nor far wood before single trees have ended.
                let clump = usize::from(*shape) >= clumps;
                if near > ends || clump && near + 2.0 * p.reach < 0.4 * ends {
                    continue;
                }
                let tree = self.plant_twigs[*shape as usize] > 0;
                let simple = !plants.full || tree && near > TWIGS_WITHIN;
                let (start, corners, base) = self.plant_forms[*shape as usize][usize::from(simple)];
                pass.draw_indexed(start..start + corners, base, *first..first + count);
                calls += 1;
                drawn += *count as usize;
            }
        }
        // For whoever draws next.
        pass.set_bind_group(2, &self.plant_places_bind, &[0]);
        (calls, drawn)
    }

    /// Plants that were drawn in the last frame.
    pub fn plants_drawn(&self) -> usize {
        self.plants_drawn
    }

    /// Calls to the graphics card that drew them.
    pub fn plant_calls(&self) -> usize {
        self.plant_calls
    }

    /// Patches that were in sight in the last frame.
    pub fn patches_drawn(&self) -> usize {
        self.drawn
    }

    /// Records the drawing of one frame into `encoder`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        scene: &mut SceneTarget,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: (u32, u32),
        view: &View,
        radius: f64,
        conditions: &Conditions,
        patches: &[DrawPatch],
    ) {
        // The retro look draws a small picture first.
        let style = conditions.retro.and_then(|i| crate::look::RETRO.get(i));
        let share = conditions.lines.clamp(0.25, 1.0);
        let small = style.filter(|s| s.lines < size.1).map(|s| {
            let lines = ((s.lines as f32 * share) as u32).max(1);
            (
                (u64::from(size.0) * u64::from(lines) / u64::from(size.1)).max(1) as u32,
                lines,
            )
        });
        if let (Some(small), Some(style)) = (small, style) {
            self.retro.prepare(gpu, small, style);
        }
        self.weather.update(gpu, encoder, &conditions.weather);
        let size = small.unwrap_or(size);
        let lens = Lens::new(view, size);
        let center = WorldPos(DVec3::ZERO).relative_to(view.pos).0;
        let count = conditions.waves.len().min(MAX_WAVES);
        let mut waves = [[Vec4::ZERO; 3]; MAX_WAVES];
        let mut shorter = 0.0;
        for (slot, w) in waves.iter_mut().zip(&conditions.waves).take(count).rev() {
            let size = w.k.length();
            let roughness = 0.5 * w.amplitude * w.amplitude * w.along.length_squared();
            shorter += roughness;
            *slot = [
                w.k.extend(w.amplitude),
                Vec4::new(w.phase, roughness, std::f32::consts::TAU / size, size),
                w.along.extend(shorter),
            ];
        }
        let mut moons = [[Vec4::ZERO; 5]; MAX_MOONS];
        let sun = conditions.sun.normalize().as_vec3();
        let mut eclipse = false;
        // Moonlight comes from all moons that are up; for shading, from the
        // middle of where it comes from. A moon counts by how large and how
        // far lit it is. The green one, full, counts as 1.
        let above = view.pos.0.normalize().as_vec3();
        let mut moonlight = Vec3::ZERO;
        let mut brightness = 0.0;
        for (slot, m) in moons.iter_mut().zip(&conditions.moons) {
            let center = m.center.relative_to(view.pos).0;
            let towards = center.normalize();
            // Checking every pixel for an eclipse is only worth it near one.
            eclipse |= towards.dot(sun) > 0.985;
            let wide = m.radius / center.length() * 152.0;
            let up = (towards.dot(above) * 8.0 + 0.5).clamp(0.0, 1.0);
            let light = m.lit * wide * wide * up;
            moonlight += towards * light;
            brightness += light;
            *slot = [
                center.extend(m.radius),
                m.turn[0].extend(m.air),
                m.turn[1].extend(m.water),
                m.turn[2].extend(m.ice),
                Vec4::new(m.fire, m.seed, m.lit, 0.0),
            ];
        }
        // From a moon, the planet is by far the brightest thing in the night.
        let mut most = 1.5;
        if conditions.home.right != Vec3::ZERO {
            let center = conditions.home.center.relative_to(view.pos).0;
            let towards = center.normalize();
            let up = (towards.dot(above) * 8.0 + 0.5).clamp(0.0, 1.0);
            let light = 6.0 * conditions.home.lit * up;
            moonlight += towards * light;
            brightness += light;
            most = 6.0;
        }
        let moonlight = moonlight
            .try_normalize()
            .unwrap_or(-sun)
            .extend(brightness.min(most));
        let mut pulls = [Vec4::ZERO; MAX_PULLS];
        for (slot, (towards, height)) in pulls.iter_mut().zip(&conditions.pulls) {
            *slot = towards.extend(*height);
        }
        let look = &crate::look::LOOKS[conditions.look.min(crate::look::LOOKS.len() - 1)];
        let air = &conditions.air;
        let skip = conditions.skip;
        let mut day = [Vec4::ZERO; 64];
        for (i, (sun, sky)) in air.day.iter().enumerate() {
            day[i] = sun.extend(0.0);
            day[i + 32] = sky.extend(0.0);
        }
        // Only the side of the sun that faces us needs drawing.
        let mut spots = [Vec4::ZERO; MAX_SPOTS];
        let mut spot_count = 0;
        let facing = conditions.sun_look.spots.iter();
        for (towards, size) in facing.filter(|s| s.0.dot(sun) < 0.05).take(MAX_SPOTS) {
            spots[spot_count] = towards.extend(size.max(1.0e-4));
            spot_count += 1;
        }
        // Soft edges ask for a finer pattern than hard ones.
        let squares = match style {
            Some(s) if s.way == 3 => conditions.squares * 2.0,
            _ => conditions.squares,
        };
        // With fewer lines the squares stay as many pixels wide: finer ones
        // than a pixel would draw rings that are not there.
        let squares = squares * if small.is_some() { share } else { 1.0 };
        // A sky so pale that it dazzles is for those who stand below it. From
        // orbit it would hide the lands: there it keeps its hue, not its strength.
        let from_space = (((view.pos.0.length() - radius) as f32 - 5.0e4) / 8.0e5).clamp(0.0, 1.0);
        let below = look.air_tint();
        let air_tint = below.lerp(below / below.max_element().max(1.0) * 0.85, from_space);
        let (turn_sin, turn_cos) = conditions.turn.rem_euclid(std::f64::consts::TAU).sin_cos();
        let mut lights = [Vec4::ZERO; 2 * MAX_LIGHTS];
        for (slot, lamp) in lights.chunks_exact_mut(2).zip(&conditions.lights) {
            slot[0] = lamp.at.relative_to(view.pos).0.extend(lamp.reach);
            slot[1] = lamp.color.extend(0.0);
        }
        let mut burning = [Vec4::ZERO; MAX_BURNING];
        let mut burning_way = [Vec4::ZERO; MAX_BURNING];
        let mut burning_reach = [Vec4::ZERO; 32];
        let mut burning_more = [Vec4::ZERO; MAX_BURNING];
        let mut burning_far = Vec4::ZERO;
        for (k, fire) in conditions.burning.iter().take(MAX_BURNING).enumerate() {
            burning[k] = fire.at.relative_to(view.pos).0.extend(fire.share);
            burning_way[k] = fire.before.extend(fire.hot);
            burning_more[k] = Vec4::new(fire.seconds.max(1.0), fire.flame, fire.climbs, fire.burns);
            // (A hair more, for the rounding of the card.)
            burning_far[k] =
                fire.reach.iter().copied().fold(0.0, f32::max) * fire.share * 1.001 + 0.01;
            for (ray, reach) in fire.reach.iter().enumerate() {
                burning_reach[ray][k] = *reach;
            }
        }
        let globals = Globals {
            view_proj: lens.view_proj,
            cam_x: lens.right.extend(conditions.stranger.x),
            cam_y: lens.up.extend(conditions.stranger.y),
            cam_z: lens.forward.extend(conditions.stranger.z),
            sun: conditions
                .sun
                .normalize()
                .as_vec3()
                .extend(conditions.sun_radius),
            center: center.extend(radius as f32),
            misc: Vec4::new(
                (view.pos.0.length() - radius) as f32,
                2.0 * lens.up.length() / size.1 as f32,
                turn_cos as f32,
                turn_sin as f32,
            ),
            moon: moonlight,
            moon_count: Vec4::new(
                conditions.moons.len().min(MAX_MOONS) as f32,
                conditions.sky_size,
                0.0,
                0.0,
            ),
            ring: conditions.rubble.axis.extend(conditions.rubble.gone_around),
            heights: Vec4::new(
                conditions.pulls.iter().map(|p| p.1).sum(),
                conditions.clock,
                conditions.pulls.len().min(MAX_PULLS) as f32,
                f32::from(u8::from(eclipse)),
            ),
            pulls,
            sun_look: conditions
                .sun_look
                .color
                .extend(conditions.sun_look.activity),
            sun_pole: conditions.sun_look.pole.extend(conditions.sun_look.clock),
            sun_counts: Vec4::new(
                spot_count as f32,
                conditions.weather.cloudiness,
                conditions.lights.len().min(MAX_LIGHTS) as f32,
                conditions.weather.lift,
            ),
            spots,
            skip: Vec4::from_array(
                [skip.clouds, skip.air, skip.ground, skip.smoke].map(|s| f32::from(u8::from(s))),
            ),
            air: [
                air.clear.extend(air.height),
                air.ozone.extend(air.dust_height),
                Vec4::new(air.dust, air.forward, air.ozone_height, air.ozone_reach),
            ],
            air_tint: air_tint.extend(1.0),
            day,
            look: {
                let mut look = look.packed();
                look[0].w *= conditions.mist.0;
                look[7].w = conditions.mist.1;
                look
            },
            damp: Vec4::new(
                conditions.damp.dew,
                conditions.damp.over_water,
                conditions.damp.all_round,
                0.0,
            ),
            lake: (conditions.lake)
                .map_or(Vec4::ZERO, |l| l.at.relative_to(view.pos).0.extend(l.half)),
            lights,
            burning,
            burning_way,
            burning_reach,
            burning_more,
            burning_far,
            vent_was: conditions.vent.was.extend(conditions.vent.turned),
            struck: std::array::from_fn(|k| {
                (conditions.struck.get(k)).map_or(Vec4::new(0.0, 0.0, 0.0, -1.0), |(at, since)| {
                    (at.0 - view.pos.0).as_vec3().extend(*since)
                })
            }),
            moons,
            sea: Vec4::new(
                count as f32,
                conditions.wind,
                conditions.surf,
                conditions.swash,
            ),
            anchor: view
                .pos
                .0
                .rem_euclid(DVec3::splat(1024.0))
                .as_vec3()
                .extend(size.1 as f32 / squares.max(1.0)),
            turns: (view.pos.0 / 1024.0)
                .floor()
                .as_vec3()
                .extend(conditions.stars as f32),
            skims: conditions.skims.extend(0.0),
            ticks: Vec4::new(
                conditions.seconds,
                conditions.plants_end,
                conditions.fall.ash.0,
                conditions.fall.ash.1,
            ),
            fall: Vec4::new(
                conditions.fall.strength,
                f32::from(conditions.fall.asked as u8),
                conditions.fall.warmth,
                conditions.fall.season,
            ),
            body: conditions
                .body
                .map_or(Vec4::new(0.0, 0.0, 0.0, conditions.pull), |b| {
                    Vec4::new(1.0, b.seed, b.radius, conditions.pull)
                }),
            body_more: conditions
                .body
                .map_or(Vec4::ZERO, |b| Vec4::new(b.air, b.water, b.ice, b.fire)),
            vent: conditions.vent.at.extend(conditions.vent.wide),
            vent_wind: conditions.vent.wind.extend(conditions.vent.trail),
            vent_high: conditions.vent.wind_high.extend(conditions.vent.crown),
            drifts: std::array::from_fn(|k| {
                let own = [conditions.dark, conditions.deep, conditions.roof][k];
                conditions.weather.drifts[k].extend(own)
            }),
            vent_more: Vec4::new(
                conditions.vent.smoke,
                conditions.vent.glow,
                conditions.vent.high,
                conditions.vent.ash,
            ),
            drowned: Vec4::new(
                conditions.drowned.0,
                conditions.drowned.1,
                conditions.lake.map_or(0.0, |l| l.high),
                f32::from(u8::from(conditions.lake.is_some())),
            ),
            home: conditions
                .home
                .center
                .relative_to(view.pos)
                .0
                .extend(conditions.home.radius),
            home_x: conditions
                .home
                .right
                .extend(f32::from(u8::from(conditions.home.right != Vec3::ZERO))),
            home_y: conditions.home.up.extend(conditions.home.lit),
            breeze: conditions.breeze.extend(conditions.breeze.length()),
            waves,
            airs: self.airs.told(view.pos.0),
            sprays: self.falls.sprays(view.pos, &conditions.steams),
        };
        gpu.queue
            .write_buffer(&self.globals.buffer, 0, bytemuck::bytes_of(&globals));

        let sight = Sight::new(view, &lens, radius, conditions.highest);
        let loaded: Vec<(&Patch, &DrawPatch)> = patches
            .iter()
            .filter_map(|d| Some((self.patches.get(d.slot.0)?.as_ref()?, d)))
            .collect();
        let mut visible: Vec<(&Patch, &DrawPatch)> = loaded
            .iter()
            .filter(|(p, _)| match &conditions.under {
                None => sight.reaches(p),
                // Under water one sees neither far nor over the horizon,
                // but both the surface above and the floor below.
                Some(_) => near_under_water(p, view.pos).0 < crate::sea::SIGHT,
            })
            .copied()
            .collect();
        // Nearest first: land that hides other land then saves the work of colouring it.
        visible.sort_by_cached_key(|(p, _)| {
            (p.center.0.distance(view.pos.0) - p.reach).max(0.0) as u64
        });
        self.drawn = visible.len();
        let under: Vec<crate::sea::SeaPatch> = visible
            .iter()
            .filter(|_| conditions.under.is_some())
            .map(|(p, _)| crate::sea::SeaPatch {
                vertices: &p.vertices,
                triangles: p.list().unwrap_or(&self.indices),
                corners: p.corners(self.index_count),
                life: p.life.as_ref(),
                center: p.center.relative_to(view.pos).0,
                near: near_under_water(p, view.pos).1 as f32,
            })
            .collect();
        if let Some(now) = &conditions.under {
            self.sea.prepare(gpu, now, view.pos, &under);
        }
        // Behind those in sight follow all others: they throw shadows too.
        let unseen = loaded.iter().filter(|(p, _)| !sight.reaches(p));
        let everything: Vec<(&Patch, &DrawPatch)> = visible.iter().chain(unseen).copied().collect();
        let offsets: Vec<PatchInstance> = everything
            .iter()
            .map(|(p, d)| PatchInstance {
                offset: p.center.relative_to(view.pos).0.to_array(),
                morph: d.morph,
                fade: d.fade,
            })
            .collect();
        let bytes: &[u8] = bytemuck::cast_slice(&offsets);
        if bytes.len() as u64 > self.offsets.size() {
            self.offsets = offsets_buffer(gpu, offsets.len().next_power_of_two());
        }
        if !bytes.is_empty() {
            gpu.queue.write_buffer(&self.offsets, 0, bytes);
        }
        // The last shapes are those of far wood.
        let clumps = self.plant_forms.len() - self.plant_clumps;
        // Where every patch with plants lies from the camera.
        let mut in_sight = 0;
        let planted: Vec<&Patch> = everything
            .iter()
            .enumerate()
            .filter(|(i, (p, _))| {
                let near = !conditions.skip.plants
                    && p.plants.is_some()
                    && p.center.relative_to(view.pos).0.length() as f64 - p.reach
                        < p.plants.as_ref().map_or(0.0, |q| f64::from(q.reach))
                            * f64::from(conditions.plants_end);
                in_sight += usize::from(near && *i < visible.len());
                near
            })
            .map(|(_, (p, _))| *p)
            .collect();
        if planted.len() as u64 * PLACE_STEP > self.plant_places.size() {
            let room = (planted.len() as u64).next_power_of_two();
            (self.plant_places, self.plant_places_bind) =
                plant_places(gpu, &self.plant_places_layout, &self.plant_leaves, room);
        }
        let mut places = vec![0u8; planted.len() * PLACE_STEP as usize];
        for (k, p) in planted.iter().enumerate() {
            let place = p.center.relative_to(view.pos).0.extend(0.0).to_array();
            let at = k * PLACE_STEP as usize;
            places[at..at + 16].copy_from_slice(bytemuck::bytes_of(&place));
        }
        if !places.is_empty() {
            gpu.queue.write_buffer(&self.plant_places, 0, &places);
        }
        self.falls.prepare(gpu, view.pos);
        self.fires.prepare(gpu, view.pos);
        if let Some(beasts) = &mut self.beasts {
            beasts.prepare(gpu, view);
        }
        self.plants_drawn = 0;
        self.plant_calls = 0;

        // What throws shadows is drawn first.
        let shading = conditions.shading;
        let lamp = crate::shade::Lamp::choose(sun, moonlight.truncate(), above);
        // A number that changes when other ground is drawn.
        let ground = patches.iter().fold(patches.len() as u64, |n, d| {
            let open = self.patches[d.slot.0].as_ref().is_some_and(|p| p.opened);
            n.wrapping_add(
                (2 * d.slot.0 as u64 + 1 + u64::from(open)).wrapping_mul(0x9e37_79b9_7f4a_7c15),
            )
        });
        let torch = conditions
            .lights
            .last()
            .filter(|_| conditions.torch)
            .map(|l| crate::shade::Torch {
                at: l.at.relative_to(view.pos).0,
                ahead: view.forward.as_vec3(),
                reach: l.reach,
            });
        let work = self.shade.prepare(
            gpu,
            view.pos.0,
            radius,
            conditions.highest,
            lamp,
            shading,
            // Rock with an inside is drawn on the plants' maps too.
            !planted.is_empty()
                || everything.iter().any(|(p, _)| p.loose.is_some())
                || self.beasts.as_ref().is_some_and(|b| b.count() > 0),
            torch,
            ground,
        );
        let mut started = false;
        for &map in &work.land {
            {
                let mut pass = self.shade.begin_land(encoder, map);
                pass.set_pipeline(&self.land_heights);
                pass.set_bind_group(0, &self.globals.bind, &[]);
                let numbers = crate::shade::Shade::map_offset(crate::shade::DEPTH_MAPS + map);
                pass.set_bind_group(1, &self.shade.map_bind, &[numbers]);
                let (triangles, parts, cells) = &self.coarse;
                pass.set_vertex_buffer(1, self.offsets.slice(..));
                for (i, (p, _)) in (0u32..).zip(&everything) {
                    if self.shade.land_holds(map, p.center.0, p.reach) {
                        pass.set_vertex_buffer(0, p.vertices.slice(..));
                        // Without the curtains at a patch's edges.
                        let steps = crate::shade::Shade::land_steps(map, p.reach, *cells);
                        // Drawn from every point, it is cut as it is seen;
                        // both lists begin with the same squares.
                        // What is open, or no square, always is itself.
                        let always = p.opened || p.loose.is_some();
                        let own = p.list().filter(|_| steps == 0 || always);
                        let (list, part) = match own {
                            Some(own) => (own, p.loose.map_or(parts[0].clone(), |n| 0..n)),
                            None => (triangles, parts[steps].clone()),
                        };
                        pass.set_index_buffer(list.slice(..), wgpu::IndexFormat::Uint16);
                        pass.draw_indexed(part, 0, i..i + 1);
                    }
                }
            }
            self.shade.open(encoder, map);
        }
        {
            use crate::shade::TORCH;
            for map in work.depth {
                let clock = scene.timer().filter(|_| !started).map(|t| t.begin_writes());
                started = true;
                let mut pass = self.shade.begin_plants(encoder, map, clock);
                pass.set_bind_group(0, &self.globals.bind, &[]);
                let numbers = crate::shade::Shade::map_offset(map);
                pass.set_bind_group(1, &self.shade.map_bind, &[numbers]);
                pass.set_pipeline(&self.rock_shadows);
                pass.set_vertex_buffer(1, self.offsets.slice(..));
                for (i, (p, _)) in (0u32..).zip(&everything) {
                    let (Some(corners), Some(list)) = (p.loose, p.list()) else {
                        continue;
                    };
                    let away = p.center.relative_to(view.pos).0.length() as f64 - p.reach;
                    if away < crate::shade::Shade::plant_reach(map) {
                        pass.set_vertex_buffer(0, p.vertices.slice(..));
                        pass.set_index_buffer(list.slice(..), wgpu::IndexFormat::Uint16);
                        pass.draw_indexed(0..corners, 0, i..i + 1);
                    }
                }
                if let Some(beasts) = self.beasts.as_ref().filter(|_| map < 2 || map == TORCH) {
                    beasts.draw_shade(&mut pass);
                }
                pass.set_pipeline(&self.plant_shadows);
                pass.set_index_buffer(self.plant_triangles.slice(..), wgpu::IndexFormat::Uint16);
                pass.set_vertex_buffer(0, self.plant_corners.slice(..));
                for (k, p) in planted.iter().enumerate() {
                    let away = p.center.relative_to(view.pos).0.length() as f64 - p.reach;
                    let Some(plants) = &p.plants else { continue };
                    if away > crate::shade::Shade::plant_reach(map) {
                        continue;
                    }
                    let place = (k as u64 * PLACE_STEP) as u32;
                    pass.set_bind_group(2, &self.plant_places_bind, &[place]);
                    pass.set_vertex_buffer(1, plants.instances.slice(..));
                    // Only the nearest map can show more than the simple form.
                    let simple = !(map == 0 || map == TORCH) || !plants.full;
                    for (shape, first, count, reach, tallest) in &plants.runs {
                        // Herbs are many and throw little: they are left out
                        // where the map could hardly show them.
                        if *tallest < crate::shade::SMALLEST_PLANT[map]
                            || away > f64::from(reach * conditions.plants_end)
                            // (Far wood stands beyond any shadow.)
                            || usize::from(*shape) >= clumps
                        {
                            continue;
                        }
                        let (start, mut corners, base) =
                            self.plant_forms[*shape as usize][usize::from(simple)];
                        if !simple {
                            // (Twigs are finer than the map can show.)
                            corners -= self.plant_twigs[*shape as usize];
                        }
                        pass.draw_indexed(start..start + corners, base, *first..first + count);
                    }
                }
            }
        }

        let layered = shading.mist > 0.0 || shading.hollows > 0.0;
        {
            let light = self.develop.prepare(gpu, size);
            let light = if layered {
                self.mist.prepare(gpu, size)
            } else {
                light
            };
            let clock = if started { Clock::Runs } else { Clock::Starts };
            let mut pass = scene.begin_as(gpu, encoder, light, size, crate::develop::LIGHT, clock);
            pass.set_bind_group(0, &self.globals.bind, &[]);
            pass.set_bind_group(1, &self.weather.bind, &[]);
            // Bound for all, though only plants read it: see the layout.
            pass.set_bind_group(2, &self.plant_places_bind, &[0]);
            pass.set_bind_group(3, &self.shade.bind, &[]);
            let dry = conditions.under.is_none();
            if !dry {
                // The sea binds its own places; what follows is handed
                // back what it had.
                self.sea.draw(&mut pass, &under, &self.offsets);
                self.plants_drawn = self.sea.drawn;
                self.plant_calls = self.sea.calls;
                pass.set_bind_group(2, &self.plant_places_bind, &[0]);
                pass.set_bind_group(3, &self.shade.bind, &[]);
            }
            // Plants are drawn twice: first only where they are, before all else, for
            // what they hide of the ground need then not be coloured: under a wood
            // that is nearly all of it. Then, after the ground, their colours.
            if dry {
                let (calls, _) =
                    self.draw_plants(&mut pass, &planted[..in_sight], view, conditions, false);
                self.plant_calls += calls;
            }
            if dry && !visible.is_empty() {
                let pipes = &self.pipelines;
                let one = match () {
                    () if conditions.body.is_some() => Some(&pipes.moon),
                    () if conditions.roof > 0.0 => Some(&pipes.deep),
                    () => None,
                };
                pass.set_pipeline(one.unwrap_or(&pipes.ground));
                pass.set_vertex_buffer(1, self.offsets.slice(..));
                let mut loose = false;
                for (i, (p, _)) in (0u32..).zip(&visible) {
                    if one.is_none() && p.loose.is_some() != loose {
                        loose = !loose;
                        pass.set_pipeline(if loose { &pipes.rock } else { &pipes.ground });
                    }
                    let list = p.list().unwrap_or(&self.indices);
                    pass.set_index_buffer(list.slice(..), wgpu::IndexFormat::Uint16);
                    let corners = p.corners(self.index_count);
                    pass.set_vertex_buffer(0, p.vertices.slice(..));
                    pass.draw_indexed(0..corners, 0, i..i + 1);
                }
            }
            // And now the colours of the plants, where they are the nearest thing.
            if dry {
                let (calls, drawn) =
                    self.draw_plants(&mut pass, &planted[..in_sight], view, conditions, true);
                self.plant_calls += calls;
                self.plants_drawn += drawn;
            }
            if dry && self.figures.any() {
                pass.set_pipeline(&self.pipelines.figures);
                self.figures.draw(&mut pass);
                pass.set_bind_group(2, &self.plant_places_bind, &[0]);
            }
            if let Some(beasts) = self.beasts.as_ref().filter(|_| dry) {
                beasts.draw(&mut pass);
                pass.set_bind_group(2, &self.plant_places_bind, &[0]);
            }
            if dry && self.falls.any() {
                pass.set_pipeline(&self.pipelines.sheets);
                self.falls.draw(&mut pass);
                pass.set_pipeline(&self.pipelines.pieces);
                self.falls.draw_pieces(&mut pass);
            }
            if dry && self.fires.any() {
                pass.set_pipeline(&self.pipelines.flames);
                self.fires.draw(&mut pass);
            }
            // Under water there is no sky, and nothing falls.
            if dry {
                pass.set_pipeline(&self.pipelines.sky);
                pass.draw(0..3, 0..1);
            }
            // (After the sky: an edge of flame before the sky must not be
            // taken for nothing.)
            if dry && self.fires.any() {
                pass.set_pipeline(&self.pipelines.flame_edges);
                self.fires.draw(&mut pass);
            }
            // What falls, over all the rest. Where nothing does, the card
            // finds that out corner by corner and draws nothing.
            let falls = (conditions.fall.strength > 0.0 || conditions.fall.ash.0 > 0.0)
                && f64::from(globals.misc.x) < 30_000.0;
            // A column of ash throws lightning of its own, seen from as far
            // as the column is: 108 flashes are the storms', the rest its.
            let column = conditions.vent.smoke > 0.0 && conditions.vent.ash > 0.05;
            if dry && (falls || column || !conditions.struck.is_empty()) {
                pass.set_pipeline(&self.pipelines.bolts);
                pass.draw(0..BOLT_CORNERS, 0..FLASHES);
                if falls {
                    pass.set_pipeline(&self.pipelines.drops);
                    pass.draw(0..6, 0..DROPS);
                }
                pass.set_pipeline(&self.pipelines.flash);
                pass.draw(0..3, 0..1);
            }
        }
        if conditions.under.is_none() {
            let groups = [&self.globals.bind, &self.weather.bind, &self.shade.bind];
            let picture = if layered {
                self.mist.prepare(gpu, size)
            } else {
                self.develop.prepare(gpu, size)
            };
            self.mouth.run(gpu, encoder, view, picture, size, groups);
        }
        if layered {
            let groups = [&self.globals.bind, &self.weather.bind, &self.shade.bind];
            let light = self.develop.prepare(gpu, size);
            self.mist.run(encoder, light, groups);
        }
        let first = match (&small, &self.retro.small) {
            (Some(_), Some((_, view, _))) => view,
            _ => target,
        };
        // Against black space the eye would open wide and bleach the planet.
        let high = (view.pos.0.length() - radius) as f32;
        let mut exposure = conditions.exposure;
        exposure.adapt *= 1.0 - ((high - 5.0e4) / 4.0e5).clamp(0.0, 1.0);
        exposure.glow *= 1.0 - 0.75 * from_space;
        // Where the hot air stands in this picture, in its dots.
        {
            let dots = |rel: Vec3| {
                let clip = lens.view_proj * rel.extend(1.0);
                (clip.w > 0.1).then(|| {
                    glam::Vec2::new(
                        (clip.x / clip.w * 0.5 + 0.5) * size.0 as f32,
                        (0.5 - clip.y / clip.w * 0.5) * size.1 as f32,
                    )
                })
            };
            let up = (-center).normalize_or_zero();
            let mut heat: Vec<(f32, Vec4)> = (conditions.heat.iter())
                .filter_map(|(at, high, strong)| {
                    let rel = at.relative_to(view.pos).0;
                    let (foot, top) = (dots(rel)?, dots(rel + up * *high)?);
                    let tall = (foot.y - top.y).max(1.0);
                    // (A dot or two, the more the nearer: more would tear the picture.)
                    let shifts = strong * (tall * 0.012).clamp(0.5, 2.5);
                    Some((rel.length(), Vec4::new(foot.x, foot.y, tall, shifts)))
                })
                .collect();
            heat.sort_by(|a, b| a.0.total_cmp(&b.0));
            let heat: Vec<Vec4> = heat.into_iter().map(|h| h.1).collect();
            // The horizon: where a level line of sight ends, far off.
            let ahead = (lens.view_proj.inverse() * Vec4::new(0.0, 0.0, 0.5, 1.0)).truncate();
            let level = (ahead - up * ahead.dot(up)).normalize_or_zero();
            let mirage = dots(level * 30_000.0).map_or(Vec4::ZERO, |far| {
                Vec4::new(
                    0.0,
                    far.y,
                    0.035 * size.1 as f32,
                    1.6 * conditions.mirage.clamp(0.0, 1.0),
                )
            });
            self.develop.set_heat(&heat, mirage);
        }
        self.develop.run(
            gpu,
            encoder,
            first,
            look,
            exposure,
            conditions.seconds,
            scene.timer(),
        );
        scene.finish(encoder);
        if let (Some(_), Some((_, _, bind))) = (&small, &self.retro.small) {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("retro"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
            pass.set_pipeline(&self.retro.pipeline);
            pass.set_bind_group(0, bind, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// Decides which patches the camera could possibly see.
struct Sight {
    camera: WorldPos,
    radius: f64,
    /// Angle around the planet, from below the camera to the farthest visible peak.
    horizon: f64,
    /// Inward directions of the four sides of the view.
    sides: [DVec3; 4],
}

impl Sight {
    fn new(view: &View, lens: &Lens, radius: f64, highest: f64) -> Self {
        let dip = |height: f64| (radius / (radius + height.max(0.0))).acos();
        let forward = lens.forward.as_dvec3();
        let side = |edge: Vec3, sign: f64| {
            let edge = edge.as_dvec3();
            (forward * edge.length() + edge.normalize() * sign).normalize()
        };
        Self {
            camera: view.pos,
            radius,
            horizon: dip(view.pos.0.length() - radius) + dip(highest),
            sides: [
                side(lens.right, 1.0),
                side(lens.right, -1.0),
                side(lens.up, 1.0),
                side(lens.up, -1.0),
            ],
        }
    }

    fn reaches(&self, p: &Patch) -> bool {
        let angle = p.center.0.angle_between(self.camera.0);
        let own = 2.0 * (p.reach / (2.0 * self.radius)).min(1.0).asin();
        let to_patch = p.center.0 - self.camera.0;
        angle <= self.horizon + own && self.sides.iter().all(|s| to_patch.dot(*s) >= -p.reach)
    }
}

fn offsets_buffer(gpu: &Gpu, patches: usize) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("patch positions"),
        size: (patches * size_of::<PatchInstance>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Metres from an eye under water to the nearest of a patch, be it its
/// surface or its floor; and to its floor alone.
fn near_under_water(p: &Patch, eye: WorldPos) -> (f64, f64) {
    let up = p.center.0.normalize();
    let to = p.center.0 - eye.0;
    // The patch as a pillar of water: its reach around the line from the
    // surface down to its lowest ground.
    let high = -to.dot(up);
    let aside = (to + up * high).length();
    let aside = (aside - p.reach).max(0.0);
    let (low, top) = (p.heights.0.min(0.0), p.heights.1.min(0.0));
    let floor = (high - high.clamp(low, top)).abs();
    let surface = high.abs();
    (aside.hypot(floor.min(surface)), aside.hypot(floor))
}
