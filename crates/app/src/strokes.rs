//! The strokes of lightning that come to ground about the eye.
//!
//! The owner: "all bolts should cause damage if they touch down". So the
//! program itself says where and when each one comes down, by the place and
//! the clock alone; the card draws exactly these as bolts
//! (`Conditions::struck`), and each is handed to the fires once, which let
//! it light what stands there, or scorch it. The flashes that the card
//! reckons by itself (`strike` in `falling.wgsl`) stay in the cloud: the
//! program cannot reckon those alike on every card, and so could not know
//! where they stood.
//!
//! As the card does it for its flashes: space is cut into cells, and in
//! every cell, in every beat of some seconds, lots are drawn for whether a
//! stroke comes down, where and when. Only cells that the ground runs
//! through count.

use glam::DVec3;

/// Metres to a cell's side.
pub const CELL: f64 = 4000.0;
/// Seconds to a beat.
pub const BEAT: f64 = 6.0;
/// So many cells to each side of the eye's are asked: some 12 km.
const ROUND: i64 = 3;
/// Of the cells that the ground runs through, the share in which a stroke
/// comes down in a beat, under a storm at its height. One to every thousand
/// square kilometres in a second: three or four to the square kilometre in
/// an hour, as under a strong storm of the real world, and as many as the
/// card's own came to ground before.
pub const OFTEN: f64 = 0.1;
/// Seconds for which a stroke is shown.
pub const SHOWN: f64 = 1.4;

/// One stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    /// Where it comes down: a direction from the world's middle.
    pub at: DVec3,
    /// When, in seconds of the world's running time.
    pub began: f64,
    /// By which it is known: its cell and its beat.
    pub id: u64,
}

fn mix(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ x >> 31
}

/// From 0 to 1.
fn lot(id: u64, which: u64) -> f64 {
    (mix(id ^ which.wrapping_mul(0x9e37_79b9_7f4a_7c15)) >> 11) as f64 / (1u64 << 53) as f64
}

/// The strokes of this beat and the last about a place. `eye`: metres from
/// the world's middle; `time`: seconds of the world's running time;
/// `charged`: how charged the storm over a place is, from 0 to 1 (asked
/// only where the lots would let a stroke down at all).
pub fn about(radius: f64, eye: DVec3, time: f64, charged: impl Fn(DVec3) -> f64) -> Vec<Stroke> {
    let mut all = Vec::new();
    let home = (eye / CELL).floor();
    for n in 0..(2 * ROUND + 1).pow(3) {
        let side = 2 * ROUND + 1;
        let cell =
            home + DVec3::new(
                (n % side) as f64,
                (n / side % side) as f64,
                (n / side / side) as f64,
            ) - ROUND as f64;
        let key = mix(cell.x as i64 as u64 ^ mix(cell.y as i64 as u64 ^ mix(cell.z as i64 as u64)));
        // (Each cell beats for itself, not all at once.)
        let own = lot(key, 1);
        let beat = (time / BEAT + own).floor();
        for back in [0.0, 1.0] {
            let beat = beat - back;
            let id = mix(key ^ (beat as i64 as u64).wrapping_mul(0xd6e8_feb8_6659_fd93));
            if lot(id, 2) >= OFTEN {
                continue;
            }
            let p = (cell + 0.15 + 0.7 * DVec3::new(lot(id, 3), lot(id, 4), lot(id, 5))) * CELL;
            // Only cells that the ground runs through.
            if (p.length() - radius).abs() > 0.5 * CELL {
                continue;
            }
            let at = p.normalize();
            if lot(id, 2) >= OFTEN * charged(at) {
                continue;
            }
            // (So that it is shown whole within what is asked: this beat
            // and the last.)
            let began = (beat - own + lot(id, 6) * (1.0 - SHOWN / BEAT)) * BEAT;
            all.push(Stroke { at, began, id });
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f64 = 6_371_000.0;

    #[test]
    fn strokes_come_by_the_place_and_the_clock_alone() {
        let eye = DVec3::new(0.3, 0.8, 0.52).normalize() * (R + 40.0);
        let full = |_: DVec3| 1.0;
        // The same at the same moment, and from a few steps on.
        let one = about(R, eye, 1234.5, full);
        assert_eq!(one, about(R, eye, 1234.5, full));
        let beside = about(R, eye + DVec3::X * 30.0, 1234.5, full);
        let near = |s: &&Stroke| s.at.angle_between(eye) * R < 8000.0;
        assert!(one.iter().filter(near).all(|s| beside.contains(s)));
        // None without a storm.
        assert!(about(R, eye, 1234.5, |_| 0.0).is_empty());
        // Each is told of from before it begins until it has been shown.
        let mut seen = std::collections::HashMap::new();
        let mut shown = std::collections::HashSet::new();
        for step in 0..36_000 {
            let time = 500.0 + f64::from(step) * 0.1;
            for s in about(R, eye, time, full) {
                seen.insert(s.id, s);
                if (0.0..SHOWN).contains(&(time - s.began)) {
                    shown.insert(s.id);
                }
            }
        }
        // (But for those of the first and the last moments.)
        let whole = seen
            .values()
            .filter(|s| s.began > 510.0 && s.began < 4090.0);
        assert!(whole.clone().count() > 50);
        assert!(whole.clone().all(|s| shown.contains(&s.id)));
        // On the ground, and about one to a thousand square kilometres in a
        // second: within 12 km of the eye in an hour.
        let near = whole
            .filter(|s| s.at.angle_between(eye) * R < 12_000.0)
            .count() as f64;
        let by_the_rule = std::f64::consts::PI * 144.0 / 1000.0 * 3580.0;
        assert!(
            (0.6..1.6).contains(&(near / by_the_rule)),
            "{near} strokes, {by_the_rule:.0} by the rule"
        );
    }
}
