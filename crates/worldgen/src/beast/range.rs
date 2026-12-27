//! Where each of the designed beasts is at home: how warm it likes it, how
//! wet and how steep, and what it bears. Taken from the living animals each
//! is made of (`docs/research/beasts-at-large.md`), and where two of them
//! disagree, from the one whose skin and blood it has.
//!
//! From that and from what a place is like follows how ill at ease it is
//! there. Ill at ease for long enough, it moves on: see `wild.rs`.

use super::acts::Kind;
use super::smooth;

/// What a place is like for whoever stands there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Here {
    /// Degrees, over the whole year.
    pub mean: f32,
    /// Degrees, now: with the season and the hour.
    pub warmth: f32,
    /// How much it rains, from 0 to 1, as `biome::Climate` has it.
    pub rain: f32,
    /// How steep it is, in degrees.
    pub steep: f32,
    /// Metres over the water; below 0 it is under it.
    pub high: f32,
}

/// From what to what: beyond the outer two it can not live, and between the
/// inner two it lacks nothing.
#[derive(Clone, Copy, Debug)]
pub struct Span(pub [f32; 4]);

impl Span {
    /// How far off what it likes that is: 0 is nothing, 1 as much as it can
    /// bear, and more is more than that.
    pub fn lacks(&self, v: f32) -> f32 {
        let [least, low, high, most] = self.0;
        if v < low {
            (low - v) / (low - least)
        } else if v > high {
            (v - high) / (most - high)
        } else {
            0.0
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Range {
    /// Degrees.
    pub warmth: Span,
    pub rain: Span,
    /// Steeper than that, in degrees, it does not go.
    pub climbs: f32,
    /// How many live together: from, to.
    pub band: (u32, u32),
    /// How many there are of it, against the others.
    pub common: f32,
}

/// What it is that it minds most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Minds {
    Cold,
    Heat,
    Drought,
    Wet,
    Steepness,
    Water,
}

impl Minds {
    pub fn told(self) -> &'static str {
        match self {
            Minds::Cold => "too cold",
            Minds::Heat => "too hot",
            Minds::Drought => "too dry",
            Minds::Wet => "too wet",
            Minds::Steepness => "too steep",
            Minds::Water => "nothing but water",
        }
    }
}

/// From here on it is not at ease.
pub const UNEASY: f32 = 0.5;

/// Degrees by which the hour makes it warmer or colder than the day's mean:
/// most in the middle of the afternoon, and the more the drier the air is,
/// for water in the air keeps the night warm.
pub fn by_the_hour(hour: f32, rain: f32) -> f32 {
    let swing = 8.5 - 5.5 * rain.clamp(0.0, 1.0);
    swing * ((hour - 9.0) / 24.0 * std::f32::consts::TAU).sin()
}

impl Kind {
    /// Those that live wild. People do not, and the cliff squatter waits for
    /// cliffs that can be climbed.
    pub const WILD: [Kind; 7] = [
        Kind::BurrowLeopard,
        Kind::CrocLeaper,
        Kind::Cragwing,
        Kind::Rollback,
        Kind::Condor,
        Kind::BogHorse,
        Kind::Silverleap,
    ];

    pub fn range(self) -> Range {
        let of = |warmth, rain, climbs, band, common| Range {
            warmth: Span(warmth),
            rain: Span(rain),
            climbs,
            band,
            common,
        };
        match self {
            // The wombat's: it suffers above 25 degrees and has a hole for
            // the winter. The leopard's coat stands frost.
            Kind::BurrowLeopard => of(
                [-14.0, 0.0, 25.0, 34.0],
                [0.05, 0.25, 0.85, 1.10],
                30.0,
                (1, 1),
                0.8,
            ),
            // The crocodile's blood wants 30 to 33 degrees: under 16 it does
            // not eat, and at 7 it cannot walk straight. The kangaroo pants
            // through what is too much.
            Kind::CrocLeaper => of(
                [7.0, 20.0, 34.0, 43.0],
                [-0.15, 0.05, 0.60, 0.95],
                24.0,
                (2, 4),
                1.0,
            ),
            // The nuthatch stays where it is all winter.
            Kind::Cragwing => of(
                [-18.0, -2.0, 22.0, 33.0],
                [0.00, 0.20, 0.90, 1.20],
                40.0,
                (3, 6),
                1.0,
            ),
            // The armadillo's: bare and lean. Hard winters and dry land have
            // stopped it wherever it came.
            Kind::Rollback => of(
                [2.0, 15.0, 32.0, 41.0],
                [-0.05, 0.12, 0.70, 1.00],
                26.0,
                (1, 3),
                1.0,
            ),
            // The jackdaw's: nearly anywhere.
            Kind::Condor => of(
                [-12.0, 3.0, 28.0, 38.0],
                [-0.30, 0.00, 0.80, 1.15],
                34.0,
                (2, 5),
                0.9,
            ),
            // The salamander's: a wet bare skin that breathes. Warm it
            // smothers, and dry it dies.
            Kind::BogHorse => of(
                [-7.0, 2.0, 18.0, 26.0],
                [0.20, 0.45, 1.00, 1.60],
                16.0,
                (2, 5),
                1.0,
            ),
            // The gorilla of the mountains, where days have 20 degrees and
            // nights 9, and the wallaby.
            Kind::Silverleap => of(
                [-4.0, 8.0, 24.0, 33.0],
                [0.12, 0.38, 1.00, 1.60],
                28.0,
                (2, 5),
                0.8,
            ),
            // The gecko's and the toad's.
            Kind::CliffSquatter => of(
                [4.0, 13.0, 29.0, 37.0],
                [0.00, 0.20, 0.90, 1.20],
                90.0,
                (1, 2),
                0.6,
            ),
            Kind::LizardMan | Kind::LizardWoman => of(
                [10.0, 20.0, 36.0, 45.0],
                [-0.20, 0.00, 0.75, 1.10],
                32.0,
                (2, 6),
                0.0,
            ),
            Kind::Man | Kind::Woman => of(
                [-12.0, 10.0, 27.0, 38.0],
                [-0.10, 0.10, 0.85, 1.20],
                32.0,
                (2, 6),
                0.0,
            ),
        }
    }

    /// How ill at ease it is at a place, and what it minds most there.
    pub fn minds(self, here: &Here) -> (f32, Minds) {
        let r = self.range();
        if here.high < 0.0 {
            return (2.0, Minds::Water);
        }
        let warm = here.warmth > r.warmth.0[2];
        let wet = here.rain > r.rain.0[2];
        let all = [
            (
                r.warmth.lacks(here.warmth),
                if warm { Minds::Heat } else { Minds::Cold },
            ),
            (
                r.rain.lacks(here.rain),
                if wet { Minds::Wet } else { Minds::Drought },
            ),
            (
                1.5 * smooth(0.7, 1.3, here.steep / r.climbs),
                Minds::Steepness,
            ),
        ];
        all.into_iter()
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .expect("three of them")
    }

    /// How well it lives there the whole year, from 0 to 1.
    pub fn thrives(self, here: &Here) -> f32 {
        let year = Here {
            warmth: here.mean,
            ..*here
        };
        (1.0 - self.minds(&year).0).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(warmth: f32, rain: f32) -> Here {
        Here {
            mean: warmth,
            warmth,
            rain,
            steep: 4.0,
            high: 50.0,
        }
    }

    #[test]
    fn every_span_is_in_order_and_somewhere_is_right() {
        for k in Kind::ALL {
            let r = k.range();
            for s in [r.warmth, r.rain] {
                assert!(s.0.windows(2).all(|w| w[0] < w[1]), "{k:?}");
            }
            let mid = |s: Span| 0.5 * (s.0[1] + s.0[2]);
            assert_eq!(k.minds(&at(mid(r.warmth), mid(r.rain).min(1.0))).0, 0.0);
        }
    }

    /// Wherever something can live at all, something of theirs does: only
    /// the coldest and the most barren land is empty.
    #[test]
    fn most_of_the_land_suits_somebody() {
        for w in -6..=34 {
            for r in 1..=9 {
                let here = at(w as f32, r as f32 / 10.0);
                let best = Kind::WILD.iter().map(|k| k.thrives(&here));
                let best = best.fold(0.0, f32::max);
                let hot_and_wet = w > 32 && r > 7;
                assert!(best > 0.3 || hot_and_wet, "{w} degrees, rain {r}: {best}");
            }
        }
        let ice = at(-30.0, 0.1);
        assert!(Kind::WILD.iter().all(|k| k.thrives(&ice) == 0.0));
    }

    #[test]
    fn each_minds_what_it_should() {
        let horse = Kind::BogHorse;
        assert_eq!(horse.minds(&at(33.0, 0.8)).1, Minds::Heat);
        assert_eq!(horse.minds(&at(12.0, 0.1)).1, Minds::Drought);
        assert_eq!(Kind::CrocLeaper.minds(&at(2.0, 0.3)).1, Minds::Cold);
        let mut sea = at(12.0, 0.8);
        sea.high = -3.0;
        assert_eq!(horse.minds(&sea).1, Minds::Water);
        let mut wall = at(12.0, 0.8);
        wall.steep = 60.0;
        assert_eq!(horse.minds(&wall).1, Minds::Steepness);
    }

    #[test]
    fn afternoons_are_warm_and_deserts_swing_most() {
        assert!(by_the_hour(15.0, 0.5) > 4.0 && by_the_hour(3.0, 0.5) < -4.0);
        assert!(by_the_hour(15.0, 0.0) > by_the_hour(15.0, 1.0));
    }
}
