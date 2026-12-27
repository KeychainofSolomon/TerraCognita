//! The world beneath the world.
//!
//! The owner: "i want a world to exist beneath the world, and at a certain
//! point traveling into the depths, they start to act as a loading screen for
//! that world, while loading out the world above."
//!
//! It is a ball within the ball, a few kilometres down: a floor with seas of
//! its own, under one roof some hundred metres up that nothing but pillars
//! holds. Here is the shape of its floor and what stands on it; the roof is
//! drawn by `under_the_roof` in `planet.wgsl`, which knows how high it is.
//!
//! What it obeys: water lies level and cuts, slopes creep, benches are left
//! where the water stood longest, and a roof falls where nothing holds it: so
//! no place is further from a pillar or a wall than the rock can span. What
//! is its own: that such a hollow stands at all, and shines.

use crate::cube::PatchId;
use crate::field::Field;
use crate::flora::{KINDS, OPEN_GROUND, Plant, Stand, Storey, VARIANTS};
use crate::noise::Layers;
use crate::patch::SurfacePoint;
use crate::seed::{Subsystem, lattice, mix};
use crate::terrain::Planet;
use glam::DVec3;

/// Metres from the sea above to the sea below.
pub const DOWN: f64 = 3_200.0;
/// Metres from the sea below to its roof, about.
pub const ROOF: f64 = 640.0;

/// Metres between the pillars, about.
const BAYS: f64 = 1_150.0;

const SWELLS: Layers = Layers {
    subsystem: Subsystem::Hills,
    frequency: 1.0,
    count: 6,
    gain: 0.52,
};
const ROUGH: Layers = Layers {
    subsystem: Subsystem::Wash,
    frequency: 1.0,
    count: 9,
    gain: 0.50,
};

/// The land below, of one world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beneath {
    pub seed: u64,
    /// Metres from the middle of the world to its sea.
    pub radius: f64,
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn unit(n: u64) -> f64 {
    (n >> 11) as f64 / (1u64 << 53) as f64
}

impl Beneath {
    /// The foot of each pillar near a place: how far off it is, and how thick,
    /// in metres.
    fn pillars(&self, p: DVec3) -> impl Iterator<Item = (f64, f64)> + '_ {
        let q = p / BAYS;
        let base = q.floor();
        (0..27).filter_map(move |k| {
            let cell = base + DVec3::new(f64::from(k % 3), f64::from(k / 3 % 3), f64::from(k / 9))
                - DVec3::ONE;
            let lot = mix(lattice(
                self.seed ^ 0x9111,
                cell.x as i64,
                cell.y as i64,
                cell.z as i64,
            ));
            let r = |n: u64| unit(mix(lot ^ n));
            let at = (cell + DVec3::new(r(1), r(2), r(3))) * BAYS;
            // Only those whose cells the floor runs through.
            if (at.length() - self.radius).abs() > 0.5 * BAYS {
                return None;
            }
            let foot = at.normalize() * self.radius;
            let thick = 34.0 + 90.0 * r(4).powi(2);
            // (Not round: it bulges with what the noise is there.)
            Some((p.distance(foot), thick))
        })
    }

    /// Height over its sea, in metres, with nothing finer than `spacing`
    /// metres.
    pub fn floor(&self, direction: DVec3, spacing: f64) -> f64 {
        let p = direction * self.radius;
        let noise = |of: &Layers, wide: f64, salt: u64| {
            of.sum(self.seed ^ salt, p / wide, spacing / wide, |f| f)
                .value
        };
        // Broad: a third is under water, in long arms.
        let broad = noise(&SWELLS, 5_200.0, 0) + 0.10;
        let mut high = 150.0 * broad + 95.0 * broad.max(0.0).powi(2);
        // High land, with cliffs round it: what is left of older floors, two of
        // them one over the other. (A sheer edge would tear the ground's net:
        // it climbs within some tens of metres.)
        let old = crate::noise::value(p / 1_900.0, self.seed ^ 41)
            + 0.35 * crate::noise::value(p / 520.0, self.seed ^ 42)
            + 0.12 * crate::noise::value(p / 130.0, self.seed ^ 43);
        let dry = smooth(-10.0, 25.0, high);
        high += dry * (95.0 * smooth(0.10, 0.16, old) + 80.0 * smooth(0.30, 0.35, old));
        // Benches, where water has stood, at the tops of its beds, three to a
        // bench (`rock::BED`): as steps that waver.
        let step = 3.0 * crate::rock::BED;
        let waver = 5.0 * noise(&SWELLS, 420.0, 7);
        let t = (high + waver) / step;
        let share = smooth(0.62, 0.97, t - t.floor());
        let benches = (t.floor() + share) * step - waver;
        let stepped = smooth(-0.30, 0.10, crate::noise::value(p / 2_300.0, self.seed ^ 5));
        high += (benches - high) * 0.85 * stepped;
        // Clefts: narrow, winding, and where they run low, water in them.
        let cleft = crate::noise::value(p / 1_700.0, self.seed ^ 11)
            + 0.25 * crate::noise::value(p / 390.0, self.seed ^ 12);
        let near = 1.0 - (cleft.abs() / 0.045).min(1.0);
        high -= 75.0 * near * near * (3.0 - 2.0 * near) * smooth(2.0, 40.0, high);
        // Unevenness underfoot.
        high += 7.0 * noise(&ROUGH, 60.0, 21) * smooth(-30.0, 10.0, high).max(0.3);
        // Pillars, as the only thing that reaches the roof: a foot of rubble,
        // a waist, and on up.
        let bulge = 1.0
            + 0.35 * crate::noise::value(p / 70.0, self.seed ^ 31)
            + 0.15 * crate::noise::value(p / 19.0, self.seed ^ 32);
        for (far, thick) in self.pillars(p) {
            let far = far * bulge;
            if far > 4.0 * thick {
                continue;
            }
            let rubble = 0.55 * thick * (1.0 - far / (4.0 * thick)).max(0.0).powi(3);
            // (It widens to its foot, as whatever stands for long does.)
            let shaft = 2.2 * ROOF * smooth(2.1 * thick, 0.55 * thick, far).powf(2.6);
            high += rubble + shaft;
        }
        high
    }

    /// The same with how it changes with the direction. `spacing` in radii.
    pub fn height(&self, direction: DVec3, spacing: f64) -> Field {
        let metres = (spacing * self.radius).max(0.25);
        let own = self.floor(direction, metres);
        let step = 0.5 * metres / self.radius;
        let a = direction.any_orthonormal_vector();
        let b = direction.cross(a);
        let by =
            |way: DVec3| (self.floor((direction + way * step).normalize(), metres) - own) / step;
        Field {
            value: own,
            slope: a * by(a) + b * by(b),
        }
    }
}

/// What stands on a patch of its floor.
pub(crate) fn furnish(
    planet: &Planet,
    id: PatchId,
    spacing: f64,
    points: &[SurfacePoint],
    center: DVec3,
    plants: &mut Vec<Plant>,
) {
    let Some(cells) = crate::flora::cells_across(planet.radius, id) else {
        return;
    };
    if points.iter().all(|p| p.height < 0.0) {
        return;
    }
    let of = |on: Stand, storey: Storey| -> Vec<usize> {
        (0..KINDS.len())
            .filter(|k| KINDS[*k].on == on && KINDS[*k].storey == storey)
            .collect()
    };
    // Each storey has a lattice of its own: how wide its cells are, up to
    // what patches it is laid, and how often a cell has one.
    let storeys = [
        (Storey::Giant, 27.0, 64, 0.80),
        (Storey::Brush, 5.5, crate::flora::FULL_WITHIN, 0.70),
        (Storey::Herb, 1.9, crate::flora::HERBS_WITHIN, 0.75),
    ];
    for (n, (storey, wide, until, often)) in storeys.into_iter().enumerate() {
        if cells > until {
            continue;
        }
        // Cells of a whole power of two of a face, so that every level of
        // ground finds the same.
        let level = (std::f64::consts::FRAC_PI_2 * planet.radius / wide)
            .log2()
            .round() as u8;
        let (side, share) = if level >= id.level {
            (1u32 << (level - id.level), 1u32)
        } else {
            (1, 1 << (id.level - level))
        };
        let fungi = of(Stand::Deep, storey);
        let gems = match storey {
            Storey::Giant => of(Stand::Gypsum, Storey::Giant),
            Storey::Brush => of(Stand::Gypsum, Storey::Canopy),
            _ => Vec::new(),
        };
        for k in 0..side * side {
            // The cell by its number on the whole face, and where in it.
            let cell = [
                (id.x / share) * side + k % side,
                (id.y / share) * side + k / side,
            ];
            let mut lot = mix(lattice(
                planet.seed ^ 0xbe4e_a7b0 ^ (n as u64) << 32,
                i64::from(cell[0]),
                i64::from(cell[1]),
                id.face as i64,
            ));
            let mut roll = || {
                lot = mix(lot);
                unit(lot)
            };
            let there = [roll(), roll()].map(|r| (r * 1024.0) as u32);
            // Into the patch's own counting: 1024 parts to a cell.
            let of_patch = |axis: usize, first: u32| {
                let all =
                    (u64::from(cell[axis]) * 1024 + u64::from(there[axis])) * u64::from(share);
                let from = u64::from(first) * u64::from(side) * 1024;
                all.checked_sub(from)
                    .filter(|v| *v < u64::from(side) * 1024)
                    .map(|v| v as u32)
            };
            let (Some(i), Some(j)) = (of_patch(0, id.x), of_patch(1, id.y)) else {
                continue;
            };
            let up = id.direction(i, j, side * 1024);
            let p = up * planet.radius;
            // They stand in woods, with open ground between.
            let woods = crate::noise::value(p / 260.0, planet.seed ^ 0x77)
                + 0.5 * crate::noise::value(p / 61.0, planet.seed ^ 0x78);
            let gemmed = crate::noise::value(p / 340.0, planet.seed ^ 0x79);
            let is_gem = !gems.is_empty() && gemmed > 0.22 && roll() < 4.0 * (gemmed - 0.22);
            let chance = often * (0.06 + 0.94 * smooth(-0.30, 0.20, woods));
            if !is_gem && roll() > chance {
                continue;
            }
            let ground = planet.height(up, spacing);
            let steep = ground.slope.length() / planet.radius;
            if ground.value < 0.25 || steep > 0.75 || ground.value > 0.75 * ROOF {
                continue;
            }
            let from = if is_gem { &gems } else { &fungi };
            let which = crate::noise::value(p / 47.0, planet.seed ^ 0x7a ^ n as u64);
            let which = (0.5 + 0.8 * which + 0.35 * (roll() - 0.5)).clamp(0.0, 0.9999);
            let Some(&kind) = from.get((which * from.len() as f64) as usize) else {
                continue;
            };
            let grown = roll();
            // Here they have had room, and all the time there is.
            let more = match storey {
                Storey::Giant if is_gem => 1.0 + 1.6 * grown,
                Storey::Giant => 0.6 + 2.2 * grown.powi(3),
                Storey::Brush => 0.45 + 0.75 * grown,
                _ => 0.5 + 0.7 * grown,
            };
            let foot = up * (planet.radius + ground.value) - center;
            let tint = roll() as f32;
            plants.push(Plant {
                offset: (foot.as_vec3() - up.as_vec3() * 0.08 * more as f32).to_array(),
                height: KINDS[kind].tallest * more as f32,
                turn: (roll() * std::f64::consts::TAU) as f32,
                shape: (kind * VARIANTS + (roll() * (VARIANTS as f64 - 0.001)) as usize) as u16,
                row: OPEN_GROUND,
                warmth: 14.0,
                // (All of it in the dark: see `hollows::dim`.)
                rain: 8.6,
                tint,
                clad: false,
                far: false,
                stone: if is_gem {
                    [0; 4]
                } else {
                    crate::fruit::dressed(KINDS[kind].hues, p, kind as u64, roll() as f32)
                },
            });
        }
    }
    plants.sort_by_key(|p| p.shape);
}

impl Planet {
    /// The world beneath this one.
    pub fn beneath(&self) -> Self {
        Self::of_the_deep(
            self.seed,
            Beneath {
                seed: self.seed ^ 0x0bea_ea7b,
                radius: self.radius - DOWN,
            },
            // (Within a ball of one density the pull goes with the distance
            // from its middle: three kilometres change next to nothing.)
            self.gravity * (self.radius - DOWN) / self.radius,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn land() -> Beneath {
        Beneath {
            seed: 5,
            radius: 6.0e6,
        }
    }

    fn places(n: u32) -> impl Iterator<Item = DVec3> {
        (0..n).map(move |i| {
            let y = 1.0 - (2.0 * f64::from(i) + 1.0) / f64::from(n);
            let (s, c) = (f64::from(i) * 2.399_963).sin_cos();
            let r = (1.0 - y * y).sqrt();
            DVec3::new(r * c, y, r * s)
        })
    }

    #[test]
    fn there_is_land_and_water_and_something_holds_the_roof() {
        let land = land();
        let all: Vec<f64> = places(6000).map(|d| land.floor(d, 4.0)).collect();
        let share = |of: &dyn Fn(f64) -> bool| {
            all.iter().filter(|h| of(**h)).count() as f64 / all.len() as f64
        };
        let (wet, held) = (share(&|h| h < 0.0), share(&|h| h > ROOF));
        println!("wet {wet:.2}, pillars {held:.3}");
        assert!((0.2..0.6).contains(&wet), "{wet}");
        assert!((0.003..0.06).contains(&held), "{held}");
        // One walks on it: the open floor is no wall.
        let open = share(&|h| (0.0..0.5 * ROOF).contains(&h));
        assert!(open > 0.35, "{open}");
    }

    #[test]
    fn coarse_ground_is_the_same_ground() {
        let land = land();
        for d in places(300) {
            let (a, b) = (land.floor(d, 1.0), land.floor(d, 16.0));
            assert!((a - b).abs() < 30.0, "{a} {b}");
        }
    }
}
