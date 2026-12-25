//! A beast of the land, designed and not evolved: the bulk, folds and horns
//! of a rhinoceros on the build of a great monitor lizard. It is made as the
//! kinds of the sea's table are, by a grower of its own, and wears surfaces
//! that are grown by what makes the real ones:
//!
//! - **Beads.** Small bones in the skin, one under each scale, that grow
//!   until they press on each other. A monitor's.
//! - **Bosses.** The same grown large, each in a ring of small ones. The
//!   shields over shoulder and hip.
//! - **Cracks.** Thick hide that cannot stretch, and splits into fields; the
//!   fine lines run across the way it is bent. A rhinoceros's.
//! - **Horn.** Fibres side by side along it, and a ring for every stop in
//!   its growth.
//! - **Marks.** Two stuffs in the skin, one that feeds the other, spreading
//!   at two speeds. It runs over the whole hide at once. Where the body is
//!   wide it settles into spots and loops, and where it is thin there is
//!   room only for bands: which is why tails are ringed.
//!
//! They are kept as the pictures of games twenty years old were: small, with
//! light and dirt painted in, and few colours each. See [`picture`].
//!
//! Nothing in the world uses this yet.

use crate::seed::mix;
use glam::Vec3;
use std::f32::consts::TAU;

/// Points along the side of a hide's picture as it is grown, and as it is
/// kept.
const SIDE: usize = 128;
pub const TEXELS: usize = 64;
/// How many colours a picture has.
const INKS: usize = 24;
/// The marks: points around the body and along it.
pub const AROUND: usize = 128;
pub const ALONG: usize = 224;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hide {
    Bare = 0,
    Beads = 1,
    Bosses = 2,
    Cracks = 3,
    Horn = 4,
}

impl Hide {
    pub const WORN: [Hide; 4] = [Hide::Beads, Hide::Bosses, Hide::Cracks, Hide::Horn];
    /// Metres that one picture covers.
    fn covers(self) -> f32 {
        match self {
            Hide::Beads => 1.00,
            Hide::Bosses => 1.15,
            Hide::Cracks => 1.30,
            Hide::Horn => 0.50,
            Hide::Bare => 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: Vec3,
    pub tint: Vec3,
    pub hide: Hide,
    /// Where in the picture of its hide, which repeats.
    pub on_hide: [f32; 2],
    /// Where in the marks, around and along, from 0 to 1; and how much they
    /// show there.
    pub on_marks: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct Beast {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u32>,
    /// Made of few, large faces.
    crunched: bool,
}

/// A cut through the body: where its middle lies, half its width, how far it
/// reaches up and down from there, how square it is, and what it wears.
#[derive(Clone, Copy)]
struct Cut {
    at: Vec3,
    wide: f32,
    up: f32,
    down: f32,
    square: f32,
    hide: Hide,
    /// How deep in a fold it lies, from 0 to 1.
    fold: f32,
}

const fn cut(x: f32, y: f32, z: f32, wide: f32, up: f32, down: f32, hide: Hide) -> Cut {
    Cut {
        at: Vec3::new(x, y, z),
        wide,
        up,
        down,
        square: 0.0,
        hide,
        fold: 0.0,
    }
}

const fn fold(c: Cut) -> Cut {
    Cut { fold: 1.0, ..c }
}

const fn square(c: Cut, by: f32) -> Cut {
    Cut { square: by, ..c }
}

/// From the tip of the tail to the snout, in metres. A lizard's tail, longer
/// than the trunk; a rhinoceros's barrel, hump and hanging head. The folds
/// divide the hide into shields that can move against each other.
const BODY: [Cut; 36] = {
    use Hide::{Beads, Bosses, Cracks};
    [
        cut(-4.10, 0.06, 0.95, 0.012, 0.012, 0.012, Beads),
        cut(-3.85, 0.07, 0.86, 0.040, 0.05, 0.04, Beads),
        cut(-3.45, 0.10, 0.66, 0.070, 0.09, 0.07, Beads),
        cut(-3.05, 0.15, 0.43, 0.105, 0.14, 0.10, Beads),
        cut(-2.65, 0.24, 0.22, 0.145, 0.19, 0.15, Beads),
        cut(-2.28, 0.38, 0.09, 0.195, 0.25, 0.20, Beads),
        cut(-1.95, 0.56, 0.02, 0.260, 0.31, 0.27, Beads),
        cut(-1.68, 0.73, 0.00, 0.340, 0.36, 0.35, Beads),
        cut(-1.48, 0.85, 0.00, 0.420, 0.42, 0.43, Beads),
        fold(cut(-1.40, 0.89, 0.00, 0.400, 0.40, 0.42, Bosses)),
        cut(-1.30, 0.93, 0.00, 0.500, 0.47, 0.47, Bosses),
        cut(-1.05, 0.98, 0.00, 0.580, 0.51, 0.50, Bosses),
        cut(-0.78, 0.98, 0.00, 0.610, 0.49, 0.52, Bosses),
        cut(-0.60, 0.97, 0.00, 0.620, 0.46, 0.53, Bosses),
        fold(cut(-0.54, 0.96, 0.00, 0.555, 0.40, 0.52, Cracks)),
        cut(-0.44, 0.95, 0.00, 0.640, 0.44, 0.56, Cracks),
        cut(-0.12, 0.93, 0.00, 0.690, 0.44, 0.60, Cracks),
        cut(0.20, 0.94, 0.00, 0.690, 0.46, 0.59, Cracks),
        cut(0.44, 0.96, 0.00, 0.655, 0.50, 0.56, Cracks),
        fold(cut(0.53, 0.97, 0.00, 0.560, 0.47, 0.52, Bosses)),
        cut(0.62, 0.99, 0.00, 0.660, 0.57, 0.53, Bosses),
        cut(0.85, 1.02, 0.00, 0.640, 0.65, 0.52, Bosses),
        cut(1.08, 1.03, 0.00, 0.570, 0.62, 0.50, Bosses),
        fold(cut(1.20, 1.01, 0.00, 0.470, 0.50, 0.46, Beads)),
        cut(1.29, 1.00, 0.00, 0.530, 0.53, 0.50, Beads),
        cut(1.46, 0.97, 0.00, 0.490, 0.46, 0.48, Beads),
        fold(cut(1.54, 0.95, 0.00, 0.410, 0.38, 0.41, Beads)),
        cut(1.62, 0.93, 0.00, 0.460, 0.41, 0.42, Beads),
        fold(cut(1.76, 0.90, 0.00, 0.380, 0.33, 0.32, Beads)),
        square(cut(1.87, 0.86, 0.00, 0.415, 0.36, 0.14, Beads), 0.3),
        square(cut(2.05, 0.82, 0.00, 0.410, 0.36, 0.05, Beads), 0.4),
        square(cut(2.24, 0.76, 0.00, 0.330, 0.34, 0.04, Beads), 0.5),
        square(cut(2.46, 0.68, 0.00, 0.275, 0.27, 0.04, Beads), 0.6),
        square(cut(2.68, 0.61, 0.00, 0.285, 0.26, 0.05, Beads), 0.7),
        square(cut(2.86, 0.56, 0.00, 0.265, 0.22, 0.07, Beads), 0.7),
        square(cut(2.94, 0.54, 0.00, 0.150, 0.12, 0.05, Beads), 0.4),
    ]
};
/// Where on the body the head begins.
const HEAD: usize = 28;
/// The cuts a crunched body does without. The folds and what stands to
/// either side of them stay: they are its outline.
const SPARED: [usize; 10] = [1, 3, 5, 7, 11, 13, 17, 24, 30, 33];

const BACK: Vec3 = Vec3::new(0.105, 0.088, 0.058);
const FLANK: Vec3 = Vec3::new(0.270, 0.200, 0.112);
const BELLY: Vec3 = Vec3::new(0.430, 0.300, 0.150);
const THROAT: Vec3 = Vec3::new(0.380, 0.130, 0.048);
const GULLET: Vec3 = Vec3::new(0.105, 0.018, 0.016);
const BONE: Vec3 = Vec3::new(0.440, 0.355, 0.215);
const DARK: Vec3 = Vec3::new(0.045, 0.036, 0.028);
const MUD: Vec3 = Vec3::new(0.105, 0.070, 0.036);

struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = mix(self.0.wrapping_add(0x9e37_79b9_7f4a_7c15));
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

impl Beast {
    fn point(&mut self, c: Corner) -> u32 {
        self.corners.push(c);
        (self.corners.len() - 1) as u32
    }

    fn bare(&mut self, at: Vec3, tint: Vec3) -> u32 {
        self.point(Corner {
            at,
            tint,
            hide: Hide::Bare,
            on_hide: [0.0; 2],
            on_marks: [0.0; 3],
        })
    }

    /// Joins two rings of as many corners.
    fn join(&mut self, a: &[u32], b: &[u32]) {
        for n in 0..a.len() - 1 {
            self.triangles
                .extend([a[n], a[n + 1], b[n + 1], a[n], b[n + 1], b[n]]);
        }
    }

    /// Closes a ring over its own middle. The lid has corners of its own:
    /// the hide lies straight across it, and does not wind up in the middle.
    fn close(&mut self, ring: &[u32]) {
        let n = ring.len() - 1;
        let rim: Vec<Corner> = ring[..n]
            .iter()
            .map(|k| self.corners[*k as usize])
            .collect();
        let mid = rim.iter().map(|c| c.at).sum::<Vec3>() / n as f32;
        let tint = rim.iter().map(|c| c.tint).sum::<Vec3>() / n as f32;
        let across = (rim[0].at - mid).normalize_or(Vec3::Z);
        let facing = across.cross(rim[n / 4].at - mid).normalize_or(Vec3::X);
        let other = facing.cross(across);
        let cover = rim[0].hide.covers();
        let mut lid = |at: Vec3, tint: Vec3| {
            let by = (at - mid) / cover;
            self.point(Corner {
                at,
                tint,
                hide: rim[0].hide,
                on_hide: [by.dot(across), by.dot(other)],
                on_marks: [0.0; 3],
            })
        };
        let m = lid(mid, tint);
        let own: Vec<u32> = rim.iter().map(|c| lid(c.at, c.tint)).collect();
        for k in 0..n {
            self.triangles.extend([own[k], own[(k + 1) % n], m]);
        }
    }

    /// The body from the tip of its tail to its snout, in one skin.
    fn body(&mut self) {
        let sides = if self.crunched { 10 } else { 20 };
        let kept: Vec<usize> = (0..BODY.len())
            .filter(|k| !self.crunched || !SPARED.contains(k))
            .collect();
        let mut way = vec![0.0f32; BODY.len()];
        for k in 1..BODY.len() {
            way[k] = way[k - 1] + BODY[k].at.distance(BODY[k - 1].at);
        }
        let whole = way[BODY.len() - 1];
        let mut last: Vec<u32> = Vec::new();
        for (n, &k) in kept.iter().enumerate() {
            let c = &BODY[k];
            let before = BODY[k.saturating_sub(1)].at;
            let after = BODY[(k + 1).min(BODY.len() - 1)].at;
            let along = (after - before).normalize();
            let aside = along.cross(Vec3::Y).normalize();
            // A cut stands half upright and half across the way it runs.
            let up = (Vec3::Y + aside.cross(along)).normalize();
            // Where the hide changes at this cut, its corners stand twice.
            let next = kept.get(n + 1).map_or(c.hide, |n| BODY[*n].hide);
            let coats = if k == 0 || next == c.hide {
                vec![c.hide]
            } else {
                vec![c.hide, next]
            };
            let mut rings = Vec::new();
            for hide in coats {
                let cover = hide.covers();
                let ring: Vec<u32> = (0..=sides)
                    .map(|n| {
                        // From the belly round by the back.
                        let round = n as f32 / sides as f32;
                        let (s, co) = ((round - 0.25) * TAU).sin_cos();
                        // The squarer, the nearer to its corners.
                        let bulge = 1.0 + 0.35 * c.square * (2.0 * s * co).abs();
                        let reach = if s > 0.0 { c.up } else { c.down };
                        let at = c.at + (aside * co * c.wide + up * s * reach) * bulge;
                        let mut tint = if s > 0.0 {
                            FLANK.lerp(BACK, (s * 1.25).min(1.0))
                        } else {
                            FLANK.lerp(BELLY, (-s * 1.4).min(1.0))
                        };
                        if (23..=HEAD).contains(&k) && s < 0.1 {
                            tint = tint.lerp(THROAT, 0.75 * (0.1 - s).min(1.0));
                        }
                        if k > HEAD {
                            // The head is paler than the back, and dark where
                            // the mouth is.
                            tint = tint.lerp(FLANK, 0.45);
                            if s < -0.5 && k + 3 < BODY.len() {
                                tint = GULLET;
                            }
                        }
                        tint *= 1.0 - 0.72 * c.fold;
                        let shows = 0.25 + 0.75 * ((s + 0.75) / 0.9).clamp(0.0, 1.0);
                        self.point(Corner {
                            at,
                            tint,
                            hide,
                            on_hide: [
                                round * (4.2 / cover).round() * (0.35 + 0.65 * c.wide / 0.69),
                                way[k] / cover,
                            ],
                            on_marks: [round, way[k] / whole, if k > HEAD { 0.35 } else { shows }],
                        })
                    })
                    .collect();
                rings.push(ring);
            }
            if last.is_empty() {
                let mut tip = rings[0].clone();
                tip.reverse();
                self.close(&tip);
            } else {
                self.join(&last, &rings[0]);
            }
            last = rings.pop().expect("a ring");
        }
        self.close(&last);
    }

    /// A tube through places, each with half its width there; the last may be
    /// a point. `marked` is the stretch of the marks it wears, if any.
    fn tube(&mut self, places: &[(Vec3, f32)], sides: usize, hide: Hide, ink: (Vec3, Vec3)) {
        self.marked_tube(places, sides, hide, ink, None);
    }

    fn marked_tube(
        &mut self,
        places: &[(Vec3, f32)],
        sides: usize,
        hide: Hide,
        ink: (Vec3, Vec3),
        marked: Option<(f32, f32)>,
    ) {
        // Crunched: about half the sides, and every other row of a long one.
        let sides = if self.crunched {
            (sides + 2) / 2
        } else {
            sides
        };
        let end = places.len() - 1;
        let thin = self.crunched && places.len() > 4;
        let places: Vec<(Vec3, f32)> = places
            .iter()
            .enumerate()
            .filter(|(k, _)| !thin || k % 2 == 0 || *k == end)
            .map(|(_, p)| *p)
            .collect();
        let mut side = Vec3::Z;
        let mut last: Vec<u32> = Vec::new();
        let mut far = 0.0;
        let thick = places.iter().map(|p| p.1).fold(0.0, f32::max);
        let times = (TAU * thick / hide.covers()).max(1.0).round();
        for (k, (at, half)) in places.iter().enumerate() {
            let before = places[k.saturating_sub(1)].0;
            let after = places[(k + 1).min(places.len() - 1)].0;
            let along = (after - before).normalize_or(Vec3::Y);
            side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
            let other = along.cross(side);
            far += at.distance(before);
            let tint = ink.0.lerp(ink.1, k as f32 / (places.len() - 1) as f32);
            let ring: Vec<u32> = (0..=sides)
                .map(|n| {
                    let round = n as f32 / sides as f32;
                    let (s, c) = (round * TAU).sin_cos();
                    self.point(Corner {
                        at: *at + (side * c + other * s) * half.max(1e-4),
                        tint,
                        hide,
                        on_hide: [round * times, far / hide.covers()],
                        on_marks: marked.map_or([0.0; 3], |(a, b)| {
                            let t = k as f32 / (places.len() - 1) as f32;
                            [round, a + (b - a) * t, 0.75]
                        }),
                    })
                })
                .collect();
            if last.is_empty() {
                // The foot of a tube lies within something else.
                if !self.crunched {
                    let mut foot = ring.clone();
                    foot.reverse();
                    self.close(&foot);
                }
            } else {
                self.join(&last, &ring);
            }
            last = ring;
        }
        self.close(&last);
    }

    /// A horn: it grows at its foot, and bends back the older it is.
    fn horn(&mut self, foot: Vec3, lean: f32, long: f32, half: f32) {
        const ROWS: usize = 9;
        let mut at = foot;
        let mut places = Vec::new();
        for k in 0..=ROWS {
            let t = k as f32 / ROWS as f32;
            let thin = half * (1.0 - t).powf(0.8);
            // A swollen foot, as where the hide gives way to it.
            places.push((at, thin * (1.0 + 0.30 * (1.0 - 6.0 * t).max(0.0))));
            let turn = lean + 1.05 * t;
            at += Vec3::new(turn.cos(), turn.sin(), 0.0) * long / ROWS as f32;
        }
        self.tube(&places, 9, Hide::Horn, (BONE, DARK));
    }

    /// A leg: out from the body as a lizard's, and as thick as a
    /// rhinoceros's, with a fold at each joint, five toes and their claws.
    fn leg(&mut self, joints: [Vec3; 4], half: [f32; 4], sign: f32) {
        // Swollen between the joints, waisted at them.
        let mut places = Vec::new();
        for k in 0..3 {
            let (a, b) = (joints[k], joints[k + 1]);
            for n in 0..4 {
                let t = n as f32 / 4.0;
                let thick = half[k] + (half[k + 1] - half[k]) * t;
                let waist = if n == 0 && k > 0 { 0.90 } else { 1.0 };
                let swell = 1.0 + 0.10 * (t * TAU * 0.5).sin();
                places.push((a.lerp(b, t), thick * waist * swell));
            }
        }
        places.push((joints[3], half[3]));
        // The knee is rounded off, not broken.
        for k in [4, 8] {
            let mid = (places[k - 1].0 + places[k + 1].0) * 0.5;
            places[k].0 = places[k].0.lerp(mid, 0.45);
        }
        // The legs wear the marks of the rings before the neck: a leg is thin,
        // as the tail is.
        let marked = Some((0.66, 0.94));
        self.marked_tube(&places, 11, Hide::Beads, (FLANK, BACK * 1.1), marked);
        let foot = Vec3::new(joints[3].x, 0.0, joints[3].z);
        let wide = half[3];
        for n in 0..5 {
            let f = n as f32 / 4.0 - 0.5;
            let turn = f * 1.9 + 0.30 * sign;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let root = foot + Vec3::new(0.0, 0.075, 0.0) + out * wide * 0.55;
            let long = 0.21 - 0.10 * f.abs();
            let knuckle = root + out * long * 0.6 + Vec3::Y * 0.025;
            let end = root + out * long - Vec3::Y * 0.015;
            self.tube(
                &[(root, 0.066), (knuckle, 0.066), (end, 0.046)],
                6,
                Hide::Beads,
                (BACK * 1.2, BACK),
            );
            self.tube(
                &[
                    (end - out * 0.02, 0.038),
                    (end + out * 0.08 + Vec3::Y * 0.012, 0.024),
                    (end + out * 0.16 - Vec3::Y * 0.050, 0.0),
                ],
                5,
                Hide::Horn,
                (BONE * 0.7, DARK),
            );
        }
    }

    /// A keeled plate standing in the skin: a low roof on four corners.
    fn scute(&mut self, foot: Vec3, along: Vec3, long: f32, wide: f32, high: f32, tint: Vec3) {
        let aside = Vec3::new(-along.z, 0.0, along.x).normalize_or(Vec3::Z);
        let up = aside.cross(along).normalize_or(Vec3::Y);
        let up = if up.y < 0.0 { -up } else { up };
        let sunk = foot - up * 0.05;
        let ring = [
            sunk + along * long,
            sunk + aside * wide,
            sunk - along * long,
            sunk - aside * wide,
        ];
        // It leans back, as what grows from in front does.
        let top = foot + up * high - along * long * 0.75;
        for k in 0..4 {
            let (a, b) = (ring[(k + 1) % 4], ring[k]);
            let mut worn = |at: Vec3, tint: Vec3, on_hide: [f32; 2]| {
                self.point(Corner {
                    at,
                    tint,
                    hide: Hide::Horn,
                    on_hide,
                    on_marks: [0.0; 3],
                })
            };
            let own = 0.23 * k as f32;
            let p = [
                worn(a, tint * 0.75, [own, 0.0]),
                worn(b, tint * 0.75, [own + 0.2, 0.0]),
                worn(top, tint * 2.0, [own + 0.1, 0.4]),
            ];
            self.triangles.extend(p);
        }
    }

    /// Scutes down the back, and what is on the head.
    fn crest(&mut self) {
        for k in 2..HEAD - 1 {
            let (a, b) = (BODY[k], BODY[k + 1]);
            if a.fold > 0.0 || b.fold > 0.0 {
                continue;
            }
            let along = (b.at - a.at).normalize();
            // Crunched: half as many, each twice as long.
            let by = if self.crunched { 2.0 } else { 1.0 };
            let many = ((b.at.x - a.at.x) / (0.15 * by)).round().max(1.0) as usize;
            for n in 0..many {
                let t = (n as f32 + 0.5) / many as f32;
                let wide = a.wide + (b.wide - a.wide) * t;
                let high = 0.025 + 0.050 * (wide / 0.69).powf(0.6);
                let top = a.at.lerp(b.at, t) + Vec3::Y * (a.up + (b.up - a.up) * t);
                let slope = (along + Vec3::Y * (b.up - a.up) / (b.at.x - a.at.x)).normalize();
                self.scute(
                    top,
                    slope,
                    0.090 * by,
                    0.035 + 0.075 * wide,
                    high * by.sqrt(),
                    BACK,
                );
                // A lower row to either side of it, on the shields.
                if a.hide == Hide::Bosses {
                    for s in [-1.0, 1.0] {
                        let at = top + Vec3::new(0.05, -0.085, s * wide * 0.52);
                        self.scute(
                            at,
                            slope,
                            0.085 * by,
                            0.07,
                            high * 0.7 * by.sqrt(),
                            BACK * 1.2,
                        );
                    }
                }
            }
        }
    }

    /// A part of a ball that is longer from front to back than it is high,
    /// between two turns about that length: 0 looks out to the side, a
    /// quarter up. An eye, and the lids that slide over it, are such parts.
    fn peel(
        &mut self,
        (mid, half, side): (Vec3, f32, f32),
        (from, to): (f32, f32),
        rows: usize,
        hide: Hide,
        ink: (Vec3, Vec3),
    ) {
        let along = if self.crunched { 5 } else { 8 };
        let mut last: Vec<u32> = Vec::new();
        for k in 0..=rows {
            let t = k as f32 / rows as f32;
            let (up, out) = ((from + (to - from) * t) * TAU).sin_cos();
            let ring: Vec<u32> = (0..=along)
                .map(|n| {
                    let (s, c) = (n as f32 / along as f32 * TAU * 0.5).sin_cos();
                    self.point(Corner {
                        at: mid + Vec3::new(c * 1.3, s * up, s * out * side) * half,
                        tint: ink.0.lerp(ink.1, t),
                        hide,
                        on_hide: [n as f32 * 0.05, t * 0.18],
                        on_marks: [0.0; 3],
                    })
                })
                .collect();
            if !last.is_empty() {
                self.join(&last, &ring);
            }
            last = ring;
        }
    }

    /// An eye sunk in the head, between its lids. `shut` runs from 0, awake,
    /// to 1. The upper lid is the heavy one and hangs over the top of the
    /// pupil even when it is awake: an eye that shows its whole round looks
    /// startled, or stuck on. The lower lid comes up to meet it, further
    /// than the upper comes down, as in lizards.
    fn eye(&mut self, mid: Vec3, half: f32, side: f32, shut: f32) {
        let amber = Vec3::new(0.62, 0.27, 0.030);
        let ball = (mid, half, side);
        self.peel(ball, (0.21, 0.0), 2, Hide::Bare, (DARK, amber));
        self.peel(ball, (0.0, -0.21), 2, Hide::Bare, (amber, DARK));
        // The pupil: a slit, on the ball.
        let on = |x: f32, turn: f32| {
            let (up, out) = (turn * TAU).sin_cos();
            mid + Vec3::new(x, up * 0.96, out * side) * half * 1.07
        };
        let p = [(0.12, 0.13), (0.34, 0.0), (0.12, -0.13), (-0.10, 0.0)]
            .map(|(x, turn)| self.bare(on(x, turn), DARK * 0.25));
        // Parted across its middle, where the ball stands out furthest.
        self.triangles.extend([p[0], p[1], p[3], p[1], p[2], p[3]]);
        // The lids lie on the ball, thicker than it by their own skin; their
        // rims are dark and wet.
        let meet = -0.035;
        let (upper, lower) = (0.060, -0.115);
        let upper = upper + (meet - upper) * shut;
        let lower = lower + (meet - lower) * shut;
        for (from, to, thick) in [(0.30, upper, 1.17), (-0.30, lower, 1.12)] {
            let lid = (mid, half * thick, side);
            let skin = FLANK * 0.62;
            self.peel(lid, (from, to), 3, Hide::Beads, (FLANK * 0.80, skin));
            // From the rim of the lid in to the ball.
            let edge = (to * TAU).sin_cos();
            let along = if self.crunched { 5 } else { 8 };
            let mut last = None;
            for n in 0..=along {
                let (s, c) = (n as f32 / along as f32 * TAU * 0.5).sin_cos();
                let at = |r: f32| mid + Vec3::new(c * 1.3, s * edge.0, s * edge.1 * side) * r;
                let pair = (
                    self.bare(at(half * thick), DARK * 1.4),
                    self.bare(at(half * 0.98), DARK * 0.5),
                );
                if let Some((a, b)) = last {
                    self.triangles.extend([a, pair.0, pair.1, a, pair.1, b]);
                }
                last = Some(pair);
            }
        }
    }

    fn head(&mut self) {
        // The lower jaw, hung open a little.
        let rows = [
            (1.78, 0.74, 0.31, 0.24),
            (1.98, 0.665, 0.385, 0.23),
            (2.20, 0.575, 0.325, 0.18),
            (2.42, 0.485, 0.265, 0.14),
            (2.62, 0.410, 0.245, 0.12),
            (2.76, 0.360, 0.170, 0.08),
        ];
        let sides = if self.crunched { 8 } else { 12 };
        let mut last: Vec<u32> = Vec::new();
        for (k, (x, y, wide, deep)) in rows.into_iter().enumerate() {
            let ring: Vec<u32> = (0..=sides)
                .map(|n| {
                    let round = n as f32 / sides as f32;
                    let (s, c) = ((round - 0.25) * TAU).sin_cos();
                    let y = y + if s > 0.0 { 0.035 * s } else { deep * s };
                    let tint = if s > 0.4 {
                        GULLET
                    } else {
                        FLANK.lerp(THROAT, (0.35 - s).clamp(0.0, 0.8) * (1.0 - k as f32 * 0.14))
                    };
                    self.point(Corner {
                        at: Vec3::new(x, y, c * wide),
                        tint,
                        hide: Hide::Beads,
                        on_hide: [round * 3.0, x / Hide::Beads.covers()],
                        on_marks: [0.0; 3],
                    })
                })
                .collect();
            if last.is_empty() {
                let mut foot = ring.clone();
                foot.reverse();
                self.close(&foot);
            } else {
                self.join(&last, &ring);
            }
            last = ring;
        }
        self.close(&last);
        for s in [-1.0f32, 1.0] {
            // Teeth, bent back: a monitor's, few and unlike.
            for n in 0..8 {
                let t = n as f32 / 7.0;
                let x = 2.16 + 0.66 * t;
                let long = 0.060 + 0.030 * ((n * 5) % 3) as f32;
                let wide = 0.325 - 0.070 * t;
                let top = Vec3::new(x, 0.755 - 0.235 * t, s * wide);
                self.tube(
                    &[(top, 0.021), (top + Vec3::new(-0.022, -long, 0.0), 0.0)],
                    4,
                    Hide::Bare,
                    (BONE, BONE * 1.3),
                );
                if n < 7 {
                    let low = Vec3::new(x - 0.02, 0.605 - 0.225 * t, s * (0.315 - 0.115 * t));
                    self.tube(
                        &[(low, 0.018), (low + Vec3::new(-0.02, long * 0.8, 0.0), 0.0)],
                        4,
                        Hide::Bare,
                        (BONE, BONE * 1.3),
                    );
                }
            }
            self.eye(Vec3::new(2.235, 0.925, s * 0.292), 0.092, s, 0.0);
            let brow = Vec3::new(2.23, 1.045, s * 0.275);
            for n in 0..3 {
                let at = brow + Vec3::new(0.09 - 0.09 * n as f32, 0.012 * n as f32, 0.0);
                self.scute(
                    at,
                    Vec3::X,
                    0.065,
                    0.06,
                    0.016 + 0.007 * n as f32,
                    FLANK * 0.6,
                );
            }
            // A nostril.
            let nose = Vec3::new(2.80, 0.690, s * 0.268);
            self.tube(
                &[
                    (nose - Vec3::Z * s * 0.05, 0.034),
                    (nose + Vec3::Z * s * 0.024, 0.026),
                ],
                6,
                Hide::Bare,
                (DARK, DARK * 0.5),
            );
            // An ear: a leaf of skin rolled into a cup. The rhinoceros's.
            let root = Vec3::new(1.90, 1.13, s * 0.300);
            let up = Vec3::new(-0.35, 0.80, s * 0.50).normalize();
            let mut last: Option<[u32; 6]> = None;
            for (t, wide) in [
                (0.0, 0.055),
                (0.25, 0.115),
                (0.6, 0.110),
                (0.85, 0.060),
                (1.0, 0.006),
            ] {
                let mid = root + up * 0.36 * t;
                let to = [Vec3::Z * -1.0, Vec3::X * -0.75, Vec3::Z];
                let ring: [u32; 6] = std::array::from_fn(|n| {
                    let inner = n >= 3;
                    let at = mid + to[n % 3] * wide * if inner { 0.93 } else { 1.0 };
                    self.point(Corner {
                        at,
                        tint: if inner { THROAT * 0.30 } else { FLANK * 0.75 },
                        hide: Hide::Cracks,
                        on_hide: [0.09 * (n % 3) as f32, 0.28 * t],
                        on_marks: [0.0; 3],
                    })
                });
                if let Some(l) = last {
                    for (a, b) in [(0, 1), (1, 2), (3, 4), (4, 5)] {
                        self.triangles
                            .extend([l[a], l[b], ring[b], l[a], ring[b], ring[a]]);
                    }
                }
                last = Some(ring);
            }
        }
        // Two horns in a row on the bone of the nose.
        self.horn(Vec3::new(2.70, 0.80, 0.0), 0.75, 1.00, 0.165);
        self.horn(Vec3::new(2.38, 0.93, 0.0), 1.10, 0.40, 0.115);
        // A forked tongue, which smells.
        let ink = Vec3::new(0.300, 0.120, 0.105);
        let stem = [
            (Vec3::new(2.45, 0.525, 0.0), 0.034),
            (Vec3::new(2.76, 0.450, 0.0), 0.031),
            (Vec3::new(3.02, 0.360, 0.02), 0.026),
            (Vec3::new(3.17, 0.230, 0.03), 0.021),
        ];
        self.tube(&stem, 5, Hide::Bare, (GULLET * 2.0, ink));
        for s in [-1.0f32, 1.0] {
            self.tube(
                &[
                    (stem[3].0, 0.016),
                    (Vec3::new(3.24, 0.140, 0.03 + 0.050 * s), 0.012),
                    (Vec3::new(3.34, 0.085, 0.03 + 0.115 * s), 0.0),
                ],
                4,
                Hide::Bare,
                (ink, ink * 1.2),
            );
        }
    }

    /// The horned monitor, in metres, standing on the ground in mid-stride,
    /// its head towards x.
    pub fn horned_monitor(crunched: bool) -> Self {
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        b.body();
        b.crest();
        b.head();
        for s in [-1.0f32, 1.0] {
            // A lizard sets down the feet that lie across from each other
            // together: one fore foot leads and the hind foot of its side
            // trails.
            let step = 0.17 * s;
            b.leg(
                [
                    Vec3::new(0.86, 0.98, s * 0.40),
                    Vec3::new(0.72 + 0.5 * step, 0.66, s * 0.84),
                    Vec3::new(0.86 + step, 0.26, s * 0.86),
                    Vec3::new(0.92 + step, 0.04, s * 0.88),
                ],
                [0.33, 0.235, 0.165, 0.185],
                s,
            );
            b.leg(
                [
                    Vec3::new(-0.98, 0.94, s * 0.36),
                    Vec3::new(-0.74 - 0.5 * step, 0.62, s * 0.80),
                    Vec3::new(-0.98 - step, 0.25, s * 0.80),
                    Vec3::new(-0.92 - step, 0.04, s * 0.83),
                ],
                [0.37, 0.270, 0.170, 0.195],
                s,
            );
        }
        // What goes near the ground is caked with it.
        for c in &mut b.corners {
            if c.hide != Hide::Bare {
                let mud = 0.60 * (1.0 - smooth(0.02, 0.55, c.at.y));
                c.tint = c.tint.lerp(MUD, mud);
            }
        }
        // A tube that ends in a point leaves faces of no size there.
        let at = |k: u32| b.corners[k as usize].at;
        b.triangles = b
            .triangles
            .chunks_exact(3)
            .filter(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length() > 1e-6)
            .flatten()
            .copied()
            .collect();
        b
    }
}

/// Soft steps from 0 to 1.
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn wrap(d: f32) -> f32 {
    d - d.round()
}

/// Places strewn over a picture that repeats, pushed apart until they stand
/// about evenly: what grows and presses on its neighbours ends so.
fn strewn(across: usize, along: usize, wild: f32, seed: u64) -> Vec<(f32, f32)> {
    let mut dice = Dice(mix(seed));
    let mut places: Vec<(f32, f32)> = (0..along)
        .flat_map(|j| (0..across).map(move |i| (i, j)))
        .map(|(i, j)| {
            // Rows set off by half, as things pack closest.
            let off = if j % 2 == 0 { 0.25 } else { 0.75 };
            (
                (i as f32 + off + wild * (dice.roll() - 0.5)) / across as f32,
                (j as f32 + 0.5 + wild * (dice.roll() - 0.5)) / along as f32,
            )
        })
        .collect();
    let room = 0.88 / ((across * along) as f32).sqrt();
    for _ in 0..30 {
        for i in 0..places.len() {
            for j in 0..i {
                let (du, dv) = (
                    wrap(places[i].0 - places[j].0),
                    wrap(places[i].1 - places[j].1),
                );
                let far = du.hypot(dv).max(1e-5);
                if far < room {
                    let by = 0.25 * (room - far) / far;
                    places[i].0 += du * by;
                    places[i].1 += dv * by;
                    places[j].0 -= du * by;
                    places[j].1 -= dv * by;
                }
            }
        }
    }
    places
}

/// The two nearest places to a spot: how far, and which is the nearest.
fn nearest(places: &[(f32, f32)], u: f32, v: f32) -> (f32, f32, usize) {
    let (mut first, mut second, mut which) = (f32::MAX, f32::MAX, 0);
    for (k, p) in places.iter().enumerate() {
        let d = wrap(u - p.0).hypot(wrap(v - p.1));
        if d < first {
            (second, first, which) = (first, d, k);
        } else if d < second {
            second = d;
        }
    }
    (first, second, which)
}

fn lot(k: usize, salt: u64) -> f32 {
    (mix(k as u64 ^ (salt << 32)) >> 40) as f32 / (1u64 << 24) as f32
}

/// How high the hide stands at each spot of its picture, from 0 to 1.
fn heights(hide: Hide) -> Vec<f32> {
    let small = strewn(14, 14, 0.45, 11);
    let large = strewn(5, 5, 0.55, 23);
    let fields = strewn(6, 7, 1.25, 37);
    let fine = strewn(17, 11, 1.1, 41);
    (0..SIDE * SIDE)
        .map(|k| {
            let u = ((k % SIDE) as f32 + 0.5) / SIDE as f32;
            let v = ((k / SIDE) as f32 + 0.5) / SIDE as f32;
            match hide {
                Hide::Bare => 0.5,
                Hide::Beads => {
                    let (a, b, which) = nearest(&small, u, v);
                    let groove = smooth(0.0, 0.020, b - a);
                    let dome = 1.0 - (a / 0.052).powi(2).min(1.0);
                    groove * (0.30 + 0.45 * dome + 0.22 * lot(which, 3))
                }
                Hide::Bosses => {
                    let (a, _, which) = nearest(&large, u, v);
                    let size = 0.060 + 0.032 * lot(which, 5);
                    if a < size {
                        // Worn flat on top.
                        0.45 + 0.55 * (1.0 - (a / size).powi(3)).min(0.8)
                    } else {
                        let (p, q, _) = nearest(&small, u, v);
                        let ring = smooth(size, size + 0.018, a);
                        ring * smooth(0.0, 0.022, q - p) * (0.22 + 0.26 * (1.0 - p / 0.05))
                    }
                }
                Hide::Cracks => {
                    // Bent, so that no crack runs straight.
                    let bend = 0.020 * (TAU * (2.0 * v + u)).sin();
                    let (a, b, which) = nearest(&fields, u + bend, v);
                    let deep = smooth(0.0, 0.032, b - a);
                    let (p, q, _) = nearest(&fine, u, v + bend);
                    let hair = smooth(0.0, 0.016, q - p);
                    deep * (0.44 + 0.30 * hair + 0.24 * lot(which, 7))
                }
                Hide::Horn => {
                    let k = (u * 22.0).floor();
                    let f = u * 22.0 - k;
                    let fibre = 0.5 - 0.5 * (f * TAU).cos();
                    let own = lot(k as usize, 13);
                    let ring = (0.5 + 0.5 * (TAU * (4.0 * v + 0.10 * own)).sin()).powi(6);
                    0.28 + 0.34 * fibre + 0.20 * own - 0.24 * ring
                }
            }
        })
        .collect()
}

/// Soft noise from 0 to 1 that repeats with the picture, with so many bumps
/// across and along it.
fn bumps(u: f32, v: f32, across: i32, along: i32, salt: u64) -> f32 {
    let (x, y) = (u * across as f32, v * along as f32);
    let (i, j) = (x.floor(), y.floor());
    let at = |a: i32, b: i32| {
        let x = (i as i32 + a).rem_euclid(across) as usize;
        let y = (j as i32 + b).rem_euclid(along) as usize;
        lot(x + 4096 * y, salt)
    };
    let (fx, fy) = (smooth(0.0, 1.0, x - i), smooth(0.0, 1.0, y - j));
    let low = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let high = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    low + (high - low) * fy
}

/// A hide as it is worn: what to multiply a body's colour by at each of
/// `TEXELS` by `TEXELS` spots, one being the average.
///
/// It is painted from the heights as a hand would have done it for a small
/// picture. Light falls from above and is part of the paint. Pits hold dirt,
/// which is brown, and what stands up is rubbed pale and yellowish; so
/// shadow is another colour and not only less light. Cracks are pressed
/// harder here and fainter there. Stains run over everything without regard
/// for what lies under them. Then it is made small, and its colours few.
pub fn picture(hide: Hide) -> Vec<Vec3> {
    let salt = 100 * hide as u64;
    let high = heights(hide);
    let n = SIDE as i32;
    // Bent and blurred a little: no line of it is drawn with a ruler.
    let height = |x: i32, y: i32| {
        let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
        let bend = |salt| ((bumps(u, v, 9, 9, salt) - 0.5) * 5.0).round() as i32;
        let (x, y) = (x + bend(salt + 1), y + bend(salt + 2));
        let at = |x: i32, y: i32| high[(y.rem_euclid(n) * n + x.rem_euclid(n)) as usize];
        0.4 * at(x, y) + 0.15 * (at(x - 1, y) + at(x + 1, y) + at(x, y - 1) + at(x, y + 1))
    };
    let relief: Vec<f32> = (0..n * n).map(|k| height(k % n, k / n)).collect();
    let at = |x: i32, y: i32| relief[(y.rem_euclid(n) * n + x.rem_euclid(n)) as usize];
    let dirt = Vec3::new(0.46, 0.33, 0.21);
    let worn = Vec3::new(1.52, 1.32, 0.98);
    let painted = |x: i32, y: i32| {
        let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
        let lean = at(x, y - 2) - at(x, y + 2);
        let around = 0.25 * (at(x - 4, y) + at(x + 4, y) + at(x, y - 4) + at(x, y + 4));
        // Strokes, longer than they are wide, and the grain of the cloth.
        let stroke = bumps(u, v, 26, 9, salt + 3) - 0.5;
        let grain = bumps(u, v, 58, 58, salt + 4) - 0.5;
        let press = 0.45 + 0.95 * bumps(u, v, 5, 4, salt + 5);
        let tone = 0.52
            + press * (0.75 * (at(x, y) - 0.5) + 0.80 * (at(x, y) - around))
            + 0.40 * lean
            + 0.26 * stroke
            + 0.24 * grain;
        let tone = smooth(0.0, 1.0, tone.clamp(0.0, 1.0));
        let ink = dirt.lerp(worn, tone);
        // Old stains: mould in some places, rust in others.
        let mould = smooth(0.52, 0.85, bumps(u, v, 3, 4, salt + 6));
        let rust = smooth(0.42, 1.0, bumps(u, v, 4, 3, salt + 7));
        ink * Vec3::ONE.lerp(Vec3::new(0.78, 0.84, 0.72), mould)
            * Vec3::ONE.lerp(Vec3::new(1.05, 0.86, 0.72), rust)
    };
    let by = SIDE / TEXELS;
    let mut small: Vec<Vec3> = (0..TEXELS * TEXELS)
        .map(|k| {
            (0..by * by)
                .map(|n| {
                    let x = k % TEXELS * by + n % by;
                    let y = k / TEXELS * by + n / by;
                    painted(x as i32, y as i32)
                })
                .sum::<Vec3>()
                / (by * by) as f32
        })
        .collect();
    // One in light and one in hue, all together, so that a hide does not
    // change the colour of what wears it.
    let mean = small.iter().sum::<Vec3>() / small.len() as f32;
    small.iter_mut().for_each(|c| *c /= mean);
    few(&mut small);
    small
}

/// Brings a picture down to `INKS` colours: each spot takes the nearest, and
/// each colour moves to the middle of the spots that took it, until they
/// rest. No dots are mixed in between.
fn few(picture: &mut [Vec3]) {
    let mut by_light: Vec<Vec3> = picture.to_vec();
    by_light.sort_by(|a, b| a.element_sum().total_cmp(&b.element_sum()));
    let mut inks: Vec<Vec3> = (0..INKS)
        .map(|k| by_light[(2 * k + 1) * by_light.len() / (2 * INKS)])
        .collect();
    let nearest = |inks: &[Vec3], c: Vec3| {
        (0..INKS)
            .min_by(|a, b| {
                let far = |k: usize| inks[k].distance_squared(c);
                far(*a).total_cmp(&far(*b))
            })
            .expect("an ink")
    };
    for _ in 0..12 {
        let mut sums = [(Vec3::ZERO, 0.0f32); INKS];
        for c in picture.iter() {
            let k = nearest(&inks, *c);
            sums[k].0 += *c;
            sums[k].1 += 1.0;
        }
        for (ink, (sum, many)) in inks.iter_mut().zip(sums) {
            if many > 0.0 {
                *ink = sum / many;
            }
        }
    }
    for c in picture.iter_mut() {
        *c = inks[nearest(&inks, *c)];
    }
}

/// How wide the body is at a share of its length, against its widest.
fn girth_at(v: f32) -> f32 {
    let mut way = vec![0.0f32];
    for k in 1..BODY.len() {
        way.push(way[k - 1] + BODY[k].at.distance(BODY[k - 1].at));
    }
    let far = v * way[BODY.len() - 1];
    let k = way
        .iter()
        .rposition(|w| *w <= far)
        .unwrap_or(0)
        .min(BODY.len() - 2);
    let t = ((far - way[k]) / (way[k + 1] - way[k])).clamp(0.0, 1.0);
    (BODY[k].wide + (BODY[k + 1].wide - BODY[k].wide) * t) / 0.69
}

/// The marks of the whole hide, from 0 to 1, `AROUND` by `ALONG`, from the
/// tip of the tail to the snout. Gray and Scott's two stuffs: one is fed in,
/// the other lives on it, makes more of itself and fades. On a thin part of
/// the body the way around is short, so what spreads around it soon meets
/// itself.
pub fn marks(seed: u64) -> Vec<f32> {
    const FEED: f32 = 0.037;
    const FADE: f32 = 0.060;
    const SPREAD: (f32, f32) = (0.130, 0.065);
    /// More than this a step cannot carry.
    const MOST: f32 = 2.4;
    let mut dice = Dice(mix(seed ^ 0xbea5_7000));
    let n = AROUND * ALONG;
    let (mut a, mut b) = (vec![1.0f32; n], vec![0.0f32; n]);
    for _ in 0..260 {
        let (x, y) = (
            (dice.roll() * AROUND as f32) as usize,
            (dice.roll() * ALONG as f32) as usize,
        );
        for (i, j) in (0..4).flat_map(|i| (0..4).map(move |j| (i, j))) {
            let k = (y + j).min(ALONG - 1) * AROUND + (x + i) % AROUND;
            (a[k], b[k]) = (0.5, 0.35);
        }
    }
    let round: Vec<f32> = (0..ALONG)
        .map(|y| girth_at((y as f32 + 0.5) / ALONG as f32).max(0.02).powi(-2))
        .collect();
    // What is thin starts from rings: a spot there is a ring at once.
    for y in (4..ALONG).step_by(14) {
        if girth_at((y as f32 + 0.5) / ALONG as f32) < 0.62 {
            for k in y * AROUND..(y + 5).min(ALONG) * AROUND {
                (a[k], b[k]) = (0.5, 0.35);
            }
        }
    }
    let (mut c, mut d) = (a.clone(), b.clone());
    for _ in 0..7000 {
        for (y, thin) in round.iter().enumerate() {
            let (up, down) = (
                y.saturating_sub(1) * AROUND,
                (y + 1).min(ALONG - 1) * AROUND,
            );
            let row = y * AROUND;
            let by = thin.min(MOST);
            for x in 0..AROUND {
                let k = row + x;
                let (l, r) = (row + (x + AROUND - 1) % AROUND, row + (x + 1) % AROUND);
                let spread = |f: &[f32]| {
                    by * (f[l] + f[r] - 2.0 * f[k]) + f[up + x] + f[down + x] - 2.0 * f[k]
                };
                let eats = a[k] * b[k] * b[k];
                c[k] = a[k] + SPREAD.0 * spread(&a) - eats + FEED * (1.0 - a[k]);
                d[k] = b[k] + SPREAD.1 * spread(&b) + eats - (FADE + FEED) * b[k];
            }
            // Thinner than a step can carry: there it is the more nearly one
            // all the way around.
            let even = 1.0 - (MOST / thin).min(1.0);
            if even > 0.0 {
                for f in [&mut c, &mut d] {
                    let ring = &mut f[row..row + AROUND];
                    let mean = ring.iter().sum::<f32>() / AROUND as f32;
                    ring.iter_mut()
                        .for_each(|v| *v += (mean - *v) * 0.10 * even);
                }
            }
        }
        std::mem::swap(&mut a, &mut c);
        std::mem::swap(&mut b, &mut d);
    }
    // Dye runs a little at its rims, and has faded unevenly.
    b.iter()
        .enumerate()
        .map(|(k, v)| {
            let (u, w) = (
                (k % AROUND) as f32 / AROUND as f32,
                (k / AROUND) as f32 / ALONG as f32,
            );
            let faded = 0.68 + 0.32 * bumps(u, w, 9, 17, 77);
            let ragged = 0.07 * (bumps(u, w, 50, 88, 78) - 0.5);
            smooth(0.10, 0.27, v + ragged) * faded
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The beast is whole numbers, stands on the ground, and is no dearer
    /// than a few creatures of the sea.
    #[test]
    fn it_stands() {
        for (crunched, most) in [(false, 5500), (true, 2400)] {
            let b = Beast::horned_monitor(crunched);
            assert!(
                b.corners
                    .iter()
                    .all(|c| c.at.is_finite() && c.tint.is_finite())
            );
            assert!(b.triangles.iter().all(|k| (*k as usize) < b.corners.len()));
            let low = b.corners.iter().map(|c| c.at.y).fold(f32::MAX, f32::min);
            let many = b.triangles.len() / 3;
            println!("{many} triangles, lowest at {low:.3} m");
            assert!(low.abs() < 0.12 && many < most);
        }
    }

    /// A picture has few colours, and none of it changes what it lies on.
    #[test]
    fn hides_are_small_and_plain() {
        for hide in Hide::WORN {
            let p = picture(hide);
            let mut inks: Vec<[u32; 3]> =
                p.iter().map(|c| c.to_array().map(f32::to_bits)).collect();
            inks.sort_unstable();
            inks.dedup();
            let mean = p.iter().sum::<Vec3>() / p.len() as f32;
            println!("{hide:?}: {} colours, mean {mean:.3}", inks.len());
            assert!(p.len() == TEXELS * TEXELS && inks.len() <= INKS);
            assert!((mean - Vec3::ONE).abs().max_element() < 0.02);
        }
    }

    /// The marks settle: neither all bare nor all dark; the same each time;
    /// and on the thin of the tail they run around it.
    #[test]
    fn the_tail_is_ringed() {
        let m = marks(1);
        assert_eq!(m, marks(1));
        let share = m.iter().sum::<f32>() / m.len() as f32;
        assert!((0.1..0.9).contains(&share), "{share}");
        // How much the marks change around, against along.
        let change = |rows: std::ops::Range<usize>| {
            let (mut around, mut along) = (0.0, 0.0);
            for y in rows {
                for x in 0..AROUND {
                    let k = y * AROUND + x;
                    around += (m[k] - m[y * AROUND + (x + 1) % AROUND]).abs();
                    along += (m[k] - m[k + AROUND]).abs();
                }
            }
            around / along
        };
        let (tail, trunk) = (change(10..50), change(90..150));
        println!("change around against along: tail {tail:.2}, trunk {trunk:.2}");
        assert!(tail < 0.3 * trunk);
    }
}
