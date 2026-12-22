//! Simple shapes for the test scene, one metre across, standing on z = 0 (up).

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
}

#[derive(Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

/// A cube, 1 x 1 x 1.
pub fn cube() -> Mesh {
    let mut m = Mesh::default();
    for axis in 0..3 {
        for sign in [-1.0f32, 1.0] {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let base = m.vertices.len() as u32;
            for (a, b) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                let mut pos = [0.0; 3];
                pos[axis] = 0.5 * sign;
                pos[u] = a * sign; // mirrored on the negative side to keep the winding
                pos[v] = b;
                pos[2] += 0.5;
                let mut normal = [0.0; 3];
                normal[axis] = sign;
                m.vertices.push(Vertex { pos, normal });
            }
            m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
        }
    }
    m
}

/// A ball, 1 across.
pub fn sphere() -> Mesh {
    const RINGS: u32 = 24;
    const SEGMENTS: u32 = 48;
    let mut m = Mesh::default();
    for r in 0..=RINGS {
        let theta = std::f32::consts::PI * r as f32 / RINGS as f32;
        for s in 0..=SEGMENTS {
            let phi = std::f32::consts::TAU * s as f32 / SEGMENTS as f32;
            let n = [
                theta.sin() * phi.cos(),
                theta.sin() * phi.sin(),
                theta.cos(),
            ];
            m.vertices.push(Vertex {
                pos: [n[0] * 0.5, n[1] * 0.5, n[2] * 0.5 + 0.5],
                normal: n,
            });
        }
    }
    let row = SEGMENTS + 1;
    for r in 0..RINGS {
        for s in 0..SEGMENTS {
            let a = r * row + s;
            m.indices
                .extend([a, a + row, a + 1, a + 1, a + row, a + row + 1]);
        }
    }
    m
}

/// Flat ground as rings around the camera, each wider than the last.
///
/// Rings keep the numbers near the camera small, so the ground stays exact
/// underfoot while still reaching thousands of kilometres.
pub fn ground() -> Mesh {
    const SEGMENTS: u32 = 96;
    const REACH: f32 = 5.0e6;
    let normal = [0.0, 0.0, 1.0];
    let mut m = Mesh::default();
    m.vertices.push(Vertex {
        pos: [0.0; 3],
        normal,
    });
    let mut radius = 0.5;
    let mut rings = 0;
    while radius < REACH {
        for s in 0..SEGMENTS {
            let a = std::f32::consts::TAU * s as f32 / SEGMENTS as f32;
            m.vertices.push(Vertex {
                pos: [radius * a.cos(), radius * a.sin(), 0.0],
                normal,
            });
        }
        radius *= 1.35;
        rings += 1;
    }
    let at = |ring: u32, s: u32| 1 + ring * SEGMENTS + s % SEGMENTS;
    for s in 0..SEGMENTS {
        m.indices.extend([0, at(0, s), at(0, s + 1)]);
        for r in 0..rings - 1 {
            let (a, b, c, d) = (at(r, s), at(r + 1, s), at(r + 1, s + 1), at(r, s + 1));
            m.indices.extend([a, b, c, a, c, d]);
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    /// Every triangle must face the same way as its normals, or it is drawn inside out.
    #[test]
    fn triangles_face_outwards() {
        for (name, m) in [("cube", cube()), ("sphere", sphere()), ("ground", ground())] {
            for t in m.indices.chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.vertices[i as usize]);
                let [p, q, r] = [a, b, c].map(|v| Vec3::from(v.pos));
                let face = (q - p).cross(r - p);
                let normal = Vec3::from(a.normal) + Vec3::from(b.normal) + Vec3::from(c.normal);
                // Triangles at a ball's poles have no area.
                assert!(
                    face.length() < 1e-6 || face.dot(normal) > 0.0,
                    "{name}: {t:?}"
                );
            }
        }
    }
}
