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
    // The corners of the cell around the point, numbered in binary: z, y, x.
    let base = seed::lattice(seed, cell.x as i64, cell.y as i64, cell.z as i64);
    let mut slopes = [DVec3::ZERO; 8];
    let mut values = [0.0; 8];
    for corner in 0..8 {
        let g = GRADIENTS[(seed::mix(base.wrapping_add(seed::CORNERS[corner])) >> 60) as usize];
        let d = DVec3::new(
            f.x - (corner & 1) as f64,
            f.y - (corner >> 1 & 1) as f64,
            f.z - (corner >> 2) as f64,
        );
        slopes[corner] = g;
        values[corner] = g.x * d.x + g.y * d.y + g.z * d.z;
    }
    let fade = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let fade_slope = |t: f64| 30.0 * t * t * (t * (t - 2.0) + 1.0);
    let u = DVec3::new(fade(f.x), fade(f.y), fade(f.z));

    // Blend along x, then y, then z, keeping the differences for the slope.
    let v = values;
    let along_x = [v[1] - v[0], v[3] - v[2], v[5] - v[4], v[7] - v[6]];
    let x = [
        v[0] + along_x[0] * u.x,
        v[2] + along_x[1] * u.x,
        v[4] + along_x[2] * u.x,
        v[6] + along_x[3] * u.x,
    ];
    let along_y = [x[1] - x[0], x[3] - x[2]];
    let y = [x[0] + along_y[0] * u.y, x[2] + along_y[1] * u.y];
    let along_z = y[1] - y[0];
    let blend = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let turning = DVec3::new(
        fade_slope(f.x)
            * blend(
                blend(along_x[0], along_x[1], u.y),
                blend(along_x[2], along_x[3], u.y),
                u.z,
            ),
        fade_slope(f.y) * blend(along_y[0], along_y[1], u.z),
        fade_slope(f.z) * along_z,
    );
    let mix = |a: DVec3, b: DVec3, t: f64| a + (b - a) * t;
    let s = slopes;
    let low = mix(mix(s[0], s[1], u.x), mix(s[2], s[3], u.x), u.y);
    let high = mix(mix(s[4], s[5], u.x), mix(s[6], s[7], u.x), u.y);
    Field {
        value: y[0] + along_z * u.z,
        slope: mix(low, high, u.z) + turning,
    }
}

/// The value of [`gradient`] alone, to the last bit, in half the time: for
/// whoever does not ask which way it slopes.
pub fn value(p: DVec3, seed: u64) -> f64 {
    let cell = DVec3::new(p.x.floor(), p.y.floor(), p.z.floor());
    let f = p - cell;
    let base = seed::lattice(seed, cell.x as i64, cell.y as i64, cell.z as i64);
    let g = |corner: usize| {
        GRADIENTS[(seed::mix(base.wrapping_add(seed::CORNERS[corner])) >> 60) as usize]
    };
    let fade = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let u = DVec3::new(fade(f.x), fade(f.y), fade(f.z));
    // One edge along x: its two corners differ in x alone.
    let edge = |low: usize, y: f64, z: f64| {
        let (a, b) = (g(low), g(low + 1));
        let a = a.x * f.x + a.y * y + a.z * z;
        let b = b.x * (f.x - 1.0) + b.y * y + b.z * z;
        a + (b - a) * u.x
    };
    let side = |low: usize, z: f64| {
        let (a, b) = (edge(low, f.y, z), edge(low + 2, f.y - 1.0, z));
        a + (b - a) * u.y
    };
    let (a, b) = (side(0, f.z), side(4, f.z - 1.0));
    a + (b - a) * u.z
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
    /// One layer of noise at `p`, and how much of it to keep.
    ///
    /// Layers too fine for points `spacing` radii apart are faded out. A
    /// distant view is therefore a smoothed version of the near one, rather
    /// than a different landscape. `None` when nothing finer is left.
    fn layer(&self, world_seed: u64, p: DVec3, spacing: f64, layer: u32) -> Option<(Field, f64)> {
        let frequency = self.frequency * f64::from(1u32 << layer);
        let keep = visible(1.0 / (frequency * spacing));
        if keep <= 0.0 {
            return None;
        }
        let seed = seed::derive(world_seed, self.subsystem, u64::from(layer));
        // Shift each layer, so that their grids never line up.
        let shift = DVec3::new(0.317, 0.541, 0.773) * (1.0 + f64::from(layer) * 1.618);
        let mut n = gradient(p * frequency + shift, seed);
        n.slope *= frequency;
        Some((n, keep))
    }

    /// Adds the layers up after passing each through `shape`.
    pub fn sum(
        &self,
        world_seed: u64,
        p: DVec3,
        spacing: f64,
        shape: impl Fn(Field) -> Field,
    ) -> Field {
        let mut total = Field::default();
        let mut strength = 1.0;
        for layer in 0..self.count {
            let Some((n, keep)) = self.layer(world_seed, p, spacing, layer) else {
                break;
            };
            total = total + shape(n) * (strength * keep);
            strength *= self.gain;
        }
        total
    }

    /// `sum`, and beside it what it would be for points `broad` radii apart:
    /// the lie of the land without its small unevenness. Worked out
    /// together, since they share their coarse layers. The broad one first;
    /// it has a shape of its own, so that its slope need never jump.
    pub fn sums(
        &self,
        world_seed: u64,
        p: DVec3,
        spacing: f64,
        broad: f64,
        shape: impl Fn(Field) -> Field,
        wide_shape: impl Fn(Field) -> Field,
    ) -> (Field, Field) {
        let (mut wide, mut total) = (Field::default(), Field::default());
        let mut strength = 1.0;
        for layer in 0..self.count {
            let Some((n, keep)) = self.layer(world_seed, p, spacing, layer) else {
                break;
            };
            total = total + shape(n) * (strength * keep);
            let kept = self.keeps(spacing.max(broad), layer);
            if kept > 0.0 {
                wide = wide + wide_shape(n) * (strength * kept);
            }
            strength *= self.gain;
        }
        (wide, total)
    }

    /// How much of a layer is kept for points `spacing` radii apart.
    fn keeps(&self, spacing: f64, layer: u32) -> f64 {
        visible(1.0 / (self.frequency * f64::from(1u32 << layer) * spacing))
    }

    /// Sharp crests that are rough near the top and smooth in the valleys:
    /// fine layers only grow where the coarser ones stand high. As with
    /// `sums`: the crests for points `broad` radii apart, then for `spacing`.
    pub fn crests(&self, world_seed: u64, p: DVec3, spacing: f64, broad: f64) -> (Field, Field) {
        let mut total = Field::default();
        // The broad view runs beside it, and is closed with averages at the
        // first layer that it no longer keeps.
        // Its crests are rounded, so that its slope never jumps.
        let mut wide = Field::default();
        let mut wide_open = true;
        let mut wide_ground = Field::constant(1.0);
        let broad = spacing.max(broad);
        let mut strength = 1.0;
        let mut ground = Field::constant(1.0);
        for layer in 0..self.count {
            let Some((n, keep)) = self.layer(world_seed, p, spacing, layer) else {
                // Layers too fine to show are still there. Seen from far they
                // add their average height: without it, mountains would sink
                // as the view draws back, and lose their snow.
                total = total + self.unseen(layer, ground, strength);
                if wide_open {
                    wide = wide + self.unseen(layer, wide_ground, strength);
                }
                break;
            };
            let crest = n.ridge(1.6) * ground;
            if wide_open {
                let kept = self.keeps(broad, layer);
                if kept <= 0.0 {
                    wide = wide + self.unseen(layer, wide_ground, strength);
                    wide_open = false;
                } else {
                    let round = n.round_ridge(1.6) * wide_ground;
                    wide = wide
                        + round * (strength * kept)
                        + wide_ground * (strength * (1.0 - kept) * MEAN_CREST);
                    // As `ground` below, without the corner where it levels off.
                    let found = round * 1.9 + 0.08;
                    wide_ground = found * (found * (-1.0 / 3.96) + 1.0);
                }
            }
            // A layer that is fading leaves its average behind.
            total =
                total + crest * (strength * keep) + ground * (strength * (1.0 - keep) * MEAN_CREST);
            // Measured before fading, so that every level of detail agrees on it.
            ground = (crest * 1.9 + 0.08).at_most(1.0);
            strength *= self.gain;
        }
        (wide, total)
    }

    /// The average height of all crests from a layer on, standing on `ground`.
    fn unseen(&self, from: u32, ground: Field, mut strength: f64) -> Field {
        let mut total = Field::default();
        let mut ground = ground;
        for _ in from..self.count {
            total = total + ground * (strength * MEAN_CREST);
            // On average, finer crests find this much ground to stand on.
            ground = Field::constant(0.64);
            strength *= self.gain;
        }
        total
    }
}

/// The average height of one layer of crests, measured (see the test).
const MEAN_CREST: f64 = 0.5;

/// How much of a feature survives with `samples` points across it.
pub(crate) fn visible(samples: f64) -> f64 {
    let t = ((samples - 2.0) / 2.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "measures"]
    fn how_long_noise_takes() {
        let time = |what: &str, of: &dyn Fn(DVec3, u64) -> f64| {
            let began = std::time::Instant::now();
            let mut sum = 0.0;
            for k in 0..20_000_000u64 {
                let t = k as f64;
                sum += of(DVec3::new(t * 0.137, t * -0.071, t * 0.0193), k & 7);
            }
            let each = began.elapsed().as_secs_f64() / 2.0e7 * 1.0e9;
            println!("{what}: {each:.1} ns ({sum:.3})");
        };
        for _ in 0..2 {
            time("value and slope", &|p, s| {
                let f = gradient(p, s);
                f.value + f.slope.x + f.slope.y + f.slope.z
            });
            time("value alone", &value);
        }
    }

    #[test]
    fn the_value_alone_is_the_same_to_the_last_bit() {
        for k in 0..20_000u64 {
            let r = |salt| crate::seed::mix(k * 7 + salt) as f64 / u64::MAX as f64 - 0.5;
            let p = DVec3::new(r(1), r(2), r(3)) * 900.0;
            assert_eq!(value(p, k), gradient(p, k).value);
        }
    }

    #[test]
    fn far_views_keep_the_average_height_of_crests() {
        let layers = Layers {
            subsystem: crate::seed::Subsystem::Mountains,
            frequency: 40.0,
            count: 6,
            gain: 0.5,
        };
        let (mut near, mut far, mut first) = (0.0, 0.0, 0.0);
        let n = 20000;
        for i in 0..n {
            let y = 1.0 - (2.0 * f64::from(i) + 1.0) / f64::from(n);
            let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
            let r = (1.0 - y * y).sqrt();
            let p = DVec3::new(r * c, y, r * s);
            near += layers.crests(7, p, 1.0e-6, 0.0).1.value;
            far += layers.crests(7, p, 1.0, 0.0).1.value;
            first += Layers { count: 1, ..layers }
                .crests(7, p, 1.0e-6, 0.0)
                .1
                .value;
        }
        let (near, far, first) = (
            near / f64::from(n),
            far / f64::from(n),
            first / f64::from(n),
        );
        println!("average height: near {near:.4}, far {far:.4}; one layer {first:.4}");
        assert!(
            (first - MEAN_CREST).abs() < 0.02,
            "MEAN_CREST should be {first:.3}"
        );
        assert!((far / near - 1.0).abs() < 0.08, "far {far} near {near}");
    }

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

    /// The two told together are the two told apart.
    #[test]
    fn the_broad_lie_beside_the_ground() {
        let layers = Layers {
            subsystem: Subsystem::Ranges,
            frequency: 160.0,
            count: 15,
            gain: 0.49,
        };
        let (fine, broad) = (1.0e-7, 2.0e-5);
        for i in 0..200 {
            let p = DVec3::new(0.3 + f64::from(i) * 0.00317, 0.5, 0.7).normalize();
            let same = |a: Field, b: Field| {
                assert!((a.value - b.value).abs() < 1.0e-9, "{a:?} {b:?}");
                assert!((a.slope - b.slope).length() < 1.0e-6 * (1.0 + b.slope.length()));
            };
            let (wide, near) = layers.crests(7, p, fine, broad);
            // The broad one is the same whoever asks, however finely.
            same(wide, layers.crests(7, p, broad, broad).0);
            same(near, layers.crests(7, p, fine, 0.0).1);
            assert!((wide.value - near.value).abs() < 0.35, "{wide:?} {near:?}");
            let shape = |n: Field| n.ridge(1.7);
            let (wide, near) = layers.sums(7, p, fine, broad, shape, shape);
            same(wide, layers.sum(7, p, broad, shape));
            same(near, layers.sum(7, p, fine, shape));
        }
    }
}
