//! The sun through time.
//!
//! Two clocks matter here. Over the world's ages the sun swells, brightens
//! and slows its spin ([`Sun::at_age`]). Over years its spots come and go
//! ([`Sun::activity`], [`Sun::spots`]). Both are formulas: any moment can be
//! asked for without the ones before it.
//!
//! How it brightened is Gough's formula (1981), how its spin slowed is
//! Skumanich's (1972), how its hard light faded is Ribas and others (2005).
//! They were found for our sun and for stars like it.

use super::{chance, turn_y};
use crate::seed::{Subsystem, derive};
use glam::DVec3;
use std::f64::consts::TAU;

const DAY: f64 = 86_400.0;
/// No more spots than this at one moment.
pub const MAX_SPOTS: usize = 10;
/// Place in the moon's randomness set apart for the sun, until it has an
/// entry of its own in `Subsystem`.
const SEED_INDEX: u64 = 7000;

#[derive(Clone, Copy, Debug)]
pub struct SunSettings {
    /// Age of the sun today, in years.
    pub age: f64,
    /// How much older the sun is than the world, in years.
    pub head_start: f64,
    /// Warmth of its surface today, in kelvin.
    pub temperature: f64,
    /// Seconds for one turn at its equator today.
    pub turn: f64,
    /// Seconds from one time of many spots to the next.
    pub cycle: f64,
}

impl Default for SunSettings {
    /// Our own sun.
    fn default() -> Self {
        Self {
            age: 4.57e9,
            head_start: 3.0e7,
            temperature: 5772.0,
            turn: 24.47 * DAY,
            cycle: 11.0 * 365.25 * DAY,
        }
    }
}

/// The sun at one age. All but `temperature` and `turn` are times today's.
#[derive(Clone, Copy, Debug)]
pub struct SunThen {
    /// All the light it gives off. The warmth that reaches the planet goes with it.
    pub light: f64,
    pub radius: f64,
    /// Kelvin.
    pub temperature: f64,
    /// Seconds for one turn at its equator.
    pub turn: f64,
    /// X-rays and hard ultraviolet: what strips air from small bodies.
    pub hard_light: f64,
}

/// A dark spot, or a group of them.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// Direction from the middle of the sun, in the planet's frame.
    pub towards: DVec3,
    /// Its radius as a share of the sun's.
    pub size: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Sun {
    pub settings: SunSettings,
    seed: u64,
}

impl Sun {
    pub fn new(world_seed: u64, settings: SunSettings) -> Self {
        Self {
            settings,
            seed: derive(world_seed, Subsystem::Moon, SEED_INDEX),
        }
    }

    /// Years from the world's beginning to today.
    pub fn today(&self) -> f64 {
        self.settings.age - self.settings.head_start
    }

    /// The sun, so many years after the world began.
    /// Good from the beginning to about a billion years past today.
    pub fn at_age(&self, years: f64) -> SunThen {
        let s = self.settings;
        let age = (years + s.head_start).max(1.0e6) / s.age;
        // Helium gathers in the middle; the core shrinks, grows hotter, and burns faster.
        let light = 1.0 / (1.0 + 0.4 * (1.0 - age.min(2.0)));
        // Fitted: a new sun had 0.70 of today's light and 0.89 of its radius.
        let radius = light.powf(0.34);
        // Light = surface x temperature^4.
        let temperature = s.temperature * (light / (radius * radius)).powf(0.25);
        // The wind of charged gas carries turning away. Very young suns all
        // spin fast; before a hundred million years no single rule holds.
        let turn = s.turn * age.max(0.02).sqrt();
        let hard_light = age.max(0.02).powf(-1.23);
        SunThen {
            light,
            radius,
            temperature,
            turn,
            hard_light,
        }
    }

    /// How spotted the sun is, from 0 to 1, `clock` seconds after the first
    /// morning of today. Rises in about four years and fades in seven; some
    /// cycles are stronger than others.
    pub fn activity(&self, clock: f64) -> f64 {
        let (cycle, along) = self.cycle(clock);
        let strength = 0.55 + 0.45 * chance(self.seed, cycle.wrapping_mul(2));
        const PEAK: f64 = 0.36;
        let x = if along < PEAK {
            along / PEAK
        } else {
            (1.0 - along) / (1.0 - PEAK)
        };
        strength * x * x * (3.0 - 2.0 * x)
    }

    /// The number of the cycle, and how far it has gone, from 0 to 1.
    /// The first morning lies near a peak.
    fn cycle(&self, clock: f64) -> (u64, f64) {
        let t = clock / self.settings.cycle + 0.36;
        (t.floor() as i64 as u64, t - t.floor())
    }

    /// The spots now. `turn` is how far the planet has turned, and `tilt` the
    /// tilt of its axis, both in radians. The sun is taken to stand upright on
    /// the plane of the planet's orbit; ours leans by seven degrees.
    pub fn spots(&self, clock: f64, turn: f64, tilt: f64) -> Vec<Spot> {
        const SLOTS: u64 = 24;
        let [side, pole, ahead] = Self::frame(tilt);
        let mut spots: Vec<Spot> = (0..SLOTS)
            .filter_map(|slot| {
                let s = self.seed.wrapping_add(1000 + slot * 64);
                // A spot group lasts for weeks; then its place in the list is free again.
                let life = DAY * (20.0 + 40.0 * chance(s, 0));
                let t = clock / life + chance(s, 1);
                let s = derive(s, Subsystem::Moon, t.floor() as i64 as u64);
                let age = t - t.floor();
                let born = clock - age * life;
                if chance(s, 0) > self.activity(born) {
                    return None;
                }
                // Early in a cycle spots appear far from the equator, later
                // near it: the butterfly pattern.
                let along = self.cycle(born).1;
                let up = (28.0 - 22.0 * along + 8.0 * (chance(s, 1) - 0.5)).to_radians();
                let latitude = if chance(s, 2) < 0.5 { up } else { -up };
                // The equator turns faster than the poles.
                let q = latitude.sin().powi(2);
                let pace = 1.0 - 0.163 * q - 0.121 * q * q;
                let longitude =
                    TAU * (chance(s, 3) + (clock / self.settings.turn * pace).rem_euclid(1.0));
                let (ls, lc) = longitude.sin_cos();
                let (us, uc) = latitude.sin_cos();
                let towards = (side * lc + ahead * ls) * uc + pole * us;
                // Quick to grow, slow to fade. Few are large.
                let grown = (age / 0.2).min((1.0 - age) / 0.8).clamp(0.0, 1.0).sqrt();
                let size = (0.012 + 0.045 * chance(s, 4).powi(3)) * grown;
                Some(Spot {
                    towards: turn_y(towards, -turn),
                    size,
                })
            })
            .collect();
        spots.sort_by(|a, b| b.size.total_cmp(&a.size));
        spots.truncate(MAX_SPOTS);
        spots
    }

    /// The sun's axis, in the planet's frame.
    pub fn pole(turn: f64, tilt: f64) -> DVec3 {
        turn_y(Self::frame(tilt)[1], -turn)
    }

    /// Three directions among the stars; the second is the sun's axis, which
    /// is the axis of the planet's orbit.
    fn frame(tilt: f64) -> [DVec3; 3] {
        let (s, c) = tilt.sin_cos();
        let pole = DVec3::new(0.0, c, s);
        [DVec3::X, pole, DVec3::X.cross(pole)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sun() -> Sun {
        Sun::new(1, SunSettings::default())
    }

    #[test]
    fn a_young_sun_is_dim_and_fierce() {
        let sun = sun();
        let now = sun.at_age(sun.today());
        assert!((now.light - 1.0).abs() < 1.0e-12 && (now.radius - 1.0).abs() < 1.0e-12);
        assert!((now.temperature - 5772.0).abs() < 1.0e-6);
        let first = sun.at_age(0.0);
        println!("{first:?}");
        assert!((0.70..0.73).contains(&first.light));
        assert!((0.87..0.91).contains(&first.radius));
        assert!((5550.0..5700.0).contains(&first.temperature));
        assert!(first.turn < 5.0 * DAY && first.hard_light > 50.0);
        // It never dims again, and each age agrees with its own surface.
        let mut before = 0.0;
        for i in 0..=100 {
            let then = sun.at_age(sun.today() * f64::from(i) / 100.0);
            assert!(then.light > before);
            before = then.light;
            let surface = then.radius.powi(2) * (then.temperature / 5772.0).powi(4);
            assert!((surface / then.light - 1.0).abs() < 1.0e-9);
        }
    }

    #[test]
    fn spots_come_and_go() {
        let sun = sun();
        let year = 365.25 * DAY;
        let count = |y: f64| {
            (0..40)
                .map(|i| {
                    sun.spots(y * year + f64::from(i) * 9.0 * DAY, 0.0, 0.4)
                        .len()
                })
                .sum::<usize>()
        };
        // The first morning is near a peak; the quiet time is seven years on.
        let (busy, quiet) = (count(0.0), count(6.6));
        println!("spots, busy {busy}, quiet {quiet}");
        assert!(busy > 5 * quiet.max(1), "{busy} {quiet}");
        for i in 0..5000 {
            let a = sun.activity(f64::from(i - 2500) * 20.0 * DAY);
            assert!((0.0..=1.0).contains(&a));
        }
    }

    #[test]
    fn spots_keep_to_their_belts_and_go_round() {
        let sun = sun();
        let pole = Sun::pole(0.3, 0.4);
        for i in 0..3000 {
            for s in sun.spots(f64::from(i) * 1.7 * DAY, 0.3, 0.4) {
                assert!((s.towards.length() - 1.0).abs() < 1.0e-9);
                assert!(s.towards.dot(pole).abs() < 33f64.to_radians().sin());
                assert!((0.0..0.06).contains(&s.size));
            }
        }
        // An hour changes little; the same question has the same answer.
        let (a, b) = (
            sun.spots(5.0e6, 0.0, 0.4),
            sun.spots(5.0e6 + 3600.0, 0.0, 0.4),
        );
        assert!(!a.is_empty());
        assert!(a[0].towards.angle_between(b[0].towards) < 0.02);
        let again = sun.spots(5.0e6, 0.0, 0.4);
        assert_eq!(a[0].towards, again[0].towards);
    }
}
