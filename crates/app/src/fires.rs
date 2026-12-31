//! Fire that burns, as it is shown.
//!
//! Where a fire is and how far it has got is the world's to say
//! (`tc_worldgen::burns`): its front stands at a share of its rim, by the
//! clock. Here its flames are set up near the eye as bodies, each tongue a
//! solid of few flat faces at a place of its own on the burning ground, for
//! the card to move and colour (`fires.wgsl`): as tall as the flames are
//! there, tall ones beside low ones, bent the way the wind drives the fire.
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
    lamps: Vec<SmallLamp>,
    /// The fires that burn near the eye, for the ground behind their fronts.
    burning: Vec<Burning>,
    last: Option<f64>,
}

/// How tall the flames of a fire are along a way out from where it began, in
/// metres: several times as tall as what burns, most at its head and low at
/// its back. `wood`: from 0, open ground with grass and herbs, to 1, closed
/// forest. Grass burns fast and low, a man's height or two; brush higher;
/// and only where trees stand close can a hot fire climb into their crowns
/// and stand as tall again over them.
fn flames(burn: &Burn, turn: f64, wood: f64) -> f64 {
    let head = 0.5 + 0.5 * turn.cos();
    let floor = 0.8 + 2.4 * burn.hot + 0.6 * wood;
    // (As hot as kills the trees it goes through, `Burnt::chars`: that is a
    // fire in their crowns. A wet wood never burns hotter than a little
    // over half.)
    let crowns = wood * 15.0 * ((burn.hot - 0.35) / 0.25).clamp(0.0, 1.0);
    (floor + crowns) * (0.3 + 0.7 * head * head)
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

    /// What the flames near the eye light, as lamps.
    pub fn lamps(&self) -> &[SmallLamp] {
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
            self.burning.push(Burning {
                at: WorldPos(
                    burn.at * (planet.radius + planet.height(burn.at, 2.0).value.max(0.0)),
                ),
                before: burn.before().as_vec3(),
                share: burn.share as f32,
                hot: burn.hot as f32,
                reach: burn.reach,
            });
            let (sheets, lamps) = sheets(planet, &burn, camera);
            self.lamps.extend(lamps);
            if sheets.sheet.is_empty() {
                continue;
            }
            // (A name of its own: by where it began.)
            let name = burn.at.x.to_bits() ^ burn.at.z.to_bits().rotate_left(21);
            renderer.add_fire(gpu, name, &sheets);
            self.hung.push(name);
        }
    }
}

/// The sheets of a fire's flames near an eye.
fn sheets(planet: &Planet, burn: &Burn, camera: DVec3) -> (Fall, Vec<SmallLamp>) {
    let radius = planet.radius;
    let before = burn.before();
    let across = burn.at.cross(before);
    // The front: a place for each stretch's end.
    let front: Vec<(DVec3, f64, f64)> = (0..=STRETCHES)
        .map(|k| {
            let turn = k as f64 / STRETCHES as f64 * std::f64::consts::TAU;
            let at = turn / std::f64::consts::TAU * RAYS as f64;
            let (ray, part) = (at as usize % RAYS, at.fract());
            let reach = f64::from(burn.reach[ray]) * (1.0 - part)
                + f64::from(burn.reach[(ray + 1) % RAYS]) * part;
            let way = before * turn.cos() + across * turn.sin();
            let to = (burn.at + way * (reach * burn.share / radius)).normalize();
            (to, turn, 0.0)
        })
        .collect();
    let near: Vec<bool> = (front.iter())
        .map(|(to, _, _)| (to * radius).distance(camera.normalize() * radius) < SEEN + 30.0)
        .collect();
    // (What stands there is asked only where the flames will be shown.)
    let front: Vec<(DVec3, f64, f64)> = (front.into_iter().zip(&near))
        .map(|((to, turn, _), near)| {
            let tall = if *near {
                flames(burn, turn, wood(planet, to))
            } else {
                0.0
            };
            (to, turn, tall)
        })
        .collect();
    if !near.iter().any(|n| *n) {
        return (Fall::default(), Vec::new());
    }
    let ground = |to: DVec3| to * (radius + planet.height(to, 2.0).value.max(0.0));
    let feet: Vec<Option<DVec3>> = (front.iter().zip(&near))
        .map(|((to, _, _), near)| near.then(|| ground(*to)))
        .collect();
    let center = feet
        .iter()
        .flatten()
        .copied()
        .next()
        .unwrap_or(burn.at * radius);
    let mut sheet = Vec::new();
    let mut lamps = Vec::new();
    let eye = camera;
    for k in 0..STRETCHES {
        let (Some(a), Some(b)) = (feet[k], feet[k + 1]) else {
            continue;
        };
        let long = a.distance(b);
        let up = a.normalize();
        // Into what has burnt.
        let inward = (burn.at * radius - a).reject_from(up).normalize_or_zero();
        let along = (b - a).normalize_or_zero();
        let (tall_a, tall_b) = (front[k].2, front[k + 1].2);
        // Close by every tongue stands alone; far off several are one, so
        // wide that the front stays whole.
        let far = a.lerp(b, 0.5).distance(eye);
        let apart = (far / 60.0).clamp(0.9, 6.0);
        // Its light: fire is orange, and the taller it stands the farther
        // it shines and the more of it there is.
        if far < LIT {
            let tall = 0.5 * (tall_a + tall_b);
            for part in [0.25, 0.75] {
                lamps.push(SmallLamp {
                    at: WorldPos(a.lerp(b, part) + up * (0.4 + 0.5 * tall)),
                    reach: (18.0 + 9.0 * tall) as f32,
                    color: glam::Vec3::new(1.0, 0.46, 0.12) * (9.0 + 7.0 * tall) as f32,
                });
            }
        }
        let count = (long / apart).ceil().max(1.0) as u32;
        for j in 0..count {
            let lot = |n: u32| {
                let h = (k as u32).wrapping_mul(0x9E37_79B9)
                    ^ j.wrapping_mul(0x85EB_CA6B)
                    ^ n.wrapping_mul(0xC2B2_AE35)
                    ^ (burn.at.x.to_bits() >> 20) as u32;
                let h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
                f64::from((h ^ (h >> 13)) & 0xFFFF) / 65536.0
            };
            let part = (f64::from(j) + lot(0)) / f64::from(count);
            let around = tall_a + (tall_b - tall_a) * part;
            // Tall ones and low ones, side by side.
            let tall = around * (0.35 + 0.95 * lot(1) * lot(1));
            let wide = (tall * (0.16 + 0.12 * lot(2))).max(0.22) * (apart / 0.9).sqrt();
            let deep = lot(3) * (1.2 + 0.5 * around);
            let rough = a.lerp(b, part) + inward * deep;
            // Close by it stands on the ground that is there; far off on
            // the line between the two ends of its stretch.
            let stands = if far < 90.0 {
                ground(rough.normalize())
            } else {
                rough
            };
            let foot = stands - up * 0.3;
            let own = lot(4) as f32;
            flame(
                &mut sheet,
                center,
                foot,
                up,
                along,
                before,
                tall,
                wide,
                own,
                burn.hot,
                lot(5),
            );
            // A tongue is seldom alone: lower ones lick about its foot.
            if far < 250.0 {
                for n in 0..2u32 {
                    let turn = (lot(6 + n) + f64::from(n) * 0.5) * std::f64::consts::TAU;
                    let beside = foot + (along * turn.cos() + inward * turn.sin()) * (wide * 1.1);
                    let low = 0.35 + 0.35 * lot(8 + n);
                    let (tall, wide) = (tall * low, wide * (0.45 + 0.25 * low));
                    let own = lot(10 + n) as f32;
                    flame(
                        &mut sheet,
                        center,
                        beside,
                        up,
                        along,
                        before,
                        tall,
                        wide,
                        own,
                        burn.hot,
                        lot(12 + n),
                    );
                }
            }
        }
    }
    let flames = Fall {
        center,
        sheet,
        ..Default::default()
    };
    (flames, lamps)
}

/// One flame as a body: five sides, four rings and a tip, each ring turned
/// a little against the one below; bent the way the fire is driven. Now and
/// then with a piece torn off above it.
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
    const SIDES: usize = 5;
    // How far up (a share), and how wide there (a share).
    // (Widest low down, as what burns is; drawn out thin above.)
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
        let t = part * 5.0 + lot * 40.0;
        (along * t.sin() + aside * (t * 1.3).cos()) * (wide * 0.30 * part)
    };
    let place = |part: f64, turn: f64, share: f64| {
        foot + up * (part * tall)
            + lean * (part * part * tall)
            + winds(part)
            + (along * turn.cos() + aside * turn.sin()) * (wide * share)
    };
    let corner = |at: DVec3, part: f64, torn: f32| FallCorner {
        at: (at - center).as_vec3().to_array(),
        on: [part as f32, tall as f32, own, 0.0],
        much: [hot as f32, torn],
    };
    let turn = |ring: usize, side: usize| {
        (side as f64 + 0.37 * ring as f64 + lot) / SIDES as f64 * std::f64::consts::TAU
    };
    for ring in 0..RINGS.len() - 1 {
        let ((low, wide_low), (high, wide_high)) = (RINGS[ring], RINGS[ring + 1]);
        for side in 0..SIDES {
            let a = corner(place(low, turn(ring, side), wide_low), low, 0.0);
            let b = corner(place(low, turn(ring, side + 1), wide_low), low, 0.0);
            let c = corner(place(high, turn(ring + 1, side + 1), wide_high), high, 0.0);
            let d = corner(place(high, turn(ring + 1, side), wide_high), high, 0.0);
            sheet.extend([a, b, c, a, c, d]);
        }
    }
    let (last, wide_last) = RINGS[RINGS.len() - 1];
    let tip = corner(place(1.0, 0.0, 0.0), 1.0, 0.0);
    for side in 0..SIDES {
        let a = corner(place(last, turn(4, side), wide_last), last, 0.0);
        let b = corner(place(last, turn(4, side + 1), wide_last), last, 0.0);
        sheet.extend([a, b, tip]);
    }
    // What tears off: a small body of eight faces over the tip.
    if lot < 0.6 {
        let size = (wide * 0.14).max(0.05);
        let mid = place(1.0, 0.0, 0.0);
        let (top, under) = (mid + up * (size * 2.2), mid - up * (size * 1.2));
        let round: [DVec3; 4] = std::array::from_fn(|n| {
            let t = (n as f64 + lot) * std::f64::consts::FRAC_PI_2;
            mid + (along * t.cos() + aside * t.sin()) * size
        });
        for n in 0..4 {
            let (p, q) = (round[n], round[(n + 1) % 4]);
            sheet.extend([
                corner(p, 1.0, 1.0),
                corner(q, 1.0, 1.0),
                corner(top, 1.0, 1.0),
            ]);
            sheet.extend([
                corner(q, 1.0, 1.0),
                corner(p, 1.0, 1.0),
                corner(under, 1.0, 1.0),
            ]);
        }
    }
}
