//! The oldest writing: what the builders gouged into cave walls, long before
//! their script was made even; and what beasts' claws left there.
//!
//! By the rules of the tongue (`docs/builders-tongue.md`, 23 to 27): deep
//! gouges, wide where the hand began and thin where it ended; no bars; loops
//! of short straight strokes. One wall, one idea, and what it names is there.
//! The drier and the more closed a cave, the more is left. Nothing marks
//! them: they are seen by the light one carries, or passed by.
//!
//! A gouge is drawn as two narrow faces that lean towards each other, dark
//! where they meet, laid on the rock's own skin.

use crate::caves::{Cause, Cave, TILE};
use crate::patch::SurfacePoint;
use crate::seed::mix;
use crate::tongue::{Line, Stroke};
use glam::{DVec3, Vec3};

/// Metres that a sign is high, and half as wide as a gouge begins.
const SIGN: f64 = 0.52;
const GOUGE: f64 = 0.040;

struct Lot(u64);

impl Lot {
    fn next(&mut self) -> f64 {
        self.0 = mix(self.0);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A stretch of wall to cut into: its middle, and which way it lies behind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub middle: DVec3,
    pub into: DVec3,
}

/// A stroke on the wall, in metres from its middle, rightwards and up; and
/// how wide it is where it begins and ends.
type Gouge = ([f64; 2], [f64; 2], f64, f64);

/// The walls of a cave that something is cut into, and what. The first is
/// writing if there is any.
pub fn sites(cave: &Cave) -> Vec<(Site, Vec<[f64; 6]>)> {
    let mut lot = Lot(mix(u64::from(cave.id.x) << 32
        ^ u64::from(cave.id.y)
        ^ 0x5c7a_7c4e));
    let (written, clawed) = match cave.cause {
        Cause::Below => (0.60, 0.10),
        Cause::Lava => (0.50, 0.35),
        Cause::Veins => (0.40, 0.10),
        Cause::Frost => (0.30, 0.30),
        Cause::Water => (0.18, 0.40),
    };
    // Whoever wrote had to get in, and beasts too.
    if cave.bore < 0.55 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut taken: Vec<DVec3> = Vec::new();
    for (chance, writing) in [(written, true), (clawed, false)] {
        if lot.next() > chance {
            continue;
        }
        let Some(site) = find(cave, &mut lot, &taken) else {
            continue;
        };
        taken.push(site.middle);
        let gouges = if writing {
            says(cave.cause, &mut lot)
        } else {
            claws(&mut lot)
        };
        out.push((
            site,
            gouges
                .into_iter()
                .map(|(a, b, wide, thin)| [a[0], a[1], b[0], b[1], wide, thin])
                .collect(),
        ));
    }
    // In their halls under the ground, on either wall, at the height of eyes.
    for hall in cave.halls.iter().filter(|h| h.shape.hewn) {
        for side in [1.0, -1.0] {
            let site = hall.shape.wall(hall, side);
            let gouges = says(cave.cause, &mut lot);
            out.push((
                Site {
                    middle: site.0,
                    into: site.1,
                },
                gouges
                    .into_iter()
                    .map(|(a, b, wide, thin)| [a[0], a[1], b[0], b[1], wide, thin])
                    .collect(),
            ));
        }
    }
    out
}

/// A wall at a hand's height, fairly flat, where no daylight comes, and
/// wholly within one tile.
fn find(cave: &Cave, lot: &mut Lot, taken: &[DVec3]) -> Option<Site> {
    let long = TILE as f64 * cave.cell;
    (0..60).find_map(|_| {
        let k = cave.knots[(lot.next() * cave.knots.len() as f64) as usize];
        if cave.fades(k.way) < 0.6 {
            return None;
        }
        let along = k.at - cave.knots[k.from].at;
        let along = DVec3::new(along.x, along.y, 0.0).normalize_or_zero();
        let side = if lot.next() < 0.5 { 1.0 } else { -1.0 };
        let into = DVec3::new(along.y, -along.x, 0.0) * side;
        let from = k.at + DVec3::Z * 1.45;
        let hits = |from: DVec3| {
            (1..120)
                .map(|n| f64::from(n) * 0.15)
                .find(|d| cave.air(from + into * *d).free < 0.0)
        };
        if cave.air(from).free < 0.3 {
            return None;
        }
        let far = hits(from)?;
        for off in [-1.1, 1.1] {
            let beside = hits(from + along * off)?;
            if (beside - far).abs() > 0.75 {
                return None;
            }
        }
        for up in [-0.5, 0.6] {
            let beside = hits(from + DVec3::Z * up)?;
            if (beside - far).abs() > 0.8 {
                return None;
            }
        }
        let middle = from + into * far;
        // Within its tile, with room on all sides.
        let clear = (0..3).all(|d| {
            let t = middle[d] / long + cave_mouth()[d];
            let off = (t - t.floor()) * long;
            (1.9..long - 1.9).contains(&off)
        });
        (clear && taken.iter().all(|t| t.distance(middle) > 6.0)).then_some(Site { middle, into })
    })
}

fn cave_mouth() -> [f64; 3] {
    crate::caves::MOUTH
}

/// What a wall says: what is there, in the first row; how many came, in the
/// second.
fn says(cause: Cause, lot: &mut Lot) -> Vec<Gouge> {
    let first = match cause {
        Cause::Water => ["water", "water drink", "stone water"],
        Cause::Below => ["crystal", "crystal light", "deep crystal"],
        Cause::Veins => ["crystal", "stone crystal", "crystal star"],
        Cause::Lava => ["fire", "stone fire", "fire sleep"],
        Cause::Frost => ["cold", "water stone", "cold water"],
    }[((lot.next() * 3.0) as usize).min(2)];
    let came = 2 + (lot.next() * 5.99) as u32;
    let mut out = Vec::new();
    for (row, text) in [first.to_string(), format!("{came} person")]
        .iter()
        .enumerate()
    {
        let Ok(line) = Line::told(text) else {
            continue;
        };
        let size = SIGN * if row == 0 { 1.25 } else { 0.9 };
        let left = -0.5 * line.long * size;
        let low = if row == 0 { 0.02 } else { -0.55 };
        for (x, sign) in &line.signs {
            // A hand on rough rock: no sign stands quite straight.
            let (tilt, lift) = (0.22 * (lot.next() - 0.5), 0.10 * (lot.next() - 0.5));
            let mut put = |p: [f64; 2]| {
                let (a, b) = (p[0] - 0.5, p[1] - 0.5);
                let shake = 0.035;
                [
                    left + (x + 0.5 + a - b * tilt + shake * (lot.next() - 0.5)) * size,
                    low + (0.5 + b + a * tilt + lift + shake * (lot.next() - 0.5)) * size,
                ]
            };
            for stroke in sign.strokes() {
                match stroke {
                    // (The bars over and under a sign came later.)
                    Stroke::Line(a, b) if a[1] > 1.0 && b[1] > 1.0 => {}
                    Stroke::Line(a, b) => out.push((put(a), put(b), GOUGE, 0.6 * GOUGE)),
                    Stroke::Wedge(a, b, broad) => {
                        out.push((put(a), put(b), (0.8 * broad * size).max(GOUGE), 0.006));
                    }
                    Stroke::Loop(m, r) => {
                        let corners: Vec<[f64; 2]> = (0..5)
                            .map(|k| {
                                let t = std::f64::consts::TAU * f64::from(k) / 5.0 + 0.4;
                                put([m[0] + r * libm::cos(t), m[1] + r * libm::sin(t)])
                            })
                            .collect();
                        for k in 0..5 {
                            out.push((corners[k], corners[(k + 1) % 5], GOUGE, 0.7 * GOUGE));
                        }
                    }
                }
            }
        }
    }
    out
}

/// Four claws, drawn down the wall once or twice.
fn claws(lot: &mut Lot) -> Vec<Gouge> {
    let mut out = Vec::new();
    for _ in 0..1 + (lot.next() * 2.0) as usize {
        let (x, y) = (1.4 * (lot.next() - 0.5), 0.35 + 0.4 * lot.next());
        let slant = 0.5 * (lot.next() - 0.5);
        for k in 0..4 {
            let from = f64::from(k) * 0.075 + x;
            let long = 0.55 + 0.35 * lot.next();
            let y = y - 0.05 * (f64::from(k) - 1.5).abs();
            out.push((
                [from, y],
                [from + slant * long, y - long],
                0.7 * GOUGE,
                0.004,
            ));
        }
    }
    out
}

/// Cuts into the skin of a tile what is cut there.
pub(crate) fn carve(
    cave: &Cave,
    tile: usize,
    center: DVec3,
    points: &mut Vec<SurfacePoint>,
    triangles: &mut Vec<u16>,
) {
    let long = TILE as f64 * cave.cell;
    for (site, gouges) in sites(cave) {
        let at: [i32; 3] =
            std::array::from_fn(|d| (site.middle[d] / long + cave_mouth()[d]).floor() as i32);
        if cave.tiles[tile] != at {
            continue;
        }
        let right = site.into.cross(DVec3::Z);
        // The skin round about, in the cave's own measures.
        let near: Vec<([DVec3; 3], u16)> = triangles
            .chunks(3)
            .filter_map(|t| {
                let p = [t[0], t[1], t[2]].map(|i| {
                    let own = &points[usize::from(i)];
                    cave.local(center + Vec3::from(own.offset).as_dvec3())
                });
                (p[0].distance(site.middle) < 4.0).then_some((p, t[0]))
            })
            .collect();
        // Straight into the wall: where it is met, and how the face lies.
        let meets = |x: f64, y: f64| -> Option<(DVec3, DVec3, u16)> {
            let from = site.middle + right * x + DVec3::Z * y - site.into * 1.6;
            near.iter()
                .filter_map(|(p, own)| {
                    let (a, b) = (p[1] - p[0], p[2] - p[0]);
                    let n = a.cross(b);
                    let d = n.dot(site.into);
                    if d.abs() < 1.0e-6 {
                        return None;
                    }
                    let t = n.dot(p[0] - from) / d;
                    let q = from + site.into * t - p[0];
                    let nn = n.length_squared();
                    let u = q.cross(b).dot(n) / nn;
                    let v = a.cross(q).dot(n) / nn;
                    let within = t > 0.0 && u >= -1.0e-6 && v >= -1.0e-6 && u + v <= 1.000_001;
                    let n = n.normalize();
                    let n = if n.dot(site.into) > 0.0 { -n } else { n };
                    within.then_some((t, (p[0] + q, n, *own)))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|m| m.1)
        };
        for [ax, ay, bx, by, wide, thin] in gouges {
            let long = (bx - ax).hypot(by - ay);
            if long < 1.0e-3 {
                continue;
            }
            let (dx, dy) = ((bx - ax) / long, (by - ay) / long);
            let parts = (long / 0.045).ceil().max(2.0) as usize;
            let mut last: Option<[u16; 4]> = None;
            for k in 0..=parts {
                let t = k as f64 / parts as f64;
                // Rounded where the hand began, run out where it ended.
                let half = (wide + (thin - wide) * t)
                    * if k == 0 { 0.45 } else { 1.0 }
                    * (1.0 + 0.16 * libm::sin(k as f64 * 2.4 + ax * 31.0));
                let (x, y) = (ax + (bx - ax) * t, ay + (by - ay) * t);
                let row = [-1.0, 0.0, 0.0, 1.0].map(|side| {
                    let (at, face, own) = meets(x - dy * half * side, y + dx * half * side)?;
                    let across = right * -dy + DVec3::Z * dx;
                    Some((at + face * 0.007, face, own, across))
                });
                if row.iter().any(Option::is_none) || points.len() + 4 > usize::from(u16::MAX) {
                    last = None;
                    continue;
                }
                let mut numbers = [0u16; 4];
                for (n, corner) in row.into_iter().flatten().enumerate() {
                    let (at, face, own, across) = corner;
                    // Each half faces the other.
                    let lean = if n < 2 { 1.25 } else { -1.25 };
                    let normal = (face + across * lean).normalize();
                    let turned = |v: DVec3| {
                        (cave.ways[0] * v.x + cave.ways[1] * v.y + cave.ways[2] * v.z).as_vec3()
                    };
                    let like = points[usize::from(own)];
                    numbers[n] = points.len() as u16;
                    points.push(SurfacePoint {
                        offset: (cave.world(at) - center).as_vec3().to_array(),
                        normal: turned(normal).to_array(),
                        parent_normal: turned(normal).to_array(),
                        blown: if n == 1 || n == 2 { 1.0 } else { 0.25 },
                        ..like
                    });
                }
                if let Some(l) = last {
                    for (a, b) in [(0, 1), (2, 3)] {
                        let four = [l[a], l[b], numbers[b], numbers[a]];
                        // Whichever way round: it is to be seen from the front.
                        triangles.extend([four[0], four[1], four[2], four[0], four[2], four[3]]);
                        triangles.extend([four[0], four[2], four[1], four[0], four[3], four[2]]);
                    }
                }
                last = Some(numbers);
            }
        }
    }
}
