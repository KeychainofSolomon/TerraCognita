//! Folds: what the pushes of the plates have made of the land's rock.
//!
//! `drift/grain.rs` has written down for the whole world which way each piece
//! of land was pushed together, how hard, and what of an older push another way
//! is left in it. Here that becomes folds: long waves in the rock that lie
//! across the push, side by side, each rising, running on for some tens of
//! kilometres and dying out while the next takes over. All that hangs on them
//! asks this one place: the ridges of ranges, the bands of hard rock that come
//! up in them, and the cracks that open along and across them.

use crate::field::Field;
use crate::terrain::Planet;
use glam::DVec3;
use std::f64::consts::TAU;

/// What the atlas says of how the land of a place was pushed. Each with its slope.
#[derive(Clone, Copy, Debug)]
pub struct Grain {
    /// Kilometres across the folds of the last push, and from 0 to 1 how much
    /// they show. (While the atlas is made: the metres of rock piled up.)
    pub across: Field,
    pub folded: Field,
    /// The same of a push once before, another way.
    pub once: Field,
    pub crossed: Field,
    /// Million years since rock was last piled up here.
    pub rest: f64,
    /// From 0 to 1: how much of the land lies under sheets of old lava.
    pub traps: Field,
    /// From 0 to 1: how high the folds rise here; each dies out somewhere.
    pub runs: Field,
    /// Metres that the layers of rock sag and arch over whole countries.
    pub level: Field,
    /// Rain, and warmth at the sea's level.
    pub rain: f64,
    pub warmth: f64,
}

/// Kilometres from fold to fold: of the last push and of the one before.
pub(crate) const APART: [f64; 2] = [12.5, 19.0];

/// The folds of a place.
#[derive(Clone, Copy, Debug)]
pub struct Folds {
    /// From 0 to 1: how much of the land's shape is theirs.
    pub much: Field,
    /// From 0 in the troughs to 1 on the crests, sharp above and wide below.
    pub ridge: Field,
    /// From -1 to 1, evenly: how the beds rise and sink.
    pub beds: Field,
}

impl Folds {
    const NONE: Self = Self {
        much: Field {
            value: 0.0,
            slope: DVec3::ZERO,
        },
        ridge: Field {
            value: 0.5,
            slope: DVec3::ZERO,
        },
        beds: Field {
            value: 0.0,
            slope: DVec3::ZERO,
        },
    };
}

/// The cosine of so many turns.
fn wave(turns: Field) -> Field {
    let (s, c) = (libm::sin(TAU * turns.value), libm::cos(TAU * turns.value));
    Field {
        value: c,
        slope: turns.slope * (-TAU * s),
    }
}

impl Grain {
    /// How much the folds of the last push and of the one before show, from
    /// 0 to 1, from the metres of rock that each piled up. Where pushes from
    /// two sides met, the way across them is not sure, and there are no folds
    /// to speak of.
    pub(crate) fn shows(&self, radius: f64) -> [f64; 2] {
        let of = |across: Field, metres: Field| {
            let sure = across.slope.length() * 1000.0 / radius;
            crate::plates::smooth(350.0, 2600.0, metres.value)
                * crate::plates::smooth(0.10, 0.42, sure)
        };
        [
            of(self.across, self.folded),
            0.7 * of(self.once, self.crossed),
        ]
    }
}

impl Planet {
    /// How the land of a place was pushed; nothing on a moon.
    pub fn grain(&self, direction: DVec3) -> Option<Grain> {
        self.atlas().map(|a| a.grain(direction))
    }

    /// The folds of a place, from what the atlas says of it.
    pub(crate) fn folds(&self, grain: &Grain) -> Folds {
        // (What lies under sheets of lava does not show.)
        let bare = grain.traps * -1.0 + 1.0;
        let one = [grain.across, grain.folded.at_most(1.0) * bare, grain.runs];
        let two = [grain.once, grain.crossed.at_most(1.0) * bare, grain.runs];
        let (last, first) = (self.set_of_folds(0, one), self.set_of_folds(1, two));
        match (last, first) {
            (None, None) => Folds::NONE,
            (Some(one), None) | (None, Some(one)) => one,
            // Folded twice: domes and basins where the two cross.
            (Some(a), Some(b)) => {
                let all = a.much + b.much * (a.much * -1.0 + 1.0);
                let share = b.much.value / (a.much.value + b.much.value);
                let mixed = |a: Field, b: Field| a * (1.0 - share) + b * share;
                Folds {
                    much: all,
                    ridge: mixed(a.ridge, b.ridge),
                    beds: mixed(a.beds, b.beds),
                }
            }
        }
    }

    /// The way of the last push at a place, along the ground, and from 0 to 1
    /// how much all that breaks or stands there keeps to it; and the kilometres
    /// across the folds.
    pub(crate) fn push(&self, direction: DVec3) -> Option<(DVec3, f64, Field)> {
        let grain = self.grain(direction)?;
        let much = grain.folded.value.min(1.0);
        let way = grain
            .across
            .slope
            .reject_from(direction)
            .normalize_or_zero();
        Some((way, much, grain.across))
    }

    /// From 1 where mountains rise now to 0 where they rose long ago or never.
    pub(crate) fn youth(&self, direction: DVec3) -> f64 {
        self.grain(direction)
            .map_or(0.0, |g| libm::exp(-g.rest / 60.0))
    }

    fn set_of_folds(&self, set: usize, [across, much, runs]: [Field; 3]) -> Option<Folds> {
        if much.value < 0.01 {
            return None;
        }
        // (They swing a little: that is in the atlas already.)
        let turns = across * (1.0 / APART[set]);
        let runs = runs * 0.75 + 0.25;
        let (one, two) = (wave(turns), wave(turns * 2.17 + 0.3));
        let beds = one * 0.8 + two * 0.2;
        let up = (one * 0.62 + two * 0.38) * runs * 0.5 + 0.5;
        Some(Folds {
            much,
            // (Sharp above: what was soft in the troughs is gone.)
            ridge: up * up * 0.75 + up * 0.25,
            beds: beds * (runs * 0.6 + 0.4),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biome;

    fn world() -> Planet {
        Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH)
    }

    /// Places strewn over the land, with how high they lie.
    fn land(planet: &Planet, count: u32) -> Vec<(DVec3, f64)> {
        (0..count)
            .filter_map(|k| {
                let y = 1.0 - (2.0 * f64::from(k) + 1.0) / f64::from(count);
                let (r, a) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
                let d = DVec3::new(r * libm::cos(a), y, r * libm::sin(a));
                let high = planet.unwatered(d, 3000.0).value;
                (high > 0.0).then_some((d, high))
            })
            .collect()
    }

    /// Where land was pushed, one goes up and down on the way across it and
    /// keeps to a ridge or a valley on the way along: folds lie side by side.
    #[test]
    fn folds_lie_across_the_push() {
        let planet = world();
        let (mut over, mut along, mut many) = (0.0, 0.0, 0);
        for (d, _) in land(&planet, 30_000) {
            let Some((way, much, _)) = planet.push(d) else {
                continue;
            };
            if much < 0.8 {
                continue;
            }
            many += 1;
            let beds = |way: DVec3| {
                let at = |m: f64| {
                    let to = crate::cube::unit(d + way * (m / planet.radius));
                    planet.folds(&planet.grain(to).expect("plates")).beds.value
                };
                (at(0.0) - at(3000.0)).abs()
            };
            over += beds(way);
            along += beds(d.cross(way));
        }
        println!("{many} places: across {over:.0}, along {along:.0}");
        assert!(many > 200, "much of the land was pushed: {many}");
        assert!(over > 2.5 * along);
    }

    /// The side of a range that the wind comes from is wetter than the one
    /// behind it, for whoever asks for the climate.
    #[test]
    fn it_is_drier_behind_a_range() {
        let planet = world();
        let weather = crate::weather::Weather::new(crate::weather::Settings {
            seed: 1,
            day: 86_400.0,
            radius: planet.radius,
        });
        let (mut before, mut behind, mut many) = (0.0, 0.0, 0);
        for (d, high) in land(&planet, 60_000) {
            let wind = weather.belt_wind(d);
            if high < 1800.0 || wind.length() < 0.5 * crate::weather::BELT_WIND {
                continue;
            }
            // By how much each is wetter or drier than its belt would be.
            let share = |far: f64| {
                let to = crate::cube::unit(d + wind.normalize() * (far / planet.radius));
                let low = (0.0..1200.0).contains(&planet.unwatered(to, 9000.0).value);
                let belt = biome::climate(to.as_vec3(), 0.0, planet.pull()).rain;
                (low && belt > 0.1).then(|| f64::from(planet.climate(to, 0.0).rain / belt))
            };
            if let (Some(a), Some(b)) = (share(-180_000.0), share(180_000.0)) {
                before += a;
                behind += b;
                many += 1;
            }
        }
        println!("{many} ranges: before {before:.1}, behind {behind:.1}");
        assert!(many > 15, "{many}");
        assert!(behind < 0.7 * before);
    }

    /// What is rare stands where its cause is, there are many kinds of country,
    /// and none takes the world.
    #[test]
    fn country_has_causes_and_is_many() {
        let planet = world();
        let mut kinds = std::collections::HashMap::<String, usize>::new();
        let (mut alien, mut oil, mut away) = (0usize, 0usize, 0usize);
        let all = land(&planet, 30_000);
        for (d, high) in &all {
            let high = *high as f32;
            let c = planet.climate(*d, high);
            let cover = biome::cover(c, high, 0.02);
            alien += usize::from(cover.is_alien());
            if matches!(cover, biome::Cover::TarLake | biome::Cover::SeepHeath) {
                oil += 1;
                // It seeps up before a range, not in it.
                let place = planet.place(*d).expect("plates");
                away += usize::from(place.belt.value > 0.25);
            }
            *kinds
                .entry(biome::name(biome::zone(c.warmth), cover, high))
                .or_default() += 1;
        }
        let share = |n: usize| 100.0 * n as f64 / all.len() as f64;
        let most = kinds.iter().max_by_key(|k| k.1).expect("land");
        println!(
            "{} kinds of country, most of it {} ({:.1}%); {:.1}% strange; seeps {oil}, {away} in a range",
            kinds.len(),
            most.0,
            share(*most.1),
            share(alien)
        );
        assert!(kinds.len() >= 45, "{}", kinds.len());
        assert!(share(*most.1) < 18.0);
        assert!((8.0..26.0).contains(&share(alien)));
        for name in ["Land before trees", "Coal swamp", "Mammoth steppe"] {
            assert!(kinds.contains_key(name), "{name}");
        }
        assert!(oil > 20 && away * 4 < oil, "{oil} {away}");
    }

    /// Old land has old cliffs.
    #[test]
    fn walls_have_worn_as_long_as_their_land_has_stood() {
        let planet = world();
        let (mut young, mut old) = (Vec::new(), Vec::new());
        for (d, _) in land(&planet, 12_000) {
            let id = crate::cube::PatchId::containing(d, 13);
            let youth = planet.youth(d);
            if (0.2..0.6).contains(&youth) {
                continue;
            }
            if let Some(wall) = planet.wall_in(id) {
                let to = if youth > 0.5 { &mut young } else { &mut old };
                to.push(wall.age as f64);
            }
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        println!("{} young, {} old", young.len(), old.len());
        assert!(young.len() > 10 && old.len() > 10);
        assert!(mean(&young) + 15.0 < mean(&old));
    }
}
