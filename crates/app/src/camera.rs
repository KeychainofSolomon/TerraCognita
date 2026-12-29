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
    /// Metres of water over the ground here; 0 on land. Height is then
    /// counted from the water, and below it less than 0.
    pub depth: f64,
    /// How high one may rise in the water, counted like `height`: to where it
    /// carries one, or to just under the ice.
    pub lid: f64,
    /// Whether there is only rock here: one cannot be where one asks about.
    pub wall: bool,
    /// Metres and which way bark pushes one off that one leans into, or that
    /// the wind has swung against one.
    pub push: DVec3,
}

/// Metres of water in which one still walks. In deeper water one swims.
pub const WADING: f64 = 1.4;
/// Metres above the bottom that the eye keeps while swimming.
const SKIM: f64 = 0.35;
/// Metres above the water at which one floats.
pub const FLOATS: f64 = 0.20;

impl Place {
    /// On flat ground.
    pub fn flat(ground: &LocalFrame, pos: WorldPos) -> Self {
        Self {
            up: ground.up,
            height: ground.local(pos).z,
            floor: EYE_HEIGHT,
            depth: 0.0,
            lid: FLOATS,
            wall: false,
            push: DVec3::ZERO,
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
    pub heading: DVec3,
    pitch: f64,
    velocity: DVec3,
    /// Metres per second.
    pub speed: f64,
    /// Metres per second while walking.
    pub walk_speed: f64,
    /// Rising (or falling, if negative), in metres per second.
    vertical: f64,
    grounded: bool,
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
            walk_speed: 1.8,
            vertical: 0.0,
            grounded: false,
        }
    }

    /// This camera set down elsewhere, heading and moving as `turn` says.
    pub fn carried(&self, pos: WorldPos, up: DVec3, turn: impl Fn(DVec3) -> DVec3) -> Self {
        let mut own = Self {
            pos,
            heading: turn(self.heading),
            velocity: turn(self.velocity),
            ..self.clone()
        };
        own.level(up);
        own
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
        self.slide(travelled, up, &place);

        let Place {
            up, height, floor, ..
        } = place(self.pos);
        if height < floor {
            self.pos = self.pos.offset(up * (floor - height));
            self.velocity -= up * self.velocity.dot(up).min(0.0);
        }
        self.level(up);
    }

    /// Moves by a step; along a wall if one is in the way.
    fn slide(&mut self, step: DVec3, up: DVec3, place: &impl Fn(WorldPos) -> Place) {
        // Whoever is in rock already may leave it as he likes.
        let stuck = place(self.pos).wall;
        for turn in [0.0f64, 0.6, -0.6, 1.2, -1.2] {
            let turned = glam::DQuat::from_axis_angle(up, turn) * step * turn.cos();
            let to = self.pos.offset(turned);
            if stuck || !place(to).wall {
                self.pos = to;
                return;
            }
        }
        self.velocity = DVec3::ZERO;
    }

    /// Walks over the ground, falling when there is none. `gravity` is in m/s².
    pub fn walk(
        &mut self,
        input: &Input,
        dt: f64,
        gravity: f64,
        place: impl Fn(WorldPos) -> Place,
    ) {
        let up = place(self.pos).up;
        self.level(up);
        let right = self.heading.cross(up);
        self.heading = self.heading * input.yaw.cos() + right * input.yaw.sin();
        let right = self.heading.cross(up);
        self.pitch = (self.pitch + input.pitch).clamp(-MAX_PITCH, MAX_PITCH);
        self.walk_speed = (self.walk_speed * 1.25f64.powf(input.speed_steps)).clamp(0.5, 150.0);

        let before = self.pos;
        let here = place(self.pos);
        if here.depth > WADING && here.height < 0.25 {
            self.swim(input, dt, right, place);
            return;
        }
        let mut wish = right * input.right + self.heading * input.forward;
        if wish.length_squared() > 1.0 {
            wish = wish.normalize();
        }
        wish *= self.walk_speed * if input.fast { 2.5 } else { 1.0 };
        let keep = (-dt / SMOOTHING).exp();
        let level = self.velocity - up * self.velocity.dot(up);
        self.velocity = wish + (level - wish) * keep;
        let step = self.velocity * dt;
        self.slide(step, up, &place);
        let push = place(self.pos).push;
        if push != DVec3::ZERO {
            self.slide(push - up * push.dot(up), up, &place);
        }

        if self.grounded && input.up > 0.0 {
            // The same legs everywhere: 1.2 m high on Earth, and the higher the
            // less one weighs.
            self.vertical = tc_worldgen::gravity::leap();
            self.grounded = false;
        }
        self.vertical -= gravity * dt;
        self.pos = self.pos.offset(up * self.vertical * dt);
        let Place {
            up,
            height,
            floor,
            depth,
            ..
        } = place(self.pos);
        // Follow the ground downhill instead of hopping from bump to bump.
        let sticks = self.grounded && height - floor < 0.3 + step.length();
        if depth > WADING && height < 0.25 {
            // Into the water: it takes the fall away.
            self.vertical = 0.0;
            self.grounded = false;
            self.level(up);
            return;
        }
        if height <= floor || sticks {
            self.pos = self.pos.offset(up * (floor - height));
            self.vertical = 0.0;
            self.grounded = true;
        } else {
            self.grounded = false;
        }
        // The way down can be narrower than the way there: whoever would sink
        // in between rocks where he does not fit stays where he stood.
        if !here.wall && place(self.pos).wall {
            self.pos = before;
            self.velocity = DVec3::ZERO;
            self.vertical = 0.0;
            self.grounded = true;
        }
        self.level(up);
    }

    /// Swims: wherever one looks, up and down as well. Whoever does nothing
    /// hangs where he is. The surface holds one back; the bottom is kept off.
    fn swim(&mut self, input: &Input, dt: f64, right: DVec3, place: impl Fn(WorldPos) -> Place) {
        let up = place(self.pos).up;
        let mut wish = right * input.right + self.forward(up) * input.forward + up * input.up;
        if wish.length_squared() > 1.0 {
            wish = wish.normalize();
        }
        wish *= self.walk_speed * if input.fast { 2.5 } else { 1.0 };
        // Water is slow to let go.
        let keep = (-dt / (SMOOTHING * 3.0)).exp();
        self.velocity = wish + (self.velocity - wish) * keep;
        self.pos = self.pos.offset(self.velocity * dt);
        self.vertical = 0.0;
        self.grounded = false;
        let now = place(self.pos);
        if now.depth <= WADING {
            // Feet on the bottom again: walking takes over.
            self.pos = self.pos.offset(now.up * (now.floor - now.height).max(0.0));
        } else {
            let height = now.height.min(now.lid).max(SKIM - now.depth);
            self.pos = self.pos.offset(now.up * (height - now.height));
        }
        self.level(now.up);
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
            depth: 0.0,
            lid: FLOATS,
            wall: false,
            push: DVec3::ZERO,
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

    #[test]
    fn walking_follows_the_ground_and_falls() {
        let radius = 1.0e6;
        let ground = |p: WorldPos| 40.0 * (p.0.x / 300.0).sin();
        let place = |p: WorldPos| Place {
            up: p.0.normalize(),
            height: p.0.length() - radius - ground(p),
            floor: EYE_HEIGHT,
            depth: 0.0,
            lid: FLOATS,
            wall: false,
            push: DVec3::ZERO,
        };
        let f = LocalFrame::on_sphere(DVec3::new(0.0, 0.2, 1.0), radius);
        let mut c = Camera::new(&f, f.at(0.0, 0.0, 100.0), 90.0, 0.0, 1.0);
        // A 98 m fall takes about four and a half seconds.
        let mut seconds = 0.0;
        while !c.grounded {
            c.walk(&Input::default(), 0.01, tc_worldgen::gravity::EARTH, place);
            seconds += 0.01;
        }
        assert!((4.2..4.8).contains(&seconds), "{seconds}");
        c.walk_speed = 36.0;
        let input = Input {
            forward: 1.0,
            ..Default::default()
        };
        for _ in 0..6000 {
            c.walk(&input, 0.01, tc_worldgen::gravity::EARTH, place);
            assert!(
                (place(c.pos).height - EYE_HEIGHT).abs() < 1e-3,
                "left the ground"
            );
        }
        assert!(f.local(c.pos).x > 1500.0);
    }

    /// A shore that falls off into a sea 30 m deep.
    fn shore(ground: &LocalFrame, pos: WorldPos) -> Place {
        let at = ground.local(pos);
        let bottom = (-0.1 * at.y).max(-30.0);
        let water = bottom.max(0.0);
        Place {
            up: ground.up,
            height: at.z - water,
            floor: EYE_HEIGHT + bottom - water,
            depth: water - bottom,
            lid: FLOATS,
            wall: false,
            push: DVec3::ZERO,
        }
    }

    #[test]
    fn ice_holds_down_whoever_swims_under_it() {
        let f = LocalFrame::on_sphere(DVec3::new(0.48, 0.6, 0.64), tc_coords::EARTH_RADIUS);
        let mut c = Camera::new(&f, f.at(0.0, 200.0, -8.0), 0.0, 0.0, 10.0);
        let place = |p: WorldPos| Place {
            lid: -1.8,
            ..shore(&f, p)
        };
        let rise = Input {
            up: 1.0,
            ..Default::default()
        };
        for _ in 0..60 * 20 {
            c.walk(&rise, 1.0 / 60.0, tc_worldgen::gravity::EARTH, place);
        }
        let high = f.local(c.pos).z;
        assert!((-1.9..-1.7).contains(&high), "{high}");
    }

    #[test]
    fn one_walks_into_the_sea_and_swims() {
        let f = LocalFrame::on_sphere(DVec3::new(0.48, 0.6, 0.64), tc_coords::EARTH_RADIUS);
        let mut c = Camera::new(&f, f.at(0.0, -20.0, 5.0), 0.0, -20.0, 10.0);
        let place = |p: WorldPos| shore(&f, p);
        let ahead = Input {
            forward: 1.0,
            ..Default::default()
        };
        let mut last = f.local(c.pos).z;
        for _ in 0..60 * 60 {
            c.walk(&ahead, 1.0 / 60.0, tc_worldgen::gravity::EARTH, place);
            let now = f.local(c.pos).z;
            assert!((now - last).abs() < 0.8, "a jump from {last} to {now}");
            last = now;
        }
        let at = f.local(c.pos);
        assert!(at.y > 60.0 && at.z < -4.0, "looking down, one dives: {at}");
        assert!(at.z > -30.0, "but not into the ground");
        // Up again: one comes to float at the surface, and stays there.
        let rise = Input {
            up: 1.0,
            ..Default::default()
        };
        for _ in 0..60 * 30 {
            c.walk(&rise, 1.0 / 60.0, tc_worldgen::gravity::EARTH, place);
        }
        let high = f.local(c.pos).z;
        assert!((0.0..0.3).contains(&high), "{high}");
        // And back to the beach.
        c.heading = -c.heading;
        for _ in 0..60 * 120 {
            c.walk(&ahead, 1.0 / 60.0, tc_worldgen::gravity::EARTH, place);
        }
        let at = f.local(c.pos);
        assert!((at.z - (EYE_HEIGHT - 0.1 * at.y)).abs() < 0.05, "{at}");
    }
}
