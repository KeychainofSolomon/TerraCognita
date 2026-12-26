//! What stands, hangs and lies in caves, each by what made the cave
//! (`caves.rs`).
//!
//! - Where water drips through lime it leaves some of it at the roof and
//!   some on the floor: stones that hang, and stones that stand under them.
//! - Where sour water came from below, gypsum: blades and sheaves on the
//!   floor, and in the great halls beams many metres long.
//! - In veins of the old floor, quartz; in old tubes of lava, glass.
//! - Where it never thaws, ice.
//!
//! All of it is drawn as plants are, and knows that no light comes there.

use crate::caves::{Cause, Cave};
use crate::flora::{Build, KINDS, OPEN_GROUND, Plant, Stand, Storey, VARIANTS};
use crate::ground::LAYERS;
use crate::noise::gradient;
use crate::patch::SurfacePoint;
use crate::seed::mix;
use crate::terrain::Planet;
use glam::{DVec3, Vec3};

/// Rain and darkness in one number: whole eighths of darkness, and the rain
/// as the rest. `fs_plant` takes them apart again.
fn dim(rain: f32, dark: f64) -> f32 {
    (dark * 8.0).round() as f32 + rain.clamp(0.0, 0.98)
}

/// The kinds that stand on a sort of ground, with the row of the ground
/// table that gives them their colours.
fn kinds_on(stand: Stand) -> Vec<(usize, u8)> {
    let row = match stand {
        Stand::Gypsum => "gypsum blades",
        Stand::Quartz => "quartz spires, on heights",
        Stand::Frost => "frost needles",
        Stand::Glass => "glass barrens",
        _ => "",
    };
    let row = LAYERS
        .iter()
        .position(|l| !row.is_empty() && l.name == row)
        .map_or(OPEN_GROUND, |k| k as u8);
    KINDS
        .iter()
        .enumerate()
        .filter(|(_, k)| k.on == stand)
        .map(|(k, _)| (k, row))
        .collect()
}

/// Puts into a tile of a cave what belongs there. `points` are its skin's.
pub(crate) fn furnish(
    planet: &Planet,
    cave: &Cave,
    center: DVec3,
    points: &[SurfacePoint],
    tile: usize,
) -> Vec<Plant> {
    let up = cave.ways[2].as_vec3();
    let (stands, hangs, crystal) = match cave.cause {
        Cause::Water => (kinds_on(Stand::Drip), kinds_on(Stand::Hang), Vec::new()),
        Cause::Below => (Vec::new(), Vec::new(), kinds_on(Stand::Gypsum)),
        Cause::Veins => (Vec::new(), Vec::new(), kinds_on(Stand::Quartz)),
        Cause::Lava => (Vec::new(), Vec::new(), kinds_on(Stand::Glass)),
        Cause::Frost => (Vec::new(), kinds_on(Stand::Hang), kinds_on(Stand::Frost)),
    };
    // (Of two in a row, the first is lime and the second ice.)
    let icy = usize::from(cave.cause == Cause::Frost);
    let (stone, colour) = crate::boulders::stone_of(planet, cave.origin.normalize());
    let mut all = Vec::new();
    for (k, p) in points.iter().enumerate() {
        // (Nor in a gouge.)
        if p.parent_offset[1] < 1.95 || p.blown > 0.0 {
            continue;
        }
        let mut dice = mix(mix(u64::from(cave.id.x) << 32 ^ u64::from(cave.id.y))
            ^ (tile as u64) << 40
            ^ k as u64);
        let mut roll = || {
            dice = mix(dice);
            (dice >> 40) as f32 / (1u64 << 24) as f32
        };
        let first = roll();
        // (Points of a fine skin lie closer.)
        let first = first / (cave.cell / 0.8).powi(2) as f32;
        if first > 0.35 {
            continue;
        }
        let pos = center + Vec3::from(p.offset).as_dvec3();
        let here = cave.local(pos);
        let air = cave.air(here + DVec3::Z * 0.5 * f64::from(Vec3::from(p.normal).dot(up)));
        if air.way < (5.0 * cave.bore).min(12.0) || air.way == f64::MAX {
            continue;
        }
        let faces = Vec3::from(p.normal).dot(up);
        let heaps = gradient(here / 9.0, u64::from(cave.id.x) ^ 5).value as f32;
        let (hall, high) = ((air.half / 5.0).min(1.5) as f32, air.high as f32);
        let mut put = |(kind, row): (usize, u8), height: f32, lot: [f32; 3], sunk: f32| {
            all.push(Plant {
                offset: (Vec3::from(p.offset) - up * sunk).to_array(),
                height,
                turn: lot[0] * std::f32::consts::TAU,
                shape: (kind * VARIANTS + ((lot[1] * VARIANTS as f32) as usize).min(VARIANTS - 1))
                    as u16,
                row,
                warmth: p.climate[0],
                rain: dim(p.climate[1], cave.fades(air.way)),
                tint: lot[2],
                clad: false,
                far: false,
                stone: if kind == stone { colour } else { [0; 4] },
            });
        };
        if faces > 0.80 {
            // ---- The floor.
            let thick = (0.30 + 1.6 * heaps).max(0.0);
            let many = match cave.cause {
                Cause::Water => 0.10 * thick,
                Cause::Below => 0.16 * thick * hall,
                Cause::Veins => 0.34 * (0.6 + heaps).clamp(0.0, 1.0),
                Cause::Frost => 0.20 * thick,
                Cause::Lava => 0.02 * thick,
            };
            if first < many {
                if let Some(own) = stands.get(icy) {
                    let tall = (0.25 + 1.9 * roll().powi(3) * hall.max(0.5)).min(0.6 * high);
                    put(*own, tall, [roll(), roll(), roll()], 0.0);
                } else if !crystal.is_empty() {
                    // Beams only where there is room for them.
                    let fits: Vec<_> = crystal
                        .iter()
                        .filter(|(k, _)| KINDS[*k].storey != Storey::Giant || air.half > 5.0)
                        .collect();
                    let own = *fits[((roll() * fits.len() as f32) as usize).min(fits.len() - 1)];
                    let kind = &KINDS[own.0];
                    let giant = kind.storey == Storey::Giant;
                    if giant && roll() > 0.30 {
                        continue;
                    }
                    let tall = kind.tallest * (0.25 + 0.75 * roll().powi(2));
                    put(own, tall.min(0.8 * high), [roll(), roll(), roll()], 0.05);
                }
            } else if first < many + 0.012 {
                // What has fallen from the roof.
                put(
                    (stone, OPEN_GROUND),
                    0.12 + 0.9 * roll().powi(4),
                    [roll(), 0.4 + 0.6 * roll(), roll()],
                    0.0,
                );
            }
        } else if faces < -0.70 && !hangs.is_empty() {
            // ---- The roof.
            let thick = (0.35 + 1.7 * heaps).max(0.0);
            if first < 0.17 * thick {
                let own = hangs[icy.min(hangs.len() - 1)];
                let long = (0.20 + 2.2 * roll().powi(4) * hall.max(0.4)).min(0.45 * high);
                put(own, long, [roll(), roll(), roll()], 0.0);
            }
        }
    }
    all.retain(|p| p.kind().build != Build::Stone || p.height > 0.1);
    all.sort_by_key(|p| p.shape);
    all
}
