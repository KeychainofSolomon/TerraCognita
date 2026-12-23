//! The planet's surface as six square faces, each split into quarters, again
//! and again.

use glam::{DVec3, I64Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Face {
    XPos,
    XNeg,
    YPos,
    YNeg,
    ZPos,
    ZNeg,
}

impl Face {
    pub const ALL: [Face; 6] = [
        Face::XPos,
        Face::XNeg,
        Face::YPos,
        Face::YNeg,
        Face::ZPos,
        Face::ZNeg,
    ];

    /// Outward direction, then the directions of increasing `x` and `y`.
    /// The three are right-handed on every face, so triangles always wind the same way.
    pub(crate) const fn axes(self) -> [I64Vec3; 3] {
        use I64Vec3 as V;
        match self {
            Face::XPos => [V::X, V::Y, V::Z],
            Face::XNeg => [V::NEG_X, V::Z, V::Y],
            Face::YPos => [V::Y, V::Z, V::X],
            Face::YNeg => [V::NEG_Y, V::X, V::Z],
            Face::ZPos => [V::Z, V::X, V::Y],
            Face::ZNeg => [V::NEG_Z, V::Y, V::X],
        }
    }

    fn facing(normal: I64Vec3) -> Face {
        Face::ALL
            .into_iter()
            .find(|f| f.axes()[0] == normal)
            .expect("an axis direction")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    XLow,
    XHigh,
    YLow,
    YHigh,
}

impl Edge {
    pub const ALL: [Edge; 4] = [Edge::XLow, Edge::XHigh, Edge::YLow, Edge::YHigh];
}

/// The name of one square of the surface. It alone decides what is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PatchId {
    pub face: Face,
    /// 0 is a whole face. Each level halves the width.
    pub level: u8,
    pub x: u32,
    pub y: u32,
}

impl PatchId {
    pub const MAX_LEVEL: u8 = 24;

    pub const fn root(face: Face) -> Self {
        Self {
            face,
            level: 0,
            x: 0,
            y: 0,
        }
    }

    /// Every patch of one level.
    pub fn all(level: u8) -> impl Iterator<Item = PatchId> {
        let n = 1u32 << level;
        Face::ALL.into_iter().flat_map(move |face| {
            (0..n).flat_map(move |y| (0..n).map(move |x| PatchId { face, level, x, y }))
        })
    }

    pub fn children(self) -> [PatchId; 4] {
        [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| PatchId {
            level: self.level + 1,
            x: self.x * 2 + i,
            y: self.y * 2 + j,
            ..self
        })
    }

    pub fn parent(self) -> Option<PatchId> {
        (self.level > 0).then(|| PatchId {
            level: self.level - 1,
            x: self.x / 2,
            y: self.y / 2,
            ..self
        })
    }

    /// The patch of the same level on the other side of an edge.
    pub fn neighbour(self, edge: Edge) -> PatchId {
        // Work in half-widths from the face centre, where patch centres are odd numbers.
        let n = 1i64 << self.level;
        let (a, b) = (2 * i64::from(self.x) + 1 - n, 2 * i64::from(self.y) + 1 - n);
        let (a2, b2) = match edge {
            Edge::XLow => (a - 2, b),
            Edge::XHigh => (a + 2, b),
            Edge::YLow => (a, b - 2),
            Edge::YHigh => (a, b + 2),
        };
        let [out, u, v] = self.face.axes();
        let on_cube = if a2.abs() < n && b2.abs() < n {
            out * n + u * a2 + v * b2
        } else {
            // Over the edge: the step continues down the side of the cube.
            let (side, along) = if a2.abs() > n {
                (u * a2.signum(), v * b)
            } else {
                (v * b2.signum(), u * a)
            };
            side * n + out * (n - 1) + along
        };
        let normal = on_cube / n; // Only the outward coordinate reaches a full n.
        let face = Face::facing(normal);
        let [_, u, v] = face.axes();
        let index = |axis: I64Vec3| ((on_cube.dot(axis) + n - 1) / 2) as u32;
        PatchId {
            face,
            level: self.level,
            x: index(u),
            y: index(v),
        }
    }

    /// The patch of a level that a direction from the planet's centre passes through.
    pub fn containing(direction: DVec3, level: u8) -> PatchId {
        let along = |a: I64Vec3| direction.dot(a.as_dvec3());
        let face = Face::ALL
            .into_iter()
            .max_by(|a, b| along(a.axes()[0]).total_cmp(&along(b.axes()[0])))
            .expect("there are six faces");
        let [out, u, v] = face.axes();
        let n = 1u32 << level;
        let index = |axis: I64Vec3| {
            let t = libm::atan(along(axis) / along(out)) / std::f64::consts::FRAC_PI_4;
            (((t + 1.0) * 0.5 * f64::from(n)) as u32).min(n - 1)
        };
        PatchId {
            face,
            level,
            x: index(u),
            y: index(v),
        }
    }

    /// Direction from the planet's centre to a point in this patch, where
    /// `i` and `j` run from 0 to `cells`.
    pub fn direction(self, i: u32, j: u32, cells: u32) -> DVec3 {
        let total = f64::from(cells) * (1u64 << self.level) as f64;
        // Exact as long as `cells` is a power of two, so both sides of an edge
        // arrive at identical numbers.
        let place = |patch: u32, k: u32| {
            (f64::from(patch) * f64::from(cells) + f64::from(k)) * 2.0 / total - 1.0
        };
        let (a, b) = (even_out(place(self.x, i)), even_out(place(self.y, j)));
        let [out, u, v] = self.face.axes().map(|x| x.as_dvec3());
        unit(out + u * a + v * b)
    }

    /// Typical distance between points, in planet radii.
    pub fn spacing(level: u8, cells: u32) -> f64 {
        std::f64::consts::FRAC_PI_2 / (f64::from(cells) * (1u64 << level) as f64)
    }
}

/// Tangent correction. Without it the largest squares would have five times
/// the area of the smallest; with it, 1.4 times.
pub(crate) fn even_out(t: f64) -> f64 {
    if t.abs() == 1.0 {
        return t; // tan(45°) comes out a hair below 1, which would open cracks.
    }
    libm::tan(t * std::f64::consts::FRAC_PI_4)
}

/// Scales to length 1, always adding in the same order.
pub(crate) fn unit(v: DVec3) -> DVec3 {
    let length = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    DVec3::new(v.x / length, v.y / length, v.z / length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_touch_and_agree() {
        for level in 0..4 {
            for id in PatchId::all(level) {
                let mut seen = Vec::new();
                for edge in Edge::ALL {
                    let n = id.neighbour(edge);
                    assert!(
                        n.x < 1 << level && n.y < 1 << level,
                        "{id:?} {edge:?} {n:?}"
                    );
                    assert_ne!(n, id);
                    assert!(
                        Edge::ALL.iter().any(|e| n.neighbour(*e) == id),
                        "{id:?} {edge:?} {n:?}"
                    );
                    // Two corners must be shared, to the last bit.
                    let corners = |p: PatchId| {
                        [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| p.direction(i, j, 1))
                    };
                    let shared = corners(id)
                        .iter()
                        .filter(|c| corners(n).contains(c))
                        .count();
                    assert_eq!(shared, 2, "{id:?} {edge:?} {n:?}");
                    seen.push(n);
                }
                seen.sort();
                seen.dedup();
                assert_eq!(seen.len(), 4, "four different neighbours of {id:?}");
            }
        }
    }

    #[test]
    fn a_patch_contains_its_own_middle() {
        for level in [0, 1, 3, 11, 18] {
            for id in PatchId::all(level.min(3)) {
                let id = PatchId {
                    level,
                    x: id.x << (level - level.min(3)),
                    y: id.y << (level - level.min(3)),
                    ..id
                };
                assert_eq!(PatchId::containing(id.direction(1, 1, 2), level), id);
            }
        }
    }

    #[test]
    fn children_and_parents_match() {
        let id = PatchId {
            face: Face::YNeg,
            level: 5,
            x: 19,
            y: 6,
        };
        for c in id.children() {
            assert_eq!(c.parent(), Some(id));
        }
        assert_eq!(id.direction(0, 0, 2), id.children()[0].direction(0, 0, 2));
        assert_eq!(id.direction(1, 1, 2), id.children()[3].direction(0, 0, 2));
        assert_eq!(PatchId::root(Face::XPos).parent(), None);
    }

    #[test]
    fn squares_are_close_to_equal_in_size() {
        let (mut small, mut large) = (f64::MAX, 0.0f64);
        for id in PatchId::all(4) {
            let [a, b, c] = [(0, 0), (1, 0), (0, 1)].map(|(i, j)| id.direction(i, j, 1));
            let area = (b - a).cross(c - a).length();
            (small, large) = (small.min(area), large.max(area));
        }
        assert!(large / small < 1.45, "{}", large / small);
    }
}
