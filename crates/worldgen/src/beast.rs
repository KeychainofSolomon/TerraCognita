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

mod paint;
mod upright;

pub use paint::{SKIN, Skin};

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
pub const ALONG: usize = 320;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hide {
    Bare = 0,
    Beads = 1,
    Bosses = 2,
    Cracks = 3,
    Horn = 4,
    Bands = 5,
}

impl Hide {
    pub const WORN: [Hide; 5] = [
        Hide::Beads,
        Hide::Bosses,
        Hide::Cracks,
        Hide::Horn,
        Hide::Bands,
    ];
    /// Metres that one picture covers.
    fn covers(self) -> f32 {
        match self {
            Hide::Beads => 1.00,
            Hide::Bosses => 1.15,
            Hide::Cracks => 1.30,
            Hide::Horn => 0.50,
            Hide::Bands => 0.60,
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
/// reaches up and down from there, how angular it is, and what it wears.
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

/// From the tip of the tail to the snout, in metres. It lies low, its belly a
/// hand off the ground, and is long between its legs as a serpent is, and
/// winds as one. A rhinoceros's folds part it into bands that can bend
/// against each other, and its hump stands over the shoulders.
const BODY: [Cut; 43] = {
    use Hide::{Beads, Bosses, Cracks};
    [
        cut(-6.000, 0.050, 0.658, 0.012, 0.012, 0.012, Beads),
        cut(-5.700, 0.060, 0.586, 0.040, 0.050, 0.040, Beads),
        cut(-5.300, 0.090, 0.332, 0.075, 0.100, 0.070, Beads),
        cut(-4.900, 0.130, -0.000, 0.115, 0.150, 0.110, Beads),
        cut(-4.500, 0.190, -0.287, 0.160, 0.200, 0.160, Beads),
        cut(-4.120, 0.260, -0.434, 0.215, 0.260, 0.210, Beads),
        cut(-3.750, 0.340, -0.430, 0.280, 0.310, 0.280, Beads),
        cut(-3.450, 0.410, -0.335, 0.350, 0.340, 0.340, Beads),
        cut(-3.240, 0.460, -0.235, 0.410, 0.370, 0.370, Beads),
        fold(cut(-3.160, 0.480, -0.193, 0.385, 0.340, 0.360, Bosses)),
        cut(-3.060, 0.500, -0.139, 0.470, 0.410, 0.390, Bosses),
        cut(-2.820, 0.530, -0.011, 0.530, 0.440, 0.410, Bosses),
        cut(-2.580, 0.530, 0.116, 0.550, 0.430, 0.410, Bosses),
        cut(-2.420, 0.530, 0.194, 0.540, 0.400, 0.410, Bosses),
        fold(cut(-2.350, 0.485, 0.224, 0.493, 0.297, 0.350, Cracks)),
        cut(-2.250, 0.485, 0.264, 0.562, 0.333, 0.380, Cracks),
        cut(-1.850, 0.475, 0.356, 0.578, 0.333, 0.380, Cracks),
        fold(cut(-1.500, 0.475, 0.335, 0.493, 0.288, 0.350, Cracks)),
        cut(-1.400, 0.475, 0.312, 0.567, 0.333, 0.380, Cracks),
        cut(-1.000, 0.475, 0.156, 0.583, 0.333, 0.380, Cracks),
        fold(cut(-0.650, 0.475, -0.027, 0.493, 0.288, 0.350, Cracks)),
        cut(-0.550, 0.475, -0.080, 0.567, 0.333, 0.380, Cracks),
        cut(-0.150, 0.475, -0.264, 0.583, 0.342, 0.380, Cracks),
        fold(cut(0.200, 0.485, -0.324, 0.493, 0.297, 0.350, Cracks)),
        cut(0.300, 0.485, -0.304, 0.567, 0.342, 0.380, Cracks),
        cut(0.620, 0.495, -0.199, 0.583, 0.360, 0.380, Cracks),
        fold(cut(0.740, 0.540, -0.153, 0.475, 0.350, 0.390, Bosses)),
        cut(0.840, 0.560, -0.115, 0.560, 0.460, 0.420, Bosses),
        cut(1.060, 0.580, -0.046, 0.570, 0.530, 0.430, Bosses),
        cut(1.280, 0.590, -0.006, 0.520, 0.500, 0.420, Bosses),
        fold(cut(1.400, 0.580, 0.000, 0.415, 0.380, 0.370, Beads)),
        cut(1.490, 0.570, 0.000, 0.470, 0.430, 0.400, Beads),
        cut(1.660, 0.560, 0.000, 0.440, 0.380, 0.390, Beads),
        fold(cut(1.740, 0.550, 0.000, 0.365, 0.300, 0.340, Beads)),
        cut(1.820, 0.550, 0.000, 0.410, 0.340, 0.350, Beads),
        fold(cut(1.960, 0.540, 0.000, 0.335, 0.270, 0.270, Beads)),
        square(cut(2.060, 0.550, 0.000, 0.400, 0.300, 0.130, Beads), 0.5),
        square(cut(2.220, 0.530, 0.000, 0.440, 0.300, 0.050, Beads), 0.9),
        square(cut(2.420, 0.500, 0.000, 0.370, 0.300, 0.040, Beads), 1.0),
        square(cut(2.660, 0.455, 0.000, 0.260, 0.230, 0.040, Beads), 1.0),
        square(cut(2.900, 0.415, 0.000, 0.225, 0.190, 0.050, Beads), 1.0),
        square(cut(3.150, 0.375, 0.000, 0.215, 0.170, 0.070, Beads), 0.9),
        square(cut(3.300, 0.345, 0.000, 0.120, 0.110, 0.060, Beads), 0.6),
    ]
};
/// Half its width where it is widest.
const WIDEST: f32 = 0.585;
/// Where on the body the throat and the head begin.
const THROAT_FROM: usize = 30;
const HEAD: usize = 36;
/// The cuts a crunched body does without. The folds and what stands to
/// either side of them stay: they are its outline.
const SPARED: [usize; 7] = [1, 3, 5, 7, 11, 13, 32];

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
                        // The head is cut in planes.
                        let bulge = 1.0 + c.square * (angular(s) - 1.0);
                        let reach = if s > 0.0 { c.up } else { c.down };
                        let at = c.at + (aside * co * c.wide + up * s * reach) * bulge;
                        let mut tint = if s > 0.0 {
                            FLANK.lerp(BACK, (s * 1.25).min(1.0))
                        } else {
                            FLANK.lerp(BELLY, (-s * 1.4).min(1.0))
                        };
                        if (THROAT_FROM..=HEAD).contains(&k) && s < 0.1 {
                            tint = tint.lerp(THROAT, 0.75 * (0.1 - s).min(1.0));
                        }
                        if k > HEAD {
                            // The head is paler than the back, and dark where
                            // the mouth is.
                            tint = tint.lerp(FLANK, 0.45);
                            // Shadow painted under the ridge of the brow,
                            // and light on it, so that the planes part.
                            let under = 1.0 - ((s - 0.34).abs() / 0.30).min(1.0);
                            tint *= 1.0 - 0.72 * under * c.square;
                            if s > 0.72 && s < 0.9 {
                                tint *= 1.45;
                            }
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
                                round * (3.2 / cover).round() * (0.35 + 0.65 * c.wide / WIDEST),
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
            if a.fold > 0.0 || b.at.x - a.at.x < 0.15 {
                continue;
            }
            let along = (b.at - a.at).normalize();
            // Crunched: half as many, each twice as long.
            let by = if self.crunched { 2.0 } else { 1.0 };
            let many = ((b.at.x - a.at.x) / (0.15 * by)).round().max(1.0) as usize;
            for n in 0..many {
                let t = (n as f32 + 0.5) / many as f32;
                let wide = a.wide + (b.wide - a.wide) * t;
                let high = 0.025 + 0.050 * (wide / WIDEST).powf(0.6);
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
                        at: mid + slanted(c * 1.3, s * up, s * out * side) * half,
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
            mid + slanted(x, up * 0.96, out * side) * half * 1.07
        };
        let p = [(0.12, 0.13), (0.34, 0.0), (0.12, -0.13), (-0.10, 0.0)]
            .map(|(x, turn)| self.bare(on(x, turn), DARK * 0.25));
        // Parted across its middle, where the ball stands out furthest.
        self.triangles.extend([p[0], p[1], p[3], p[1], p[2], p[3]]);
        // The lids lie on the ball, thicker than it by their own skin; their
        // rims are dark and wet.
        let meet = -0.035;
        let (upper, lower) = (0.045, -0.095);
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
                let at = |r: f32| mid + slanted(c * 1.3, s * edge.0, s * edge.1 * side) * r;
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
            (2.00, 0.440, 0.340, 0.19),
            (2.20, 0.385, 0.415, 0.22),
            (2.44, 0.315, 0.310, 0.14),
            (2.70, 0.245, 0.220, 0.10),
            (2.96, 0.180, 0.205, 0.115),
            (3.12, 0.150, 0.110, 0.05),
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
                let x = 2.36 + 0.78 * t;
                let long = 0.070 + 0.042 * ((n * 5 + 2) % 3) as f32;
                let wide = 0.345 - 0.150 * t;
                let top = Vec3::new(x, 0.500 - 0.140 * t, s * wide);
                self.tube(
                    &[(top, 0.021), (top + Vec3::new(-0.022, -long, 0.0), 0.0)],
                    4,
                    Hide::Bare,
                    (BONE, BONE * 1.3),
                );
                if n < 7 {
                    let low = Vec3::new(x - 0.02, 0.350 - 0.165 * t, s * (0.325 - 0.150 * t));
                    self.tube(
                        &[(low, 0.018), (low + Vec3::new(-0.02, long * 0.8, 0.0), 0.0)],
                        4,
                        Hide::Bare,
                        (BONE, BONE * 1.3),
                    );
                }
            }
            self.eye(Vec3::new(2.500, 0.580, s * 0.226), 0.090, s, 0.0);
            // The brow: one hard ridge that comes down over the eye towards
            // the nose, and runs out behind in a spike.
            self.tube(
                &[
                    (Vec3::new(2.71, 0.585, s * 0.205), 0.022),
                    (Vec3::new(2.56, 0.665, s * 0.270), 0.052),
                    (Vec3::new(2.36, 0.760, s * 0.290), 0.060),
                    (Vec3::new(2.04, 0.905, s * 0.375), 0.0),
                ],
                5,
                Hide::Horn,
                (FLANK * 0.8, DARK),
            );
            // Spikes swept back from the corners of the skull and the jaw.
            for (root, tip, half) in [
                ((2.30, 0.520, 0.320), (1.84, 0.570, 0.670), 0.070),
                ((2.26, 0.360, 0.300), (1.82, 0.330, 0.590), 0.060),
                ((2.46, 0.270, 0.215), (2.20, 0.130, 0.385), 0.044),
                ((2.96, 0.100, 0.090), (2.86, 0.000, 0.130), 0.030),
            ] {
                let at = |p: (f32, f32, f32)| Vec3::new(p.0, p.1, p.2 * s);
                let (root, tip) = (at(root), at(tip));
                // Bent a little upwards on its way out.
                let mid = root.lerp(tip, 0.5) - Vec3::Y * half * 0.4;
                self.tube(
                    &[(root, half), (mid, half * 0.7), (tip, 0.0)],
                    5,
                    Hide::Horn,
                    (FLANK * 0.9, DARK),
                );
            }
            // A nostril.
            let nose = Vec3::new(3.13, 0.425, s * 0.172);
            self.tube(
                &[
                    (nose - Vec3::Z * s * 0.05, 0.034),
                    (nose + Vec3::Z * s * 0.024, 0.026),
                ],
                6,
                Hide::Bare,
                (DARK, DARK * 0.5),
            );
            // An ear: a leaf of skin rolled into a cup. The rhinoceros's,
            // laid back.
            let root = Vec3::new(2.06, 0.800, s * 0.200);
            let up = Vec3::new(-0.88, 0.40, s * 0.26).normalize();
            let mut last: Option<[u32; 6]> = None;
            for (t, wide) in [
                (0.0, 0.040),
                (0.25, 0.075),
                (0.6, 0.065),
                (0.85, 0.032),
                (1.0, 0.006),
            ] {
                let mid = root + up * 0.36 * t;
                let to = [Vec3::Z * -1.0, Vec3::Y * -0.60, Vec3::Z];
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
        self.horn(Vec3::new(3.00, 0.500, 0.0), 0.50, 0.95, 0.125);
        self.horn(Vec3::new(2.70, 0.610, 0.0), 0.85, 0.42, 0.085);
        // A forked tongue, which smells.
        let ink = Vec3::new(0.200, 0.070, 0.066);
        let stem = [
            (Vec3::new(2.62, 0.300, 0.0), 0.026),
            (Vec3::new(2.98, 0.245, 0.0), 0.024),
            (Vec3::new(3.28, 0.180, 0.02), 0.020),
            (Vec3::new(3.46, 0.095, 0.03), 0.016),
        ];
        self.tube(&stem, 5, Hide::Bare, (GULLET * 2.0, ink));
        for s in [-1.0f32, 1.0] {
            self.tube(
                &[
                    (stem[3].0, 0.016),
                    (Vec3::new(3.56, 0.050, 0.03 + 0.050 * s), 0.012),
                    (Vec3::new(3.68, 0.035, 0.03 + 0.115 * s), 0.0),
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
            // Short, and out to the side: the elbows stand as high as the back
            // of the belly, and the trunk hangs between them.
            b.leg(
                [
                    Vec3::new(1.08, 0.60, s * 0.36),
                    Vec3::new(0.94 + 0.5 * step, 0.54, s * 0.86),
                    Vec3::new(1.08 + step, 0.21, s * 1.00),
                    Vec3::new(1.15 + step, 0.03, s * 1.03),
                ],
                [0.260, 0.180, 0.125, 0.145],
                s,
            );
            b.leg(
                [
                    // The hips are turned as the spine winds.
                    Vec3::new(-2.82 - 0.16 * s, 0.56, s * 0.32),
                    Vec3::new(-2.58 - 0.30 * s, 0.52, s * 0.82),
                    Vec3::new(-2.84 - 0.36 * s, 0.21, s * 0.96),
                    Vec3::new(-2.78 - 0.36 * s, 0.03, s * 0.99),
                ],
                [0.290, 0.200, 0.130, 0.150],
                s,
            );
        }
        // What goes near the ground is caked with it.
        for c in &mut b.corners {
            if c.hide != Hide::Bare {
                let mud = 0.60 * (1.0 - smooth(0.02, 0.32, c.at.y));
                c.tint = c.tint.lerp(MUD, mud);
            }
        }
        b.trimmed()
    }

    /// A tube that ends in a point leaves faces of no size there: without
    /// them.
    fn trimmed(mut self) -> Self {
        let at = |k: u32| self.corners[k as usize].at;
        self.triangles = self
            .triangles
            .chunks_exact(3)
            .filter(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length() > 1e-7)
            .flatten()
            .copied()
            .collect();
        self
    }
}

/// A place on an eye: its front corner lies lower than its hind one, which
/// is the slant of a thing that hunts.
fn slanted(x: f32, y: f32, z: f32) -> Vec3 {
    let (s, c) = 0.42f32.sin_cos();
    Vec3::new(x * c + y * s, y * c - x * s, z)
}

/// The skull's cut, against a round one, by how far up a spot is: flat on
/// top, a sharp ridge over the eye, a hollow where the eye lies, and a cheek
/// that stands out below it.
fn angular(up: f32) -> f32 {
    const AT: [(f32, f32); 6] = [
        (-1.0, 1.0),
        (-0.81, 1.05),
        (-0.31, 1.14),
        (0.31, 0.88),
        (0.81, 1.26),
        (1.01, 0.70),
    ];
    let k = AT.iter().rposition(|a| a.0 <= up).unwrap_or(0).min(4);
    let (a, b) = (AT[k], AT[k + 1]);
    a.1 + (b.1 - a.1) * ((up - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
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
                Hide::Bands => {
                    // The belly: broad scales in rows, each lying over the
                    // next one down, so that it can slide along the ground.
                    let row = (v * 7.0).floor();
                    let y = v * 7.0 - row + 0.10 * (TAU * (u + 0.13 * row)).sin();
                    let y = y - y.floor();
                    let x = u * 2.0 + 0.5 * row.rem_euclid(2.0) + 0.1 * lot(row as usize, 53);
                    let seam = (x - x.round()).abs();
                    let over = smooth(0.0, 0.16, y) * (0.50 + 0.45 * y);
                    over * (0.45 + 0.55 * smooth(0.0, 0.03, seam))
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
    few(&mut small, INKS);
    small
}

/// Brings a picture down to so many colours: each spot takes the nearest, and
/// each colour moves to the middle of the spots that took it, until they
/// rest. No dots are mixed in between.
fn few(picture: &mut [Vec3], many: usize) {
    let mut by_light: Vec<Vec3> = picture.to_vec();
    by_light.sort_by(|a, b| a.element_sum().total_cmp(&b.element_sum()));
    let mut inks: Vec<Vec3> = (0..many)
        .map(|k| by_light[(2 * k + 1) * by_light.len() / (2 * many)])
        .collect();
    let nearest = |inks: &[Vec3], c: Vec3| {
        (0..many)
            .min_by(|a, b| {
                let far = |k: usize| inks[k].distance_squared(c);
                far(*a).total_cmp(&far(*b))
            })
            .expect("an ink")
    };
    for _ in 0..12 {
        let mut sums = vec![(Vec3::ZERO, 0.0f32); many];
        for c in picture.iter() {
            let k = nearest(&inks, *c);
            sums[k].0 += *c;
            sums[k].1 += 1.0;
        }
        for (ink, (sum, n)) in inks.iter_mut().zip(sums) {
            if n > 0.0 {
                *ink = sum / n;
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
    (BODY[k].wide + (BODY[k + 1].wide - BODY[k].wide) * t) / WIDEST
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
    for _ in 0..370 {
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

    /// A beast is whole numbers, stands on the ground, and is no dearer
    /// than a few creatures of the sea.
    #[test]
    fn it_stands() {
        for (crunched, most, make) in [
            (false, 6500, Beast::horned_monitor as fn(bool) -> Beast),
            (true, 2900, Beast::horned_monitor),
            (false, 6500, Beast::upright_monitor),
            (true, 3200, Beast::upright_monitor),
        ] {
            let b = make(crunched);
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

    /// A painted skin lies over every face, is the same each time, and keeps
    /// to the darker half.
    #[test]
    fn a_skin_covers_it() {
        let b = Beast::upright_monitor(true);
        let skin = b.painted(0.050);
        assert_eq!(skin.dots, b.painted(0.050).dots);
        assert_eq!(skin.at.len(), b.triangles.len() / 3);
        let side = SKIN as f32;
        assert!(
            skin.at
                .iter()
                .flatten()
                .all(|p| p.min_element() >= 0.0 && p.max_element() <= side)
        );
        let used: Vec<f32> = skin
            .dots
            .iter()
            .filter(|c| **c != Vec3::ZERO)
            .map(|c| c.dot(Vec3::new(0.3, 0.59, 0.11)))
            .collect();
        let mean = used.iter().sum::<f32>() / used.len() as f32;
        println!(
            "{:.0}% of the skin is used, mean light {mean:.3}",
            100.0 * used.len() as f32 / skin.dots.len() as f32
        );
        assert!(used.len() * 2 > skin.dots.len() && (0.01..0.25).contains(&mean));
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
        let (tail, trunk) = (
            change(ALONG / 6..ALONG / 4),
            change(ALONG * 2 / 5..ALONG * 3 / 5),
        );
        println!("change around against along: tail {tail:.2}, trunk {trunk:.2}");
        assert!(tail < 0.3 * trunk);
    }
}
