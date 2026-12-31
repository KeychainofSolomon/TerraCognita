//! Soil: how deep it lies, how wet it stays, and what that does to a wood.
//!
//! The climate says what could grow in a country. Whether a wood is dense or
//! thin, tall or stunted, and of what, is settled by the ground under it:
//!
//! - **Depth.** Soil lies some two metres deep on the level, thin on a
//!   slope, and gathers where a hollow catches what the slopes lose
//!   (`steady::soil`). Shallow soil holds little water and little root.
//! - **Wet.** Rain, and what runs together in hollows and by rivers; less what
//!   drains off a slope, and what the rock below lets through: lime and sand
//!   drink it, clay holds it up. Sun on the slope is in the climate already.
//! - **Age.** A wood is a patchwork: thickets where a storm, a fire or a slide
//!   made room some decades ago, old high stands with room between the
//!   stems, and gaps that are not closed yet. The wind makes most gaps on
//!   ridges and where roots are shallow.
//!
//! What is wetter or drier than its climate grows what a wetter or drier
//! country would: so a stream has its own trees, and a dry ridge others.
//! (General knowledge of forestry; the numbers are chosen, not looked up.)

use crate::rock::Kind;
use glam::DVec3;

/// What is known of a place before its soil.
#[derive(Clone, Copy, Debug)]
pub struct Under {
    /// From 0 to 1, as the climate has it.
    pub rain: f64,
    /// Degrees over the year.
    pub warmth: f64,
    /// How far the ground leans, in radians.
    pub lean: f64,
    /// Metres that it lies lower than the country round it, on the average of
    /// some sixty metres: above nought in a hollow, below on a ridge.
    pub hollow: f64,
    /// Metres that it stands over a river's or a lake's water near by.
    pub over_water: f64,
    pub rock: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Soil {
    /// Metres.
    pub deep: f64,
    /// As rain: the climate that a plant's roots are in.
    pub wet: f64,
    /// How high a tree gets here, against the highest of its kind.
    pub grows: f64,
    /// Of the places for a tree, how many bear one, in a grown wood.
    pub holds: f64,
}

fn ease(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much of the rain that sinks in stays by the roots, by the rock below.
fn keeps(rock: Kind) -> f64 {
    match rock {
        Kind::Mudstone => 1.12,
        Kind::Basalt => 1.05,
        Kind::Granite => 0.95,
        Kind::Sandstone => 0.86,
        Kind::Limestone => 0.80,
    }
}

impl Soil {
    pub fn of(u: &Under) -> Self {
        let growth = crate::erosion::Here::under(u.rain, u.warmth).plants;
        // What the slopes lose the hollows gather; ridges are swept.
        let gathers = (0.35 * u.hollow).clamp(-0.6, 1.8);
        let deep = (crate::steady::soil(u.lean, growth) * (1.0 + 0.5 * gathers.min(0.0))
            + gathers.max(0.0))
        .max(0.0);
        let stays = keeps(u.rock) * (0.55 + 0.45 * ease(0.1, 1.2, deep));
        let runs_together = 0.20 * ease(0.5, 5.0, u.hollow) * ease(0.08, 0.3, u.rain);
        let by_water = 0.30 * libm::exp(-(u.over_water.max(0.0) / 2.2));
        let wet = (u.rain * stays + runs_together + by_water).clamp(0.0, 1.1);
        let roots = ease(0.1, 1.7, deep);
        let water = ease(0.12, 0.62, wet);
        // Where water stands to the top there is no air for roots.
        let drowned = ease(0.6, 0.1, u.over_water) * ease(0.12, 0.03, u.lean);
        Self {
            deep,
            wet,
            grows: (0.30 + 0.75 * roots * (0.35 + 0.65 * water)) * (1.0 - 0.45 * drowned),
            holds: ((0.18 + 0.82 * roots) * (0.30 + 0.70 * water) * (1.0 - 0.6 * drowned))
                .clamp(0.0, 1.0),
        }
    }
}

/// How a stand of trees is at a place, by when the last storm or fire was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    /// Of the places that the soil would give a tree, how many have one.
    pub share: f64,
    /// Between what shares of full height they are.
    pub from: f64,
    pub to: f64,
}

impl Stand {
    /// `at`: metres in the world, from the planet's centre. `tears`: how
    /// easily the wind makes gaps, from 0 to 1.
    pub fn at(at: DVec3, tears: f64, seed: u64) -> Self {
        let wide = crate::noise::value(at / 110.0, seed ^ 0x57a9);
        let fine = crate::noise::value(at / 38.0, seed ^ 0x57aa);
        // (Noise keeps near its middle: spread out evenly.)
        let age = ease(-0.42, 0.42, wide + 0.45 * fine);
        let gap = ease(0.30 - 0.22 * tears, 0.44 - 0.22 * tears, fine - 0.35 * wide);
        // Young ones stand close and even; old ones far apart, and among them
        // some of every age.
        let share = 1.0 - 0.42 * age;
        Self {
            share: share * (1.0 - 0.88 * gap),
            from: 0.22 + 0.30 * age - 0.05 * gap,
            to: (0.42 + 0.70 * age).min(1.0) * (1.0 - 0.45 * gap),
        }
        .after(Storm::at(at, seed))
    }

    /// The same stand where a storm went through. Not long after, most of it
    /// is down. Half a lifetime on, a thicket has come up in the light: close,
    /// low and all of one age. Later still it is a wood like any other, and
    /// only what lies on the ground tells (`deadwood.rs`).
    pub fn after(self, storm: Storm) -> Self {
        let lately = storm.through * ease(0.45, 0.15, storm.since);
        let thicket = storm.through * ease(0.20, 0.42, storm.since) * ease(0.85, 0.62, storm.since);
        let share = self.share * (1.0 - 0.8 * lately);
        let from = self.from * (1.0 - 0.45 * thicket);
        Self {
            share: share + (1.0 - share) * 0.4 * thicket,
            from,
            to: (self.to * (1.0 - 0.55 * thicket)).max(from + 0.08),
        }
    }
}

/// Storms go through a wood in swathes some hundreds of metres wide. What one
/// did to a place is asked here by all that shows it: the trees that stand
/// (above) and the wood that lies (`deadwood.rs`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Storm {
    /// From 0 to 1: how much a storm went through here.
    pub through: f64,
    /// From 0, yesterday, to 1, a lifetime of trees ago.
    pub since: f64,
    /// Which way it blew, in radians from east.
    pub blew: f64,
}

impl Storm {
    /// Metres across a swathe, about; across the country over which storms
    /// are as long ago; and over which they blew one way.
    const SWATHE: f64 = 420.0;
    const SINCE: f64 = 1300.0;
    const BLEW: f64 = 2600.0;

    /// `at`: metres in the world, from the planet's centre. `seed`: that of
    /// what grows.
    pub fn at(at: DVec3, seed: u64) -> Self {
        let noise = |wide: f64, k: u64| crate::noise::value(at / wide, seed ^ k);
        let through = noise(Self::SWATHE, 0x5701);
        // (Most of a wood has had none: not asked further there.)
        if through <= 0.22 {
            return Self {
                through: 0.0,
                since: 1.0,
                blew: 0.0,
            };
        }
        Self {
            through: ease(0.22, 0.60, through),
            since: (0.5 + 0.6 * noise(Self::SINCE, 0x5702)).clamp(0.0, 1.0),
            blew: std::f64::consts::TAU * noise(Self::BLEW, 0x5703),
        }
    }
}

/// How easily a storm tears a hole into a wood there.
pub fn tears(u: &Under, deep: f64) -> f64 {
    let ridge = ease(0.0, 5.0, -u.hollow);
    (0.25 + 0.45 * ridge + 0.40 * (1.0 - ease(0.2, 1.0, deep))).min(1.0)
}

impl crate::terrain::Planet {
    /// How high the country lies at large in a direction, on the average of
    /// some sixty metres, and on what rock.
    pub fn under_soil(&self, to: DVec3) -> (f64, Kind) {
        let high = self.height(to, 60.0).value;
        (high, self.beds(to, 60.0).at(high).kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Under = Under {
        rain: 0.5,
        warmth: 10.0,
        lean: 0.05,
        hollow: 0.0,
        over_water: 99.0,
        rock: Kind::Granite,
    };

    #[test]
    fn hollows_are_deep_and_wet_and_ridges_bare() {
        let plain = Soil::of(&PLAIN);
        let hollow = Soil::of(&Under {
            hollow: 5.0,
            ..PLAIN
        });
        let ridge = Soil::of(&Under {
            hollow: -6.0,
            lean: 0.45,
            ..PLAIN
        });
        let bank = Soil::of(&Under {
            over_water: 1.5,
            ..PLAIN
        });
        let bog = Soil::of(&Under {
            over_water: 0.0,
            lean: 0.0,
            ..PLAIN
        });
        println!("{plain:?}\n{hollow:?}\n{ridge:?}\n{bank:?}\n{bog:?}");
        assert!(hollow.deep > plain.deep && plain.deep > ridge.deep);
        assert!(hollow.wet > plain.wet && plain.wet > ridge.wet && bank.wet > plain.wet);
        assert!(hollow.grows > ridge.grows * 1.15 && hollow.holds > ridge.holds * 1.15);
        assert!(bog.grows < bank.grows);
        // Lime lets the rain through, clay does not.
        let on = |rock| Soil::of(&Under { rock, ..PLAIN }).wet;
        assert!(on(Kind::Mudstone) > 1.2 * on(Kind::Limestone));
    }

    #[test]
    fn a_wood_is_of_many_ages() {
        let all: Vec<Stand> = (0..4000)
            .map(|k| Stand::at(DVec3::new(f64::from(k) * 9.0, 40.0, 7.0), 0.3, 1))
            .collect();
        let part = |f: &dyn Fn(&Stand) -> bool| {
            all.iter().filter(|s| f(s)).count() as f64 / all.len() as f64
        };
        let (gaps, thickets, old) = (
            part(&|s| s.share < 0.25),
            part(&|s| s.share > 0.8),
            part(&|s| s.to > 0.95),
        );
        println!("gaps {gaps:.2}, thickets {thickets:.2}, old {old:.2}");
        assert!((0.02..0.25).contains(&gaps) && thickets > 0.12 && old > 0.12);
    }

    /// A storm fells a wood, a thicket comes up in the light, and at last it
    /// is a wood again; and storms have been through some of a wood, not all.
    #[test]
    fn a_wood_shows_the_storm_that_went_through_it() {
        let stand = Stand {
            share: 0.8,
            from: 0.4,
            to: 0.9,
        };
        let storm = |since: f64| Storm {
            through: 1.0,
            since,
            blew: 0.0,
        };
        let (lately, mid, long_ago) = (
            stand.after(storm(0.05)),
            stand.after(storm(0.5)),
            stand.after(storm(1.0)),
        );
        assert!(lately.share < 0.25 * stand.share && lately.to == stand.to);
        assert!(mid.share > stand.share && mid.to < 0.6 * stand.to && mid.to > mid.from);
        assert_eq!(long_ago, stand);
        let none = Storm {
            through: 0.0,
            since: 0.3,
            blew: 0.0,
        };
        assert_eq!(stand.after(none), stand);
        let (mut through, mut asked) = (0, 0);
        for k in 0..4000 {
            let at = DVec3::new(6.0e6 + 97.0 * f64::from(k), 3.0e5, 61.0 * f64::from(k));
            let storm = Storm::at(at, 7);
            asked += 1;
            through += usize::from(storm.through > 0.5);
            assert!((0.0..=1.0).contains(&storm.through) && (0.0..=1.0).contains(&storm.since));
        }
        println!("{through} of {asked} places lie in a swathe");
        assert!(through * 20 > asked && through * 3 < asked);
    }
}
