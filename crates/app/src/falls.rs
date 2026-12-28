//! Water that falls near the camera, as sheets of its own before the rock.
//! How each one flies is followed on a thread beside the one that draws
//! (`tc_worldgen::falling_water`), the greatest first. Farther off a fall is
//! only painted on the ground.

use glam::{DVec3, Vec3};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_render::{Fall, FallCorner, Gpu, PlanetRenderer, Spray};
use tc_worldgen::Planet;
use tc_worldgen::falling_water::{ROWS, Sheet, Spot};
use tc_worldgen::rivers::Drop;

/// Metres within which falls are drawn so, and beyond which they are let go.
/// (`planet.wgsl` paints them on the ground from `SHEETS_END` on.)
const REACH: f64 = 1600.0;
const KEPT: f64 = 1900.0;
/// Metres to go before it is looked again what is near.
const STEP: f64 = 120.0;
/// So many at once, and no more.
const MOST: usize = 24;

enum Told {
    One(DVec3, Box<Fall>),
    /// All near that place are made.
    All(DVec3),
}

#[derive(Default)]
pub struct Falls {
    /// Where each is, from the planet's middle.
    known: Vec<(u64, DVec3)>,
    names: u64,
    looking: Option<Receiver<Told>>,
    done_at: Option<DVec3>,
}

/// The corners of a sheet: two layers of water, one a little before the
/// other, and behind them its body, which is whole wherever water goes; and
/// its spray.
pub fn corners(sheet: &Sheet) -> Fall {
    let mut fall = Fall {
        center: sheet.center,
        ..Default::default()
    };
    let up = sheet.center.normalize().as_vec3();
    for (layer, out) in [(2.0f32, 0.0f32), (0.0, 0.0), (1.0, 0.35)] {
        let body = layer > 1.5;
        for s in 1..sheet.strips {
            let strip = |s: usize| &sheet.spots[s * ROWS..(s + 1) * ROWS];
            let (a, b) = (strip(s - 1), strip(s));
            // Nothing spans the bare rock between two tongues, nor two that
            // left the edge far from each other.
            let bare = a[0].much <= 0.0 || b[0].much <= 0.0;
            if bare || a[0].at.distance(b[0].at) > 12.0 {
                continue;
            }
            let corner = |strip: &[Spot], r: usize| {
                let (spot, last) = (strip[r], strip[ROWS - 1]);
                let away = (last.at - strip[0].at).reject_from(up).normalize_or_zero();
                FallCorner {
                    // (The body keeps a hand's breadth behind the face, and
                    // so before the rock.)
                    at: (spot.at
                        + away
                            * if body {
                                -0.08
                            } else {
                                out * (0.3 + spot.since)
                            })
                    .to_array(),
                    on: [spot.across, spot.since, spot.way, spot.white],
                    much: [spot.much, layer],
                }
            };
            // (Nor does it close at once below a stone that has parted it.)
            let most = 4.0 * (b[0].across - a[0].across).abs() + 4.0;
            for r in 1..ROWS {
                // (The body closes behind a stone: only its face is parted.)
                if !body && a[r].at.distance(b[r].at) > most {
                    continue;
                }
                let (p, q) = (corner(a, r - 1), corner(b, r - 1));
                let (m, n) = (corner(a, r), corner(b, r));
                fall.sheet.extend([p, m, q, q, m, n]);
            }
        }
    }
    // What strikes hard throws up much, and high, and forwards.
    let struck: Vec<&[Spot]> = (sheet.spots.chunks(ROWS))
        .filter(|s| s[0].much > 0.2)
        .collect();
    let Some(last) = struck.len().checked_sub(1) else {
        return fall;
    };
    let speed = (2.0 * 9.0 * sheet.tall).sqrt();
    let power = (sheet.over_each.max(0.2).powf(0.33) * speed / 30.0).clamp(0.2, 3.0);
    let away = |s: &[Spot]| (s[ROWS - 1].at - s[0].at).reject_from(up);
    let out = struck.iter().map(|s| away(s)).sum::<Vec3>();
    fall.spray = Spray {
        line: [0, 1, 2, 3].map(|k| struck[k * last / 3][ROWS - 1].at),
        away: out.normalize_or_zero(),
        wide: 3.0 + 9.0 * power,
        tall: (4.0 + 11.0 * power).min(0.6 * sheet.tall + 3.0),
        // (Through the middle of it one still sees the curtain.)
        thick: (0.55 + 0.30 * power) / (3.0 + 9.0 * power),
    };
    fall
}

fn place(planet: &Planet, drop: &Drop) -> DVec3 {
    drop.at * (planet.radius + drop.foot + 0.5 * drop.tall)
}

impl Falls {
    /// Forgets all, for another world.
    pub fn clear(&mut self, renderer: &mut PlanetRenderer) {
        for (name, _) in self.known.drain(..) {
            renderer.remove_fall(name);
        }
        (self.looking, self.done_at) = (None, None);
    }

    pub fn settled(&self, camera: DVec3) -> bool {
        self.looking.is_none() && self.done_at.is_some_and(|at| at.distance(camera) < STEP)
    }

    /// Takes what is finished, lets go what is far, and looks around anew
    /// after some steps. `open`: whether the camera is under the sky.
    pub fn update(
        &mut self,
        gpu: &Gpu,
        renderer: &mut PlanetRenderer,
        planet: &Planet,
        camera: DVec3,
        open: bool,
    ) {
        while let Some(looking) = &self.looking {
            match looking.try_recv() {
                Ok(Told::One(at, fall)) => {
                    self.names += 1;
                    renderer.add_fall(gpu, self.names, &fall);
                    self.known.push((self.names, at));
                }
                Ok(Told::All(at)) => self.done_at = Some(at),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => self.looking = None,
            }
        }
        let far = |k: &mut (u64, DVec3)| k.1.distance(camera) > KEPT;
        for (name, _) in self.known.extract_if(.., far) {
            renderer.remove_fall(name);
        }
        let stays = self.done_at.is_some_and(|at| at.distance(camera) < STEP);
        if self.looking.is_some() || stays {
            return;
        }
        if !open || camera.length() - planet.radius > 12_000.0 {
            self.done_at = Some(camera);
            return;
        }
        let (tell, hear) = channel();
        self.looking = Some(hear);
        let planet = planet.clone();
        let known: Vec<DVec3> = self.known.iter().map(|k| k.1).collect();
        std::thread::spawn(move || {
            let near = planet.falls_near(camera.normalize(), REACH);
            let new = near.iter().take(MOST).filter(|drop| {
                let at = place(&planet, drop);
                known.iter().all(|k| k.distance(at) > 25.0)
            });
            for drop in new {
                let Some(sheet) = planet.sheet(drop) else {
                    continue;
                };
                let fall = Box::new(corners(&sheet));
                // (Whoever asked may be gone.)
                if tell.send(Told::One(place(&planet, drop), fall)).is_err() {
                    return;
                }
            }
            let _ = tell.send(Told::All(camera));
        });
    }
}
