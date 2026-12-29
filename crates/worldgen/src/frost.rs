//! What freezing does: to water, to the ground, to sand and to rock.
//!
//! One place for it all, asked by rivers, ground water, dunes, cliffs, loose
//! rocks, and whoever walks on the ice. `planet.wgsl` has the first law too
//! (`river_ice`), number for number.

use glam::{DVec3, Vec3};

/// Metres of ice on fresh water, where the air has been so cold for a season,
/// over water that runs so fast.
///
/// Ice grows slower the thicker it is, for the cold has to come through it
/// (Stefan, 1891): with the root of how cold it was and for how long. Snow
/// on it and warmth from below take two fifths of that. Fast water carries
/// off what forms, and stays open.
pub fn on_water(air: f64, fast: f64) -> f64 {
    const DAYS: f64 = 60.0;
    let still = 0.6 * 0.034 * (DAYS * (-air).max(0.0)).sqrt();
    // The colder, the faster the water that it still closes over.
    let holds = 0.5 + 0.10 * (-air).max(0.0);
    still * (1.0 - smooth(0.7 * holds, 1.4 * holds, fast))
}

/// Metres of ice that bear someone.
pub const BEARS: f64 = 0.10;
/// Metres that ice on the sea is thick (`SEA_ICE` in planet.wgsl).
pub const SEA_ICE: f64 = 1.6;

/// The chance of each plate of ice to be gone.
pub const GONE: f32 = 0.07;

/// Metres to the edge of the nearest hole in ice, less than nought in one;
/// `at` counted from the middle of the planet. `ice_gone` in planet.wgsl,
/// number for number; why it has this shape is told there.
pub fn gone(at: DVec3) -> f64 {
    use crate::dice::random3;
    let up = at.normalize().as_vec3();
    let mut out = 1000.0f32;
    for k in 0..4 {
        let own = k as f32;
        let wide = 64.0 / f64::from(1 << k);
        let moved = at + DVec3::new(0.1875, 0.531_25, 0.8125) * wide * f64::from(own + 1.0);
        let number = (moved / wide).floor();
        let inside = (moved / wide - number - 0.5).as_vec3();
        let cell = (number.as_i64vec3() & glam::I64Vec3::splat(4095)).as_vec3() + own * 19.0;
        let lot = random3(cell + 7.0);
        if lot.x > GONE {
            continue;
        }
        let wide = wide as f32;
        let more = random3(cell + 57.0);
        let turn = more.x * std::f32::consts::TAU;
        let across = up
            .cross(Vec3::new(libm::cosf(turn), libm::sinf(turn), more.y - 0.5) + up * 0.01)
            .normalize();
        let to = inside - (Vec3::new(lot.z, lot.y, lot.z) - 0.5) * 0.2;
        let slim = 1.0 + 5.0 * (more.z - 0.66).max(0.0) * 3.0;
        let q = (
            to.dot(across) * slim * wide,
            to.dot(up.cross(across)) * wide,
        );
        let (a, b) = (random3(cell + 101.0), random3(cell + 151.0));
        let mut away = (inside.abs().max_element() - 0.47) * wide;
        for (i, far) in [a.x, a.y, a.z, b.x, b.y].into_iter().enumerate() {
            let turn = (i as f32 + 0.5 * far) * 1.2566 + lot.y * std::f32::consts::TAU;
            let side = q.0 * libm::cosf(turn) + q.1 * libm::sinf(turn);
            away = away.max(side - wide * (0.10 + 0.20 * far));
        }
        if b.z > 0.5 && wide > 8.0 {
            away = away.max(-(away + 0.35 + 0.05 * wide * lot.z));
        }
        out = out.min(away);
    }
    f64::from(out)
}

/// Ice on the sea at a place, from 0 to 1, over a floor so many metres high
/// (less than nought). `season` in degrees, as it is off the mean at the
/// north pole. It reaches further where the water is shallow, and comes and
/// goes with the seasons: from some 71 degrees of latitude in winter to 82 in
/// late summer. `sea_ice` in planet.wgsl, number for number.
pub fn on_sea(up: DVec3, height: f64, season: f64) -> f64 {
    let (up, height, season) = (up.as_vec3(), height as f32, season as f32);
    let pole = up.y.abs();
    if pole < 0.80 {
        return 0.0;
    }
    let (mut rough, mut size, mut strength) = (0.0, 7.0, 0.5);
    for _ in 0..6 {
        rough += (crate::dice::blotches(up * size) - 0.5) * strength;
        size *= 2.7;
        strength *= 0.62;
    }
    let warmer = 0.0014 * season * up.y.signum();
    let edge = 0.968 + warmer - 0.055 * libm::expf(height / 350.0) + rough * 0.16;
    smooth(f64::from(edge), f64::from(edge + 0.004), f64::from(pole))
}

/// How much of the ground never thaws, from 0 to 1, by the year's mean. In
/// patches from a degree or two of frost on; everywhere under some six.
pub fn holds_ground(mean: f64) -> f64 {
    1.0 - smooth(-6.5, -1.0, mean)
}

/// How freely water passes frozen ground, against the same ground thawed.
pub fn lets_through(mean: f64) -> f64 {
    1.0 - 0.97 * holds_ground(mean)
}

/// How freely the wind takes sand, by the year's mean: frozen damp binds it.
pub fn frees_sand(mean: f64) -> f64 {
    1.0 - 0.85 * holds_ground(mean)
}

/// How hard frost works at the cracks of rock, from 0 to 1: `mean` of the
/// year, and by how much winter and summer lie off it.
///
/// Not the thaw and the frost of every night does it, but ice that grows in
/// the rock and draws water to itself, and that goes on between three and
/// eight degrees of frost (Walder and Hallet, 1985; Hales and Roering,
/// 2007). So what counts is how much of a year is spent there. And there
/// must be water.
pub fn splits(mean: f64, swing: f64, rain: f64) -> f64 {
    let there: f64 = (0..24)
        .map(|k| {
            let air = mean + swing * libm::sin(f64::from(k) * std::f64::consts::TAU / 24.0);
            smooth(-11.0, -7.0, air) * (1.0 - smooth(-4.0, -1.0, air))
        })
        .sum();
    (there / 12.0).min(1.0) * smooth(0.02, 0.25, rain)
}

/// Degrees that the seasons lie off the mean at a place, on a world tilted
/// as this one is.
pub fn seasons(up: glam::DVec3) -> f64 {
    16.7 * up.y.abs()
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ice_is_as_thick_as_it_is_found() {
        // A lake after a winter at fifteen below: half a metre or so.
        let lake = on_water(-15.0, 0.0);
        assert!((0.4..0.9).contains(&lake), "{lake}");
        assert_eq!(on_water(1.0, 0.0), 0.0);
        // Rapids stay open.
        assert!(on_water(-15.0, 3.0) < BEARS && on_water(-3.0, 1.2) < BEARS);
        assert!(on_water(-1.0, 0.2) > 0.0);
    }

    #[test]
    fn plates_are_missing_here_and_there() {
        // A field of 1.2 km, every 2 m.
        let up = DVec3::new(0.2, 0.95, 0.1).normalize();
        let (east, north) = (
            up.any_orthonormal_vector(),
            up.cross(up.any_orthonormal_vector()),
        );
        let mut open = 0;
        for i in 0..600 {
            for j in 0..600 {
                let at = up * 6.371e6 + (east * f64::from(i) + north * f64::from(j)) * 2.0;
                open += u32::from(gone(at) < 0.0);
            }
        }
        let share = f64::from(open) / 360_000.0;
        assert!((0.01..0.09).contains(&share), "{share}");
        println!("open: {:.1} in 100", share * 100.0);
    }

    #[test]
    fn the_sea_freezes_at_the_poles_and_further_out_in_winter() {
        let much = |high: f64, season: f64| {
            (0..400)
                .map(|k| {
                    let turn = f64::from(k) * 0.0157;
                    let flat = (1.0 - high * high).sqrt();
                    let up = DVec3::new(flat * turn.cos(), high, flat * turn.sin());
                    on_sea(up, -2000.0, season)
                })
                .sum::<f64>()
                / 400.0
        };
        assert_eq!(much(0.6, -16.0), 0.0);
        assert!(much(0.998, -16.0) > 0.95);
        assert!(much(0.96, -16.0) > much(0.96, 16.0) + 0.2);
        // Winter in the north is summer in the south.
        assert!(much(-0.96, -16.0) < much(0.96, -16.0));
    }

    #[test]
    fn frost_splits_rock_where_winters_are_cold_and_wet() {
        let (alps, tropics) = (splits(-2.0, 11.0, 0.6), splits(26.0, 2.0, 0.6));
        assert!(alps > 0.3 && tropics == 0.0, "{alps} {tropics}");
        // Too cold is as little use as too warm, and so is drought.
        assert!(splits(-28.0, 5.0, 0.6) < 0.05);
        assert!(splits(-2.0, 11.0, 0.02) == 0.0);
    }

    #[test]
    fn frozen_ground_holds_its_water_and_its_sand() {
        assert!(lets_through(-10.0) < 0.05 && lets_through(8.0) == 1.0);
        assert!(frees_sand(-10.0) < 0.2 && frees_sand(8.0) == 1.0);
    }
}
