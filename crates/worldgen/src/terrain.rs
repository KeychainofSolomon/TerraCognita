//! The height of the ground.
//!
//! PROTOTYPE. These shapes come from layered noise, arranged to look like
//! continents and mountain ranges. Phase 2 replaces the large shapes with
//! plates, erosion and rivers. The interface stays the same.

use crate::field::Field;
use crate::noise::{Layers, gradient};
use crate::seed::{Subsystem, derive};
use glam::DVec3;

/// Everything needed to work out the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planet {
    pub seed: u64,
    /// Metres from the centre to sea level.
    pub radius: f64,
    /// Metres by which the sea stands higher than the world was made for;
    /// below zero, lower. All heights are counted from the sea as it stands.
    pub sea: f64,
}

const CONTINENTS: Layers = Layers {
    subsystem: Subsystem::Continents,
    frequency: 1.15,
    count: 9,
    gain: 0.52,
};
const MOUNTAINS: Layers = Layers {
    subsystem: Subsystem::Mountains,
    frequency: 7.0,
    count: 10,
    gain: 0.48,
};
const HILLS: Layers = Layers {
    subsystem: Subsystem::Hills,
    frequency: 60.0,
    count: 5,
    gain: 0.5,
};
/// Single mountains and their crests, from 40 km down to a few metres.
const RANGES: Layers = Layers {
    subsystem: Subsystem::Ranges,
    frequency: 160.0,
    count: 15,
    gain: 0.49,
};
/// Hills one can walk over, from 7 km down to a few metres.
const ROLLING: Layers = Layers {
    subsystem: Subsystem::Rolling,
    frequency: 900.0,
    count: 13,
    gain: 0.5,
};

impl Planet {
    /// Height above sea level in metres (negative under water) in a direction
    /// from the centre, and how it changes with that direction.
    ///
    /// `spacing` is the distance in metres between the points being asked for.
    /// Detail finer than that is left out.
    pub fn height(&self, direction: DVec3, spacing: f64) -> Field {
        let spacing = spacing / self.radius;
        let raw = |f: Field| f;

        // Bend the coordinates, so that coasts wander instead of looking blobby.
        let mut bent = direction;
        let mut bends = [Field::default(); 3];
        for (i, b) in bends.iter_mut().enumerate() {
            let seed = derive(self.seed, Subsystem::ContinentWarp, i as u64);
            *b = gradient(direction * 2.3 + DVec3::splat(5.2 + i as f64), seed) * 0.28;
            b.slope *= 2.3;
            bent[i] += b.value;
        }
        let mut land = CONTINENTS.sum(self.seed, bent, spacing, raw) + -0.10;
        let s = land.slope;
        land.slope = s + bends[0].slope * s.x + bends[1].slope * s.y + bends[2].slope * s.z;

        // Deep sea floor, a steep rise to the coast, then gentle lowlands.
        let shelf = land.smoothstep(-0.16, 0.09);
        let base = shelf * 4500.0 + -4200.0 + land * 900.0;

        // Mountains gather in belts, and only on land.
        let seed = derive(self.seed, Subsystem::MountainBelts, 0);
        let mut belt = gradient(direction * 2.6 + DVec3::splat(11.7), seed);
        belt.slope *= 2.6;
        let belt = belt.ridge(2.6) * land.smoothstep(-0.02, 0.16);
        let peaks = MOUNTAINS.sum(self.seed, direction, spacing, |n| n.ridge(1.7));
        let mountains = belt * peaks * 1700.0;

        let hills =
            HILLS.sum(self.seed, direction, spacing, raw) * (shelf * 220.0 + 40.0 + belt * 500.0);

        // Some regions are plains, others are broken country.
        let seed = derive(self.seed, Subsystem::Roughness, 0);
        let mut rough = gradient(direction * 14.0 + DVec3::splat(3.3), seed);
        rough.slope *= 14.0;
        let rough = rough.smoothstep(-0.15, 0.40);
        let rolling =
            ROLLING.sum(self.seed, direction, spacing, raw) * (rough * 110.0 + belt * 120.0 + 22.0);

        let mut height = base + mountains + hills + rolling;
        if belt.value > 0.0 {
            height = height + self.ranges(direction, spacing) * belt * 3600.0;
        }
        // The one place where the sea's level enters: every height is
        // counted from it, so shore, climate and pools follow by themselves.
        height + -self.sea
    }

    /// Mountain crests, bent so that they wander instead of forming a net.
    fn ranges(&self, direction: DVec3, spacing: f64) -> Field {
        const FREQUENCY: f64 = 95.0;
        const STRENGTH: f64 = 0.0045;
        let mut bent = direction;
        let mut bends = [Field::default(); 3];
        for (i, b) in bends.iter_mut().enumerate() {
            let seed = derive(self.seed, Subsystem::Ranges, 100 + i as u64);
            *b = gradient(direction * FREQUENCY + DVec3::splat(7.1 * i as f64), seed) * STRENGTH;
            b.slope *= FREQUENCY;
            bent[i] += b.value;
        }
        let mut crests = RANGES.crests(self.seed, bent, spacing);
        let s = crests.slope;
        crests.slope = s + bends[0].slope * s.x + bends[1].slope * s.y + bends[2].slope * s.z;
        crests
    }

    /// Direction the ground faces, given its height there.
    pub fn normal(&self, direction: DVec3, height: Field) -> DVec3 {
        let along = height.slope - direction * direction.dot(height.slope);
        crate::cube::unit(direction - along / (self.radius + height.value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Evenly spread directions.
    fn directions(n: u32) -> impl Iterator<Item = DVec3> {
        (0..n).map(move |i| {
            let y = 1.0 - (2.0 * f64::from(i) + 1.0) / f64::from(n);
            let r = (1.0 - y * y).sqrt();
            let a = f64::from(i) * 2.399_963_229_728_653;
            DVec3::new(r * libm::cos(a), y, r * libm::sin(a))
        })
    }

    #[test]
    fn worlds_have_land_sea_and_mountains() {
        let mut shares = Vec::new();
        for seed in 0..12 {
            let planet = Planet {
                seed,
                radius: 6_371_000.0,
                sea: 0.0,
            };
            let h: Vec<f64> = directions(4000)
                .map(|d| planet.height(d, 20_000.0).value)
                .collect();
            let land = h.iter().filter(|h| **h > 0.0).count() as f64 / h.len() as f64;
            let (low, high) = h
                .iter()
                .fold((0.0f64, 0.0f64), |(a, b), h| (a.min(*h), b.max(*h)));
            println!(
                "seed {seed}: land {:.0}%, {low:.0} m to {high:.0} m",
                land * 100.0
            );
            assert!((-9000.0..-3500.0).contains(&low) && (2500.0..11_000.0).contains(&high));
            shares.push(land);
        }
        assert!(
            shares.iter().all(|s| (0.10..0.60).contains(s)),
            "{shares:?}"
        );
    }

    #[test]
    fn a_higher_sea_leaves_less_land() {
        let land = |sea: f64| {
            let planet = Planet {
                seed: 1,
                radius: 6_371_000.0,
                sea,
            };
            let above = directions(6000)
                .filter(|d| planet.height(*d, 20_000.0).value > 0.0)
                .count();
            above as f64 / 6000.0
        };
        let (low, made, high) = (land(-200.0), land(0.0), land(200.0));
        println!(
            "land: {:.1}% with the sea 200 m lower, {:.1}% as made, {:.1}% with it 200 m higher",
            low * 100.0,
            made * 100.0,
            high * 100.0
        );
        assert!(low > made + 0.01 && made > high + 0.01);
        // Every height is counted from the sea as it stands.
        let d = DVec3::new(0.3, 0.8, 0.5).normalize();
        let at = |sea: f64| {
            Planet {
                seed: 1,
                radius: 6_371_000.0,
                sea,
            }
            .height(d, 100.0)
        };
        assert_eq!(at(150.0).value, at(0.0).value - 150.0);
        assert_eq!(at(150.0).slope, at(0.0).slope);
    }

    #[test]
    fn slope_matches_measured_change() {
        let planet = Planet {
            seed: 5,
            radius: 6_371_000.0,
            sea: 0.0,
        };
        for d in directions(300) {
            let h = planet.height(d, 1000.0);
            for axis in DVec3::AXES {
                let e = 1e-8;
                let up = planet.height(d + axis * e, 1000.0).value;
                let down = planet.height(d - axis * e, 1000.0).value;
                let measured = (up - down) / (2.0 * e);
                let error = (h.slope.dot(axis) - measured).abs();
                assert!(
                    error < 1e-3 * h.slope.length() + 50.0,
                    "{d}: {} {measured}",
                    h.slope.dot(axis)
                );
            }
        }
    }

    #[test]
    fn far_view_is_a_smoothed_near_view() {
        let planet = Planet {
            seed: 1,
            radius: 6_371_000.0,
            sea: 0.0,
        };
        let mut worst = 0.0f64;
        for d in directions(500) {
            worst =
                worst.max((planet.height(d, 5_000.0).value - planet.height(d, 1.0).value).abs());
        }
        assert!(
            worst < 1500.0,
            "a mountain moved by {worst} m between levels of detail"
        );
    }
}
