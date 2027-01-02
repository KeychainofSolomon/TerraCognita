//! Erosion: the one system that everything which wears the ground answers to.
//!
//! Rivers, rain, creeping soil, falling trees, wind, frost and the sea each
//! have their own way of shaping the land, and the code that draws those
//! shapes stands where it belongs (`rivers.rs`, `sands.rs`, `hewn.rs`,
//! `rock.rs`). But **how hard each works at a place** is decided here and
//! nowhere else, from the same few facts ([`Here`]): rain, warmth, how hard
//! the rock is, and how much plants hold the soil. A new way of wearing gets
//! its law here, its name in [`Agent`], and calls [`note`] with the metres it
//! took or laid.
//!
//! ## The laws, and what they do to the land (`docs/research/erosion.md`)
//!
//! - **Rain takes most where it is half dry.** With no rain nothing runs; with
//!   much of it plants hold the soil. Most is lost at 250 to 350 mm a year
//!   (Langbein and Schumm, 1958). So half-dry land is cut up deepest and
//!   closest, and a wood wears slowly.
//! - **How far apart valleys lie** is a contest (Perron, Kirchner and Dietrich,
//!   2009): creep fills and rounds, running water cuts. Where creep is strong
//!   (green, damp) valleys lie wide apart between rounded backs; where the
//!   ground is bare, gullies crowd together between sharp ones.
//! - **Hard rock** is cut slowly, and stands steep over what is cut.
//! - **Wind** takes only what is dry, bare and loose. What it takes it lays
//!   down elsewhere: dunes in deserts (`sands.rs`), a ridge of dunes behind
//!   a flat beach where plants catch the sand, and dust on cold dry plains,
//!   which gullies then cut into with steep sides.
//! - **A tree that falls** leaves a pit and a mound: where trees grow.
//!
//! ## The account
//!
//! While someone listens ([`told`]) every agent notes what it did at that very
//! point as the ground is made. What was there before, and all that was noted,
//! add up to the ground: a test holds that. The monitor in the panel shows it.
//!
//! Left out: the side valleys are a pattern, not courses followed drop by
//! drop, though creeks do follow them (`creeks.rs`); what rain takes is not
//! laid down again anywhere; ash is only cut by rain, not blown on.

use crate::field::Field;
use crate::noise::{Layers, gradient};
use crate::seed::{Subsystem, derive};
use crate::terrain::Planet;
use glam::DVec3;
use std::cell::{Cell, RefCell};

// ---- Who works.

/// What wears the ground or lays something on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Agent {
    Rain,
    Creep,
    Trees,
    Rivers,
    /// Layers of rock standing out as the soft ones between them wear.
    Layers,
    Wind,
    /// The sea and its wind: dunes behind the beach.
    Shore,
    /// What fell from the sky, and slides.
    Falls,
}

impl Agent {
    pub const ALL: [Self; 8] = [
        Self::Rain,
        Self::Creep,
        Self::Trees,
        Self::Rivers,
        Self::Layers,
        Self::Wind,
        Self::Shore,
        Self::Falls,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Rain => "Rain running off",
            Self::Creep => "Soil creeping",
            Self::Trees => "Fallen trees",
            Self::Rivers => "Rivers and creeks",
            Self::Layers => "Layers of rock wearing",
            Self::Wind => "Wind",
            Self::Shore => "Shore dunes",
            Self::Falls => "Craters and slides",
        }
    }
}

// ---- The facts.

/// What decides how hard each agent works at a place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Here {
    /// From 0, none, to 1, the wettest. Some 0.17 is 300 mm a year.
    pub rain: f64,
    /// Degrees, over the year.
    pub warmth: f64,
    /// From 0, clay, to 1.
    pub hard: f64,
    /// How much of the ground plants hold, from 0 to 1, and how much of it
    /// is under trees.
    pub plants: f64,
    pub trees: f64,
}

impl Here {
    /// What follows from the weather alone; rock of middling hardness.
    pub fn under(rain: f64, warmth: f64) -> Self {
        Self {
            rain,
            warmth,
            hard: 0.5,
            plants: ease(0.10, 0.46, rain) * ease(-11.0, 1.0, warmth),
            trees: ease(0.40, 0.58, rain) * ease(-6.0, 0.0, warmth),
        }
    }
}

fn ease(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ---- The laws.

/// How much rain takes from open ground, against a usual wood (1): rises with
/// what runs off, falls with what plants hold.
pub fn rain_takes(here: &Here) -> f64 {
    let runs = here.rain / (here.rain + 0.13);
    let held = 1.0 - 0.72 * here.plants;
    2.9 * runs * held
}

/// How strongly soil creeps: roots, worms and frost move it where it is
/// damp; it hardly moves where it is dry, and least on hard rock.
pub fn creeps(here: &Here) -> f64 {
    let stirred = 0.25 + 0.75 * here.plants;
    // Frost that comes and goes heaves the ground.
    let heaved = libm::exp(-((here.warmth - 0.5) / 5.0).powi(2));
    (stirred + 0.7 * heaved * ease(0.10, 0.35, here.rain)) * (1.25 - 0.8 * here.hard)
}

/// How closely gullies crowd, against the great dales: water against creep.
pub fn gullies(here: &Here) -> f64 {
    let cut = rain_takes(here) * (1.3 - 0.6 * here.hard);
    (cut / (cut + 1.3 * creeps(here))).clamp(0.0, 1.0)
}

/// How dry and loose bare ground lies, for the wind to take: from 0 to 1.
pub fn loose_and_dry(rain: f64) -> f64 {
    1.0 - ease(0.11, 0.25, rain)
}

/// How much sand flies against a rock's foot, by the rain.
pub fn sand_flies(rain: f64) -> f64 {
    (1.0 - rain / 0.35).clamp(0.0, 1.0)
}

/// Metres that the foot of rock standing in earth has been eaten in, after
/// ages: by the damp that soil holds against it, everywhere but in frozen
/// ground, and by sand on the wind where it is dry (`wind` in m/s). The damp
/// does the most of it even in dry country (`docs/research/crags.md`).
pub fn at_the_foot(rain: f64, warmth: f64, wind: f64, hard: f64) -> f64 {
    let soft = libm::exp(-2.0 * (hard - 0.6)).clamp(0.4, 2.0);
    let damp = (0.10 + 0.22 * rain) * ease(-8.0, 6.0, warmth);
    let sand = 0.30 * sand_flies(rain) * (wind / 8.0) * (wind / 8.0);
    (soft * (damp + sand)).min(0.6)
}

/// What rain takes from the top of a rock, and by way of the water that
/// seeps out over a tight bed.
pub fn rain_on_rock(rain: f64) -> f64 {
    0.10 * rain
}
pub fn seeps(rain: f64) -> f64 {
    0.35 * (0.4 + rain)
}

/// How far the cracks in a wall of rock have opened, from 0 to 1: by the
/// water that runs down them, by frost that splits them (`frost::splits`),
/// and the sooner the softer the rock.
pub fn opens(rain: f64, frost: f64, hard: f64) -> f64 {
    ((0.12 + 0.55 * rain.min(1.0) + 0.55 * frost) * (1.45 - 0.9 * hard)).clamp(0.0, 1.0)
}

/// How steep a valley's sides stand in rock so hard, as rise over run: clay
/// slumps back to some ten degrees, the hardest stands at forty.
pub fn side_of(hard: f64) -> f64 {
    0.17 + 0.70 * hard * hard
}

/// How easily running water cuts a rock, against one of middling hardness:
/// the softest some ten times as easily, the hardest a tenth.
pub fn cuts(hard: f64) -> f64 {
    libm::pow(10.0, (0.5 - hard) * 2.0)
}

/// Metres in a metre: the least that a gully falls on its way to its river.
pub const RUNS_DOWN: f64 = 0.007;

/// How far rain that has sunk into lime eats a cave out, against a middling
/// one: by how much of it comes, how soft the rock is, and how long it lasted
/// (1 for the most part).
pub fn eaten_by_seeping(rain: f64, hard: f64, lasted: f64) -> f64 {
    let soft = libm::exp(-1.6 * (hard - 0.6)).clamp(0.5, 1.7);
    (0.45 + 0.9 * rain) * soft * lasted
}

// ---- Under the ground.

/// Metres a year that lime goes back at most where hungry water runs along it,
/// in water of ten degrees: a fiftieth of a millimetre is measured over long
/// times (caves of the Sierra Nevada, 2016), and ten to a thousand times that
/// at the height of a flood (Palmer, 1991).
const EATS: f64 = 2.0e-5;

/// How hungry water is by its warmth, against ten degrees: cold water holds
/// more of the gas that makes it sour, some twice as much at 0 as at 25.
/// Frozen it eats nothing.
pub fn hungry(warmth: f64) -> f64 {
    ease(-4.0, 1.0, warmth) * libm::exp(-0.029 * (warmth.max(0.0) - 10.0))
}

/// Metres high of the greatest stone that running water still moves, where it
/// is so deep and falls so many metres in each metre of its way.
///
/// The push of the water along its bed has to be about a twentieth of what a
/// stone weighs under water for each metre of its breadth (Shields, 1936).
/// The pull is in both and falls out: a river on the moon would move stones
/// as large.
pub fn carries(deep: f64, slope: f64) -> f64 {
    const HEAVIER: f64 = 1.65;
    const SHIELDS: f64 = 0.045;
    (deep.max(0.0) * slope.max(0.0)) / (SHIELDS * HEAVIER)
}

/// How many times as fast rock goes that is so much harder (or, below nought,
/// softer) than another. By this passages are wide or narrow, and by the same
/// the beds in one wall stand out or lie back.
pub fn yields(harder: f64) -> f64 {
    libm::exp(-1.6 * harder)
}

/// What of a dead volcano is being worn: from the softest to the hardest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// Cinders and lava in loose layers.
    Cone,
    /// All of it that stands over the sea, with waves at its foot.
    Island,
    /// The melt that froze in its throat and its cracks.
    Plug,
    /// Granite and the ring of melt round its chamber, deep down at first.
    Ring,
}

/// The share of it that is left so many million years after the fire went
/// out. Cones lose half their height in some four million years and high
/// islands in the trades in three; plugs stand for tens of millions, and
/// rings of granite for more than a hundred (`docs/research/how-plates-move.md`).
pub fn outlasts(million_years: f64, what: Stands) -> f64 {
    let lasts = match what {
        Stands::Cone => 6.0,
        Stands::Island => 4.2,
        Stands::Plug => 34.0,
        Stands::Ring => 95.0,
    };
    libm::exp(-million_years.max(0.0) / lasts)
}

/// How high a hill lies, in metres, that so many cubic metres of roof have
/// made when they came down. Broken, rock takes two fifths more room; and it
/// lies no steeper than at rest. `carried`: the share that running water has
/// taken away since.
pub fn hill_of(fallen: f64, carried: f64) -> f64 {
    let there = 1.4 * fallen.max(0.0) * (1.0 - carried);
    // A cone as wide as its slope of rest makes it.
    libm::cbrt(3.0 * there * crate::rock::REST.powi(2) / std::f64::consts::PI)
}

/// Half as wide, in metres, as running water keeps and eats its way through
/// rock. It has to pass at its floods, so its speed counts, and by that the
/// slope and the pull; from there on it eats its walls back, year by year.
/// What is no lime it can only grind: `lime` from 0 to 1.
pub fn water_opens(
    flow: f64,
    slope: f64,
    warmth: f64,
    hard: f64,
    lime: f64,
    years: f64,
    pull: crate::gravity::Pull,
) -> f64 {
    // A flood carries some twenty times what runs on most days.
    let flood = 20.0 * flow.max(1.0e-4);
    // Depth and speed settle each other: a few rounds do.
    let mut deep = 0.5f64;
    for _ in 0..6 {
        let fast = pull.rushes(deep, slope.clamp(0.002, 1.0)).max(0.05);
        deep = (flood / fast).sqrt().clamp(0.05, 30.0);
    }
    let soft = yields(hard - 0.6).clamp(0.5, 1.7);
    let eaten = EATS * hungry(warmth) * soft * (0.18 + 0.82 * lime) * years;
    // (More water brings more hunger, until the rock can give no more.)
    0.5 * deep + eaten * (flow / (flow + 0.01)).clamp(0.0, 1.0)
}

/// Metres that the air eats a cave wider: warm damp air is drawn in, sweats
/// on the cool rock, and the dew is hungry. The harder it draws and the more
/// the warmth outside swings, the more; near the mouth most, and at the roof.
/// Up to a millionth of a metre a year where both are great (Dreybrodt and
/// others, 2005).
pub fn air_opens(draws: f64, swings: f64, way: f64, years: f64) -> f64 {
    let far = 20.0 + 25.0 * draws.max(0.0);
    let most = 1.0e-6 * (draws / 3.0).clamp(0.0, 2.0) * (swings / 14.0).clamp(0.0, 2.0);
    most * libm::exp(-way.max(0.0) / far) * years
}

/// How thickly the wind lays dust there: on cold dry plains.
pub fn dust_lies(here: &Here) -> f64 {
    ease(-12.0, -5.0, here.warmth)
        * (1.0 - ease(4.0, 10.0, here.warmth))
        * ease(0.12, 0.22, here.rain)
        * (1.0 - ease(0.36, 0.50, here.rain))
}

// ---- The account.

/// What each agent did at a point, in metres: less than nothing was taken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Account {
    /// The ground that the plates, the mountains and lava built.
    pub before: f64,
    by: [f64; Agent::ALL.len()],
}

impl Account {
    const EMPTY: Self = Self {
        before: f64::NAN,
        by: [f64::NAN; Agent::ALL.len()],
    };
    pub fn of(&self, agent: Agent) -> f64 {
        let metres = self.by[agent as usize];
        if metres.is_nan() { 0.0 } else { metres }
    }
    /// All of them together.
    pub fn sum(&self) -> f64 {
        Agent::ALL.iter().map(|a| self.of(*a)).sum()
    }
    /// Who did most.
    pub fn most(&self) -> Option<Agent> {
        Agent::ALL
            .into_iter()
            .max_by(|a, b| self.of(*a).abs().total_cmp(&self.of(*b).abs()))
            .filter(|a| self.of(*a).abs() > 0.02)
    }
}

thread_local! {
    static LISTENS: Cell<bool> = const { Cell::new(false) };
    static DEEP: Cell<u32> = const { Cell::new(0) };
    static ACCOUNT: Cell<Account> = const { Cell::new(Account::EMPTY) };
}

/// Whether anyone listens, on this thread, to the ground that is being made
/// now. Asked at every point of ground: costs next to nothing.
#[inline]
pub(crate) fn listens() -> bool {
    LISTENS.with(Cell::get) && DEEP.with(Cell::get) <= 1
}

/// Held while a point of ground is made. To make one others are asked for now
/// and then (a creek looks for the lowest way): what is done there is not
/// done here, and is not to be noted.
pub(crate) struct Making;

#[inline]
pub(crate) fn making() -> Option<Making> {
    LISTENS.with(Cell::get).then(|| {
        DEEP.with(|d| d.set(d.get() + 1));
        Making
    })
}

impl Drop for Making {
    fn drop(&mut self) {
        DEEP.with(|d| d.set(d.get() - 1));
    }
}

/// An agent says what it did here, in metres. Only the first word of each
/// counts: the ground under blown sand is made again, coarser, after it.
#[inline]
pub(crate) fn note(agent: Agent, metres: f64) {
    if listens() {
        ACCOUNT.with(|a| {
            let mut own = a.get();
            if own.by[agent as usize].is_nan() {
                own.by[agent as usize] = metres;
                a.set(own);
            }
        });
    }
}

/// What an agent did over the finished ground, added to what it said before.
#[inline]
pub(crate) fn also(agent: Agent, metres: f64) {
    if listens() {
        ACCOUNT.with(|a| {
            let mut own = a.get();
            own.by[agent as usize] = own.of(agent) + metres;
            a.set(own);
        });
    }
}

/// The ground before any of them.
#[inline]
pub(crate) fn note_before(metres: f64) {
    if listens() {
        ACCOUNT.with(|a| {
            let mut own = a.get();
            if own.before.is_nan() {
                own.before = metres;
                a.set(own);
            }
        });
    }
}

/// Everything there is to say of a place.
#[derive(Clone, Copy, Debug)]
pub struct Told {
    pub height: f64,
    /// Rise over run.
    pub slope: f64,
    pub here: Here,
    pub account: Account,
}

/// Makes the ground at one point and tells who did what there, for points so
/// many metres apart.
pub fn told(planet: &Planet, direction: DVec3, spacing: f64) -> Told {
    // (Its place is chosen the first time it is asked for, by looking about.)
    planet.gate();
    ACCOUNT.with(|a| a.set(Account::EMPTY));
    LISTENS.with(|l| l.set(true));
    let ground = planet.height(direction, spacing);
    LISTENS.with(|l| l.set(false));
    let mut account = ACCOUNT.with(Cell::get);
    if account.before.is_nan() {
        account.before = ground.value;
    }
    Told {
        height: ground.value,
        slope: ground.slope.length() / planet.radius,
        here: planet.erosion_here(direction, ground.value),
        account,
    }
}

// ---- The weather, for every point of ground.

/// To the width of a cell in which rain and warmth are taken to run straight
/// from corner to corner: some 25 km on a world like Earth.
const CELLS: f64 = 256.0;

type Corners = ([i32; 3], u64, [(f32, f32); 8]);

thread_local! {
    static SKY: RefCell<[Option<Corners>; 4]> = const { RefCell::new([None; 4]) };
}

/// Rain, and warmth at the sea's level.
fn sky(direction: DVec3, pull: crate::gravity::Pull) -> (f64, f64) {
    let p = direction * CELLS;
    let home = p.floor();
    let key = home.as_ivec3().to_array();
    let world = pull.get().to_bits();
    let corners = SKY.with(|sky| {
        let mut sky = sky.borrow_mut();
        if let Some(k) = sky
            .iter()
            .position(|c| c.is_some_and(|c| c.0 == key && c.1 == world))
        {
            sky[..=k].rotate_right(1);
        } else {
            let made = std::array::from_fn(|c| {
                let corner =
                    home + DVec3::new((c & 1) as f64, (c >> 1 & 1) as f64, (c >> 2) as f64);
                let c = crate::biome::climate(corner.normalize().as_vec3(), 0.0, pull);
                (c.rain, c.warmth)
            });
            sky.rotate_right(1);
            sky[0] = Some((key, world, made));
        }
        sky[0].map_or([(0.0, 0.0); 8], |c| c.2)
    });
    let f = p - home;
    let (mut rain, mut warmth) = (0.0, 0.0);
    for (c, own) in corners.iter().enumerate() {
        let o = DVec3::new((c & 1) as f64, (c >> 1 & 1) as f64, (c >> 2) as f64);
        let w = (DVec3::ONE - f) * (DVec3::ONE - o) + f * o;
        let w = w.x * w.y * w.z;
        rain += w * f64::from(own.0);
        warmth += w * f64::from(own.1);
    }
    (rain, warmth)
}

/// How hard the country's rock is, broadly: its old floor, its basalt, and
/// how it differs from place to place. (The beds of a cliff each have their
/// own: `rock.rs`.)
fn hardness(seed: u64, radius: f64, direction: DVec3, crystalline: Field, basalt: Field) -> Field {
    let often = radius / 31_000.0;
    let mut beds = gradient(direction * often, derive(seed, Subsystem::Wash, 900));
    beds.slope *= often;
    (crystalline * 0.30 + basalt * 0.25 + beds * 0.55 + 0.42).smoothstep(0.10, 0.90)
}

impl Planet {
    fn sky_over(&self, direction: DVec3) -> (f64, f64) {
        match self.atlas() {
            Some(atlas) => atlas.sky(direction),
            None => sky(direction, self.pull()),
        }
    }

    /// The facts that erosion goes by at a place so many metres over the sea.
    pub fn erosion_here(&self, direction: DVec3, height: f64) -> Here {
        let (rain, warmth) = self.sky_over(direction);
        let mut here = Here::under(rain, warmth - height.max(0.0) * self.pull().cools());
        if let Some((crystalline, basalt)) = self.old_floor(direction) {
            here.hard = hardness(self.seed, self.radius, direction, crystalline, basalt).value;
        }
        here
    }
}

// ---- What wears the land between the rivers.

/// How the land stands that is to be worn.
pub(crate) struct Land {
    /// Metres over the sea, before this.
    pub over: Field,
    /// The same without all that is smaller than some hundreds of metres.
    pub lie: Field,
    /// How broken the country is, from 0 for plains to 1, and how much of a
    /// mountain belt.
    pub rough: Field,
    pub belt: Field,
    /// How much of the old hard floor shows, and of the sea floor's basalt.
    pub crystalline: Field,
    pub basalt: Field,
    /// Metres that a volcano has piled up there.
    pub cone: Field,
    /// How high it lies at large, without hills.
    pub level: Field,
    /// The shapes that hills and rolling ground are made by: each as its broad
    /// lie has it, and as it is.
    pub hills: (Field, Field),
    pub rolling: (Field, Field),
    /// From 0 to 1: how much of it lies in folds, and under sheets of lava.
    pub folded: Field,
    pub traps: Field,
    /// From 1 where mountains rise now to 0 where they rose long ago.
    pub youth: f64,
    /// Rain, and warmth at the sea's level.
    pub sky: (f64, f64),
}

/// Country between plain and range: high land that rivers have cut into since it
/// rose, scarps where a hard layer ends, and lone hills left on the oldest rock.
/// Most of what stands on a horizon is of this kind. A third of the Earth's land
/// has 300 m and more between its lowest and its highest place within 6 km
/// (Hammond's measure); without this ours had an eighth.
///
/// It asks for no noise of its own, but reads the shapes of the hills another
/// way; and what it does goes by the same facts as all wear.
struct Upland {
    /// Metres from the tops to the valleys' floors: never lower than the land
    /// is high. More where much rain falls and the rock is hard enough to stand;
    /// soft rock has worn down to low hills. On plains some forty metres.
    cut: Field,
    /// How hard the rock is: its valleys have steep sides and level tops.
    hard: Field,
    /// How much more of the land is valley where it rains much.
    many: f64,
    scarp: Field,
    lone: Field,
    /// Metres from the crests of a range down into its gorges. A range that
    /// rises is cut as fast as it rises, and its rivers lie deep; one that rose
    /// long ago is worn from above, and its valleys fill.
    gorges: Field,
}

impl Upland {
    fn of(land: &Land, here: &Here, hard: Field, pull: crate::gravity::Pull, radius: f64) -> Self {
        let takes = rain_takes(here);
        // (Rock that was folded wears to ridges, not to tables.)
        let free = (land.belt.smoothstep(0.05, 0.35) * -1.0 + 1.0) * (land.folded * -0.9 + 1.0);
        // (Two fifths of all land stay plains.)
        // (Wherever the land falls away for miles, water has cut into it, and a
        // little into all high land. How that slope itself changes is not in the
        // slope of what comes out: it does so over tens of kilometres.)
        let falls = land.level.slope.length() / radius;
        let falls = ease(0.016, 0.055, falls);
        let hilly = land.rough.smoothstep(0.55, 1.0);
        let more = land.level.smoothstep(300.0, 1100.0) * 0.25 + 0.75 * falls;
        let hilly = hilly + (hilly * -1.0 + 1.0) * more;
        let hilly = hilly + (hilly * -1.0 + 1.0) * land.traps * 0.8;
        let deep = land.level.smoothstep(60.0, 800.0) + land.level.smoothstep(30.0, 300.0) * falls;
        let deep = deep.at_most(1.0);
        let old = land.crystalline;
        let layered = (old * -1.0 + 1.0) * (land.basalt * -1.0 + 1.0);
        // A wall gives way under its own weight: where less pulls, it stands
        // higher.
        let stands = (1.0 / pull.against_earth()).clamp(0.4, 2.5);
        let deep = deep * hilly * (hard * 0.75 + 0.4);
        let low = land.level.smoothstep(12.0, 140.0) * (land.rough * 0.9 + 0.1) * 30.0;
        Self {
            cut: (deep * ((330.0 + 260.0 * takes) * stands) + low) * free * (old * -0.4 + 1.0),
            hard,
            many: 0.16 * (takes - 0.5),
            scarp: land.level.smoothstep(30.0, 260.0)
                * free
                * layered
                * (hilly * 0.6 + 0.4)
                * (hard * 0.8 + 0.4)
                * (150.0 * stands),
            lone: land.level.smoothstep(20.0, 160.0) * free * old * (560.0 * stands),
            gorges: land.belt.smoothstep(0.08, 0.45)
                * land.level.smoothstep(150.0, 1600.0)
                * ((560.0 + 640.0 * takes) * stands * (0.30 + 0.70 * land.youth)),
        }
    }

    /// Metres that it adds, and how many of those stand there for being hard:
    /// the rest was taken away.
    fn stands(&self, hills: Field, rolling: Field) -> (Field, f64) {
        let at = rolling + -self.many;
        let (round, steep) = (at.smoothstep(-0.38, 0.30), at.smoothstep(-0.20, 0.08));
        let valley = (round + (steep + round * -1.0) * self.hard) * -1.0 + 1.0;
        // A scarp: steep on the one side, and a long gentle back.
        let edge = hills + rolling * 0.16;
        let scarp = edge.smoothstep(-0.02, 0.03) + edge.smoothstep(0.0, 0.55) * -1.0;
        // Lone hills, in flocks.
        let lone = rolling.smoothstep(0.24, 0.66) * hills.smoothstep(-0.05, 0.25);
        // (As much is put on top as is taken out below: the land keeps its
        // mean height.)
        let tops = self.cut * 0.42 + self.scarp * scarp + self.lone * lone;
        // Gorges join where they meet, as rivers do.
        let gorge = (rolling.round_ridge(1.5) * -1.0 + 0.60) * self.gorges;
        let tops = tops + self.gorges * 0.60;
        (
            tops + (gorge + self.gorges * -0.60) + self.cut * valley * -1.0,
            tops.value,
        )
    }
}

/// Metres from ridge to ridge of the widest dales, and of the widest gullies.
const DALES: f64 = 1100.0;
const GULLIES: f64 = 260.0;
const CREEP: f64 = 78.0;
const THROW: f64 = 8.5;
/// The share of a dale's depth that a point of land stands over its floor,
/// taken over all land.
const MEAN: f64 = 0.55;

impl Planet {
    /// Metres to add to the ground for what rain, creep, trees, dust and the
    /// shore do: to its broad lie, and to itself, for points `spacing` radii
    /// apart.
    ///
    /// Nothing comes to lie lower than the land did before, or lakes and
    /// rivers, which were laid on that, would stand over their banks: ridges
    /// are left standing instead of dales dug. (The account tells the dales
    /// as taken, from the ridges down.)
    pub(crate) fn worn_between_rivers(
        &self,
        direction: DVec3,
        spacing: f64,
        broad: f64,
        land: &Land,
    ) -> (Field, Field, f64) {
        let none = Field::constant(0.0);
        if land.over.value <= 1.0 {
            return (none, none, 0.0);
        }
        let (seed, radius) = (self.seed, self.radius);
        let metres = spacing * radius;
        let (rain, warmth) = land.sky;
        let mut here = Here::under(rain, warmth - land.over.value * self.pull().cools());
        let hard = hardness(seed, radius, direction, land.crystalline, land.basalt);
        here.hard = hard.value;
        let layers = |wide: f64, count: u32, gain: f64| Layers {
            subsystem: Subsystem::Wash,
            frequency: radius / wide,
            count,
            gain,
        };
        // Room to cut: a dale runs down to the sea, so none is deeper than
        // the land is high.
        let room = land.over.smoothstep(4.0, 150.0);

        // Rain: dales, and gullies on their sides.
        let takes = rain_takes(&here);
        let cuts = (land.rough * 36.0 + land.belt * 16.0 + 7.5) * (0.35 + 0.65 * takes);
        let deep = cuts * room;
        // The broad lie of the land asks the broad lie how high it is. Were it
        // to ask the ground, every bump there would tilt it a little, and the
        // cliffs that are read off its slope would jump by metres from one
        // step to the next (`Planet::worn_land`).
        let deep_wide = cuts * land.lie.smoothstep(4.0, 150.0);
        // Hard rock stands steep over what is cut into it, and bare ground
        // has sharp edges; where soil creeps they are round.
        let sharp = 0.55 * (1.0 - here.plants);
        let cut = |k: f64| move |n: Field| n.round_ridge(k) * -1.0 + (1.0 - MEAN);
        let (soft, stiff) = (cut(1.25 + sharp), cut(2.6 + sharp));
        let shape = move |n: Field| soft(n) + (stiff(n) + soft(n) * -1.0) * hard;
        let whole = |l: &Layers| (0..l.count).map(|k| l.gain.powi(k as i32)).sum::<f64>();
        let dales = layers(DALES, 2, 0.5);
        let (wide, own) = dales.sums(seed, direction, spacing, broad, shape, shape);
        let whole_dales = whole(&dales);
        let wide = (wide + MEAN * whole_dales) * deep_wide;
        let mut all = (own + MEAN * whole_dales) * deep;
        let mut ridges = whole_dales * deep.value;

        let dust = dust_lies(&here) * (1.0 - land.rough.value).max(0.0);
        // Loose cinders on a cone are cut up by every shower.
        let cinders = land.cone.smoothstep(30.0, 260.0) * (13.0 * (0.4 + 0.6 * takes));
        let crowd = gullies(&here);
        let small = deep * (0.10 + 0.62 * crowd) + cinders + room * (9.0 * dust);
        let runs = layers(GULLIES, 3, 0.5);
        let whole_runs = whole(&runs);
        let shown = runs.sum(seed ^ 0x6c, direction, spacing, cut(1.5 + 1.2 * crowd));
        let of_gullies = (shown + MEAN * whole_runs) * small;
        all = all + of_gullies;
        ridges += whole_runs * small.value;
        // (What rivers still carry is what the rain takes now, not what went
        // out of the uplands in ages.)
        let taken = (ridges - all.value).max(0.0);
        let upland = Upland::of(land, &here, hard, self.pull(), radius);
        let (high, tops) = upland.stands(land.hills.1, land.rolling.1);
        let wide = wide + upland.stands(land.hills.0, land.rolling.0).0;
        all = all + high;
        ridges += tops;
        note(Agent::Rain, all.value - ridges);

        // Dust: a blanket, thicker here and thinner there.
        if dust > 0.01 {
            let often = radius / 5200.0;
            let mut n = gradient(direction * often, derive(seed, Subsystem::Wash, 901));
            n.slope *= often;
            let blanket = (n * 0.9 + 0.6).at_least(0.0) * room * (16.0 * dust);
            all = all + blanket;
            note(Agent::Wind, blanket.value);
        }

        // (What rain has left standing is no agent's gift: it was there.)
        note_before(land.over.value + ridges);

        if metres < CREEP {
            let creep = layers(CREEP, 3, 0.52);
            let loose = (land.rough * 2.5 + 1.0) * room * (0.35 + 0.9 * creeps(&here));
            let own = creep.sum(seed ^ 0x51, direction, spacing, |n| n) * loose;
            note(Agent::Creep, own.value);
            all = all + own;
        }
        if metres < THROW && here.trees > 0.0 {
            // Most ground is level; pits and mounds stand out of it.
            let lone = |n: Field| Field {
                value: 2.4 * n.value * n.value.abs(),
                slope: n.slope * (4.8 * n.value.abs()),
            };
            let throw = layers(THROW, 2, 0.55);
            let own =
                throw.sum(seed ^ 0x7e, direction, spacing, lone) * (room * (0.85 * here.trees));
            note(Agent::Trees, own.value);
            all = all + own;
        }
        if metres < 60.0 && land.over.value < 12.0 {
            // Behind a flat beach the wind drops the sand it brings where
            // plants catch it, and tears holes where they fail. Whether a
            // beach is flat is asked of the beach and not of each hummock on
            // it: else dunes stand and are gone again every few steps.
            let slope = land.lie.slope.length() / radius;
            let flat = 1.0 - ease(0.018, 0.060, slope);
            let caught = ease(0.08, 0.26, here.rain) * ease(-9.0, -2.0, here.warmth);
            if flat * caught > 0.01 {
                let often = radius / 64.0;
                let mut torn = gradient(direction * often, derive(seed, Subsystem::Wash, 902));
                torn.slope *= often;
                let ridge =
                    land.over.smoothstep(1.6, 4.2) * (land.over.smoothstep(5.0, 11.0) * -1.0 + 1.0);
                let own = ridge * (torn * 1.5 + 0.75).at_least(0.0) * (6.0 * flat * caught);
                note(Agent::Shore, own.value);
                all = all + own;
            }
        }
        (wide, all, taken)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A measure, not a law yet: how far the rain that erosion cuts by (the
    /// belts' alone, `sky`) stands from the rain that all else goes by
    /// (`Planet::climate`: carried in from the sea, shed on ranges, little
    /// behind them). Printed, so that whoever joins the two knows how much
    /// ground will change.
    #[test]
    fn how_far_erosions_rain_is_from_the_climates() {
        let planet = crate::terrain::Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let (mut many, mut sum, mut far, mut drier, mut wetter) = (0, 0.0, 0, 0, 0);
        for k in 0..40_000u32 {
            let y = 1.0 - 2.0 * (f64::from(k) + 0.5) / 40_000.0;
            let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
            let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
            let high = planet.unwatered(to, 2000.0).value;
            if high < 5.0 {
                continue;
            }
            let erosions = sky(to, planet.pull()).0;
            let climates = f64::from(planet.climate(to, high as f32).rain);
            many += 1;
            sum += (erosions - climates).abs();
            far += usize::from((erosions - climates).abs() > 0.15);
            drier += usize::from(climates < erosions - 0.15);
            wetter += usize::from(climates > erosions + 0.15);
        }
        println!(
            "{many} places on land: erosion's rain and the climate's differ by {:.3} in the mean \
             (of 0 to 1); by more than 0.15 at {:.1}% ({:.1}% where the climate is drier, {:.1}% \
             where it is wetter)",
            sum / f64::from(many),
            100.0 * far as f64 / f64::from(many),
            100.0 * drier as f64 / f64::from(many),
            100.0 * wetter as f64 / f64::from(many)
        );
        assert!(many > 5000);
    }

    /// Dunes behind a beach are as wide as they are because the wind made
    /// them: from one step to the next none stands up or is gone.
    #[test]
    fn dunes_of_the_shore_have_no_steps() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let (mut dunes, mut worst) = (0, 0.0f64);
        for n in 0..60_000 {
            let y = 1.0 - (2.0 * f64::from(n) + 1.0) / 60_000.0;
            let (s, c) = (f64::from(n) * 2.399_963_229_728_653).sin_cos();
            let flat = (1.0 - y * y).sqrt();
            let start = DVec3::new(flat * c, y, flat * s);
            if !(1.0..14.0).contains(&planet.height(start, 400.0).value) {
                continue;
            }
            let ahead = start.any_orthonormal_vector();
            let shore = |m: f64| {
                let at = (start + ahead * (m / planet.radius)).normalize();
                told(&planet, at, 0.5).account.of(Agent::Shore)
            };
            let all: Vec<f64> = (0..24).map(|k| shore(f64::from(k))).collect();
            if all.iter().any(|v| *v > 0.5) {
                dunes += 1;
                let step = all.windows(2).map(|w| (w[1] - w[0]).abs());
                worst = step.fold(worst, f64::max);
            }
            if dunes == 12 {
                break;
            }
        }
        println!("{dunes} dunes, at most {worst:.2} m from one metre to the next");
        assert!(dunes >= 6, "only {dunes}");
        assert!(worst < 0.75, "a step of {worst:.2} m");
    }

    #[test]
    fn half_dry_land_loses_most() {
        let takes = |rain: f64| rain_takes(&Here::under(rain, 14.0));
        let most = (0..100)
            .map(|k| f64::from(k) / 100.0)
            .max_by(|a, b| takes(*a).total_cmp(&takes(*b)))
            .unwrap();
        println!(
            "most at {most}: {:.2}; desert {:.2}, wood {:.2}, wettest {:.2}",
            takes(most),
            takes(0.03),
            takes(0.55),
            takes(0.95)
        );
        assert!((0.10..0.28).contains(&most), "{most}");
        assert!(takes(0.02) < 0.5 * takes(most) && takes(0.55) < 0.75 * takes(most));
        // Bare and half dry: gullies crowd. Under a wood they do not.
        let crowd = |rain: f64| gullies(&Here::under(rain, 14.0));
        assert!(
            crowd(0.16) > 1.4 * crowd(0.6),
            "{} {}",
            crowd(0.16),
            crowd(0.6)
        );
    }

    /// The ground before and all that was noted make the ground.
    #[test]
    fn the_account_adds_up() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let mut seen = [0usize; Agent::ALL.len()];
        let (mut land, mut worst) = (0, 0.0f64);
        for k in 0..6000u32 {
            let y = 0.95 - 1.9 * f64::from(k) / 6000.0;
            let (a, r) = (2.399_963 * f64::from(k), (1.0 - y * y).sqrt());
            let d = DVec3::new(r * a.sin(), y, r * a.cos());
            let t = told(&planet, d, 1.0);
            if t.height < 2.0 {
                continue;
            }
            land += 1;
            let off = (t.account.before + t.account.sum() - t.height).abs();
            if off > 1.0e-6 {
                println!("off by {off}: {t:?}");
            }
            worst = worst.max(off);
            for (n, agent) in Agent::ALL.into_iter().enumerate() {
                seen[n] += usize::from(t.account.of(agent).abs() > 0.05);
            }
            // Listening changes nothing.
            assert_eq!(planet.height(d, 1.0).value, t.height);
        }
        println!("off by {worst} m at the most, over {land} places; at work: {seen:?}");
        assert!(worst < 1.0e-6, "{worst}");
        assert!(seen[Agent::Rain as usize] * 10 > land * 9);
        assert!(seen[Agent::Rivers as usize] > 0 && seen[Agent::Wind as usize] > 0);
    }
}
