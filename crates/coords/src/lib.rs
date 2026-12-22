//! Positions at planetary scale.
//!
//! Two types exist so that they cannot be mixed up:
//!
//! * [`WorldPos`]: 64-bit, measured from the planet's centre. The truth.
//! * [`RelPos`]: 32-bit, measured from the camera. The only kind of position
//!   the graphics card receives.

use glam::{DVec3, Vec3};

/// Radius used when nothing else is configured, in metres.
pub const EARTH_RADIUS: f64 = 6_371_000.0;

/// A position measured from the planet's centre, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldPos(pub DVec3);

/// A position measured from the camera, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RelPos(pub Vec3);

impl WorldPos {
    /// Correct conversion: subtract in 64-bit, then shorten to 32-bit.
    #[inline]
    pub fn relative_to(self, camera: WorldPos) -> RelPos {
        RelPos((self.0 - camera.0).as_vec3())
    }

    /// Wrong on purpose: shorten to 32-bit first, then subtract.
    ///
    /// At Earth's radius this moves points by up to about half a metre. It
    /// exists only for the precision demonstration.
    #[inline]
    pub fn naive_relative_to(self, camera: WorldPos) -> RelPos {
        RelPos(self.0.as_vec3() - camera.0.as_vec3())
    }

    #[inline]
    pub fn offset(self, metres: DVec3) -> WorldPos {
        WorldPos(self.0 + metres)
    }
}

/// A flat set of axes standing on a point of the planet.
#[derive(Clone, Copy, Debug)]
pub struct LocalFrame {
    pub origin: WorldPos,
    pub east: DVec3,
    pub north: DVec3,
    pub up: DVec3,
}

impl LocalFrame {
    /// Axes at the point `radius` metres from the centre, in direction `up`.
    pub fn on_sphere(up: DVec3, radius: f64) -> Self {
        let up = up.normalize();
        // Any axis not parallel to `up` works as a reference; switch near the poles.
        let pole = if up.y.abs() < 0.99 {
            DVec3::Y
        } else {
            DVec3::X
        };
        let east = pole.cross(up).normalize();
        let north = up.cross(east);
        Self {
            origin: WorldPos(up * radius),
            east,
            north,
            up,
        }
    }

    /// Position from metres east, north and up of the origin.
    pub fn at(&self, east: f64, north: f64, up: f64) -> WorldPos {
        self.origin
            .offset(self.east * east + self.north * north + self.up * up)
    }

    /// Metres east, north and up of the origin.
    pub fn local(&self, p: WorldPos) -> DVec3 {
        let d = p.0 - self.origin.0;
        DVec3::new(d.dot(self.east), d.dot(self.north), d.dot(self.up))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn directions() -> [DVec3; 5] {
        [
            DVec3::Y,
            DVec3::NEG_Y,
            DVec3::X,
            DVec3::new(0.48, 0.6, 0.64),
            DVec3::new(-0.3, 0.2, -0.9),
        ]
    }

    /// Worst error over many camera positions near a point on an Earth-sized sphere.
    fn worst_error(convert: impl Fn(WorldPos, WorldPos) -> RelPos) -> f64 {
        let mut worst = 0.0f64;
        for dir in directions() {
            let f = LocalFrame::on_sphere(dir, EARTH_RADIUS);
            for i in 0..500 {
                let c = DVec3::new(i as f64 * 0.0137, i as f64 * -0.0071, 1.7);
                let o = DVec3::new(3.21, 12.34, 0.56);
                let got = convert(f.at(o.x, o.y, o.z), f.at(c.x, c.y, c.z))
                    .0
                    .as_dvec3();
                let d = o - c;
                let want = f.east * d.x + f.north * d.y + f.up * d.z;
                worst = worst.max((got - want).length());
            }
        }
        worst
    }

    #[test]
    fn camera_relative_is_sub_millimetre_at_earth_radius() {
        let e = worst_error(WorldPos::relative_to);
        assert!(e < 1e-5, "error {e} m");
    }

    #[test]
    fn naive_method_really_is_bad() {
        let e = worst_error(WorldPos::naive_relative_to);
        assert!(e > 0.1, "the demonstration would show nothing: error {e} m");
    }

    #[test]
    fn frame_axes_are_perpendicular_and_round_trip() {
        for dir in directions() {
            let f = LocalFrame::on_sphere(dir, EARTH_RADIUS);
            assert!(f.east.dot(f.north).abs() < 1e-12);
            assert!(f.east.dot(f.up).abs() < 1e-12);
            assert!(
                (f.east.cross(f.north) - f.up).length() < 1e-12,
                "right-handed"
            );
            let p = DVec3::new(12.5, -7.25, 300.0);
            assert!((f.local(f.at(p.x, p.y, p.z)) - p).length() < 1e-7);
        }
    }
}
