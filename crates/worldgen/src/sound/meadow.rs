//! Wind in grass.
//!
//! Two things sound in it. Each blade is thin, and the wind sings past it as past
//! any thin thing (Strouhal). And blades strike and rub each other, thousands of
//! small dry touches in a second: that is the rustle, higher than the song of leaves
//! and drier.
//!
//! A gust goes over a meadow, and one hears it go: first on the side that it comes
//! from. It is the very gust that bends the blades that are seen (`gust` is the
//! drawing code's), so whoever watches a wave run through the grass hears it come.

use super::{Band, Dice, loud, sings};
use glam::DVec3;

/// The grass about the ears.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sward {
    /// How much of the ground it covers, from 0 to 1, and metres that it is tall.
    pub much: f64,
    pub tall: f64,
    /// Metres a second of wind over it on the left and on the right, gusts and all.
    pub blows: [f64; 2],
}

/// Metres that a blade is thick, on the side that it turns to the wind.
const BLADE: f64 = 0.0022;

/// Decibels of wind in grass so tall, for one who stands in it. As steep as in
/// leaves; and quieter, for there is less of it and it stands in slower air. How much
/// quieter is by ear: grass by itself was not found measured.
pub fn of_grass(wind: f64, tall: f64) -> f64 {
    super::of_wind(wind) - 5.0 + 9.0 * (tall.clamp(0.03, 3.0) / 0.6).log10()
}

/// How much of a gust lies over a place, from 0 to 1. **The drawing code's**, number
/// for number (`sway` in `planet.wgsl` and in `trunks.rs`), for a plant that is
/// turned no way. `foot`: from the planet's middle; `along`: which way the wind
/// goes; `seconds`: the clock of the drawing code.
pub fn gust(foot: DVec3, along: DVec3, seconds: f64) -> f64 {
    let t = seconds.rem_euclid(4096.0) as f32 * (std::f32::consts::TAU / 4096.0);
    let along = along.normalize_or_zero().as_vec3();
    let heading = (along + glam::Vec3::splat(1.0e-4)).signum();
    let spot = foot.rem_euclid(DVec3::splat(1024.0)).as_vec3();
    let roll = (spot * heading).element_sum() * (std::f32::consts::TAU / 64.0);
    let gust = 0.5
        + 0.35 * (roll - t * 391.0 + 1.3 * (roll * 0.37 + t * 97.0).sin()).sin()
        + 0.15 * (roll * 4.0 - t * 1103.0).sin();
    f64::from(gust)
}

/// What one ear hears of it.
#[derive(Clone, Copy, Default)]
struct Side {
    song: Band,
    rustle: Band,
    size: f32,
    to: f32,
    /// How much of it is the rustle; and touches in a sample.
    dry: f32,
    often: f32,
    grain: f32,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Meadow {
    sides: [Side; 2],
}

impl Meadow {
    /// `hushed`: what snow leaves of it.
    pub fn tune(&mut self, g: &Sward, hushed: f32, rate: f32) {
        for (side, v) in self.sides.iter_mut().zip(g.blows) {
            let v = v.max(0.0);
            side.to = if g.much > 0.01 && v > 0.3 {
                loud(of_grass(v, g.tall)) * hushed * (g.much as f32).sqrt()
            } else {
                0.0
            };
            let song = sings(v, BLADE) as f32;
            side.song.tune(song.clamp(220.0, 2600.0), 0.8, rate);
            // Short grass is stiff and hisses higher; tall grass gives.
            let high = 3000.0 + 1700.0 * (0.5 / g.tall.clamp(0.1, 1.5)).log2() as f32 * 0.5;
            side.rustle.tune(high.clamp(2200.0, 6500.0), 0.55, rate);
            // Until it blows hard enough that they meet, blades only bow.
            side.dry = ((v as f32 - 1.0) / 4.0).clamp(0.0, 1.0);
            side.often = (60.0 + 260.0 * v as f32) * (g.much as f32) / rate;
        }
    }

    pub fn sounds(&self) -> bool {
        self.sides.iter().any(|s| s.size > 1.0e-5 || s.to > 0.0)
    }

    /// One sample for each ear.
    pub fn pass(&mut self, both: &mut [f32; 2], ease: f32, rate: f32, dice: &mut Dice) {
        for (out, s) in both.iter_mut().zip(&mut self.sides) {
            s.size += (s.to - s.size) * ease;
            // A touch, and it is over within some two thousandths of a second.
            s.grain *= 1.0 - 420.0 / rate;
            if dice.next() < s.often {
                s.grain += 0.5 + 1.5 * dice.next();
            }
            let n = dice.noise();
            let rustle = s.rustle.pass(n) * (0.35 + 0.65 * s.grain.min(3.0));
            *out += (0.55 * s.song.pass(n) + 0.75 * s.dry * rustle) * s.size;
        }
    }
}
