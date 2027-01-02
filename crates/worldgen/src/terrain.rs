//! The height of the ground.
//!
//! Large shapes come from the plates, by way of the atlas: where continent
//! and ocean floor lie, where mountains are being built, trenches, ridges,
//! rifts and hot-spot volcanoes. Everything finer is noise that the atlas
//! steers: coasts that wander, crests only where the plates build
//! mountains, calm ground on the old middles of continents.
//!
//! Erosion and rivers are still to come.

use crate::atlas::Atlas;
use crate::field::Field;
use crate::moonland::{self, MoonLand};
use crate::noise::{Layers, gradient};
use crate::plates::{self, Plates};
use crate::seed::{Subsystem, derive};
use glam::DVec3;
use std::sync::Arc;

/// Everything needed to work out the world. Made once with `Planet::new`,
/// then cheap to hand around.
#[derive(Clone)]
pub struct Planet {
    pub seed: u64,
    /// Metres from the centre to sea level.
    pub radius: f64,
    /// Metres by which the sea stands higher than the world was made for;
    /// below zero, lower. All heights are counted from the sea as it stands.
    pub sea: f64,
    /// Metres above the middle of the tide to which the sea often comes, on
    /// the equator, over which the moons go.
    /// What cannot stand in salt water grows higher up. The sky says how
    /// high (`Heavens::often_floods`); until it has, a metre.
    pub floods: f64,
    /// Metres per second, every second, at the ground.
    pub gravity: f64,
    land: Land,
    /// Every volcano of this world. A moon has none yet.
    volcanoes: Option<Arc<crate::volcano::Volcanoes>>,
    plates: Option<Arc<Plates>>,
    /// Those that went out long ago.
    old_fires: Option<Arc<crate::old_fires::OldFires>>,
    /// The fields of small ones that each burst out once.
    cones: Arc<crate::cones::Cones>,
    /// The lava that their last eruptions left on the ground.
    flows: Option<Arc<crate::flows::Flows>>,
    /// The time for lava, in years from today, as the bits of a number.
    /// Shared by every copy of this world, so that whoever makes ground
    /// makes it for the same moment.
    years: Arc<std::sync::atomic::AtomicU64>,
    /// The lava that is running now, shared by every copy of this world.
    live: Arc<crate::running::Live>,
    /// The craters that falls from the sky have dug, shared by every copy
    /// of this world.
    fallen: Arc<crate::falls::scars::Fallen>,
    /// The fires that were lit as the world was watched: `burns.rs`.
    pub(crate) lit: Arc<std::sync::RwLock<Vec<crate::burns::Burn>>>,
    /// The fires that rain put out as the world was watched, and the share
    /// of its way at which each stopped: `burns.rs`.
    pub(crate) quenched: Arc<std::sync::RwLock<std::collections::HashMap<u64, f64>>>,
    /// Where this world's gate stands; chosen when first asked for,
    /// and shared by every copy of this world.
    gate: Arc<std::sync::OnceLock<crate::gate::stand::Site>>,
    /// The rivers of this world; laid when ground is first asked for, and
    /// shared by every copy of this world with the same sea.
    rivers: Arc<std::sync::OnceLock<crate::rivers::Rivers>>,
    /// What the wind has done on dry land; worked out after the rivers.
    sands: Arc<std::sync::OnceLock<crate::sands::Sands>>,
    /// How high the water stands in the oases that were asked for so far.
    oases: Arc<crate::rivers::Handy<(u64, i64, i64), f64>>,
    /// The ground of the patches that were made last, for their children: a
    /// child stands on every point of the quarter that it covers.
    pub(crate) lately: Arc<crate::patch::Lately>,
    /// The loose rocks of the squares that were asked for so far.
    pub(crate) loose: Arc<crate::rivers::Handy<(u8, u32, u32), Vec<crate::boulders::Loose>>>,
    /// And what stands in them, before it is cut.
    pub(crate) outcrops: Arc<crate::rivers::Handy<(u8, u32, u32), crate::outcrops::Standing>>,
    /// The fairy rings, by square.
    #[allow(clippy::type_complexity)]
    pub(crate) rings: Arc<crate::rivers::Handy<(u8, u32, u32), Option<crate::fairy::Ring>>>,
    /// The pond of each square that has been asked for (`ponds.rs`).
    pub(crate) ponds: Arc<crate::rivers::Handy<(u8, u32, u32), Option<crate::ponds::Pond>>>,
    /// The great bird's lair of each square that has been asked for (`walls/lair.rs`).
    pub(crate) lairs: Arc<crate::rivers::Handy<(u8, u32, u32), Option<crate::walls::lair::Lair>>>,
    /// The burn of each square that has been asked for (`burns.rs`).
    pub(crate) burns: Arc<crate::burns::Kept>,
    /// What beasts built in each square that has been asked for (`homes.rs`).
    pub(crate) homes: Arc<crate::rivers::Handy<(u8, u32, u32), Vec<crate::homes::Piece>>>,
    /// The dead wood of each square that has been asked for (`deadwood.rs`).
    pub(crate) falls: Arc<crate::rivers::Handy<(u8, u32, u32), Vec<crate::deadwood::Piece>>>,
    /// The pieces of cliff that time has worked on, as far as they were
    /// asked for; shared by every copy of this world.
    walls: Arc<crate::walls::Walls>,
}

/// What the ground is made by.
#[derive(Clone)]
enum Land {
    /// Plates, by way of the atlas.
    Plates(Arc<Atlas>),
    /// A moon's: craters and old lava.
    Moon(MoonLand),
    /// The floor of the world beneath: see `beneath.rs`.
    Beneath(crate::beneath::Beneath),
}

impl PartialEq for Planet {
    fn eq(&self, other: &Self) -> bool {
        (self.seed, self.radius, self.sea, self.gravity)
            == (other.seed, other.radius, other.sea, other.gravity)
    }
}

impl std::fmt::Debug for Planet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Planet(seed {}, radius {} m, sea {} m, gravity {})",
            self.seed, self.radius, self.sea, self.gravity
        )
    }
}

/// Share of the surface that is ocean floor. To become a setting.
const OCEAN: f64 = 0.6;
/// Eight strong ones and twelve lesser (see `plates.rs`).
const HOT_SPOTS: usize = 20;

/// How much the crust varies for them. More would strew a shelf with land and
/// a low plain with sea: a shelf lies some 50 m under the water.
const WANDERS: f64 = 0.055;
/// Coasts and lowlands, from 250 km down to a few kilometres: everything
/// finer than what the plates decide.
const COAST: Layers = Layers {
    subsystem: Subsystem::Continents,
    frequency: 24.0,
    count: 9,
    gain: 0.52,
};
const MOUNTAINS: Layers = Layers {
    subsystem: Subsystem::Mountains,
    frequency: 7.0,
    count: 10,
    gain: 0.48,
};
const HILLS: Layers = Layers {
    subsystem: Subsystem::Hills,
    frequency: 60.0,
    count: 5,
    gain: 0.5,
};
/// Single mountains and their crests, from 40 km down to a few metres.
const RANGES: Layers = Layers {
    subsystem: Subsystem::Ranges,
    frequency: 160.0,
    count: 15,
    gain: 0.49,
};
/// Hills one can walk over, from 7 km down to a few metres.
const ROLLING: Layers = Layers {
    subsystem: Subsystem::Rolling,
    frequency: 900.0,
    count: 13,
    gain: 0.5,
};

/// Metres between points for the broad lie of the land, which decides where
/// the ground crosses the layers of rock: nothing under some 250 m is in it.
const BROAD: f64 = 120.0;

/// How much of the old hard floor shows, and of the sea floor's basalt.
fn floor_of(plates: &crate::atlas::Sample) -> (Field, Field) {
    let land = plates
        .crust
        .smoothstep(-crate::plates::COAST, crate::plates::COAST);
    (
        plates.core.smoothstep(0.45, 0.70),
        (land * -1.0 + 1.0).smoothstep(0.5, 0.8),
    )
}

impl Planet {
    /// The same at a place; none on a moon.
    pub(crate) fn old_floor(&self, direction: DVec3) -> Option<(Field, Field)> {
        match &self.land {
            Land::Plates(atlas) => Some(floor_of(&atlas.at(direction))),
            Land::Moon(_) | Land::Beneath(_) => None,
        }
    }

    /// Works out the plates and the atlas. This takes a few seconds.
    pub fn new(seed: u64, radius: f64, sea: f64, gravity: f64) -> Self {
        let plates = Arc::new(Plates::new(plates::Settings {
            seed,
            radius,
            count: None,
            gravity,
            ocean: OCEAN,
            hot_spots: HOT_SPOTS,
        }));
        let mut planet = Self {
            seed,
            radius,
            // Lava is laid on the world as it was made, whatever is done
            // to the sea after.
            sea: 0.0,
            floods: 1.0,
            gravity,
            volcanoes: Some(Arc::new(crate::volcano::Volcanoes::new(&plates))),
            plates: Some(plates.clone()),
            old_fires: Some(Arc::new(crate::old_fires::OldFires::new(&plates))),
            cones: Arc::new(crate::cones::Cones::new(&plates)),
            flows: None,
            years: Arc::default(),
            live: Arc::default(),
            fallen: Arc::default(),
            lit: Arc::default(),
            quenched: Arc::default(),
            gate: Arc::default(),
            rivers: Arc::default(),
            sands: Arc::default(),
            oases: Arc::new(crate::rivers::Handy::of(4000)),
            lately: Arc::default(),
            loose: Arc::new(crate::rivers::Handy::of(20_000)),
            outcrops: Arc::new(crate::rivers::Handy::of(80_000)),
            rings: Arc::new(crate::rivers::Handy::of(4_000)),
            falls: Arc::new(crate::rivers::Handy::of(6_000)),
            homes: Arc::new(crate::rivers::Handy::of(4_000)),
            burns: Arc::new(crate::rivers::Handy::of(4_000)),
            lairs: Arc::new(crate::rivers::Handy::of(4_000)),
            ponds: Arc::new(crate::rivers::Handy::of(6_000)),
            walls: Arc::default(),
            land: Land::Plates(Arc::new(Atlas::of(
                &plates,
                &[
                    seed,
                    radius.to_bits(),
                    gravity.to_bits(),
                    OCEAN.to_bits(),
                    HOT_SPOTS as u64,
                ],
            ))),
        };
        if let Some(volcanoes) = planet.volcanoes.clone() {
            let flows = crate::flows::Flows::build(
                &volcanoes,
                radius,
                planet.pull(),
                // The gate's place is chosen clear of lava, so lava is
                // laid before any gate's floor.
                // Lava lies on the land as it was before rivers cut it.
                |direction, spacing| planet.unwatered(direction, spacing),
            );
            planet.flows = Some(Arc::new(flows));
        }
        planet.sea = sea;
        planet
    }

    /// A moon as a world of its own. `radius` is that of its average ground;
    /// `Planet::radius` lies `moonland::DEEP` below that.
    pub fn moon(seed: u64, land: MoonLand, gravity: f64) -> Self {
        Self::bare(
            seed,
            land.radius - moonland::DEEP,
            Land::Moon(land),
            gravity,
        )
    }

    /// See `Planet::beneath`.
    pub(crate) fn of_the_deep(seed: u64, land: crate::beneath::Beneath, gravity: f64) -> Self {
        Self::bare(seed, land.radius, Land::Beneath(land), gravity)
    }

    fn bare(seed: u64, radius: f64, land: Land, gravity: f64) -> Self {
        Self {
            seed,
            radius,
            sea: 0.0,
            floods: 1.0,
            gravity,
            land,
            volcanoes: None,
            plates: None,
            old_fires: None,
            cones: Arc::default(),
            flows: None,
            years: Arc::default(),
            live: Arc::default(),
            fallen: Arc::default(),
            lit: Arc::default(),
            quenched: Arc::default(),
            gate: Arc::default(),
            rivers: Arc::default(),
            sands: Arc::default(),
            oases: Arc::new(crate::rivers::Handy::of(4000)),
            lately: Arc::default(),
            loose: Arc::new(crate::rivers::Handy::of(20_000)),
            outcrops: Arc::new(crate::rivers::Handy::of(20_000)),
            rings: Arc::new(crate::rivers::Handy::of(4_000)),
            falls: Arc::new(crate::rivers::Handy::of(6_000)),
            homes: Arc::new(crate::rivers::Handy::of(4_000)),
            burns: Arc::new(crate::rivers::Handy::of(4_000)),
            lairs: Arc::new(crate::rivers::Handy::of(4_000)),
            ponds: Arc::new(crate::rivers::Handy::of(6_000)),
            walls: Arc::default(),
        }
    }

    /// Sets the time for lava, in years from today, for every copy of
    /// this world. Flows of eruptions that have begun by then lie as far
    /// as they have run; ground made after this is made for that moment.
    pub fn set_years(&self, years: f64) {
        self.years
            .store(years.to_bits(), std::sync::atomic::Ordering::Relaxed);
    }

    /// The time for lava, in years from today.
    pub fn years(&self) -> f64 {
        f64::from_bits(self.years.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// A number that changes when the ground does, by lava or by what falls:
    /// ground kept from another time is of no use. None while lava runs.
    pub(crate) fn ground_state(&self) -> Option<u64> {
        let days = (self.years() * 365.25).floor() as i64 as u64;
        (!self.live.any())
            .then(|| crate::seed::mix(days ^ (self.fallen.scars_so_far() as u64) << 48))
    }

    /// The lava that is running now.
    pub fn live(&self) -> &crate::running::Live {
        &self.live
    }

    /// The craters that falls from the sky have dug on this world.
    pub fn fallen(&self) -> &crate::falls::scars::Fallen {
        &self.fallen
    }

    /// A body from the sky falls on this world: its whole fall is
    /// reckoned through, by this world's pull and through the air given,
    /// and if it digs, its crater is on the world from the moment it
    /// strikes. The ground there says that it has changed
    /// ([`crate::falls::scars::Fallen::take_changed`]), as running lava
    /// does. Whether it strikes water or dry land is read off the ground
    /// where it comes down.
    pub fn strike(&self, fall: &crate::falls::Fall, sky: crate::falls::Sky) -> crate::falls::Story {
        const YEAR: f64 = 31_557_600.0;
        let flight = fall.flight(self.pull(), sky);
        let along = flight.moments.last().map_or(0.0, |m| m.along);
        let at = flight.above(along, self.radius).normalize();
        // The way it was flying where it came down.
        let course = (flight.above(along + 1000.0, self.radius) - at).normalize();
        let wet = self.ground(at, 1000.0).value < 0.0;
        let story = fall.story(self.pull(), sky, wet);
        if let Some(crater) = story.crater {
            self.fallen.add(
                crate::falls::scars::Scar {
                    at,
                    course,
                    when: fall.when + flight.lasts() / YEAR,
                    crater,
                    rock: fall.rock,
                },
                self.radius,
            );
        }
        story
    }

    /// How hot lava is at a place now, from 0 for cold rock to 1 for molten.
    pub fn heat(&self, direction: DVec3) -> f32 {
        // The melt on the floor of a crater that a fall has just dug.
        let struck = self.fallen.heat(direction, self.radius, self.years());
        if struck > 0.0 {
            return struck.max(self.heat_of_lava(direction));
        }
        self.heat_of_lava(direction)
    }

    fn heat_of_lava(&self, direction: DVec3) -> f32 {
        if let Some((lies, glow, _)) = self.live.at(direction, self.radius)
            && lies.value > 0.02
        {
            return glow;
        }
        self.flows
            .as_ref()
            .and_then(|f| f.rock(direction, self.years()))
            .map_or(0.0, |(_, share, heat)| (heat * share.min(1.0)) as f32)
    }

    /// What the ground is made of in a direction, where a volcano built
    /// it: how much it is that volcano's rock, and how fresh, each 0 to 1.
    pub fn rock(&self, direction: DVec3) -> [f32; 3] {
        // Lava that is running or has just set is as fresh as rock can be.
        if let Some((lies, _, silica)) = self.live.at(direction, self.radius) {
            let share = (lies.value / 0.1).clamp(0.0, 1.0) as f32;
            let silica = ((silica - 45.0) / 30.0).clamp(0.0, 1.0) as f32;
            let under = self
                .volcanoes
                .as_ref()
                .map_or([0.0; 3], |v| v.rock(direction));
            return [
                under[0].max(share),
                under[1] + (1.0 - under[1]) * share,
                under[2] + (silica - under[2]) * share,
            ];
        }
        // A flow is its volcano's rock, as fresh as it is young.
        let now = self.years();
        if let Some((flow, share, _)) = self.flows.as_ref().and_then(|f| f.rock(direction, now)) {
            let fresh = (1.0 - libm::log10((now - flow.when).max(1.0)) / 5.5).clamp(0.2, 1.0);
            let silica = ((flow.silica - 45.0) / 30.0).clamp(0.0, 1.0);
            let under = self
                .volcanoes
                .as_ref()
                .map_or([0.0; 3], |v| v.rock(direction));
            let share = share as f32;
            return [
                under[0].max(share),
                under[1] + (fresh as f32 - under[1]) * share,
                under[2] + (silica as f32 - under[2]) * share,
            ];
        }
        let young = self
            .volcanoes
            .as_ref()
            .map_or([0.0; 3], |v| v.rock(direction));
        // An old one's rock is that of a volcano still, but none of it fresh.
        let old = (self.old_fires.as_ref()).map_or(0.0, |o| o.relief(direction, 1.0e4).1) as f32;
        let small = self.cones.rock(direction);
        if small[0] > young[0].max(old * 0.8) {
            return small;
        }
        if old * 0.8 > young[0] {
            return [old * 0.8, 0.0, 0.45];
        }
        young
    }

    /// Where the ground is a lava flow: how many years ago it came, and
    /// the silica of its melt. Nothing at its thin edge or off it.
    pub fn young_rock(&self, direction: DVec3) -> Option<(f64, f64)> {
        if let Some((lies, _, silica)) = self.live.at(direction, self.radius)
            && lies.value > 0.05
        {
            return Some((0.0, silica));
        }
        let now = self.years();
        // Ground that a fall has dug or buried is new rock too, broken
        // and rough: the roughest that lava comes.
        if let Some(since) = self.fallen.young(direction, self.radius, now) {
            return Some((since, 58.0));
        }
        let (flow, share, _) = self.flows.as_ref()?.rock(direction, now)?;
        (share > 0.5).then_some((now - flow.starts, flow.silica))
    }

    /// How much of what would grow at a place does grow there, from 0 to
    /// 1, for a plant so many metres tall, where the ground is rock that
    /// came so many years ago.
    ///
    /// New rock is not barren for good, and not bare of everything: some
    /// plants root on rock. What is found on lava (see
    /// `docs/research/fire-made-ground.md`, section 7): the first to come
    /// are the smallest, lichens and mosses, then ferns and the first
    /// woody plants in cracks, each in its own pocket of litter; a wood
    /// stands in under 150 years where it is wet and warm, and not in
    /// thousands where it is dry. Rough broken lava catches dust and seed
    /// sooner than smooth plates and glass.
    pub fn takes_root(years: f64, silica: f64, rain: f64, tall: f64) -> f64 {
        // Years until a wood stands, by how wet it is.
        let full = (150.0 / libm::pow(rain.clamp(0.02, 1.0), 1.5)).min(20_000.0);
        // Blocky lava of middling melt is the roughest; glass the smoothest.
        let rough = 1.0 - ((silica - 58.0).abs() / 12.0).clamp(0.0, 1.0);
        let stage = years / full * (0.7 + 0.6 * rough);
        let rise = |from: f64, to: f64| {
            let t = ((stage - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        if tall < 0.6 {
            // In cracks from early on, thinly; a cover by half the time.
            0.06 * rise(0.01, 0.05) + 0.94 * rise(0.05, 0.5)
        } else if tall < 3.0 {
            rise(0.12, 0.8)
        } else {
            rise(0.35, 1.0)
        }
    }

    /// The lava that the volcanoes' last eruptions left on the ground.
    pub fn flows(&self) -> Option<&crate::flows::Flows> {
        self.flows.as_deref()
    }

    /// The plates that made this world; none on a moon.
    pub fn plates(&self) -> Option<&Plates> {
        self.plates.as_deref()
    }

    /// The volcanoes that went out long ago.
    pub fn old_fires(&self) -> Option<&crate::old_fires::OldFires> {
        self.old_fires.as_deref()
    }

    /// The fields of small volcanoes.
    pub fn cones(&self) -> &crate::cones::Cones {
        &self.cones
    }

    /// Every volcano of this world, with its eruptions for any date.
    pub fn volcanoes(&self) -> Option<&crate::volcano::Volcanoes> {
        self.volcanoes.as_deref()
    }

    /// The land of a moon, if this is one.
    pub fn moon_land(&self) -> Option<&MoonLand> {
        match &self.land {
            Land::Moon(land) => Some(land),
            Land::Plates(_) | Land::Beneath(_) => None,
        }
    }

    /// The floor of the world beneath, if this is it.
    pub fn deep_land(&self) -> Option<&crate::beneath::Beneath> {
        match &self.land {
            Land::Beneath(land) => Some(land),
            _ => None,
        }
    }

    /// Whether plates, sun and weather have made this ground. Else it has no
    /// caves, cliffs, loose rocks or rivers: a moon, and the world beneath.
    pub(crate) fn atlas(&self) -> Option<&Atlas> {
        match &self.land {
            Land::Plates(atlas) => Some(atlas),
            Land::Moon(_) | Land::Beneath(_) => None,
        }
    }

    /// Warmth, rain and what else grows by, in a direction and so many metres
    /// over the sea: `biome::climate`, with the rain that the wind brings there
    /// over sea and ranges. All that asks for the climate of a place on a
    /// world asks here, so that all have the same rain.
    pub fn climate(&self, up: DVec3, height: f32) -> crate::biome::Climate {
        let Some(atlas) = self.atlas() else {
            return crate::biome::climate(up.as_vec3(), height, self.pull());
        };
        let mut c = atlas.climate(up);
        c.warmth -= height.max(0.0) * self.pull().cools() as f32;
        let (pocket, crystal) = crate::biome::pockets(up.as_vec3());
        c.pocket = pocket;
        c.crystal += crystal;
        let rain = f64::from(c.rain);
        // Between open land and closed wood nothing stands half and half for long:
        // grass burns and keeps trees out, a wood keeps fire out. So there the two
        // lie in patches, and these thin out both ways (`docs/research/biomes.md`).
        let between =
            ((rain - 0.30) / 0.17).clamp(0.0, 1.0) * ((0.74 - rain) / 0.17).clamp(0.0, 1.0);
        let tips = if between > 0.0 {
            let often = self.radius / 1100.0;
            let seed = derive(self.seed, Subsystem::Folds, 500);
            let n = crate::noise::value(up * often, seed)
                + 0.5 * crate::noise::value(up * (3.1 * often), seed ^ 1);
            0.16 * between * n
        } else {
            0.0
        };
        c.rain = (rain + tips).clamp(0.0, 1.0) as f32;
        c
    }

    /// From 0 to 1: how much the ground shakes at a place.
    pub fn shakes(&self, up: DVec3) -> f64 {
        self.atlas().map_or(0.0, |a| a.shakes(up))
    }

    pub fn has_plates(&self) -> bool {
        matches!(self.land, Land::Plates(_))
    }

    /// The same world with the sea at another level.
    pub fn with_sea(&self, sea: f64) -> Self {
        Self {
            sea,
            // Another sea, other shores: its rivers end elsewhere.
            rivers: Arc::default(),
            sands: Arc::default(),
            oases: Arc::new(crate::rivers::Handy::of(4000)),
            lately: Arc::default(),
            loose: Arc::new(crate::rivers::Handy::of(20_000)),
            outcrops: Arc::new(crate::rivers::Handy::of(20_000)),
            rings: Arc::new(crate::rivers::Handy::of(4_000)),
            falls: Arc::new(crate::rivers::Handy::of(6_000)),
            homes: Arc::new(crate::rivers::Handy::of(4_000)),
            burns: Arc::new(crate::rivers::Handy::of(4_000)),
            lairs: Arc::new(crate::rivers::Handy::of(4_000)),
            ponds: Arc::new(crate::rivers::Handy::of(6_000)),
            ..self.clone()
        }
    }

    /// Metres: no ground of this world stands higher above the sea as made.
    pub fn highest_ground(&self) -> f64 {
        match self.land {
            Land::Moon(_) => moonland::DEEP + 9_000.0,
            Land::Beneath(_) => 3.0 * crate::beneath::ROOF,
            Land::Plates(_) => plates::tallest(self.gravity).max(10_000.0) + 2_000.0,
        }
    }

    /// Height above sea level in metres (negative under water) in a direction
    /// from the centre, and how it changes with that direction.
    ///
    /// `spacing` is the distance in metres between the points being asked for.
    /// Detail finer than that is left out.
    pub fn height(&self, direction: DVec3, spacing: f64) -> Field {
        self.ground_and_water(direction, spacing).0
    }

    /// What the plates say about a direction, on a world that has plates.
    pub fn place(&self, direction: DVec3) -> Option<crate::atlas::Sample> {
        match &self.land {
            Land::Plates(atlas) => Some(atlas.at(direction)),
            Land::Moon(_) | Land::Beneath(_) => None,
        }
    }

    /// The ground without the lava that is running on it now.
    pub fn ground(&self, direction: DVec3, spacing: f64) -> Field {
        // The craters of what has fallen from the sky lie on whatever
        // ground the world has, a moon's too.
        // And the gate's level floor is laid into that.
        self.gate().level(
            direction,
            self.radius,
            self.before_gates(direction, spacing),
        )
    }

    /// The ground with its craters, before any gate's floor is laid.
    fn before_gates(&self, direction: DVec3, spacing: f64) -> Field {
        let fallen = self.fallen.relief(direction, self.radius, self.years());
        self.made(direction, spacing) + fallen
    }

    /// Where this world's gate stands. The place is chosen by the one
    /// rule in `gate/stand.rs`, from the ground as the world's own
    /// making left it, the first time it is asked for.
    pub fn gate(&self) -> &crate::gate::stand::Site {
        self.gate.get_or_init(|| {
            crate::gate::stand::Site::choose(
                self.seed,
                self.radius,
                matches!(self.land, Land::Plates(_)),
                |direction| self.made(direction, 4.0).value,
                // Clear of every flow the world is made with, those of
                // eruptions yet to come as well: the place must not
                // hang on the moment it is first asked for.
                |direction| {
                    self.flows
                        .as_ref()
                        .is_some_and(|flows| flows.rock(direction, 1.0e12).is_some())
                },
            )
        })
    }

    /// The ground as the world's own making left it.
    fn made(&self, direction: DVec3, spacing: f64) -> Field {
        self.made_and_water(direction, spacing).0
    }

    /// The same, and the water of a river if there is one near.
    fn made_and_water(
        &self,
        direction: DVec3,
        spacing: f64,
    ) -> (Field, Option<crate::rivers::Water>) {
        let (made, water, _) = self.made_water_and_sand(direction, spacing);
        (made, water)
    }

    /// The same, and how much of the ground there is blown sand: from 1
    /// where all is sand to -1 where the wind has left only stones.
    fn made_water_and_sand(
        &self,
        direction: DVec3,
        spacing: f64,
    ) -> (Field, Option<crate::rivers::Water>, f64) {
        let all = self.before_ponds(direction, spacing);
        // A pond, where no river's water is near.
        if spacing > 200.0 || all.1.is_some_and(|w| w.deep > -9.0) {
            return all;
        }
        let (ground, water) = self.ponded(direction, all.0, all.1);
        crate::erosion::also(crate::erosion::Agent::Rivers, ground.value - all.0.value);
        (ground, water, all.2)
    }

    /// The same before any pond stands on it.
    pub(crate) fn before_ponds(
        &self,
        direction: DVec3,
        spacing: f64,
    ) -> (Field, Option<crate::rivers::Water>, f64) {
        let mut under = f64::NAN;
        let all = self.sanded(direction, spacing, &mut under);
        crate::erosion::also(crate::erosion::Agent::Wind, all.0.value - under);
        all
    }

    /// The work of that. `under` becomes the ground beneath the sand.
    fn sanded(
        &self,
        direction: DVec3,
        spacing: f64,
        under: &mut f64,
    ) -> (Field, Option<crate::rivers::Water>, f64) {
        let (made, water) = self.built(direction, spacing, self.rivers(), self.years());
        *under = made.value;
        let Some(sands) = self.sands() else {
            return (made, water, 0.0);
        };
        if made.value < 1.0 {
            return (made, water, 0.0);
        }
        if !sands.near(direction) {
            return (made, water, 0.0);
        }
        let _t = crate::stopwatch::watch(crate::stopwatch::Part::Sand);
        // Sand lies on the country at large, and goes over its small steps:
        // so it is laid on the ground without what is less than a kilometre
        // or so, as far as it is deep enough to fill it.
        const COUNTRY: f64 = 1300.0;
        let broad = std::cell::LazyCell::new(|| {
            if spacing < COUNTRY {
                // (Made for its shape alone: what wears it is told once, above.)
                let _shape = crate::erosion::making();
                self.built(direction, COUNTRY, self.rivers(), 0.0).0
            } else {
                made
            }
        });
        let steep = || broad.slope.length() / self.radius;
        let (lies, blown, deep) = sands.at(direction, spacing, steep);
        if blown == 0.0 {
            return (made, water, 0.0);
        }
        // Rivers and lakes keep themselves clear of it, and the sea's edge.
        let open = |from: f64, to: f64, x: f64| {
            let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let over = water.map_or(f64::MAX, |w| -w.deep);
        // (The water lies all but level: how high the ground stands over it
        // changes as the ground does.)
        let clear = if over < 9.0 {
            (made + (over - made.value)).smoothstep(1.5, 9.0) * made.smoothstep(1.0, 6.0)
        } else {
            made.smoothstep(1.0, 6.0)
        };
        let kept = clear.value;
        // It levels what is lower than it is deep. Where rock rises higher
        // than that the sand goes up against it, as a ramp some hundred
        // metres long, and the rock stands out above.
        let fills = open(0.15, 1.2, deep);
        let broad = *broad;
        let ramp = if fills == 0.0 {
            // (Sand too thin to level anything.)
            broad
        } else if spacing < 130.0 {
            let _shape = crate::erosion::making();
            self.built(direction, 130.0, self.rivers(), 0.0).0
        } else {
            made
        };
        let evens = broad.value - ramp.value;
        let foot = if evens > 0.9 * deep {
            ramp + 0.9 * deep
        } else if evens < -0.6 * deep {
            ramp + -0.6 * deep
        } else {
            broad
        };
        let top = foot + lies;
        // What stands out of the sand is rock, with its foot drifted up. A
        // thin veil of sand goes over every step as it is.
        // (With how the share itself changes over the ground, or the slope
        // would be another than the height has.)
        let over = top + made * -1.0;
        let share = over.smoothstep(-1.5, 2.5);
        let on = over * share;
        let share = share.value;
        let laid = lies + (on + lies * -1.0) * fills;
        let ground = made + laid * clear;
        // (The rock is swept bare.)
        let shown = 1.0 - fills * (1.0 - share);
        let blown = kept * (blown * shown - 0.8 * blown.max(0.0) * (1.0 - shown));
        let water = water.map(|w| crate::rivers::Water {
            deep: if w.deep > 0.0 {
                w.deep
            } else {
                w.deep - (ground.value - made.value)
            },
            ..w
        });
        // Where the wind has dug down to the water under the ground.
        if water.is_none_or(|w| w.deep < -9.0)
            && let Some(oasis) = sands.oasis(direction)
        {
            let level = *self.oases.get_or(oasis.key, || {
                let there = self.built(oasis.at, COUNTRY, self.rivers(), 0.0).0;
                // Not on a hillside, where it would run out.
                let level = there.value - oasis.down;
                let flat = there.slope.length() / self.radius < 0.05;
                if flat && level > 2.0 { level } else { f64::MIN }
            });
            if level > f64::MIN {
                return self.dug(&oasis, level, spacing, ground, water, blown);
            }
        }
        (ground, water, blown)
    }

    /// The ground in and about an oasis, with its water.
    fn dug(
        &self,
        oasis: &crate::sands::Oasis,
        level: f64,
        spacing: f64,
        ground: Field,
        water: Option<crate::rivers::Water>,
        blown: f64,
    ) -> (Field, Option<crate::rivers::Water>, f64) {
        if spacing > 200.0 {
            return (ground, water, blown);
        }
        let beyond = oasis.beyond;
        // The bed: a flat shore, then up, at last as steep as sand lies.
        let (rises, steep) = if beyond < 0.0 {
            let t = (1.0 - oasis.out * oasis.out).clamp(0.0, 1.0);
            (-oasis.deep * t, 0.04)
        } else {
            let far = beyond.min(60.0);
            let flat = 0.035 * far + 0.0022 * far * far;
            (
                flat + 0.30 * (beyond - 60.0).max(0.0),
                (0.035 + 0.0044 * far).min(0.30),
            )
        };
        let bed = Field {
            value: level + rises,
            slope: oasis.way * (steep * self.radius),
        };
        let cut = bed.value < ground.value;
        // And what lay lower than the water is filled up over it.
        let own = if cut {
            bed
        } else {
            let t = ((beyond - 40.0) / 60.0).clamp(0.0, 1.0);
            bed + (ground + bed * -1.0) * (t * t * (3.0 - 2.0 * t))
        };
        let over = own.value - level;
        if over > 14.0 || beyond > 200.0 {
            return (own, water, blown);
        }
        // Close to the water the ground is damp, and held by roots.
        let damp = ((3.0 - over) / 2.2).clamp(0.0, 1.0);
        let lake = crate::rivers::Water {
            deep: -over,
            runs: DVec3::ZERO,
            slope: 0.0,
            mud: 0.10,
            wide: 0.0,
            falls: 0.0,
            lake: Some(level),
        };
        let sandy = blown.max(0.85 * f64::from(u8::from(cut)));
        (own, Some(lake), sandy * (1.0 - damp))
    }

    /// What the wind has done on this world. A moon has none.
    pub fn sands(&self) -> Option<&crate::sands::Sands> {
        matches!(self.land, Land::Plates(_)).then(|| {
            self.sands
                .get_or_init(|| crate::sands::Sands::of(self, self.rivers()))
        })
    }

    /// The rivers of this world. A moon has none. Laying them takes some
    /// seconds, the first time they are asked for.
    pub fn rivers(&self) -> Option<&crate::rivers::Rivers> {
        matches!(self.land, Land::Plates(_))
            .then(|| self.rivers.get_or_init(|| crate::rivers::Rivers::of(self)))
    }

    /// The ground as `height` gives it, and the water of a river there, if
    /// one is near: how deep it stands over that ground, below nought how
    /// far the ground stands out of it, and how it runs.
    pub fn ground_and_water(
        &self,
        direction: DVec3,
        spacing: f64,
    ) -> (Field, Option<crate::rivers::Water>) {
        let (ground, water, _) = self.ground_water_and_sand(direction, spacing);
        (ground, water)
    }

    /// The same, and how much of the ground is blown sand: from 1 where all
    /// is sand to -1 where the wind has left only stones.
    pub fn ground_water_and_sand(
        &self,
        direction: DVec3,
        spacing: f64,
    ) -> (Field, Option<crate::rivers::Water>, f64) {
        let (made, water, blown) = self.made_water_and_sand(direction, spacing);
        // Everything that `height` lays on that, and in the same order.
        let ground = self.gate().level(
            direction,
            self.radius,
            made + self.fallen.relief(direction, self.radius, self.years()),
        );
        crate::erosion::also(crate::erosion::Agent::Falls, ground.value - made.value);
        let ground = match self.live.at(direction, self.radius) {
            Some((lies, _, _)) => ground + lies,
            None => ground,
        };
        // What was laid on the bed since lies in the water.
        let water = water.map(|w| crate::rivers::Water {
            deep: w.deep - (ground.value - made.value),
            ..w
        });
        (ground, water, blown)
    }

    /// How high the ground is with the great rivers cut into it, but not the
    /// creeks: for these are laid on it.
    pub(crate) fn with_rivers_only(&self, direction: DVec3, spacing: f64) -> f64 {
        crate::rivers::only_rivers(|| {
            self.built(direction, spacing.max(100.0), self.rivers.get(), 0.0)
                .0
                .value
        })
    }

    /// The land as it was told while the rivers were laid: once they lie, the
    /// plates' map is read more finely close by (`coasts::wandered`), and the
    /// land is another by a little. For whoever must find the same number
    /// before and after (`rivers::kept::belongs`): what it asks for in here is
    /// told as at first.
    pub(crate) fn as_at_first<T>(&self, work: impl FnOnce() -> T) -> T {
        let before = AS_AT_FIRST.replace(true);
        let made = work();
        AS_AT_FIRST.set(before);
        made
    }

    /// The land before any river ran, with the lava that lay there on the
    /// world's first day: rivers must not hang on when they are asked for.
    pub fn unwatered(&self, direction: DVec3, spacing: f64) -> Field {
        self.built(direction, spacing, None, 0.0).0
    }

    /// Everything that made this ground, from the plates to the last lava,
    /// with the rivers given cut into it, at a time in years from today.
    pub(crate) fn built(
        &self,
        direction: DVec3,
        spacing: f64,
        rivers: Option<&crate::rivers::Rivers>,
        years: f64,
    ) -> (Field, Option<crate::rivers::Water>) {
        let _making = crate::erosion::making();
        let metres = spacing;
        let spacing = spacing / self.radius;
        let atlas = match &self.land {
            Land::Moon(land) => return (land.height(direction, spacing), None),
            Land::Beneath(land) => return (land.height(direction, spacing), None),
            Land::Plates(atlas) => atlas,
        };
        // Each volcano's own mountain, on top of what the plates built; and
        // on that, the lava of their last eruptions. The one place where the
        // sea's level enters: every height is counted from it, so shore,
        // climate and pools follow by themselves.
        let lava = crate::stopwatch::watch(crate::stopwatch::Part::Volcanoes);
        let mut over = Field::constant(-self.sea);
        if let Some(volcanoes) = &self.volcanoes {
            over = over + volcanoes.relief(direction);
        }
        if let Some(flows) = &self.flows {
            over = over + flows.relief(direction, metres, years);
        }
        drop(lava);
        let _t = crate::stopwatch::watch(crate::stopwatch::Part::Land);
        let near = rivers.filter(|r| {
            r.reach(direction, metres)
                || (metres < crate::rivers::BROOKS_SEEN && r.brook_reach(self, direction))
        });
        let (height, water) = self.worn_land(atlas, direction, spacing, over, near);
        // (On a step of rock how steep the ground is hangs a little on how
        // that itself changes from place to place, which these sums do not
        // carry. It used to be measured there from two points more, which
        // made all such ground three times as dear. Measured on 17,000
        // places: without it the ground faces 0.2 degrees off at a middling
        // one, 1.5 at one in ten, 4 at one in fifty.)
        let ground = height + over;
        let ground = match &self.old_fires {
            Some(fires) => {
                let grown = fires.reefs(direction, ground);
                crate::erosion::also(crate::erosion::Agent::Shore, grown.value - ground.value);
                grown
            }
            None => ground,
        };
        (ground, water)
    }

    /// What the plates built and wear has shaped, before volcanoes.
    ///
    /// `over` is what lies on this land, sea level and all: rivers run on
    /// the whole of it, and cut down through it into the rock.
    fn worn_land(
        &self,
        atlas: &Atlas,
        direction: DVec3,
        spacing: f64,
        over: Field,
        rivers: Option<&crate::rivers::Rivers>,
    ) -> (Field, Option<crate::rivers::Water>) {
        let raw = |f: Field| f;
        // Beside the ground itself runs its broad lie, without what is smaller
        // than some hundreds of metres: the layers of rock are read by that one.
        let broad = BROAD / self.radius;
        let (plates, grain) = {
            let _t = crate::stopwatch::watch(crate::stopwatch::Part::Plates);
            crate::coasts::wandered(
                self.seed,
                atlas,
                direction,
                spacing,
                self.rivers.get().is_some() && !AS_AT_FIRST.get(),
            )
        };
        let shapes = crate::stopwatch::watch(crate::stopwatch::Part::Shapes);

        // Coasts wander at every size below what the plates decide.
        let land = plates.crust + COAST.sum(self.seed, direction, spacing, raw) * WANDERS;
        let continent = land.smoothstep(-plates::COAST, plates::COAST);
        // What is left of old volcanoes is rock like any other: rain and
        // rivers cut into it below.
        let (old, of_old) = match &self.old_fires {
            Some(fires) => fires.relief(direction, spacing * self.radius),
            None => (Field::constant(0.0), 0.0),
        };
        let old = old + self.cones.relief(direction, spacing * self.radius);
        let base = Plates::plain(land) + plates.relief + old;

        // Mountains stand where the plates build them, thicker in some
        // stretches than in others, in chains with lower country between them,
        // and not on the deep sea floor.
        let belt = plates.belt * plates.chains * base.smoothstep(-2500.0, -200.0);
        // (Ten sizes of them: not worked out where none stands.)
        let peaks = if belt.value > 0.0 {
            let shape = |n: Field| n.ridge(1.7);
            let round = |n: Field| n.round_ridge(1.7);
            MOUNTAINS.sums(self.seed, direction, spacing, broad, shape, round)
        } else {
            (Field::constant(0.0), Field::constant(0.0))
        };
        let peak = belt * 2100.0;

        let hills = HILLS.sums(self.seed, direction, spacing, broad, raw, raw);
        // Hills are left standing by what runs down between them: on a shelf
        // under the sea, which waves and mud have levelled, there are none, and
        // by the shore they are low.
        let level = Plates::plain(land);
        let stands = continent * (level.smoothstep(-20.0, 240.0) * 0.94 + 0.06);
        let open = continent * -1.0 + 1.0;
        let hill = stands * 220.0 + open * 40.0 + belt * 500.0 + 6.0;

        // Some regions are plains, others are broken country. The old
        // middles of continents are worn flat.
        let rough = plates.rough;
        let rough = rough + (rough * -1.0 + 1.0) * (0.7 * of_old);
        let worn = plates.core * -0.6 + 1.0;
        let rolling = ROLLING.sums(self.seed, direction, spacing, broad, raw, raw);
        let roll =
            (rough * 110.0 + belt * 120.0) * worn * (stands * 0.9 + 0.1) + stands * 16.0 + 6.0;

        // How the land was pushed together, and the folds that came of it: long
        // ridges side by side, where hard rock has been left standing.
        let folds = self.folds(&grain);
        let youth = libm::exp(-grain.rest / 60.0);
        let stood = folds.much
            * base.smoothstep(20.0, 380.0)
            * ((360.0 + 160.0 * youth) / self.pull().against_earth().clamp(0.4, 2.5))
            + belt * folds.much * 1000.0;
        let ridges = (folds.ridge + -0.38) * stood;

        let mut lie = base + ridges + peaks.0 * peak + hills.0 * hill + rolling.0 * roll;
        let mut height = base + ridges + peaks.1 * peak + hills.1 * hill + rolling.1 * roll;
        // Crests are the costliest part of the ground. They are left out
        // where the belt has all but faded, and grow in from nothing.
        drop(shapes);
        let crested = (belt + -0.04).at_least(0.0);
        if crested.value > 0.0 {
            let _t = crate::stopwatch::watch(crate::stopwatch::Part::Crests);
            let crests = self.ranges(direction, spacing, broad);
            // The highest stand where a fold has raised the rock.
            let tall = crested * (folds.much * (folds.ridge * 0.85 + -0.50) + 1.0) * 3750.0;
            lie = lie + crests.0 * tall;
            height = height + crests.1 * tall;
        }
        let cone = self
            .volcanoes
            .as_ref()
            .map_or(Field::constant(0.0), |v| v.relief(direction));
        // Then all that wears what stands between the rivers.
        let rained;
        {
            let _t = crate::stopwatch::watch(crate::stopwatch::Part::Wash);
            let (crystalline, basalt) = floor_of(&plates);
            let crystalline = crystalline * (grain.traps * -1.0 + 1.0);
            let (wide, worn, taken) = self.worn_between_rivers(
                direction,
                spacing,
                broad,
                &crate::erosion::Land {
                    over: height + over,
                    lie: lie + over,
                    rough,
                    belt,
                    crystalline,
                    basalt,
                    cone,
                    level: base,
                    hills,
                    rolling,
                    folded: folds.much,
                    traps: grain.traps,
                    youth,
                    sky: (grain.rain, grain.warmth),
                },
            );
            crate::erosion::note_before((height + over).value);
            lie = lie + wide;
            height = height + worn;
            rained = taken;
        }
        // Rivers cut their valleys first, so that the rock then stands in
        // cliffs on the valleys' sides as it does elsewhere. In the bed and
        // on the banks the ground is the river's own.
        let mut water = None;
        let mut dry = Field::constant(1.0);
        if let Some(rivers) = rivers {
            let metres = spacing * self.radius;
            let under = over * -1.0;
            let _t = crate::stopwatch::watch(crate::stopwatch::Part::Rivers);
            let ([cut, below], runs, zone) =
                rivers.carve(self, direction, metres, [height + over, lie + over], rained);
            crate::erosion::note(
                crate::erosion::Agent::Rivers,
                (cut + under).value - height.value,
            );
            height = cut + under;
            lie = below + under;
            water = runs;
            dry = zone * -1.0 + 1.0;
        }
        // (Told at one go below: the first word of each agent counts.)
        let mut of_rock = 0.0;
        // Rock in layers wears by its hardness: hard ones stand as cliffs,
        // soft ones lie back. In broken country and where mountains are
        // built; plains are worn level and lie under their own earth, and
        // what a volcano piled up is not of these layers.
        let broken = (rough * 0.8 + belt * 2.0 + folds.much * 0.6 + grain.traps)
            .smoothstep(0.35, 0.80)
            * base.smoothstep(-150.0, 0.0)
            * (cone.smoothstep(20.0, 120.0) * -1.0 + 1.0)
            * dry;
        if broken.value > 0.0 {
            let metres = spacing * self.radius;
            let _t = crate::stopwatch::watch(crate::stopwatch::Part::Rock);
            let rock = self.rock_lies(direction, &plates, (&folds, &grain), metres);
            let broad_lie = lie.slope;
            // (The sea's floor has no layers; sheets of lava are nothing else.)
            let layered = broken
                * (rock.crystalline * -1.0 + 1.0)
                * ((rock.basalt * -1.0 + 1.0) + grain.traps).at_most(1.0);
            // The upright cracks first: blocks of the wall that have fallen
            // back, and gullies between them. The beds then go round them.
            let steep = lie.slope.length() / self.radius;
            if steep > 0.36 && metres < 150.0 {
                let here = self.erosion_here(direction, lie.value);
                let seasons = crate::frost::seasons(direction);
                let frost = crate::frost::splits(here.warmth, seasons, here.rain);
                let opens = crate::erosion::opens(here.rain, frost, here.hard);
                let fronts = crate::rock::CLIFF * (0.55 + 0.45 * here.hard);
                let cut = self.cracked(direction, metres, steep, opens, fronts) * broken;
                of_rock += cut.value;
                lie = lie + cut;
                height = height + cut;
            }
            if layered.value > 0.0 {
                let bed = lie + rock.fold + -self.sea;
                // How fast the ground crosses the beds, in metres a metre.
                // (Without the beds' crumples, at whose clefts it would jump.)
                let climbs = ((broad_lie + rock.smooth.slope).length() / self.radius).max(1.0e-6);
                // A line of cliff that stands forward by so much is met so
                // much sooner on the way up. (On steep ground less, or the
                // clefts would cut it into lumps.)
                let met = bed + self.cut_back(direction, metres) * climbs.min(0.12);
                // Here a cliff stands free, there it is buried or worn
                // down; and level country hardly has any.
                let share = self.stands_free(direction, climbs);
                let worn = crate::rock::worn(met, climbs, metres, share.value, self.pull());
                let mut steps = worn + bed * -1.0;
                // (How the share of cliffs that stand free changes from place to
                // place changes the height of the step.)
                if share.value > 0.0 {
                    let of_share = (worn.value - met.value) / share.value;
                    steps.slope += share.slope * of_share;
                }
                let steps = steps * layered;
                of_rock += steps.value;
                height = height + steps;
            }
        }
        // Where a river falls, the wall behind it is a rock face as any other:
        // cracked, and worn back bed by bed. The water comes down before it
        // and over it, and what stands out of it stands in its way.
        if let Some(water) = &mut water
            && water.lake.is_none()
        {
            let metres = spacing * self.radius;
            let falls = water.falls;
            if falls > 0.0 && metres < 12.0 {
                let face = self.behind_a_fall(direction, metres, (height + over).value);
                let face = face * (falls * falls * (3.0 - 2.0 * falls));
                // (Never out of the water by itself: it still goes over all of
                // it. What parts it are the stones that stand in it.)
                let face = face.at_most(0.5 * water.deep.max(0.0));
                of_rock += face.value;
                height = height + face;
                water.deep -= face.value;
            }
        }
        if of_rock != 0.0 {
            crate::erosion::note(crate::erosion::Agent::Layers, of_rock);
        }
        // A lake stands on the ground as it is at last.
        if let Some(water) = &mut water
            && let Some(level) = water.lake
        {
            water.deep = level - (height + over).value;
        }
        (height, water)
    }

    /// How the rock face behind falling water stands out and lies back, as
    /// metres up: blocks between upright cracks, gullies along them, hard
    /// beds before soft ones, and spray that has eaten at its lower part.
    fn behind_a_fall(&self, direction: DVec3, metres: f64, height: f64) -> Field {
        // (How steeply the step comes down, as far as a height map holds it.)
        const DOWN: f64 = 1.9;
        let here = self.erosion_here(direction, height);
        let beds = self.beds(direction, metres);
        let hard = beds.at(height).hard;
        // Spray wets it all year: the cracks open as in the wettest land.
        let frost = crate::frost::splits(
            here.warmth,
            crate::frost::seasons(direction),
            here.rain.max(0.5),
        );
        let opens = crate::erosion::opens(1.0, frost, hard);
        let blocks = self.cracked_from(2, direction, metres, DOWN, opens, 1.4 * crate::rock::CLIFF);
        let (firm, seam) = crate::rock::bed(height + beds.fold);
        let stands = if seam {
            -0.5
        } else {
            firm + 0.5 * (hard - 0.6)
        };
        let often = self.radius / 5.0;
        let mut rough = gradient(
            direction * often,
            derive(self.seed, Subsystem::Rock, 0xfa11),
        );
        rough.slope *= often;
        let keep = (4.0 / metres - 1.0).clamp(0.0, 1.0);
        // (Of a wall whose foot is worn even now nothing stands out far: some
        // metres, and the water still goes over it.)
        let all = blocks * 0.35 + rough * (1.2 * keep) + stands * 2.2 * keep;
        all.at_most(4.0).at_least(-6.0)
    }

    /// Mountain crests, bent so that they wander instead of forming a net.
    /// The broad lie of them first (see `Layers::crests`).
    fn ranges(&self, direction: DVec3, spacing: f64, broad: f64) -> (Field, Field) {
        const FREQUENCY: f64 = 95.0;
        const STRENGTH: f64 = 0.0045;
        let mut bent = direction;
        let mut bends = [Field::default(); 3];
        for (i, b) in bends.iter_mut().enumerate() {
            let seed = derive(self.seed, Subsystem::Ranges, 100 + i as u64);
            *b = gradient(direction * FREQUENCY + DVec3::splat(7.1 * i as f64), seed) * STRENGTH;
            b.slope *= FREQUENCY;
            bent[i] += b.value;
        }
        let unbend = |mut crests: Field| {
            let s = crests.slope;
            crests.slope = s + bends[0].slope * s.x + bends[1].slope * s.y + bends[2].slope * s.z;
            crests
        };
        let (wide, crests) = RANGES.crests(self.seed, bent, spacing, broad);
        (unbend(wide), unbend(crests))
    }

    pub(crate) fn walls(&self) -> &crate::walls::Walls {
        &self.walls
    }

    /// What the ground is made of and what grows by, at a place: the numbers
    /// that every point of a mesh carries (`patch::SurfacePoint::climate`).
    pub fn makeup(&self, towards: DVec3, spacing: f64) -> [f32; 14] {
        let climate = self.climate(towards, 0.0);
        self.makeup_in(towards, spacing, 0.0, climate)
    }

    /// The makeup of ground whose points stand `metres` apart, with the slope
    /// that it has there.
    pub fn ground_makeup(&self, direction: DVec3, metres: f64) -> [f32; 14] {
        let spacing = metres / self.radius;
        let ground = self.unwatered(direction, metres);
        let climbs = ground.slope.length() / self.radius;
        let climate = self.climate(direction, 0.0);
        let lies = self.unwatered(direction, crate::biome::COUNTRY).value - ground.value;
        let climate = climate.lying(lies as f32, metres as f32);
        self.makeup_in(direction, spacing, climbs, climate)
    }

    /// How much of its step a hard layer makes at a place: here a cliff stands
    /// free, there it is buried or worn down; and level country hardly has any.
    fn stands_free(&self, direction: DVec3, climbs: f64) -> Field {
        let seed = derive(self.seed, Subsystem::Rock, 30);
        let mut free = gradient(direction * 2200.0, seed);
        free.slope *= 2200.0;
        (free.smoothstep(-0.35, 0.10) * 0.75 + 0.25) * (0.35 + 0.65 * (climbs / 0.05).min(1.0))
    }

    /// How much of the steps in the rock is missing from ground whose points
    /// stand `spacing` radii apart, from 0 to 1: see `rock::let_go`.
    fn steps_let_go(&self, direction: DVec3, spacing: f64, climbs: f64) -> f64 {
        let gone = crate::rock::let_go(climbs, spacing * self.radius);
        let (true, Land::Plates(atlas)) = (gone > 0.0, &self.land) else {
            return 0.0;
        };
        let place = atlas.at(direction);
        let belt = place.belt.value * place.chains.value;
        let grain = atlas.grain(direction);
        let pushed = self.folds(&grain).much * 0.6 + grain.traps;
        let broken = place.rough * 0.8 + belt * 2.0 + pushed;
        let broken = broken.smoothstep(0.35, 0.80);
        gone * broken.value * self.stands_free(direction, climbs).value
    }

    /// The same, for one who knows the climate there already, and how many
    /// metres the ground climbs in one.
    pub(crate) fn makeup_in(
        &self,
        towards: DVec3,
        spacing: f64,
        climbs: f64,
        c: crate::biome::Climate,
    ) -> [f32; 14] {
        let [rock, fresh, silica] = self.rock(towards);
        let beds = self.beds(towards, spacing);
        [
            c.warmth,
            c.rain,
            c.strange,
            c.crystal,
            c.pocket,
            c.kind,
            rock,
            fresh,
            silica,
            self.heat(towards),
            beds.fold as f32,
            beds.crystalline as f32,
            beds.basalt as f32,
            self.steps_let_go(towards, spacing, climbs) as f32,
        ]
    }

    /// Direction the ground faces, given its height there.
    pub fn normal(&self, direction: DVec3, height: Field) -> DVec3 {
        let along = height.slope - direction * direction.dot(height.slope);
        crate::cube::unit(direction - along / (self.radius + height.value))
    }
}

thread_local! {
    /// See `Planet::as_at_first`.
    static AS_AT_FIRST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
mod tests {

    /// The owner: "fix plant growth on flows, that shouldn't happen the way
    /// it is", and "some plants can grow on rock".
    #[test]
    fn new_rock_is_taken_by_the_small_first_and_sooner_where_it_is_wet() {
        let grows = |years, rain, tall| Planet::takes_root(years, 58.0, rain, tall);
        // A flow of last year bears nothing.
        assert_eq!(grows(1.0, 1.0, 0.2), 0.0);
        assert_eq!(grows(1.0, 1.0, 10.0), 0.0);
        // After twenty wet years: small plants in cracks, no trees.
        assert!(grows(20.0, 1.0, 0.2) > 0.05 && grows(20.0, 1.0, 10.0) == 0.0);
        // After 150 wet years a wood stands.
        assert!(grows(150.0, 1.0, 10.0) > 0.9 && grows(150.0, 1.0, 0.2) > 0.99);
        // In dry country the same flow is still all but bare, and trees
        // have not come after a thousand years.
        assert!(grows(150.0, 0.1, 0.2) < 0.06);
        assert_eq!(grows(1000.0, 0.1, 10.0), 0.0);
        // Rough lava is taken sooner than glass.
        assert!(
            Planet::takes_root(60.0, 58.0, 1.0, 0.2) > Planet::takes_root(60.0, 72.0, 1.0, 0.2)
        );
    }
    use super::*;

    /// One world for all tests that need no other: making one takes seconds.
    fn earth() -> Planet {
        static EARTH: std::sync::OnceLock<Planet> = std::sync::OnceLock::new();
        EARTH
            .get_or_init(|| Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH))
            .clone()
    }

    /// Writes shaded pictures of the bare land from above, for looking at
    /// landforms: `TC_SHADE="x y z metres_per_pixel name"`, several
    /// separated by `;`. They are written to the folder for temporary files.
    #[test]
    #[ignore = "writes pictures for a person to look at"]
    fn shade_the_land() {
        let planet = earth();
        let Ok(what) = std::env::var("TC_SHADE") else {
            return;
        };
        for one in what.split(';') {
            let w: Vec<&str> = one.split_whitespace().collect();
            let n = |i: usize| w[i].parse::<f64>().expect("a number");
            let middle = DVec3::new(n(0), n(1), n(2)).normalize();
            let step = n(3);
            let east = DVec3::Y.cross(middle).normalize();
            let north = middle.cross(east);
            const SIDE: usize = 512;
            let mut heights = vec![0.0f64; SIDE * SIDE];
            for j in 0..SIDE {
                for i in 0..SIDE {
                    let (x, y) = (i as f64 - 256.0, 256.0 - j as f64);
                    let d = (middle + (east * x + north * y) * step / planet.radius).normalize();
                    heights[j * SIDE + i] = planet.height(d, step).value;
                }
            }
            let (low, high) = heights
                .iter()
                .fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
            let mut slopes = Vec::with_capacity(SIDE * SIDE);
            let mut bytes = Vec::with_capacity(SIDE * SIDE);
            for j in 0..SIDE {
                for i in 0..SIDE {
                    let at = |i: usize, j: usize| heights[j.min(SIDE - 1) * SIDE + i.min(SIDE - 1)];
                    let dx = (at(i + 1, j) - at(i.saturating_sub(1), j)) / (2.0 * step);
                    let dy = (at(i, j.saturating_sub(1)) - at(i, j + 1)) / (2.0 * step);
                    if at(i, j) > 0.0 {
                        slopes.push(dx.hypot(dy).atan().to_degrees());
                    }
                    // Lit from the north-west, heights drawn three times as tall.
                    let normal = DVec3::new(-dx * 3.0, -dy * 3.0, 1.0).normalize();
                    let lit = normal.dot(DVec3::new(-0.5, 0.5, 0.7).normalize()).max(0.0);
                    let sea = if at(i, j) < 0.0 { 0.45 } else { 1.0 };
                    bytes.push((lit * sea * 255.0) as u8);
                }
            }
            slopes.sort_by(f64::total_cmp);
            let share = |f: f64| {
                slopes
                    .get((slopes.len() as f64 * f) as usize)
                    .copied()
                    .unwrap_or(0.0)
            };
            let mut file = format!("P5 {SIDE} {SIDE} 255\n").into_bytes();
            file.extend(bytes);
            let to = std::env::temp_dir().join(format!("shade_{}.pgm", w[4]));
            std::fs::write(to, file).expect("written");
            println!(
                "{}: {:.0} km across, heights {low:.0} to {high:.0} m; slope on land: half under {:.1} degrees, nine tenths under {:.1}, steepest {:.0}",
                w[4],
                step * SIDE as f64 / 1000.0,
                share(0.5),
                share(0.9),
                share(0.999)
            );
        }
    }

    /// Evenly spread directions.
    fn directions(n: u32) -> impl Iterator<Item = DVec3> {
        (0..n).map(move |i| {
            let y = 1.0 - (2.0 * f64::from(i) + 1.0) / f64::from(n);
            let r = (1.0 - y * y).sqrt();
            let a = f64::from(i) * 2.399_963_229_728_653;
            DVec3::new(r * libm::cos(a), y, r * libm::sin(a))
        })
    }

    /// The owner, before a field of spikes a metre high: "completely fucked up
    /// geology by this cave". Bumps in the ground had got into the broad lie
    /// of the land, and with it into where its cliffs stand.
    #[test]
    fn no_field_is_full_of_teeth() {
        let planet = earth();
        for at in [
            DVec3::new(-0.58895, -0.50045, -0.63458),
            DVec3::new(0.13757, -0.69168, 0.70898),
            DVec3::new(-0.58893, -0.50049, -0.63456),
            DVec3::new(-0.83258, -0.21654, -0.50983),
            DVec3::new(-0.96517, -0.21663, 0.14670),
        ] {
            let at = at.normalize();
            let aside = at.any_orthonormal_vector();
            let along = at.cross(aside);
            let height = |x: f64, y: f64| {
                let d = (at + (aside * x + along * y) / planet.radius).normalize();
                planet.unwatered(d, 0.6).value
            };
            // From point to point, as far apart as those of the finest ground.
            let mut bends: Vec<f64> = (0..400)
                .map(|k| {
                    (
                        f64::from(k % 20) * 4.0 - 40.0,
                        f64::from(k / 20) * 4.0 - 40.0,
                    )
                })
                .map(|(x, y)| (height(x - 0.6, y) + height(x + 0.6, y) - 2.0 * height(x, y)).abs())
                .collect();
            bends.sort_by(f64::total_cmp);
            let tenth = bends[bends.len() * 9 / 10];
            assert!(
                tenth < 0.20,
                "{at}: one point in ten stands off by {tenth:.2} m"
            );
        }
    }

    #[test]
    fn worlds_have_land_sea_and_mountains() {
        let mut shares = Vec::new();
        for seed in 0..6 {
            let planet = Planet::new(seed, 6_371_000.0, 0.0, crate::gravity::EARTH);
            let h: Vec<f64> = directions(4000)
                .map(|d| planet.height(d, 20_000.0).value)
                .collect();
            let land = h.iter().filter(|h| **h > 0.0).count() as f64 / h.len() as f64;
            let (low, high) = h
                .iter()
                .fold((0.0f64, 0.0f64), |(a, b), h| (a.min(*h), b.max(*h)));
            println!(
                "seed {seed}: land {:.0}%, {low:.0} m to {high:.0} m",
                land * 100.0
            );
            assert!((-11_000.0..-3500.0).contains(&low) && (2500.0..11_000.0).contains(&high));
            // The drawing code relies on this limit to decide what the horizon hides.
            assert!(high < planet.highest_ground() && planet.highest_ground() == 12_000.0);
            shares.push(land);
        }
        assert!(
            shares.iter().all(|s| (0.10..0.60).contains(s)),
            "{shares:?}"
        );
    }

    #[test]
    fn a_higher_sea_leaves_less_land() {
        let made = earth();
        let land = |sea: f64| {
            let planet = made.with_sea(sea);
            let above = directions(6000)
                .filter(|d| planet.height(*d, 20_000.0).value > 0.0)
                .count();
            above as f64 / 6000.0
        };
        let (low, as_made, high) = (land(-200.0), land(0.0), land(200.0));
        println!(
            "land: {:.1}% with the sea 200 m lower, {:.1}% as made, {:.1}% with it 200 m higher",
            low * 100.0,
            as_made * 100.0,
            high * 100.0
        );
        assert!(low > as_made + 0.01 && as_made > high + 0.01);
        // Every height is counted from the sea as it stands.
        let d = DVec3::new(0.3, 0.8, 0.5).normalize();
        let at = |sea: f64| made.with_sea(sea).height(d, 100.0);
        // (But for a little: higher over the sea is cooler, and rain and frost
        // wear cool land otherwise.)
        let off = at(150.0).value - (at(0.0).value - 150.0);
        assert!(off.abs() < 6.0, "{off}");
    }

    #[test]
    fn slope_matches_measured_change() {
        let planet = earth();
        let mut stepped = 0;
        for d in directions(300) {
            let h = planet.height(d, 1000.0);
            // Along the ground, which is all that anyone asks.
            let a = d.any_orthonormal_vector();
            for axis in [a, d.cross(a)] {
                let e = 1e-8;
                let up = planet.height(d + axis * e, 1000.0).value;
                let down = planet.height(d - axis * e, 1000.0).value;
                let measured = (up - down) / (2.0 * e);
                let error = (h.slope.dot(axis) - measured).abs();
                // In a river's valley the slope that is told leaves out how
                // the valley's own width changes along it: a metre or two
                // in a hundred at the most.
                let valley = planet.rivers().is_some_and(|r| r.reach(d, 1000.0));
                // Nor, on sand, how its depth changes over kilometres: a
                // twentieth of a degree.
                let sandy = planet.sands().is_some_and(|s| s.near(d));
                let loose = match () {
                    () if valley => 0.02 * planet.radius,
                    () if sandy => 0.002 * planet.radius,
                    () => 0.0,
                };
                // Where layers of rock step, how the steps' own height changes
                // along them is left out: few places, and little there.
                let long = h.slope.length();
                stepped += usize::from(error >= 1e-3 * long + 50.0 + loose);
                assert!(
                    error < 0.08 * long + 0.006 * planet.radius + loose,
                    "{d}: {} {measured}",
                    h.slope.dot(axis)
                );
            }
        }
        // (Nor how rain's gullies, and gorges and folds, grow and fade across a country.)
        assert!(stepped <= 54, "{stepped} of 600");
    }

    #[test]
    fn far_view_is_a_smoothed_near_view() {
        let planet = earth();
        let mut worst = 0.0f64;
        for d in directions(500) {
            worst =
                worst.max((planet.height(d, 5_000.0).value - planet.height(d, 1.0).value).abs());
        }
        assert!(
            worst < 1500.0,
            "a mountain moved by {worst} m between levels of detail"
        );
    }

    #[test]
    fn a_world_and_its_moon_each_have_a_gate_on_level_dry_ground() {
        use crate::gate::stand::{EASES, FLOOR, Gates, On};
        // A world of its own: others' tests dig craters in the shared one.
        let world = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let moon = Planet::moon(
            1,
            MoonLand {
                salt: 277,
                radius: 1_200_000.0,
            },
            1.6,
        );
        for (body, sea) in [(&world, true), (&moon, false)] {
            let site = *body.gate();
            // The same asked again, and of a copy of the world.
            assert_eq!(site, *body.clone().gate());
            if sea {
                assert!(site.floor >= 40.0, "{}", site.floor);
            }
            // The floor is level in the world's own ground, at every
            // fineness, and one can stand on it.
            let east = DVec3::Y.cross(site.up).normalize();
            let north = site.up.cross(east);
            for way in [north, east, -north, -east] {
                for metres in [0.0, 3.0, FLOOR - 0.5] {
                    let at = (site.up + way * (metres / body.radius)).normalize();
                    for spacing in [0.5, 8.0, 200.0] {
                        assert_eq!(body.ground(at, spacing).value, site.floor);
                    }
                }
                // And the ground beyond meets it without a cliff.
                let edge = (site.up + way * ((FLOOR + EASES) / body.radius)).normalize();
                let step = (body.ground(edge, 1.0).value - site.floor).abs();
                assert!(step < 12.0, "{step} m at the floor's far edge");
            }
            assert!(body.young_rock(site.up).is_none());
            // Asked at another time, the place is the same.
            let later = body.clone();
            later.set_years(5_000.0);
            assert_eq!(site, *later.gate());
        }
        let gates = Gates::of(*world.gate(), 2, *moon.gate());
        let here = gates.on(On::World).expect("the world's");
        assert_eq!(gates.beyond(here).map(|there| there.on), Some(On::Moon(2)));
    }
}
