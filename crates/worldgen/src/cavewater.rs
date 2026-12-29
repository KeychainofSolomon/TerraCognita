//! The water in caves, as it is drawn: lakes, streams and falls.
//!
//! Where it runs, how much and how deep is known by the cave (`delve.rs`);
//! here its surface is laid, tile by tile. It lies as level as the pull lays
//! it, runs down the beds that it has cut, and where a well opens under it
//! it falls, faster the further it has fallen.

use crate::caves::{Cave, TILE};
use crate::gravity::Pull;
use crate::patch::SurfacePoint;
use glam::DVec3;

/// Metres between points of a lake.
const STEP: f64 = 2.4;

struct Sheet<'a> {
    cave: &'a Cave,
    center: DVec3,
    like: SurfacePoint,
    points: &'a mut Vec<SurfacePoint>,
    triangles: &'a mut Vec<u16>,
}

impl Sheet<'_> {
    /// A corner: where, which way it faces, how deep the water is and which
    /// way it runs, all by the cave's own measures.
    fn corner(&mut self, at: DVec3, faces: DVec3, deep: f64, runs: DVec3) -> u16 {
        let turn =
            |v: DVec3| self.cave.ways[0] * v.x + self.cave.ways[1] * v.y + self.cave.ways[2] * v.z;
        let way = self.cave.air(at + DVec3::Z * 0.3).way;
        let dark = if way == f64::MAX {
            1.0
        } else {
            self.cave.fades(way)
        };
        let runs = turn(runs).as_vec3();
        let mut p = SurfacePoint {
            offset: (self.cave.world(at) - self.center).as_vec3().to_array(),
            normal: turn(faces).as_vec3().to_array(),
            height: (self.cave.base + at.z) as f32,
            parent_offset: [0.0, (2.0 + 0.99 * dark) as f32, 0.0],
            parent_normal: turn(faces).as_vec3().to_array(),
            river: [deep.max(0.05) as f32, runs.x, runs.y, runs.z],
            mud: 0.0,
            blown: 0.0,
            ..self.like
        };
        p.climate[2] = self.cave.wonder(at) as f32;
        self.points.push(p);
        (self.points.len() - 1) as u16
    }

    fn room(&self) -> bool {
        self.points.len() < 64_000
    }
}

/// Lays the water of a tile over its rock. `like`: a point of the rock.
pub(crate) fn pour(
    cave: &Cave,
    tile: usize,
    pull: Pull,
    center: DVec3,
    like: SurfacePoint,
    points: &mut Vec<SurfacePoint>,
    triangles: &mut Vec<u16>,
) {
    let long = TILE as f64 * cave.cell;
    let lies = cave.tiles[tile];
    let low = DVec3::from_array(std::array::from_fn(|d| {
        (f64::from(lies[d]) - crate::caves::MOUTH[d]) * long
    }));
    let holds = |p: DVec3| p.cmpge(low).all() && p.cmplt(low + long).all();
    let mut sheet = Sheet {
        cave,
        center,
        like,
        points,
        triangles,
    };
    // ---- Lakes.
    for hall in cave.halls.iter().filter(|h| h.lake > 0.0) {
        if hall.level < low.z || hall.level >= low.z + long {
            continue;
        }
        let wide = 0.94 * hall.half;
        let n = (long / STEP).ceil() as usize;
        let step = long / n as f64;
        let mut there = std::collections::HashMap::new();
        for i in 0..n {
            for j in 0..n {
                let mid = DVec3::new(
                    low.x + (i as f64 + 0.5) * step,
                    low.y + (j as f64 + 0.5) * step,
                    hall.level,
                );
                let far = (mid - hall.at).with_z(0.0).length();
                if far > wide || !sheet.room() {
                    continue;
                }
                let c = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| {
                    *there.entry((i + a, j + b)).or_insert_with(|| {
                        let p = DVec3::new(
                            low.x + (i + a) as f64 * step,
                            low.y + (j + b) as f64 * step,
                            hall.level,
                        );
                        let aside = (p - hall.at).with_z(0.0).length() / hall.half;
                        let deep = hall.lake * (1.0 - (aside / 0.86).powi(4));
                        // (What comes in goes out again: it hardly moves.)
                        sheet.corner(p, DVec3::Z, deep, DVec3::new(0.03, 0.02, 0.0))
                    })
                });
                sheet.triangles.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
                // (And from below, for whoever dives.)
                sheet.triangles.extend([c[0], c[2], c[1], c[0], c[3], c[2]]);
            }
        }
    }
    // ---- Streams, and falls down wells.
    for k in 1..cave.knots.len() {
        let mut b = cave.knots[k];
        let mut a = cave.knots[b.from];
        if b.flow <= 0.0 || !sheet.room() {
            continue;
        }
        if b.at.z > a.at.z {
            (a, b) = (
                b,
                crate::caves::Knot {
                    flow: b.flow,
                    shaft: b.shaft,
                    ..a
                },
            );
        }
        if b.shaft {
            // Where its way opens into a great room it comes from the roof of
            // that, not out of the air.
            if cave.in_hall(a.at) {
                let lip = DVec3::X * 0.42 * a.half;
                for _ in 0..120 {
                    if cave.air(a.at + lip + DVec3::Z).free <= 0.0 {
                        break;
                    }
                    a.at.z += 1.0;
                }
            }
            let falls = a.at.z - b.at.z;
            let wide = (3.2 * b.flow.powf(0.33)).clamp(0.5, 1.1 * b.half);
            // It comes over the lip on the side that it ran in from, and keeps
            // to that side. It is no plank: a curtain of strands, bent round
            // the way it leaps, that tears the further it falls (the shader
            // makes its holes).
            const ACROSS: usize = 5;
            let parts = (falls / 1.6).ceil().clamp(1.0, 60.0) as usize;
            let on = |t: f64| {
                let lip = 0.42 * (a.half + (b.half - a.half) * t);
                a.at + (b.at - a.at) * t + DVec3::X * lip
            };
            let holds_part = |n: usize| holds(on((n as f64 + 0.5) / parts as f64));
            for sheet_of in 0..2 {
                let mut last: Option<Vec<u16>> = None;
                for n in 0..=parts {
                    let own = n < parts && holds_part(n);
                    if !own && !(n > 0 && holds_part(n - 1)) {
                        last = None;
                        continue;
                    }
                    let t = n as f64 / parts as f64;
                    // As fast as the pull has made it, and spread out by the
                    // air that it falls through.
                    let fast = (2.0 * pull.get() * (t * falls + 0.3)).sqrt().min(28.0);
                    let half = 0.5 * wide * (0.8 + 1.1 * t) * [1.0, 0.6][sheet_of];
                    let down = t * falls + a.at.z;
                    let row: Vec<u16> = (0..ACROSS)
                        .map(|k| {
                            let s = k as f64 / (ACROSS - 1) as f64 * 2.0 - 1.0;
                            let frays = 1.0 + 0.22 * (down * 0.9 + 4.0 * s).sin() * s.abs();
                            let bulge = 0.35 * half * (1.0 - s * s) + 0.3 * half * sheet_of as f64;
                            let at = on(t) + DVec3::Y * s * half * frays - DVec3::X * bulge;
                            let faces = DVec3::new(-1.0, 0.7 * s, 0.0).normalize();
                            // (For a depth: how far across it one is.)
                            let across = 0.1 + (s + 1.0) * 0.5 * wide + 3.7 * sheet_of as f64;
                            sheet.corner(at, faces, across, -DVec3::Z * fast)
                        })
                        .collect();
                    if let Some(up) = &last {
                        for k in 0..ACROSS - 1 {
                            let c = [up[k], up[k + 1], row[k + 1], row[k]];
                            let front = [c[0], c[1], c[2], c[0], c[2], c[3]];
                            sheet.triangles.extend(front);
                            sheet.triangles.extend(front.iter().rev());
                        }
                    }
                    last = own.then_some(row);
                }
            }
            continue;
        }
        // (In a lake it is the lake.)
        if b.bed <= 0.0 || !holds((a.at + b.at) * 0.5) || cave.in_lake(a.at) && cave.in_lake(b.at) {
            continue;
        }
        let along = b.at - a.at;
        let level = along.with_z(0.0);
        if level.length() < 0.2 {
            continue;
        }
        let lean = (a.at.z - b.at.z).max(0.0) / level.length();
        let way = level.normalize();
        let deep = 0.8 * b.bed;
        let runs = along.normalize() * pull.rushes(deep.max(0.05), lean.max(0.002)).min(9.0);
        // Across the way it has come, at both ends, so that stretches meet.
        let before = {
            let c = cave.knots[a.from];
            let v = (a.at - c.at).with_z(0.0);
            if v.length() > 0.2 { v.normalize() } else { way }
        };
        let end = |k: &crate::caves::Knot, way: DVec3| {
            let side = DVec3::new(way.y, -way.x, 0.0) * 1.12 * k.banks.max(b.banks * 0.6);
            let mid = k.at.with_z(k.level() + 0.02);
            [mid - side, mid + side]
        };
        let ([p, q], [r, s]) = (end(&a, before), end(&b, way));
        let c = [p, r, s, q].map(|at| sheet.corner(at, DVec3::Z, deep, runs));
        sheet.triangles.extend([c[0], c[2], c[1], c[0], c[3], c[2]]);
        // (Which side is up depends on the turn of the way: both, then.)
        sheet.triangles.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
    }
}

/// The water of a flood, as one level sheet about a place, `z` by the cave's
/// own measures: its middle, its points and its triangles. The rock hides it
/// wherever there is no way for it to be: so it fills every room and passage
/// under its height by itself.
pub fn flood(
    cave: &Cave,
    z: f64,
    about: DVec3,
    like: SurfacePoint,
) -> (DVec3, Vec<SurfacePoint>, Vec<u16>) {
    const CELLS: i32 = 44;
    const WIDE: f64 = 7.0;
    let mid = DVec3::new(
        (about.x / WIDE).round() * WIDE,
        (about.y / WIDE).round() * WIDE,
        z,
    );
    let center = cave.world(mid);
    let (mut points, mut triangles) = (Vec::new(), Vec::new());
    let mut sheet = Sheet {
        cave,
        center,
        like,
        points: &mut points,
        triangles: &mut triangles,
    };
    for i in 0..=CELLS {
        for j in 0..=CELLS {
            let to = DVec3::new(f64::from(i - CELLS / 2), f64::from(j - CELLS / 2), 0.0) * WIDE;
            // (Deep, brown and going somewhere: it is a flood.)
            sheet.corner(mid + to, DVec3::Z, 3.0, DVec3::new(0.35, 0.2, 0.0));
        }
    }
    let row = CELLS as u16 + 1;
    for i in 0..CELLS as u16 {
        for j in 0..CELLS as u16 {
            let a = i * row + j;
            let (b, c, d) = (a + 1, a + row + 1, a + row);
            triangles.extend([a, d, c, a, c, b, a, c, d, a, b, c]);
        }
    }
    for p in &mut points {
        p.parent_offset[1] = 2.99;
    }
    (center, points, triangles)
}
