//! The air, and what it does to sunlight.
//!
//! Air scatters blue light more than red (Rayleigh). So the sky is blue, the
//! low sun, whose light has come a long way through air, is red, and far
//! mountains are blue. Dust and drops scatter all colours alike, mostly
//! forwards: the bright haze around the sun. Ozone swallows some green and
//! red, which keeps the sky blue after sunset.
//!
//! `air.wgsl` follows the same formulas for each pixel. What does not change
//! from pixel to pixel is worked out here: [`Air::table`] says how much
//! sunlight and how much sky light reach the ground for every height of the sun.

use glam::DVec3;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Entries of the table for the ground's light.
pub const STEPS: usize = 32;
/// The lowest sun in the table, as the sine of its height.
const LOWEST: f64 = -0.35;
/// Light scattered more than once, for red, green and blue.
const AGAIN: DVec3 = DVec3::new(0.0127, 0.0239, 0.0446);

#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub planet_radius: f64,
    /// Share of light, for red, green and blue, that clear air scatters out
    /// of a ray coming straight down.
    pub clear: DVec3,
    /// The same for dust and drops, and for what ozone swallows.
    pub dust: f64,
    pub ozone: DVec3,
    /// Ozone is a layer: the height of its middle, and half its thickness.
    pub ozone_height: f64,
    pub ozone_reach: f64,
    /// Height in metres over which the air thins to about a third, and the dust.
    pub height: f64,
    pub dust_height: f64,
    /// How strongly dust throws light forwards, from 0 to 1.
    pub forward: f64,
}

impl Air {
    /// Earth's air. It is drawn 14 km high instead of 8, and as much
    /// thinner, so that its edge can be seen from orbit; the colours on the
    /// ground do not depend on that.
    pub fn like_earth(planet_radius: f64) -> Self {
        Self {
            planet_radius,
            clear: DVec3::new(0.0464, 0.108, 0.265),
            dust: 0.020,
            ozone: DVec3::new(0.0098, 0.0282, 0.0013),
            // From 15 to 35 km in truth; raised as the rest of the air is.
            ozone_height: 43_750.0,
            ozone_reach: 17_500.0,
            height: 14_000.0,
            dust_height: 2_500.0,
            forward: 0.76,
        }
    }

    /// How much more air a slanting ray meets than one straight up, times the
    /// air left above `high`. Chapman's function, after an approximation by
    /// Schüler. `up` is the sine of the ray's height above the horizontal.
    fn along(&self, thins: f64, high: f64, up: f64) -> f64 {
        let grazing = |r: f64| (FRAC_PI_2 * r / thins).sqrt();
        let left = |r: f64| ((self.planet_radius - r) / thins).min(12.0).exp();
        let r = self.planet_radius + high;
        let c = grazing(r);
        let rising = left(r) * c / ((c - 1.0) * up.abs() + 1.0);
        if up >= 0.0 {
            rising
        } else {
            // Down to the closest point, and on from there.
            let low = r * (1.0 - up * up).max(0.0).sqrt();
            (2.0 * left(low) * grazing(low) - rising).max(rising)
        }
    }

    /// Share of the ozone that lies above a height.
    fn ozone_above(&self, high: f64) -> f64 {
        let x = ((high - self.ozone_height) / self.ozone_reach).clamp(-1.0, 1.0);
        0.5 - x * (1.0 - 0.5 * x.abs())
    }

    /// The same as [`Self::along`] for the layer of ozone. After sunset the
    /// light passes along this layer for hundreds of kilometres.
    fn ozone_along(&self, high: f64, up: f64) -> f64 {
        let r = self.planet_radius + high;
        let low = r * (1.0 - up * up).max(0.0).sqrt();
        let above = self.ozone_above(high);
        let met = if up >= 0.0 {
            above
        } else {
            2.0 * self.ozone_above(low - self.planet_radius) - above
        };
        let flat = low / (self.planet_radius + self.ozone_height);
        // A ray that runs level inside the layer leaves it by its curve.
        let least = self.ozone_reach / self.planet_radius;
        met / (1.0 - flat * flat).max(least).sqrt()
    }

    /// Share of sunlight that arrives at a height, when the sun stands at a
    /// height of which `up` is the sine. Below the horizon it fades to nothing.
    pub fn sunlight(&self, high: f64, up: f64) -> DVec3 {
        let a = self.along(self.height, high, up);
        let d = self.along(self.dust_height, high, up);
        let lost = self.clear * a
            + self.ozone * self.ozone_along(high, up)
            + DVec3::splat(self.dust * 1.1 * d);
        DVec3::new((-lost.x).exp(), (-lost.y).exp(), (-lost.z).exp())
    }

    /// Light of the sky seen from the ground in a direction, for a sun of
    /// strength 1. y is up.
    pub fn sky(&self, dir: DVec3, sun: DVec3) -> DVec3 {
        const N: usize = 24;
        let r = self.planet_radius;
        let top = r + 8.0 * self.height;
        let reach = -r * dir.y + (r * r * (dir.y * dir.y - 1.0) + top * top).sqrt();
        let c = dir.dot(sun);
        let g = self.forward;
        let round = 3.0 / (16.0 * PI) * (1.0 + c * c);
        let ahead = (1.0 - g * g) / (4.0 * PI * (1.0 + g * g - 2.0 * g * c).powf(1.5));
        let (mut light, mut lost, mut before) = (DVec3::ZERO, DVec3::ZERO, 0.0);
        for i in 0..N {
            let u = (i + 1) as f64 / N as f64;
            let t = reach * u * u;
            let step = t - before;
            let p = DVec3::Y * r + dir * (before + step * 0.5);
            before = t;
            let far = p.length();
            let high = (far - r).max(0.0);
            let air = (-high / self.height).exp() / self.height;
            let dust = (-high / self.dust_height).exp() / self.dust_height * self.dust;
            let layer = (1.0 - (high - self.ozone_height).abs() / self.ozone_reach).max(0.0)
                / self.ozone_reach;
            let out = self.clear * air + self.ozone * layer + DVec3::splat(dust * 1.1);
            let sun_up = p.dot(sun) / far;
            let direct = self.sunlight(high, sun_up);
            // Light scattered more than once: it reaches further round the
            // planet, comes from all sides, and is bluer. Its strength is a
            // reasoned guess, not derived.
            let again = direct.powf(0.45) * AGAIN;
            let turned =
                self.clear * air * (direct * round + again) + (direct * ahead + again) * dust;
            let middle = lost + out * (step * 0.5);
            let seen = DVec3::new((-middle.x).exp(), (-middle.y).exp(), (-middle.z).exp());
            light += turned * seen * step;
            lost += out * step;
        }
        light
    }

    /// For each height of the sun: the share of its light that reaches the
    /// ground, compared with a sun overhead, and the light of the whole sky on
    /// level ground, for a sun of strength 1.
    pub fn table(&self) -> [(DVec3, DVec3); STEPS] {
        let noon = self.sunlight(0.0, 1.0);
        std::array::from_fn(|i| {
            let up = Self::sun_at(i as f64 / (STEPS - 1) as f64);
            let sun = DVec3::new((1.0 - up * up).sqrt(), up, 0.0);
            // The sun is a disc, not a point: half of it may be up.
            let direct = [-0.012, -0.004, 0.004, 0.012]
                .iter()
                .map(|d| {
                    let over = ((up + d) / 0.004).clamp(0.0, 1.0);
                    self.sunlight(0.0, (up + d).max(0.0)) * over
                })
                .sum::<DVec3>()
                / 4.0
                / noon;
            const ROUND: usize = 12;
            const HIGH: usize = 8;
            let mut sky = DVec3::ZERO;
            for j in 0..HIGH {
                // Equal shares of what level ground receives.
                let y = ((j as f64 + 0.5) / HIGH as f64).sqrt();
                let flat = (1.0 - y * y).sqrt();
                for k in 0..ROUND {
                    let (s, c) = (TAU * (k as f64 + 0.5) / ROUND as f64).sin_cos();
                    sky += self.sky(DVec3::new(flat * c, y, flat * s), sun);
                }
            }
            (direct, sky * PI / (HIGH * ROUND) as f64)
        })
    }

    /// The height of the sun (as a sine) at a place in the table, from 0 to 1.
    /// Entries crowd around sunset, where the light changes fastest.
    fn sun_at(place: f64) -> f64 {
        if place < 0.3 {
            LOWEST * (1.0 - place / 0.3).powi(2)
        } else {
            ((place - 0.3) / 0.7).powi(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn air() -> Air {
        Air::like_earth(6_371_000.0)
    }

    fn sun(up: f64) -> DVec3 {
        DVec3::new((1.0 - up * up).sqrt(), up, 0.0)
    }

    #[test]
    fn the_long_way_through_air_is_as_long_as_measured() {
        // Straight up there is one air; at the horizon some 38 for air 8 km high.
        let mut a = air();
        a.height = 8_000.0;
        assert!((a.along(8_000.0, 0.0, 1.0) - 1.0).abs() < 1.0e-9);
        let grazing = a.along(8_000.0, 0.0, 0.0);
        assert!((33.0..40.0).contains(&grazing), "{grazing}");
        // Halfway up, twice as much, as on flat ground.
        assert!((a.along(8_000.0, 0.0, 0.5) / 2.0 - 1.0).abs() < 0.05);
        // The formula has no jump at the horizon.
        let (up, down) = (
            a.along(8_000.0, 500.0, 1.0e-6),
            a.along(8_000.0, 500.0, -1.0e-6),
        );
        assert!((up / down - 1.0).abs() < 0.01);
    }

    #[test]
    fn blue_by_day_and_red_at_dusk() {
        let a = air();
        let noon = a.sky(DVec3::new(-0.5, 0.866, 0.0), sun(0.9));
        println!("noon sky {noon:.4}");
        assert!(noon.z > 2.0 * noon.x && noon.z > noon.y && noon.y > noon.x);
        let low = a.sunlight(0.0, 0.03);
        println!("low sun {low:.4}");
        assert!(low.x > 3.0 * low.y.max(1.0e-9) || low.x > 5.0 * low.z);
        // The sky beside a setting sun is warm, overhead it stays blue.
        let west = a.sky(DVec3::new(0.995, 0.05, 0.08).normalize(), sun(0.02));
        let above = a.sky(DVec3::Y, sun(0.02));
        println!("west {west:.4}, above {above:.4}");
        assert!(west.x > west.z && above.z > above.x);
    }

    #[test]
    fn the_hour_after_sunset_is_blue() {
        let a = air();
        // All the ozone is met once by a ray straight up, and none is lost.
        assert!((a.ozone_along(0.0, 1.0) - 1.0).abs() < 1.0e-9);
        for down in [2.0f64, 4.0, 6.0] {
            let s = sun(-down.to_radians().sin());
            let above = a.sky(DVec3::Y, s);
            let glow = a.sky(DVec3::new(0.99, 0.05, 0.0).normalize(), s);
            println!("sun {down} degrees down: above {above:.5}, west {glow:.5}");
            assert!(above.z > 1.25 * above.x, "{above}");
            assert!(glow.x > glow.z, "{glow}");
        }
    }

    #[test]
    fn no_more_light_arrives_than_the_sun_sends() {
        let a = air();
        for (i, (direct, sky)) in a.table().into_iter().enumerate() {
            let up = Air::sun_at(i as f64 / (STEPS - 1) as f64);
            let all = direct * a.sunlight(0.0, 1.0) * up.max(0.0) + sky;
            println!("{up:6.3}  sun {direct:.3}  sky {sky:.4}");
            assert!(direct.min_element() >= 0.0 && sky.min_element() >= 0.0);
            assert!(all.max_element() < up.max(0.0) + 0.06, "{up}: {all}");
        }
    }

    #[test]
    fn light_grows_with_the_height_of_the_sun() {
        let table = air().table();
        for w in table.windows(2) {
            assert!(w[1].0.x >= w[0].0.x - 1.0e-9 && w[1].1.z >= w[0].1.z - 1.0e-9);
        }
        assert!(table[0].0.x == 0.0 && table[0].1.max_element() < 1.0e-3);
        assert!((table[STEPS - 1].0 - DVec3::ONE).length() < 0.02);
    }
}
