//! Waves on the sea.
//!
//! The surface is a sum of many simple waves. Each travels at the speed that
//! physics gives its length in deep water, and the wind decides how high each
//! length grows (the Pierson-Moskowitz spectrum). Very high waves arise now and
//! then by themselves, where many happen to peak together.
//!
//! The waves are fixed to the planet, not to the camera: the same place and
//! moment always have the same water. `planet.wgsl` repeats [`Wave::weight`]
//! and [`Wave::depth_share`]; the two must stay alike.

use crate::seed;
use glam::{DVec2, DVec3};
use std::f64::consts::{PI, TAU};

/// The most waves that can matter in one place.
pub const MAX_WAVES: usize = 72;
const SHORTEST: f64 = 0.3;
const OCTAVES: u32 = 12;
const PER_OCTAVE: u32 = 11;
/// Average of `weight` squared over random directions, so that the waves that
/// remain in any place carry the energy the wind gives them.
const MEAN_SQUARED_WEIGHT: f64 = 0.1097;

/// One wave, as seen from a camera.
#[derive(Clone, Copy, Debug)]
pub struct Wave {
    /// Direction of travel, times 2 pi over the wavelength.
    pub k: DVec3,
    /// Metres from the still water to the crest.
    pub amplitude: f64,
    /// Phase at the camera, now.
    pub phase: f64,
    /// The same without the movement: a pattern that stays put.
    pub still_phase: f64,
}

struct Source {
    k: DVec3,
    start: f64,
}

/// All waves of a world.
pub struct WaveField {
    sources: Vec<Source>,
    gravity: f64,
}

impl WaveField {
    pub fn new(world_seed: u64, gravity: f64) -> Self {
        let sources = (0..OCTAVES * PER_OCTAVE)
            .map(|i| {
                let chance = |n: u64| {
                    let bits =
                        seed::derive(world_seed, seed::Subsystem::Waves, u64::from(i) * 4 + n);
                    (bits >> 11) as f64 / (1u64 << 53) as f64
                };
                let length = SHORTEST * ((f64::from(i) + chance(0)) / f64::from(PER_OCTAVE)).exp2();
                let y = chance(1) * 2.0 - 1.0;
                let (s, c) = (chance(2) * TAU).sin_cos();
                let flat = (1.0 - y * y).sqrt();
                Source {
                    k: DVec3::new(flat * c, y, flat * s) * (TAU / length),
                    start: chance(3) * TAU,
                }
            })
            .collect();
        Self { sources, gravity }
    }

    /// Height from trough to crest of the larger waves, in metres.
    pub fn typical_height(&self, wind: f64) -> f64 {
        0.21 * wind * wind / self.gravity
    }

    /// The waves that matter around `camera` (measured from the planet's centre).
    /// `wind` is in metres per second, `time` in seconds.
    pub fn around(&self, camera: DVec3, time: f64, wind: f64) -> Vec<Wave> {
        let up = camera.normalize();
        self.sources
            .iter()
            .filter(|s| weight(s.k, up) > 1.0e-3)
            .map(|s| {
                let still = s.k.dot(camera) + s.start;
                let speed = (self.gravity * s.k.length()).sqrt();
                Wave {
                    k: s.k,
                    amplitude: self.amplitude(speed, wind),
                    phase: (still - speed * time).rem_euclid(TAU),
                    still_phase: still.rem_euclid(TAU),
                }
            })
            .collect()
    }

    /// Height of one wave out of its share of the spectrum.
    fn amplitude(&self, angular_speed: f64, wind: f64) -> f64 {
        if wind < 0.05 {
            return 0.0;
        }
        let g = self.gravity;
        let energy = 0.0081 * g * g / angular_speed.powi(5)
            * (-0.74 * (g / (wind * angular_speed)).powi(4)).exp();
        // Lengths are evenly spread in octaves; speed goes with the root of length.
        let width = angular_speed * 0.5 * std::f64::consts::LN_2 / f64::from(PER_OCTAVE);
        (2.0 * energy * width / MEAN_SQUARED_WEIGHT).sqrt()
    }

    /// Height of the water above sea level, `depth` metres above the sea floor.
    pub fn height(&self, place: DVec3, time: f64, wind: f64, depth: f64) -> f64 {
        let up = place.normalize();
        surface(&self.around(place, time, wind), DVec3::ZERO, up, depth)
    }
}

/// Height of the water at `offset` from the camera that `waves` were made for.
pub fn surface(waves: &[Wave], offset: DVec3, up: DVec3, depth: f64) -> f64 {
    waves
        .iter()
        .map(|w| {
            w.amplitude
                * weight(w.k, up)
                * depth_share(w.k, depth)
                * (w.k.dot(offset) + w.phase).sin()
        })
        .sum()
}

/// How much of a wave runs along the surface here, and with the wind.
///
/// The wind blows from west to east everywhere, until there is weather.
pub fn weight(k: DVec3, up: DVec3) -> f64 {
    let along = k - up * k.dot(up);
    let flat = along.length();
    let t = ((flat / k.length() - 0.65) / 0.25).clamp(0.0, 1.0);
    let east = DVec3::Y.cross(up);
    let wind = east / (east.length() + 1.0e-4);
    let with_wind = (along.dot(wind) / flat.max(1.0e-9)).max(0.0);
    t * t * (3.0 - 2.0 * t) * with_wind * with_wind
}

/// Waves die out where the water becomes shallow compared to their length.
pub fn depth_share(k: DVec3, depth: f64) -> f64 {
    (depth * k.length() * 0.8).clamp(0.0, 1.0)
}

/// Length and speed of a wave, for display and tests.
pub fn length_and_speed(k: DVec3, gravity: f64) -> DVec2 {
    let length = 2.0 * PI / k.length();
    DVec2::new(length, (gravity * length / TAU).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RADIUS: f64 = 6_371_000.0;

    fn places() -> impl Iterator<Item = DVec3> {
        (0..40).map(|i| {
            let y: f64 = -0.8 + 1.6 * f64::from(i) / 39.0;
            let (s, c) = (f64::from(i) * 2.4).sin_cos();
            let r = (1.0 - y * y).sqrt();
            DVec3::new(r * c, y, r * s) * RADIUS
        })
    }

    #[test]
    fn weight_average_is_what_the_code_assumes() {
        let up = DVec3::new(0.3, 0.2, 0.9).normalize();
        const N: u32 = 200_000;
        let sum: f64 = (0..N)
            .map(|i| {
                let y = 1.0 - (2.0 * f64::from(i) + 1.0) / f64::from(N);
                let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
                let r = (1.0 - y * y).sqrt();
                weight(DVec3::new(r * c, y, r * s), up).powi(2)
            })
            .sum();
        let mean = sum / f64::from(N);
        assert!((mean - MEAN_SQUARED_WEIGHT).abs() < 0.002, "{mean}");
    }

    /// The measured height of the sea must follow the wind as in nature:
    /// typical wave height = 4 x standard deviation = 0.21 x wind² / gravity.
    #[test]
    fn wind_makes_waves_of_the_right_height() {
        let field = WaveField::new(1, crate::gravity::EARTH);
        for wind in [5.0, 10.0, 20.0] {
            let mut squares = 0.0;
            let mut n = 0.0f64;
            for p in places() {
                for t in 0..200 {
                    squares += field.height(p, f64::from(t) * 37.3, wind, 4000.0).powi(2);
                    n += 1.0;
                }
            }
            let measured = 4.0 * (squares / n).sqrt();
            let expected = field.typical_height(wind);
            println!("wind {wind} m/s: {measured:.2} m, nature: {expected:.2} m");
            assert!(
                (measured / expected - 1.0).abs() < 0.3,
                "{measured} {expected}"
            );
        }
        assert_eq!(field.height(DVec3::X * RADIUS, 5.0, 0.0, 100.0), 0.0);
    }

    /// Two cameras, kilometres apart, must see the same water between them.
    #[test]
    fn waves_belong_to_the_place_and_not_to_the_camera() {
        let field = WaveField::new(9, crate::gravity::EARTH);
        for p in places() {
            let side = p.normalize().any_orthonormal_vector();
            let up = p.normalize();
            let direct = field.height(p, 1234.5, 12.0, 500.0);
            for camera in [p + side * 3000.0, p - side * 900.0 + up * 80.0] {
                let seen = surface(&field.around(camera, 1234.5, 12.0), p - camera, up, 500.0);
                assert!((seen - direct).abs() < 2.0e-3, "{seen} {direct}");
            }
        }
    }

    #[test]
    fn waves_move_at_natural_speed_and_die_on_the_beach() {
        let k = DVec3::X * (TAU / 100.0);
        let v = length_and_speed(k, crate::gravity::EARTH);
        assert!(
            (v.y - 12.5).abs() < 0.1,
            "a 100 m wave travels at 12.5 m/s, not {}",
            v.y
        );
        let field = WaveField::new(1, crate::gravity::EARTH);
        for p in places() {
            assert!(field.height(p, 77.0, 25.0, 0.02).abs() < 0.1);
        }
    }

    #[test]
    fn enough_waves_everywhere_and_room_for_them_on_the_graphics_card() {
        let field = WaveField::new(3, crate::gravity::EARTH);
        for p in places() {
            let n = field.around(p, 0.0, 10.0).len();
            assert!((24..=MAX_WAVES).contains(&n), "{n} waves");
        }
    }
}
