//! Biomes in two words: a zone (the broad stroke, from warmth) and a cover
//! (what lies within it, from rain and the lie of the land).
//!
//! Simplified on purpose. Warmth and rain are two numbers per place; real
//! climate (winds, rain shadow, rivers) will later replace how they are
//! worked out, and nothing else. The graphics card works out the same
//! numbers in `planet.wgsl`; the two must be changed together.

use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Zone {
    Arctic,
    Boreal,
    Temperate,
    Subtropical,
    Equatorial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cover {
    Ice,
    Rock,
    Desert,
    Steppe,
    Grassland,
    Forest,
    Swamp,
}

/// Warmth in degrees Celsius over the year, and rain from 0 (none) to 1.
#[derive(Clone, Copy, Debug)]
pub struct Climate {
    pub warmth: f32,
    pub rain: f32,
    /// From 0 to 1: decides where wet lowland becomes swamp.
    pub pocket: f32,
}

fn fract(v: Vec3) -> Vec3 {
    v - v.floor()
}

/// Three numbers from 0 to 1 that belong to a place. The same as `random3` in the shaders.
fn random3(p: Vec3) -> Vec3 {
    let mut q = fract(p * Vec3::new(0.1031, 0.1030, 0.0973));
    q += Vec3::splat(q.dot(Vec3::new(q.y, q.x, q.z) + 33.33));
    fract((Vec3::new(q.x, q.x, q.y) + Vec3::new(q.y, q.x, q.x)) * Vec3::new(q.z, q.y, q.x))
}

/// Soft random blotches, about one unit across, from 0 to 1.
fn blotches(p: Vec3) -> f32 {
    let i = p.floor() + 500.0;
    let f = fract(p);
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let at = |x: f32, y: f32, z: f32| random3(i + Vec3::new(x, y, z)).x;
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = mix(at(0.0, 0.0, 0.0), at(1.0, 0.0, 0.0), u.x);
    let x10 = mix(at(0.0, 1.0, 0.0), at(1.0, 1.0, 0.0), u.x);
    let x01 = mix(at(0.0, 0.0, 1.0), at(1.0, 0.0, 1.0), u.x);
    let x11 = mix(at(0.0, 1.0, 1.0), at(1.0, 1.0, 1.0), u.x);
    mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z)
}

fn billows(p: Vec3) -> f32 {
    blotches(p) * 0.5 + blotches(p * 2.03 + 7.1) * 0.3 + blotches(p * 4.1 + 3.3) * 0.2
}

/// Warmth and rain in a direction from the planet's centre, `height` metres above the sea.
pub fn climate(up: Vec3, height: f32) -> Climate {
    let lat = up.y.abs();
    // Whole regions are wetter or drier; within them lie pockets.
    let region = billows(up * 3.0 + 40.0);
    let pocket = billows(up * 23.0 + 90.0);
    // Warm at the equator, cold at the poles and on mountains.
    let warmth = 30.0 - 46.0 * lat * lat - height.max(0.0) * 0.0065
        + (region - 0.5) * 5.0
        + (pocket - 0.5) * 2.0;
    // Rain as on Earth: wet at the equator, dry near 30 degrees, wet near 50, dry poles.
    let belt =
        0.85 * (-(lat / 0.22).powi(2)).exp() + 0.62 * (-((lat - 0.74) / 0.19).powi(2)).exp() + 0.10;
    let rain = (belt * (0.35 + 1.3 * region) + (pocket - 0.5) * 0.30).clamp(0.0, 1.0);
    Climate {
        warmth,
        rain,
        pocket: billows(up * 61.0 + 12.0),
    }
}

pub fn zone(warmth: f32) -> Zone {
    match warmth {
        w if w < -7.0 => Zone::Arctic,
        w if w < 4.0 => Zone::Boreal,
        w if w < 15.0 => Zone::Temperate,
        w if w < 23.0 => Zone::Subtropical,
        _ => Zone::Equatorial,
    }
}

/// `steep` runs from 0 (level) to 1 (cliff).
pub fn cover(c: Climate, height: f32, steep: f32) -> Cover {
    if c.warmth < -10.0 {
        Cover::Ice
    } else if steep > 0.55 {
        Cover::Rock
    } else if c.rain > 0.50 && height < 150.0 && steep < 0.10 && c.pocket > 0.50 {
        Cover::Swamp
    } else if c.rain < 0.16 {
        Cover::Desert
    } else if c.rain < 0.32 {
        Cover::Steppe
    } else if c.rain < 0.54 || c.warmth < -7.0 {
        // Too cold for trees: open ground.
        Cover::Grassland
    } else {
        Cover::Forest
    }
}

/// What to call a place.
pub fn name(zone: Zone, cover: Cover) -> String {
    match (zone, cover) {
        (_, Cover::Ice) => "Ice".into(),
        (Zone::Arctic, Cover::Grassland) => "Arctic tundra".into(),
        (Zone::Boreal, Cover::Forest) => "Boreal forest (taiga)".into(),
        (Zone::Boreal, Cover::Swamp) => "Boreal bog".into(),
        (Zone::Subtropical, Cover::Grassland) | (Zone::Equatorial, Cover::Grassland) => {
            format!("{zone:?} savanna")
        }
        (Zone::Equatorial, Cover::Forest) => "Equatorial rainforest".into(),
        _ => format!("{zone:?} {}", format!("{cover:?}").to_lowercase()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn belts_as_on_earth() {
        assert_eq!(zone(climate(Vec3::Y, 0.0).warmth), Zone::Arctic);
        assert_eq!(cover(climate(Vec3::Y, 0.0), 10.0, 0.0), Cover::Ice);
        let mut seen = HashSet::new();
        let (mut dry, mut wet, mut warm_equator) = (0.0, 0.0, 0);
        for i in 0..4000 {
            let y = 1.0 - (2.0 * i as f32 + 1.0) / 4000.0;
            let (s, c) = (i as f32 * 2.399_963).sin_cos();
            let r = (1.0 - y * y).sqrt();
            let up = Vec3::new(r * c, y, r * s);
            let here = climate(up, 100.0);
            seen.insert((zone(here.warmth), cover(here, 100.0, 0.0)));
            if y.abs() < 0.12 {
                wet += here.rain;
                warm_equator += i32::from(zone(here.warmth) == Zone::Equatorial);
            }
            if (y.abs() - 0.47).abs() < 0.05 {
                dry += here.rain;
            }
        }
        // 0.24 of the sphere lies in the first band, 0.20 in the second.
        assert!(
            wet / 0.24 > 2.0 * dry / 0.20,
            "the equator is wetter than the dry belts"
        );
        assert!(warm_equator > 400);
        println!("{} kinds of place: {seen:?}", seen.len());
        assert!(seen.len() >= 18, "{}", seen.len());
        assert_eq!(name(Zone::Arctic, Cover::Desert), "Arctic desert");
        assert_eq!(name(Zone::Equatorial, Cover::Swamp), "Equatorial swamp");
        // A mountain at the equator reaches the cold.
        assert_eq!(zone(climate(Vec3::X, 6500.0).warmth), Zone::Arctic);
    }
}
