//! The Phase 0 test scene: blocks, balls and scale markers on flat ground.
//!
//! This is not a planet. It stands at the planet's surface distance from the
//! centre to prove that positions, depth and the camera work there.

use crate::camera::{Camera, EYE_HEIGHT};
use glam::{DVec3, Quat, Vec3};
use tc_coords::LocalFrame;
use tc_render::{Object, Shape};

pub struct TestScene {
    pub frame: LocalFrame,
    pub sun: DVec3,
    pub objects: Vec<Object>,
}

pub struct Viewpoint {
    pub name: &'static str,
    /// Metres east, north and up.
    at: [f64; 3],
    yaw: f64,
    pitch: f64,
    speed: f64,
}

pub const VIEWPOINTS: [Viewpoint; 4] = [
    Viewpoint {
        name: "Close-up",
        at: [0.0, -3.2, EYE_HEIGHT],
        yaw: 0.0,
        pitch: -12.0,
        speed: 3.0,
    },
    Viewpoint {
        name: "Blocks",
        at: [-60.0, -150.0, 70.0],
        yaw: 20.0,
        pitch: -14.0,
        speed: 40.0,
    },
    Viewpoint {
        name: "10 km up",
        at: [0.0, -14.0e3, 10.0e3],
        yaw: 12.0,
        pitch: -18.0,
        speed: 3.0e3,
    },
    Viewpoint {
        name: "400 km up",
        at: [0.0, -500.0e3, 400.0e3],
        yaw: 20.0,
        pitch: -24.0,
        speed: 1.0e5,
    },
];

impl Viewpoint {
    pub fn camera(&self, frame: &LocalFrame) -> Camera {
        let [e, n, u] = self.at;
        Camera::new(frame, frame.at(e, n, u), self.yaw, self.pitch, self.speed)
    }
}

/// A repeatable number from 0 to 1. Good enough for a test scene; the world
/// generator will have its own, versioned one.
fn chance(index: u32, salt: u32) -> f32 {
    let mut x = (u64::from(index) << 32) | u64::from(salt);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

impl TestScene {
    pub fn new(radius: f64, blocks: u32) -> Self {
        // An uneven direction, so that all three coordinates are large.
        let frame = LocalFrame::on_sphere(DVec3::new(0.48, 0.6, 0.64), radius);
        let upright = Quat::from_mat3(&glam::Mat3::from_cols(
            frame.east.as_vec3(),
            frame.north.as_vec3(),
            frame.up.as_vec3(),
        ));
        let sun = frame.east * -0.55 + frame.north * 0.45 + frame.up * 0.42;
        let bone = Vec3::new(0.55, 0.52, 0.42);
        let teal = Vec3::new(0.16, 0.50, 0.45);
        let wine = Vec3::new(0.30, 0.05, 0.08);
        let mut objects = Vec::with_capacity(blocks as usize + 16);
        let mut add = |shape, at: [f64; 3], turn: f32, scale: Vec3, color| {
            objects.push(Object {
                shape,
                pos: frame.at(at[0], at[1], at[2]),
                rotation: upright * Quat::from_rotation_z(turn),
                scale,
                color,
            });
        };

        // Small things near the camera, where a shake of a centimetre shows.
        add(
            Shape::Cube,
            [0.0, 0.0, 0.0],
            0.0,
            Vec3::new(2.6, 0.9, 0.55),
            bone * 0.45,
        );
        add(
            Shape::Sphere,
            [-0.85, 0.0, 0.55],
            0.0,
            Vec3::splat(0.6),
            teal,
        );
        add(Shape::Cube, [0.0, 0.0, 0.55], 0.6, Vec3::splat(0.45), bone);
        add(
            Shape::Sphere,
            [0.65, 0.05, 0.55],
            0.0,
            Vec3::splat(0.35),
            wine * 1.6,
        );
        add(
            Shape::Cube,
            [1.05, -0.15, 0.55],
            0.3,
            Vec3::splat(0.1),
            teal * 1.4,
        );

        // Pillars a hundred metres to a hundred kilometres tall.
        let mut size = 100.0f64;
        for (step, bearing) in [28.0f64, 8.0, 38.0, 22.0].into_iter().enumerate() {
            let (s, c) = bearing.to_radians().sin_cos();
            let d = size * 6.0;
            let width = size as f32 * 0.12;
            let color = if step % 2 == 0 {
                teal * 0.8
            } else {
                bone * 0.8
            };
            add(
                Shape::Cube,
                [d * s, d * c, 0.0],
                0.4,
                Vec3::new(width, width, size as f32),
                color,
            );
            size *= 10.0;
        }

        // Blocks on a sunflower spiral: evenly spread, never overlapping badly.
        for i in 0..blocks {
            let r = 14.0 + 5.5 * f64::from(i).sqrt();
            let a = f64::from(i) * 2.399_963_229_728_653;
            let tall = 0.8 + 11.0 * chance(i, 1).powi(4);
            let wide = 1.0 + 2.2 * chance(i, 2);
            let color = Vec3::new(0.16, 0.19, 0.16).lerp(bone * 0.6, chance(i, 3));
            let ball = chance(i, 4) < 0.12;
            add(
                if ball { Shape::Sphere } else { Shape::Cube },
                [r * a.sin(), r * a.cos(), 0.0],
                chance(i, 5) * 6.3,
                if ball {
                    Vec3::splat(wide)
                } else {
                    Vec3::new(wide, wide * 0.8, tall)
                },
                if ball { wine } else { color },
            );
        }
        Self {
            frame,
            sun,
            objects,
        }
    }
}
