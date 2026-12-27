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
//! - **Fur.** Hair that lies back and down in locks, each dark where it
//!   comes out from under the one before it.
//! - **Eyes.** Threads that run in to the pupil, a dark rim, veins in the
//!   white and the shadow of the lid over all of it.
//! - **Horn.** Fibres side by side along it, and a ring for every stop in
//!   its growth.
//! - **Marks.** Two stuffs in the skin, one that feeds the other, spreading
//!   at two speeds. It runs over the whole hide at once. Where the body is
//!   wide it settles into spots and loops, and where it is thin there is
//!   room only for bands: which is why tails are ringed. A body marked while
//!   it was still thin all over is striped all over.
//!
//! All of it is painted into one small skin for the whole beast, as games of
//! twenty years ago had them, with light and dirt in the paint: see
//! `paint.rs`.
//!
//! Nothing in the world uses this yet.

pub mod acts;
mod anatomy;
pub mod body;
mod bog;
pub mod brawn;
pub mod bump;
mod clay;
pub mod cling;
mod condor;
mod cragwing;
mod crown;
pub mod delver;
mod features;
mod figure;
pub mod fish;
pub mod fit;
pub mod flesh;
pub mod frame;
mod hair;
pub mod heft;
mod horned;
mod human;
mod leaper;
pub mod motion;
pub mod nature;
mod paint;
mod parts;
mod quilled;
pub mod range;
mod robe;
mod rollback;
mod silverleap;
mod skeletons;
pub mod soft;
mod spotted;
mod squatter;
mod under;
mod upright;
mod visage;
pub mod ways;
mod wear;
pub mod wild;
pub mod yard;

pub use crown::Headdress;
pub use features::{FaceType, Features};
pub use fit::Fit;
pub use flesh::{Figures, Flesh, Layer, Site};
pub use hair::{Beard, Style};
pub use human::Human;
pub use motion::Move;
pub use paint::{Paint, Skin};
pub use robe::Garb;
pub use upright::{Fin, Race, Upright};

use crate::seed::mix;
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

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
    Fur = 6,
    /// An eye, whose tint is that of its iris, and the lids over it.
    Eye = 7,
    Lid = 8,
    /// Skin spread between rays: a fin, a frill.
    Web = 9,
    /// What is woven and worn, and no hide at all.
    Cloth = 10,
    /// Metal, glass, beads and plumes: what is worn and is not cloth.
    Metal = 11,
    /// What lies under the hide, laid bare.
    Meat = 12,
    Fat = 13,
    Skeletal = 14,
    /// Of people: skin without scales, and hair in strands.
    Skin = 15,
    Hair = 16,
    /// The head of a person: its place there is told in the marks.
    Face = 17,
    /// Feathers, laid over each other.
    Plume = 18,
    /// Rows of feathers with pale rims.
    Feathers = 19,
    /// Hair, in strokes the way it lies.
    Coat = 20,
    /// Bare skin that is never dry.
    Wet = 21,
    /// A ball of an eye: painted like the rest, but with its own few colours.
    Globe = 22,
    /// The skin of a fin between its rays, which water keeps clean.
    Ray = 23,
}

impl Hide {
    /// Metres that one step of `Corner::on_hide` is.
    fn covers(self) -> f32 {
        match self {
            Hide::Beads => 1.00,
            Hide::Bosses => 1.15,
            Hide::Cracks => 1.30,
            Hide::Horn => 0.50,
            Hide::Bands => 0.60,
            Hide::Fur | Hide::Web | Hide::Cloth | Hide::Metal => 1.00,
            Hide::Skin | Hide::Hair | Hide::Face | Hide::Plume => 1.0,
            Hide::Meat | Hide::Fat | Hide::Skeletal => 1.0,
            Hide::Bare | Hide::Eye | Hide::Lid => 1.0,
            Hide::Feathers | Hide::Coat | Hide::Wet | Hide::Globe | Hide::Ray => 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: Vec3,
    pub tint: Vec3,
    pub hide: Hide,
    /// Where on its hide it lies, around and along: how its skin is laid flat
    /// before it is painted (`paint.rs`).
    pub on_hide: [f32; 2],
    /// Where in the marks, around and along, from 0 to 1; and how much they
    /// show there. What has none keeps something of its own
    /// there: an eye how wide its iris is and how yellow its white, a web where in
    /// its figure it lies (`figure.rs`), and whether that is mirrored; a
    /// cloth how far into its border it lies, and how far along and up; and
    /// metal where on it, and what it is (`wear.rs`).
    pub on_marks: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct Beast {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u32>,
    /// What one bumps into: see `body.rs`.
    pub solid: Vec<body::Rod>,
    /// Spots laid in the skin by hand.
    dabs: Vec<parts::Dab>,
    /// Made of few, large faces.
    crunched: bool,
    /// What is drawn on its webs: whose own figure, and in what.
    webs: Option<Webs>,
    /// And on its face, if it is a person's.
    visage: Option<visage::Visage>,
    anatomy: Option<anatomy::Anatomy>,
    /// From which triangle on what part it is.
    parts: Vec<(usize, Part)>,
    /// From which corner on what limb it is of; and the bones, if it can move.
    limbs: Vec<(usize, motion::Limb)>,
    pub rig: Option<motion::Rig>,
    /// The bones of one that is no person, and which corners are its wing
    /// skins.
    pub frame: Option<frame::Frame>,
    skins: Vec<std::ops::Range<usize>>,
    /// How far its eyes are shut beyond how it was made to look.
    shuts: f32,
    /// How far down it was set when it was put on the ground.
    low: f32,
    /// Small legs that go in step with a large one: which corners, with
    /// which limb, and how high their root is.
    oars: Vec<(std::ops::Range<usize>, usize, f32)>,
    /// What its clothes are of.
    weave: Option<robe::Weave>,
}

const BONE: Vec3 = Vec3::new(0.300, 0.235, 0.130);
/// Corners of one keeled scute: four faces, each with its own.
const SCUTE: usize = 12;
/// How far an eye is tilted.
const SLANT: f32 = 0.42;
const DARK: Vec3 = Vec3::new(0.022, 0.018, 0.014);
const MUD: Vec3 = Vec3::new(0.062, 0.040, 0.020);

/// A cut across a spine: how far forward, how high and how far aside its
/// middle lies, half its width, how far it reaches to the back and to the
/// belly, and how angular it is.
type Rib = (f32, f32, f32, f32, f32, f32, f32);

/// What a triangle belongs to: the body, or one of the things worn over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Body,
    /// Fin and frill.
    Webs,
    Trunk,
    Skirt,
    Sash,
    Mantle,
    Sleeves,
    Breast,
    Hood,
    Veil,
    Crown,
}

/// The figure on the webs of one beast, and the colour of its spots.
#[derive(Clone, Copy, Debug)]
struct Webs {
    own: u64,
    spots: Vec3,
}

/// The colours of an eye: what is round the pupil, and its lids.
struct Look {
    iris: Vec3,
    /// How wide that is, against half the eye: the less white shows, the
    /// harder it stares.
    wide: f32,
    /// How yellow its white is, from 0 to 1.
    sallow: f32,
    lids: Vec3,
}

/// How far along a spine each of its cuts lies, in metres.
fn lengths(spine: &[Rib]) -> Vec<f32> {
    let at = |r: &Rib| Vec3::new(r.0, r.1, r.2);
    let mut way = vec![0.0f32];
    for k in 1..spine.len() {
        way.push(way[k - 1] + at(&spine[k]).distance(at(&spine[k - 1])));
    }
    way
}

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

    /// What follows is of another part.
    fn begin(&mut self, part: Part) {
        self.parts.push((self.triangles.len(), part));
        self.limb_is(motion::Limb::Worn(part));
    }

    /// What follows is of another limb.
    fn limb_is(&mut self, limb: motion::Limb) {
        self.limbs.push((self.corners.len(), limb));
    }

    /// Of what part a triangle is.
    pub fn part(&self, triangle: usize) -> Part {
        let from = |p: &&(usize, Part)| p.0 <= triangle * 3;
        self.parts
            .iter()
            .rev()
            .find(from)
            .map_or(Part::Body, |p| p.1)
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
    fn eye(&mut self, mid: Vec3, half: f32, side: f32, shut: f32, look: Look) {
        let Look {
            iris,
            wide,
            sallow,
            lids,
        } = look;
        let ball = (mid, half, side);
        let from = self.corners.len();
        self.peel(ball, (0.21, -0.21), 4, Hide::Eye, (iris, iris));
        // Its places are told as one looks at it, in halves of its width.
        let (tilt, level) = SLANT.sin_cos();
        for c in &mut self.corners[from..] {
            let to = (c.at - mid) / half;
            c.on_marks = [wide, sallow, 0.0];
            c.on_hide = [to.x * level - to.y * tilt, to.x * tilt + to.y * level];
        }
        // The lids lie on the ball, thicker than it by their own skin; their
        // rims are dark and wet.
        let meet = -0.035;
        let (upper, lower) = (0.045, -0.095);
        let upper = upper + (meet - upper) * shut;
        let lower = lower + (meet - lower) * shut;
        for (from, to, thick) in [(0.30, upper, 1.17), (-0.30, lower, 1.12)] {
            let lid = (mid, half * thick, side);
            self.peel(lid, (from, to), 3, Hide::Lid, (lids, lids));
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

    /// Where a cut of a spine lies: its middle, the way along, aside, up.
    fn rib(spine: &[Rib], k: usize) -> (Vec3, Vec3, Vec3, Vec3) {
        let at = |k: usize| Vec3::new(spine[k].0, spine[k].1, spine[k].2);
        let along = (at((k + 1).min(spine.len() - 1)) - at(k.saturating_sub(1))).normalize();
        let aside = along.cross(Vec3::Y).normalize();
        (at(k), along, aside, aside.cross(along))
    }

    /// The skin over a spine between two turns about it, the belly being at
    /// 0 and 1 and the back at a half. `ink` says for a cut, and for how far
    /// up on it, what it wears, its colour, and how much its marks show.
    fn mantle(
        &mut self,
        spine: &[Rib],
        turns: (f32, f32),
        sides: usize,
        ink: impl Fn(usize, f32) -> (Hide, Vec3, f32),
    ) {
        let way = lengths(spine);
        let whole = way[way.len() - 1];
        let mut last: Vec<u32> = Vec::new();
        for (k, r) in spine.iter().enumerate() {
            let (mid, _, aside, up) = Self::rib(spine, k);
            let ring: Vec<u32> = (0..=sides)
                .map(|n| {
                    let round = turns.0 + (turns.1 - turns.0) * n as f32 / sides as f32;
                    let (s, c) = ((round - 0.25) * TAU).sin_cos();
                    let bulge = 1.0 + r.6 * (angular(s) - 1.0);
                    let reach = if s > 0.0 { r.4 } else { r.5 };
                    let (hide, tint, shows) = ink(k, s);
                    self.point(Corner {
                        at: mid + (aside * c * r.3 + up * s * reach) * bulge,
                        tint,
                        hide,
                        on_hide: [(round - 0.5) * TAU * r.3.max(0.08), way[k]],
                        on_marks: [round.rem_euclid(1.0), way[k] / whole, shows],
                    })
                })
                .collect();
            if !last.is_empty() {
                self.join(&last, &ring);
            }
            last = ring;
        }
    }

    /// The lower jaw of a shut mouth, under the upper and a little narrower:
    /// how far forward each cut is, how high its rim, half its width, and
    /// how deep it is.
    fn shut_jaw(&mut self, rows: &[(f32, f32, f32, f32)], hide: Hide, ink: (Vec3, Vec3)) {
        let solid: Vec<(Vec3, f32)> = rows
            .iter()
            .map(|(x, y, wide, deep)| {
                let half = (deep * 0.6).min(*wide);
                (Vec3::new(*x, y - deep + half, 0.0), half)
            })
            .collect();
        self.bone(body::Part::Trunk, &solid);
        let sides = if self.crunched { 6 } else { 10 };
        let mut last: Vec<u32> = Vec::new();
        for (x, y, wide, deep) in rows {
            let ring: Vec<u32> = (0..=sides)
                .map(|n| {
                    let round = n as f32 / sides as f32;
                    // From one rim under the chin to the other.
                    let (s, c) = (round * TAU * 0.5).sin_cos();
                    let tint = ink.0.lerp(ink.1, 0.75 * s) * (0.55 + 0.45 * (1.0 - s * 0.5));
                    self.point(Corner {
                        at: Vec3::new(*x, y - s * deep, c * wide),
                        tint,
                        hide,
                        on_hide: [round * wide * 3.0, *x],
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

    /// The line of a shut mouth.
    fn lips(&mut self, line: &[(Vec3, f32)]) {
        let crunched = std::mem::take(&mut self.crunched);
        self.tube(line, 4, Hide::Bare, (DARK * 0.35, DARK * 0.35));
        self.crunched = crunched;
    }

    /// A tooth that no lip covers. It hangs; one of a negative length stands.
    fn fang(&mut self, root: Vec3, long: f32) {
        self.tube(
            &[
                (root, long.abs() * 0.28),
                (root + Vec3::new(-long.abs() * 0.25, -long, 0.0), 0.0),
            ],
            4,
            Hide::Bare,
            (BONE * 0.8, BONE * 1.2),
        );
    }

    /// A limb through its places. It has few sides but keeps every place: its
    /// muscle is in the places.
    fn limb(
        &mut self,
        places: &[(Vec3, f32)],
        sides: usize,
        hide: Hide,
        ink: (Vec3, Vec3),
        marked: Option<(f32, f32)>,
    ) {
        let crunched = std::mem::take(&mut self.crunched);
        let sides = if crunched { sides * 2 / 3 } else { sides };
        self.marked_tube(places, sides, hide, ink, marked);
        self.crunched = crunched;
    }

    /// A quill, or a tuft of hair that sticks together: three faces to a
    /// point, bent the way it lies.
    fn quill(
        &mut self,
        root: Vec3,
        way: Vec3,
        long: f32,
        half: f32,
        hide: Hide,
        ink: (Vec3, Vec3),
    ) {
        let aside = way.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = aside.cross(way);
        let tip = root + way * long - Vec3::Y * long * 0.10;
        let foot = [aside, up, -aside].map(|d| root + d * half);
        for k in 0..3 {
            let mut hair = |at: Vec3, tint: Vec3, on_hide: [f32; 2]| {
                self.point(Corner {
                    at,
                    tint,
                    hide,
                    on_hide,
                    on_marks: [0.0; 3],
                })
            };
            let p = [
                hair(foot[(k + 1) % 3], ink.0, [0.0, 0.0]),
                hair(foot[k], ink.0, [half * 2.0, 0.0]),
                hair(tip, ink.1, [half, long]),
            ];
            self.triangles.extend(p);
        }
    }

    /// A place on the skin over a spine: how far along it, in cuts, and which
    /// way out from its middle, aside and up. And the way along, and out.
    fn on(spine: &[Rib], cut: f32, (aside, up): (f32, f32)) -> (Vec3, Vec3, Vec3) {
        let k = (cut.max(0.0) as usize).min(spine.len() - 2);
        let t = cut - k as f32;
        let (a, b) = (Self::rib(spine, k), Self::rib(spine, k + 1));
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let along = a.1.lerp(b.1, t).normalize();
        let (side, top) = (a.2.lerp(b.2, t), a.3.lerp(b.3, t));
        let (r, q) = (&spine[k], &spine[k + 1]);
        let reach = if up > 0.0 {
            mix(r.4, q.4)
        } else {
            mix(r.5, q.5)
        };
        let from = side * aside * mix(r.3, q.3) + top * up * reach;
        let out = (side * aside + top * up).normalize_or(top);
        (a.0.lerp(b.0, t) + from, along, out)
    }

    /// Skin spread between rays, each from its root to its tip. Between two
    /// rays its edge hangs back by a share of their length, and it hangs
    /// aside by `slack`. It is one sheet: whoever draws it draws both faces.
    fn web(
        &mut self,
        rays: &[(Vec3, Vec3)],
        sag: f32,
        slack: Vec3,
        ink: (Vec3, Vec3),
        mirrored: bool,
    ) {
        let from = self.corners.len();
        const ROWS: usize = 2;
        let (root, edge) = ink;
        let mut far = 0.0;
        let mut last: Vec<u32> = Vec::new();
        for n in 0..2 * rays.len() - 1 {
            let (a, b) = (rays[n / 2], rays[n.div_ceil(2)]);
            let between = n % 2 == 1;
            let foot = (a.0 + b.0) * 0.5;
            let tip = (a.1 + b.1) * 0.5;
            let tip = if between {
                tip.lerp(foot, sag) + slack
            } else {
                tip
            };
            // The rays are bone under skin, and darker.
            let dark = if between { 1.0 } else { 0.55 };
            let row: Vec<u32> = (0..=ROWS)
                .map(|k| {
                    let t = k as f32 / ROWS as f32;
                    self.point(Corner {
                        at: foot.lerp(tip, t),
                        tint: root.lerp(edge, t) * dark,
                        hide: Hide::Web,
                        on_hide: [far, t * foot.distance(tip)],
                        on_marks: [far, t, f32::from(u8::from(mirrored))],
                    })
                })
                .collect();
            if !last.is_empty() {
                self.join(&last, &row);
            }
            last = row;
            if n + 1 < 2 * rays.len() - 1 {
                let next = (rays[n.div_ceil(2)], rays[(n + 1).div_ceil(2)]);
                far += tip.distance((next.0.1 + next.1.1) * 0.5) * 0.8;
            }
        }
        // Its figure is told from its middle.
        for c in &mut self.corners[from..] {
            c.on_marks[0] -= far * 0.5;
        }
    }

    /// An eye sunk in the side of a skull and turned a little ahead.
    fn sunk_eye(&mut self, mid: Vec3, half: f32, side: f32, shut: f32, look: Look) {
        self.turned_eye(mid, half, side, (shut, 0.28), look);
    }

    /// And one turned so far ahead, `shut` and `ahead`: what hunts looks
    /// before it, and what is hunted about it.
    fn turned_eye(&mut self, mid: Vec3, half: f32, side: f32, how: (f32, f32), look: Look) {
        let (shut, ahead) = how;
        let from = self.corners.len();
        self.eye(mid, half, side, shut, look);
        let turn = Quat::from_rotation_y(side * ahead);
        for c in &mut self.corners[from..] {
            c.at = mid + turn * (c.at - mid);
        }
    }

    /// Keeled scutes down a spine, `size` against its width there.
    fn keel(&mut self, spine: &[Rib], over: std::ops::Range<usize>, size: f32, tint: Vec3) {
        for k in over {
            let (a, along, _, up) = Self::rib(spine, k);
            let (b, _, _, next) = Self::rib(spine, k + 1);
            // Close together on short lengths, but never crowded.
            let many = (a.distance(b) / 0.15).round().clamp(0.0, 3.0) as usize;
            for n in 0..many {
                // No two alike, nor evenly set.
                let own = lot(8 * k + n, 61);
                let t = (n as f32 + 0.3 + 0.4 * own) / many as f32;
                let out = up.lerp(next, t).normalize();
                let mix = |a: f32, b: f32| a + (b - a) * t;
                let reach = mix(spine[k].4, spine[k + 1].4);
                let high = (0.020 + size * mix(spine[k].3, spine[k + 1].3))
                    * (0.62 + 0.76 * lot(8 * k + n, 62));
                let foot = a.lerp(b, t) + out * (reach - 0.004);
                self.scute(foot, along, high * 1.5, high * 0.75, high, tint);
            }
        }
    }

    /// An ear: a leaf of skin rolled into a cup, from its root to its tip,
    /// with its half-widths on the way, and to where its hollow lies.
    fn ear(&mut self, root: Vec3, tip: Vec3, wide: [f32; 5], hollow: Vec3, ink: (Vec3, Vec3)) {
        let mut last: Option<[u32; 6]> = None;
        for (t, wide) in [0.0, 0.25, 0.6, 0.85, 1.0].into_iter().zip(wide) {
            let mid = root.lerp(tip, t);
            let to = [Vec3::Z * -1.0, hollow, Vec3::Z];
            let ring: [u32; 6] = std::array::from_fn(|n| {
                let inner = n >= 3;
                let at = mid + to[n % 3] * wide * if inner { 0.93 } else { 1.0 };
                self.point(Corner {
                    at,
                    tint: if inner { ink.1 } else { ink.0 },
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

    /// A claw at the end of a finger or a toe.
    fn claw(&mut self, root: Vec3, way: Vec3, down: Vec3, half: f32, long: f32) {
        self.tube(
            &[
                (root - way * half, half),
                (root + way * long * 0.5 - down * long * 0.06, half * 0.72),
                (root + way * long + down * long * 0.30, 0.0),
            ],
            5,
            Hide::Horn,
            (BONE * 0.42, DARK * 0.7),
        );
    }

    /// A tube that ends in a point leaves faces of no size there: without
    /// them.
    fn trimmed(mut self) -> Self {
        let at = |k: u32| self.corners[k as usize].at;
        let whole = |t: &[u32]| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length() > 1e-7;
        let mut parts: Vec<(usize, Part)> = Vec::new();
        let mut kept: Vec<u32> = Vec::with_capacity(self.triangles.len());
        for (n, t) in self.triangles.chunks_exact(3).enumerate() {
            if whole(t) {
                let part = self.part(n);
                if parts.last().is_none_or(|p| p.1 != part) {
                    parts.push((kept.len(), part));
                }
                kept.extend(t);
            }
        }
        (self.parts, self.triangles) = (parts, kept);
        self
    }
}

/// A place on an eye: its front corner lies lower than its hind one, which
/// is the slant of a thing that hunts.
fn slanted(x: f32, y: f32, z: f32) -> Vec3 {
    let (s, c) = SLANT.sin_cos();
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

/// What a table gives between its rows.
fn table(rows: &[(f32, f32)], at: f32) -> f32 {
    let k = rows.partition_point(|r| r.0 <= at).clamp(1, rows.len() - 1);
    let (a, b) = (rows[k - 1], rows[k]);
    a.1 + (b.1 - a.1) * ((at - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

/// Soft steps from 0 to 1.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lot(k: usize, salt: u64) -> f32 {
    (mix(k as u64 ^ (salt << 32)) >> 40) as f32 / (1u64 << 24) as f32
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

/// Brings a picture down to so many colours: each spot takes the nearest, and
/// each colour moves to the middle of the spots that took it, until they
/// rest. No dots are mixed in between.
fn few(picture: &mut [Vec3], many: usize) {
    if picture.is_empty() {
        return;
    }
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

/// How wide a body is at a share of its length, against its widest.
fn girth_at(spine: &[Rib], v: f32) -> f32 {
    let way = lengths(spine);
    let far = v * way[way.len() - 1];
    let k = way
        .iter()
        .rposition(|w| *w <= far)
        .unwrap_or(0)
        .min(way.len() - 2);
    let t = ((far - way[k]) / (way[k + 1] - way[k])).clamp(0.0, 1.0);
    let widest = spine.iter().map(|r| r.3).fold(0.0, f32::max);
    (spine[k].3 + (spine[k + 1].3 - spine[k].3) * t) / widest
}

/// The marks of the whole hide, from 0 to 1, `AROUND` by `ALONG`, from the
/// tip of the tail to the snout. Gray and Scott's two stuffs: one is fed in,
/// the other lives on it, makes more of itself and fades. On a thin part of
/// the body the way around is short, so what spreads around it soon meets
/// itself. `young` is how thin the body was, against what it has come to,
/// when its marks were laid down: marked while it is thin all over, it is
/// striped all over.
fn marks(spine: &[Rib], young: f32, seed: u64) -> Vec<f32> {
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
        .map(|y| {
            (girth_at(spine, (y as f32 + 0.5) / ALONG as f32) * young)
                .max(0.02)
                .powi(-2)
        })
        .collect();
    // What is thin starts from rings: a spot there is a ring at once.
    for y in (4..ALONG).step_by(14) {
        if girth_at(spine, (y as f32 + 0.5) / ALONG as f32) * young < 0.62 {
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
            (true, 3300, Beast::horned_monitor),
            (false, 6500, |c| {
                Beast::upright(&Upright::new(Race::Umber, false), c)
            }),
            (true, 3700, |c| {
                Beast::upright(&Upright::new(Race::Umber, false), c)
            }),
            (false, 6500, Beast::quilled_hound),
            (true, 3200, Beast::quilled_hound),
            (false, 6500, Beast::burrow_leopard),
            (true, 3400, Beast::burrow_leopard),
            (false, 6500, Beast::croc_leaper),
            (true, 3400, Beast::croc_leaper),
            (false, 6500, Beast::cragwing),
            (true, 3400, Beast::cragwing),
            (false, 6500, Beast::cliff_squatter),
            (true, 3300, Beast::cliff_squatter),
            (false, 6500, |crunched| Beast::rollback(crunched, false)),
            (true, 3300, |crunched| Beast::rollback(crunched, false)),
            (true, 3300, |crunched| Beast::rollback(crunched, true)),
            (false, 6500, Beast::condor),
            (true, 3300, Beast::condor),
            (false, 6500, Beast::bog_horse),
            (true, 3300, Beast::bog_horse),
            (false, 6500, Beast::silverleap),
            (true, 3300, Beast::silverleap),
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
        for (side, plates, b) in [
            (
                256,
                0.050,
                Beast::upright(&Upright::new(Race::Slate, false), true),
            ),
            (384, 0.044, Beast::burrow_leopard(true)),
            (256, 0.048, Beast::cliff_squatter(true)),
            (256, 0.042, Beast::rollback(true, false)),
            (256, 0.050, Beast::condor(true)),
            (512, 0.070, Beast::bog_horse(true)),
            (512, 0.060, Beast::silverleap(true)),
        ] {
            let paint = Paint {
                side,
                plates,
                face: 1.0,
                marks: None,
            };
            let skin = b.painted(paint);
            assert_eq!(skin.dots, b.painted(paint).dots);
            assert_eq!(skin.at.len(), b.triangles.len() / 3);
            let wide = skin.side as f32;
            assert!(
                skin.at
                    .iter()
                    .flatten()
                    .all(|p| p.min_element() >= 0.0 && p.max_element() <= wide)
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
    }

    /// The marks settle: neither all bare nor all dark; the same each time;
    /// and on the thin of the tail they run around it.
    #[test]
    fn the_tail_is_ringed() {
        let m = Beast::horned_marks(1);
        assert_eq!(m, Beast::horned_marks(1));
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

    /// Whatever the dice give, an upright one is whole and stands, is no
    /// dearer than the others, and is the same again from the same seed.
    #[test]
    fn no_two_are_alike() {
        let made = |race, seed| Beast::upright(&Upright::born(race, seed), true);
        for race in [Race::Umber, Race::Slate] {
            let mut seen = std::collections::BTreeSet::new();
            for seed in 0..60 {
                let b = made(race, seed);
                assert!(b.corners.iter().all(|c| c.at.is_finite()));
                let low = b.corners.iter().map(|c| c.at.y).fold(f32::MAX, f32::min);
                assert!(low.abs() < 0.06, "{race:?} {seed} stands at {low}");
                let faces = b.triangles.len() / 3;
                assert!(faces < 5800, "{race:?} {seed} has {faces} faces");
                let high = b.corners.iter().map(|c| c.at.y).fold(0.0, f32::max);
                seen.insert((high * 1e5) as u32);
            }
            assert!(seen.len() > 50, "only {} heights", seen.len());
        }
        let (a, b) = (made(Race::Slate, 9), made(Race::Slate, 9));
        assert!(a.corners.iter().zip(&b.corners).all(|(a, b)| a.at == b.at));
    }

    /// Full-grown fangs reach below the lower jaw, and small ones do not.
    #[test]
    fn fangs_pass_the_jaw() {
        for (fangs, past) in [(0.0, false), (1.0, true)] {
            let kind = Upright {
                fangs,
                ..Upright::new(Race::Umber, true)
            };
            let b = Beast::upright(&kind, true);
            // Before the chin's end there are but the jaw and the fangs.
            let front = || b.corners.iter().filter(|c| (1.09..1.17).contains(&c.at.x));
            let low = |bare: bool| {
                front()
                    .filter(|c| c.at.y > 1.0 && (c.hide == Hide::Bare) == bare)
                    .map(|c| c.at.y)
                    .fold(f32::MAX, f32::min)
            };
            assert_eq!(low(true) < low(false) - 0.03, past, "fangs of {fangs}");
        }
    }

    /// Every garb is cut so that hardly any skin comes out through it, on the
    /// leanest as on the heaviest: no more than a hand's breadth or two.
    #[test]
    fn clothes_fit() {
        for (n, garb) in Garb::ALL.into_iter().enumerate() {
            for (build, bent) in [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                for female in [false, true] {
                    let kind = Upright {
                        garb: Some(garb),
                        build,
                        bent,
                        ..Upright::new([Race::Umber, Race::Slate][n % 2], female)
                    };
                    let pokes = Beast::upright(&kind, true).pokes();
                    let skin: f32 = pokes.iter().map(|p| p.skin).sum();
                    assert!(skin < 0.030, "{garb:?} at {build} {bent}: {skin} of skin");
                }
            }
        }
    }
}
