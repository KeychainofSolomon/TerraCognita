//! The dice of the shaders, number for number, for whatever the program has to
//! know as it is drawn: where ice lies, and when lightning strikes.
//! (`random3` and `blotches` in planet.wgsl.)

use glam::{IVec3, Vec3};

pub fn random3(p: Vec3) -> Vec3 {
    let fract = |v: Vec3| v - v.floor();
    let mut q = fract(p * Vec3::new(0.1031, 0.1030, 0.0973));
    q += Vec3::splat(q.dot(Vec3::new(q.y, q.x, q.z) + 33.33));
    fract((Vec3::new(q.x, q.x, q.y) + Vec3::new(q.y, q.x, q.x)) * Vec3::new(q.z, q.y, q.x))
}

/// Soft random blotches, about one unit across, from 0 to 1.
pub fn blotches(p: Vec3) -> f32 {
    let i = p.floor().as_ivec3() + 500;
    let f = p - p.floor();
    let u = f * f * (3.0 - 2.0 * f);
    let at = |x, y, z| random3((i + IVec3::new(x, y, z)).as_vec3()).x;
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let row = |y, z| mix(at(0, y, z), at(1, y, z), u.x);
    let side = |z| mix(row(0, z), row(1, z), u.y);
    mix(side(0), side(1), u.z)
}
