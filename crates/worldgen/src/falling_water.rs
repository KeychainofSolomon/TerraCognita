//! Water that falls: how a river leaves the edge of its rock, and what
//! becomes of it on the way down.
//!
//! It is followed strip by strip across the river. Over the edge it goes with
//! the speed that a river has there, the critical one, which follows from the
//! pull and from how much comes over each metre of edge. From there on it is
//! thrown: down by the pull and on by its own speed. Where the rock stands
//! further out than it flies it strikes, loses half of its speed and goes on
//! along the rock, and may leave it again.
//!
//! It goes over the edge as clear water. The air tears it from outside, and
//! the thicker it is the longer it keeps whole: a trickle is a veil after some
//! metres, a great river is still green half way down. What strikes is white
//! at once.

use crate::rivers::Drop;
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::{DVec2, DVec3, Vec3};

/// Rows of a sheet from its edge to its foot.
pub const ROWS: usize = 44;
/// Seconds between two places of a strip while it is followed.
const TICK: f64 = 0.04;

/// A place of the falling water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// Metres from the sheet's middle.
    pub at: Vec3,
    /// Metres across the river.
    pub across: f32,
    /// Seconds since it went over the edge, and metres of its way since.
    pub since: f32,
    pub way: f32,
    /// How torn it is: from 0, clear, to 1, all white.
    pub white: f32,
    /// How much water goes there, against the river's average.
    pub much: f32,
}

/// All that falls at one place.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub center: DVec3,
    /// Strips across it; each of `ROWS` places. A strip that carries nothing
    /// is there as well, with `much` at nought.
    pub strips: usize,
    pub spots: Vec<Spot>,
    /// Where it strikes the pool, metres from the middle, and how much of it.
    pub feet: Vec<(Vec3, f32)>,
    pub tall: f32,
    /// Cubic metres a second over each metre of the edge.
    pub over_each: f32,
}

fn unit(bits: u64) -> f64 {
    (bits >> 11) as f64 / (1u64 << 53) as f64
}

/// Metres round a fall in which its water is followed.
fn reach_of(wide: f64, tall: f64) -> f64 {
    45.0 + 0.55 * wide + 0.4 * tall
}

/// Metres that so much water over each metre of an edge falls until the air
/// has torn it for the most part.
pub fn keeps_whole(over_each: f64) -> f64 {
    2.0 + 14.0 * over_each.max(0.0).sqrt()
}

/// The speed at which a river goes over an edge, in m/s.
pub fn leaves(over_each: f64, pull: f64) -> f64 {
    libm::cbrt(pull * over_each.max(0.0)).max(0.8)
}

impl Planet {
    /// The falls within so many metres of a place, those with the most water
    /// first.
    pub fn falls_near(&self, direction: DVec3, reach: f64) -> Vec<Drop> {
        let Some(rivers) = self.rivers() else {
            return Vec::new();
        };
        let mut all = rivers.falls_about(self, direction, reach);
        all.sort_by(|a, b| (b.flow * b.tall).total_cmp(&(a.flow * a.tall)));
        // (Two stretches of river tell of the same fall where they meet.)
        let mut own: Vec<Drop> = Vec::new();
        for drop in all {
            if own
                .iter()
                .all(|o| o.at.distance(drop.at) * self.radius > 25.0)
            {
                own.push(drop);
            }
        }
        own
    }

    /// Which way the water of a fall goes on, and how many metres broad it is.
    pub(crate) fn goes_on(&self, drop: &Drop) -> Option<(DVec3, f64)> {
        let up = drop.at;
        let any = up.any_orthonormal_vector();
        let round = (0..13).map(|k| {
            let a = f64::from(k) * 2.4;
            let by = 3.0 * f64::from(k).sqrt() / self.radius;
            let way = any * libm::cos(a) + up.cross(any) * libm::sin(a);
            crate::cube::unit(up + way * by)
        });
        let water = round
            .filter_map(|p| self.ground_and_water(p, 1.0).1)
            .find(|w| w.deep > 0.0 && w.lake.is_none() && w.wide > 1.0)?;
        let on = water.runs.reject_from(up).normalize_or_zero();
        (on != DVec3::ZERO).then_some((on, water.wide))
    }

    /// Follows the water of a fall. Some thousand places of the ground are
    /// asked for: not for the thread that draws.
    pub fn sheet(&self, drop: &Drop) -> Option<Sheet> {
        const FINE: f64 = 0.7;
        let up = drop.at;
        let (on, wide) = self.goes_on(drop)?;
        let side = up.cross(on);
        let over_each = drop.flow / wide;
        let pull = self.pull().get();
        let seed = mix(derive(self.seed, Subsystem::Rivers, 0xfa11) ^ drop.at.x.to_bits());
        let noise = |x: f64, k: u64| {
            crate::noise::value(DVec3::new(x, 0.37 * k as f64, 0.0), seed.wrapping_add(k))
        };
        // What stands in its way: blocks on the edge, in the wall, at the foot.
        let stones = self.outcrops_near(up, reach_of(wide, drop.tall));
        let stones: Vec<_> = (stones.into_iter())
            .chain(self.tall_near(up, reach_of(wide, drop.tall)))
            .collect();
        let step = (wide / 72.0).clamp(0.45, 3.0);
        let half = 0.5 * wide + 4.0 * step;
        let strips = (2.0 * half / step).ceil() as usize + 1;
        let reach = reach_of(wide, drop.tall);
        let many = (2.0 * reach / FINE) as usize;
        let center = up * (self.radius + drop.foot + 0.5 * drop.tall);
        // The water's face, or the ground's, at a place told along the stream
        // and across it.
        let face = |at: DVec2| {
            let to = crate::cube::unit(up + (on * at.x + side * at.y) / self.radius);
            let (ground, water) = self.ground_and_water(to, FINE);
            let deep = water.map_or(-9.0, |w| w.deep);
            (ground.value + deep.max(0.0), deep)
        };
        // ---- The edge, strip by strip: where the water's face first breaks
        // away downwards, for as far as a man is high.
        let edge: Vec<Option<(DVec2, f64)>> = (0..strips)
            .map(|s| {
                let across = s as f64 * step - half;
                let line: Vec<(f64, f64)> = (0..many)
                    .map(|k| face(DVec2::new(k as f64 * FINE - reach, across)))
                    .collect();
                let k = (1..many - 4).find(|k| {
                    line[*k].1 > 0.0
                        && line[*k].0 - line[*k + 1].0 > 0.9 * FINE
                        && line[*k].0 - line[*k + 4].0 > 2.0
                })?;
                Some((
                    DVec2::new(k as f64 * FINE - reach, across),
                    line[k].0 + 0.10,
                ))
            })
            .collect();
        // Water goes over an edge square to it, not the way the river came:
        // into a horseshoe from all its sides. So which way each strip falls
        // is told by how the edge runs there, over some strips to each side.
        let leaves_by = |s: usize| -> Option<DVec2> {
            let near = |by: isize| {
                (1..=3).find_map(|k| edge.get((s as isize + by * k) as usize).copied().flatten())
            };
            let own = edge[s]?.0;
            let (a, b) = (near(-1).map_or(own, |e| e.0), near(1).map_or(own, |e| e.0));
            let runs = b - a;
            if runs.length_squared() < 1.0e-6 {
                return Some(DVec2::X);
            }
            // (Never back upstream.)
            let out = DVec2::new(runs.y, -runs.x).normalize();
            Some(DVec2::new(out.x.max(0.25), out.y).normalize())
        };
        let mut spots = Vec::with_capacity(strips * ROWS);
        let mut feet = Vec::new();
        let none = |spots: &mut Vec<Spot>, along: f64| {
            spots.extend(std::iter::repeat_n(
                Spot {
                    at: Vec3::ZERO,
                    across: along as f32,
                    since: 0.0,
                    way: 0.0,
                    white: 1.0,
                    much: 0.0,
                },
                ROWS,
            ));
        };
        // Metres along the edge, for what is drawn on the water.
        let (mut along_edge, mut before): (f64, Option<DVec2>) = (0.0, None);
        let (mut any, mut last) = (false, false);
        // Where the pool lies: there it ends.
        let pool = drop.foot + 0.25;
        for (s, own_edge) in edge.iter().enumerate() {
            let across = s as f64 * step - half;
            if let Some((own, _)) = *own_edge {
                along_edge += before.map_or(step, |b: DVec2| b.distance(own).max(0.5 * step));
                before = Some(own);
            } else {
                along_edge += step;
            }
            // More goes over where the edge is lower: in tongues, with bare
            // rock here and there between them; least at the banks.
            let bank = 1.0 - (2.0 * across / wide).abs().min(1.0).powi(6);
            let tongues = 1.0
                + 0.9 * noise(across / (0.16 * wide).max(3.0), 1)
                + 0.7 * noise(across / 2.6, 2)
                - 0.25 / (0.3 + over_each);
            let much = (bank * tongues).clamp(0.0, 2.2);
            let (Some((lip, from)), Some(out), true) = (*own_edge, leaves_by(s), much > 0.05)
            else {
                last = false;
                none(&mut spots, along_edge);
                continue;
            };
            let aside = DVec2::new(-out.y, out.x);
            // What lies before it, the way it falls.
            let far = (1.1 * drop.tall + 30.0).min(reach);
            let before_it: Vec<f64> = (0..(far / FINE) as usize + 3)
                .map(|k| face(lip + out * ((k as f64 - 2.0) * FINE)).0)
                .collect();
            let at = |x: f64| {
                let q = (x / FINE + 2.0).clamp(0.0, before_it.len() as f64 - 1.001);
                let (k, t) = (q as usize, q.fract());
                let (a, b) = (before_it[k], before_it[k + 1]);
                (a + (b - a) * t, (b - a) / FINE)
            };
            let q = over_each * much;
            let whole = keeps_whole(q);
            // Metres from the edge the way it falls, and metres over the sea.
            let mut p = DVec2::new(0.0, from);
            let mut v = DVec2::new(leaves(q, pull) * (1.0 + 0.15 * noise(across / 1.7, 3)), 0.0);
            let (mut way, mut torn, mut since) = (0.0, 0.0f64, 0.0);
            let place = |p: DVec2, s: f64| {
                let flat = lip + out * p.x + aside * s;
                let to = up + (on * flat.x + side * flat.y) / self.radius;
                to.normalize() * (self.radius + p.y)
            };
            // Metres that it has been pushed aside, and how fast it goes that way.
            let (mut s_off, mut vs) = (0.0, 0.0);
            let mut track = vec![(p, 0.0, 0.0, 0.0, 0.0)];
            for _ in 0..700 {
                v.y -= pull * TICK;
                // (Drops are held by the air at some 40 m/s and less.)
                v *= 1.0 - (TICK * torn * v.length() * 0.004).min(0.5);
                let to = p + v * TICK;
                let (bed, slope) = at(to.x);
                let (bed, struck) = (bed + 0.12, to.y < bed + 0.12);
                way += v.length() * TICK;
                since += TICK;
                torn += v.length() * TICK / whole;
                p = to;
                s_off += vs * TICK;
                vs *= 0.985;
                // A stone parts it: what comes against it goes on along it.
                let off = |p: DVec2, s: f64| {
                    let pos = place(p, s);
                    (stones.iter()).fold(f64::MAX, |off, o| off.min(o.off(pos)))
                };
                let clear = if stones.is_empty() {
                    1.0
                } else {
                    off(p, s_off)
                };
                if clear < 0.18 {
                    const E: f64 = 0.12;
                    let n = DVec3::new(
                        off(p + DVec2::X * E, s_off) - off(p - DVec2::X * E, s_off),
                        off(p + DVec2::Y * E, s_off) - off(p - DVec2::Y * E, s_off),
                        off(p, s_off + E) - off(p, s_off - E),
                    )
                    .normalize_or(DVec3::X);
                    // (Dead against its top it goes the way it lay from the
                    // middle of the stream, and never stays there.)
                    let n = (n + DVec3::Z * 0.15 * across.signum()).normalize();
                    let push = n * (0.18 - clear);
                    p += DVec2::new(push.x, push.y);
                    s_off += push.z;
                    let fast = DVec3::new(v.x, v.y, vs);
                    let on = (fast - n * fast.dot(n).min(0.0)) * 0.97;
                    torn += 0.05 * (fast.length() - on.length()).max(0.0);
                    (v, vs) = (DVec2::new(on.x, on.y), on.z);
                }
                if struck {
                    p.y = bed;
                    // Along the rock it keeps what speed it has that way.
                    let along = DVec2::new(1.0, slope).normalize();
                    // (What comes down hard on a ledge shoots out over it:
                    // a third of its speed is turned, and it falls again.)
                    let keeps = v.dot(along).max(0.35 * v.length()).max(0.4);
                    torn += 0.06 * (v.length() - keeps).max(0.0);
                    v = along * (keeps * 0.96);
                }
                // Down in the pool. (From a ledge it runs on and falls again.)
                let down = p.y <= pool;
                track.push((p, since, way, torn, s_off));
                if down || p.x > far - 2.0 {
                    break;
                }
            }
            let low = p.y;
            if from - low < 0.4 * drop.tall.min(12.0) {
                none(&mut spots, along_edge);
                last = false;
                continue;
            }
            any = true;
            // Rows lie at even shares of the way from its edge to the pool,
            // so that those of one strip lie beside those of the next: none
            // aslant, none folded over, and no gap where one came down sooner.
            // What a strand does not reach it has no water for.
            let bottom = pool.max(from - 1.3 * drop.tall).min(from - 1.0);
            let mut k = 0;
            let strip = (0..ROWS).map(|r| {
                let high = from - (from - bottom) * r as f64 / (ROWS - 1) as f64;
                let reached = high >= low - 0.5;
                while k + 2 < track.len() && track[k + 1].0.y > high {
                    k += 1;
                }
                let (a, b) = (track[k], track[(k + 1).min(track.len() - 1)]);
                let t = ((a.0.y - high) / (a.0.y - b.0.y).max(1.0e-6)).clamp(0.0, 1.0);
                Spot {
                    at: (place(a.0.lerp(b.0, t), a.4 + (b.4 - a.4) * t) - center).as_vec3(),
                    across: along_edge as f32,
                    since: (a.1 + (b.1 - a.1) * t) as f32,
                    way: (a.2 + (b.2 - a.2) * t) as f32,
                    white: (1.0 - libm::exp(-(a.3 + (b.3 - a.3) * t))) as f32,
                    much: if reached { much as f32 } else { 0.0 },
                }
            });
            spots.extend(strip);
            if (unit(mix(seed ^ s as u64)) < 0.7 || !last) && much > 0.2 {
                feet.push(((place(p, s_off) - center).as_vec3(), much as f32));
            }
            last = true;
        }
        any.then_some(Sheet {
            center,
            strips,
            spots,
            feet,
            tall: drop.tall as f32,
            over_each: over_each as f32,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gravity::EARTH;

    /// The thicker the water, the faster it leaves and the longer it keeps;
    /// under a weaker pull it leaves more slowly.
    #[test]
    fn thick_water_keeps_longer() {
        assert!(keeps_whole(20.0) > 3.0 * keeps_whole(1.0));
        assert!(leaves(20.0, 9.0) > 2.0 * leaves(1.0, 9.0));
        assert!(leaves(5.0, 1.6) < leaves(5.0, 9.0));
        // The greatest falls on Earth leave with some 5 m/s.
        assert!((3.0..7.0).contains(&leaves(16.0, 9.0)));
    }

    /// Real falls: they come down, stand clear of the rock for a good part of
    /// their way, take as long as falling takes, and are whiter at the foot.
    #[test]
    fn water_falls_free_of_the_rock() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, EARTH);
        let rivers = planet.rivers().expect("rivers");
        let (mut seen, mut clear, mut all) = (0, 0, 0);
        let (mut folded, mut faces) = (0, 0);
        for (foot, ..) in rivers
            .falls(&planet, 60.0, |_| true)
            .into_iter()
            .step_by(23)
        {
            let Some(drop) = planet.falls_near(foot, 150.0).first().copied() else {
                continue;
            };
            let began = std::time::Instant::now();
            let Some(sheet) = planet.sheet(&drop) else {
                continue;
            };
            seen += 1;
            let up = sheet.center.normalize().as_vec3();
            println!(
                "{:.0} m, {:.0} m3/s, {:.1} over each metre: {} strips, {} feet, {:.2} s",
                drop.tall,
                drop.flow,
                sheet.over_each,
                sheet.strips,
                sheet.feet.len(),
                began.elapsed().as_secs_f64()
            );
            assert_eq!(sheet.spots.len(), sheet.strips * ROWS);
            assert_eq!(Some(&sheet), planet.sheet(&drop).as_ref());
            // No face of it turned over against the one above it.
            for s in 1..sheet.strips {
                let strip = |s: usize| &sheet.spots[s * ROWS..(s + 1) * ROWS];
                let (a, b) = (strip(s - 1), strip(s));
                if a[0].much <= 0.0 || b[0].much <= 0.0 {
                    continue;
                }
                let looks = |r: usize| (b[r].at - a[r].at).cross(a[r + 1].at - a[r].at);
                for r in 1..ROWS - 1 {
                    faces += 1;
                    folded += usize::from(looks(r).dot(looks(r - 1)) < 0.0);
                }
            }
            for strip in sheet.spots.chunks(ROWS).filter(|s| s[0].much > 0.0) {
                let (a, b) = (strip[0], strip[ROWS - 1]);
                let fell = f64::from((a.at - b.at).dot(up));
                assert!(fell > 1.0 && b.white > a.white && b.since > 0.3);
                // No faster than falling free.
                let free = (2.0 * fell / planet.pull().get()).sqrt();
                assert!(f64::from(b.since) > 0.95 * free);
                for spot in strip.iter().step_by(6) {
                    let pos = sheet.center + spot.at.as_dvec3();
                    let to = pos.normalize();
                    let over = pos.length() - planet.radius - planet.height(to, 0.7).value;
                    all += 1;
                    clear += usize::from(over > 1.0);
                }
            }
        }
        println!("{clear} of {all} places more than a metre clear of the rock, {seen} falls");
        println!("{folded} of {faces} faces of the sheets are folded over");
        assert!(folded * 100 < faces);
        assert!(seen > 4 && clear * 5 > all);
    }
}
