//! What lives on the water under a desert (`aquifer.rs`): palms and scrub in
//! a ring about an oasis, and thorn trees out on the plain, standing far
//! apart, wherever their roots still reach it.
//!
//! (Reeds in the shallows come with all fresh water: `fresh.rs`.)

use crate::cube::PatchId;
use crate::flora::{KINDS, OPEN_GROUND, Plant, Stand, VARIANTS};
use crate::noise::gradient;
use crate::patch::{PATCH_CELLS, SurfacePoint};
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::{DVec3, Vec3};

/// Metres down to which a thorn tree's roots go.
const ROOTS: f64 = 34.0;

pub(crate) fn plant(
    planet: &Planet,
    id: PatchId,
    spacing: f64,
    center: DVec3,
    points: &[SurfacePoint],
    plants: &mut Vec<Plant>,
) {
    if spacing > 12.0 || points.iter().all(|p| p.height < 1.0) {
        return;
    }
    let Some(sands) = planet.sands() else {
        return;
    };
    let middle = center.normalize();
    let Some(down) = sands.down(middle) else {
        return;
    };
    let oasis = sands
        .oasis(middle)
        .is_some_and(|_| points.iter().any(|p| p.river[0] > -6.0));
    // Only where the wind has had its way: not in green country.
    let bare = points.iter().any(|p| p.blown.abs() > 0.2);
    if !oasis && (down > ROOTS || !bare) {
        return;
    }
    let of = |name: &str| {
        KINDS
            .iter()
            .position(|k| k.on == Stand::Oasis && k.name == name)
    };
    let (Some(palm), Some(scrub), Some(thorn)) =
        (of("date palm"), of("palm scrub"), of("umbrella thorn"))
    else {
        return;
    };
    let n = PATCH_CELLS as usize;
    let place = |i: usize, j: usize| Vec3::from(points[j * (n + 1) + i].offset);
    let ways = [place(n, 0) - place(0, 0), place(0, n) - place(0, 0)].map(|s| s / n as f32);
    let area = ways[0].length() * ways[1].length();
    let seed = derive(planet.seed, Subsystem::Flora, 0x0a5e)
        ^ (u64::from(id.face as u8) << 60)
        ^ (u64::from(id.level) << 54)
        ^ (u64::from(id.x) << 27)
        ^ u64::from(id.y);
    let up = middle.as_vec3();
    let before = plants.len();
    for k in 0..n * n {
        let p = &points[k / n * (n + 1) + k % n];
        let mut dice = mix(mix(seed) ^ k as u64);
        let mut roll = || {
            dice = mix(dice);
            (dice >> 40) as f32 / (1u64 << 24) as f32
        };
        let over = -p.river[0];
        let steep = 1.0 - Vec3::from(p.normal).dot(up);
        if steep > 0.10 || p.height < 2.0 {
            continue;
        }
        let spot = center + Vec3::from(p.offset).as_dvec3();
        let grove = gradient(spot / 34.0, planet.seed ^ 0x9a1).value as f32;
        let mut put = |kind: usize, tall: f32, lot: [f32; 5]| {
            let foot = place(k % n, k / n) + ways[0] * lot[0] + ways[1] * lot[1];
            plants.push(Plant {
                offset: foot.to_array(),
                height: KINDS[kind].tallest * tall,
                turn: lot[2] * std::f32::consts::TAU,
                shape: (kind * VARIANTS + ((lot[3] * VARIANTS as f32) as usize).min(VARIANTS - 1))
                    as u16,
                row: OPEN_GROUND,
                warmth: p.climate[0],
                rain: 0.42,
                tint: lot[4],
                clad: false,
                far: false,
                stone: [0; 4],
            });
        };
        if oasis && (0.25..6.5).contains(&over) {
            // Thick at the water, thinner up the sand, in groves.
            let near = 1.0 - ((over - 0.8) / 5.7).clamp(0.0, 1.0);
            let thick = near * near * (0.55 + 1.7 * grove).max(0.06);
            if roll() < (0.050 * thick * area).min(0.95) {
                let tall = 0.45 + 0.55 * roll();
                put(scrub, tall, [roll(), roll(), roll(), roll(), roll()]);
            }
            if roll() < (0.013 * thick * area).min(0.9) {
                let tall = 0.42 + 0.58 * roll().sqrt();
                put(palm, tall, [roll(), roll(), roll(), roll(), roll()]);
            }
        } else if down < ROOTS && p.blown < 0.35 && over > 6.5 {
            let reach = (1.0 - down / ROOTS) as f32;
            if roll() < 0.00045 * reach * (0.6 + 1.6 * grove).max(0.0) * area {
                let tall = 0.40 + 0.60 * roll();
                put(thorn, tall, [roll(), roll(), roll(), roll(), roll()]);
            }
        }
    }
    if plants.len() > before {
        plants.sort_by_key(|p| p.shape);
    }
}
