//! The fitting room: how clothes are cut to a body, and where they do not
//! fit it.
//!
//! Every triangle of a beast knows what part it is of (`Part`), so what is
//! worn can be told from who wears it. Where skin comes out through a cloth
//! the cloth lies just beneath it: from every place on the skin a line goes
//! in, and if it meets cloth before it has come out of the body again, the
//! body pokes through there. What lies under yet another cloth is not seen,
//! and does not count.

use super::{Beast, Hide, Part};
use glam::Vec3;

/// How a garb is cut, against the common, in metres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fit {
    /// Further from the body all over.
    pub slack: f32,
    /// The hem higher, and with less than 0 lower.
    pub hem: f32,
    /// Sleeves wider.
    pub sleeve: f32,
    /// Hood and veil wider.
    pub hood: f32,
}

/// A place where the body comes out through what it wears.
#[derive(Clone, Copy, Debug)]
pub struct Poke {
    pub at: Vec3,
    /// Through what, and by how much, in metres.
    pub through: Part,
    pub deep: f32,
    /// How much skin that place stands for, in square metres.
    pub skin: f32,
}

/// Deeper than this under the skin it is another cloth, or the other side.
const DEEP: f32 = 0.09;
/// So far out another cloth still hides it.
const HIDDEN: f32 = 0.45;

/// How far along a line a triangle is met.
fn met(from: Vec3, way: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (e, f) = (b - a, c - a);
    let p = way.cross(f);
    let det = e.dot(p);
    if det.abs() < 1e-10 {
        return None;
    }
    let to = from - a;
    let u = to.dot(p) / det;
    let q = to.cross(e);
    let v = way.dot(q) / det;
    let far = f.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 1e-4).then_some(far)
}

impl Beast {
    fn corners_of(&self, triangle: usize) -> [Vec3; 3] {
        let t = &self.triangles[triangle * 3..triangle * 3 + 3];
        [0, 1, 2].map(|k| self.corners[t[k] as usize].at)
    }

    /// For every triangle whether its corners run so that it looks out of the
    /// piece of the beast it is of. Out of a piece is away from its middle,
    /// taken all together.
    pub fn outward(&self) -> Vec<bool> {
        let mut out = vec![true; self.triangles.len() / 3];
        for piece in self.pieces().0 {
            let faces = || piece.triangles.iter().map(|(n, _)| self.corners_of(*n));
            let count = (piece.triangles.len() * 3).max(1) as f32;
            let mid = faces().flatten().sum::<Vec3>() / count;
            let side = faces()
                .map(|t| (t[1] - t[0]).cross(t[2] - t[0]).dot(t[0] - mid))
                .sum::<f32>();
            for (n, _) in &piece.triangles {
                out[*n] = side >= 0.0;
            }
        }
        out
    }

    /// Where the body pokes through its clothes.
    pub fn pokes(&self) -> Vec<Poke> {
        let many = self.triangles.len() / 3;
        let cloth: Vec<(Part, [Vec3; 3])> = (0..many)
            .filter(|n| {
                let hide = self.corners[self.triangles[n * 3] as usize].hide;
                !matches!(self.part(*n), Part::Body | Part::Webs) && hide == Hide::Cloth
            })
            .map(|n| (self.part(n), self.corners_of(n)))
            .collect();
        if cloth.is_empty() {
            return Vec::new();
        }
        let body: Vec<[Vec3; 3]> = (0..many)
            .filter(|n| self.part(*n) == Part::Body)
            .map(|n| self.corners_of(n))
            .collect();
        let near = |t: &[Vec3; 3], p: Vec3| {
            let mid = (t[0] + t[1] + t[2]) / 3.0;
            let wide = t.iter().map(|c| c.distance(mid)).fold(0.0, f32::max);
            mid.distance(p) < wide + DEEP
        };
        let outward = self.outward();
        let mut out = Vec::new();
        for face in (0..many).filter(|n| self.part(*n) == Part::Body) {
            let t = &self.corners_of(face);
            {
                let n = (t[1] - t[0]).cross(t[2] - t[0]) * if outward[face] { 1.0 } else { -1.0 };
                let skin = n.length() * 0.5;
                let n = n.normalize_or_zero();
                // Its middle, and halfway from there to its corners.
                let mid = (t[0] + t[1] + t[2]) / 3.0;
                for at in [
                    mid,
                    mid.lerp(t[0], 0.6),
                    mid.lerp(t[1], 0.6),
                    mid.lerp(t[2], 0.6),
                ] {
                    let hit = cloth
                        .iter()
                        .filter(|(_, c)| near(c, at))
                        .filter_map(|(part, c)| met(at, -n, *c).map(|far| (far, *part)))
                        .filter(|(far, _)| *far < DEEP)
                        .min_by(|a, b| a.0.total_cmp(&b.0));
                    let Some((deep, through)) = hit else {
                        continue;
                    };
                    let hidden = cloth
                        .iter()
                        .filter_map(|(_, c)| met(at, n, *c))
                        .any(|far| far < HIDDEN);
                    // Unless the line has left the body before.
                    let left = hidden
                        || body
                            .iter()
                            .filter(|b| near(b, at))
                            .filter_map(|b| met(at, -n, *b))
                            .any(|far| far < deep);
                    if !left {
                        out.push(Poke {
                            at,
                            through,
                            deep,
                            skin: skin * 0.25,
                        });
                    }
                }
            }
        }
        out
    }
}
