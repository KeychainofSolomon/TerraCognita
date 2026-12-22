//! A free-flying camera, from walking pace to orbital speed.

use glam::DVec3;
use tc_coords::{LocalFrame, WorldPos};
use tc_render::View;

pub const EYE_HEIGHT: f64 = 1.7;
const MIN_SPEED: f64 = 0.5;
const MAX_SPEED: f64 = 1.0e8;
/// Seconds to reach most of the wanted speed.
const SMOOTHING: f64 = 0.12;
const MAX_PITCH: f64 = 1.55;

/// The surroundings of a position.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub up: DVec3,
    /// Metres above the ground.
    pub height: f64,
    /// Lowest allowed height.
    pub floor: f64,
}

impl Place {
    /// On flat ground.
    pub fn flat(ground: &LocalFrame, pos: WorldPos) -> Self {
        Self {
            up: ground.up,
            height: ground.local(pos).z,
            floor: EYE_HEIGHT,
        }
    }
}

/// What the player is asking for this frame. Directions are -1 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub right: f64,
    pub forward: f64,
    pub up: f64,
    pub fast: bool,
    /// Turning, in radians.
    pub yaw: f64,
    pub pitch: f64,
    /// Mouse wheel notches.
    pub speed_steps: f64,
}

#[derive(Clone, Debug)]
pub struct Camera {
    pub pos: WorldPos,
    /// Level direction the camera faces. Always perpendicular to up.
    heading: DVec3,
    pitch: f64,
    velocity: DVec3,
    /// Metres per second.
    pub speed: f64,
}

impl Camera {
    /// `yaw` turns clockwise from north and `pitch` tilts up, in degrees.
    pub fn new(frame: &LocalFrame, pos: WorldPos, yaw: f64, pitch: f64, speed: f64) -> Self {
        let yaw = yaw.to_radians();
        Self {
            pos,
            heading: frame.north * yaw.cos() + frame.east * yaw.sin(),
            pitch: pitch.to_radians().clamp(-MAX_PITCH, MAX_PITCH),
            velocity: DVec3::ZERO,
            speed,
        }
    }

    pub fn forward(&self, up: DVec3) -> DVec3 {
        self.heading * self.pitch.cos() + up * self.pitch.sin()
    }

    pub fn view(&self, up: DVec3, fov_degrees: f32) -> View {
        View {
            pos: self.pos,
            forward: self.forward(up),
            up,
            fov_y: fov_degrees.to_radians(),
        }
    }

    /// Moves the camera. `place` describes the surroundings of any position.
    pub fn update(&mut self, input: &Input, dt: f64, place: impl Fn(WorldPos) -> Place) {
        let up = place(self.pos).up;
        self.level(up);
        let right = self.heading.cross(up);
        self.heading = self.heading * input.yaw.cos() + right * input.yaw.sin();
        let right = self.heading.cross(up);
        self.pitch = (self.pitch + input.pitch).clamp(-MAX_PITCH, MAX_PITCH);
        self.speed = (self.speed * 1.25f64.powf(input.speed_steps)).clamp(MIN_SPEED, MAX_SPEED);

        let mut wish = right * input.right + self.forward(up) * input.forward + up * input.up;
        if wish.length_squared() > 1.0 {
            wish = wish.normalize();
        }
        wish *= self.speed * if input.fast { 5.0 } else { 1.0 };
        // Written so that the result does not depend on the frame rate.
        let keep = (-dt / SMOOTHING).exp();
        let travelled = wish * dt + (self.velocity - wish) * SMOOTHING * (1.0 - keep);
        self.velocity = wish + (self.velocity - wish) * keep;
        self.pos = self.pos.offset(travelled);

        let Place { up, height, floor } = place(self.pos);
        if height < floor {
            self.pos = self.pos.offset(up * (floor - height));
            self.velocity -= up * self.velocity.dot(up).min(0.0);
        }
        self.level(up);
    }

    /// Keeps the heading level when "up" changes, as it does on a round planet.
    fn level(&mut self, up: DVec3) {
        self.heading = (self.heading - up * self.heading.dot(up)).normalize();
    }

    /// Scales the speed with a change in height, so that flying feels the same
    /// near the ground and in orbit.
    pub fn adapt_speed(&mut self, height_before: f64, height_after: f64) {
        let ratio = height_after.max(2.0) / height_before.max(2.0);
        self.speed = (self.speed * ratio).clamp(MIN_SPEED, MAX_SPEED);
    }

    pub fn current_speed(&self) -> f64 {
        self.velocity.length()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (LocalFrame, Camera) {
        let f = LocalFrame::on_sphere(DVec3::new(0.48, 0.6, 0.64), tc_coords::EARTH_RADIUS);
        (f, Camera::new(&f, f.at(0.0, 0.0, 100.0), 0.0, 0.0, 10.0))
    }

    #[test]
    fn distance_travelled_does_not_depend_on_frame_rate() {
        let input = Input {
            forward: 1.0,
            right: 0.5,
            ..Default::default()
        };
        let run = |fps: u32| {
            let (f, mut c) = setup();
            for _ in 0..fps * 2 {
                c.update(&input, 1.0 / f64::from(fps), |p| Place::flat(&f, p));
            }
            f.local(c.pos)
        };
        assert!((run(30) - run(240)).length() < 1e-4);
    }

    #[test]
    fn directions_are_what_the_player_expects() {
        let (f, start) = setup();
        let go = |input: Input| {
            let mut c = start.clone();
            for _ in 0..60 {
                c.update(&input, 1.0 / 60.0, |p| Place::flat(&f, p));
            }
            f.local(c.pos) - f.local(start.pos)
        };
        assert!(
            go(Input {
                forward: 1.0,
                ..Default::default()
            })
            .y > 5.0
        );
        assert!(
            go(Input {
                right: 1.0,
                ..Default::default()
            })
            .x > 5.0
        );
        assert!(
            go(Input {
                up: 1.0,
                ..Default::default()
            })
            .z > 5.0
        );
        let mut c = start.clone();
        c.update(
            &Input {
                yaw: 0.5,
                ..Default::default()
            },
            0.01,
            |p| Place::flat(&f, p),
        );
        assert!(
            c.forward(f.up).dot(f.east) > 0.4,
            "turning right faces east"
        );
    }

    #[test]
    fn stays_above_ground_and_within_speed_limits() {
        let (f, mut c) = setup();
        for _ in 0..600 {
            c.update(
                &Input {
                    up: -1.0,
                    speed_steps: 1.0,
                    ..Default::default()
                },
                0.05,
                |p| Place::flat(&f, p),
            );
        }
        assert!((f.local(c.pos).z - EYE_HEIGHT).abs() < 1e-6);
        assert_eq!(c.speed, MAX_SPEED);
    }

    /// Fly over the pole and halfway round. The view must not flip or tilt.
    #[test]
    fn flying_around_a_planet_is_steady() {
        let radius = 1.0e6;
        let place = |p: WorldPos| Place {
            up: p.0.normalize(),
            height: p.0.length() - radius,
            floor: 10.0,
        };
        let start = LocalFrame::on_sphere(DVec3::new(0.02, 0.0, 1.0), radius);
        let mut c = Camera::new(&start, start.at(0.0, 0.0, 5000.0), 0.0, 0.0, 2.0e4);
        let input = Input {
            forward: 1.0,
            ..Default::default()
        };
        let mut last = c.forward(place(c.pos).up);
        let mut highest_latitude = 0.0f64;
        for _ in 0..60 * 150 {
            c.update(&input, 1.0 / 60.0, place);
            let p = place(c.pos);
            let now = c.forward(p.up);
            assert!(now.dot(last) > 0.999, "the view jumped");
            assert!(now.dot(p.up).abs() < 1e-6, "the view tilted");
            highest_latitude = highest_latitude.max(p.up.y);
            last = now;
        }
        assert!(highest_latitude > 0.999, "passed the pole");
        assert!(
            c.pos.0.normalize().dot(start.up) < -0.5,
            "reached the far side"
        );
    }
}
