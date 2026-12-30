//! Where on the sea floor what stands.
//!
//! As with the plants of the land, the processor decides, exactly, and any
//! patch can be worked out on its own. Every face of the planet is laid out
//! in fixed cells, one lattice for each of the three sizes. A cell holds one
//! candidate, whose place and lot follow from the cell alone. What ground it
//! lies on is read from the table of beds, by the same bands of the lie of
//! the land that the drawing code paints; which kind stands there is drawn
//! from those that live on that bed and bear the water at that depth.

use super::body::VARIANTS;
use super::dwellers::{DWELLERS, Size, kinds};
use super::medusa;
use super::{BEDS, amounts, warmth};
use crate::biome::{Climate, Cover};
use crate::cube::PatchId;
use crate::flora::{Plant, cells_across};
use crate::ground;
use crate::patch::{PATCH_CELLS, SurfacePoint};
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::{DVec3, Vec3};

/// For each size: its cells along one cell of the plants' lattice, about
/// 2.5 m; the share of cells taken on a bed that is full of life; and the
/// widest patch, in those cells, that still carries it.
const LATTICES: [(Size, i64, f32, u32); 3] = [
    (Size::Large, 1, 0.34, 64),
    (Size::Middle, 2, 0.42, 32),
    (Size::Small, 5, 0.46, 16),
];

/// How thick life stands on a cover, against the fullest.
fn fullness(cover: Cover, size: Size) -> f32 {
    use Cover::*;
    let small = size == Size::Small;
    match cover {
        Reef => 1.0,
        Kelp => {
            if small {
                0.55
            } else {
                1.0
            }
        }
        Seagrass => 2.0,
        Wrack | ShellBed => 1.4,
        Maerl => 1.5,
        Vents => 1.5,
        ColdSeep => 0.8,
        GlowGarden | PolarGarden | ColdCoral => 0.9,
        SpongeGarden => 0.65,
        PenField => 0.45,
        SeaRock => 0.5,
        Ooze | Nodules => 0.10,
        _ => 0.16,
    }
}

/// What lives on a patch of the sea floor. `shape` of each counts its row in
/// [`DWELLERS`] times [`VARIANTS`], plus the variant; `warmth` holds its
/// depth in metres, and `rain` how it gives light (`dwellers::Glow`).
pub fn stand(planet: &Planet, id: PatchId, center: DVec3, points: &[SurfacePoint]) -> Vec<Plant> {
    let (seed, radius) = (planet.seed, planet.radius);
    let Some(cells) = cells_across(radius, id) else {
        return Vec::new();
    };
    if points.iter().all(|p| p.height > -0.3) {
        return Vec::new();
    }
    let world = seed;
    // The warmth is the sea's own, not the air's that the ground carries.
    let warm = super::heat::Table::of(planet);
    let n = PATCH_CELLS as usize;
    let mut out = Vec::new();
    // Covers are read at every eighth point: they change over kilometres.
    const COARSE: usize = 8;
    let across = n / COARSE + 1;
    struct Region {
        air: Climate,
        amounts: Vec<f32>,
        bands: Vec<(f32, f32)>,
    }
    let regions: Vec<Option<Region>> = (0..across * across)
        .map(|k| {
            let p = &points[(k / across) * COARSE * (n + 1) + (k % across) * COARSE];
            let up = (center + Vec3::from(p.offset).as_dvec3())
                .normalize()
                .as_vec3();
            let slope = 1.0
                - Vec3::from(p.normal)
                    .normalize_or(up)
                    .dot(up)
                    .clamp(0.0, 1.0);
            let steep = ((slope - 0.05) / 0.15).clamp(0.0, 1.0);
            let air = Climate {
                warmth: warm.at(up.as_dvec3()),
                rain: p.climate[1],
                strange: p.climate[2],
                crystal: p.climate[3],
                pocket: p.climate[4],
                kind: p.climate[5],
            };
            let amounts = amounts(air, (-p.height).max(0.0), steep);
            Some(Region {
                air,
                bands: ground::bands_of(BEDS, &amounts),
                amounts,
            })
        })
        .collect();

    for (lattice, (size, fine, taken, widest)) in LATTICES.iter().enumerate() {
        if cells > *widest {
            continue;
        }
        let wide = i64::from(cells) * fine;
        let seed = derive(seed, Subsystem::Flora, 0x5ea0 + lattice as u64);
        let first = (i64::from(id.x) * wide, i64::from(id.y) * wide);
        for y in 0..wide {
            for x in 0..wide {
                let mut dice = mix(seed
                    ^ mix(((id.face as u64) << 60)
                        ^ (((first.0 + x) as u64) << 30)
                        ^ (first.1 + y) as u64));
                let mut roll = || {
                    dice = mix(dice.wrapping_add(0x9e37_79b9_7f4a_7c15));
                    (dice >> 40) as f32 / (1u64 << 24) as f32
                };
                let lot = roll();
                if lot > taken * 2.0 {
                    // No bed is that full.
                    continue;
                }
                let (px, py) = (x as f32 + 0.1 + 0.8 * roll(), y as f32 + 0.1 + 0.8 * roll());
                let gx = (px / wide as f32 * n as f32).clamp(0.0, n as f32 - 0.001);
                let gy = (py / wide as f32 * n as f32).clamp(0.0, n as f32 - 0.001);
                let (cx, cy) = (gx as usize, gy as usize);
                let (fx, fy) = (gx - cx as f32, gy - cy as f32);
                let blend = |of: &dyn Fn(&SurfacePoint) -> f32| {
                    let at = |a: usize, b: usize| of(&points[(cy + b) * (n + 1) + cx + a]);
                    (at(0, 0) * (1.0 - fx) + at(1, 0) * fx) * (1.0 - fy)
                        + (at(0, 1) * (1.0 - fx) + at(1, 1) * fx) * fy
                };
                let height = blend(&|p| p.height);
                if height > -0.25 {
                    continue;
                }
                let depth = -height;
                let level = Vec3::new(
                    blend(&|p| p.offset[0]),
                    blend(&|p| p.offset[1]),
                    blend(&|p| p.offset[2]),
                );
                let there = center + level.as_dvec3();
                // (The points of the patch lie on the water, and those beside it on
                // the land: by a steep shore that is some way up.)
                let over = blend(&|p| p.height.max(0.0));
                let near = |g: f32| ((g / COARSE as f32).round() as usize).min(across - 1);
                let Some(region) = &regions[near(gy) * across + near(gx)] else {
                    continue;
                };
                // Which bed takes this spot. The pattern lies on the floor's
                // place at sea level, as in the drawing code.
                let spot = there.rem_euclid(DVec3::splat(1024.0)).as_vec3();
                let lie = ground::lie_of_the_land(spot);
                let bed = region
                    .bands
                    .iter()
                    .zip(&region.amounts)
                    .position(|(b, a)| *a > 0.002 && lie >= b.0 && lie < b.0 + b.1);
                let cover = bed.and_then(|b| BEDS[b].cover).unwrap_or(Cover::SeaFloor);
                if lot > taken * fullness(cover, *size) {
                    continue;
                }
                let water = warmth(region.air.warmth, depth);
                let fits: Vec<(usize, f32)> = DWELLERS
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.size == *size && d.on(cover) > 0.0)
                    .map(|(k, d)| {
                        let grove = ground::grove(spot, 200.0 + k as f32);
                        (
                            k,
                            d.on(cover)
                                * d.suits(water, region.air.rain, depth)
                                * (0.12 + 0.88 * grove * grove),
                        )
                    })
                    .filter(|f| f.1 > 0.01)
                    .collect();
                let total: f32 = fits.iter().map(|f| f.1).sum();
                // Where little suits, little stands.
                if roll() > total * 3.0 {
                    continue;
                }
                let mut draw = roll() * total;
                let Some(&(k, _)) = fits.iter().find(|f| {
                    draw -= f.1;
                    draw <= 0.0
                }) else {
                    continue;
                };
                let d = &DWELLERS[k];
                // Weeds reach for the light but not out of the water.
                let grown = d.tallest * (0.45 + 0.55 * roll().sqrt());
                let tall = if d.is_animal() {
                    grown.min(depth * 0.8)
                } else {
                    grown.min(depth * 0.96)
                };
                if tall < 0.2 * d.tallest && tall < 1.0 {
                    continue;
                }
                let up = there.normalize().as_vec3();
                out.push(Plant {
                    offset: (level + up * (height - over)).to_array(),
                    height: tall,
                    turn: roll() * std::f32::consts::TAU,
                    shape: (k * VARIANTS + (roll() * VARIANTS as f32) as usize % VARIANTS) as u16,
                    row: 0,
                    warmth: depth,
                    rain: d.glow_in(world, k) as u8 as f32,
                    tint: roll(),
                    clad: false,
                    far: false,
                    stone: [0; 4],
                });
            }
        }
    }
    out.sort_by_key(|p| p.shape);
    out
}

/// Metres along the side of the cells that swimmers are drawn from.
const ROAM: f64 = 9.0;

/// What swims within `reach` metres of an eye under water: jellyfish and the
/// like. The sea is laid out in cubes; each may hold one, which follows from
/// the cube alone, so the same ones are met again. They drift about their
/// place as they are drawn. `offset` counts from the eye.
pub fn swimmers(planet: &Planet, eye: DVec3, reach: f64) -> Vec<Plant> {
    let up = eye.normalize();
    let air = super::climate_of(planet, up);
    let seed = derive(planet.seed, Subsystem::Flora, 0x5eaf);
    let known = DWELLERS.len();
    let swim: Vec<(usize, f32)> = kinds()
        .iter()
        .enumerate()
        .filter(|(k, d)| {
            d.size == Size::Swims && (*k < known || medusa::lives_in(planet.seed, k - known))
        })
        .map(|(k, d)| (k, d.on(Cover::SeaFloor)))
        .collect();
    let first = ((eye - reach) / ROAM).floor();
    let many = (2.0 * reach / ROAM).ceil() as i64 + 1;
    let mut out = Vec::new();
    for k in 0..many * many * many {
        let cell = first
            + DVec3::new(
                (k % many) as f64,
                (k / many % many) as f64,
                (k / many / many) as f64,
            );
        let mut dice = mix(seed
            ^ mix(cell.x as i64 as u64)
            ^ mix(cell.y as i64 as u64).rotate_left(21)
            ^ mix(cell.z as i64 as u64).rotate_left(42));
        let mut roll = || {
            dice = mix(dice.wrapping_add(0x9e37_79b9_7f4a_7c15));
            (dice >> 40) as f32 / (1u64 << 24) as f32
        };
        let lot = roll();
        // Few cubes hold anything; more where there is more to eat. But here
        // and there jellies have gathered or budded into a bloom, nearly all
        // of one kind.
        let large = (cell / 7.0).floor();
        let swarm = mix(seed
            ^ mix(large.x as i64 as u64 ^ 0x626c_6f6f)
            ^ mix(large.y as i64 as u64).rotate_left(17)
            ^ mix(large.z as i64 as u64).rotate_left(39));
        let blooms = swarm.is_multiple_of(9);
        if lot > (0.03 + 0.09 * air.rain) * if blooms { 5.0 } else { 1.0 } {
            continue;
        }
        let at = (cell + DVec3::new(roll().into(), roll().into(), roll().into())) * ROAM;
        if at.distance(eye) > reach {
            continue;
        }
        let depth = (planet.radius - at.length()) as f32;
        let floor = -planet.height(at.normalize(), 8.0).value as f32;
        if depth < 0.6 || floor < 2.5 {
            continue;
        }
        let water = warmth(air.warmth, depth);
        let fits: Vec<(usize, f32)> = swim
            .iter()
            .map(|(k, common)| {
                let d = &kinds()[*k];
                (*k, common * d.suits(water, air.rain, depth))
            })
            .collect();
        let total: f32 = fits.iter().map(|f| f.1).sum();
        if roll() > total * 1.5 {
            continue;
        }
        let mut draw = roll() * total;
        if blooms && roll() < 0.85 {
            draw = (swarm >> 40) as f32 / (1u64 << 24) as f32 * total;
        }
        let Some(&(k, _)) = fits.iter().find(|f| {
            draw -= f.1;
            draw <= 0.0 && f.1 > 0.0
        }) else {
            continue;
        };
        let d = &kinds()[k];
        let tall = (d.tallest * (0.45 + 0.55 * roll())).min(floor * 0.8);
        if tall < 0.12 * d.tallest {
            continue;
        }
        // Its place is its lower end. All of it has to fit into the water.
        let low =
            (depth + tall * 0.5).clamp(tall * 1.15 + 0.3, (floor - 0.6).max(tall * 1.15 + 0.3));
        out.push(Plant {
            offset: (at.normalize() * (planet.radius - f64::from(low)) - eye)
                .as_vec3()
                .to_array(),
            height: tall,
            turn: roll() * std::f32::consts::TAU,
            shape: (k * VARIANTS + (roll() * VARIANTS as f32) as usize % VARIANTS) as u16,
            row: 0,
            warmth: low,
            rain: d.glow_in(planet.seed, k) as u8 as f32,
            tint: roll(),
            clad: false,
            far: false,
            stone: [0; 4],
        });
    }
    out.sort_by_key(|p| p.shape);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch::PatchData;
    use crate::terrain::Planet;
    use std::collections::BTreeMap;

    fn planet() -> &'static Planet {
        static EARTH: std::sync::OnceLock<Planet> = std::sync::OnceLock::new();
        EARTH.get_or_init(|| Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH))
    }

    /// Looks over the sea for places where a cover lies thick.
    fn places(want: Cover, most: usize) -> Vec<DVec3> {
        let mut found = Vec::new();
        for k in 0..150_000 {
            let y = 1.0 - 2.0 * (f64::from(k) + 0.5) / 150_000.0;
            let turn = f64::from(k) * 2.399_963_229_728_653;
            let r = (1.0 - y * y).sqrt();
            let d = DVec3::new(r * turn.cos(), y, r * turn.sin());
            let h = planet().height(d, 500.0).value as f32;
            if h > -0.5 {
                continue;
            }
            let air = crate::sea::climate_of(planet(), d);
            let bed = BEDS
                .iter()
                .position(|b| b.cover == Some(want))
                .expect("a bed");
            if amounts(air, -h, 0.0)[bed] > 0.7 * BEDS[bed].most {
                found.push(d);
                if found.len() == most {
                    break;
                }
            }
        }
        found
    }

    fn finest(d: DVec3) -> PatchId {
        let mut level = 0;
        while cells_across(planet().radius, PatchId::containing(d, level)).is_none_or(|c| c > 16) {
            level += 1;
        }
        PatchId::containing(d, level)
    }

    #[test]
    fn every_bed_is_lived_on_by_its_own() {
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        for bed in BEDS {
            let cover = bed.cover.expect("a name");
            if cover == Cover::SeaRock {
                continue;
            }
            let mut here: BTreeMap<&str, usize> = BTreeMap::new();
            let found = places(cover, 10);
            assert!(!found.is_empty(), "{}", bed.name);
            for d in &found {
                let patch = PatchData::generate(planet(), finest(*d));
                assert!(patch.plants.is_empty() || patch.points.iter().any(|p| p.height > -2.0));
                for p in &patch.life {
                    let kind = &kinds()[usize::from(p.shape) / VARIANTS];
                    *here.entry(kind.name).or_insert(0) += 1;
                    *seen.entry(kind.name).or_insert(0) += 1;
                    // Nothing stands out of the water, or on dry land.
                    assert!(
                        p.warmth > 0.2 && p.height < p.warmth.max(0.5),
                        "{}",
                        kind.name
                    );
                    let at = patch.center + Vec3::from(p.offset).as_dvec3();
                    let off = at.length() - (planet().radius - f64::from(p.warmth));
                    assert!(off.abs() < 0.3, "{} floats by {off}", kind.name);
                }
            }
            let mut list: Vec<_> = here.into_iter().collect();
            list.sort_by_key(|l| std::cmp::Reverse(l.1));
            println!(
                "{} ({} places, first {:.5}): {list:?}",
                bed.name,
                found.len(),
                found[0]
            );
            assert!(list.len() >= 2, "{} is empty", bed.name);
        }
        let missing: Vec<&str> = DWELLERS
            .iter()
            .filter(|d| d.size != Size::Swims)
            .map(|d| d.name)
            .filter(|n| !seen.contains_key(n))
            .collect();
        println!(
            "{} of {} kinds met; not met: {missing:?}",
            seen.len(),
            DWELLERS.len()
        );
        assert!(missing.len() * 5 < DWELLERS.len());
    }

    /// Swimmers keep to the water, are met again from a little further on,
    /// and none of the sunlit ones live in the deep.
    #[test]
    fn what_swims_stays_in_the_water() {
        let d = places(Cover::Kelp, 1)[0];
        let floor = -planet().height(d, 8.0).value;
        let eye = d * (planet().radius - floor * 0.5);
        let start = std::time::Instant::now();
        let here = swimmers(planet(), eye, 60.0);
        println!(
            "{} swim there, over {floor:.0} m, found in {:.1} ms",
            here.len(),
            start.elapsed().as_secs_f64() * 1000.0
        );
        assert!(!here.is_empty());
        let on = eye + d.any_orthonormal_vector() * 6.0;
        let there = swimmers(planet(), on, 60.0);
        let mut again = 0;
        for p in &here {
            let at = eye + Vec3::from(p.offset).as_dvec3();
            let low = planet().radius - at.length();
            assert!(low > f64::from(p.height) * 0.9 && low < floor + 30.0);
            again += usize::from(there.iter().any(|q| {
                (on + Vec3::from(q.offset).as_dvec3()).distance(at) < 0.05 && q.shape == p.shape
            }));
        }
        assert!(again * 10 > here.len() * 7, "{again} of {}", here.len());
        let deep = places(Cover::Ooze, 1)[0];
        let floor = -planet().height(deep, 8.0).value;
        for p in swimmers(planet(), deep * (planet().radius - floor + 20.0), 60.0) {
            let kind = &kinds()[usize::from(p.shape) / VARIANTS];
            assert!(kind.depth[3] > 2000.0, "{}", kind.name);
        }
    }

    #[test]
    fn the_same_every_time_and_quick() {
        let d = places(Cover::Reef, 1)[0];
        let id = finest(d);
        let a = PatchData::generate(planet(), id);
        let start = std::time::Instant::now();
        let again = stand(planet(), id, a.center, &a.points);
        println!(
            "{} on a patch of {} cells, in {:.1} ms",
            again.len(),
            cells_across(planet().radius, id).expect("cells"),
            start.elapsed().as_secs_f64() * 1000.0
        );
        assert_eq!(a.life, again);
        assert!(!again.is_empty());
    }
}
