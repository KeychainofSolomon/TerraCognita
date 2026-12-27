//! One painted skin for a whole beast, as creatures had in the games this is
//! after: a single small picture that lies over all of it, once.
//!
//! What was looked up (Morrowind's makers of new content; King's Field;
//! Queen's Domain), and what follows from it here:
//!
//! - **It is not a pattern repeated.** Every spot is painted for the place it
//!   lies on, so the paint can follow the body.
//! - **It draws the body.** Light from above, dark where parts meet, dirt in
//!   what is hollow: all of it is in the picture.
//! - **It suggests.** Scales are drawn here and lost there. What is drawn
//!   everywhere is wallpaper.
//! - **One size of dot over all of it,** from the skull to the claws, and the
//!   dots are seen: nothing is smoothed.
//! - **It is muddy.** All values lie in the darker half, warm runs into cool
//!   and cool into warm, and nothing is clean.

use super::{ALONG, AROUND, Beast, Hide, few, smooth};
use crate::seed::mix;
use glam::{Vec2, Vec3};

/// How a beast is painted.
#[derive(Clone, Copy)]
pub struct Paint<'a> {
    /// Dots along the side of its skin. A large beast has a larger one, so
    /// that the dots of all beasts are about as large where they stand side
    /// by side.
    pub side: usize,
    /// How wide its scales are, in metres. What else is painted, stains and
    /// shadows, is in keeping with them.
    pub plates: f32,
    /// Marks under the dirt, laid out as `marks` does, and their dye.
    pub marks: Option<(&'a [f32], Vec3)>,
    /// How clean it keeps itself: at 1 no dirt runs down it, and stains and
    /// the warm and cool of old paint hardly show.
    pub clean: f32,
}

/// A skin, and where on it the corners of every face of its beast lie, in
/// dots.
#[derive(Clone)]
pub struct Skin {
    pub side: usize,
    pub dots: Vec<Vec3>,
    pub at: Vec<[Vec2; 3]>,
}

/// A piece of the skin that hangs together.
struct Piece {
    /// Its faces: which each is, and its corners.
    triangles: Vec<(usize, [usize; 3])>,
    corners: Vec<usize>,
    /// Which part of the body it is of: a part may lie in several pieces.
    part: usize,
    /// Where it begins, laid flat: a long piece is cut in lengths.
    low: Vec2,
    /// Its size in metres, laid flat.
    size: Vec2,
}

fn lot(p: [i32; 3], salt: u64) -> f32 {
    let k = (p[0] as u32 as u64) ^ ((p[1] as u32 as u64) << 21) ^ ((p[2] as u32 as u64) << 42);
    (mix(k ^ (salt << 56)) >> 40) as f32 / (1u64 << 24) as f32
}

/// Soft noise in space from 0 to 1, `size` metres from bump to bump.
fn cloud(p: Vec3, size: f32, salt: u64) -> f32 {
    let q = p / size;
    let f = q.floor();
    let t = q - f;
    let t = t * t * (Vec3::splat(3.0) - 2.0 * t);
    let i = [f.x as i32, f.y as i32, f.z as i32];
    let mut sum = 0.0;
    for n in 0..8 {
        let (a, b, c) = (n & 1, n >> 1 & 1, n >> 2 & 1);
        let w = |on: i32, t: f32| if on == 1 { t } else { 1.0 - t };
        sum += lot([i[0] + a, i[1] + b, i[2] + c], salt) * w(a, t.x) * w(b, t.y) * w(c, t.z);
    }
    sum
}

/// Scales in space, about `size` metres wide: how near a spot is to the seam
/// between two (0 on it), how far up on its own scale it lies, and that
/// scale's lot. The same scale runs on over a joint from one part of the
/// body to the next.
fn scale(p: Vec3, size: f32) -> (f32, f32, f32) {
    let q = p / size;
    let f = q.floor();
    let (mut first, mut second) = (f32::MAX, f32::MAX);
    let (mut up, mut own) = (0.0, 0.0);
    for n in 0..27 {
        let i = [
            f.x as i32 + n % 3 - 1,
            f.y as i32 + n / 3 % 3 - 1,
            f.z as i32 + n / 9 - 1,
        ];
        let mid =
            Vec3::from(i.map(|v| v as f32)) + Vec3::new(lot(i, 11), lot(i, 12), lot(i, 13)) * 0.9;
        let far = q.distance(mid);
        if far < first {
            (second, first) = (first, far);
            (up, own) = (q.y - mid.y, lot(i, 14));
        } else if far < second {
            second = far;
        }
    }
    (second - first, up, own)
}

impl Beast {
    /// What hangs together, laid flat in metres. The places its makers gave
    /// it on its hide are stretched until they measure what the body does.
    fn pieces(&self) -> (Vec<Piece>, Vec<Vec2>) {
        let mut root: Vec<usize> = (0..self.corners.len()).collect();
        fn find(root: &mut [usize], mut k: usize) -> usize {
            while root[k] != k {
                root[k] = root[root[k]];
                k = root[k];
            }
            k
        }
        for t in self.triangles.chunks_exact(3) {
            let a = find(&mut root, t[0] as usize);
            for k in &t[1..] {
                let b = find(&mut root, *k as usize);
                root[b] = a;
            }
        }
        let mut which = std::collections::HashMap::new();
        let mut pieces: Vec<Piece> = Vec::new();
        for (face, t) in self.triangles.chunks_exact(3).enumerate() {
            let r = find(&mut root, t[0] as usize);
            let n = *which.entry(r).or_insert_with(|| {
                pieces.push(Piece {
                    part: pieces.len(),
                    triangles: Vec::new(),
                    corners: Vec::new(),
                    low: Vec2::ZERO,
                    size: Vec2::ZERO,
                });
                pieces.len() - 1
            });
            let t = [t[0], t[1], t[2]].map(|k| k as usize);
            pieces[n].triangles.push((face, t));
            pieces[n].corners.extend(t);
        }
        let mut flat = vec![Vec2::ZERO; self.corners.len()];
        for piece in &mut pieces {
            piece.corners.sort_unstable();
            piece.corners.dedup();
            // How many metres one step across and one along are, on average.
            let (mut u, mut v, mut area) = (0.0, 0.0, 0.0);
            for (_, t) in &piece.triangles {
                let c = t.map(|k| self.corners[k]);
                let (e, f) = (c[1].at - c[0].at, c[2].at - c[0].at);
                let d = |k: usize| Vec2::from(c[k].on_hide) - Vec2::from(c[0].on_hide);
                let (p, q) = (d(1), d(2));
                let det = p.perp_dot(q);
                if det.abs() < 1e-9 {
                    continue;
                }
                let a = e.cross(f).length();
                u += a * ((e * q.y - f * p.y) / det).length();
                v += a * ((f * p.x - e * q.x) / det).length();
                area += a;
            }
            let by = if area > 0.0 {
                Vec2::new(u, v) / area
            } else {
                Vec2::ZERO
            };
            let laid = |k: usize| Vec2::from(self.corners[k].on_hide) * by;
            let low = piece
                .corners
                .iter()
                .map(|k| laid(*k))
                .fold(Vec2::MAX, Vec2::min);
            for k in &piece.corners {
                flat[*k] = laid(*k) - low;
                piece.size = piece.size.max(flat[*k]);
            }
        }
        // What is long is cut across, so that it lies closer on the skin.
        const LONG: f32 = 0.85;
        let mut cut: Vec<Piece> = Vec::new();
        for piece in pieces {
            let many = (piece.size.y / LONG).ceil().max(1.0);
            for n in 0..many as usize {
                let faces: Vec<(usize, [usize; 3])> = piece
                    .triangles
                    .iter()
                    .filter(|(_, t)| {
                        let mid = t.map(|k| flat[k].y).iter().sum::<f32>() / 3.0;
                        ((mid / piece.size.y.max(1e-6) * many) as usize).min(many as usize - 1) == n
                    })
                    .copied()
                    .collect();
                let on = || faces.iter().flat_map(|(_, t)| t.map(|k| flat[k]));
                let low = on().fold(Vec2::MAX, Vec2::min);
                let high = on().fold(Vec2::MIN, Vec2::max);
                if faces.is_empty() {
                    continue;
                }
                cut.push(Piece {
                    part: piece.part,
                    triangles: faces,
                    corners: piece.corners.clone(),
                    low,
                    size: high - low,
                });
            }
        }
        (cut, flat)
    }

    /// Lays the pieces out on the skin, the tallest first, in rows. Returns
    /// the corner of each and how many dots there are to the metre, or
    /// nothing if they do not fit.
    fn laid_out(pieces: &[Piece], dense: f32, side: usize) -> Option<Vec<[usize; 4]>> {
        let boxes: Vec<[usize; 2]> = pieces
            .iter()
            .map(|p| [p.size.x, p.size.y].map(|m| ((m * dense).ceil() as usize + 1).max(2)))
            .collect();
        let mut order: Vec<usize> = (0..pieces.len()).collect();
        order.sort_by_key(|k| std::cmp::Reverse((boxes[*k][1], *k)));
        let (mut x, mut y, mut high) = (0, 0, 0);
        let mut out = vec![[0; 4]; pieces.len()];
        for k in order {
            let [w, h] = boxes[k];
            if w > side {
                return None;
            }
            if x + w > side {
                (x, y, high) = (0, y + high, 0);
            }
            if y + h > side {
                return None;
            }
            out[k] = [x, y, w, h];
            x += w;
            high = high.max(h);
        }
        Some(out)
    }

    /// Paints it.
    pub fn painted(&self, paint: Paint) -> Skin {
        let (side, plates) = (paint.side, paint.plates);
        let (pieces, flat) = self.pieces();
        let mut dense = 400.0f32;
        let boxes = loop {
            if let Some(b) = Self::laid_out(&pieces, dense, side) {
                break b;
            }
            dense *= 0.98;
        };
        // Which way each corner looks, smoothed over its piece.
        let mut looks = vec![Vec3::ZERO; self.corners.len()];
        let place = |k: usize| self.corners[k].at;
        for piece in &pieces {
            let mid =
                piece.corners.iter().map(|k| place(*k)).sum::<Vec3>() / piece.corners.len() as f32;
            let mut out = 0.0;
            for (_, t) in &piece.triangles {
                let n = (place(t[1]) - place(t[0])).cross(place(t[2]) - place(t[0]));
                out += n.dot(place(t[0]) - mid);
                for k in t {
                    looks[*k] += n;
                }
            }
            for k in &piece.corners {
                looks[*k] = (looks[*k] * out.signum()).normalize_or(Vec3::Y);
            }
        }
        // Spots strewn over the whole body, to tell how much stands around a
        // place.
        // And what colour that is, and of which part.
        let mut part = vec![0; self.triangles.len() / 3];
        for piece in &pieces {
            for (face, _) in &piece.triangles {
                part[*face] = piece.part;
            }
        }
        let mut strewn: Vec<(Vec3, Vec3, usize)> = Vec::new();
        for (n, t) in self.triangles.chunks_exact(3).enumerate() {
            let c = [0, 1, 2].map(|k| place(t[k] as usize));
            let area = 0.5 * (c[1] - c[0]).cross(c[2] - c[0]).length();
            let many = (area / (0.36 * plates * plates)).ceil().min(60.0) as i32;
            for k in 0..many {
                let (a, b) = (lot([n as i32, k, 0], 21), lot([n as i32, k, 1], 22));
                let (a, b) = if a + b > 1.0 {
                    (1.0 - a, 1.0 - b)
                } else {
                    (a, b)
                };
                let on = |v: [Vec3; 3]| v[0] + (v[1] - v[0]) * a + (v[2] - v[0]) * b;
                let ink = [0, 1, 2].map(|k| self.corners[t[k] as usize].tint);
                // Horn, teeth and eyes do not run into the skin.
                let skin = !matches!(
                    self.corners[t[0] as usize].hide,
                    Hide::Horn | Hide::Bare | Hide::Eye
                );
                strewn.push((on(c), on(ink), if skin { part[n] } else { usize::MAX }));
            }
        }
        let near = 3.2 * plates;
        let cell = |p: Vec3| {
            let q = (p / near).floor();
            [q.x as i32, q.y as i32, q.z as i32]
        };
        let mut cells: std::collections::HashMap<[i32; 3], Vec<(Vec3, Vec3, usize)>> =
            std::collections::HashMap::new();
        for p in &strewn {
            cells.entry(cell(p.0)).or_default().push(*p);
        }
        // How deep in a hollow a spot lies; and the colour of what other parts
        // of the body come close to it, with how much of all that is near it
        // is theirs.
        let hollow = |p: Vec3, n: Vec3, part: usize| {
            let c = cell(p);
            let mut sum = 0.0;
            let (mut own, mut theirs, mut ink) = (1e-6f32, 0.0f32, Vec3::ZERO);
            for k in 0..27 {
                let at = [c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1];
                for (q, tint, of) in cells.get(&at).into_iter().flatten() {
                    let d = *q - p;
                    let far = d.length();
                    let close = (1.0 - far / near).max(0.0).powi(2);
                    if *of == part {
                        own += close;
                    } else if *of != usize::MAX {
                        theirs += close;
                        ink += *tint * close;
                    }
                    if far > 0.008 && far < near {
                        // Only what stands up before it takes its light.
                        let up = (d / far).dot(n) - 0.18;
                        sum += up.max(0.0) * (1.0 - far / near);
                    }
                }
            }
            let ink = ink / theirs.max(1e-6);
            (1.0 - (-sum * 0.075).exp(), ink, theirs / (own + theirs))
        };

        let mut dots = vec![Vec3::ZERO; side * side];
        let mut at = vec![[Vec2::ZERO; 3]; self.triangles.len() / 3];
        let mut inked = vec![false; side * side];
        for (piece, [x0, y0, w, h]) in pieces.iter().zip(boxes) {
            let base = Vec2::new(x0 as f32 + 0.5, y0 as f32 + 0.5);
            for (face, t) in &piece.triangles {
                at[*face] = t.map(|k| base + (flat[k] - piece.low) * dense);
            }
            for y in y0..y0 + h {
                for x in x0..x0 + w {
                    let spot = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    // The face it lies on, or lies nearest to.
                    let mut best = (f32::MIN, [0; 3], Vec3::ZERO);
                    for (face, t) in &piece.triangles {
                        let c = at[*face];
                        let area = (c[1] - c[0]).perp_dot(c[2] - c[0]);
                        let b = if area.abs() < 1e-6 {
                            Vec3::splat(1.0 / 3.0) - Vec3::splat(9.0)
                        } else {
                            let a = (c[1] - spot).perp_dot(c[2] - spot) / area;
                            let b = (c[2] - spot).perp_dot(c[0] - spot) / area;
                            Vec3::new(a, b, 1.0 - a - b)
                        };
                        if b.min_element() > best.0 {
                            best = (b.min_element(), *t, b);
                        }
                    }
                    let (_, t, b) = best;
                    let b = b.clamp(Vec3::ZERO, Vec3::ONE);
                    let b = if b.element_sum() > 0.0 {
                        b / b.element_sum()
                    } else {
                        Vec3::splat(1.0 / 3.0)
                    };
                    let mixed = |v: [Vec3; 3]| v[0] * b.x + v[1] * b.y + v[2] * b.z;
                    let p = mixed(t.map(place));
                    let n = mixed(t.map(|k| looks[k])).normalize_or(Vec3::Y);
                    let tint = mixed(t.map(|k| self.corners[k].tint));
                    // Where two parts of the body meet, the paint of each
                    // runs over into the other: there is no edge.
                    let (deep, other, share) = hollow(p, n, piece.part);
                    // But what is small, as an eyelid, keeps its own.
                    let runs =
                        matches!(self.corners[t[0]].hide, Hide::Horn | Hide::Bare | Hide::Eye)
                            || piece.size.max_element() < 3.5 * plates;
                    let tint = if runs {
                        tint
                    } else {
                        tint.lerp(other, 0.92 * smooth(0.0, 0.62, share) * (1.0 - paint.clean))
                    };
                    // Spots that were laid by hand, with rims that wander.
                    let tint = self.dabs.iter().fold(tint, |tint, d| {
                        let far = p.distance(d.at) / d.half;
                        if far > 1.6 {
                            return tint;
                        }
                        let far = far + 0.7 * (cloud(p, d.half * 0.7, 41) - 0.5);
                        tint.lerp(d.ink, 0.94 * smooth(1.08, 0.86, far))
                    });
                    let tint = self.strokes.iter().fold(tint, |tint, l| {
                        let way = l.ends[1] - l.ends[0];
                        let on = (p - l.ends[0]).dot(way) / way.length_squared().max(1e-9);
                        let near = l.ends[0] + way * on.clamp(0.0, 1.0);
                        let far = p.distance(near) / l.half;
                        if far > 1.6 {
                            return tint;
                        }
                        let far = far + 0.5 * (cloud(p, l.half * 1.6, 43) - 0.5);
                        tint.lerp(l.ink, 0.94 * smooth(1.12, 0.82, far))
                    });
                    let marks = paint.marks.map(|(marks, dye)| {
                        let on = mixed(t.map(|k| Vec3::from(self.corners[k].on_marks)));
                        let i = (on.x * AROUND as f32) as usize % AROUND;
                        let j = ((on.y * ALONG as f32) as usize).min(ALONG - 1);
                        (on.z * marks[j * AROUND + i], dye)
                    });
                    let hide = self.corners[t[0]].hide;
                    let along = piece.low.y + (y - y0) as f32 / dense;
                    let across = piece.low.x + (x - x0) as f32 / dense;
                    inked[y * side + x] = !matches!(hide, Hide::Bare | Hide::Eye);
                    dots[y * side + x] = if hide == Hide::Bare {
                        tint
                    } else if hide == Hide::Eye {
                        eye_of(p, n, tint)
                    } else {
                        spot_of(
                            p,
                            n,
                            tint,
                            hide,
                            (across, along),
                            deep,
                            plates,
                            marks,
                            1.0 - paint.clean,
                        )
                    };
                }
            }
        }
        // Few colours; but the eyes, which are small, keep their own.
        let which: Vec<usize> = (0..dots.len()).filter(|k| inked[*k]).collect();
        let mut hide: Vec<Vec3> = which.iter().map(|k| dots[*k]).collect();
        few(&mut hide, 96);
        for (k, c) in which.into_iter().zip(hide) {
            dots[k] = c;
        }
        Skin { side, dots, at }
    }
}

/// The paint of a spot on an eye: a few dots, none of them clean. It is
/// clouded, dark under the upper lid, with a wet, brown rim below; it is
/// never the brightest thing on the beast.
fn eye_of(p: Vec3, n: Vec3, tint: Vec3) -> Vec3 {
    let mottled = 0.62 * cloud(p, 0.008, 61) + 0.38 * cloud(p, 0.019, 62);
    let shade = 1.0 - 0.62 * smooth(-0.05, 0.75, n.y);
    let ink = tint * (0.48 + 0.80 * mottled) * shade;
    let rim = smooth(0.05, -0.65, n.y) * 0.45;
    let ink = ink.lerp(Vec3::new(0.030, 0.012, 0.008), rim);
    let bright = ink.dot(Vec3::new(0.3, 0.59, 0.11)).max(1e-4);
    let held = 0.0040 + bright / (1.0 + bright / 0.16);
    (ink / bright).lerp(Vec3::ONE, 0.10) * held
}

/// The paint of one spot.
#[allow(clippy::too_many_arguments)]
fn spot_of(
    p: Vec3,
    n: Vec3,
    tint: Vec3,
    hide: Hide,
    (across, along): (f32, f32),
    deep: f32,
    plates: f32,
    marks: Option<(f32, Vec3)>,
    dirty: f32,
) -> Vec3 {
    // What is as wide as a hand on a small beast is wider on a large one.
    let by = plates / 0.050;
    // Drawn, half lost, or gone: in patches as wide as a hand.
    let kept = smooth(
        0.34,
        0.58,
        cloud(p, 0.17 * by, 1) * 0.75 + 0.25 * cloud(p, 0.06 * by, 2),
    );
    let mut tint = tint;
    let mut tone = match hide {
        Hide::Feathers | Hide::Quill | Hide::Fur | Hide::Wet | Hide::Skin => {
            // Noise on the hide itself, so many plates from bump to bump
            // across it and along it.
            let on = |wide: f32, long: f32, salt: u64| {
                let q = Vec3::new(across / wide, along / long, 0.37 * p.z / plates) / plates;
                cloud(Vec3::new(q.x, q.y, q.z * plates), 1.0, salt + 50)
            };
            let (tone, dyed) = super::parts::worn(hide, (across, along), plates, kept, tint, on);
            tint = dyed;
            tone
        }
        Hide::Horn => {
            let ring = lot([(along / 0.017).floor() as i32, 0, 0], 31) - 0.5;
            0.52 + 0.30 * ring
        }
        Hide::Bands => {
            let row = along / (plates * 0.95) + 0.35 * cloud(p, 0.10 * by, 3);
            let y = row - row.floor();
            let own = lot([row.floor() as i32, 0, 0], 32) - 0.5;
            let edge = 1.0 - smooth(0.0, 0.24, y);
            0.54 + 0.12 * own + (0.24 * (y - 0.5) - 0.42 * edge) * (0.25 + 0.75 * kept)
        }
        _ => {
            // Some wide and some narrow.
            let kind = match hide {
                Hide::Beads => 0.62,
                Hide::Bosses => 1.30,
                _ => 1.0,
            };
            let size = plates * kind * (0.72 + 0.7 * cloud(p, 0.30 * by, 4));
            let (seam, up, own) = scale(p, size);
            let line = 1.0 - smooth(0.05, 0.27, seam);
            let rim = 0.46 * up;
            0.55 + (0.34 * (own - 0.5) + rim - 0.56 * line) * (0.14 + 0.86 * kept)
        }
    };
    // What a brush and a poor scan leave: middling lumps, no fine dust.
    tone += 0.26 * (cloud(p, 0.024, 5) - 0.5) + 0.18 * (cloud(p, 0.055, 6) - 0.5);
    // What preens itself is more of one piece.
    tone += (0.56 - tone) * 0.45 * (1.0 - dirty);
    // Dirt that has run down.
    let run = cloud(Vec3::new(p.x, p.y * 0.12, p.z), 0.022, 7);
    let runs = smooth(0.62, 0.86, run) * smooth(0.4, 0.7, cloud(p, 0.22 * by, 8));
    tone -= 0.26 * runs * dirty;
    // The body itself: lit from above, dark in its hollows.
    tone += 0.17 * n.y;
    let tone = tone.clamp(0.0, 1.0);
    let light = 0.34 + 1.22 * tone * tone + 0.28 * tone;
    // Shadow is not the same colour with less light in it.
    let hue = Vec3::new(0.90, 0.82, 0.92).lerp(Vec3::new(1.12, 1.04, 0.80), tone);
    // Warm into cool and cool into warm, over all of it.
    let flow = smooth(0.30, 0.70, cloud(p, 0.26 * by, 9));
    let flow = Vec3::new(0.93, 0.99, 0.99).lerp(Vec3::new(1.17, 0.98, 0.80), flow);
    let flow = Vec3::ONE.lerp(flow, 0.35 + 0.65 * dirty);
    // Stains without a rim.
    let stain = 1.0 - 0.42 * (0.25 + 0.75 * dirty) * smooth(0.56, 0.76, cloud(p, 0.13 * by, 10));
    let shade = Vec3::ONE.lerp(Vec3::new(0.20, 0.15, 0.16), deep);
    // The marks lie in the hide, under all of this: worn off in places.
    let tint = marks.map_or(tint, |(much, dye)| {
        let worn = smooth(0.22, 0.60, cloud(p, 0.20 * by, 40));
        tint.lerp(dye, 0.92 * much * (0.40 + 0.60 * worn))
    });
    let ink = tint * light * hue * flow * stain * shade;
    // Nothing is black, and nothing leaves the darker half.
    let bright = ink.dot(Vec3::new(0.3, 0.59, 0.11)).max(1e-4);
    // Black plumage may go deeper than hide.
    let least = match hide {
        Hide::Feathers | Hide::Quill => 0.0024,
        _ => 0.0066,
    };
    let held = least + bright / (1.0 + bright / 0.42);
    // A little grey in everything.
    (ink / bright).lerp(Vec3::ONE, 0.14) * held
}
