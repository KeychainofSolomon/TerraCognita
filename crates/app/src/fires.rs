//! Fire that burns, as it is shown.
//!
//! Where a fire is and how far it has got is the world's to say
//! (`tc_worldgen::burns`): its front stands at a share of its rim, by the
//! clock. Here its flames are set up near the eye as bodies, each tongue a
//! solid of few flat faces at a place of its own on the burning ground, for
//! the card to move and colour (`fires.wgsl`): a field of them behind the
//! front, as deep as what stands there burns long (see `sheets`), tall ones
//! beside low ones, bent the way the wind drives the fire.
//! They are set up anew once a second, as the front goes on, by a worker
//! beside the picture: to set them out takes some 20 ms, which is more than
//! a picture may wait.
//!
//! Smoke and ash are the volcano's way (`planet.rs`: `fire_smokes`,
//! `ash_of_fires`); what the fire does to ground and plants is the card's
//! (`planet.wgsl`: `burning_at`).

use glam::DVec3;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_coords::WorldPos;
use tc_render::{Burning, Fall, FallCorner, Gpu, PlanetRenderer, SmallLamp, Spray};
use tc_worldgen::Planet;
use tc_worldgen::burns::{Burn, RAYS};

/// Metres from the eye within which a fire is given its flames.
const SEEN: f64 = 900.0;
/// Seconds between two settings-out. (What moves the flames is the card's;
/// here only where they stand and how tall, which changes slowly.)
const AGAIN: f64 = 1.0;
/// Stretches of front to a fire.
const STRETCHES: usize = 160;
/// Metres from the eye within which the flames light what is about them.
const LIT: f64 = 200.0;

#[derive(Default)]
pub struct Fires {
    hung: Vec<u64>,
    /// What the flames near the eye light, as lamps: one to each knot of
    /// flames close by, and one to a stretch of front farther off, where
    /// the flames on the ground are; each as it shines by night, with the
    /// share of that which it is worth by day. (Steady: whoever takes
    /// them makes them tremble.)
    lamps: Vec<(SmallLamp, f32)>,
    /// The fires that burn near the eye, for the ground behind their fronts.
    burning: Vec<Burning>,
    /// Steam over the fires near the eye on which it rains.
    steams: Vec<(WorldPos, Spray)>,
    /// How damp the fires near the eye are from rain, by name: from 0 to
    /// 1, out.
    damp: std::collections::HashMap<u64, f64>,
    /// What is kept from one setting-out to the next. (Not here while the
    /// worker has it.)
    kept: Option<Kept>,
    /// The worker that sets the flames out, while it is at it.
    working: Option<Receiver<Set>>,
    last: Option<f64>,
}

/// What is kept from one setting-out to the next.
#[derive(Default)]
struct Kept {
    /// The ground's height where flames have stood, by fire and place, so
    /// that it is asked once.
    heights: std::collections::HashMap<(u64, u8, i32, i32), f64>,
    /// The rain that has fallen on each fire since it was first seen, in
    /// millimetres; and, once that was enough to put it out, the share of
    /// its rim at which it stopped.
    rained: std::collections::HashMap<u64, (f64, Option<f64>)>,
    /// When it was last counted, in seconds.
    at: Option<f64>,
}

/// The sky over the fires, as it is told at each setting-out.
pub struct Sky {
    /// Where it rains now: each storm's middle, its reach as an angle and
    /// its strength.
    pub storms: Vec<(DVec3, f64, f64)>,
    /// How hard it rains about the eye because rain was asked for, from 0
    /// to 1.
    pub falls: f64,
    /// Where the sun stood two hours ago.
    pub sun: DVec3,
}

/// One setting-out, as the worker hands it back.
struct Set {
    burning: Vec<Burning>,
    lamps: Vec<(SmallLamp, f32)>,
    flames: Vec<(u64, Fall)>,
    steams: Vec<(WorldPos, Spray)>,
    /// How damp each fire that still burns is.
    damp: Vec<(u64, f64)>,
    kept: Kept,
}

/// Millimetres of rain in an hour where it rains as hard as a storm can.
const HARD_RAIN: f64 = 10.0;

/// Millimetres of rain that put a fire out. `wood`: from 0, open ground, to
/// 1, closed forest. Grass is wet through and out after a few millimetres;
/// a forest's litter and logs take half an inch, which is what those who
/// fight fires count as the rain that ends a season.
pub fn quenches(wood: f64) -> f64 {
    5.0 + 8.0 * wood
}

/// Millimetres of rain in an hour that a fire turns to steam before it
/// wets what is yet to burn. `hot`: how fierce it is now, from 0 to 1.
///
/// Rain does not put flames out by cooling them: hard rain, 10 mm in an
/// hour, takes up some 7 kW to the square metre as it boils away, and what
/// burns gives off hundreds. It ends a fire by wetting what the fire has
/// not reached yet: dead grass and litter burn no more once they hold a
/// quarter to a third of their weight in water, and fine stuff takes that
/// up within minutes. Against that stands the fire's own heat, which dries
/// what lies before it: some kW to the square metre over the ground ahead
/// of a fierce front, which is several millimetres of rain an hour boiled
/// off. So a drizzle on a fierce fire is steam and nothing more, and the
/// weaker a fire gets the less rain it can hold off.
pub fn boils_off(hot: f64) -> f64 {
    0.5 + 6.0 * hot
}

/// Rain falls on a fire for a while, or none does and it dries. `rained`:
/// the millimetres of water that lie in what it has yet to burn, and the
/// share of its rim at which it went out, if it has. `rain`: how hard it
/// rains, from 0 to 1; `passed`: for how many seconds; `hot`: how fierce
/// the fire would be if dry. Tells how damp it is, from 0 to 1, out.
fn rains_on(
    rained: &mut (f64, Option<f64>),
    rain: f64,
    passed: f64,
    wood: f64,
    share: f64,
    hot: f64,
) -> f64 {
    let enough = quenches(wood);
    if rained.1.is_some() {
        return 1.0;
    }
    // (In steps: as it weakens it holds off less.)
    let mut left = passed;
    while left > 0.0 {
        let step = left.min(60.0);
        let now = hot * (1.0 - (rained.0 / enough).min(1.0));
        let gains = rain * HARD_RAIN - boils_off(now);
        rained.0 = (rained.0 + gains * step / 3600.0).max(0.0);
        left -= step;
    }
    if rained.0 >= enough {
        rained.1 = Some(share);
    }
    (rained.0 / enough).min(1.0)
}

/// The steam that stands over a fire on which it rains, where its flames
/// near the eye are: a body of mist of the make of a fall's spray
/// (`mist.wgsl`), which boils up from a line, billows, stands in its own
/// shade and goes with the wind. The owner: "look at our current mist
/// effects", "maybe even reusable?". `rain`: how hard it rains, from 0 to
/// 1; `burn`: the fire as fierce as it is now; `lamps`: its lamps, of which
/// those close by hang where knots of flames are.
///
/// As much as the fire boils off: all of a drizzle on a fierce fire, and of
/// hard rain what the fire can (`boils_off`). White, low and wide, where
/// smoke is grey and tall: steam is droplets, which are gone again within
/// some tens of metres as they mix with the air.
///
/// Its line lies along the flames close by, as they are spread: through
/// their middle, the way they reach farthest. (First it lay along the
/// front; but the field of flames behind the front is what one stands
/// beside, and the steam stood where nobody looked.)
fn steam(
    planet: &Planet,
    burn: &Burn,
    camera: DVec3,
    rain: f64,
    lamps: &[(SmallLamp, f32)],
) -> Option<(WorldPos, Spray)> {
    let boiled = (rain * HARD_RAIN).min(boils_off(burn.hot));
    let much = (boiled / boils_off(1.0)).clamp(0.0, 1.0);
    if much < 0.05 {
        return None;
    }
    let before = burn.before();
    let across = burn.at.cross(before);
    // The knots of flames within a hundred metres or so.
    let knots: Vec<DVec3> = (lamps.iter())
        .filter(|l| l.0.reach <= 60.0 && l.0.at.0.distance(camera) < 120.0)
        .map(|l| l.0.at.0)
        .collect();
    if knots.len() < 3 {
        return None;
    }
    let middle = knots.iter().sum::<DVec3>() / knots.len() as f64;
    // How they are spread, before the wind and across it.
    let (mut uu, mut uv, mut vv) = (0.0, 0.0, 0.0);
    for knot in &knots {
        let (u, v) = ((*knot - middle).dot(before), (*knot - middle).dot(across));
        uu += u * u;
        uv += u * v;
        vv += v * v;
    }
    let n = knots.len() as f64;
    let turn = 0.5 * (2.0 * uv).atan2(uu - vv);
    let along = before * turn.cos() + across * turn.sin();
    let mean = 0.5 * (uu + vv) / n;
    let apart = (0.25 * (uu - vv).powi(2) + uv * uv).sqrt() / n;
    let (long, short) = ((mean + apart).sqrt(), (mean - apart).max(0.0).sqrt());
    let half = (2.0 * long).clamp(15.0, 90.0);
    let up = middle.normalize();
    let place = |k: f64| {
        let to = (middle + along * (k * half)).normalize();
        to * (planet.radius + planet.height(to, 2.0).value.max(0.0))
    };
    let foot = place(0.0);
    let line = [-1.0, -0.33, 0.33, 1.0].map(|k| (place(k) - foot).as_vec3());
    let wide = 8.0 + 8.0 * much + short;
    if std::env::var_os("TC_FIRE_SAY").is_some() {
        eprintln!(
            "steam {much:.2} over {} knots, {:.0} m from the eye, {:.0} m long, {wide:.0} m wide",
            knots.len(),
            foot.distance(camera),
            2.0 * half
        );
    }
    Some((
        WorldPos(foot),
        Spray {
            line,
            // (To every side alike: nothing throws it.)
            away: up.cross(along).normalize_or_zero().as_vec3(),
            wide: wide as f32,
            tall: (12.0 + 40.0 * much) as f32,
            // (Thinner than a fall's spray: the flames are seen through it.)
            thick: (0.03 * much.sqrt()) as f32,
        },
    ))
}

/// How fierce a fire is by the hour, as a share of what it is at its
/// fiercest. `sun`: how high the sun stood two hours ago, as the sine of
/// its height: the air and what burns follow the sun late.
///
/// A fire lies down at night: the air cools and grows damp, dead grass and
/// litter take the damp up within the hour, the wind drops. It picks up
/// through the morning and is fiercest in the afternoon. By night about
/// half: flames half as tall, seldom in the crowns, less smoke.
pub fn by_the_hour(sun: f64) -> f64 {
    let day = ((sun + 0.1) / 0.6).clamp(0.0, 1.0);
    0.5 + 0.5 * day * day * (3.0 - 2.0 * day)
}

/// A fire's name: the same for as long as it burns.
pub fn name(burn: &Burn) -> u64 {
    burn.at.x.to_bits() ^ burn.at.z.to_bits().rotate_left(21)
}

/// How tall the flames on the ground are at the head of a fire, in metres.
/// `wood`: from 0, open ground with grass and herbs, to 1, closed forest.
/// Grass burns fast and low, a man's height or two; brush a little higher.
fn on_the_ground(burn: &Burn, wood: f64) -> f64 {
    0.8 + 2.4 * burn.hot + 0.6 * wood
}

/// Metres up to which the flames on the ground light the branches of a
/// tree: somewhat over their tips, for the heat goes up; and several times
/// as far in a fire as hot as kills the trees it goes through
/// (`Burnt::chars`), which is one that runs from crown to crown where they
/// stand close. (A wet wood never burns hotter than a little over half.)
fn climbs(burn: &Burn, wood: f64) -> f64 {
    let crowns = wood * ((burn.hot - 0.35) / 0.25).clamp(0.0, 1.0);
    on_the_ground(burn, wood) * 1.6 * (1.0 + 3.0 * crowns)
}

/// How tall the flames of a fire are along a way out from where it began:
/// most at its head and low at its back. `trees`: whether the trees there
/// are shown burning each for itself (`torch`); where they are not, far
/// off, the flames stand as tall as the crowns that burn.
fn flames(burn: &Burn, turn: f64, wood: f64, trees: bool) -> f64 {
    let head = 0.5 + 0.5 * turn.cos();
    let crowns = if trees {
        0.0
    } else {
        wood * 15.0 * ((burn.hot - 0.35) / 0.25).clamp(0.0, 1.0)
    };
    (on_the_ground(burn, wood) + crowns) * (0.3 + 0.7 * head * head)
}

/// Metres from a tree's trunk to the edge of its crown at a height, as its
/// kind is grown (`flora::Kind::crown`): a cone on a tree of whorled
/// boughs, widest low; on others a ball, widest at its middle.
fn crown_wide(shape: u16, tall: f64, high: f64) -> f64 {
    use tc_worldgen::flora::{Build, KINDS, VARIANTS};
    let Some(kind) = KINDS.get(usize::from(shape) / VARIANTS) else {
        return 0.12 * tall;
    };
    let (half, deep, middle) = (
        f64::from(kind.crown.0) * tall,
        f64::from(kind.crown.1) * tall,
        f64::from(kind.crown.2) * tall,
    );
    let within = ((high - (middle - deep)) / (2.0 * deep).max(0.5)).clamp(0.0, 1.0);
    let share = if kind.build == Build::Whorled {
        1.0 - 0.8 * within
    } else {
        (1.0 - (2.0 * within - 1.0).powi(2))
            .max(0.0)
            .sqrt()
            .max(0.35)
    };
    (half * share).max(0.4)
}

/// A tree that fire has come to: how far it has got with it. The same rule
/// as the card has for the tree itself (`vs_plant`), by the same lot.
enum Torch {
    /// Fire runs up it: so many metres so far.
    Climbs(f64),
    /// Its crown burns, from where its branches begin: a share of 1 left.
    Burns(f64, f64),
    /// The flames do not reach its branches, or it is burnt out, or the
    /// fire has not caught yet.
    No,
}

fn torch(tall: f32, since: f64, climbs: f64, shape: u16) -> Torch {
    let lot = (tall * 13.7).fract();
    let [begin, ready] = ladder(shape).map(|b| f32::from(b) / 255.0);
    let branches = tall * begin * (0.8 + 0.4 * lot);
    if climbs as f32 * ready <= branches {
        return Torch::No;
    }
    let since = since as f32 - 8.0 * (lot * 5.3).fract();
    let climbed = tall / 2.5;
    let lasts = climbed + 25.0 + 50.0 * (lot * 3.1).fract();
    if since <= 0.0 || since > lasts {
        Torch::No
    } else if since < climbed {
        Torch::Climbs(f64::from(since * 2.5))
    } else {
        Torch::Burns(
            f64::from(branches),
            f64::from(1.0 - (since - climbed) / (lasts - climbed)),
        )
    }
}

/// What fire has to climb by on a kind of tree, as two bytes that go to the
/// card with every such tree (`vs_plant`), so that both go by the same:
/// where its branches begin, as a share of its height (the foot of its
/// crown as the kind is grown: a spruce keeps its boughs almost to the
/// ground, a tall pine has shed them far up); and how readily its crown
/// takes fire (needles on whorls of boughs, full of resin: wholly; leaves,
/// which are moist: not half as much, so that a broadleaf seldom crowns).
pub fn ladder(shape: u16) -> [u8; 2] {
    use tc_worldgen::flora::{Build, KINDS, VARIANTS};
    let Some(kind) = KINDS.get(usize::from(shape) / VARIANTS) else {
        return [64, 255];
    };
    let begin = (kind.crown.2 - kind.crown.1).clamp(0.04, 0.95);
    let ready = if kind.build == Build::Whorled {
        1.0
    } else {
        0.45
    };
    [
        (begin * 255.0).round() as u8,
        (ready * 255.0f32).round() as u8,
    ]
}

/// How much wood stands at a place, from 0 to 1: by the rain and the cold,
/// as the world tells open ground from woodland and forest (`biome::cover`).
fn wood(planet: &Planet, to: DVec3) -> f64 {
    let climate = planet.climate(to, planet.height(to, 30.0).value.max(0.0) as f32);
    if climate.warmth < -7.0 {
        return 0.0;
    }
    f64::from(((climate.rain - 0.36) / 0.22).clamp(0.0, 1.0))
}

impl Fires {
    /// The fires that burn near the eye.
    pub fn burning(&self) -> &[Burning] {
        &self.burning
    }

    /// What the flames near the eye light, as lamps: each as it shines by
    /// night, and the share of that which it is worth beside the sun.
    pub fn lamps(&self) -> &[(SmallLamp, f32)] {
        &self.lamps
    }

    /// The flames nearest to a place, of the fires that burn near the eye:
    /// metres that they stand tall there, metres to them (0 among them),
    /// and how fierce the fire is, from 0 to 1. For the warmth of the place
    /// (`warmth::of_fire`). By the fire's own shape, as the ground under it
    /// is told: its front along 32 ways, and behind it the field of flames,
    /// as deep as its front goes in the time that what stands there burns.
    pub fn nearest_flames(&self, to: DVec3) -> Option<(f64, f64, f64)> {
        let mut nearest: Option<(f64, f64, f64)> = None;
        for fire in &self.burning {
            let at = fire.at.0;
            let up = at.normalize();
            let before = fire.before.as_dvec3();
            let across = up.cross(before);
            let flat = (to - at).reject_from(up);
            let turn = flat
                .dot(across)
                .atan2(flat.dot(before))
                .rem_euclid(std::f64::consts::TAU)
                / std::f64::consts::TAU
                * RAYS as f64;
            let (ray, part) = (turn as usize % RAYS, turn.fract());
            let whole = f64::from(fire.reach[ray]) * (1.0 - part)
                + f64::from(fire.reach[(ray + 1) % RAYS]) * part;
            let behind = whole * f64::from(fire.share) - flat.length();
            let deep = whole / f64::from(fire.seconds.max(1.0)) * f64::from(fire.burns);
            let away = if behind < 0.0 {
                -behind
            } else {
                (behind - deep).max(0.0)
            };
            // (Where trees burn the flames are as tall as they light them.)
            let flames = f64::from(fire.flame.max(fire.climbs / 1.6 - fire.flame));
            if nearest.is_none_or(|n| away / flames < n.1 / n.0) {
                nearest = Some((flames, away, f64::from(fire.hot)));
            }
        }
        nearest
    }

    /// Whether it is time to set the flames out anew. `now`: seconds.
    pub fn due(&self, now: f64) -> bool {
        self.working.is_none() && !self.last.is_some_and(|at| (now - at).abs() < AGAIN)
    }

    pub fn clear(&mut self, renderer: &mut PlanetRenderer) {
        for name in self.hung.drain(..) {
            renderer.remove_fire(name);
        }
        // (What a worker is still at is for a place that is left.)
        self.working = None;
        self.kept = Some(Kept::default());
        self.last = None;
        self.lamps.clear();
        self.burning.clear();
        self.damp.clear();
        self.steams.clear();
    }

    /// Whether nothing is being set out just now.
    pub fn settled(&self) -> bool {
        self.working.is_none()
    }

    /// Steam over the fires near the eye on which it rains.
    pub fn steams(&self) -> &[(WorldPos, Spray)] {
        &self.steams
    }

    /// How much steam hangs in the air at a place from fires on which it
    /// rains, from 0 to 1: all of what rises from the nearest, within a
    /// hundred metres or two of its front, thinning to nothing over a
    /// kilometre. For the mist of the place (the owner: "intensify mist
    /// during rain over a wildfire").
    pub fn steamy(&self, to: DVec3) -> f64 {
        (self.steams.iter())
            .map(|(middle, spray)| {
                let much = f64::from((spray.tall - 12.0) / 40.0).clamp(0.0, 1.0);
                let away = middle.0.distance(to);
                much * (1.0 - ((away - 150.0) / 1000.0).clamp(0.0, 1.0)).powi(2)
            })
            .fold(0.0, f64::max)
    }

    /// How damp rain has made a fire, of those near the eye: from 0, dry,
    /// to 1, out.
    pub fn damp(&self, burn: &Burn) -> f64 {
        self.damp.get(&name(burn)).copied().unwrap_or(0.0)
    }

    /// Takes in what the worker has set out, once it has: every picture.
    pub fn take_in(&mut self, gpu: &Gpu, renderer: &mut PlanetRenderer) {
        let Some(working) = &self.working else {
            return;
        };
        let set = match working.try_recv() {
            Ok(set) => set,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.working = None;
                return;
            }
        };
        self.working = None;
        let began = std::time::Instant::now();
        for name in self.hung.drain(..) {
            renderer.remove_fire(name);
        }
        for (name, flames) in &set.flames {
            renderer.add_fire(gpu, *name, flames);
            self.hung.push(*name);
        }
        self.damp = (set.kept.rained.iter())
            .map(|(name, (_, out))| (*name, if out.is_some() { 1.0 } else { 0.0 }))
            .chain(set.damp.iter().copied())
            .collect();
        if std::env::var_os("TC_FIRE_SAY").is_some() {
            eprintln!("taken in in {:.2} ms", began.elapsed().as_secs_f64() * 1e3);
        }
        self.steams = set.steams;
        (self.lamps, self.burning, self.kept) = (set.lamps, set.burning, Some(set.kept));
    }

    /// Has the flames set out anew, by a worker, if it is time. `trees`:
    /// those that stand close by, each with foot, height, girth and kind.
    pub fn update(
        &mut self,
        planet: &Planet,
        camera: DVec3,
        now: f64,
        trees: Vec<(DVec3, f32, f32, u16)>,
        sky: Sky,
    ) {
        let Sky { storms, falls, sun } = sky;
        if !self.due(now) {
            return;
        }
        self.last = Some(now);
        let mut kept = self.kept.take().unwrap_or_default();
        let (tell, hear) = channel();
        self.working = Some(hear);
        let planet = planet.clone();
        std::thread::spawn(move || {
            let began = std::time::Instant::now();
            let says = std::env::var_os("TC_FIRE_SAY").is_some();
            let passed = kept.at.map_or(0.0, |at| (now - at).clamp(0.0, 60.0));
            kept.at = Some(now);
            if kept.heights.len() > 200_000 {
                kept.heights.clear();
            }
            if kept.rained.len() > 2000 {
                kept.rained.retain(|_, rained| rained.1.is_some());
            }
            let mut set = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            let mut steams = Vec::new();
            let eye = camera.normalize();
            let burning = (planet.burns_near(eye, SEEN + 2500.0).into_iter())
                .filter(|b| b.share > 0.0 && b.share < 1.0);
            for mut burn in burning {
                let name = name(&burn);
                let wood = wood(&planet, burn.at);
                burn.hot *= by_the_hour(sun.dot(burn.at));
                let rain = crate::planet::storm_rain(
                    storms.iter().copied(),
                    burn.at,
                    planet.climate(burn.at, 0.0).rain,
                )
                .clamp(0.0, 1.0)
                .max(falls);
                // Rain that lasts wets what it has yet to burn, and it
                // weakens by as much, little by little: lower flames and
                // fewer, less fierce; until it is out, and stands where it
                // stood, black and cold. Without rain it dries and picks
                // up again. (And wet flames flare a little less at once.)
                let rained = kept.rained.entry(name).or_insert((0.0, None));
                // (For pictures: as damp as one says, without waiting for rain.)
                if let Some(damp) = std::env::var("TC_FIRE_DAMP")
                    .ok()
                    .and_then(|d| d.parse::<f64>().ok())
                {
                    rained.0 = damp * quenches(wood);
                }
                let damp = rains_on(rained, rain, passed, wood, burn.share, burn.hot);
                let out = rained.1;
                burn.hot *= (1.0 - damp) * (1.0 - 0.25 * rain);
                if let Some(share) = out {
                    (burn.share, burn.hot) = (share, 0.0);
                }
                set.0.push(Burning {
                    at: WorldPos(
                        burn.at * (planet.radius + planet.height(burn.at, 2.0).value.max(0.0)),
                    ),
                    before: burn.before().as_vec3(),
                    share: burn.share as f32,
                    hot: burn.hot as f32,
                    reach: burn.reach,
                    seconds: (burn.runs * 31_557_600.0) as f32,
                    flame: on_the_ground(&burn, wood) as f32,
                    climbs: climbs(&burn, wood) as f32,
                    burns: (40.0 + 400.0 * wood) as f32,
                });
                if out.is_some() {
                    continue;
                }
                set.3.push((name, damp));
                let (sheets, lamps) = sheets(
                    &planet,
                    &burn,
                    camera,
                    name,
                    (wood, damp),
                    &trees,
                    &mut kept.heights,
                );
                steams.extend(steam(&planet, &burn, camera, rain, &lamps));
                if says {
                    eprintln!(
                        "faces {}, lamps {}, holds {:.1} mm of {:.0}",
                        sheets.sheet.len() / 3,
                        lamps.len(),
                        kept.rained[&name].0,
                        quenches(wood)
                    );
                }
                set.1.extend(lamps);
                if !sheets.sheet.is_empty() {
                    set.2.push((name, sheets));
                }
            }
            if says {
                eprintln!("set out in {:.1} ms", began.elapsed().as_secs_f64() * 1e3);
            }
            // (Whoever asked may be gone.)
            let _ = tell.send(Set {
                burning: set.0,
                lamps: set.1,
                flames: set.2,
                steams,
                damp: set.3,
                kept,
            });
        });
    }
}

/// The flames of a fire near an eye, and their lamps.
///
/// A fire is not a line. Where its front has come, what stands there takes
/// light and burns for as long as it lasts: grass for the better part of a
/// minute, a wood for many, and a log or a trunk here and there several
/// times as long as what is about it. So behind the front lies a field of
/// fire as deep as the front is fast and the burning long, thick with
/// flames at the front and ever more broken behind, with tongues that still
/// stand where all about them is out; and before it, here and there, a spot
/// that sparks have lit. Each place is asked for itself, by a lot of its
/// own that stays with it: so the field is the same from one moment to the
/// next, and each flame sinks as its place burns down.
fn sheets(
    planet: &Planet,
    burn: &Burn,
    camera: DVec3,
    name: u64,
    (wood, damp): (f64, f64),
    trees: &[(DVec3, f32, f32, u16)],
    heights: &mut std::collections::HashMap<(u64, u8, i32, i32), f64>,
) -> (Fall, Vec<(SmallLamp, f32)>) {
    let radius = planet.radius;
    let before = burn.before();
    let across = burn.at.cross(before);
    let reach = |turn: f64| {
        let at = turn.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * RAYS as f64;
        let (ray, part) = (at as usize % RAYS, at.fract());
        f64::from(burn.reach[ray]) * (1.0 - part) + f64::from(burn.reach[(ray + 1) % RAYS]) * part
    };
    // The eye, in metres before the wind and across it from where it began.
    let off = camera.normalize() - burn.at;
    let (eye_u, eye_v) = (off.dot(before) * radius, off.dot(across) * radius);
    let farthest = burn.reach.iter().copied().fold(0.0f32, f32::max);
    if eye_u.hypot(eye_v) > f64::from(farthest) * burn.share + SEEN + 30.0 {
        return (Fall::default(), Vec::new());
    }
    let seconds = (burn.runs * 31_557_600.0).max(1.0);
    // Seconds that what stands there burns with flames.
    let burns_for = 40.0 + 400.0 * wood;
    let center = camera;
    let mut sheet = Vec::new();
    // Where the flames close by stand, in squares of 7 m: the sum of their
    // places, of their heights, and how many.
    let mut glows: std::collections::HashMap<(i32, i32), (DVec3, f64, f64)> = Default::default();
    // Close by every tongue stands alone; farther off one stands for the
    // several that are there, and is as wide.
    for (tier, cell, from, to) in [
        (0u8, 2.0, 0.0, 45.0),
        (1, 5.0, 45.0, 160.0),
        (2, 16.0, 160.0, SEEN),
    ] {
        let span = (to / cell).ceil() as i32;
        let (mid_i, mid_j) = ((eye_u / cell).floor() as i32, (eye_v / cell).floor() as i32);
        for i in mid_i - span..=mid_i + span {
            for j in mid_j - span..=mid_j + span {
                let lot = |n: u32| {
                    let h = (i as u32).wrapping_mul(0x9E37_79B9)
                        ^ (j as u32).wrapping_mul(0x85EB_CA6B)
                        ^ (n + 97 * u32::from(tier)).wrapping_mul(0xC2B2_AE35)
                        ^ (name >> 20) as u32;
                    let h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
                    let h = (h ^ (h >> 13)).wrapping_mul(0x297A_2D39);
                    f64::from((h ^ (h >> 16)) & 0xFFFF) / 65536.0
                };
                let (u, v) = (
                    (f64::from(i) + lot(0)) * cell,
                    (f64::from(j) + lot(1)) * cell,
                );
                let away = (u - eye_u).hypot(v - eye_v);
                if away < from || away >= to {
                    continue;
                }
                let turn = v.atan2(u);
                let whole = reach(turn);
                // Sparks light a spot before the front, now and then.
                let lead = if lot(2) < 0.04 { 25.0 * lot(3) } else { 0.0 };
                let behind = whole * burn.share - u.hypot(v) + lead;
                if behind < 0.0 {
                    continue;
                }
                // How long ago the front came by here, and how long this
                // place burns: most as what stands there does, a few much
                // longer.
                let since = behind / (whole / seconds).max(0.005);
                let lasts = burns_for * (0.3 + 3.0 * lot(4).powi(4));
                if since >= lasts {
                    continue;
                }
                // (A fire that rain is winning against burns in ever fewer
                // places.)
                if lot(9) < 0.85 * damp * damp {
                    continue;
                }
                let left = (1.0 - since / lasts).powf(0.6);
                let tall =
                    (flames(burn, turn, wood, tier == 0) * left * (0.35 + 0.95 * lot(5) * lot(5)))
                        .max(0.25);
                let wide = (tall * (0.16 + 0.12 * lot(6))).max(0.22).max(if tier > 0 {
                    cell * 0.10
                } else {
                    0.0
                });
                // Where it burns fiercely the tongues stand so close and so
                // broad that they are one body of fire to the eye, not
                // tongues side by side (the owner: "when things are intense
                // they should cluster more closely together to give the
                // impression of being one"): a fierce fire, where it has
                // only just come.
                let fierce = ((burn.hot * left - 0.3) / 0.5).clamp(0.0, 1.0);
                let wide = wide * (1.0 + 1.3 * fierce);
                // (One that stands for several is not flatter than they.)
                let tall = tall.max(wide * 1.6);
                let to = (burn.at + (before * u + across * v) / radius).normalize();
                let height = *(heights.entry((name, tier, i, j)))
                    .or_insert_with(|| planet.height(to, 2.0).value.max(0.0));
                let foot = to * (radius + height) - to * 0.3;
                let along = before.reject_from(to).normalize_or_zero();
                // (For its light: the flames close by, gathered by where they stand.)
                if tier == 0 {
                    let lit = glows.entry((i.div_euclid(5), j.div_euclid(5))).or_insert((
                        DVec3::ZERO,
                        0.0,
                        0.0,
                    ));
                    *lit = (lit.0 + foot, lit.1 + tall, lit.2 + 1.0);
                }
                let own = lot(7) as f32;
                flame(
                    &mut sheet,
                    center,
                    foot,
                    to,
                    along,
                    before,
                    tall,
                    wide,
                    own,
                    burn.hot,
                    lot(8),
                );
                // Far off one place stands for several tongues: so several
                // stand there, not one as wide as all of them.
                if tier > 0 {
                    let aside = to.cross(along);
                    for n in 0..2u32 {
                        let (x, y) = (lot(20 + n) - 0.5, lot(22 + n) - 0.5);
                        let beside = foot + (along * x + aside * y) * (cell * 0.8);
                        let tall = tall * (0.5 + 0.6 * lot(24 + n));
                        let own = lot(26 + n) as f32;
                        flame(
                            &mut sheet,
                            center,
                            beside,
                            to,
                            along,
                            before,
                            tall,
                            wide,
                            own,
                            burn.hot,
                            lot(28 + n),
                        );
                    }
                }
                // (And between it and the next stands another, as tall.)
                if tier == 0 && fierce > 0.4 {
                    let aside = to.cross(along);
                    let (x, y) = (lot(30) - 0.5, lot(31) - 0.5);
                    let between = foot + (along * (0.5 + 0.4 * x) + aside * (0.5 + 0.4 * y)) * cell;
                    flame(
                        &mut sheet,
                        center,
                        between,
                        to,
                        along,
                        before,
                        tall * (0.75 + 0.35 * lot(32)),
                        wide,
                        lot(33) as f32,
                        burn.hot,
                        lot(34),
                    );
                }
                // A tongue is seldom alone: lower ones lick about its foot.
                if tier == 0 {
                    let aside = to.cross(along);
                    for n in 0..1u32 {
                        let round = (lot(9 + n) + f64::from(n) * 0.5) * std::f64::consts::TAU;
                        let beside =
                            foot + (along * round.cos() + aside * round.sin()) * (wide * 1.1);
                        let low = 0.35 + 0.35 * lot(11 + n);
                        let (tall, wide) = (tall * low, wide * (0.45 + 0.25 * low));
                        let own = lot(13 + n) as f32;
                        flame(
                            &mut sheet,
                            center,
                            beside,
                            to,
                            along,
                            before,
                            tall,
                            wide,
                            own,
                            burn.hot,
                            lot(15 + n),
                        );
                    }
                }
            }
        }
    }
    // The trees that it has come to, each for itself: fire runs up one whose
    // branches the flames reach, and then its crown stands in flames.
    let reaches = climbs(burn, wood);
    for (k, (foot, tall, _, shape)) in trees.iter().enumerate() {
        let to = foot.normalize();
        let off = to - burn.at;
        let (u, v) = (off.dot(before) * radius, off.dot(across) * radius);
        let whole = reach(v.atan2(u));
        let behind = whole * burn.share - u.hypot(v);
        if behind < 0.0 {
            continue;
        }
        let since = behind / (whole / seconds).max(0.005);
        let along = before.reject_from(to).normalize_or_zero();
        let lot = |n: usize| {
            let x =
                ((k * 31 + n) as f64 * 12.9898 + f64::from(*tall) * 78.233).sin() * 43_758.545_3;
            x - x.floor()
        };
        // (A tree on which enough rain has fallen burns no more, the
        // sooner the damper the fire is.)
        if lot(7) < damp * (2.0 - damp) {
            continue;
        }
        // How fire takes a tree, as it is: not up its trunk, which its bark
        // keeps, but by its boughs and what grows on them, from the lowest
        // up; and a crown that burns is one flame as wide as the crown and
        // reaching over it by as much again, not lights hung on a pole
        // (the owner: "the way the flames climb that tree isnt a good
        // look", "look up how fire climbs trees and please please please
        // analyze 3d it"). Looked at in the round, what was wrong: the
        // tongues were a fifteenth of the crown wide and stood at the
        // trunk, with air between them, inside the boughs that hid them.
        // Now they stand out on the boughs, all round, each half as wide
        // as the crown is there, so that they close into one.
        let aside = to.cross(along);
        let crown_at = |high: f64| crown_wide(*shape, f64::from(*tall), high);
        // Tongues all round the crown at a height: where, how tall, how wide.
        let ring = |sheet: &mut Vec<FallCorner>, high: f64, tall: f64, turn: f64, n: usize| {
            let half = crown_at(high);
            for k in 0..3usize {
                let round =
                    turn + (k as f64 + 0.3 * lot(40 + 3 * n + k)) * std::f64::consts::TAU / 3.0;
                let out = (along * round.cos() + aside * round.sin()) * (0.55 * half);
                flame(
                    sheet,
                    center,
                    *foot + to * high + out,
                    to,
                    along,
                    before,
                    tall * (0.8 + 0.4 * lot(50 + 3 * n + k)),
                    (0.55 * half).max(0.35),
                    lot(60 + 3 * n + k) as f32,
                    burn.hot,
                    lot(70 + 3 * n + k),
                );
            }
        };
        match torch(*tall, since, reaches, *shape) {
            Torch::No => {}
            Torch::Climbs(high) => {
                // From bough to bough: rings of flame from its lowest
                // boughs up to where the fire has got, the topmost the
                // tallest, for that is where it is fresh.
                let branches = f64::from(*tall) * f64::from(ladder(*shape)[0]) / 255.0;
                let from = branches.min(high);
                let rings = (((high - from) / 2.2).ceil() as usize).clamp(1, 4);
                for n in 0..rings {
                    let share = (n as f64 + 1.0) / rings as f64;
                    let at = from + (high - from) * share - 1.0;
                    ring(
                        &mut sheet,
                        at.max(0.3),
                        1.6 + 1.6 * share,
                        lot(3) * 6.0 + n as f64 * 1.1,
                        n,
                    );
                }
            }
            Torch::Burns(branches, left) => {
                // Its crown in flames: rings of tongues on its boughs from
                // the lowest to near its top, and over its top the tallest,
                // as tall again as the crown while it is at its height.
                let crown = f64::from(*tall) - branches;
                let burns = left.sqrt();
                for n in 0..3usize {
                    let share = n as f64 / 3.0;
                    ring(
                        &mut sheet,
                        branches + 0.8 * crown * share,
                        (0.30 + 0.15 * share) * crown * burns + 1.0,
                        lot(3) * 6.0 + n as f64 * 1.1,
                        n,
                    );
                }
                flame(
                    &mut sheet,
                    center,
                    *foot + to * (branches + 0.75 * crown),
                    to,
                    along,
                    before,
                    0.9 * crown * burns + 1.5,
                    (0.6 * crown_at(branches + 0.6 * crown)).max(0.5),
                    lot(8) as f32,
                    burn.hot,
                    lot(14),
                );
            }
        }
    }
    // Its light: fire is orange, and the taller it stands the farther it
    // shines and the more of it there is. From its front, where it is
    // tallest.
    let mut lamps = Vec::new();
    // Close by, each knot of flames lights what is about it: so the light
    // lies where the fire is, all through the field.
    for (at, tall, count) in glows.into_values() {
        let (at, mean) = (at / count, tall / count);
        let night = (6.0 + 1.2 * tall).min(40.0) as f32;
        let lamp = SmallLamp {
            at: WorldPos(at + at.normalize() * (0.7 + 0.5 * mean)),
            reach: (14.0 + 1.5 * tall).min(60.0) as f32,
            color: glam::Vec3::new(1.0, 0.46, 0.12) * night,
        };
        lamps.push((lamp, 0.4));
    }
    // Farther off, along its front.
    for k in 0..STRETCHES {
        let turn = (k as f64 + 0.5) / STRETCHES as f64 * std::f64::consts::TAU;
        let far = reach(turn) * burn.share;
        let (u, v) = (far * turn.cos(), far * turn.sin());
        let away = (u - eye_u).hypot(v - eye_v);
        if !(45.0..LIT).contains(&away) {
            continue;
        }
        let to = (burn.at + (before * u + across * v) / radius).normalize();
        // (As strong as all that burns there, crowns and all; but it hangs
        // where the flames on the ground are, not in the air over them.)
        let tall = flames(burn, turn, wood, false);
        let low = flames(burn, turn, wood, true);
        // By night as the eye that is used to the dark sees it. By day
        // by measure: flames give off much heat and little light. Beside
        // a fire in the crowns one has measured 57 kW to the square metre
        // at 7.6 m (Packham and Pompe 1971); of the glow of soot at
        // 1,200 to 1,500 K about a fifth of a lumen to the watt is light:
        // some 11,000 lux, a ninth of the sun's. A grass fire gives a
        // hundredth of the sun's at a few steps. (The sun is 2 here.)
        let night = (9.0 + 7.0 * tall) as f32;
        // Yet a flame is bright to look at by day too, and the air about it
        // glows (the owner: "daytime fires should have a bit of a glow to
        // them they feel flat"): two fifths of its night's, at the least: by eye, not by measure.
        let day = (0.075 * tall.powf(1.5) as f32).max(0.4 * night);
        let lamp = SmallLamp {
            at: WorldPos(to * (radius + planet.height(to, 2.0).value.max(0.0) + 0.4 + 0.5 * low)),
            reach: (18.0 + 9.0 * tall).min(90.0) as f32,
            color: glam::Vec3::new(1.0, 0.46, 0.12) * night,
        };
        lamps.push((lamp, day / night));
    }
    let flames = Fall {
        center,
        sheet,
        ..Default::default()
    };
    (flames, lamps)
}

/// One flame: a stream of burning gas, as a handful of small bodies of flat
/// faces that the card lets rise out of its foot one after the other.
///
/// The owner, of flames that stood and were bent and stretched: "like a
/// bouncing jello", and then a pattern to go by (a fire of the kind drawn
/// for cartoons: many small shapes that are born at the foot, rise, grow
/// with their speed, are eaten away as they rise and are gone, layer over
/// layer): "emulate this style if you can, through an approach of our own,
/// with our desired colour values". So nothing of a flame stays. Each body
/// is born at the foot, small and white-hot; it rises ever faster, swells,
/// is drawn out, cools from yellow through orange to red, is eaten into
/// from its edges and is gone a little over the flame's height; and is
/// born anew. Several of them, out of step, are one flame. All of that is
/// the card's (`vs_flame`, `fs_flame`); here only where they are born, how
/// big they are, and their shapes: no two alike, none round.
#[allow(clippy::too_many_arguments)]
fn flame(
    sheet: &mut Vec<FallCorner>,
    center: DVec3,
    foot: DVec3,
    up: DVec3,
    along: DVec3,
    before: DVec3,
    tall: f64,
    wide: f64,
    own: f32,
    hot: f64,
    lot: f64,
) {
    if std::env::var_os("TC_FIRE_SAY").is_some() && (tall > 6.0 || wide > 1.5) {
        eprintln!(
            "flame {tall:.1} tall, {wide:.1} wide, {:.0} m off",
            foot.distance(center)
        );
    }
    // A lot for each thing asked of this flame.
    let lots = |a: usize, b: usize| {
        let x = (lot * 977.0 + a as f64 * 12.9898 + b as f64 * 78.233).sin() * 43_758.545_3;
        x - x.floor()
    };
    let aside = up.cross(along).normalize_or_zero();
    // The two ways across that the card knows too.
    let one = up.cross(DVec3::new(0.31, 0.74, 0.59)).normalize_or_zero();
    let two = up.cross(one);
    // Which way the wind leans it, as a share of a whole turn by those two
    // ways, in 64 steps; and the flame's own number, in 64 steps: each
    // packed with another number, whole part and share.
    let lean = before.reject_from(up);
    let leans = (lean
        .dot(two)
        .atan2(lean.dot(one))
        .rem_euclid(std::f64::consts::TAU)
        / std::f64::consts::TAU
        * 64.0)
        .floor()
        .min(63.0);
    let number = (f64::from(own) * 64.0).floor().min(63.0);
    // A body rises some 3.4 times its size before it is gone (`vs_flame`).
    // (Far off fewer, and plainer: nobody counts them there.)
    let near = foot.distance(center) < 45.0;
    let bodies: usize = if near { 5 } else { 3 };
    let size = (tall / 3.6).max(wide * 0.7);
    for body in 0..bodies {
        // The last is small and stands beside the foot: a lower tongue.
        let small = false;
        let size = if small {
            size * (0.4 + 0.25 * lots(body, 40))
        } else {
            size * (0.8 + 0.4 * lots(body, 40))
        };
        let round = lots(body, 41) * std::f64::consts::TAU;
        let off = if small {
            wide * (0.7 + 0.6 * lots(body, 42))
        } else {
            wide * 0.35 * lots(body, 42)
        };
        let born = foot + (along * round.cos() + aside * round.sin()) * off;
        // When in its life it is now: the bodies of one flame evenly out
        // of step, each a little off that.
        let when = ((body as f64 + 0.6 * lots(body, 43)) / bodies as f64).fract();
        // (Within a few steps of the eye its faces are seen one by one:
        // there it has more of them and is rounder, with a ring more.)
        let close = foot.distance(center) < 14.0;
        let sides = if close {
            8
        } else if near {
            5 + (lots(body, 44) * 2.0) as usize
        } else {
            4
        };
        // Its shape, as wide as it is tall at 1: a point below, two rings,
        // a point above; drawn out one way, every corner for itself.
        let long = 1.0 + 0.35 * lots(body, 45);
        let way = lots(body, 46) * std::f64::consts::TAU;
        let ring = |high: f64, far: f64, n: usize, row: usize| {
            let turn = (n % sides) as f64 / sides as f64 * std::f64::consts::TAU
                + 0.6 * row as f64
                + 0.5 * (lots(body, 50 + 10 * row + n % sides) - 0.5);
            let far = far
                * if close {
                    0.9 + 0.2 * lots(body, 70 + 10 * row + n % sides)
                } else {
                    0.8 + 0.4 * lots(body, 70 + 10 * row + n % sides)
                };
            let (x, z) = (turn.cos() * far, turn.sin() * far);
            let (x, z) = (x * way.cos() + z * way.sin(), z * way.cos() - x * way.sin());
            let (x, z) = (x * long, z / long.sqrt());
            [x, high + 0.12 * (lots(body, 90 + n % sides + row) - 0.5), z]
        };
        let (under, over) = (
            [0.0, -0.35, 0.0],
            [
                0.25 * (lots(body, 47) - 0.5),
                1.0,
                0.25 * (lots(body, 48) - 0.5),
            ],
        );
        let corner = |at: [f64; 3]| FallCorner {
            at: (born - center).as_vec3().to_array(),
            on: [
                at[0] as f32,
                at[1] as f32,
                at[2] as f32,
                (leans + 0.99 * when) as f32,
            ],
            much: [size as f32, (number + 0.99 * hot.clamp(0.0, 1.0)) as f32],
        };
        for n in 0..sides {
            let (a, b) = (ring(0.0, 0.50, n, 0), ring(0.0, 0.50, n + 1, 0));
            sheet.extend([corner(under), corner(b), corner(a)]);
            if close {
                let (c, d) = (ring(0.30, 0.47, n + 1, 1), ring(0.30, 0.47, n, 1));
                let (e, f) = (ring(0.62, 0.28, n + 1, 2), ring(0.62, 0.28, n, 2));
                sheet.extend([
                    corner(a),
                    corner(b),
                    corner(c),
                    corner(a),
                    corner(c),
                    corner(d),
                ]);
                sheet.extend([
                    corner(d),
                    corner(c),
                    corner(e),
                    corner(d),
                    corner(e),
                    corner(f),
                ]);
                sheet.extend([corner(f), corner(e), corner(over)]);
            } else {
                let (c, d) = (ring(0.45, 0.36, n + 1, 1), ring(0.45, 0.36, n, 1));
                sheet.extend([
                    corner(a),
                    corner(b),
                    corner(c),
                    corner(a),
                    corner(c),
                    corner(d),
                ]);
                sheet.extend([corner(d), corner(c), corner(over)]);
            }
        }
    }
    // A spark, from most flames: a speck that goes up far over the flame
    // and dies. (A size below nought tells the card that it is one.)
    if near && lots(9, 0) < 0.7 {
        let speck = 0.010 + 0.018 * lots(9, 1);
        let when = lots(9, 2);
        let born = foot + up * (0.3 * tall);
        let corner = |at: [f64; 3]| FallCorner {
            at: (born - center).as_vec3().to_array(),
            on: [
                at[0] as f32,
                at[1] as f32,
                at[2] as f32,
                (leans + 0.99 * when) as f32,
            ],
            much: [
                -(speck as f32) * (1.0 + (tall as f32).sqrt()),
                (number + 0.99 * hot.clamp(0.0, 1.0)) as f32,
            ],
        };
        let round = [
            [0.5, 0.0, 0.0],
            [0.0, 0.0, 0.5],
            [-0.5, 0.0, 0.0],
            [0.0, 0.0, -0.5],
        ];
        for n in 0..4 {
            let (a, b) = (round[n], round[(n + 1) % 4]);
            sheet.extend([corner(a), corner(b), corner([0.0, 0.9, 0.0])]);
            sheet.extend([corner(b), corner(a), corner([0.0, -0.6, 0.0])]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rain against a fire's own heat. Hard rain wins against any fire, the
    /// sooner the milder; steady rain of 4 mm an hour ends a mild grass
    /// fire and only holds a fierce forest fire down; a drizzle on a fierce
    /// fire is steam and no more; a fire weakens little by little and not
    /// at once; when the rain stops it picks up again; out stays out.
    #[test]
    fn a_fire_lies_down_at_night() {
        assert_eq!(by_the_hour(1.0), 1.0);
        assert_eq!(by_the_hour(0.5), 1.0);
        assert_eq!(by_the_hour(-0.5), 0.5);
        let morning = by_the_hour(0.2);
        assert!((0.7..0.8).contains(&morning), "{morning}");
        let mut last = 0.0;
        for k in -10..=10 {
            let now = by_the_hour(f64::from(k) / 10.0);
            assert!(now >= last);
            last = now;
        }
    }

    #[test]
    fn rain_wears_a_fire_down() {
        // Minutes until it is out, and how damp it is after each ten.
        let under = |rain: f64, wood: f64, hot: f64| {
            let mut rained = (0.0, None);
            let mut damp = Vec::new();
            let mut minutes = 0;
            while rained.1.is_none() && minutes < 3000 {
                let now = rains_on(&mut rained, rain, 60.0, wood, 0.4, hot);
                minutes += 1;
                if minutes % 10 == 0 {
                    damp.push(now);
                }
            }
            (minutes, damp)
        };
        let grass = under(1.0, 0.0, 0.4);
        let forest = under(1.0, 1.0, 0.9);
        let steady_grass = under(0.4, 0.0, 0.4);
        let steady_forest = under(0.4, 1.0, 0.9);
        let drizzle = under(0.1, 1.0, 0.9);
        println!(
            "hard rain: mild grass fire out in {} min, fierce forest fire in {}; \
             4 mm an hour: grass {}, forest {} (damp {:.2}); drizzle: {} (damp {:.2})",
            grass.0,
            forest.0,
            steady_grass.0,
            steady_forest.0,
            steady_forest.1.last().unwrap(),
            drizzle.0,
            drizzle.1.last().unwrap()
        );
        assert!((30..=45).contains(&grass.0), "{}", grass.0);
        assert!((100..=200).contains(&forest.0), "{}", forest.0);
        assert!(forest.0 > 2 * grass.0);
        assert!((100..=400).contains(&steady_grass.0), "{}", steady_grass.0);
        assert_eq!(steady_forest.0, 3000);
        assert_eq!((drizzle.0, *drizzle.1.last().unwrap()), (3000, 0.0));
        // Little by little: no ten minutes take more than a third of it.
        let steps = forest.1.windows(2).map(|w| w[1] - w[0]);
        assert!(steps.clone().all(|s| s > 0.0) && steps.fold(0.0, f64::max) < 0.34);
        // It picks up again when the rain stops.
        let mut rained = (0.0, None);
        let wet = rains_on(&mut rained, 1.0, 1200.0, 1.0, 0.4, 0.9);
        let dried = rains_on(&mut rained, 0.0, 3600.0, 1.0, 0.4, 0.9);
        assert!(wet > 0.05 && dried < wet);
        // Out stays out.
        let mut rained = (0.0, None);
        rains_on(&mut rained, 1.0, 36_000.0, 0.0, 0.3, 0.4);
        assert_eq!(rained.1, Some(0.3));
        assert_eq!(rains_on(&mut rained, 0.0, 360_000.0, 0.0, 0.9, 0.4), 1.0);
        assert_eq!(rained.1, Some(0.3));
    }
}
