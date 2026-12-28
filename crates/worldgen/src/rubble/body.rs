//! A rock from the sky as a body to look at.
//!
//! A rock of the belt is numbers until something needs more than numbers:
//! when it meets the air, when a piece of it lies on the ground. Then this
//! page makes its body, from the same numbers every time, so a rock looks
//! the same to everyone who sees it and on every visit.
//!
//! **How a body is made.** Not from a model: grown by rule, as the plants
//! are. A ball of flat faces is pressed into a shape that is longer than it
//! is wide and wider than it is thick, as broken stone is; lumped; cut by
//! flat breaks, where it once split from its neighbour; and dented by what
//! has struck it since. A body that has come through the air is another
//! thing to look at: its front is rounded off, its skin is a thin black
//! crust, and iron is covered in hollows like thumbprints in clay.
//!
//! **How fine.** Four grades, from 20 flat faces for a speck in the sky to
//! 1280 for one that fills the view: the budget of a tree. Whoever draws
//! it picks the grade by how large it stands in the picture.
//!
//! Left out: holes and overhangs (one distance from the middle for each
//! direction, so a body is star-shaped); a rubble heap as separate stones;
//! pictures on its faces (it has a colour to each corner, from what it is
//! made of, and goes through the same filter of the look as all else).

use super::matter::{Matter, Origin, SKY_IRON, Share, contents};
use crate::seed::mix;
use glam::{DVec3, Vec3};

/// Whether a body is as it drifts in the belt or as it comes through air.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worn {
    /// In the belt: sharp breaks, old dents.
    Space,
    /// Through the air: rounded in front, crusted black, thumb-printed.
    Air,
}

/// What a body is made from.
#[derive(Clone, Copy, Debug)]
pub struct Make {
    /// Its own number: the same number always gives the same body.
    pub seed: u64,
    /// Metres across at its widest.
    pub width: f64,
    pub origin: Origin,
    pub worn: Worn,
}

/// One corner of a body.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    /// Metres from the body's middle.
    pub at: [f32; 3],
    /// Which way its face looks.
    pub out: [f32; 3],
    pub tint: [f32; 3],
    /// Which of the body's contents shows here: its place in
    /// [`Body::holds`].
    pub of: u8,
}

/// A body: corners, and triangles that name three corners each.
#[derive(Clone, Debug)]
pub struct Body {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u16>,
    /// What it is made of, greatest share first.
    pub holds: Vec<Share>,
    /// Metres: its three widths, greatest first.
    pub widths: [f32; 3],
}

/// How many flat faces a grade has.
pub const FACES: [usize; 4] = [20, 80, 320, 1280];

pub(crate) fn dice(seed: u64, purpose: u64) -> f64 {
    (mix(seed ^ purpose.wrapping_mul(0x9e37_79b9_7f4a_7c15)) >> 11) as f64 / (1u64 << 53) as f64
}

/// A direction that belongs to a seed and a purpose, even over the ball.
pub(crate) fn way(seed: u64, purpose: u64) -> DVec3 {
    let z = 2.0 * dice(seed, purpose) - 1.0;
    let a = std::f64::consts::TAU * dice(seed, purpose ^ 0x5bd1_e995);
    let r = (1.0 - z * z).sqrt();
    DVec3::new(r * a.cos(), r * a.sin(), z)
}

/// A ball of twenty flat faces, each split in four as often as `grade`
/// says. Gives the corners' directions and the triangles.
fn ball(grade: usize) -> (Vec<DVec3>, Vec<u16>) {
    let t = (1.0 + 5f64.sqrt()) / 2.0;
    let mut at: Vec<DVec3> = [
        (-1.0, t, 0.0),
        (1.0, t, 0.0),
        (-1.0, -t, 0.0),
        (1.0, -t, 0.0),
        (0.0, -1.0, t),
        (0.0, 1.0, t),
        (0.0, -1.0, -t),
        (0.0, 1.0, -t),
        (t, 0.0, -1.0),
        (t, 0.0, 1.0),
        (-t, 0.0, -1.0),
        (-t, 0.0, 1.0),
    ]
    .iter()
    .map(|p| DVec3::new(p.0, p.1, p.2).normalize())
    .collect();
    let mut tri: Vec<u16> = vec![
        0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7,
        1, 8, 3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9,
        8, 1,
    ];
    for _ in 0..grade {
        let mut halves = std::collections::HashMap::new();
        let mut next = Vec::with_capacity(tri.len() * 4);
        let mut half = |a: u16, b: u16, at: &mut Vec<DVec3>| {
            *halves.entry((a.min(b), a.max(b))).or_insert_with(|| {
                at.push(((at[a as usize] + at[b as usize]) * 0.5).normalize());
                (at.len() - 1) as u16
            })
        };
        for t in tri.chunks(3) {
            let (a, b, c) = (t[0], t[1], t[2]);
            let (ab, bc, ca) = (
                half(a, b, &mut at),
                half(b, c, &mut at),
                half(c, a, &mut at),
            );
            next.extend_from_slice(&[a, ab, ca, b, bc, ab, c, ca, bc, ab, bc, ca]);
        }
        tri = next;
    }
    (at, tri)
}

/// The shape of one body: how far its skin is from its middle in each
/// direction, before it is brought to its width.
struct Form {
    seed: u64,
    /// How wide and how thick it is against its length.
    wide: f64,
    thick: f64,
    lumps: f64,
    /// Flat breaks: which way each faces, and how far out it lies.
    breaks: Vec<(DVec3, f64)>,
    /// Dents: where, how wide (as an angle) and how deep.
    dents: Vec<(DVec3, f64, f64)>,
    /// The way it flies, if it has come through air.
    front: Option<DVec3>,
    prints: f64,
}

impl Form {
    fn of(make: &Make) -> Self {
        let s = make.seed;
        let d = |p| dice(s, p);
        let iron = matches!(make.origin, Origin::Core | Origin::Seam);
        let soft = matches!(make.origin, Origin::Coaly | Origin::Comet);
        // Broken stone comes out near 1 : 0.7 : 0.5; a soft body is rounder.
        let wide = if soft {
            0.75 + 0.2 * d(1)
        } else {
            0.55 + 0.35 * d(1)
        };
        let thick = wide
            * if soft {
                0.8 + 0.15 * d(2)
            } else {
                0.55 + 0.4 * d(2)
            };
        // Great bodies have pulled themselves rounder than small ones.
        let great = (make.width / 8000.0).clamp(0.0, 1.0);
        let count = if soft { 2 } else { 5 + (6.0 * d(3)) as usize };
        let breaks = (0..count as u64)
            .map(|i| (way(s, 100 + i), 0.62 + 0.3 * dice(s, 200 + i) + 0.2 * great))
            .collect();
        let dents = (0..(3 + (9.0 * d(4)) as u64))
            .map(|i| {
                // Many small, few great.
                let size = 0.12 + 0.75 * dice(s, 400 + i).powi(3);
                (way(s, 300 + i), size, 0.16 * size)
            })
            .collect();
        Self {
            seed: s,
            wide,
            thick,
            lumps: if soft { 0.16 } else { 0.10 },
            breaks,
            dents,
            front: (make.worn == Worn::Air).then(|| way(s, 500)),
            prints: if make.worn == Worn::Air {
                if iron { 0.07 } else { 0.03 }
            } else {
                0.0
            },
        }
    }

    /// How far out the skin is in a direction, and how deep in a dent (0 to
    /// 1) that place lies.
    fn skin(&self, way: DVec3) -> (f64, f64) {
        // Long, wide and thick.
        let mut r = 1.0
            / ((way.x).powi(2) + (way.y / self.wide).powi(2) + (way.z / self.thick).powi(2)).sqrt();
        // Lumps, great and small.
        let lump = crate::noise::value(way * 1.7, self.seed)
            + 0.5 * crate::noise::value(way * 3.9, self.seed ^ 1);
        r *= 1.0 + self.lumps * lump;
        // Flat breaks cut off what stands out beyond them.
        for (faces, far) in &self.breaks {
            let along = way.dot(*faces);
            if along > 0.05 {
                r = r.min(far / along);
            }
        }
        // Dents: a bowl with a low rim.
        let mut deep: f64 = 0.0;
        for (at, size, depth) in &self.dents {
            let off = way.dot(*at).clamp(-1.0, 1.0).acos() / size;
            if off < 1.0 {
                let bowl = 1.0 - off * off;
                r -= depth * bowl;
                deep = deep.max(bowl);
            } else if off < 1.35 {
                r += 0.12 * depth * (1.0 - (off - 1.0) / 0.35);
            }
        }
        if let Some(front) = self.front {
            // The air has rounded what faced it, and left the back as it broke.
            let facing = way.dot(front);
            if facing > 0.0 {
                let round = 0.8 * self.wide.min(1.0);
                r = r * (1.0 - 0.6 * facing) + round * 0.6 * facing;
            }
            // Thumbprints: small hollows all over, deepest on the flanks.
            let print = crate::noise::value(way * 9.0, self.seed ^ 7);
            r -= self.prints * print.max(0.0) * (1.0 - 0.5 * facing.abs());
        }
        (r.max(0.15), deep)
    }
}

impl Make {
    /// A piece that broke off this body: its own number, and as wide as
    /// its share of the body's stuff makes it.
    pub fn piece(&self, which: u64, share: f64) -> Make {
        Make {
            seed: mix(self.seed ^ which.wrapping_mul(0xd1b5_4a32_d192_ed03).wrapping_add(1)),
            width: self.width * share.cbrt(),
            origin: self.origin,
            worn: self.worn,
        }
    }

    /// Seconds for one turn about itself, as it drifts in space. A body
    /// wider than some 200 m is a heap of rubble that would fly apart if it
    /// turned faster than once in 2.2 hours; a smaller one is one stone, and
    /// turns the faster the smaller it is, in minutes or seconds.
    pub fn turns_in(&self) -> f64 {
        const HEAP: f64 = 2.2 * 3600.0;
        if self.width >= 200.0 {
            // From the limit up to ten times as slow.
            HEAP * (1.15 + 9.0 * dice(self.seed, 602).powi(2))
        } else {
            (HEAP * self.width / 200.0 * (0.2 + 2.0 * dice(self.seed, 602))).max(1.0)
        }
    }

    /// Kilograms: a body of this width and shape is about half of the ball
    /// that would hold it.
    pub fn mass(&self) -> f64 {
        0.5 * self.origin.heaviness() * std::f64::consts::PI / 6.0 * self.width.powi(3)
    }

    /// The body, at a grade from 0 (20 faces) to 3 (1280).
    pub fn body(&self, grade: usize) -> Body {
        let grade = grade.min(3);
        let form = Form::of(self);
        let holds = contents(self.origin, self.seed, self.width);
        let (ways, triangles) = ball(grade);
        let skins: Vec<(f64, f64)> = ways.iter().map(|w| form.skin(*w)).collect();
        // Brought to its width: the longest way across is `width`.
        let mut reach = [0.0f64; 3];
        for (w, (r, _)) in ways.iter().zip(&skins) {
            let p = *w * *r;
            reach[0] = reach[0].max(p.x.abs());
            reach[1] = reach[1].max(p.y.abs());
            reach[2] = reach[2].max(p.z.abs());
        }
        let scale = self.width / (2.0 * reach[0].max(reach[1]).max(reach[2]));
        let places: Vec<DVec3> = ways
            .iter()
            .zip(&skins)
            .map(|(w, (r, _))| *w * *r * scale)
            .collect();

        // Which way each corner's face looks: the faces around it, together.
        let mut out = vec![DVec3::ZERO; places.len()];
        for t in triangles.chunks(3) {
            let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let face = (places[b] - places[a]).cross(places[c] - places[a]);
            for i in [a, b, c] {
                out[i] += face;
            }
        }

        let crust = [0.035f32, 0.032, 0.030];
        let corners = ways
            .iter()
            .enumerate()
            .map(|(i, w)| {
                // What shows here: the body's contents lie in patches, each
                // as large as its share.
                let patch =
                    0.5 + 0.5 * crate::noise::value(*w * 2.6, self.seed ^ 0x51).clamp(-1.0, 1.0);
                let mut upto = 0.0;
                let mut of = 0;
                for (k, h) in holds.iter().enumerate() {
                    upto += f64::from(h.share);
                    of = k;
                    if patch <= upto {
                        break;
                    }
                }
                let matter = holds[of].matter;
                let mut tint = matter.colour();
                // Old dents lie in shadow and dust.
                let shade = 1.0 - 0.35 * skins[i].1 as f32;
                tint = tint.map(|v| v * shade);
                if let Some(front) = form.front {
                    // A thin black crust, but for where a piece broke away
                    // late: there the inside shows.
                    let bare = w.dot(front) < -0.55
                        && crate::noise::value(*w * 4.0, self.seed ^ 0x77) > 0.1;
                    if !bare {
                        let iron = matter == Matter::Sky(SKY_IRON);
                        let keep = if iron { 0.35 } else { 0.12 };
                        tint = [0, 1, 2].map(|k| crust[k] * (1.0 - keep) + tint[k] * keep);
                    }
                }
                Corner {
                    at: places[i].as_vec3().to_array(),
                    out: out[i].normalize_or_zero().as_vec3().to_array(),
                    tint,
                    of: of as u8,
                }
            })
            .collect();

        let mut widths = reach.map(|r| (2.0 * r * scale) as f32);
        widths.sort_by(|a, b| b.total_cmp(a));
        Body {
            corners,
            triangles,
            holds,
            widths,
        }
    }
}

impl Body {
    /// Cubic metres inside it.
    pub fn room(&self) -> f64 {
        self.triangles
            .chunks(3)
            .map(|t| {
                let p = |i: u16| Vec3::from(self.corners[i as usize].at).as_dvec3();
                p(t[0]).dot(p(t[1]).cross(p(t[2]))) / 6.0
            })
            .sum()
    }

    /// As a file that programs for looking at shapes can open: corners with
    /// their colours, then faces.
    pub fn as_obj(&self) -> String {
        let mut text = String::from("# A rock from the sky. Metres.\n");
        for c in &self.corners {
            text.push_str(&format!(
                "v {:.3} {:.3} {:.3} {:.4} {:.4} {:.4}\n",
                c.at[0], c.at[1], c.at[2], c.tint[0], c.tint[1], c.tint[2]
            ));
        }
        for t in self.triangles.chunks(3) {
            text.push_str(&format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1));
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(seed: u64, origin: Origin, worn: Worn) -> Make {
        Make {
            seed,
            width: 40.0,
            origin,
            worn,
        }
    }

    #[test]
    fn each_grade_has_its_faces_and_is_closed() {
        for (grade, faces) in FACES.iter().enumerate() {
            let b = make(3, Origin::Mantle, Worn::Space).body(grade);
            assert_eq!(b.triangles.len() / 3, *faces);
            // A closed skin: every edge is shared by two faces, once each way.
            let mut edges = std::collections::HashMap::new();
            for t in b.triangles.chunks(3) {
                for (a, c) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    *edges.entry((a, c)).or_insert(0) += 1;
                }
            }
            assert!(
                edges
                    .iter()
                    .all(|(k, n)| *n == 1 && edges.contains_key(&(k.1, k.0)))
            );
        }
    }

    #[test]
    fn a_body_is_as_wide_as_it_is_said_to_be_and_no_ball() {
        for seed in 0..60 {
            let b = make(seed, Origin::Mantle, Worn::Space).body(2);
            assert!((b.widths[0] - 40.0).abs() < 0.01, "{:?}", b.widths);
            // Longer than wide, wider than thick, and not a splinter.
            assert!(b.widths[2] < 0.97 * b.widths[0], "{seed}: {:?}", b.widths);
            assert!(b.widths[2] > 0.2 * b.widths[0], "{seed}: {:?}", b.widths);
            // It holds less than the ball around it and more than a sliver.
            let ball = std::f64::consts::PI / 6.0 * 40f64.powi(3);
            let room = b.room();
            assert!(
                room > 0.08 * ball && room < 0.8 * ball,
                "{seed}: {}",
                room / ball
            );
            // Every face looks outwards.
            for c in &b.corners {
                let at = Vec3::from(c.at);
                assert!(at.normalize().dot(Vec3::from(c.out)) > -0.2);
            }
        }
    }

    #[test]
    fn the_same_number_gives_the_same_body_and_another_number_another() {
        let a = make(9, Origin::Core, Worn::Space).body(2);
        let b = make(9, Origin::Core, Worn::Space).body(2);
        let c = make(10, Origin::Core, Worn::Space).body(2);
        assert_eq!(a.as_obj(), b.as_obj());
        assert_ne!(a.as_obj(), c.as_obj());
        // A coarser grade is the same body seen from further: its corners
        // are among the finer one's.
        let far = make(9, Origin::Core, Worn::Space).body(1);
        for (f, n) in far.corners.iter().zip(&a.corners) {
            assert_eq!(f.at, n.at);
        }
    }

    #[test]
    fn through_the_air_a_body_is_crusted_black_and_iron_stays_iron() {
        let dark = |b: &Body| {
            b.corners
                .iter()
                .map(|c| c.tint.iter().sum::<f32>())
                .sum::<f32>()
                / b.corners.len() as f32
        };
        for origin in [Origin::Mantle, Origin::Core, Origin::Crust] {
            let space = make(5, origin, Worn::Space).body(2);
            let air = make(5, origin, Worn::Air).body(2);
            assert!(dark(&air) < 0.6 * dark(&space), "{origin:?}");
            assert_eq!(space.holds[0].matter, air.holds[0].matter);
        }
    }

    #[test]
    fn pieces_are_smaller_and_each_its_own() {
        let whole = make(1, Origin::Mantle, Worn::Air);
        let a = whole.piece(0, 0.1);
        let b = whole.piece(1, 0.1);
        assert!((a.width - 40.0 * 0.1f64.cbrt()).abs() < 1e-9);
        assert_ne!(a.seed, b.seed);
        assert_ne!(a.body(1).as_obj(), b.body(1).as_obj());
    }
}
