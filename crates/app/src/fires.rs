//! Fire that burns, as it is shown.
//!
//! Where a fire is and how far it has got is the world's to say
//! (`tc_worldgen::burns`): its front stands at a share of its rim, by the
//! clock. Here its flames are set up near the eye as bodies, each tongue a
//! solid of few flat faces at a place of its own on the burning ground, for
//! the card to move and colour (`fires.wgsl`): a field of them behind the
//! front, as deep as what stands there burns long (see `sheets`), tall ones
//! beside low ones, bent the way the wind drives the fire.
//! They are set up anew a few times a second, as the front goes on.
//!
//! Not built: smoke, ash; a fire in the crowns of single
//! trees. Plants stand unburnt in it until it is out.

use glam::DVec3;
use tc_coords::WorldPos;
use tc_render::{Burning, Fall, FallCorner, Gpu, PlanetRenderer, SmallLamp};
use tc_worldgen::Planet;
use tc_worldgen::burns::{Burn, RAYS};

/// Metres from the eye within which a fire is given its flames.
const SEEN: f64 = 900.0;
/// Seconds between two hangings.
const AGAIN: f64 = 0.4;
/// Stretches of front to a fire.
const STRETCHES: usize = 160;
/// Metres from the eye within which the flames light what is about them.
const LIT: f64 = 200.0;

#[derive(Default)]
pub struct Fires {
    hung: Vec<u64>,
    /// What the flames near the eye light, as lamps: one to a stretch of
    /// front, at half the flames' height. (Steady: whoever takes them makes
    /// them tremble.)
    lamps: Vec<(SmallLamp, f32)>,
    /// The fires that burn near the eye, for the ground behind their fronts.
    burning: Vec<Burning>,
    /// The ground's height where flames have stood, by fire and place, so
    /// that it is asked once.
    heights: std::collections::HashMap<(u64, u8, i32, i32), f64>,
    last: Option<f64>,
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

fn torch(tall: f32, since: f64, climbs: f64) -> Torch {
    let lot = (tall * 13.7).fract();
    let branches = tall * (0.12 + 0.5 * lot);
    if climbs as f32 <= branches {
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

    pub fn clear(&mut self, renderer: &mut PlanetRenderer) {
        for name in self.hung.drain(..) {
            renderer.remove_fire(name);
        }
        self.last = None;
        self.lamps.clear();
        self.burning.clear();
    }

    /// Hangs the flames of the fires that burn near the eye. `now`: seconds.
    pub fn update(
        &mut self,
        gpu: &Gpu,
        renderer: &mut PlanetRenderer,
        planet: &Planet,
        camera: DVec3,
        now: f64,
        trees: &[(DVec3, f32, f32)],
    ) {
        if self.last.is_some_and(|at| (now - at).abs() < AGAIN) {
            return;
        }
        self.last = Some(now);
        for name in self.hung.drain(..) {
            renderer.remove_fire(name);
        }
        self.lamps.clear();
        self.burning.clear();
        let eye = camera.normalize();
        let burning = (planet.burns_near(eye, SEEN + 2500.0).into_iter())
            .filter(|b| b.share > 0.0 && b.share < 1.0);
        for burn in burning {
            let wood = wood(planet, burn.at);
            self.burning.push(Burning {
                at: WorldPos(
                    burn.at * (planet.radius + planet.height(burn.at, 2.0).value.max(0.0)),
                ),
                before: burn.before().as_vec3(),
                share: burn.share as f32,
                hot: burn.hot as f32,
                reach: burn.reach,
                seconds: (burn.lasts * 31_557_600.0) as f32,
                flame: on_the_ground(&burn, wood) as f32,
                climbs: climbs(&burn, wood) as f32,
            });
            let name = burn.at.x.to_bits() ^ burn.at.z.to_bits().rotate_left(21);
            if self.heights.len() > 200_000 {
                self.heights.clear();
            }
            let (sheets, lamps) =
                sheets(planet, &burn, camera, name, wood, trees, &mut self.heights);
            self.lamps.extend(lamps);
            if std::env::var_os("TC_FIRE_SAY").is_some() {
                let near = self
                    .lamps
                    .iter()
                    .map(|l| l.0.at.0.distance(camera))
                    .fold(f64::MAX, f64::min);
                eprintln!(
                    "lamps {}, nearest {near:.0} m, first colour {:?} day {:?}",
                    self.lamps.len(),
                    self.lamps.first().map(|l| l.0.color),
                    self.lamps.first().map(|l| l.1)
                );
            }
            if sheets.sheet.is_empty() {
                continue;
            }
            renderer.add_fire(gpu, name, &sheets);
            self.hung.push(name);
        }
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
    wood: f64,
    trees: &[(DVec3, f32, f32)],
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
    let seconds = (burn.lasts * 31_557_600.0).max(1.0);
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
        (0u8, 1.4, 0.0, 45.0),
        (1, 4.5, 45.0, 160.0),
        (2, 14.0, 160.0, SEEN),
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
                let left = (1.0 - since / lasts).powf(0.6);
                let tall =
                    (flames(burn, turn, wood, tier == 0) * left * (0.35 + 0.95 * lot(5) * lot(5)))
                        .max(0.25);
                let wide = (tall * (0.16 + 0.12 * lot(6))).max(0.22).max(if tier > 0 {
                    cell * 0.10
                } else {
                    0.0
                });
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
                // A tongue is seldom alone: lower ones lick about its foot.
                if tier == 0 {
                    let aside = to.cross(along);
                    for n in 0..2u32 {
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
    for (k, (foot, tall, girth)) in trees.iter().enumerate() {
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
        let wide = f64::from(girth.max(0.25));
        match torch(*tall, since, reaches) {
            Torch::No => {}
            Torch::Climbs(high) => {
                // A flame about its trunk, as high as the fire has got.
                let at = *foot + to * (high - 2.0).max(0.0);
                flame(
                    &mut sheet,
                    center,
                    at,
                    to,
                    along,
                    before,
                    2.5 + 0.2 * high,
                    wide * 1.6 + 0.3,
                    lot(0) as f32,
                    burn.hot,
                    lot(1),
                );
            }
            Torch::Burns(branches, left) => {
                // Its crown in flames: not one great flame but many tongues
                // out of it, from its lowest branches to over its top,
                // the topmost the tallest.
                let crown = f64::from(*tall) - branches;
                let aside = to.cross(along);
                for n in 0..6usize {
                    let up_it = n as f64 / 5.0;
                    let round = lot(2 + n) * std::f64::consts::TAU;
                    let out = (along * round.cos() + aside * round.sin())
                        * (0.20 * crown * (1.0 - up_it) + 0.3);
                    let at = *foot + to * (branches + 0.85 * crown * up_it) + out;
                    let tall = crown * (0.28 + 0.27 * up_it) * left.sqrt() + 0.8;
                    let wide = (0.07 * crown).max(0.3);
                    let own = lot(8 + n) as f32;
                    flame(
                        &mut sheet,
                        center,
                        at,
                        to,
                        along,
                        before,
                        tall,
                        wide,
                        own,
                        burn.hot,
                        lot(14 + n),
                    );
                }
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

/// One flame as a body of flat faces, bent the way the fire is driven.
///
/// No two are alike, and none is round (the owner: "all of them seem
/// circular", "more dynamic and entropic"). Each has four to six sides; its
/// rings are drawn out one way and narrow the other, each ring its own way;
/// every corner stands nearer or farther than its neighbours; it winds as
/// it rises, its tip stands off to a side, and many throw a second tongue
/// out of their flank. Every corner carries a number of its own, by which
/// the card moves it apart from the rest: so the shape never holds still.
/// Now and then a piece is torn off above it.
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
    let sides = 4 + (lots(0, 0) * 3.0) as usize;
    // How far up (a share), and how wide there (a share).
    const RINGS: [(f64, f64); 5] = [
        (0.0, 0.70),
        (0.14, 1.0),
        (0.36, 0.80),
        (0.60, 0.46),
        (0.82, 0.20),
    ];
    let aside = up.cross(along).normalize_or_zero();
    let lean = before.reject_from(up) * 0.35;
    // It does not stand straight: it winds as it goes up, each its own way.
    let winds = |part: f64| {
        let t = part * (3.0 + 4.0 * lots(0, 1)) + lot * 40.0;
        (along * t.sin() + aside * (t * 1.3).cos()) * (wide * 0.45 * part)
    };
    let place = |ring: usize, side: usize| {
        let (part, share) = RINGS[ring];
        // (Its rings stand a little higher or lower than the rule.)
        let part = (part
            + if ring > 0 {
                0.07 * (lots(ring, 90) - 0.5)
            } else {
                0.0
            })
        .max(0.0);
        let turn = (side as f64 + 0.37 * ring as f64 + lot + 0.5 * (lots(ring, side) - 0.5))
            / sides as f64
            * std::f64::consts::TAU;
        // Drawn out one way: a tongue is a sheet as often as a column.
        let long = 1.0 + 1.3 * lots(ring, 91) * lots(0, 2);
        let way = (lots(0, 3) + 0.25 * lots(ring, 92)) * std::f64::consts::TAU;
        let (x, y) = (turn.cos(), turn.sin());
        let (x, y) = (x * way.cos() + y * way.sin(), y * way.cos() - x * way.sin());
        let (x, y) = (x * long, y / long.sqrt());
        let (x, y) = (x * way.cos() - y * way.sin(), y * way.cos() + x * way.sin());
        let far = wide * share * (0.55 + 0.85 * lots(ring, 10 + side));
        let at = foot
            + up * (part * tall)
            + lean * (part * part * tall)
            + winds(part)
            + (along * x + aside * y) * far;
        (at, part)
    };
    let corner = |(at, part): (DVec3, f64), torn: f32, alone: f64| FallCorner {
        at: (at - center).as_vec3().to_array(),
        on: [part as f32, tall as f32, own, alone as f32],
        much: [hot as f32, torn],
    };
    let ringed = |ring: usize, side: usize| {
        corner(
            place(ring, side % sides),
            0.0,
            lots(ring + 20, side % sides),
        )
    };
    for ring in 0..RINGS.len() - 1 {
        for side in 0..sides {
            let (a, b) = (ringed(ring, side), ringed(ring, side + 1));
            let (c, d) = (ringed(ring + 1, side + 1), ringed(ring + 1, side));
            sheet.extend([a, b, c, a, c, d]);
        }
    }
    // Its tip: off to a side, and higher or lower.
    let last = RINGS.len() - 1;
    let off = (lots(1, 0) * std::f64::consts::TAU, wide * 0.5 * lots(1, 1));
    let top = foot
        + up * (tall * (0.9 + 0.25 * lots(1, 2)))
        + lean * tall
        + winds(1.0)
        + (along * off.0.cos() + aside * off.0.sin()) * off.1;
    let tip = corner((top, 1.0), 0.0, lots(1, 3));
    for side in 0..sides {
        sheet.extend([ringed(last, side), ringed(last, side + 1), tip]);
    }
    // A second tongue out of its flank, on more than every other.
    if lots(2, 0) < 0.6 {
        let ring = 1 + (lots(2, 1) * 2.0) as usize;
        let side = (lots(2, 2) * sides as f64) as usize;
        let (a, b) = (place(ring, side), place(ring, (side + 1) % sides));
        let c = place(ring + 1, side);
        let out = ((a.0 + b.0) * 0.5 - (foot + up * (a.1 * tall))).normalize_or_zero();
        let reach = tall * (0.25 + 0.4 * lots(2, 3));
        let end = (a.0 + b.0 + c.0) / 3.0 + out * (reach * 0.45) + up * reach;
        let part = (a.1 + reach / tall).min(1.0);
        let end = corner((end, part), 0.0, lots(2, 4));
        let (a, b, c) = (
            corner(a, 0.0, lots(ring + 20, side)),
            corner(b, 0.0, lots(ring + 20, (side + 1) % sides)),
            corner(c, 0.0, lots(ring + 21, side)),
        );
        sheet.extend([a, b, end, b, c, end, c, a, end]);
    }
    // What tears off: a small body of eight faces over the tip.
    if lot < 0.6 {
        let size = (wide * 0.14).max(0.05);
        let (high, under) = (top + up * (size * 2.2), top - up * (size * 1.2));
        let round: [DVec3; 4] = std::array::from_fn(|n| {
            let t = (n as f64 + lot) * std::f64::consts::FRAC_PI_2;
            top + (along * t.cos() + aside * t.sin()) * size
        });
        let torn = |at: DVec3| corner((at, 1.0), 1.0, 0.0);
        for n in 0..4 {
            let (p, q) = (round[n], round[(n + 1) % 4]);
            sheet.extend([torn(p), torn(q), torn(high)]);
            sheet.extend([torn(q), torn(p), torn(under)]);
        }
    }
}
