//! Whether a beast can fly, and how: from its weight, its wings, the pull of
//! its world and how thick the air is.
//!
//! The rules are those of any wing. What was looked up: the largest flying
//! bird known, Argentavis (some 70 kg, 7 m, 8.1 square metres), glided near 3
//! degrees at 67 km/h, had several times too little muscle to stay up by
//! flapping, and needed a slope or a perch to start (Chatterjee, Templin and
//! Campbell, 2007). Quetzalcoatlus had over 10 m, by most accounts 200 kg and
//! more, and flew (Witton and Habib, 2010); Habib holds about 12 m for the
//! limit, set by getting off the ground. Test: the formulas here give back
//! the first of these.
//!
//! So a roc lives where there are cliffs and rising air, and is rare.

use super::{Beast, Part};
use crate::gravity::Pull;
use std::f64::consts::PI;

/// What a cubic metre of it weighs, in kg. Of what is seen a good third is
/// plumage; of what lies under that, seven tenths is air: sacs that run
/// from its lungs into the hollow bones, as in birds and pterosaurs. What is
/// left weighs as flesh does. (Accounts of light pterosaurs ask for 60 to 90
/// parts of air in a hundred.) A choice, and it decides much.
const DENSE: f64 = 1060.0 * (1.0 - PLUMAGE) * (1.0 - HOLLOW);
const PLUMAGE: f64 = 0.38;
const HOLLOW: f64 = 0.70;
/// How much a wing can carry at the most before the air leaves it.
pub(super) const LIFTS: f64 = 1.6;
/// What the air takes for the skin and the body, for each square metre.
const DRAG: f64 = 0.013;
/// How far its wings fall short of the best there could be.
const SHORT: f64 = 1.10;
/// Muscle that moves the wings, and the hind legs, as shares of the whole.
pub(super) const ARMS: f64 = 0.20;
const LEGS: f64 = 0.07;
/// Watts that a kilogram of it gives for as long as it likes, set so that
/// Argentavis has the third or so of what it needs that was found for it; and
/// what it gives for one leap (rule of thumb).
const LASTS: f64 = 20.0;
pub(super) const BURSTS: f64 = 360.0;

#[derive(Clone, Copy, Debug)]
pub struct Flight {
    /// Kilograms.
    pub mass: f64,
    /// Metres from tip to tip, and square metres of wing.
    pub span: f64,
    pub area: f64,
    /// The slowest it can fly, and the speed that takes it furthest, in m/s.
    pub slowest: f64,
    pub cruises: f64,
    /// Metres forward for each one down, at that speed.
    pub glides: f64,
    /// Metres a second that it sinks, when it sinks least.
    pub sinks: f64,
    /// Strokes of its wings in a second (Pennycuick, 1990).
    pub beats: f64,
    /// Of what it needs to stay up by flapping, the share its muscles give.
    pub muscle: f64,
}

impl Flight {
    pub fn of(mass: f64, span: f64, area: f64, pull: Pull, air: f64) -> Self {
        let weight = mass * pull.get();
        let (flat, lift) = Self::costs(mass, span, area, pull, air);
        // Drag is `flat v^2 + lift / v^2`.
        let drag = |v: f64| flat * v * v + lift / (v * v);
        let slowest = (2.0 * weight / (air * area * LIFTS)).sqrt();
        let cruises = (lift / flat).powf(0.25).max(slowest);
        let least = (cruises / 3f64.powf(0.25)).max(slowest);
        let needs = drag(least) * least;
        Self {
            mass,
            span,
            area,
            slowest,
            cruises,
            glides: weight / drag(cruises),
            sinks: needs / weight,
            beats: 1.08 * mass.cbrt() * pull.get().sqrt() / (span * area.powf(0.25) * air.cbrt()),
            muscle: ARMS * mass * LASTS / (needs / 0.85),
        }
    }

    fn costs(mass: f64, span: f64, area: f64, pull: Pull, air: f64) -> (f64, f64) {
        let weight = mass * pull.get();
        let flat = 0.5 * air * area * DRAG;
        (
            flat,
            SHORT * weight * weight / (0.5 * air * PI * span * span),
        )
    }

    /// What holds it back, in newtons, at that speed, its wings carrying so
    /// many of its weights and meeting air whose speed squared is `by`.
    pub(super) fn drag(&self, speed: f64, load: f64, by: f64, air: f64, pull: Pull) -> f64 {
        let (flat, lift) = Self::costs(self.mass, self.span, self.area, pull, air);
        flat * speed * speed + lift * load * load / by.max(1.0)
    }

    /// Whether it can live by flying: air that rises over warm ground or
    /// along a slope does so at 2 to 4 m/s.
    pub fn soars(&self) -> bool {
        self.sinks < 1.5 && self.slowest < 20.0
    }

    /// How high it gets by one leap from level ground, in metres: from its
    /// hind legs alone, as birds do, or thrown by its arms as well.
    ///
    /// All its muscle works while the limbs go from bent to straight. The
    /// faster it leaves, the less time there is for that: which is what keeps
    /// large animals on the ground.
    pub fn leaps(&self, pull: Pull, by_its_arms: bool) -> f64 {
        // Limbs of a beast of this span, from the crouch to the full reach.
        let (muscle, reach) = if by_its_arms {
            (ARMS + LEGS, 0.135 * self.span)
        } else {
            (LEGS, 0.085 * self.span)
        };
        let g = pull.get();
        // What is given, against what speed and height cost, for a kilogram.
        let left = |v: f64| muscle * BURSTS * 2.0 * reach / v - 0.5 * v * v - g * reach;
        let (mut low, mut high) = (0.01, 40.0);
        for _ in 0..60 {
            let mid = 0.5 * (low + high);
            if left(mid) > 0.0 {
                low = mid
            } else {
                high = mid
            }
        }
        low * low / (2.0 * g)
    }

    /// Metres of air it needs under it before its wings can go down for the
    /// first time.
    pub fn needs_under_it(&self) -> f64 {
        0.12 * self.span
    }

    /// Metres it must drop from a ledge until its wings bear it.
    pub fn drops(&self, pull: Pull) -> f64 {
        self.slowest * self.slowest / (2.0 * pull.get())
    }
}

impl Beast {
    /// The middle of its weight.
    pub fn middle(&self) -> glam::Vec3 {
        let (mut sum, mut all) = (glam::Vec3::ZERO, 0.0);
        for r in &self.solid {
            let [a, b] = r.half;
            let much = r.ends[0].distance(r.ends[1]) * (a * a + a * b + b * b);
            sum += (r.ends[0] + r.ends[1]) * 0.5 * much;
            all += much;
        }
        sum / all
    }

    /// How it flies, with its wings as they are now, where so much pulls and
    /// a cubic metre of air weighs so much (1.2 kg here, at the sea).
    pub fn flight(&self, pull: Pull, air: f64) -> Flight {
        let mass: f64 = self
            .solid
            .iter()
            .map(|r| {
                let long = f64::from(r.ends[0].distance(r.ends[1]));
                let [a, b] = r.half.map(f64::from);
                PI * long * (a * a + a * b + b * b) / 3.0
            })
            .sum::<f64>()
            * DENSE;
        let wide = |far: f32| {
            self.corners
                .iter()
                .map(|c| c.at.z.abs())
                .fold(far, f32::max)
        };
        let half = wide(0.0);
        // The shadow it throws straight down, between the front and the back
        // of its wings: what a wing's area is taken to be.
        let arms = || {
            self.solid
                .iter()
                .filter(|r| matches!(r.part, Part::Limb(4..)))
                .flat_map(|r| r.ends)
        };
        let front = arms().map(|p| p.x).fold(f32::MIN, f32::max);
        let cell = half / 150.0;
        let mut dark = std::collections::HashSet::new();
        for t in self.triangles.chunks_exact(3) {
            let c = [0, 1, 2].map(|k| {
                let p = self.corners[t[k] as usize].at;
                glam::Vec2::new(p.x, p.z) / cell
            });
            let low = c[0].min(c[1]).min(c[2]).floor();
            let high = c[0].max(c[1]).max(c[2]).ceil();
            let whole = (c[1] - c[0]).perp_dot(c[2] - c[0]);
            if whole.abs() < 1.0e-6 {
                continue;
            }
            for i in low.x as i32..=high.x as i32 {
                for j in low.y as i32..=high.y as i32 {
                    let p = glam::Vec2::new(i as f32, j as f32);
                    let a = (c[1] - p).perp_dot(c[2] - p) / whole;
                    let b = (c[2] - p).perp_dot(c[0] - p) / whole;
                    let back = front - 0.27 * half;
                    let on = i as f32 * cell;
                    if a >= 0.0 && b >= 0.0 && a + b <= 1.0 && on < front && on > back {
                        dark.insert((i, j));
                    }
                }
            }
        }
        let area = dark.len() as f64 * f64::from(cell * cell);
        Flight::of(mass, 2.0 * f64::from(half), area, pull, air)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Kind, Moment, Wings};
    use super::*;

    /// The formulas against a bird that was worked out by others.
    #[test]
    fn argentavis_flies_as_was_found() {
        let f = Flight::of(70.0, 7.0, 8.1, Pull::EARTH, 1.2);
        let angle = (1.0 / f.glides).atan().to_degrees();
        println!("{f:?}, {angle:.1} degrees, {:.0} km/h", f.cruises * 3.6);
        assert!((2.4..3.6).contains(&angle));
        assert!((55.0..80.0).contains(&(f.cruises * 3.6)));
        assert!(f.muscle < 1.0 && f.soars());
    }

    /// It flies, on this world and on others, and gets off the ground: by
    /// its arms, and not by its legs.
    #[test]
    fn the_roc_flies() {
        for pull in [Pull(4.9), Pull::EARTH, Pull(14.0)] {
            let g = pull.get();
            let f = Kind::RocAloft.grown(true, pull).flight(pull, 1.2);
            let (arms, legs) = (f.leaps(pull, true), f.leaps(pull, false));
            println!(
                "pull {g}: {:.0} kg, {:.1} m, {:.1} m2, {:.0} to {:.0} km/h, {:.0} on for 1 down, \
                 sinks {:.2} m/s, muscle {:.2}; leaps {arms:.2} m by its arms, {legs:.2} by its \
                 legs, needs {:.2}; {:.2} strokes a second",
                f.mass,
                f.span,
                f.area,
                f.slowest * 3.6,
                f.cruises * 3.6,
                f.glides,
                f.sinks,
                f.muscle,
                f.needs_under_it(),
                f.beats
            );
            assert!(f.soars(), "{g}");
            assert!(arms > f.needs_under_it(), "{g}");
            // Where less pulls, its legs would do as well.
            assert!(g < 9.0 || legs < f.needs_under_it(), "{g}");
        }
        let f = Kind::RocAloft
            .grown(true, Pull::EARTH)
            .flight(Pull::EARTH, 1.2);
        assert!((11.0..13.0).contains(&f.span));
        assert!((180.0..320.0).contains(&f.mass));
    }

    /// One skin serves all it does.
    #[test]
    fn it_keeps_its_faces() {
        let still = Beast::roc(true, Moment::Stands);
        for n in 0..=12 {
            let t = n as f32 / 12.0;
            let beats = Wings {
                stroke: t,
                power: 1.0,
                banks: 0.3,
                ..Wings::STILL
            };
            for moment in [Moment::Launches(t), Moment::Flies(beats)] {
                let b = Beast::roc(true, moment);
                assert_eq!(b.triangles, still.triangles);
                assert!(b.corners.iter().all(|c| c.at.is_finite()));
            }
        }
    }
}
