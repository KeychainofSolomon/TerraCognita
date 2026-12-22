//! Smooth repeatable noise in three dimensions.
//!
//! Our own implementation, because its exact output is part of every world.

use crate::field::Field;
use crate::seed::{self, Subsystem};
use glam::DVec3;

/// Directions from the centre of a cube to its edges, four repeated to make 16.
#[rustfmt::skip]
const GRADIENTS: [DVec3; 16] = [
    DVec3::new(1.0, 1.0, 0.0), DVec3::new(-1.0, 1.0, 0.0), DVec3::new(1.0, -1.0, 0.0), DVec3::new(-1.0, -1.0, 0.0),
    DVec3::new(1.0, 0.0, 1.0), DVec3::new(-1.0, 0.0, 1.0), DVec3::new(1.0, 0.0, -1.0), DVec3::new(-1.0, 0.0, -1.0),
    DVec3::new(0.0, 1.0, 1.0), DVec3::new(0.0, -1.0, 1.0), DVec3::new(0.0, 1.0, -1.0), DVec3::new(0.0, -1.0, -1.0),
    DVec3::new(1.0, 1.0, 0.0), DVec3::new(-1.0, 1.0, 0.0), DVec3::new(0.0, -1.0, 1.0), DVec3::new(0.0, -1.0, -1.0),
];

/// Gradient noise, roughly -1 to 1, with features about one unit across.
pub fn gradient(p: DVec3, seed: u64) -> Field {
    let cell = DVec3::new(p.x.floor(), p.y.floor(), p.z.floor());
    let f = p - cell;
    let (ix, iy, iz) = (cell.x as i64, cell.y as i64, cell.z as i64);
    let fade = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let fade_slope = |t: f64| 30.0 * t * t * (t * (t - 2.0) + 1.0);
    let (ux, uy, uz) = (fade(f.x), fade(f.y), fade(f.z));
    let (dx, dy, dz) = (fade_slope(f.x), fade_slope(f.y), fade_slope(f.z));
    let wx = [(1.0 - ux, -dx), (ux, dx)];
    let wy = [(1.0 - uy, -dy), (uy, dy)];
    let wz = [(1.0 - uz, -dz), (uz, dz)];
    let mut out = Field::default();
    for (k, &(cz, sz)) in wz.iter().enumerate() {
        for (j, &(cy, sy)) in wy.iter().enumerate() {
            for (i, &(cx, sx)) in wx.iter().enumerate() {
                let bits = seed::at(seed, ix + i as i64, iy + j as i64, iz + k as i64);
                let g = GRADIENTS[(bits >> 60) as usize];
                let d = f - DVec3::new(i as f64, j as f64, k as f64);
                let v = g.x * d.x + g.y * d.y + g.z * d.z;
                let w = cx * cy * cz;
                out.value += v * w;
                out.slope += g * w + DVec3::new(sx * cy * cz, cx * sy * cz, cx * cy * sz) * v;
            }
        }
    }
    out
}

/// Several layers of noise, each finer and weaker than the last.
#[derive(Clone, Copy, Debug)]
pub struct Layers {
    pub subsystem: Subsystem,
    /// Features across one planet radius in the first layer.
    pub frequency: f64,
    pub count: u32,
    /// Strength of each layer compared to the one before.
    pub gain: f64,
}

impl Layers {
    /// Adds the layers up after passing each through `shape`.
    ///
    /// Layers too fine for points `spacing` radii apart are faded out. A
    /// distant view is therefore a smoothed version of the near one, rather
    /// than a different landscape.
    pub fn sum(
        &self,
        world_seed: u64,
        p: DVec3,
        spacing: f64,
        shape: impl Fn(Field) -> Field,
    ) -> Field {
        let mut total = Field::default();
        let (mut frequency, mut strength) = (self.frequency, 1.0);
        for layer in 0..self.count {
            let keep = visible(1.0 / (frequency * spacing));
            if keep <= 0.0 {
                break;
            }
            let seed = seed::derive(world_seed, self.subsystem, u64::from(layer));
            // Shift each layer, so that their grids never line up.
            let shift = DVec3::new(0.317, 0.541, 0.773) * (1.0 + f64::from(layer) * 1.618);
            let mut n = gradient(p * frequency + shift, seed);
            n.slope *= frequency;
            total = total + shape(n) * (strength * keep);
            frequency *= 2.0;
            strength *= self.gain;
        }
        total
    }
}

/// How much of a feature survives with `samples` points across it.
fn visible(samples: f64) -> f64 {
    let t = ((samples - 2.0) / 2.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_has_sensible_range_and_average() {
        let (mut low, mut high, mut sum) = (f64::MAX, f64::MIN, 0.0);
        const N: i32 = 40_000;
        for i in 0..N {
            let i = f64::from(i);
            let v = gradient(DVec3::new(i * 0.173, i * -0.311, i * 0.057), 7).value;
            (low, high, sum) = (low.min(v), high.max(v), sum + v);
        }
        assert!((-1.05..-0.6).contains(&low), "{low}");
        assert!((0.6..1.05).contains(&high), "{high}");
        assert!((sum / f64::from(N)).abs() < 0.02);
    }

    #[test]
    fn slope_matches_measured_change() {
        for i in 0..500 {
            let p = DVec3::new(
                f64::from(i) * 0.37,
                f64::from(i) * -0.23,
                f64::from(i) * 0.71,
            );
            let n = gradient(p, 3);
            for axis in DVec3::AXES {
                let e = 1e-5;
                let measured =
                    (gradient(p + axis * e, 3).value - gradient(p - axis * e, 3).value) / (2.0 * e);
                assert!((n.slope.dot(axis) - measured).abs() < 1e-6, "{p}");
            }
        }
    }
}
