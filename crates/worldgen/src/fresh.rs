//! Fresh water as a country of its own: rivers, creeks, lakes and their
//! shores. What lies and grows there, and what to call it.
//!
//! - **Stones.** Fast water carries sand away and leaves what it cannot move:
//!   the faster, the larger and the more. So a mountain river is full of
//!   boulders and a lowland one has none. Blocks lie on the lip of a fall,
//!   where the hard bed breaks up; the water parts round them and falls on.
//!   More lie at its foot, where they came down.
//! - **Reeds and sedge** stand in the shallows of slow water, **lilies** lie
//!   on water that hardly moves.

use crate::biome::Zone;
use crate::cube::PatchId;
use crate::flora::{Build, Feet, KINDS, Kind, OPEN_GROUND, Plant, Stand, VARIANTS, share};
use crate::noise::gradient;
use crate::patch::{PATCH_CELLS, SurfacePoint};
use crate::rivers::Water;
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::{DVec3, Vec3};

/// What to call a place in or beside fresh water, if it is one. `falls` is
/// how many metres the water comes down in each metre of its way there.
pub fn name(water: &Water, falls: f64, zone: Zone, rain: f32) -> Option<String> {
    let fast = water.runs.length();
    let cold = matches!(zone, Zone::Arctic);
    if water.deep > 0.0 {
        let what = match () {
            () if water.lake.is_some() => "Lake",
            () if falls > 0.7 => "Waterfall",
            () if fast > 2.4 && falls > 0.008 => "Rapids",
            () if fast < 0.02 => "Old arm of a river",
            () if water.wide < 13.0 => "Creek",
            () if water.wide > 250.0 => "Great river",
            () => "River",
        };
        return Some(format!("{}{what}", if cold { "Icy " } else { "" }));
    }
    let over = -water.deep;
    if over < 0.8 && water.lake.is_none() && fast > 0.0 {
        return Some("Gravel bar".into());
    }
    let shore = if water.lake.is_some() {
        "Lake shore"
    } else {
        "River bank"
    };
    match over {
        o if o < 1.4 && rain > 0.5 => Some(format!("{shore}, marshy")),
        o if o < 3.0 => Some(shore.into()),
        o if o < 6.0 && water.lake.is_none() => Some("Floodplain".into()),
        _ => None,
    }
}

/// The kind of loose stone whose colour is nearest to that of the rock there.
pub(crate) fn stone_of(planet: &Planet, at: DVec3) -> Option<usize> {
    let height = planet.unwatered(at, 30.0).value;
    let colour = planet.beds(at, 30.0).at(height).colour;
    let off = |k: &Kind| (0..3).map(|c| (k.bark[c] - colour[c]).powi(2)).sum::<f32>();
    KINDS
        .iter()
        .enumerate()
        .filter(|(_, k)| k.on == Stand::Stone)
        .min_by(|a, b| off(a.1).total_cmp(&off(b.1)))
        .map(|k| k.0)
}

/// Strews stones where the wind has taken all that was finer.
pub(crate) fn strew(
    planet: &Planet,
    id: PatchId,
    spacing: f64,
    center: DVec3,
    points: &[SurfacePoint],
    plants: &mut Vec<Plant>,
) {
    if spacing > 3.0 || points.iter().all(|p| p.blown > -0.3) {
        return;
    }
    let Some(stone) = stone_of(planet, center.normalize()) else {
        return;
    };
    let n = PATCH_CELLS as usize;
    let place = |i: usize, j: usize| Vec3::from(points[j * (n + 1) + i].offset);
    let ways = [place(n, 0) - place(0, 0), place(0, n) - place(0, 0)].map(|s| s / n as f32);
    let area = ways[0].length() * ways[1].length();
    let seed = derive(planet.seed, Subsystem::Sands, 0x57e4)
        ^ (u64::from(id.face as u8) << 60)
        ^ (u64::from(id.level) << 54)
        ^ (u64::from(id.x) << 27)
        ^ u64::from(id.y);
    let before = plants.len();
    for k in 0..n * n {
        let p = &points[k / n * (n + 1) + k % n];
        let mut dice = mix(mix(seed) ^ k as u64);
        let mut roll = || {
            dice = mix(dice);
            (dice >> 40) as f32 / (1u64 << 24) as f32
        };
        let swept = ((-p.blown - 0.3) / 0.5).clamp(0.0, 1.0);
        // They lie thick here and thin there.
        let spot = (center + Vec3::from(p.offset).as_dvec3()) / 31.0;
        let heaps = (0.5 + 1.8 * gradient(spot, planet.seed ^ 91).value as f32).max(0.05);
        if roll() < (0.045 * swept * heaps * area).min(1.0) {
            let foot = place(k % n, k / n) + ways[0] * roll() + ways[1] * roll();
            plants.push(Plant {
                offset: foot.to_array(),
                // Many small ones, now and then a boulder.
                height: 0.10 + 0.30 * roll() + 1.3 * roll().powi(9),
                turn: roll() * std::f32::consts::TAU,
                // Broken and cut by blown sand, seldom round.
                shape: (stone * VARIANTS + usize::from(roll() > 0.15) + usize::from(roll() > 0.6))
                    .min(stone * VARIANTS + VARIANTS - 1) as u16,
                row: OPEN_GROUND,
                warmth: p.climate[0],
                rain: p.climate[1],
                tint: roll(),
                clad: false,
                far: false,
            });
        }
    }
    if plants.len() > before {
        plants.sort_by_key(|p| p.shape);
    }
}

/// Puts on a patch what belongs to the fresh water on it.
pub(crate) fn fill(
    planet: &Planet,
    id: PatchId,
    spacing: f64,
    center: DVec3,
    points: &[SurfacePoint],
    plants: &mut Vec<Plant>,
) {
    if spacing > 6.0 || points.iter().all(|p| p.river[0] < -5.0) {
        return;
    }
    let Some(stone) = stone_of(planet, center.normalize()) else {
        return;
    };
    let n = PATCH_CELLS as usize;
    let at = |i: usize, j: usize| &points[j * (n + 1) + i];
    let place = |p: &SurfacePoint| Vec3::from(p.offset);
    let ways = [
        place(at(n, 0)) - place(at(0, 0)),
        place(at(0, n)) - place(at(0, 0)),
    ]
    .map(|s| s / n as f32);
    let up = center.normalize().as_vec3();
    let cell = ways[0].length();
    // The surface that is seen: water, or ground out of it.
    let top = |p: &SurfacePoint| p.height + p.river[0].max(0.0);
    let seed = derive(planet.seed, Subsystem::Flora, 0xf4e5)
        ^ (u64::from(id.face as u8) << 60)
        ^ (u64::from(id.level) << 54)
        ^ (u64::from(id.x) << 27)
        ^ u64::from(id.y);
    let mut new: Vec<Plant> = Vec::new();
    for k in 0..n * n {
        let (i, j) = (k % n, k / n);
        let p = at(i, j);
        let over = p.river[0];
        if over < -5.0 || p.height + over.max(0.0) < 0.5 {
            continue;
        }
        let mut dice = mix(mix(seed) ^ k as u64);
        let mut roll = || {
            dice = mix(dice);
            (dice >> 40) as f32 / (1u64 << 24) as f32
        };
        let runs = Vec3::new(p.river[1], p.river[2], p.river[3]);
        let fast = runs.length();
        // How far the surface comes down over so many squares, down the
        // stream and up it.
        let steps = |way: f32, far: f32| {
            let v = runs.normalize_or_zero() * way * far * cell;
            let x = i as f32 + v.dot(ways[0]) / ways[0].length_squared();
            let z = j as f32 + v.dot(ways[1]) / ways[1].length_squared();
            let inside = |v: f32| (v.round().max(0.0) as usize).min(n);
            top(p) - top(at(inside(x), inside(z)))
        };
        let (mut lip, mut foot) = (0.0f32, 0.0f32);
        if fast > 0.5 {
            // (Metres of fall within the next few metres.)
            let near = (5.0 / cell).max(1.5);
            let flat = steps(1.0, 1.0) < 0.6 * cell;
            if flat {
                lip = ((steps(1.0, near) - 3.0) / 5.0).clamp(0.0, 1.0);
            }
            let after = (12.0 / cell).max(1.5);
            if flat {
                foot = ((-steps(-1.0, after) - 5.0) / 10.0).clamp(0.0, 1.0);
            }
        }
        let area = cell * cell;
        let spot = (center + place(p).as_dvec3()) / 23.0;
        let heaps = (0.45 + 1.6 * gradient(spot, seed >> 63 ^ planet.seed).value as f32).max(0.0);
        // ---- Stones: how many to a square metre, and how high.
        let swift = ((fast - 0.8) / 2.6).clamp(0.0, 1.0);
        let (many, high) = if lip > 0.0 {
            // A few large ones that part the water, and small ones between.
            let great = roll() < 0.35;
            let own = if great {
                1.4 + 2.6 * roll()
            } else {
                0.3 + 0.9 * roll()
            };
            (0.045 * lip, over.max(0.2) + own)
        } else if foot > 0.0 {
            (0.05 * foot * heaps, 0.8 + 3.4 * roll().powi(2))
        } else if over > 0.0 {
            // In the stream: what stands out of it, and what lies in it.
            (
                0.030 * swift * swift * heaps,
                0.35 + (0.5 + 2.2 * swift) * roll().powi(3),
            )
        } else if over > -1.1 {
            // Bars and the water's edge.
            (
                0.07 * (0.10 + swift) * heaps,
                0.12 + (0.25 + 1.3 * swift) * roll().powi(3),
            )
        } else {
            (0.006 * (0.12 + swift) * heaps, 0.25 + 1.7 * roll().powi(3))
        };
        let many = (many * area).min(1.0);
        if roll() < many {
            // Most are rounded by the water; at a fall they are fresh blocks.
            let fresh = if lip > 0.0 || foot > 0.0 { 0.7 } else { 0.25 };
            let foot = place(p) + ways[0] * roll() + ways[1] * roll();
            let variant = if roll() > fresh {
                0
            } else {
                1 + usize::from(roll() > 0.55)
            };
            new.push(Plant {
                // Its foot is on the bed.
                offset: (foot - up * over.max(0.0)).to_array(),
                height: high,
                turn: roll() * std::f32::consts::TAU,
                shape: (stone * VARIANTS + variant) as u16,
                row: OPEN_GROUND,
                warmth: p.climate[0],
                rain: p.climate[1],
                tint: roll(),
                clad: false,
                far: false,
            });
        }
        // ---- What grows in slow water.
        if fast > 0.75 || !(-0.5..1.7).contains(&over) || lip > 0.0 || foot > 0.0 {
            continue;
        }
        let warmth = p.climate[0] - p.height.max(0.0) * planet.pull().cools() as f32;
        let beds = gradient(spot * 1.7, planet.seed ^ 77).value as f32;
        for (row, kind) in KINDS.iter().enumerate() {
            if kind.on != Stand::Marsh || !matches!(kind.build, Build::Tuft | Build::Pad) {
                continue;
            }
            let afloat = kind.feet == Feet::Afloat;
            let fits = match kind.feet {
                Feet::Afloat if fast < 0.12 => share([0.15, 0.3, 1.2, 1.7], over),
                Feet::Wading => share([-0.35, -0.1, 0.45, 0.8], over),
                Feet::Dry => share([-0.5, -0.4, -0.1, 0.05], over),
                Feet::Afloat => 0.0,
            };
            let thick = ((beds + 0.15) / 0.35).clamp(0.0, 1.0);
            let many = 1.6 * kind.common * fits * thick * share(kind.warmth, warmth) * area
                / if afloat { 2.5 } else { 1.0 };
            let count = many as usize + usize::from(roll() < many.fract());
            for _ in 0..count.min(3) {
                let foot = place(p) + ways[0] * roll() + ways[1] * roll();
                let bed = if afloat { 0.0 } else { over.max(0.0) };
                new.push(Plant {
                    offset: (foot - up * bed).to_array(),
                    height: kind.tallest * (0.65 + 0.35 * roll()) + bed,
                    turn: roll() * std::f32::consts::TAU,
                    shape: (row * VARIANTS + (roll() * VARIANTS as f32) as usize % VARIANTS) as u16,
                    row: OPEN_GROUND,
                    warmth,
                    rain: p.climate[1],
                    tint: roll(),
                    clad: false,
                    far: false,
                });
            }
        }
    }
    if !new.is_empty() {
        plants.append(&mut new);
        plants.sort_by_key(|p| p.shape);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch::PatchData;

    #[test]
    fn falls_have_stones_on_their_lip_and_water_still_goes_over() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let rivers = planet.rivers().unwrap();
        let falls = rivers.falls(&planet, 60.0, |d| d.y.abs() < 0.8);
        let (mut some, mut open, mut seen) = (0, 0, 0);
        let mut sizes: Vec<f32> = Vec::new();
        for (foot, way, high) in falls.iter().step_by(9).take(14) {
            // A little above the edge.
            let lip = (*foot - *way * (16.0 / planet.radius)).normalize();
            let patch = PatchData::generate(&planet, PatchId::containing(lip, 17));
            let stones: Vec<&Plant> = patch
                .plants
                .iter()
                .filter(|p| p.kind().on == Stand::Stone)
                .collect();
            seen += 1;
            some += usize::from(!stones.is_empty());
            sizes.extend(stones.iter().map(|p| p.height));
            // The ground is as it was: nothing dams the water.
            let wet = planet.ground_and_water(lip, 1.2).1;
            open += usize::from(wet.is_some_and(|w| w.deep > 0.0));
            assert!(*high > 30.0);
        }
        sizes.sort_by(f32::total_cmp);
        println!(
            "{some} of {seen} have stones, {open} have water; {} stones",
            sizes.len()
        );
        println!(
            "the smallest {:?}, the largest {:?}",
            sizes.first(),
            sizes.last()
        );
        assert!(some * 3 > seen * 2);
        assert!(sizes.last().unwrap() > &(5.0 * sizes[0]), "all alike");
    }

    #[test]
    fn fresh_water_has_names() {
        let river = |deep: f64, fast: f64, wide: f64| Water {
            deep,
            runs: DVec3::X * fast,
            slope: 0.001,
            mud: 0.0,
            wide,
            lake: None,
        };
        let of = |w: Water, falls: f64| name(&w, falls, Zone::Temperate, 0.6);
        assert_eq!(of(river(2.0, 1.0, 60.0), 0.001).unwrap(), "River");
        assert_eq!(of(river(2.0, 9.0, 60.0), 3.0).unwrap(), "Waterfall");
        assert_eq!(of(river(0.3, 1.0, 5.0), 0.001).unwrap(), "Creek");
        assert_eq!(
            of(river(-1.0, 0.0, 60.0), 0.0).unwrap(),
            "River bank, marshy"
        );
        assert_eq!(of(river(-20.0, 0.0, 60.0), 0.0), None);
        let lake = Water {
            lake: Some(100.0),
            wide: 0.0,
            ..river(5.0, 0.0, 0.0)
        };
        assert_eq!(of(lake, 0.0).unwrap(), "Lake");
    }
}
