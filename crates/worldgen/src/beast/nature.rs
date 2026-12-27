//! What the designed beasts are like: whether they hunt or are hunted, keep
//! to their own kind or away from it, take fright, and like the shade. And
//! how they see, which follows from the way their eyes are turned.

use super::acts::{Act, Kind};
use super::frame::Frame;
use super::smooth;
use super::yard::daylight;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lives {
    /// By hunting.
    Predator,
    /// By not being caught.
    Prey,
    /// By what it comes across, and what others leave.
    Opportunist,
}

/// When it is awake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hours {
    /// By night, by day, or at dusk and dawn.
    Nocturnal,
    Diurnal,
    Crepuscular,
    /// At any time, with short sleeps in between.
    Cathemeral,
}

impl Hours {
    /// How drowsy that leaves one at an hour, from 0 to 1. `own` is a place
    /// from 0 to 1 that is its own: no two nod off at the same time.
    pub fn drowsy(self, hour: f32, own: f32) -> f32 {
        let hour = (hour + 1.2 * (own - 0.5)).rem_euclid(24.0);
        let day = daylight(hour);
        match self {
            Hours::Nocturnal => smooth(0.15, 0.85, day),
            Hours::Diurnal => smooth(0.85, 0.15, day),
            Hours::Crepuscular => {
                let near = |at: f32| smooth(4.2, 2.0, (hour - at).abs());
                1.0 - near(6.5).max(near(19.0))
            }
            Hours::Cathemeral => smooth(0.45, 0.95, ((hour / 7.0 + own) * TAU).sin()),
        }
    }
}

/// What it does if someone is too near.
#[derive(Clone, Copy, Debug)]
pub struct Habits {
    /// How often it stands its ground, from 0 to 1, and with what.
    pub braves: f32,
    pub with: Act,
    /// How it gets away.
    pub flees: Act,
    /// How often it feeds when it is calm, and how far it goes at a time.
    pub feeds: f32,
    pub ranges: (f32, f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Nature {
    pub lives: Lives,
    /// From -1, it wants to be alone, to 1, it wants its own about it.
    pub social: f32,
    /// From 0 to 1.
    pub skittish: f32,
    /// From -1, it seeks the sun, to 1, it seeks the shade.
    pub shade: f32,
    pub hours: Hours,
}

impl Kind {
    pub fn nature(self) -> Nature {
        match self {
            Kind::BurrowLeopard => Nature {
                lives: Lives::Predator,
                social: -0.8,
                skittish: 0.25,
                shade: 0.8,
                hours: Hours::Nocturnal,
            },
            // It has cold blood in it, and warms it.
            Kind::CrocLeaper => Nature {
                lives: Lives::Opportunist,
                social: 0.45,
                skittish: 0.55,
                shade: -0.6,
                hours: Hours::Crepuscular,
            },
            Kind::Cragwing => Nature {
                lives: Lives::Prey,
                social: 0.8,
                skittish: 0.95,
                shade: 0.15,
                hours: Hours::Diurnal,
            },
            Kind::CliffSquatter => Nature {
                lives: Lives::Predator,
                social: -0.5,
                skittish: 0.2,
                shade: 0.4,
                hours: Hours::Nocturnal,
            },
            Kind::Rollback => Nature {
                lives: Lives::Opportunist,
                social: 0.1,
                skittish: 0.6,
                shade: 0.5,
                hours: Hours::Crepuscular,
            },
            Kind::Condor => Nature {
                lives: Lives::Opportunist,
                social: 0.3,
                skittish: 0.35,
                shade: -0.4,
                hours: Hours::Diurnal,
            },
            Kind::BogHorse => Nature {
                lives: Lives::Prey,
                social: 0.3,
                skittish: 0.6,
                shade: 0.6,
                hours: Hours::Cathemeral,
            },
            Kind::Silverleap => Nature {
                lives: Lives::Opportunist,
                social: 0.2,
                skittish: 0.12,
                shade: 0.2,
                hours: Hours::Diurnal,
            },
            Kind::LizardMan | Kind::LizardWoman => Nature {
                lives: Lives::Opportunist,
                social: 0.7,
                skittish: 0.25,
                shade: -0.5,
                hours: Hours::Crepuscular,
            },
            Kind::Man | Kind::Woman => Nature {
                lives: Lives::Opportunist,
                social: 0.8,
                skittish: 0.45,
                shade: 0.1,
                hours: Hours::Diurnal,
            },
        }
    }

    /// What those do that have no ways of their own beyond this.
    pub fn habits(self) -> Habits {
        let of = |braves, with, flees, feeds, ranges| Habits {
            braves,
            with,
            flees,
            feeds,
            ranges,
        };
        match self {
            Kind::CliffSquatter => of(0.8, Act::Snap, Act::Run, 0.0, (1.0, 2.5)),
            Kind::Rollback => of(0.45, Act::Curl, Act::Bowl, 0.5, (1.5, 5.0)),
            Kind::Condor => of(0.4, Act::Show, Act::Run, 0.4, (1.5, 5.0)),
            Kind::BogHorse => of(0.35, Act::Kick, Act::Run, 0.55, (3.0, 8.0)),
            Kind::Silverleap => of(0.85, Act::Show, Act::Run, 0.35, (3.0, 8.0)),
            Kind::LizardMan | Kind::LizardWoman => of(0.7, Act::Show, Act::Run, 0.0, (3.0, 8.0)),
            _ => of(0.25, Act::Show, Act::Run, 0.0, (3.0, 9.0)),
        }
    }
}

impl Nature {
    /// Where anyone is too near, and from where on one that comes fast is.
    pub fn near(&self) -> (f32, f32) {
        (1.3 + 2.5 * self.skittish, 8.0 + 3.0 * self.skittish)
    }
}

/// What it sees of something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sight {
    /// It is behind it, or something is in between.
    Nothing,
    /// With one eye: that something is there, the more so if it moves.
    One,
    /// With both: what it is, and how far.
    Both,
}

/// A pair of eyes.
#[derive(Clone, Copy, Debug)]
pub struct Eyes {
    /// How far from straight ahead each looks to its own side, in radians.
    pub aside: f32,
    /// How far to each side of that one eye still sees.
    pub half: f32,
}

impl Eyes {
    /// As they sit in its head.
    pub fn of(frame: &Frame) -> Self {
        Self {
            aside: frame.eyes,
            half: 1.48,
        }
    }

    /// A person's.
    pub const PERSON: Eyes = Eyes {
        aside: 0.26,
        half: 1.40,
    };

    /// What it sees of something so far round from where its nose points.
    pub fn sees(&self, round: f32) -> Sight {
        let round = (round + PI).rem_euclid(2.0 * PI) - PI;
        let on = |axis: f32| {
            let d = (round - axis + PI).rem_euclid(2.0 * PI) - PI;
            d.abs() < self.half
        };
        match (on(self.aside), on(-self.aside)) {
            (true, true) => Sight::Both,
            (false, false) => Sight::Nothing,
            _ => Sight::One,
        }
    }

    /// Half the angle that both see, and half the angle that either does.
    pub fn told(&self) -> (f32, f32) {
        (
            (self.half - self.aside).max(0.0),
            (self.half + self.aside).min(PI),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hunter's eyes are turned further forward than those of what it
    /// hunts, in the bodies as they are.
    #[test]
    fn the_hunter_looks_ahead_and_the_hunted_about() {
        let eyes = Kind::ALL.map(|k| Eyes::of(k.made(true).frame.as_ref().expect("bones")));
        for (k, e) in Kind::ALL.iter().zip(&eyes) {
            let (both, either) = e.told();
            println!(
                "{k:?}: {:.0} aside, both {:.0}, either {:.0}",
                e.aside.to_degrees(),
                2.0 * both.to_degrees(),
                2.0 * either.to_degrees()
            );
        }
        let [leopard, cragwing] = [eyes[0], eyes[2]].map(|e| e.told());
        assert!(leopard.0 > cragwing.0 && leopard.1 < cragwing.1);
        assert_eq!(eyes[0].sees(PI), Sight::Nothing);
        assert_eq!(eyes[0].sees(0.0), Sight::Both);
    }

    /// Each is awake when it is said to be.
    #[test]
    fn they_keep_their_hours() {
        let at = |h: Hours, hour: f32| h.drowsy(hour, 0.5);
        assert!(at(Hours::Nocturnal, 13.0) > 0.8 && at(Hours::Nocturnal, 1.0) < 0.1);
        assert!(at(Hours::Diurnal, 1.0) > 0.8 && at(Hours::Diurnal, 13.0) < 0.1);
        for noon in [1.0, 13.0] {
            assert!(at(Hours::Crepuscular, noon) > 0.8);
        }
        for dusk in [6.5, 19.0] {
            assert!(at(Hours::Crepuscular, dusk) < 0.1);
        }
        let naps = (0..240).map(|n| at(Hours::Cathemeral, n as f32 / 10.0));
        let asleep = naps.filter(|d| *d > 0.6).count();
        assert!((30..120).contains(&asleep), "{asleep}");
    }
}
