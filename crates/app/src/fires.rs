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
    /// The last stroke of lightning that came to ground about the eye:
    /// where, and the second (of the world's running time) at which it was
    /// taken in.
    stroke: Option<(DVec3, f64)>,
    /// The strokes that have come to ground since the flames were last set
    /// out (`strokes.rs`): each is the fires' to let light or scorch what
    /// stands there.
    struck: Vec<DVec3>,
    /// The moment at which a stroke last lit something.
    lit: Option<f64>,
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
    /// Whether lightning has lit a fire about the eye since it was watched.
    struck: bool,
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
    /// Where a stroke of lightning came to ground in this stretch.
    stroke: Option<DVec3>,
    /// Whether a stroke has lit something in this stretch.
    lit: bool,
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
            smoke: 0.0,
        },
    ))
}

/// The thread of smoke over a place that smoulders and does not flame yet:
/// two hands wide at the foot, a stride wide some ten metres up where the
/// air has thinned it to nothing, bluish, leaning with the wind of the day
/// as all mist bodies do. A body of mist as steam is,
/// far smaller: what smoulders in the litter under a tree gives off
/// little, pale smoke. Four at the most at once.
/// How wide such a thread is, in metres: by this it is told from steam.
const THREAD: f32 = 1.2;

fn thread(planet: &Planet, burn: &Burn) -> (WorldPos, Spray) {
    let foot = burn.at * (planet.radius + planet.height(burn.at, 2.0).value.max(0.0));
    let before = burn.before().as_vec3();
    (
        WorldPos(foot),
        Spray {
            line: [-0.3, -0.1, 0.1, 0.3].map(|k| before * k),
            away: before,
            wide: THREAD,
            // (Most of it hangs in its lowest third: so tall, to be seen
            // over grass as high as a man.)
            tall: 24.0,
            // Under trees less of it comes out into the open: the crowns
            // take it in and spread it.
            thick: (0.9 * (1.0 - 0.6 * wood(planet, burn.at))) as f32,
            smoke: 1.0,
        },
    )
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

/// What a stroke of lightning does where it comes to ground (the owner:
/// "all bolts should cause damage if they touch down"). `given`: where it
/// came down, a direction from the world's middle; every stroke that is
/// drawn is handed over so (`strokes.rs`). `storms`: each with its middle,
/// its reach as an angle and its strength. Tells where, and the fire that
/// it lit or the scorch that it left, if anything there burns.
///
/// Whether it leaves a fire goes by how ready the country is to burn and
/// how hard it rains where it strikes (`stroke_lights`): in the readiest
/// country without rain one in thirty does, in soaking rain one in a
/// hundred and fifty. (In the real world one in a hundred to a thousand,
/// over all countries and seasons. It was one in three while strokes came
/// once in twelve minutes; they come every few seconds now, as the bolts
/// always did.) What it lights smoulders first: mostly one to ten minutes;
/// some hold over (`holds_over`: under trees nearly half, in open grass
/// hardly any), for a day to eight, mostly one to two, and flame when the
/// storm is long gone. What it does not light it scorches.
///
/// Without `given`: nothing, but for pictures (`first`, and
/// `TC_FIRE_STRIKE` set), one of its own 25 m from the eye.
fn lightning(
    planet: &Planet,
    eye: DVec3,
    now: f64,
    storms: &[(DVec3, f64, f64)],
    first: bool,
    given: Option<DVec3>,
) -> Option<(DVec3, Option<Burn>)> {
    let says = std::env::var_os("TC_FIRE_SAY").is_some();
    // (For pictures: one at once, 25 m off, a sixth of its way already.)
    let forced = given.is_none() && first && std::env::var_os("TC_FIRE_STRIKE").is_some();
    if given.is_none() && !forced {
        return None;
    }
    // (Each stroke has lots of its own, by where it stands.)
    let salt = given.map_or(0.0, |g| {
        (g.x * 1.0e6).fract() * 977.0 + (g.z * 1.0e6).fract() * 31.0
    });
    let lots = |a: f64| {
        let x = ((now.floor() + a + salt) * 12.9898).sin() * 43_758.545_3;
        x - x.floor()
    };
    let east = eye.any_orthonormal_vector();
    let north = eye.cross(east);
    let round = lots(2.0) * std::f64::consts::TAU;
    let out = given.map_or(25.0, |g| g.angle_between(eye) * planet.radius);
    let at = given.unwrap_or_else(|| {
        (eye + (east * round.cos() + north * round.sin()) * (out / planet.radius)).normalize()
    });
    let here = planet.climate(at, planet.height(at, 30.0).value.max(0.0) as f32);
    let readily = tc_worldgen::burns::burns(f64::from(here.rain), f64::from(here.warmth));
    let rain = crate::planet::storm_rain(storms.iter().copied(), at, here.rain).clamp(0.0, 1.0);
    // Under trees: the litter at a struck tree's foot lies out of the rain.
    let wood = wood(planet, at);
    let lights = stroke_lights(readily, rain * (1.0 - 0.6 * wood));
    if !forced && lots(4.0) >= lights {
        if says {
            eprintln!(
                "a stroke {out:.0} m off lit nothing (one in {:.0} would)",
                1.0 / lights.max(1e-3)
            );
        }
        // It does harm all the same (the owner: "all bolts should cause
        // damage if they touch down"): a scorch, three strides across,
        // where anything stands that burns. (Only about the eye: farther
        // off nobody sees it, and the world keeps every one.)
        let scorch = (out < SCORCHES)
            .then(|| {
                let seed = (now.floor() as u64) ^ at.x.to_bits();
                let years = planet.years();
                planet.burn_at(at, seed, years, tc_worldgen::burns::Cause::Lightning)
            })
            .flatten()
            .map(|b| b.scorched(3.0, planet.years()));
        return Some((at, scorch));
    }
    let smoulders = if forced && std::env::var("TC_FIRE_STRIKE").is_ok_and(|s| s == "smoulder") {
        // (For pictures of the thread of smoke.)
        86_400.0
    } else if forced {
        0.0
    } else if lots(5.0) >= holds_over(wood) {
        60.0 + 540.0 * lots(6.0)
    } else {
        // (It holds over: a day to eight, mostly one to two.)
        86_400.0 * (1.0 + 7.0 * lots(6.0).powi(3))
    };
    let seed = (now.floor() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ at.x.to_bits();
    let burn = planet.burn_at(
        at,
        seed,
        planet.years() + smoulders / 31_557_600.0,
        tc_worldgen::burns::Cause::Lightning,
    );
    let burn = burn.map(|mut b| {
        if forced && smoulders == 0.0 {
            // (Or burnt out a moment ago, for pictures of the ground it leaves.)
            let out = std::env::var("TC_FIRE_STRIKE").is_ok_and(|s| s == "out");
            b.began -= if out { 1.001 } else { 0.16 } * b.lasts;
        }
        // (For pictures of the thread of smoke: three more about the eye,
        // so that one stands where it looks.)
        if forced && smoulders > 0.0 {
            for q in 1..4 {
                let round = round + f64::from(q) * std::f64::consts::FRAC_PI_2;
                let at = (eye + (east * round.cos() + north * round.sin()) * (out / planet.radius))
                    .normalize();
                let more = planet.burn_at(at, seed ^ q as u64, b.began, b.cause);
                more.into_iter().for_each(|m| planet.light(m));
            }
        }
        b
    });
    if says {
        eprintln!(
            "a stroke {out:.0} m off: {}",
            if let Some(b) = &burn {
                format!(
                    "it smoulders, and flames in {smoulders:.0} s; it will run {:.0} m in {:.1} h",
                    b.farthest(),
                    b.lasts * 8766.0
                )
            } else {
                "nothing there to burn".into()
            }
        );
    }
    Some((at, burn))
}

/// Whether rain has put out what smoulders. `fallen`: the millimetres that
/// have reached it so far, which this adds to; `rain`: how hard it rains,
/// from 0 to 1; `passed`: for how many seconds; `wood`: from 0, open
/// ground, to 1, closed forest. What puts a fire out puts this out
/// (`quenches`): a few millimetres in grass, half an inch in a wood's
/// litter; and under the crowns of a wood six tenths of the rain do not
/// reach it. So in the open a shower ends it, and under a canopy it
/// outlasts all but a soaking.
fn drowns(fallen: &mut f64, rain: f64, passed: f64, wood: f64) -> bool {
    *fallen += rain * HARD_RAIN * passed / 3600.0 * (1.0 - 0.6 * wood);
    *fallen >= quenches(wood)
}

/// Of the fires that lightning lights, the share that holds over: that
/// smoulders for days before it flames. `wood`: from 0, open ground, to 1,
/// closed forest. It holds over under a canopy (the owner: "it should
/// absolutely hold over underneath a canopy"): there it is the packed,
/// rotting litter under the trees that is lit, which glows without flame,
/// short of air and out of the rain; in open grass there is next to none
/// of that, and what is lit flames or dies. Nearly half in closed forest,
/// three in a hundred in grass; 15 in 100 over wooded country, as counted
/// in the western United States.
fn holds_over(wood: f64) -> f64 {
    0.03 + 0.42 * wood.clamp(0.0, 1.0)
}

/// Of the strokes that come to ground, the share that leaves a fire: by how
/// ready the country is to burn and how hard it rains there, each from 0
/// to 1.
fn stroke_lights(readily: f64, rain: f64) -> f64 {
    0.03 * readily * (1.0 - 0.8 * rain)
}

/// Within so many metres of the eye a stroke that lights nothing leaves a
/// scorch.
const SCORCHES: f64 = 800.0;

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
pub(crate) fn flames(burn: &Burn, turn: f64, wood: f64, trees: bool) -> f64 {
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
pub(crate) fn wood(planet: &Planet, to: DVec3) -> f64 {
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
        // (Only of those that burn: one that is out, by rain or by having
        // burnt all, is told to the card for its black ground alone. It has
        // no flames, and must not stand before one that has.)
        for fire in self.burning.iter().filter(|f| f.hot > 0.0) {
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

    /// The stroke of lightning that has just come to ground about the eye:
    /// where, and seconds since it was taken in. `time`: the world's running
    /// time now. For a second and a half.
    /// Whether a stroke has come to ground at this very moment of the
    /// world's running time: then what is known of fires is out of date.
    pub fn struck_now(&self, time: f64) -> bool {
        self.lit == Some(time)
    }

    /// Hands over a stroke of lightning that has come to ground (a
    /// direction from the world's middle): the next time the flames are set
    /// out it lights what stands there, or scorches it.
    pub fn strike(&mut self, at: DVec3) {
        self.struck.push(at);
    }

    pub fn stroke(&self, time: f64) -> Option<(WorldPos, f32)> {
        let (at, when) = self.stroke?;
        let since = time - when;
        (0.0..1.5)
            .contains(&since)
            .then_some((WorldPos(at), since as f32))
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
            // (A thread of smoke is not steam.)
            .filter(|(_, spray)| spray.wide > THREAD)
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
    pub fn take_in(&mut self, gpu: &Gpu, renderer: &mut PlanetRenderer, time: f64) {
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
        if let Some(at) = set.stroke {
            self.stroke = Some((at, time));
        }
        if set.lit || set.stroke.is_some() {
            self.lit = Some(time);
        }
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
        let struck = std::mem::take(&mut self.struck);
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
            // What smoulders within sight gives itself away by a thread of
            // smoke (the owner: "yes").
            // Rain that falls on what smoulders puts it out as it does a
            // fire: by the millimetres that reach it (`drowns`), of which
            // the crowns of a wood keep six tenths off.
            for burn in planet.smouldering_near(camera.normalize(), SEEN + 2500.0) {
                let rain = crate::planet::storm_rain(
                    storms.iter().copied(),
                    burn.at,
                    planet.climate(burn.at, 0.0).rain,
                )
                .clamp(0.0, 1.0)
                .max(falls);
                let wood = wood(&planet, burn.at);
                let rained = kept.rained.entry(name(&burn)).or_insert((0.0, None));
                if drowns(&mut rained.0, rain, passed, wood) {
                    if says {
                        eprintln!("rain has put out what smouldered");
                    }
                    kept.rained.remove(&name(&burn));
                    planet.put_out(&burn);
                }
            }
            for burn in planet
                .smouldering_near(camera.normalize(), 600.0)
                .iter()
                .take(4)
            {
                steams.push(thread(&planet, burn));
            }
            let eye = camera.normalize();
            // What lightning lights while one watches is told to the world,
            // which keeps it with its own burns: so it is there for all who
            // ask, flames, smoke, ash, black ground, while it smoulders,
            // burns and after.
            // Where it came to ground a bolt is shown (`Conditions::struck`),
            // whether it lit anything or not: what is seen is what happened.
            let mut lit_any = false;
            for at in struck {
                let lit = lightning(&planet, eye, now, &storms, false, Some(at));
                if let Some((_, Some(lit))) = lit {
                    lit_any = true;
                    planet.light(lit);
                }
            }
            let mut stroke = None;
            if let Some((at, lit)) = lightning(&planet, eye, now, &storms, !kept.struck, None) {
                stroke = Some(at * (planet.radius + planet.height(at, 2.0).value.max(0.0)));
                if let Some(lit) = lit {
                    kept.struck = true;
                    planet.light(lit);
                }
            }
            // (With those that rain has put out while one was here: their
            // black ground is shown as it was left.)
            let quenched = |b: &Burn| kept.rained.get(&name(b)).is_some_and(|r| r.1.is_some());
            // And with those that have burnt out within the last week: the
            // ground that was made before they ended does not know, and
            // would stand green where the flames have just been; the card
            // is told of them as of a fire that is cold, and blackens
            // where they ran. (Those that still burn come first, then the
            // nearest: the card is told of four.)
            let years = planet.years();
            let lately = |b: &Burn| b.share >= 1.0 && years - (b.began + b.lasts) < 7.0 / 365.25;
            let mut burning: Vec<Burn> = (planet.burns_near(eye, SEEN + 2500.0).into_iter())
                .filter(|b| b.share > 0.0 && (b.share < 1.0 || quenched(b) || lately(b)))
                .collect();
            burning.sort_by(|a, b| {
                let rank = |f: &Burn| (f.share >= 1.0, -f.at.dot(eye));
                rank(a)
                    .partial_cmp(&rank(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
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
                    // The world is told, once: from then on its burn is
                    // the shape at which it stopped, and comes so.
                    if burn.share < 1.0 {
                        planet.quench(&burn, share);
                        burn.share = share;
                    }
                    burn.hot = 0.0;
                }
                // (One that has burnt out: cold, its whole shape black.)
                if burn.share >= 1.0 {
                    burn.hot = 0.0;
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
                if out.is_some() || burn.share >= 1.0 {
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
                eprintln!(
                    "set out in {:.1} ms: {} fires with flames, {} flames",
                    began.elapsed().as_secs_f64() * 1e3,
                    set.2.len(),
                    set.2.iter().map(|s| s.1.sheet.len()).sum::<usize>()
                );
            }
            // (Whoever asked may be gone.)
            let _ = tell.send(Set {
                burning: set.0,
                lamps: set.1,
                flames: set.2,
                steams,
                damp: set.3,
                kept,
                stroke,
                lit: lit_any,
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
    // Metres to a cell of this fire's pattern: a ninth of its flames on
    // the ground, so that a flame shows some four cells across.
    let grain = (on_the_ground(burn, wood) / 9.0).clamp(0.1, 1.0);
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
                    grain,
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
                            grain,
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
                        grain,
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
                            grain,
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
        let crown_at = |high: f64| crown_wide(*shape, f64::from(*tall), high);
        match torch(*tall, since, reaches, *shape) {
            Torch::No => {}
            Torch::Climbs(high) => {
                // It climbs: a tower from its lowest boughs (or from the
                // flames below, if they reach them) up to where the fire
                // has got, and a little over.
                let branches = f64::from(*tall) * f64::from(ladder(*shape)[0]) / 255.0;
                let from = branches.min(high).min(2.0);
                tower(
                    &mut sheet,
                    center,
                    *foot,
                    to,
                    grain,
                    before,
                    (from, high + 1.5),
                    &|at| 0.8 * crown_at(at),
                    burn.hot,
                    lot(8),
                );
            }
            Torch::Burns(branches, left) => {
                // Its crown in flames: a tower from its lowest boughs to
                // over its top by as much as half its crown again, while
                // it is at its height; lower as it burns out.
                let crown = f64::from(*tall) - branches;
                let burns = left.sqrt();
                tower(
                    &mut sheet,
                    center,
                    *foot,
                    to,
                    grain,
                    before,
                    (branches.min(2.0), branches + crown * (0.4 + 1.1 * burns)),
                    &|at| (0.5 + 0.5 * burns) * crown_at(at.min(f64::from(*tall))),
                    burn.hot,
                    lot(8),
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

/// One patch, as the card takes it: a window onto the fire's pattern, born
/// at `at`, `size` metres across (below nought: one that stays where it
/// is), born `when` in its turn; `packed`: the wind's lean and its own lot;
/// `fierce`: the pattern's cell and how fierce the fire is.
fn window(
    sheet: &mut Vec<FallCorner>,
    center: DVec3,
    at: DVec3,
    size: f64,
    when: f64,
    packed: f32,
    fierce: f32,
) {
    let at = (at - center).as_vec3().to_array();
    let corner = |x: f32, y: f32| FallCorner {
        at,
        on: [x, y, when as f32, packed],
        much: [size as f32, fierce],
    };
    sheet.extend([corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0)]);
    sheet.extend([corner(-1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)]);
}

/// A tower of fire: one flame from `low` to `high` metres over a foot, as
/// broad as `wide` tells at each height. Patches are born all the way up
/// it, not in storeys, each as broad as the tower is there, and rise from
/// where they are born; since they all show the fire's one pattern, which
/// streams upward through them, it is one column (the owner: "instead of
/// stacking fire when it's climbing, make it tower").
#[allow(clippy::too_many_arguments)]
fn tower(
    sheet: &mut Vec<FallCorner>,
    center: DVec3,
    foot: DVec3,
    up: DVec3,
    grain: f64,
    before: DVec3,
    (low, high): (f64, f64),
    wide: &dyn Fn(f64) -> f64,
    hot: f64,
    lot: f64,
) {
    let lots = |a: usize| {
        let x = (lot * 977.0 + a as f64 * 12.9898).sin() * 43_758.545_3;
        x - x.floor()
    };
    let one = up.cross(DVec3::new(0.31, 0.74, 0.59)).normalize_or_zero();
    let two = up.cross(one);
    let leans = (before.dot(two).atan2(before.dot(one)) / std::f64::consts::TAU).rem_euclid(1.0);
    let leans = (leans * 64.0).floor().min(63.0);
    let fierce =
        (grain * 64.0).round().clamp(1.0, 4000.0) as f32 + 0.99 * hot.clamp(0.0, 1.0) as f32;
    let near = foot.distance(center) < 45.0;
    // (A patch rises some two of its own widths: so one to each width of
    // height, and as many again, keeps it closed.)
    let mean = wide(0.5 * (low + high)).max(0.5);
    let many =
        ((((high - low) / mean).ceil() as usize + 2) * if near { 2 } else { 1 }).clamp(3, 24);
    for k in 0..many {
        let share = (k as f64 + lots(3 * k)) / many as f64;
        let at = low + (high - low) * 0.8 * share;
        let broad = wide(at).max(0.4);
        let round = lots(3 * k + 1) * std::f64::consts::TAU;
        let out = 0.35 * broad * lots(3 * k + 2);
        window(
            sheet,
            center,
            foot + up * at + (one * round.cos() + two * round.sin()) * out,
            1.5 * broad * (0.8 + 0.4 * lots(40 + k)),
            (share * 3.0 + lots(50 + k) * 0.3).fract(),
            leans as f32 + 0.99 * lots(60 + k) as f32,
            fierce,
        );
    }
    // Its heart, where it begins.
    window(
        sheet,
        center,
        foot + up * low,
        -(1.2 * wide(low).max(0.4)),
        0.0,
        leans as f32,
        fierce,
    );
}

/// A flame: the patches that the card lets rise from its foot, and the one
/// that stays there (`fires.wgsl`: they are windows onto the fire's one
/// pattern, which streams upward through them all). `tall`: metres that it
/// is to stand; `wide`: metres across that it is to fill; `grain`: metres
/// to a cell of the fire's pattern, the same for all flames of one fire;
/// `own`: its own number; `hot`: how fierce the fire is; `lot`: its lot.
#[allow(clippy::too_many_arguments)]
fn flame(
    sheet: &mut Vec<FallCorner>,
    center: DVec3,
    foot: DVec3,
    up: DVec3,
    grain: f64,
    before: DVec3,
    tall: f64,
    wide: f64,
    own: f32,
    hot: f64,
    lot: f64,
) {
    // A lot for each thing asked of this flame.
    let lots = |a: usize| {
        let x = (lot * 977.0 + a as f64 * 12.9898).sin() * 43_758.545_3;
        x - x.floor()
    };
    // The two ways across that the card knows too.
    let one = up.cross(DVec3::new(0.31, 0.74, 0.59)).normalize_or_zero();
    let two = up.cross(one);
    let away = foot.distance(center);
    // The fewer the farther off: they are windows onto one pattern, so
    // fewer of them show less of it and not another fire.
    let many = if away < 45.0 {
        7
    } else if away < 160.0 {
        4
    } else {
        2
    };
    // A patch is half as much across as the flame is tall: it rises its
    // own width and a half in its life.
    let size = (0.5 * tall).max(0.25);
    let reach = (0.3 * size).max(0.5 * wide - 0.35 * size).max(0.0);
    // Which way the wind leans it, of 64 to a turn.
    let leans = (before.dot(two).atan2(before.dot(one)) / std::f64::consts::TAU).rem_euclid(1.0);
    let leans = (leans * 64.0).floor().min(63.0);
    let cell = (grain * 64.0).round().clamp(1.0, 4000.0);
    let fierce = cell as f32 + 0.99 * hot.clamp(0.0, 1.0) as f32;
    let mut patch = |at: DVec3, size: f64, when: f64, lot: f64| {
        window(
            sheet,
            center,
            at,
            size,
            when,
            leans as f32 + 0.99 * lot as f32,
            fierce,
        );
    };
    for k in 0..many {
        let round = lots(3 * k) * std::f64::consts::TAU;
        let out = reach * lots(3 * k + 1).sqrt();
        let when = (f64::from(own) + (k as f64 + 0.6 * lots(3 * k + 2)) / many as f64).fract();
        patch(
            foot + (one * round.cos() + two * round.sin()) * out,
            size * (0.8 + 0.4 * lots(40 + k)),
            when,
            lots(60 + k),
        );
    }
    // A spark, from most flames close by: a patch too small to show the
    // pattern.
    if away < 45.0 && lots(95) < 0.7 {
        let round = lots(96) * std::f64::consts::TAU;
        patch(
            foot + (one * round.cos() + two * round.sin()) * (reach * lots(97)) + up * (0.3 * size),
            0.06 + 0.05 * lots(98),
            lots(99),
            lots(94),
        );
    }
    // The one at its foot, which stays: below nought.
    patch(foot, -(0.8 * size), 0.0, lots(90));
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
    fn lightning_lights_dry_country_beside_the_rain() {
        // Nothing that cannot burn; dry more than soaked; never most.
        assert_eq!(stroke_lights(0.0, 0.0), 0.0);
        assert!(stroke_lights(1.0, 0.0) > 4.0 * stroke_lights(1.0, 1.0));
        assert!(stroke_lights(1.0, 1.0) > 0.0);
        assert!(stroke_lights(1.0, 0.0) < 0.5);
        // An hour of hard rain ends what smoulders in grass; under a
        // canopy it takes more than three.
        let hours = |wood: f64| {
            let mut fallen = 0.0;
            (1..100)
                .find(|_| drowns(&mut fallen, 1.0, 600.0, wood))
                .unwrap_or(100) as f64
                / 6.0
        };
        assert!(hours(0.0) <= 1.0 && hours(1.0) > 3.0);
        // It holds over under a canopy, hardly in the open.
        assert!(holds_over(1.0) > 10.0 * holds_over(0.0));
        assert!((holds_over(0.29) - 0.15).abs() < 0.01);
    }

    /// What is felt is what is seen: warmth comes from flames that are
    /// drawn, and a fire that is out has none, however near it lies.
    #[test]
    fn only_flames_that_are_drawn_warm() {
        let up = DVec3::Y;
        let fire = |east: f64, hot: f32, share: f32| Burning {
            at: WorldPos(up * 6_371_000.0 + DVec3::X * east),
            before: glam::Vec3::X,
            share,
            hot,
            reach: [40.0; RAYS],
            seconds: 3600.0,
            flame: 2.0,
            climbs: 0.0,
            burns: 60.0,
        };
        let here = up * 6_371_000.0;
        // A cold one all about the eye, a burning one whose rim is 60 m off.
        let mut fires = Fires {
            burning: vec![fire(0.0, 0.0, 1.0), fire(80.0, 0.8, 0.5)],
            ..Default::default()
        };
        let (_, away, fierce) = fires.nearest_flames(here).expect("one burns");
        assert!(fierce > 0.0 && (away - 60.0).abs() < 1.0, "{away} {fierce}");
        // Out, all of them: nothing warms.
        fires.burning.truncate(1);
        assert!(fires.nearest_flames(here).is_none());
    }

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
