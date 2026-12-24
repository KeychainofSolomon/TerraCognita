//! Every volcano of a world as a few numbers, and its eruptions for any date.
//!
//! Nothing here is drawn and nothing here steps through time. A volcano's
//! chamber fills at a known rate and lets go when it is full, so "how full
//! is it now" and "when does it next erupt" are sums, not a simulation. A
//! minute and a million years cost the same, and whoever asks first makes no
//! difference.
//!
//! Time is in years from today: the past is negative. Volumes are in cubic
//! kilometres. See `docs/research/volcanism.md`, section 3.

use crate::plates::{Meeting, Plates, tallest};
use crate::seed::{Subsystem, derive, mix};
use glam::DVec3;
use std::f64::consts::PI;

/// Years it takes the planet's inner heat to fall to a share of 1/e. With
/// this, a world as old as Earth was about five times as hot inside when it
/// was new, which is what its decaying elements gave.
const COOLING: f64 = 2.8e9;

/// How strongly the inside of the planet feeds its volcanoes at a time, as
/// a multiple of today.
pub fn heat(when: f64) -> f64 {
    libm::exp(-when / COOLING)
}

/// Eruptions are counted in thousands: each thousand lets out exactly a
/// thousand times the usual amount, so a date is found by dividing.
const THOUSAND: usize = 1000;
/// The shortest and the longest wait, as multiples of the usual one, before
/// the thousand is evened out.
const WAITS: (f64, f64) = (0.05, 8.0);

/// What feeds a volcano.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A hot column from deep down, under the middle of a plate.
    HotSpot,
    /// Above a plate that dives.
    Arc,
    /// Where two plates part.
    Rift,
}

/// One volcano.
#[derive(Clone, Copy, Debug)]
pub struct Mount {
    /// Where it stands, as a direction from the planet's middle.
    pub at: DVec3,
    pub source: Source,
    /// Cubic kilometres of melt a year into its chamber, today.
    pub supply: f64,
    /// Cubic kilometres that its chamber holds.
    pub chamber: f64,
    /// The share of the chamber that one usual eruption lets out: how
    /// squeezable the melt is, times the pressure the walls bear.
    pub give: f64,
    /// Of what leaves the chamber, the share that reaches the surface. The
    /// rest freezes inside the mountain.
    pub share: f64,
    /// When its source began to feed it, and when it stops.
    pub born: f64,
    pub dies: f64,
    /// Metres up for each metre along: how steep its rock lies.
    pub slope: f64,
    seed: u64,
}

/// One eruption.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eruption {
    /// Which of its volcano's eruptions, counted from its birth.
    pub number: u64,
    pub when: f64,
    /// Cubic kilometres that left the chamber.
    pub let_out: f64,
    /// Cubic kilometres of it that reached the surface.
    pub surfaced: f64,
}

fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

impl Mount {
    /// A volcano from its numbers alone.
    #[allow(clippy::too_many_arguments)]
    pub fn alone(
        at: DVec3,
        source: Source,
        supply: f64,
        chamber: f64,
        give: f64,
        share: f64,
        (born, dies): (f64, f64),
        slope: f64,
        seed: u64,
    ) -> Self {
        Self {
            at,
            source,
            supply,
            chamber,
            give,
            share,
            born,
            dies,
            slope,
            seed,
        }
    }

    /// Cubic kilometres that one usual eruption lets out of the chamber.
    pub fn usual(&self) -> f64 {
        self.chamber * self.give
    }

    /// Years between eruptions today, on average.
    pub fn every(&self) -> f64 {
        self.usual() / self.supply
    }

    /// All the melt its source would give it from its birth to the end of
    /// time, as the planet cools.
    fn all(&self) -> f64 {
        self.supply * COOLING * heat(self.born)
    }

    /// Cubic kilometres of melt that have come into it from its birth until
    /// a time.
    pub fn taken_in(&self, when: f64) -> f64 {
        let span = when.min(self.dies) - self.born;
        if span <= 0.0 {
            return 0.0;
        }
        -self.all() * libm::expm1(-span / COOLING)
    }

    /// The time by which so much melt has come into it. The reverse of
    /// [`Self::taken_in`], for amounts that it does reach.
    fn time_of(&self, melt: f64) -> f64 {
        self.born - COOLING * libm::log1p(-melt / self.all())
    }

    /// The waits of one thousand of its eruptions, evened out so that they
    /// add up to a thousand, and added up as they go: entry `i` is the melt,
    /// in usual eruptions, that has come in since the thousand began when
    /// eruption `i` of it lets go.
    fn waits(&self, thousand: u64) -> Vec<f64> {
        let base = mix(self.seed ^ thousand.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mut out: Vec<f64> = (0..THOUSAND as u64)
            .map(|i| {
                let u = unit(mix(base.wrapping_add(i.wrapping_mul(0xc2b2_ae3d_27d4_eb4f))));
                // Waits spread as found for real volcanoes: many short, few
                // long. Never under a floor, never without end.
                (-libm::log((1.0 - u).max(1.0e-300))).clamp(WAITS.0, WAITS.1)
            })
            .collect();
        let sum: f64 = out.iter().sum();
        let mut so_far = 0.0;
        for w in &mut out {
            so_far += *w * THOUSAND as f64 / sum;
            *w = so_far;
        }
        // Each thousand ends exactly on its mark.
        out[THOUSAND - 1] = THOUSAND as f64;
        out
    }

    /// How many eruptions it has had by a time.
    pub fn before(&self, when: f64) -> u64 {
        let filled = self.taken_in(when) / self.usual();
        let thousand = (filled / THOUSAND as f64).floor();
        let within = filled - thousand * THOUSAND as f64;
        let waits = self.waits(thousand as u64);
        let done = waits.partition_point(|&w| w <= within);
        thousand as u64 * THOUSAND as u64 + done as u64
    }

    /// One of its eruptions by number, counted from 0. `None` if its source
    /// stops before that one.
    pub fn eruption(&self, number: u64) -> Option<Eruption> {
        let thousand = number / THOUSAND as u64;
        let i = (number % THOUSAND as u64) as usize;
        let waits = self.waits(thousand);
        let since = if i == 0 { 0.0 } else { waits[i - 1] };
        let melt = (thousand as f64 * THOUSAND as f64 + waits[i]) * self.usual();
        if melt > self.taken_in(self.dies) {
            return None;
        }
        let let_out = (waits[i] - since) * self.usual();
        Some(Eruption {
            number,
            when: self.time_of(melt),
            let_out,
            surfaced: let_out * self.share,
        })
    }

    /// Its first eruption after a time.
    pub fn next(&self, when: f64) -> Option<Eruption> {
        let mut number = self.before(when);
        // Rounding at the very moment of an eruption may leave it a hair
        // behind: step past it.
        loop {
            let e = self.eruption(number)?;
            if e.when > when {
                return Some(e);
            }
            number += 1;
        }
    }

    /// From 0 to 1: how far its chamber has filled since its last eruption,
    /// of what its next one will let out. What the signs before an eruption
    /// are read from. 0 for a volcano whose source has stopped.
    pub fn fill(&self, when: f64) -> f64 {
        if when >= self.dies || when <= self.born {
            return 0.0;
        }
        let Some(next) = self.next(when) else {
            return 0.0;
        };
        let melt = self.taken_in(when);
        let at_next = self.taken_in(next.when);
        (1.0 - (at_next - melt) / next.let_out).clamp(0.0, 1.0)
    }

    /// Metres from its foot to its top at a time: all the rock it was given,
    /// lying as a cone at its slope, and never higher than rock can stand.
    pub fn rise(&self, when: f64, gravity: f64) -> f64 {
        let rock = self.taken_in(when) * 1.0e9;
        libm::cbrt(3.0 * rock * self.slope * self.slope / PI).min(tallest(gravity))
    }
}

/// Every volcano of a world.
pub struct Volcanoes {
    pub mounts: Vec<Mount>,
}

/// Of the melt that leaves a chamber, the share that reaches the surface.
/// Most freezes on the way: a tenth to a fifth comes out.
const SHARE: f64 = 0.15;

/// Cubic kilometres that the usual eruption of a volcano over a diving plate
/// brings to the surface, from a number between 0 and 1. From a thousandth
/// of a cubic kilometre to thirty. A volcano with a tenfold chamber erupts a
/// tenth as often, so for the world to have great eruptions as often as the
/// Earth has (each tenfold size some four times as seldom), there must be
/// more volcanoes with great chambers than with small ones: tenfold size,
/// twice as many.
fn arc_eruption(u: f64) -> f64 {
    let (least, most): (f64, f64) = (0.001, 30.0);
    let (a, b) = (libm::pow(least, 0.3), libm::pow(most, 0.3));
    libm::pow(a + u * (b - a), 1.0 / 0.3)
}

/// Kilometres between the places that are asked whether a volcano stands
/// there. Real ones along a diving edge stand some tens of kilometres apart.
const SPACING: f64 = 90.0;

impl Volcanoes {
    pub fn new(plates: &Plates) -> Self {
        // Its own randomness, apart from that of the plates themselves.
        let seed = derive(plates.settings.seed, Subsystem::Plates, 0x766f_6c63);
        let radius = plates.settings.radius;
        let mut mounts = Vec::new();

        // Over each hot spot. Its numbers are read off the mountain that
        // the world already builds there, so that the two agree.
        for (i, spot) in plates.hot_spots.iter().enumerate() {
            let place = plates.at(spot.at);
            let built = plates.volcano(spot, place.plate);
            let speed = place.motion.length().max(0.0002);
            let stay = 2.0 * built.reach / speed;
            let rock = PI / 3.0 * built.reach * built.reach * built.rise / 1.0e9;
            let h = mix(seed ^ 0x5907 ^ (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
            // Somewhere in its life: the plate has carried it part of the
            // way across its source.
            let born = -stay * (0.15 + 0.7 * unit(mix(h ^ 1)));
            let chamber = 4.0 * libm::pow(10.0, unit(mix(h ^ 2)));
            mounts.push(Mount {
                at: spot.at,
                source: Source::HotSpot,
                supply: rock / stay,
                chamber,
                // Runny melt with little gas: it lets out little at a time.
                give: 0.001,
                share: SHARE,
                born,
                dies: born + stay,
                slope: built.rise / built.reach,
                seed: mix(h ^ 3),
            });
        }

        // Along the edges of plates. Places spread evenly over the sphere
        // are asked in turn.
        let area = 4.0 * PI * (radius / 1000.0) * (radius / 1000.0);
        let count = ((area / (SPACING * SPACING)) as u64).clamp(2000, 80_000);
        let golden = PI * (3.0 - 5.0_f64.sqrt());
        for i in 0..count {
            let y = 1.0 - 2.0 * (i as f64 + 0.5) / count as f64;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let turn = golden * i as f64;
            let p = DVec3::new(r * libm::cos(turn), y, r * libm::sin(turn));
            let place = plates.at(p);
            let h = mix(seed ^ 0xa4c ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            if unit(mix(h ^ 1)) >= place.volcanic {
                continue;
            }
            // The faster the plates move against each other, the more melt.
            let pace = (place.closing.abs() / 0.05).clamp(0.1, 2.0);
            let life = 2.0e5 * libm::pow(10.0, unit(mix(h ^ 2)));
            let born = -life * unit(mix(h ^ 3));
            let mount = match place.meeting {
                Meeting::Overriding => {
                    // Sticky melt full of gas: it lets out much at once.
                    let give = 0.005 + 0.015 * unit(mix(h ^ 6));
                    Mount {
                        at: p,
                        source: Source::Arc,
                        supply: 0.006 * pace * (0.4 + 1.2 * unit(mix(h ^ 4))),
                        chamber: arc_eruption(unit(mix(h ^ 5))) / (SHARE * give),
                        give,
                        share: SHARE,
                        born,
                        dies: born + life,
                        slope: 0.25,
                        seed: mix(h ^ 7),
                    }
                }
                Meeting::Parting => Mount {
                    at: p,
                    source: Source::Rift,
                    supply: 0.004 * pace * (0.4 + 1.2 * unit(mix(h ^ 4))),
                    // A sheet of melt along the crack, let out seldom.
                    chamber: 10.0 * libm::pow(10.0, 2.0 * unit(mix(h ^ 5))),
                    give: 0.001,
                    share: SHARE,
                    born,
                    dies: born + life,
                    slope: 0.04,
                    seed: mix(h ^ 7),
                },
                _ => continue,
            };
            mounts.push(mount);
        }
        Self { mounts }
    }

    /// The eruptions of a span that brought at least so many cubic
    /// kilometres to the surface, in order of time, each with the number of
    /// its volcano. For the history of a world and the labs of life.
    pub fn great(&self, from: f64, to: f64, least: f64) -> Vec<(usize, Eruption)> {
        let mut out = Vec::new();
        for (which, m) in self.mounts.iter().enumerate() {
            // A volcano that could never bring up so much is not gone
            // through: the small restless ones have eruptions without number.
            if m.usual() * m.share * WAITS.1 < least {
                continue;
            }
            let mut number = m.before(from);
            while let Some(e) = m.eruption(number) {
                if e.when > to {
                    break;
                }
                if e.when > from && e.surfaced >= least {
                    out.push((which, e));
                }
                number += 1;
            }
        }
        out.sort_by(|a, b| a.1.when.total_cmp(&b.1.when));
        out
    }

    /// How many eruptions a year the volcanoes of one kind have at a time,
    /// on average, whose usual eruption brings at least so much to the
    /// surface.
    pub fn a_year(&self, source: Source, when: f64, least: f64) -> f64 {
        self.mounts
            .iter()
            .filter(|m| m.source == source && m.born < when && when < m.dies)
            .filter(|m| m.usual() * m.share >= least)
            .map(|m| heat(when) / m.every())
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plates::Settings;

    fn world(seed: u64) -> Plates {
        Plates::new(Settings {
            seed,
            radius: 6_371_000.0,
            count: None,
            gravity: 9.81,
            ocean: 0.6,
            hot_spots: 8,
        })
    }

    /// A volcano that lives for as long as a test needs.
    fn lone(supply: f64, chamber: f64, give: f64, span: (f64, f64)) -> Mount {
        Mount::alone(
            DVec3::Y,
            Source::Arc,
            supply,
            chamber,
            give,
            0.15,
            span,
            0.25,
            77,
        )
    }

    /// The first safeguard: eruptions come from the seed and nothing else.
    #[test]
    fn the_same_world_twice_gives_the_same_eruptions() {
        let (a, b) = (Volcanoes::new(&world(3)), Volcanoes::new(&world(3)));
        assert_eq!(a.mounts.len(), b.mounts.len());
        assert!(a.mounts.len() > 20, "only {} volcanoes", a.mounts.len());
        for (m, n) in a.mounts.iter().zip(&b.mounts) {
            assert_eq!(m.next(0.0), n.next(0.0));
            assert_eq!(m.before(0.0), n.before(0.0));
        }
        assert_eq!(a.great(-1.0e5, 0.0, 1.0), b.great(-1.0e5, 0.0, 1.0));
        // And another world is another world.
        let c = Volcanoes::new(&world(4));
        assert_ne!(
            a.mounts.iter().map(|m| m.before(0.0)).collect::<Vec<_>>(),
            c.mounts.iter().map(|m| m.before(0.0)).collect::<Vec<_>>()
        );
    }

    /// Nothing is made or lost: what the eruptions let out over a thousand
    /// million years is what came in, to within the one that is still filling.
    #[test]
    fn rock_let_out_equals_rock_taken_in() {
        let m = lone(0.001, 500.0, 0.02, (-1.0e9, 1.0));
        let count = m.before(0.0);
        assert!(count > 50_000, "{count}");
        // Whole thousands let out exactly a thousand usual eruptions each;
        // the rest is added up one by one.
        let whole = count / 1000 * 1000;
        let mut out = whole as f64 * m.usual();
        for n in whole..count {
            out += m.eruption(n).unwrap().let_out;
        }
        let taken = m.taken_in(0.0);
        assert!(
            taken - out >= 0.0 && taken - out < WAITS.1 * m.usual(),
            "in {taken}, out {out}"
        );
        // The planet was hotter: more came in than today's rate would give.
        assert!(taken > 0.001 * 1.0e9 * 1.1, "{taken}");
        // One by one over a stretch, the same holds, and a fixed share of
        // it reaches the surface.
        let (a, b) = (m.before(-2.0e6), m.before(-1.0e6));
        let (mut let_out, mut surfaced) = (0.0, 0.0);
        for n in a..b {
            let e = m.eruption(n).unwrap();
            let_out += e.let_out;
            surfaced += e.surfaced;
        }
        let came = m.taken_in(-1.0e6) - m.taken_in(-2.0e6);
        assert!((let_out - came).abs() < 2.0 * WAITS.1 * m.usual());
        assert!((surfaced - 0.15 * let_out).abs() < 1.0e-6 * let_out);
    }

    #[test]
    fn no_volcano_stands_higher_than_rock_can() {
        for seed in 1..4 {
            let plates = world(seed);
            let all = Volcanoes::new(&plates);
            for m in &all.mounts {
                let top = m.rise(m.dies, 9.81);
                assert!(top <= tallest(9.81), "{top} m");
                assert!(top > 0.0);
            }
            // A hot spot's volcano ends as high as the land shows it.
            for (m, spot) in all.mounts.iter().zip(&plates.hot_spots) {
                assert_eq!(m.source, Source::HotSpot);
                let built = plates.volcano(spot, plates.at(spot.at).plate);
                let top = m.rise(m.dies, 9.81);
                assert!(
                    (top - built.rise).abs() < 0.02 * built.rise,
                    "{top} against {}",
                    built.rise
                );
            }
        }
        // And on a heavy world a great supply still stops at the limit.
        let giant = lone(1.0, 10.0, 0.001, (-1.0e8, 1.0));
        assert_eq!(giant.rise(0.0, 25.0), tallest(25.0));
    }

    /// The second safeguard: a volcano cannot go off twice in a breath.
    #[test]
    fn no_wait_is_shorter_than_its_floor() {
        let m = lone(0.002, 40.0, 0.01, (-3.0e6, 1.0e6));
        let first = m.before(-1.0e5);
        let mut last = m.eruption(first).unwrap();
        let mut shortest = f64::MAX;
        let mut longest: f64 = 0.0;
        for n in first + 1..first + 5000 {
            let e = m.eruption(n).unwrap();
            assert!(e.when > last.when);
            shortest = shortest.min(e.when - last.when);
            longest = longest.max(e.when - last.when);
            last = e;
        }
        let usual = m.every();
        assert!(shortest > 0.8 * WAITS.0 * usual, "{shortest} of {usual}");
        assert!(longest < 1.2 * WAITS.1 * usual, "{longest} of {usual}");
        // They are uneven, as real ones are.
        assert!(longest > 4.0 * shortest);
    }

    /// Geological time and play agree: going from eruption to eruption
    /// arrives where a jump arrives.
    #[test]
    fn jumping_to_a_date_equals_stepping_to_it() {
        let m = lone(0.003, 10.0, 0.001, (-2.0e6, 1.0e6));
        let (from, to) = (-40_000.0, 1234.5);
        let mut number = m.before(from);
        let mut when = from;
        while let Some(e) = m.next(when) {
            if e.when > to {
                break;
            }
            assert_eq!(e.number, number);
            number += 1;
            when = e.when;
        }
        assert_eq!(number, m.before(to));
        assert!(number - m.before(from) > 10_000);
        // The same eruption, asked by number or come upon in time.
        let e = m.next(to).unwrap();
        assert_eq!(m.eruption(e.number), Some(e));
        assert_eq!(m.before(e.when - 1.0e-6), e.number);
        // To the second: a year has some 31.6 million of them.
        let second = 1.0 / 31_557_600.0;
        assert_eq!(m.before(e.when + second), e.number + 1);
    }

    /// The chamber fills from nothing after an eruption to full before the
    /// next, and never runs backwards between them.
    #[test]
    fn a_chamber_fills_between_its_eruptions() {
        let m = lone(0.001, 300.0, 0.02, (-1.0e7, 1.0e7));
        let a = m.next(0.0).unwrap();
        let b = m.next(a.when).unwrap();
        let span = b.when - a.when;
        let mut last = 0.0;
        for i in 1..100 {
            let f = m.fill(a.when + span * i as f64 / 100.0);
            assert!(f >= last, "{f} after {last}");
            last = f;
        }
        assert!(m.fill(a.when + 0.001 * span) < 0.01);
        assert!(m.fill(b.when - 0.001 * span) > 0.99);
        // Before its birth and after its source has gone: nothing.
        assert_eq!(m.fill(-2.0e7), 0.0);
        assert_eq!(m.before(-2.0e7), 0);
        assert_eq!(m.fill(2.0e7), 0.0);
        assert!(m.next(2.0e7).is_none());
    }

    /// A world like Earth has eruptions at the rate the Earth has: about
    /// fifteen a year of a million cubic metres or more, and a great one
    /// every few thousand years.
    #[test]
    fn a_world_like_earth_erupts_about_as_often() {
        for seed in 1..6 {
            let all = Volcanoes::new(&world(seed));
            // The Earth's count is of volcanoes on land and islands; what
            // erupts unseen along the ridges of the deep sea is not in it.
            let seen = |least| {
                all.a_year(Source::Arc, 0.0, least) + all.a_year(Source::HotSpot, 0.0, least)
            };
            // The Earth: about 15, 4.6, 0.55, 0.07 and 0.014 a year.
            for (least, earth) in [
                (0.001, 15.0),
                (0.01, 4.6),
                (0.1, 0.55),
                (1.0, 0.07),
                (10.0, 0.014),
            ] {
                let here = seen(least);
                assert!(
                    here > earth / 4.0 && here < earth * 4.0,
                    "seed {seed}: {here} a year of {least} km3 or more, the Earth has {earth}"
                );
            }
            let great = all.great(-100_000.0, 0.0, 100.0);
            assert!(
                (1..400).contains(&great.len()),
                "seed {seed}: {} great ones in 100,000 years",
                great.len()
            );
            assert!(great.windows(2).all(|w| w[0].1.when <= w[1].1.when));
            // The planet was more restless when it was young.
            assert!(heat(-4.0e9) > 4.0 && heat(0.0) == 1.0);
        }
    }
}
