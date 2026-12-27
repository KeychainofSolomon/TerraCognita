//! The net of light that water throws at what is above it: on the roof of a sea
//! cave, the arch of a bridge, the underside of a ledge, a hull.
//!
//! Every ripple is a curved mirror. A trough gathers what falls on it and a
//! crest scatters it, and at some height over the water neighbouring rays
//! cross. Along the line where they do, brightness has no bound but the width
//! of the light itself: that is a caustic, and the net is made of them.
//!
//! With `h` the height of the water, a light that comes down by `lz` for each
//! metre of its way and aside by `l`, and a roof `d` over the water, what falls
//! on the water at `x` arrives at
//!
//! ```text
//! X = x + d·l/lz − 2d·M·∇h(x)        M = 1 + l·lᵀ/lz²
//! ```
//!
//! and as much light as fell on a patch lies on what became of that patch, so
//! it is `1 / |det(1 − 2d·M·∇∇h)|` times as bright. Nothing in this is made up
//! to look right, and all follows: no net under dead water, none close over it,
//! and one smeared out too far above.
//!
//! What it takes in nature, each of them needed, is what `Glimmer::seen` works
//! out: a small, direct light; ripples that are smooth and low; a height where
//! they focus and the light's own width does not blur them yet; and a light so
//! low that water throws much of it back.

use crate::gravity::Pull;
use crate::seed::mix;
use glam::{Mat2, Vec2};
use std::f32::consts::{PI, TAU};

/// How wide a piece of water is before its ripples repeat, in metres.
pub const TILE: f32 = 6.0;
pub const WAVES: usize = 14;

/// Half as wide as the sun is seen from the Earth, in radians.
pub const SUN: f32 = 0.004_65;

/// Of water, in newtons to a metre, and in kilograms to a cubic metre: what
/// pulls its skin flat, and how heavy it is.
const SKIN: f32 = 0.0728;
const DENSE: f32 = 1000.0;

/// How much light water throws back that comes down on it so steeply: 1 from
/// straight above, 0 along it. (Fresnel, for a light of no one direction of
/// swing, and water that bends it by 1.333.)
pub fn thrown_back(steep: f32) -> f32 {
    const BENDS: f32 = 1.333;
    let c = steep.clamp(0.0, 1.0);
    let t = (1.0 - (1.0 - c * c) / (BENDS * BENDS)).sqrt();
    let s = (c - BENDS * t) / (c + BENDS * t);
    let p = (t - BENDS * c) / (t + BENDS * c);
    0.5 * (s * s + p * p)
}

/// How steep ripples are on the whole under so much wind, in metres a second:
/// the root of the mean square. (Cox and Munk, from the glitter of the sun.)
/// Under a roof no wind blows, and what stirs the water is less.
pub fn stirred(wind: f32) -> f32 {
    (0.003 + 0.005_12 * wind).sqrt()
}

#[derive(Clone, Copy, Debug)]
pub struct Wave {
    /// Which way it goes and how close its crests are, in radians to a metre.
    pub k: Vec2,
    /// Half its height, in metres.
    pub high: f32,
    pub phase: f32,
    /// In radians a second.
    pub beat: f32,
}

/// Ripples, and what becomes of light on them.
#[derive(Clone, Debug)]
pub struct Glimmer {
    pub waves: [Wave; WAVES],
}

impl Glimmer {
    /// Ripples so steep on the whole, on water so deep, where the world pulls so.
    /// They repeat after `TILE` metres, so that one picture of them does for
    /// all water.
    pub fn new(seed: u64, steep: f32, deep: f32, pull: Pull) -> Self {
        let g = pull.get() as f32;
        let mut state = seed;
        let mut roll = || {
            state = mix(state.wrapping_add(0x9e37_79b9_7f4a_7c15));
            (state >> 40) as f32 / (1u64 << 24) as f32
        };
        let waves = std::array::from_fn(|n| {
            // From two metres long to a hand's breadth, and all ways.
            let long = 2.0 * 0.12f32.powf(n as f32 / (WAVES - 1) as f32);
            let a = n as f32 * 2.399 + 0.8 * roll();
            let step = TAU / TILE;
            let k = (Vec2::new(a.cos(), a.sin()) * TAU / long / step).round() * step;
            let k = if k == Vec2::ZERO { Vec2::X * step } else { k };
            let far = k.length();
            // Weight draws long waves flat, and its skin the short ones.
            let beat = ((g * far + SKIN / DENSE * far.powi(3)) * (far * deep).tanh()).sqrt();
            Wave {
                k,
                // Each is as steep as the next, but the shortest less.
                high: 1.0 / far / (1.0 + (far / 14.0).powi(2)),
                phase: TAU * roll(),
                beat,
            }
        });
        let mut it = Glimmer { waves };
        let by = steep / it.steep().max(1e-9);
        it.waves.iter_mut().for_each(|w| w.high *= by);
        it
    }

    /// How steep it is on the whole.
    pub fn steep(&self) -> f32 {
        let of = |w: &Wave| 0.5 * (w.high * w.k.length()).powi(2);
        self.waves.iter().map(of).sum::<f32>().sqrt()
    }

    /// And how sharply it curves, one to so many metres.
    pub fn curved(&self) -> f32 {
        let of = |w: &Wave| 0.5 * (w.high * w.k.length_squared()).powi(2);
        self.waves.iter().map(of).sum::<f32>().sqrt()
    }

    /// Which way it slopes at a place, and how that changes.
    pub fn slope(&self, p: Vec2, time: f32) -> (Vec2, Mat2) {
        let (mut slope, mut bend) = (Vec2::ZERO, Mat2::ZERO);
        for w in &self.waves {
            let (s, c) = (w.k.dot(p) - w.beat * time + w.phase).sin_cos();
            slope -= w.k * w.high * s;
            bend -= Mat2::from_cols(w.k * w.k.x, w.k * w.k.y) * (w.high * c);
        }
        (slope, bend)
    }

    /// Where light that falls on the water at a place comes to `over` metres
    /// above it, and how many times brighter it is there than from flat water.
    /// `light`: how far aside it goes for each metre down.
    pub fn thrown(&self, p: Vec2, light: Vec2, over: f32, time: f32) -> (Vec2, f32) {
        let (slope, bend) = self.slope(p, time);
        let m = Mat2::IDENTITY + Mat2::from_cols(light * light.x, light * light.y);
        let at = p + (light - m * slope * 2.0) * over;
        let grows = (Mat2::IDENTITY - (m * bend) * (2.0 * over)).determinant();
        (at, 1.0 / grows.abs().max(1e-4))
    }

    /// At what height most of it comes to a focus.
    pub fn focus(&self) -> f32 {
        1.0 / (2.0 * self.curved()).max(1e-9)
    }

    /// How much of a net is seen on a roof so far over the water, from 0 to 1,
    /// under a light that is `wide` radians to each side of its middle.
    pub fn seen(&self, over: f32, wide: f32) -> f32 {
        // It has to have come together,
        let near = over / self.focus();
        let gathers = 1.0 - (-near * near).exp();
        // the light's own width must not smear it over the next line,
        let line = TAU * self.steep() / self.curved().max(1e-9);
        let smears = (-(2.0 * PI * over * wide / line).powi(2) * 0.5).exp();
        // and not too many nets may lie over each other.
        let many = 1.0 + (2.0 * over * self.steep() / line).powi(2);
        gathers * smears / many
    }

    /// The net on a roof, on a square of `side` dots for `TILE` metres: how many
    /// times brighter each is than from flat water. The mean is 1, for light
    /// is neither made nor lost. This is what a graphics card does by drawing
    /// the water's skin where it is thrown to; here it is for tests and stills.
    pub fn net(&self, side: usize, light: Vec2, over: f32, time: f32) -> Vec<f32> {
        const FINE: usize = 4;
        let mut out = vec![0.0f32; side * side];
        let many = side * FINE;
        for i in 0..many * many {
            let p = Vec2::new((i % many) as f32 + 0.5, (i / many) as f32 + 0.5);
            let (at, _) = self.thrown(p / many as f32 * TILE, light, over, time);
            let q = (at / TILE * side as f32).floor();
            let wrap = |v: f32| (v as i64).rem_euclid(side as i64) as usize;
            out[wrap(q.y) * side + wrap(q.x)] += 1.0 / (FINE * FINE) as f32;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calm() -> Glimmer {
        Glimmer::new(7, 0.016, 2.0, Pull::EARTH)
    }

    /// How uneven a net is: the spread of it against its mean.
    fn uneven(net: &[f32]) -> f32 {
        let mean = net.iter().sum::<f32>() / net.len() as f32;
        let square = net.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / net.len() as f32;
        square.sqrt() / mean
    }

    #[test]
    fn light_is_neither_made_nor_lost() {
        for over in [0.5, 3.0, 9.0] {
            let net = calm().net(96, Vec2::new(0.6, 0.2), over, 1.0);
            let mean = net.iter().sum::<f32>() / net.len() as f32;
            assert!((mean - 1.0).abs() < 1e-3, "{mean} at {over}");
        }
    }

    #[test]
    fn it_comes_together_at_its_focus() {
        let g = calm();
        let f = g.focus();
        let at = |over: f32| uneven(&g.net(128, Vec2::ZERO, over, 0.0));
        let (near, there) = (at(0.05 * f), at(f));
        println!("focus {f:.2} m, uneven {near:.2} close by, {there:.2} there");
        assert!(near < 0.15 && there > 0.5, "{near} {there}");
    }

    #[test]
    fn dead_water_and_rough_water_show_none() {
        let over = 4.0;
        let seen = |steep: f32| Glimmer::new(7, steep, 2.0, Pull::EARTH).seen(over, SUN);
        let (dead, calm, rough) = (seen(1e-4), seen(0.016), seen(stirred(8.0)));
        println!("dead {dead:.3}, calm {calm:.2}, wind of 8 m/s {rough:.2}");
        assert!(dead < 0.05 && calm > 0.4 && rough < 0.5 * calm);
        // Nor does a wide light, as an overcast sky.
        assert!(Glimmer::new(7, 0.016, 2.0, Pull::EARTH).seen(over, 0.8) < 0.01);
        // Nor a roof far above.
        let far = Glimmer::new(7, 0.016, 2.0, Pull::EARTH).seen(120.0, SUN);
        assert!(far < 0.05, "{far}");
    }

    #[test]
    fn low_light_is_thrown_back_most() {
        assert!((thrown_back(1.0) - 0.0204).abs() < 0.001);
        assert!(thrown_back(0.1) > 0.5 && thrown_back(0.0) > 0.99);
    }

    #[test]
    fn what_it_says_of_brightness_is_what_arrives() {
        // Away from its folds, a small patch is as much smaller as it is brighter.
        let (g, light) = (calm(), Vec2::new(0.5, 0.1));
        let p = Vec2::new(1.3, 2.1);
        let (at, bright) = g.thrown(p, light, 1.2, 0.4);
        let e = 1e-3;
        let a = g.thrown(p + Vec2::X * e, light, 1.2, 0.4).0 - at;
        let b = g.thrown(p + Vec2::Y * e, light, 1.2, 0.4).0 - at;
        let area = a.perp_dot(b).abs() / (e * e);
        assert!((bright * area - 1.0).abs() < 0.03, "{bright} {area}");
    }

    #[test]
    fn a_weaker_pull_makes_slower_ripples() {
        let beat = |pull: f64| Glimmer::new(7, 0.02, 2.0, Pull(pull)).waves[0].beat;
        assert!(beat(1.62) < 0.6 * beat(crate::gravity::EARTH));
    }
}
