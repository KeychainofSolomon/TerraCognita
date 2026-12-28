//! What it does to two bodies that they meet.
//!
//! There is one rule for all, and it asks nobody what they are. A blow is as
//! hard as both are heavy and as fast as they close on each other. Flesh
//! gives a hand's breadth, and that is how long it takes. Meanwhile the legs
//! of each push against the ground, as hard as their muscles can beyond what
//! they carry, and no harder than their feet grip; and the ground grips as
//! hard as the pull presses them on it. What legs do not take, moves the
//! body. Whoever is moved faster than a foot can be set under it falls; and
//! so does whoever is struck harder than its legs can push at all.

use super::brawn::{Brawn, GRIP};
use glam::Vec2;

/// How far two bodies give where they touch, in metres.
const GIVE: f32 = 0.09;
/// How much of its speed a blow gives back.
pub(super) const SPRING: f32 = 0.12;

/// One of two that meet.
#[derive(Clone, Copy, Debug)]
pub struct Party {
    /// Kilograms, and metres in a second over the ground.
    pub mass: f32,
    pub going: Vec2,
    /// What its legs can push, in newtons: nothing, if it sleeps or flies.
    pub push: f32,
    /// How high the middle of it is, and how far off it can set a foot.
    pub high: f32,
    pub reach: f32,
}

/// What one of them has of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Felt {
    /// How much its going is changed.
    pub by: Vec2,
    pub falls: bool,
}

impl Party {
    /// One of such a body. `ready` is how much of its strength it has at
    /// hand: 1 awake and on its feet, 0 asleep or in the air.
    pub fn of(brawn: &Brawn, going: Vec2, ready: f32) -> Self {
        let on = if brawn.on_two() { 2 } else { 4 };
        let leg = brawn.legs[0].min(brawn.legs[1]);
        Self {
            mass: brawn.mass,
            going,
            push: brawn.push[..on].iter().sum::<f32>() * ready,
            high: brawn.legs[0].max(brawn.legs[1]) * if ready > 0.0 { 1.0 } else { 0.3 },
            reach: leg * if brawn.on_two() { 0.60 } else { 0.95 },
        }
    }

    /// Newtons it can set against a blow.
    fn braces(&self, pull: f32) -> f32 {
        let weight = self.mass * pull;
        (self.push - weight).clamp(0.0, GRIP * weight)
    }

    /// What it has of being moved by so much, in so many seconds, while its
    /// legs hold against so many newton seconds more.
    fn feels(&self, by: f32, held: f32, lasts: f32, to: Vec2, pull: f32) -> Felt {
        // To stay up it must get a foot to where its middle is going.
        let tips = by * (self.high / pull).sqrt() > self.reach;
        // And its legs must bear what comes at them.
        let force = (by * self.mass + held) / lasts;
        Felt {
            by: to * by,
            falls: tips || (by > 0.6 && force > self.push),
        }
    }

    /// A push from nobody, of so many newton seconds.
    pub fn pushed(&self, with: Vec2, pull: f32) -> Felt {
        let lasts = 0.15;
        let blow = with.length();
        let held = (self.braces(pull) * lasts).min(blow);
        let by = (blow - held) / self.mass;
        self.feels(by, held, lasts, with.normalize_or_zero(), pull)
    }
}

/// Two that touch, `to` being the way from the first to the second. None if
/// they are not closing on each other.
pub fn meet(a: &Party, b: &Party, to: Vec2, pull: f32) -> Option<[Felt; 2]> {
    let closing = (a.going - b.going).dot(to);
    if closing < 0.12 {
        return None;
    }
    let lasts = (2.0 * GIVE / closing).min(0.35);
    let off = (1.0 + SPRING) * closing;
    let blow = off / (1.0 / a.mass + 1.0 / b.mass);
    let sides = [a, b];
    let held = sides.map(|s| s.braces(pull) * lasts);
    let mut moved = [0, 1].map(|k| (blow - held[k]).max(0.0) / sides[k].mass);
    // One of them has to give: the less it weighs and holds, the more.
    let left = (off - moved[0] - moved[1]).max(0.0);
    let gives = [0, 1].map(|k| 1.0 / (sides[k].mass * off + held[k]));
    for k in 0..2 {
        moved[k] += left * gives[k] / (gives[0] + gives[1]);
    }
    Some([0, 1].map(|k| {
        let away = if k == 0 { -to } else { to };
        sides[k].feels(moved[k], held[k].min(blow), lasts, away, pull)
    }))
}

/// How quickly what slides over the ground is stopped by it, in metres to
/// the second squared: on its feet, or on its side.
pub fn slows(pull: f32, falls: bool) -> f32 {
    GRIP * pull * if falls { 0.65 } else { 0.8 }
}

#[cfg(test)]
mod tests {
    use super::super::acts::Kind;
    use super::*;
    use crate::gravity::EARTH;

    fn one(kind: Kind, speed: f32, ready: f32) -> Party {
        let beast = kind.made(true);
        Party::of(
            &beast.frame.as_ref().expect("bones").brawn,
            Vec2::X * speed,
            ready,
        )
    }

    /// What each has of it, when the first runs into the second. Prints it.
    #[test]
    fn mass_strength_and_speed_decide() {
        let pull = EARTH as f32;
        let hit = |a: (Kind, f32), b: (Kind, f32), ready: f32, pull: f32| {
            let felt = meet(&one(a.0, a.1, 1.0), &one(b.0, b.1, ready), Vec2::X, pull);
            let felt = felt.expect("they meet");
            println!(
                "{a:?} into {b:?}, at {pull:.1}: {:.2} m/s{}, {:.2} m/s{}",
                felt[0].by.x,
                if felt[0].falls { " and falls" } else { "" },
                felt[1].by.x,
                if felt[1].falls { " and falls" } else { "" },
            );
            felt
        };
        let (man, horse, cat) = (Kind::Man, Kind::BogHorse, Kind::BurrowLeopard);
        // Two people who bump into each other stay on their feet.
        let felt = hit((man, 1.2), (Kind::Woman, 0.0), 1.0, pull);
        assert!(!felt[0].falls && !felt[1].falls);
        // Whoever runs into a horse is stopped, and the horse gives way by
        // half a step at most.
        let felt = hit((man, 4.0), (horse, 0.0), 1.0, pull);
        assert!(felt[1].by.length() < 0.25 && felt[0].by.x < -3.5);
        assert!(!felt[1].falls);
        // The horse that runs into whoever it is does not stop for them.
        let felt = hit((horse, 4.0), (man, 0.0), 1.0, pull);
        assert!(felt[1].falls && felt[0].by.length() < 0.8 && !felt[0].falls);
        // The faster, the harder.
        let speeds = [1.0, 2.0, 4.0].map(|v| hit((cat, v), (man, 0.0), 1.0, pull)[1]);
        assert!(speeds[0].by.x < speeds[1].by.x && speeds[1].by.x < speeds[2].by.x);
        assert!(!speeds[0].falls && speeds[2].falls);
        // Who sleeps has no legs to set against it.
        let awake = hit((man, 2.0), (cat, 0.0), 1.0, pull)[1].by.x;
        let asleep = hit((man, 2.0), (cat, 0.0), 0.0, pull)[1].by.x;
        assert!(asleep > awake);
        // Where little presses it on the ground, little holds it there.
        let moon = hit((cat, 2.0), (horse, 0.0), 1.0, 1.62)[1].by.x;
        let earth = hit((cat, 2.0), (horse, 0.0), 1.0, pull)[1].by.x;
        assert!(moon > earth);
        hit((Kind::Rollback, 4.0), (man, 0.0), 1.0, pull);
        hit((Kind::Rollback, 4.0), (Kind::Silverleap, 0.0), 1.0, pull);
        hit((Kind::LizardMan, 4.0), (Kind::Man, -4.0), 1.0, pull);
    }

    /// They part after it, whoever they are, and nothing comes from nothing:
    /// without a ground to push on both have together what they had.
    #[test]
    fn it_adds_up() {
        for (a, b) in [
            (Kind::Man, Kind::BogHorse),
            (Kind::Condor, Kind::Woman),
            (Kind::Silverleap, Kind::Rollback),
        ] {
            for ready in [0.0, 1.0] {
                let (a, b) = (one(a, 3.0, ready), one(b, -1.0, ready));
                let [p, q] = meet(&a, &b, Vec2::X, 5.0).expect("they meet");
                assert!((a.going + p.by - b.going - q.by).x < 1e-3);
                if ready == 0.0 {
                    let all = p.by * a.mass + q.by * b.mass;
                    assert!(all.length() < 0.01 * a.mass);
                }
            }
        }
    }
}
