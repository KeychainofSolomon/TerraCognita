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

/// How thickly fungi stand at a place in a cave where they can live, from 0
/// to 1: in drifts. (Whether they can, `countries.rs` knows.)
pub fn overgrown(cave: &Cave, here: DVec3) -> f32 {
    let drift = gradient(here / 13.0, u64::from(cave.id.y) ^ 0xf9).value as f32;
    ((drift + 0.14) * 3.4).clamp(0.0, 1.0)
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
    let above = cave.above;
    // What of the country outside can live under a fallen roof.
    let green = |storeys: &[Storey], builds: &[Build], on: Stand| -> Vec<usize> {
        let within = |s: [f32; 4], x: f64| (f64::from(s[1])..=f64::from(s[2])).contains(&x);
        (0..KINDS.len())
            .filter(|k| {
                let kind = &KINDS[*k];
                kind.on == on
                    && storeys.contains(&kind.storey)
                    && builds.contains(&kind.build)
                    && within(kind.warmth, above.mean)
                    && within(kind.rain, above.rain)
            })
            .collect()
    };
    let (woods, bushes, herbs) = if cave.halls.iter().any(|h| h.shape.open) {
        (
            green(
                &[Storey::Canopy, Storey::Under],
                &[Build::Grown, Build::Whorled],
                Stand::Trees,
            ),
            green(
                &[Storey::Brush],
                &[Build::Bush, Build::Rosette],
                Stand::Floor,
            ),
            green(
                &[Storey::Herb],
                &[Build::Rosette, Build::Tuft],
                Stand::Floor,
            ),
        )
    } else {
        Default::default()
    };
    // In a row: lime, ice, and what hangs where it is sour and slimy.
    let (stands_all, hangs_all) = (kinds_on(Stand::Drip), kinds_on(Stand::Hang));
    let quartz = kinds_on(Stand::Quartz);
    let (sours, slimes) = (kinds_on(Stand::Sour), kinds_on(Stand::Slime));
    // (Of two in a row, the first is lime and the second ice.)
    let icy = usize::from(cave.cause == Cause::Frost);
    // Gypsum grows to beams where water stood still for a million years just
    // under the 58 degrees at which one sulphate turns into the other: so in
    // Naica at 54 to 58, eleven metres long. Colder or washed, it stays small.
    let giants = {
        let mid = cave.local(center);
        let warm = cave.warmth(planet, mid, cave.air(mid).flow);
        ((-((warm - 55.0) / 7.0).powi(2)).exp() * crate::caves::smooth(80.0, 300.0, -mid.z)) as f32
    };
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
        let dice_at = dice;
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
        // (Nor under water.)
        if air.way < (5.0 * cave.bore).min(12.0) || air.way == f64::MAX || cave.under_water(here) {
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
        // Fungi of the dark: in drifts, each of one kind or two, where the
        // rock is damp. Not in ice, and few on young lava.
        let place = cave.place(here, &air);
        let grows = overgrown(cave, here) * place.fungi() as f32;
        // (Dice of its own, so that what stood here before still does.)
        let mut own = mix(dice_at ^ 0xf09a);
        let mut lot = || {
            own = mix(own);
            (own >> 40) as f32 / (1u64 << 24) as f32
        };
        let wall = faces > -0.35 && faces < 0.45;
        let chance = lot() / (cave.cell / 0.8).powi(2) as f32;
        let storey = match () {
            () if wall && chance < 0.12 * grows => Some(Storey::Under),
            () if faces < 0.80 => None,
            () if chance < 0.008 * grows && high > 6.0 => Some(Storey::Giant),
            () if chance < 0.11 * grows => Some(Storey::Brush),
            () if chance < 0.30 * grows => Some(Storey::Herb),
            () => None,
        };
        if let Some(storey) = storey {
            let fits: Vec<usize> = KINDS
                .iter()
                .enumerate()
                .filter(|(_, k)| k.on == Stand::Deep && k.storey == storey)
                .map(|(k, _)| k)
                .collect();
            // Which kind, follows the drift.
            let which = gradient(here / 21.0, u64::from(cave.id.x) ^ 0xf7).value as f32;
            let which = ((0.5 + 0.9 * which + 0.25 * (lot() - 0.5)).clamp(0.0, 0.999)
                * fits.len() as f32) as usize;
            if let Some(&kind) = fits.get(which) {
                let normal = Vec3::from(p.normal);
                let turn = if wall {
                    // A shelf looks straight out from its wall.
                    let foot = pos.normalize();
                    let east = foot.cross(DVec3::Y).normalize_or(DVec3::X).as_vec3();
                    let north = foot.as_vec3().cross(east);
                    normal.dot(north).atan2(normal.dot(east))
                } else {
                    lot() * std::f32::consts::TAU
                };
                let tall = KINDS[kind].tallest * (0.35 + 0.65 * lot().powi(2));
                let sunk = if wall { normal * 0.06 } else { Vec3::ZERO };
                all.push(Plant {
                    offset: (Vec3::from(p.offset) - sunk).to_array(),
                    height: tall.min(0.72 * high.max(0.5)),
                    turn,
                    shape: (kind * VARIANTS + (lot() * 2.999) as usize) as u16,
                    row: OPEN_GROUND,
                    warmth: p.climate[0],
                    rain: dim(p.climate[1], cave.fades(air.way)),
                    tint: lot(),
                    clad: false,
                    far: false,
                    stone: crate::fruit::dressed(KINDS[kind].hues, pos, kind as u64, lot()),
                });
                continue;
            }
        }
        // Under a fallen roof it is day: what grows outside grows here too,
        // sheltered and damp, ferns first and a tree or two that reach for
        // the hole.
        if place.lit > 0.05 {
            if faces > 0.62 && f64::from(chance) < 0.55 * place.lit {
                let (what, tall) = match lot() {
                    r if r < 0.022 => (&woods, 0.35 + 0.35 * lot()),
                    r if r < 0.12 => (&bushes, 0.4 + 0.6 * lot()),
                    _ => (&herbs, 0.6 + 0.5 * lot()),
                };
                if let Some(&kind) = what.get((lot() * what.len() as f32) as usize) {
                    all.push(Plant {
                        offset: (Vec3::from(p.offset) - up * 0.04).to_array(),
                        height: (KINDS[kind].tallest * tall).min(22.0),
                        turn: lot() * std::f32::consts::TAU,
                        shape: (kind * VARIANTS + (lot() * (VARIANTS as f32 - 0.01)) as usize)
                            as u16,
                        row: OPEN_GROUND,
                        warmth: above.mean as f32,
                        rain: dim(above.rain as f32, cave.fades(air.way)),
                        tint: lot(),
                        clad: false,
                        far: false,
                        stone: [0; 4],
                    });
                }
                continue;
            }
        }
        // What belongs to a country alone, before what belongs to its rock.
        let lots = [lot(), lot(), lot(), lot(), lot()];
        let own_kind = {
            let (sour, slime) = (place.sour as f32, place.slime as f32);
            let ice = if cave.cause == Cause::Frost {
                0.0
            } else {
                place.ice as f32
            };
            let pick = |of: &[(usize, u8)], n: usize| of.get(n.min(of.len().max(1) - 1)).copied();
            if faces > 0.80 {
                match () {
                    () if chance < 0.20 * sour => {
                        pick(&sours, 0).map(|k| (k, 0.55 * (0.3 + 0.9 * lots[1]), 0.02))
                    }
                    () if chance < 0.10 * slime => {
                        pick(&slimes, 0).map(|k| (k, 1.5 * (0.15 + 0.85 * lots[1].powi(3)), 0.05))
                    }
                    () if chance < 0.10 * ice => {
                        pick(&stands_all, 1).map(|k| (k, 0.2 + 1.6 * lots[1].powi(3), 0.0))
                    }
                    () => None,
                }
            } else if faces < -0.55 {
                match () {
                    () if chance < 0.22 * sour => {
                        pick(&hangs_all, 2).map(|k| (k, 0.12 + 0.75 * lots[1].powi(2), 0.0))
                    }
                    () if chance < 0.20 * slime => {
                        pick(&hangs_all, 3).map(|k| (k, 0.3 + 3.0 * lots[1].powi(3), 0.0))
                    }
                    () if chance < 0.18 * ice => {
                        pick(&hangs_all, 1).map(|k| (k, 0.2 + 1.7 * lots[1].powi(3), 0.0))
                    }
                    () => None,
                }
            } else {
                None
            }
        };
        if let Some((what, tall, sunk)) = own_kind {
            put(
                what,
                tall.min(0.5 * high),
                [lots[2], lots[3], lots[4]],
                sunk,
            );
            if what.0 == slimes.first().map_or(usize::MAX, |k| k.0)
                && let Some(one) = all.last_mut()
            {
                one.stone = crate::fruit::dressed(KINDS[what.0].hues, pos, 3, lots[4]);
            }
            continue;
        }
        // Dripstone and crystals grow in peace: not where floods scour, sour
        // water eats, slime lies or hands have dressed the stone.
        let peace = ((1.0 - place.flooded)
            * (1.0 - 0.9 * place.sour)
            * (1.0 - 0.9 * place.slime)
            * (1.0 - place.hewn)
            * if cave.cause == Cause::Frost {
                1.0
            } else {
                1.0 - place.ice
            }) as f32;
        // And where it is hot and dry they have the place to themselves.
        let peace = if cave.cause == Cause::Below {
            peace * (0.40 + 0.75 * place.warmth.clamp(20.0, 50.0) as f32 / 50.0)
        } else {
            peace
        };
        if faces > 0.80 {
            // ---- The floor.
            let thick = (0.30 + 1.6 * heaps).max(0.0);
            let many = peace
                * match cave.cause {
                    Cause::Water => 0.24 * thick,
                    Cause::Below => 0.16 * thick * hall,
                    Cause::Veins => 0.34 * (0.6 + heaps).clamp(0.0, 1.0),
                    Cause::Frost => 0.20 * thick,
                    Cause::Lava => 0.02 * thick,
                };
            if first < many {
                if let Some(own) = stands.get(icy) {
                    let tall = (0.25 + 3.2 * roll().powi(3) * hall.max(0.5)).min(0.6 * high);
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
                    if giant && roll() > 0.12 + 0.5 * giants {
                        continue;
                    }
                    let grown = 0.25 + 0.35 * giants;
                    let tall = kind.tallest * (grown + (1.0 - grown) * roll().powi(2));
                    let tall = tall * (0.7 + 0.8 * giants);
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
            if first < 0.32 * thick * peace {
                let own = hangs[icy.min(hangs.len() - 1)];
                let long = (0.20 + 4.5 * roll().powi(4) * hall.max(0.4)).min(0.45 * high);
                put(own, long, [roll(), roll(), roll()], 0.0);
            }
        }
    }
    // The lights of the builders: crystal that shines still.
    for hall in cave.halls.iter().filter(|h| h.shape.hewn) {
        for (n, at) in hall.shape.lights(hall).into_iter().enumerate() {
            let Some(&(kind, row)) = quartz.get(n % quartz.len().max(1)) else {
                continue;
            };
            let there = (cave.tiles[tile], crate::caves::TILE as f64 * cave.cell);
            let own = (0..3)
                .all(|d| (at[d] / there.1 + crate::caves::MOUTH[d]).floor() as i32 == there.0[d]);
            if own {
                all.push(Plant {
                    offset: (cave.world(at) - center).as_vec3().to_array(),
                    height: [3.2, 1.9, 1.7][n],
                    turn: 0.7 * n as f32,
                    shape: (kind * VARIANTS) as u16,
                    row,
                    warmth: 10.0,
                    rain: dim(0.3, 1.0),
                    tint: 0.5,
                    clad: false,
                    far: false,
                    stone: [0; 4],
                });
            }
        }
    }
    all.retain(|p| p.kind().build != Build::Stone || p.height > 0.1);
    all.sort_by_key(|p| p.shape);
    all
}
