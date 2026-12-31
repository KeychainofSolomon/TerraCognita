//! Fire that burns, as it is shown.
//!
//! Where a fire is and how far it has got is the world's to say
//! (`tc_worldgen::burns`): its front stands at a share of its rim, by the
//! clock. Here slices are hung through the body of its flames, near the eye,
//! for the card to show what of the fire's flow is where each is
//! (`fires.wgsl`): along the front, one behind the other, and across it; as
//! tall as the flames are there, leaning with the wind that drives it. They are hung anew a few times
//! a second, as the front goes on.
//!
//! Not built: the ground that turns black behind the front as one watches,
//! embers, smoke, ash, sparks, its light; a fire in the crowns of single
//! trees. Plants stand unburnt in it until it is out.

use glam::DVec3;
use tc_render::{Fall, FallCorner, Gpu, PlanetRenderer};
use tc_worldgen::Planet;
use tc_worldgen::burns::{Burn, RAYS};

/// Metres from the eye within which a fire is given its flames.
const SEEN: f64 = 900.0;
/// Seconds between two hangings.
const AGAIN: f64 = 0.4;
/// Stretches of front to a fire.
const STRETCHES: usize = 160;

#[derive(Default)]
pub struct Fires {
    hung: Vec<u64>,
    last: Option<f64>,
}

/// How tall the flames of a fire are along a way out from where it began, in
/// metres: several times as tall as what burns at its head, low at its back.
fn flames(burn: &Burn, turn: f64) -> f64 {
    let head = 0.5 + 0.5 * turn.cos();
    // Along the floor, or through the crowns.
    let fierce = 1.4
        + 2.2 * burn.hot
        + if burn.hot > 0.6 {
            14.0 * (burn.hot - 0.6) / 0.4
        } else {
            0.0
        };
    fierce * (0.3 + 0.7 * head * head)
}

impl Fires {
    pub fn clear(&mut self, renderer: &mut PlanetRenderer) {
        for name in self.hung.drain(..) {
            renderer.remove_fire(name);
        }
        self.last = None;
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
        let eye = camera.normalize();
        let burning = (planet.burns_near(eye, SEEN + 2500.0).into_iter())
            .filter(|b| b.share > 0.0 && b.share < 1.0);
        for burn in burning {
            let sheets = sheets(planet, &burn, camera);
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
fn sheets(planet: &Planet, burn: &Burn, camera: DVec3) -> Fall {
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
            (to, turn, flames(burn, turn))
        })
        .collect();
    let near: Vec<bool> = (front.iter())
        .map(|(to, _, tall)| (to * radius).distance(camera.normalize() * radius) < SEEN + tall)
        .collect();
    if !near.iter().any(|n| *n) {
        return Fall::default();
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
    let mut along = 0.0f32;
    // So many slices along the front, one behind the other, through what
    // flames; and one across it at every stretch's end.
    const SLICES: usize = 7;
    for k in 0..STRETCHES {
        let (Some(a), Some(b)) = (feet[k], feet[k + 1]) else {
            continue;
        };
        let long = a.distance(b) as f32;
        let up = a.normalize();
        // Into what has burnt: there the flames are lower, and behind them
        // the embers.
        let inward = (burn.at * radius - a).reject_from(up).normalize_or_zero();
        // It leans the way it is driven.
        let lean = before * 0.3;
        let (tall_a, tall_b) = (front[k].2, front[k + 1].2);
        // Metres from its front to the back of what flames.
        let room = |tall: f64| 1.4 + 0.55 * tall;
        let foot = |at: DVec3, tall: f64, deep: f64| at + inward * (deep * room(tall)) - up * 0.3;
        let top =
            |at: DVec3, tall: f64, deep: f64| foot(at, tall, deep) + (up + lean) * (tall + 0.3);
        let corner = |at: DVec3, on_x: f32, v: f32, tall: f64, deep: f64| FallCorner {
            at: (at - center).as_vec3().to_array(),
            on: [on_x, v, tall as f32 + 0.3, deep as f32],
            much: [0.5 + 0.5 * burn.hot as f32, 0.0],
        };
        let (x0, x1) = (along, along + long);
        for slice in 0..SLICES {
            let deep = (slice as f64 + 0.5) / SLICES as f64;
            sheet.extend([
                corner(foot(a, tall_a, deep), x0, 0.0, tall_a, deep),
                corner(foot(b, tall_b, deep), x1, 0.0, tall_b, deep),
                corner(top(b, tall_b, deep), x1, 1.0, tall_b, deep),
                corner(foot(a, tall_a, deep), x0, 0.0, tall_a, deep),
                corner(top(b, tall_b, deep), x1, 1.0, tall_b, deep),
                corner(top(a, tall_a, deep), x0, 1.0, tall_a, deep),
            ]);
        }
        // Across: from before its front to behind its back.
        for part in [0.0, 0.5] {
            let at = a.lerp(b, part);
            let tall = tall_a + (tall_b - tall_a) * part;
            let x = x0 + long * part as f32;
            sheet.extend([
                corner(foot(at, tall, 0.0), x, 0.0, tall, 0.0),
                corner(foot(at, tall, 1.0), x, 0.0, tall, 1.0),
                corner(top(at, tall, 1.0), x, 1.0, tall, 1.0),
                corner(foot(at, tall, 0.0), x, 0.0, tall, 0.0),
                corner(top(at, tall, 1.0), x, 1.0, tall, 1.0),
                corner(top(at, tall, 0.0), x, 1.0, tall, 0.0),
            ]);
        }
        along += long;
    }
    Fall {
        center,
        sheet,
        ..Default::default()
    }
}
