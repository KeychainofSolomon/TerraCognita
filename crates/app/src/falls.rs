//! Water that falls near the camera, as sheets of its own before the rock.
//! How each one flies is followed on a thread beside the one that draws
//! (`tc_worldgen::falling_water`), the greatest first. Farther off a fall is
//! only painted on the ground.

use glam::{DVec3, Vec3};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_render::{Fall, FallCorner, Gpu, Piece, PlanetRenderer, Spray};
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
                // (The body closes behind a stone: only its face is parted.
                // But not between strands that went quite different ways.)
                let reach = if body { 3.0 * most } else { most };
                if a[r]
                    .at
                    .distance(b[r].at)
                    .max(a[r - 1].at.distance(b[r - 1].at))
                    > reach
                {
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
    let strength = sheet.over_each.max(0.2).powf(0.33) * speed / 30.0;
    let power = strength.clamp(0.2, 3.0);
    let great = ((strength - 1.6) / 1.4).clamp(0.0, 1.0);
    let away = |s: &[Spot]| (s[ROWS - 1].at - s[0].at).reject_from(up);
    let out = struck.iter().map(|s| away(s)).sum::<Vec3>();
    fall.spray = Spray {
        line: [0, 1, 2, 3].map(|k| struck[k * last / 3][ROWS - 1].at),
        away: out.normalize_or_zero(),
        // A great river's spray stands higher than its fall: as a cloud
        // over the land (Niagara's is seen from kilometres off).
        wide: (3.0 + 9.0 * power) * (1.0 + 0.6 * great),
        tall: (4.0 + 11.0 * power).min(0.6 * sheet.tall + 3.0) * (1.0 - great)
            + 1.4 * sheet.tall * great,
        // (Through the middle of it one still sees the curtain.)
        thick: (0.55 + 0.30 * power) / (3.0 + 9.0 * power) * (1.0 + 0.5 * great),
        smoke: 0.0,
    };
    fall.pieces = pieces(sheet, fall.spray.line[0]);
    fall.pieces.extend(thrown(sheet, &fall.spray, up));
    fall
}

/// What is thrown up where a fall strikes: ropes, scraps and drops out of the
/// same kit, each up and out on the bow that a thrown thing flies, and anew
/// when it is down.
fn thrown(sheet: &Sheet, spray: &Spray, up: Vec3) -> Vec<Piece> {
    let unit = |n: u64| {
        let mut h = n.wrapping_mul(0xA24B_AED4_963E_E407) ^ 0x9FB2_1C65_1E98_DF25;
        h ^= h >> 31;
        h = h.wrapping_mul(0x9FB2_1C65_1E98_DF25);
        h ^= h >> 28;
        (h & 0xFF_FFFF) as f32 / 16_777_215.0
    };
    let strip = |s: usize| &sheet.spots[s * ROWS..(s + 1) * ROWS];
    let mut out = Vec::new();
    for s in 0..sheet.strips {
        let (own, next) = (strip(s), strip((s + 1).min(sheet.strips - 1)));
        let (first, last) = (own[0], own[ROWS - 1]);
        let fallen = (first.at - last.at).dot(up);
        if first.much < 0.2 || last.much <= 0.0 || fallen < 2.0 {
            continue;
        }
        let edge = (next[0].at - strip(s.saturating_sub(1))[0].at) * 0.5;
        // How the ground pulls there is told by the fall itself: so far in so
        // many seconds.
        let pull = 2.0 * fallen / last.since.max(0.2).powi(2);
        for k in 0..(2.0 + 6.0 * first.much) as usize {
            let n = (s * 64 + k) as u64;
            // The more water and the further it fell, the higher; never
            // higher than its spray.
            let high = (0.04 + 0.16 * unit(n * 7 + 1).powi(2)) * fallen * first.much.powf(0.3);
            let high = high.clamp(0.4, spray.tall);
            let seconds = 2.0 * (2.0 * high / pull).sqrt();
            let aside = edge.normalize_or_zero() * (2.0 * unit(n * 7 + 2) - 1.0);
            let far =
                (spray.away + 0.6 * aside).normalize_or_zero() * high * (0.3 + unit(n * 7 + 3));
            let from = last.at - spray.line[0] + edge * (unit(n * 7 + 4) - 0.5);
            let top = from + 0.5 * far + up * (2.0 * high);
            let to = from + far;
            // Drops for the most part, drawn out long as they fly, and thin
            // ropes: the kit's fifth shape and its seventh. (Broad faces
            // are not thrown up: they would be seen as shards.)
            let shape = if unit(n * 7) < 0.3 { 4.0 } else { 6.0 };
            let shape = (shape + 0.05 + 0.9 * unit(n * 7 + 8)) / 7.0;
            out.push(Piece {
                way: [
                    from.extend(seconds).to_array(),
                    (from + (top - from) * (2.0 / 3.0))
                        .extend(unit(n * 7 + 5))
                        .to_array(),
                    (to + (top - to) * (2.0 / 3.0)).extend(0.0).to_array(),
                    to.extend(0.3 + 0.6 * unit(n * 7 + 6)).to_array(),
                ],
                edge: edge.normalize_or_zero().extend(2.0).to_array(),
                look: [1.0, first.much, shape, 0.0],
            });
        }
    }
    out
}

/// So many pieces a fall has at most.
const PIECES: usize = 6000;

/// The pieces that the air tears out of a sheet: some to every strand, as
/// large as the strands lie apart, each with its own place in the round.
/// `from`: where the spray's line begins, which they are counted from.
fn pieces(sheet: &Sheet, from: Vec3) -> Vec<Piece> {
    // (A number from 0 to 1 for each count.)
    let unit = |n: u64| {
        let mut h = n.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD6E8_FEB8_6659_FD93;
        h ^= h >> 32;
        h = h.wrapping_mul(0xD6E8_FEB8_6659_FD93);
        h ^= h >> 29;
        (h & 0xFF_FFFF) as f32 / 16_777_215.0
    };
    let strip = |s: usize| &sheet.spots[s * ROWS..(s + 1) * ROWS];
    // How many each strand would have: one to every length and a half of
    // itself along the way.
    let wanted: Vec<(usize, f32, Vec3)> = (0..sheet.strips)
        .map(|s| {
            let (own, next) = (strip(s), strip((s + 1).min(sheet.strips - 1)));
            let before = strip(s.saturating_sub(1));
            let edge = next[0].at - before[0].at;
            let apart = (0.5 * edge.length()).clamp(0.4, 3.0);
            let seconds = own[ROWS - 1].since;
            if own[0].much <= 0.05 || seconds < 0.4 {
                return (0, apart, edge);
            }
            let many = own[ROWS - 1].way / (1.5 * apart);
            ((many as usize).clamp(2, 24), apart, edge)
        })
        .collect();
    let all: usize = wanted.iter().map(|w| w.0).sum();
    let share = (PIECES as f32 / all.max(1) as f32).min(1.0);
    let mut out = Vec::new();
    for (s, &(many, apart, edge)) in wanted.iter().enumerate() {
        let many = (many as f32 * share) as usize;
        let own = strip(s);
        let seconds = own[ROWS - 1].since;
        // Where it is after a share of its time.
        let after = |share: f32| {
            let since = share * seconds;
            let r = own
                .partition_point(|spot| spot.since < since)
                .clamp(1, ROWS - 1);
            let (a, b) = (own[r - 1], own[r]);
            let t = ((since - a.since) / (b.since - a.since).max(1.0e-4)).clamp(0.0, 1.0);
            (a.at.lerp(b.at, t) - from, a.white + (b.white - a.white) * t)
        };
        // A bent line through four places of the way.
        let [q0, q1, q2, q3] = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].map(|share| after(share).0);
        let c1 = (-5.0 * q0 + 18.0 * q1 - 9.0 * q2 + 2.0 * q3) / 6.0;
        let c2 = (2.0 * q0 - 9.0 * q1 + 18.0 * q2 - 5.0 * q3) / 6.0;
        let edge = edge.normalize_or_zero();
        for k in 0..many {
            let n = (s * 64 + k) as u64;
            let size = apart * (0.55 + 0.6 * unit(n * 5 + 1)) * own[0].much.powf(0.3);
            out.push(Piece {
                way: [
                    q0.extend(seconds).to_array(),
                    c1.extend((k as f32 + unit(n * 5 + 2)) / many as f32)
                        .to_array(),
                    c2.extend(2.0 * apart * (unit(n * 5 + 3) - 0.5)).to_array(),
                    q3.extend(size).to_array(),
                ],
                edge: edge.extend(after(0.5).1).to_array(),
                look: [own[ROWS - 1].white, own[0].much, unit(n * 5 + 4), 0.0],
            });
        }
    }
    out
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
