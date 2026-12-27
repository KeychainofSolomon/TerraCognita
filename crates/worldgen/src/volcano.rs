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

use crate::field::Field;
use crate::lingers::{self, Site};
use crate::noise::gradient;
use crate::plates::{Meeting, Plates};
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
    /// Metres from the ground down to the top of its chamber.
    pub deep: f64,
    seed: u64,
}

/// Cubic kilometres to the surface in one usual eruption, from which on a
/// volcano's roof falls in.
const GREAT: f64 = 3.0;

/// The form of a volcano's mountain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Steep, with hollow sides and a small crater.
    Cone,
    /// Wide and low, with a great hole where the roof fell in.
    Caldera,
    /// Flat, of runny lava.
    Shield,
}

/// A volcano's mountain, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub kind: Kind,
    /// From its foot to its top, were there no hole.
    pub rise: f64,
    /// From its middle to its foot.
    pub reach: f64,
    /// Its crater or the hole of its fallen roof: how wide from the middle,
    /// and how deep.
    pub hole: (f64, f64),
    /// What lies on the floor of that hole.
    pub inner: Inner,
}

/// What a crater holds. Few are a round bowl with fire in it: most have a
/// floor of rubble with a smaller pit off to one side where the vent is, or
/// a mound of stiff lava that was squeezed up and plugs it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inner {
    pub kind: Within,
    /// Where its middle lies from the crater's: metres, and the bearing in
    /// radians.
    pub off: (f64, f64),
    /// Metres from its middle to its edge.
    pub wide: f64,
    /// Metres that it lies under the crater's floor; a mound stands over it
    /// by as much.
    pub deep: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Within {
    /// A pit with a lake of molten rock: only where runny melt comes often
    /// enough to keep the vent open. Rare.
    Lake,
    /// A mound of stiff lava over the vent.
    Dome,
    /// A pit of rubble over a vent that has closed.
    Pit,
}

impl Inner {
    /// Metres that it adds to the floor at a distance from its own middle,
    /// and how that changes with the distance.
    pub fn at(&self, away: f64) -> (f64, f64) {
        if away >= self.wide || self.wide <= 0.0 {
            return (0.0, 0.0);
        }
        let s = away / self.wide;
        match self.kind {
            Within::Dome => {
                let left = 1.0 - s * s;
                (
                    self.deep * left * left,
                    -4.0 * self.deep * left * s / self.wide,
                )
            }
            Within::Lake | Within::Pit => {
                // A level floor and a steep wall.
                let t = ((s - 0.62) / 0.38).clamp(0.0, 1.0);
                let wall = t * t * (3.0 - 2.0 * t);
                (
                    -self.deep * (1.0 - wall),
                    self.deep * 6.0 * t * (1.0 - t) / (0.38 * self.wide),
                )
            }
        }
    }
}

impl Shape {
    /// Metres that it adds to the ground at a distance from its middle, and
    /// how that changes with the distance.
    pub fn at(&self, away: f64) -> (f64, f64) {
        if away >= self.reach {
            return (0.0, 0.0);
        }
        // Hollow sides, steepest at the top, and running out level at the
        // foot so that no crease shows where the mountain ends.
        // A cone of sticky lava and cinders is steepest of all: some thirty
        // degrees under its top, a few at its foot.
        let left = 1.0 - away / self.reach;
        let power = if self.kind == Kind::Cone { 3 } else { 2 };
        let mut height = self.rise * left.powi(power);
        let mut change = -f64::from(power) * self.rise * left.powi(power - 1) / self.reach;
        let (wide, depth) = self.hole;
        if wide > 0.0 && away < 1.15 * wide {
            // The floor of the hole is level; its wall is steep.
            let t = ((away - 0.7 * wide) / (0.45 * wide)).clamp(0.0, 1.0);
            let wall = t * t * (3.0 - 2.0 * t);
            // Within the hole the mountain is cut off at the height of its rim.
            let rim = 1.0 - wide / self.reach;
            let top = self.rise * rim.powi(power);
            let floor = top - depth;
            let mixed = floor + (height.min(top) - floor) * wall;
            let inner = if height > top { 0.0 } else { change };
            change = inner * wall + (height.min(top) - floor) * 6.0 * t * (1.0 - t) / (0.45 * wide);
            height = mixed;
        }
        (height, change)
    }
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

impl Eruption {
    /// Years that it goes on: days for a small one, months for a great one.
    /// A stand-in until the kinds of eruption are told apart; a great
    /// explosive one is really over in days, a flood of lava takes years.
    pub fn lasts(&self) -> f64 {
        (2.0 + 20.0 * libm::cbrt(self.surfaced)) / 365.25
    }
}

/// The ways that melt has made for itself inside a volcano and on it. Made
/// from the volcano's own seed, so the same volcano always has the same.
#[derive(Clone, Debug, PartialEq)]
pub struct Plumbing {
    /// Metres from the ground down to the top of the chamber.
    pub deep: f64,
    /// Metres across of the pipe from the chamber to the main vent.
    pub pipe: f64,
    /// Vents on its sides, each fed by a sheet of melt that left the pipe:
    /// the bearing in radians, and how far out as a share of its reach.
    pub side_vents: Vec<(f64, f64)>,
    /// The bearings of the lines along which its flanks split open. Runny
    /// volcanoes have two or three, and erupt along them more than on top.
    pub rifts: Vec<f64>,
    /// Tubes that runny lava left under its own crust as it drained: the
    /// bearing, and from where to where as shares of the reach.
    pub tubes: Vec<(f64, f64, f64)>,
}

/// The manner of an eruption, and so the cloud it makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Burst {
    /// Runny melt: fountains and rivers of fire, and over them a thin haze
    /// of gas that the wind bends at once.
    Fountain,
    /// Sticky melt, little of it: bursts every few minutes that throw
    /// glowing lumps and puffs of ash some hundred metres up.
    Bursts,
    /// A plugged vent that clears itself like a cannon: one dark, tightly
    /// curled cloud shot kilometres high, and over within hours.
    Blast,
    /// A steady roaring jet for hours: a column to the top of the weather
    /// and beyond, where it spreads flat to all sides like a mushroom's
    /// cap or an anvil.
    Column,
}

/// How an eruption comes out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// From the main vent on top.
    Summit,
    /// From a vent on its side.
    Flank,
    /// From a crack that opens along one of its rifts: a row of fountains.
    Fissure,
    /// Sideways: a flank slides off and what was held in bursts out there.
    Blast,
    /// So much leaves that the roof of the chamber falls in.
    Collapse,
    /// Steam alone: water met hot rock. Little warning.
    Steam,
}

/// How restless a volcano is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unrest {
    /// Its source has stopped for good.
    Dead,
    Quiet,
    /// Something moves deep down: slow quakes, a gas without smell.
    Stirring,
    /// The ground over it rises.
    Swelling,
    /// Swarms of small quakes, sharp gas, warm ground.
    Restless,
    /// Days at most.
    Imminent,
    Erupting,
}

/// What can be measured on a volcano before it erupts, from the depths up:
/// the order in which real ones give warning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Signs {
    pub unrest: Unrest,
    /// Slow, deep quakes a day: melt on the move far down.
    pub deep_quakes: f64,
    /// Metres that the ground over the chamber has risen since it last let go.
    pub risen: f64,
    /// Small sharp quakes a day: rock breaking around the rising melt.
    pub quakes: f64,
    /// From 0 to 1: the sharp gases at its vents.
    pub gas: f64,
    /// From 0 to 1: heat at its top. Snow melts, springs change.
    pub warm: f64,
}

/// What a volcano shows of itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    /// From 0 to 1: how much steam or smoke stands over it.
    pub smoke: f64,
    /// From 0 to 1: how much fire shows in its crater.
    pub glow: f64,
    /// Kilometres that its column stands, while it erupts; else 0.
    pub column: f64,
    /// Kilometres from the middle to the edge of the flat cloud at its top.
    pub crown: f64,
    /// From 0 to 1: how much of what it throws up is ash.
    pub ash: f64,
}

/// Ash in the air and on the ground at a place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ash {
    /// From 0 to 1: how thickly it is falling.
    pub falls: f64,
    /// From 0 to 1: how much of it lies.
    pub lies: f64,
    /// Kilometres that the column of the volcano it comes from stands high.
    pub column: f64,
    /// Metres to that volcano.
    pub away: f64,
    /// How much of it has been grown over and taken into the ground here:
    /// a layer that stays. In the same measure as `lies`, and it can pass 1
    /// where eruption has followed eruption.
    pub layer: f64,
}

/// How many of a volcano's last eruptions are asked for their ash, and for
/// how many years after its end one is asked.
const PAST_ERUPTIONS: u64 = 12;
const LINGERS: f64 = 60.0;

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
            deep: 5000.0,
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

    /// The eruption that is going on at a time, if one is.
    pub fn erupting(&self, when: f64) -> Option<Eruption> {
        let had = self.before(when);
        let last = self.eruption(had.checked_sub(1)?)?;
        (when < last.when + last.lasts()).then_some(last)
    }

    /// A number from 0 to 1 that is this volcano's own, and another for
    /// each `salt`.
    pub fn chance(&self, salt: u64) -> f64 {
        unit(mix(self.seed
            ^ 0xf10e
            ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15)))
    }

    /// Parts of silica in a hundred of its melt: the one number that says
    /// most about it. Little: runny, hot and dark. Much: stiff, cooler and
    /// pale. Melt from a hot spot or a rift comes up quickly and stays as
    /// it began. Melt under an arc sits in the crust, and gains silica as
    /// crystals settle out of it: the more, the longer it sits, which is
    /// its chamber against its supply.
    pub fn silica(&self) -> f64 {
        let u = unit(mix(self.seed ^ 0x0051_c1ca));
        match self.source {
            Source::HotSpot => 47.0 + 5.0 * u,
            Source::Rift => 47.5 + 4.5 * u,
            Source::Arc => {
                let sits = (self.chamber / self.supply.max(1.0e-9)).max(1.0);
                let long = ((libm::log10(sits) - 2.0) / 3.0).clamp(0.0, 1.0);
                54.0 + 18.0 * (0.6 * u * u + 0.4 * long * long)
            }
        }
    }

    /// Of what an eruption brings up, the share that is blown out as ash.
    /// Sticky melt full of gas is torn to dust; runny melt flows.
    pub fn ashy(&self) -> f64 {
        let x = ((self.silica() - 52.0) / 14.0).clamp(0.0, 1.0);
        0.05 + 0.85 * x * x * (3.0 - 2.0 * x)
    }

    /// The manner of one of its eruptions.
    pub fn burst(&self, e: &Eruption) -> Burst {
        let silica = self.silica();
        if silica < 53.0 {
            Burst::Fountain
        } else if e.surfaced < 0.0005 {
            Burst::Bursts
        } else if silica < 57.0 {
            // Melt between the runny and the sticky: bursts, and a blast
            // only when much comes at once.
            if e.surfaced < 0.05 {
                Burst::Bursts
            } else {
                Burst::Blast
            }
        } else if e.surfaced < 0.05 {
            Burst::Blast
        } else {
            Burst::Column
        }
    }

    /// Years that an eruption is at its height. A fountain plays for as
    /// long as the eruption lasts. A blast is over in an hour or a few. A
    /// great column stands for some hours to a day; the days after are
    /// its dying down.
    pub fn climax(&self, e: &Eruption) -> f64 {
        let hours = match self.burst(e) {
            Burst::Fountain | Burst::Bursts => return e.lasts(),
            Burst::Blast => 0.3 + 3.0 * libm::cbrt(e.surfaced / 0.05),
            Burst::Column => 2.0 + 6.0 * libm::cbrt(e.surfaced),
        };
        (hours / 8766.0).min(e.lasts())
    }

    /// How thickly the ash of this volcano falls at a place, from 0 to 1,
    /// for a column so many kilometres high and a cap so many kilometres
    /// from middle to edge. `away` is metres from the volcano to the place,
    /// `wind` the wind along the ground in m/s.
    pub fn falls_at(&self, up: DVec3, away: f64, column: f64, crown: f64, wind: DVec3) -> f64 {
        let mut falls: f64 = 0.0;
        // Under the cap of a great column ash falls everywhere, whatever
        // the wind on the ground.
        if crown > 0.0 && away / 1000.0 < crown {
            let x = ((1.0 - away / 1000.0 / crown) / 0.2).clamp(0.0, 1.0);
            falls = 0.5 * x * x * (3.0 - 2.0 * x);
        }
        // Along the wind and across it, in kilometres from the vent.
        let to = (up - self.at * self.at.dot(up)).normalize_or_zero() * (away / 1000.0);
        let blows = (wind - self.at * self.at.dot(wind)).try_normalize();
        let (along, across) = match blows {
            Some(dir) => (to.dot(dir), (to - dir * to.dot(dir)).length()),
            None => (0.0, to.length()),
        };
        // It thins with distance, the slower the higher the column and the
        // stronger the wind; and it spreads sideways as it goes.
        let reach = column * (3.0 + 0.6 * wind.length());
        let wide = column * 0.8 + 0.3 * along.max(0.0);
        let lee = if along >= 0.0 {
            libm::exp(-along / reach.max(1.0))
        } else {
            libm::exp(along / column.max(1.0))
        };
        falls.max(
            (column / 15.0).clamp(0.1, 1.0)
                * lee
                * libm::exp(-(across / wide.max(1.0)) * (across / wide.max(1.0))),
        )
    }

    /// Kilometres that the column of an eruption stands above its vent at
    /// its height: two times the flow of rock in cubic metres a second, to
    /// the power 0.241, as found for the eruptions of the Earth. Most of the
    /// rock comes out while it is at its height.
    pub fn column(&self, e: &Eruption) -> f64 {
        let flow = e.surfaced * self.ashy() * 1.0e9 / (self.climax(e) * 31_557_600.0);
        2.0 * libm::pow(flow.max(0.0), 0.241)
    }

    /// Kilometres that the column stands at a moment of the eruption: full
    /// while it is at its height, then sinking to a fifth, where it puffs
    /// on until the end.
    pub fn column_at(&self, e: &Eruption, when: f64) -> f64 {
        let (since, height) = (when - e.when, self.climax(e));
        let share = if since <= height {
            1.0
        } else {
            0.22 + 0.78 * libm::exp(-(since - height) / (0.5 * height))
        };
        self.column(e) * share
    }

    /// Kilometres from the middle to the edge of the flat cloud that a
    /// column spreads into where it can rise no further. Only a column
    /// that reaches some ten kilometres has one: lesser ones are bent over
    /// by the wind before. It grows for as long as the column feeds it, by
    /// the time to the power of two thirds, and the faster the more the
    /// column carries up, which goes with its height to the power of four
    /// thirds: as measured, a column of 37 km spread 135 km in its first
    /// hour and 400 km in five. After, it is carried off and thins. A
    /// blast has a head as wide as a third of its height.
    pub fn crown_at(&self, e: &Eruption, when: f64) -> f64 {
        let (since, height) = (when - e.when, self.climax(e));
        let fed = (since / height).clamp(0.0, 1.0);
        let after = libm::exp(-(since - height).max(0.0) / height);
        let peak = self.column(e);
        match self.burst(e) {
            Burst::Column => {
                let strong = ((peak - 8.0) / 8.0).clamp(0.0, 1.0);
                let seconds = fed * height * 31_557_600.0;
                let spreads = 0.576 * libm::pow(peak / 37.0, 4.0 / 3.0);
                let lasting = libm::exp(-(since - height).max(0.0) / (4.0 * height));
                (0.3 * peak + spreads * libm::pow(seconds, 2.0 / 3.0)) * strong * lasting
            }
            Burst::Blast => 0.35 * peak * libm::pow(fed, 2.0 / 3.0) * after,
            Burst::Fountain | Burst::Bursts => 0.0,
        }
    }

    /// The ways inside it and on it.
    pub fn plumbing(&self) -> Plumbing {
        let pick = |salt: u64, i: u64| {
            unit(mix(self.seed
                ^ salt
                ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15)))
        };
        let runny = self.source != Source::Arc;
        // Runny volcanoes split along two or three lines set by the pull of
        // their own weight; the lines stand well apart.
        let rifts: Vec<f64> = if runny {
            let first = 2.0 * PI * pick(0x41f7, 0);
            let count = 2 + (pick(0x41f7, 1) * 2.0) as u64;
            (0..count)
                .map(|i| {
                    first + 2.0 * PI * (i as f64 + 0.3 * (pick(0x41f7, 2 + i) - 0.5)) / count as f64
                })
                .collect()
        } else {
            Vec::new()
        };
        let vents = 1 + (pick(0x51de, 0) * if runny { 3.0 } else { 5.0 }) as u64;
        let side_vents = (0..vents)
            .map(|i| {
                // On a runny volcano they sit on its rifts.
                let bearing = match rifts.len() {
                    0 => 2.0 * PI * pick(0x51de, 10 + i),
                    n => rifts[i as usize % n],
                };
                (bearing, 0.2 + 0.6 * pick(0x51de, 20 + i))
            })
            .collect();
        let tubes = if runny {
            (0..1 + (pick(0x70be, 0) * 4.0) as u64)
                .map(|i| {
                    let from = 0.05 + 0.3 * pick(0x70be, 10 + i);
                    (
                        2.0 * PI * pick(0x70be, 20 + i),
                        from,
                        from + 0.15 + 0.5 * pick(0x70be, 30 + i),
                    )
                })
                .collect()
        } else {
            Vec::new()
        };
        Plumbing {
            deep: self.deep,
            // Wider where more comes through at a time.
            pipe: (8.0 + 30.0 * libm::cbrt(self.usual())).min(120.0),
            side_vents,
            rifts,
            tubes,
        }
    }

    /// How one of its eruptions comes out. `rise` is its height over its
    /// foot then, in metres; `wet` says whether water or ice lies on its
    /// vent. What decides, as with real ones: how much leaves at once, how
    /// long it was plugged, how high the melt must climb, and water.
    pub fn way(&self, e: &Eruption, rise: f64, wet: bool) -> Way {
        let chance = unit(mix(self.seed
            ^ 0x3a7
            ^ e.number.wrapping_mul(0xc2b2_ae3d_27d4_eb4f)));
        let much = e.let_out / self.usual();
        if wet && much < 0.6 {
            // Too little melt to clear the water: it flashes to steam.
            return Way::Steam;
        }
        match self.source {
            Source::Rift => Way::Fissure,
            // The higher the mountain, the harder for melt to reach its top:
            // it breaks out along a rift instead.
            Source::HotSpot => {
                if chance < (0.25 + rise / 8000.0).clamp(0.25, 0.8) {
                    Way::Fissure
                } else {
                    Way::Summit
                }
            }
            Source::Arc => {
                if e.surfaced >= GREAT && much >= 2.0 {
                    Way::Collapse
                } else if rise >= 2500.0 && much >= 3.0 && chance < 0.35 {
                    // Long plugged, high and steep: a flank gives way first.
                    Way::Blast
                } else if chance < ((rise - 1500.0) / 5000.0).clamp(0.05, 0.45) {
                    Way::Flank
                } else {
                    Way::Summit
                }
            }
        }
    }

    /// What can be measured on it at a time. The warning comes from the
    /// depths up: first slow quakes far down, then the ground rises, then
    /// swarms of small quakes and sharp gas, then heat at the top.
    pub fn signs(&self, when: f64) -> Signs {
        let quiet = Signs {
            unrest: Unrest::Quiet,
            deep_quakes: 0.0,
            risen: 0.0,
            quakes: 1.0,
            gas: 0.1,
            warm: 0.0,
        };
        if when <= self.born || when >= self.dies {
            return Signs {
                unrest: Unrest::Dead,
                quakes: 0.0,
                gas: 0.0,
                ..quiet
            };
        }
        let Some(next) = self.next(when) else {
            return quiet;
        };
        let full = self.fill(when);
        let days = (next.when - when) * 365.25;
        // The ground rises by the melt that has come in, spread over the
        // square of the depth; a chamber full of gas swallows most of it.
        let stiff = (0.001 / self.give).clamp(0.05, 1.0);
        let risen = 0.75 * full * next.let_out * 1.0e9 / (PI * self.deep * self.deep) * stiff;
        let unrest = if self.erupting(when).is_some() {
            Unrest::Erupting
        } else if days < 3.0 {
            Unrest::Imminent
        } else if days < 60.0 {
            Unrest::Restless
        } else if full > 0.7 {
            Unrest::Swelling
        } else if full > 0.5 {
            Unrest::Stirring
        } else {
            Unrest::Quiet
        };
        Signs {
            unrest,
            deep_quakes: 4.0 * ((full - 0.5) / 0.5).max(0.0),
            risen,
            quakes: 1.0 + 400.0 * libm::exp(-days / 15.0) + 2000.0 * libm::exp(-days / 1.5),
            gas: 0.1 + 0.9 * libm::exp(-days / 30.0),
            warm: libm::exp(-days / 60.0),
        }
    }

    /// What it shows of itself at a time.
    pub fn mood(&self, when: f64) -> Mood {
        if when <= self.born || when >= self.dies {
            return Mood::default();
        }
        if let Some(e) = self.erupting(when) {
            return Mood {
                smoke: 1.0,
                glow: 1.0,
                column: self.column_at(&e, when),
                crown: self.crown_at(&e, when),
                ash: self.ashy(),
            };
        }
        let had = self.before(when);
        let since = had
            .checked_sub(1)
            .and_then(|n| self.eruption(n))
            .map_or(f64::MAX, |e| when - e.when);
        // One that erupts every few years never closes its vent.
        let open = if self.every() < 30.0 { 1.0 } else { 0.0 };
        let runny = self.source != Source::Arc;
        let full = self.fill(when);
        Mood {
            // Steam for a century or two after; and again when nearly full.
            smoke: libm::exp(-since / 150.0)
                .max(0.6 * libm::pow(full, 6.0))
                .max(0.5 * open),
            // Rock that came out glows for years; an open vent for good.
            glow: libm::exp(-since / 8.0).max(open * if runny { 0.5 } else { 0.2 }),
            column: 0.0,
            crown: 0.0,
            ash: 0.0,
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

    /// Of the melt that comes into it, the share that it piles up as a
    /// mountain. Over a hot spot all of it, inside and out: that is the
    /// mountain the land shows there. Elsewhere only what reaches the
    /// surface, and of a volcano that blows its rock to ash, half of that:
    /// the rest falls far away.
    pub fn builds(&self) -> f64 {
        match self.source {
            Source::HotSpot => 1.0,
            Source::Arc => 0.5 * self.share,
            Source::Rift => self.share,
        }
    }

    /// The mountain it has built by a time, if it has built one worth the
    /// name. Its form follows from how it erupts.
    pub fn shape(&self, when: f64, pull: crate::gravity::Pull) -> Option<Shape> {
        let rise = self.rise(when, pull);
        if rise < 40.0 {
            return None;
        }
        let brought = self.usual() * self.share;
        let bearing = 2.0 * PI * unit(mix(self.seed ^ 0xbea5));
        Some(match self.source {
            // The land builds these itself, from the plate's speed.
            Source::HotSpot => return None,
            Source::Arc if brought >= GREAT => {
                // A great chamber empties much at once and its roof falls
                // in: a hole as large as what left, in a wide low mountain.
                let depth = (250.0 + 150.0 * libm::cbrt(self.usual())).clamp(300.0, 1200.0);
                let wide = (self.usual() * 1.0e9 / (PI * depth)).sqrt();
                let rise = rise.min(1500.0);
                Shape {
                    kind: Kind::Caldera,
                    rise,
                    reach: (rise / 0.07).max(2.4 * wide),
                    hole: (wide, depth),
                    // Melt that came back after the roof fell built a new
                    // hill on the floor, off to one side.
                    inner: Inner {
                        kind: Within::Dome,
                        off: (0.32 * wide, bearing),
                        wide: 0.2 * wide,
                        deep: 0.4 * depth,
                    },
                }
            }
            Source::Arc => {
                // Sticky melt, little at a time: a steep cone with hollow
                // sides. Higher than this, such a pile slides apart.
                let rise = rise.min(3800.0);
                let reach = rise / 0.20;
                let hole = (0.035 * reach, 0.06 * rise);
                // One that erupts every century or so is plugged by a mound
                // of its own stiff lava; one long quiet has a pit of rubble.
                let dome = self.every() < 300.0;
                Shape {
                    kind: Kind::Cone,
                    rise,
                    reach,
                    hole,
                    inner: Inner {
                        kind: if dome { Within::Dome } else { Within::Pit },
                        off: (0.2 * hole.0, bearing),
                        wide: if dome { 0.42 } else { 0.3 } * hole.0,
                        deep: if dome { 0.5 } else { 0.45 } * hole.1,
                    },
                }
            }
            Source::Rift => {
                let rise = rise.min(900.0);
                let hole = (0.05 * rise / self.slope, (0.12 * rise).max(30.0));
                Shape {
                    kind: Kind::Shield,
                    rise,
                    reach: rise / self.slope,
                    hole,
                    inner: Inner {
                        // Runny melt that comes every few years keeps a
                        // lake of it open.
                        kind: if self.every() < 30.0 {
                            Within::Lake
                        } else {
                            Within::Pit
                        },
                        off: (0.25 * hole.0, bearing),
                        wide: 0.38 * hole.0,
                        deep: 0.5 * hole.1,
                    },
                }
            }
        })
    }

    /// Metres from its foot to its top at a time: the rock it has piled up,
    /// lying as a cone at its slope, and never higher than rock can stand.
    pub fn rise(&self, when: f64, pull: crate::gravity::Pull) -> f64 {
        let rock = self.taken_in(when) * self.builds() * 1.0e9;
        libm::cbrt(3.0 * rock * self.slope * self.slope / PI).min(pull.tallest())
    }
}

/// Every volcano of a world.
pub struct Volcanoes {
    pub mounts: Vec<Mount>,
    /// The mountain of each as the world begins, for those that have one.
    shapes: Vec<Option<Shape>>,
    /// The sphere shared out in cells by width and length, each with the
    /// volcanoes whose mountains reach into it.
    cells: Vec<Vec<u16>>,
    radius: f64,
    pull: crate::gravity::Pull,
}

/// By how much of its reach a mountain's outline wanders in and out.
const LOBES: f64 = 0.16;

/// Cells from pole to pole, and around.
const CELLS: (usize, usize) = (90, 180);

fn cell_of(d: DVec3) -> (usize, usize) {
    let down = 0.5 - libm::asin(d.y.clamp(-1.0, 1.0)) / PI;
    let around = libm::atan2(d.z, d.x) / (2.0 * PI) + 0.5;
    (
        ((down * CELLS.0 as f64) as usize).min(CELLS.0 - 1),
        ((around * CELLS.1 as f64) as usize).min(CELLS.1 - 1),
    )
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
                deep: 3000.0 + 2000.0 * unit(mix(h ^ 4)),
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
                        deep: 4000.0 + 6000.0 * unit(mix(h ^ 8)),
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
                    deep: 2000.0 + 2000.0 * unit(mix(h ^ 8)),
                    seed: mix(h ^ 7),
                },
                _ => continue,
            };
            mounts.push(mount);
        }
        Self::of(
            mounts,
            radius,
            crate::gravity::Pull(plates.settings.gravity),
        )
    }

    /// From the volcanoes themselves, on a world of a size and a pull.
    pub fn of(mounts: Vec<Mount>, radius: f64, pull: crate::gravity::Pull) -> Self {
        let shapes: Vec<Option<Shape>> = mounts.iter().map(|m| m.shape(0.0, pull)).collect();
        let mut cells = vec![Vec::new(); CELLS.0 * CELLS.1];
        for (which, (m, shape)) in mounts.iter().zip(&shapes).enumerate() {
            let Some(shape) = shape else { continue };
            // Every cell that the mountain could reach into, and one more.
            let high = PI / CELLS.0 as f64;
            let reach = (1.0 + LOBES) * shape.reach / radius + 0.5 * high;
            let (row, column) = cell_of(m.at);
            let rows = (reach / high).ceil() as usize + 1;
            for i in row.saturating_sub(rows)..=(row + rows).min(CELLS.0 - 1) {
                // How wide a cell of this row is where it is narrowest.
                let edge = (i as f64 / CELLS.0 as f64 - 0.5)
                    .abs()
                    .max(((i + 1) as f64 / CELLS.0 as f64 - 0.5).abs());
                let across = libm::cos((edge * PI).min(0.5 * PI)) * 2.0 * PI / CELLS.1 as f64;
                let columns = if across * (CELLS.1 as f64) < 4.0 * reach || across <= 0.0 {
                    CELLS.1 / 2 + 1
                } else {
                    (reach / across).ceil() as usize + 1
                };
                for step in 0..=(2 * columns).min(CELLS.1 - 1) {
                    let j = (column + CELLS.1 + step - columns.min(CELLS.1 / 2)) % CELLS.1;
                    let list: &mut Vec<u16> = &mut cells[i * CELLS.1 + j];
                    if !list.contains(&(which as u16)) {
                        list.push(which as u16);
                    }
                }
            }
        }
        Self {
            mounts,
            shapes,
            cells,
            pull,
            radius,
        }
    }

    /// The volcanoes whose mountains may reach a place.
    pub fn near(&self, direction: DVec3) -> impl Iterator<Item = (&Mount, &Shape)> {
        let (row, column) = cell_of(direction);
        self.cells[row * CELLS.1 + column]
            .iter()
            .filter_map(|&i| Some((&self.mounts[i as usize], self.shapes[i as usize].as_ref()?)))
    }

    /// The nearest volcano to a place that is fed at a time, with its
    /// number and how far it is, in metres.
    pub fn nearest(&self, up: DVec3, when: f64) -> Option<(usize, f64)> {
        self.mounts
            .iter()
            .enumerate()
            .filter(|(_, m)| m.born < when && when < m.dies)
            .map(|(i, m)| (i, libm::acos(m.at.dot(up).clamp(-1.0, 1.0)) * self.radius))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The volcano to look at from a place: the nearest, unless one further
    /// off has a column standing so high that it fills more of the sky.
    /// With its number and how far it is, in metres.
    pub fn in_sight(&self, up: DVec3, when: f64) -> Option<(usize, f64)> {
        let near = self.nearest(up, when)?;
        let mut best = (near, 0.0);
        for (i, m) in self.mounts.iter().enumerate() {
            let away = libm::acos(m.at.dot(up).clamp(-1.0, 1.0)) * self.radius;
            if away > 2.0e6 || when <= m.born || when >= m.dies {
                continue;
            }
            let Some(e) = m.erupting(when) else { continue };
            // A cap reaches towards the eye by its own width.
            if away > 6.0e5 + 1000.0 * m.crown_at(&e, when) {
                continue;
            }
            let looms = m.column_at(&e, when) * 1000.0 / away.max(1000.0);
            if looms > best.1 {
                best = ((i, away), looms);
            }
        }
        // A plume of the nearest that is closer than its own height wins.
        Some(if best.1 > 0.05 && best.0.1 > near.1 && near.1 > 3000.0 {
            best.0
        } else {
            near
        })
    }

    /// The mountain of one volcano as the world begins.
    pub fn shape(&self, which: usize) -> Option<&Shape> {
        self.shapes.get(which)?.as_ref()
    }

    /// Metres that the mountains of volcanoes add to the ground in a
    /// direction from the planet's middle, with the slope of it.
    pub fn relief(&self, direction: DVec3) -> Field {
        let mut out = Field::constant(0.0);
        for (m, shape) in self.near(direction) {
            out = out + self.one(m, shape, direction);
        }
        out
    }

    /// What one volcano's mountain adds at a place. No mountain is a turned
    /// shape: lava ran further here and less far there. So the way out from
    /// its middle is counted longer in some directions than in others, by
    /// up to a sixth, in lobes about a third of the mountain wide.
    fn one(&self, m: &Mount, shape: &Shape, direction: DVec3) -> Field {
        let to = direction - m.at;
        let straight = to.length() * self.radius;
        if straight >= (1.0 + LOBES) * shape.reach || straight == 0.0 {
            return Field::constant(shape.at(straight).0);
        }
        let bent = self.bend(m, shape, direction);
        let away = Field {
            value: straight,
            slope: to / to.length() * self.radius,
        } * bent;
        let (height, change) = shape.at(away.value);
        let mut out = Field {
            value: height,
            slope: away.slope * change,
        };
        // What lies on the crater's floor.
        let middle = self.inner_at(m, shape);
        let to = direction - middle;
        let off = to.length() * self.radius;
        if off < shape.inner.wide && off > 0.0 {
            let (height, change) = shape.inner.at(off);
            out = out
                + Field {
                    value: height,
                    slope: to / to.length() * (self.radius * change),
                };
        }
        out
    }

    /// What the ground is made of at a place, where a volcano built it: from
    /// 0 to 1, how much it is that volcano's rock, how fresh the rock is,
    /// and its silica (0 for 45 parts in a hundred, 1 for 75). A volcano that erupts every few years is bare lava and cinders;
    /// one that sleeps for ten thousand has long been earth.
    pub fn rock(&self, direction: DVec3) -> [f32; 3] {
        let mut out = [0.0f32; 3];
        for (m, shape) in self.near(direction) {
            let to = direction - m.at;
            let straight = to.length() * self.radius;
            if straight >= (1.0 + LOBES) * shape.reach {
                continue;
            }
            let away = straight * self.bend(m, shape, direction).value;
            // Its rock runs out a little short of its foot.
            let t = ((away / shape.reach - 0.7) / 0.3).clamp(0.0, 1.0);
            let share = 1.0 - t * t * (3.0 - 2.0 * t);
            if share > f64::from(out[0]) {
                let fresh = (1.0 - libm::log10(m.every().max(1.0)) / 4.0).clamp(0.15, 1.0);
                // Fresh only round the vent, where ash and cinders keep
                // falling. The flanks are old rock; what is fresh on them
                // is the flows, which are told of on their own.
                let round = ((away / shape.reach - 0.10) / 0.22).clamp(0.0, 1.0);
                let fresh = fresh + (0.15 - fresh) * round * round * (3.0 - 2.0 * round);
                let silica = ((m.silica() - 45.0) / 30.0).clamp(0.0, 1.0);
                out = [share as f32, fresh as f32, silica as f32];
            }
        }
        out
    }

    /// By how much the way out from a volcano's middle counts longer or
    /// shorter in a direction: its outline's lobes.
    fn bend(&self, m: &Mount, shape: &Shape, direction: DVec3) -> Field {
        let fine = self.radius / (0.34 * shape.reach);
        let mut lobes = gradient(direction * fine, m.seed ^ 0x10be);
        lobes.slope *= fine;
        let mut small = gradient(direction * (fine * 3.1), m.seed ^ 0x51a1);
        small.slope *= fine * 3.1;
        lobes * (0.7 * LOBES) + small * (0.3 * LOBES) + 1.0
    }

    /// The direction from the planet's middle in which the pit or mound of
    /// a volcano's crater lies.
    fn inner_at(&self, m: &Mount, shape: &Shape) -> DVec3 {
        let aside = if m.at.y.abs() < 0.9 {
            DVec3::Y
        } else {
            DVec3::X
        };
        let east = m.at.cross(aside).normalize();
        let north = m.at.cross(east);
        let (away, bearing) = shape.inner.off;
        (m.at + (east * libm::cos(bearing) + north * libm::sin(bearing)) * (away / self.radius))
            .normalize()
    }

    /// Where the vent of a volcano opens: the middle of what lies in its
    /// crater. For one without a mountain of its own, its own place.
    pub fn vent(&self, which: usize) -> DVec3 {
        let m = &self.mounts[which];
        self.shape(which).map_or(m.at, |s| self.inner_at(m, s))
    }

    /// The ash at a place and a time, with one wind for all of it and
    /// middling ground. See `ash_with`.
    pub fn ash(&self, up: DVec3, radius: f64, when: f64, wind: DVec3) -> Ash {
        self.ash_with(up, radius, when, &|_, _| wind, &Site::default())
    }

    /// The ash at a place and a time: from every volcano near enough,
    /// carried by the wind. `wind_at` gives the wind along the ground at a
    /// place and a time (in years), in m/s; `radius` is the planet's, in
    /// metres; `site` says what the place is like.
    ///
    /// Not only from a volcano that is erupting. What an eruption sent up
    /// goes on settling when it has ended, and what it laid down goes on
    /// lying, each for as long as `lingers` gives it: so each near
    /// volcano's last eruptions are gone through. An eruption's ash lies
    /// where the wind of its own days put it.
    pub fn ash_with(
        &self,
        up: DVec3,
        radius: f64,
        when: f64,
        wind_at: &dyn Fn(DVec3, f64) -> DVec3,
        site: &Site,
    ) -> Ash {
        let mut out = Ash::default();
        // What lies of each eruption lies on what lay before.
        let mut bare = 1.0;
        let mut lying_from = (0.0, 0.0, 0.0);
        for m in &self.mounts {
            // Ash that matters falls within some hundreds of kilometres.
            let away = libm::acos(m.at.dot(up).clamp(-1.0, 1.0)) * radius;
            if away > 1.5e6 || when <= m.born {
                continue;
            }
            let last = m.before(when.min(m.dies));
            for back in 1..=PAST_ERUPTIONS {
                let Some(e) = last.checked_sub(back).and_then(|n| m.eruption(n)) else {
                    break;
                };
                let end = e.when + e.lasts();
                if when < end {
                    // It is erupting: as thick as its column now makes it.
                    let column = m.column_at(&e, when);
                    let falls =
                        m.falls_at(up, away, column, m.crown_at(&e, when), wind_at(m.at, when));
                    // What lies grows through the first fifth of the eruption.
                    let since = ((when - e.when) / (0.2 * e.lasts())).clamp(0.0, 1.0);
                    bare *= 1.0 - falls * since;
                    if falls > out.falls {
                        (out.falls, out.column, out.away) = (falls, column, away);
                    }
                    continue;
                }
                let years = when - end;
                if years > LINGERS {
                    break;
                }
                // It is over: its ash as it fell at its height, under the
                // wind of that time.
                let height = e.when + 0.5 * m.climax(&e);
                let column = m.column(&e);
                let fell = m.falls_at(
                    up,
                    away,
                    column,
                    m.crown_at(&e, height),
                    wind_at(m.at, height),
                );
                if fell <= 0.0 {
                    continue;
                }
                let settles = fell * lingers::aloft(years * 365.25, site.raining, self.pull);
                if settles > out.falls {
                    (out.falls, out.column, out.away) = (settles, column, away);
                }
                let fate = lingers::lying(years, site);
                bare *= 1.0 - fell * fate.loose;
                out.layer += fell * fate.kept;
                if fell * fate.loose > lying_from.0 {
                    lying_from = (fell * fate.loose, column, away);
                }
            }
        }
        out.lies = 1.0 - bare;
        // Where none falls any more, what lies is told of its own volcano.
        if out.falls <= 0.0 {
            (out.column, out.away) = (lying_from.1, lying_from.2);
        }
        out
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
            gravity: crate::gravity::EARTH,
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
                let top = m.rise(m.dies, crate::gravity::Pull::EARTH);
                assert!(top <= crate::gravity::Pull::EARTH.tallest(), "{top} m");
                assert!(top > 0.0);
            }
            // A hot spot's volcano ends as high as the land shows it.
            for (m, spot) in all.mounts.iter().zip(&plates.hot_spots) {
                assert_eq!(m.source, Source::HotSpot);
                let built = plates.volcano(spot, plates.at(spot.at).plate);
                let top = m.rise(m.dies, crate::gravity::Pull::EARTH);
                assert!(
                    (top - built.rise).abs() < 0.02 * built.rise,
                    "{top} against {}",
                    built.rise
                );
            }
        }
        // And on a heavy world a great supply still stops at the limit.
        let giant = lone(1.0, 10.0, 0.001, (-1.0e8, 1.0));
        assert_eq!(
            giant.rise(0.0, crate::gravity::Pull(25.0)),
            crate::gravity::Pull(25.0).tallest()
        );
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

    /// A volcano's smoke and fire follow its eruptions: all of both while it
    /// erupts, fading after, nothing once its source has gone.
    #[test]
    fn smoke_and_fire_follow_the_eruptions() {
        let m = lone(0.004, 2000.0, 0.02, (-1.0e6, 1.0e6));
        let e = m.next(0.0).unwrap();
        let during = m.mood(e.when + 0.5 * e.lasts());
        assert_eq!((during.smoke, during.glow), (1.0, 1.0));
        assert!(during.column > 3.0 && during.ash > 0.5);
        let after = |years: f64| m.mood(e.when + e.lasts() + years);
        assert!(after(1.0).glow > 0.8 && after(1.0).column == 0.0);
        assert!(after(40.0).glow < 0.01);
        assert!(after(40.0).smoke > 0.7 && after(600.0).smoke < 0.05);
        // Nearly full again: it steams before it goes.
        let next = m.next(e.when + 1.0).unwrap();
        assert!(m.mood(next.when - 1.0e-3 * m.every()).smoke > 0.5);
        // Dead or unborn: nothing.
        assert_eq!(m.mood(2.0e6), Mood::default());
        assert_eq!(m.mood(-2.0e6), Mood::default());
        // One that erupts every few years keeps an open vent.
        let mut restless = lone(0.01, 10.0, 0.001, (-1.0e6, 1.0e6));
        restless.source = Source::HotSpot;
        let quiet = restless.next(0.0).unwrap().when - 0.2;
        if restless.erupting(quiet).is_none() {
            assert!(restless.mood(quiet).glow >= 0.5 && restless.mood(quiet).smoke >= 0.5);
        }
    }

    /// The warning comes from the depths up and grows to the end; and how
    /// an eruption comes out follows from the volcano and the eruption.
    #[test]
    fn a_volcano_warns_and_chooses_its_way() {
        let m = lone(0.004, 2000.0, 0.02, (-1.0e6, 1.0e6));
        let a = m.next(0.0).unwrap();
        let b = m.next(a.when + a.lasts()).unwrap();
        let span = b.when - a.when - a.lasts();
        let at = |share: f64| m.signs(a.when + a.lasts() + share * span);
        assert_eq!(at(0.2).unrest, Unrest::Quiet);
        // Deep quakes first, while the top is still cold.
        assert!(at(0.6).deep_quakes > 0.0 && at(0.6).warm < 0.01);
        assert!(at(0.2).deep_quakes == 0.0);
        let mut last = at(0.0);
        for i in 1..200 {
            let now = at(f64::from(i) / 200.0);
            assert!(now.risen >= last.risen && now.quakes >= last.quakes);
            assert!(now.gas >= last.gas && now.unrest >= last.unrest);
            last = now;
        }
        let eve = m.signs(b.when - 1.0 / 365.25);
        assert_eq!(eve.unrest, Unrest::Imminent);
        assert!(eve.quakes > 1000.0 && eve.gas > 0.9 && eve.risen > 0.05);
        assert_eq!(m.signs(b.when + 0.5 * b.lasts()).unrest, Unrest::Erupting);
        assert_eq!(m.signs(2.0e6).unrest, Unrest::Dead);

        // Where plates part it is always a crack. A high runny volcano
        // erupts from its rifts more often than a low one. Only a great
        // eruption brings a roof down; water makes steam of a small one.
        let mut rift = m;
        rift.source = Source::Rift;
        let mut hot = m;
        hot.source = Source::HotSpot;
        let (mut low, mut high, mut down, mut small_down) = (0, 0, 0, 0);
        for n in 0..150 {
            let e = m.eruption(n).unwrap();
            assert_eq!(rift.way(&e, 500.0, false), Way::Fissure);
            low += usize::from(hot.way(&e, 500.0, false) == Way::Fissure);
            high += usize::from(hot.way(&e, 6000.0, false) == Way::Fissure);
            let way = m.way(&e, 3000.0, false);
            down += usize::from(way == Way::Collapse);
            small_down += usize::from(way == Way::Collapse && e.surfaced < GREAT);
            if e.let_out < 0.6 * m.usual() {
                assert_eq!(m.way(&e, 3000.0, true), Way::Steam);
            }
        }
        assert!(high > low + 30, "{high} against {low}");
        assert!(down > 2 && small_down == 0, "{down} {small_down}");
        // The same volcano has the same ways inside, always.
        assert_eq!(m.plumbing(), m.plumbing());
        assert!(m.plumbing().rifts.is_empty() && !hot.plumbing().rifts.is_empty());
        assert!(!hot.plumbing().tubes.is_empty() && !m.plumbing().side_vents.is_empty());
    }

    /// A melt's silica follows from where it comes from, and what it blows
    /// out as ash from its silica.
    #[test]
    fn the_melt_follows_its_source() {
        let mut m = lone(0.004, 2000.0, 0.02, (-1.0e6, 1.0e6));
        assert!((54.0..=72.0).contains(&m.silica()));
        let sticky = m.ashy();
        // The same melt that sits a thousand times shorter has less silica.
        let mut quick = m;
        quick.chamber = 2.0;
        assert!(quick.silica() < m.silica());
        assert!(quick.ashy() <= sticky);
        for source in [Source::HotSpot, Source::Rift] {
            m.source = source;
            assert!((47.0..=52.0).contains(&m.silica()));
            assert!(m.ashy() < 0.06);
        }
    }

    /// The manner of an eruption follows from the volcano and from how much
    /// comes out, and the cloud from the manner: the heights are those the
    /// Earth's eruptions of each kind have.
    #[test]
    fn each_manner_of_eruption_has_its_cloud() {
        let m = lone(0.004, 2000.0, 0.02, (-1.0e6, 1.0e6));
        // The heights below are for a melt that blows out four fifths.
        assert!(m.silica() >= 57.0, "{}", m.silica());
        let fair = libm::pow(0.8 / m.ashy(), 0.241);
        let of = |surfaced: f64| Eruption {
            number: 0,
            when: 0.0,
            let_out: surfaced / 0.15,
            surfaced,
        };
        // Sticky melt, by how much: bursts, a blast, a column.
        assert_eq!(m.burst(&of(0.0001)), Burst::Bursts);
        assert_eq!(m.burst(&of(0.003)), Burst::Blast);
        assert_eq!(m.burst(&of(1.0)), Burst::Column);
        assert!(m.column(&of(0.0001)) < 4.0);
        assert!((5.0..20.0).contains(&(fair * m.column(&of(0.003)))));
        assert!(
            (20.0..30.0).contains(&(fair * m.column(&of(1.0)))),
            "{}",
            m.column(&of(1.0))
        );
        assert!((30.0..45.0).contains(&(fair * m.column(&of(10.0)))));
        // Runny melt fountains whatever its amount, and stays low.
        let mut runny = m;
        runny.source = Source::HotSpot;
        assert_eq!(runny.burst(&of(1.0)), Burst::Fountain);
        assert!(runny.column(&of(0.01)) < 5.0);
        // A great column grows a flat cloud at its top while it is fed, wider
        // than it is high; it thins after. Small ones have none to speak of.
        let great = of(1.0);
        let height = m.climax(&great);
        assert!(height * 8766.0 > 4.0 && height * 8766.0 < 12.0);
        let mut last = 0.0;
        for i in 1..=10 {
            let crown = m.crown_at(&great, height * f64::from(i) / 10.0);
            assert!(crown > last);
            last = crown;
        }
        // An eruption of a cubic kilometre: hundreds of kilometres.
        assert!((150.0..600.0).contains(&last), "{last}");
        assert!(m.crown_at(&great, 4.0 * height) < 0.6 * last);
        assert_eq!(m.crown_at(&of(0.0001), 0.001), 0.0);
        assert!(m.crown_at(&of(0.003), m.climax(&of(0.003))) < 0.4 * m.column(&of(0.003)));
        // After its height the column sinks, and does not go out at once.
        assert_eq!(m.column_at(&great, 0.5 * height), m.column(&great));
        let late = m.column_at(&great, 6.0 * height);
        assert!(late < 0.3 * m.column(&great) && late > 0.2 * m.column(&great));
    }

    /// Ash falls thickest by the volcano and downwind of it, not at all far
    /// away, and only while the volcano erupts.
    #[test]
    fn ash_falls_downwind_of_a_volcano_that_erupts() {
        let mut m = lone(0.004, 2000.0, 0.02, (-1.0e6, 1.0e6));
        m.at = DVec3::Y;
        let e = m.next(0.0).unwrap();
        let radius = 6_371_000.0;
        let all = Volcanoes::of(vec![m], radius, crate::gravity::Pull::EARTH);
        let during = e.when + 0.5 * e.lasts();
        let wind = DVec3::X * 10.0;
        let at = |east_km: f64, north_km: f64, when: f64| {
            let up = (DVec3::Y
                + DVec3::X * (east_km * 1000.0 / radius)
                + DVec3::Z * (north_km * 1000.0 / radius))
                .normalize();
            all.ash(up, radius, when, wind)
        };
        let column = at(0.0, 0.0, during).column;
        assert!((3.0..45.0).contains(&column), "a column of {column} km");
        assert!(at(0.0, 0.0, during).falls > 0.3);
        // Downwind more than upwind, and more than off to the side.
        assert!(at(40.0, 0.0, during).falls > 4.0 * at(-40.0, 0.0, during).falls);
        assert!(at(40.0, 0.0, during).falls > 2.0 * at(40.0, 60.0, during).falls);
        assert!(at(1400.0, 0.0, during).falls < 0.01);
        // What lies comes with time.
        let early = e.when + 0.01 * e.lasts();
        assert!(at(10.0, 0.0, early).lies < 0.3 * at(10.0, 0.0, during).lies);
        // Before: clear air.
        assert_eq!(at(10.0, 0.0, e.when - 1.0e-4), Ash::default());
        // After: it does not go at once. What is in the air settles within
        // days, what lies is taken over years, and in the end all of it is
        // washed, blown or a layer in the ground.
        let end = e.when + e.lasts();
        let (at_end, hour, week, decade, age) = (
            at(10.0, 0.0, end - 1.0e-6),
            at(10.0, 0.0, end + 1.0 / 8766.0),
            at(10.0, 0.0, end + 7.0 / 365.25),
            at(10.0, 0.0, end + 10.0),
            at(10.0, 0.0, end + 59.0),
        );
        assert!(hour.falls > 0.5 * at_end.falls, "{at_end:?} then {hour:?}");
        assert!(
            week.falls < 0.01 && week.lies > 0.8 * at_end.lies,
            "{week:?}"
        );
        assert!(
            decade.lies < 0.2 * week.lies && decade.lies > 0.0,
            "{decade:?}"
        );
        assert!(age.lies < 1.0e-6 && age.layer > decade.layer, "{age:?}");
        // Today's wind does not move what a past wind laid down: with the
        // wind turned about since, the ash lies as it did; had the wind of
        // the eruption's own days been the other, it would lie elsewhere.
        let then = e.when + 0.5 * all.mounts[0].climax(&e);
        let lies = |since_turned: bool| {
            let up = (DVec3::Y + DVec3::X * (150.0 * 1000.0 / radius)).normalize();
            let blows = |_: DVec3, t: f64| {
                if ((t - then).abs() < 1.0e-9) == since_turned {
                    wind
                } else {
                    -wind
                }
            };
            all.ash_with(up, radius, end + 1.0, &blows, &Site::default())
                .lies
        };
        assert_eq!(lies(true), at(150.0, 0.0, end + 1.0).lies);
        assert!(
            lies(true) > 0.0 && lies(true) > 1.2 * lies(false),
            "{} {}",
            lies(true),
            lies(false)
        );
        // A runny volcano blows out far less.
        let mut runny = m;
        runny.source = Source::HotSpot;
        assert!(runny.column(&e) < 0.6 * m.column(&e));
    }

    /// Every volcano that has built a mountain has it at its place, in the
    /// form its numbers ask for, and the slopes agree with the heights.
    #[test]
    fn the_mountains_stand_where_the_volcanoes_are() {
        let plates = world(2);
        let all = Volcanoes::new(&plates);
        let (mut cones, mut holes, mut shields) = (0, 0, 0);
        for (which, m) in all.mounts.iter().enumerate() {
            let Some(shape) = all.shape(which) else {
                continue;
            };
            match shape.kind {
                Kind::Cone => cones += 1,
                Kind::Caldera => holes += 1,
                Kind::Shield => shields += 1,
            }
            assert!(shape.rise <= 3800.0 && shape.reach > shape.rise);
            // On its rim it stands; beyond its foot it adds nothing of its
            // own (a neighbour may).
            let side = m.at.cross(DVec3::new(0.3, 0.5, 0.8)).normalize();
            let at = |metres: f64| (m.at + side * (metres / all.radius)).normalize();
            let rim = 1.2 * shape.hole.0;
            assert!(
                all.relief(m.at).value >= shape.at(0.0).0 - shape.inner.deep,
                "{shape:?}"
            );
            assert!(all.relief(at(0.5 * shape.reach)).value > 0.04 * shape.rise);
            assert_eq!(shape.at(shape.reach * 1.01), (0.0, 0.0));
            assert_eq!(all.one(m, shape, at(1.2 * shape.reach)).value, 0.0);
            // The hole is a hole: its floor lies below its rim.
            assert!(shape.at(0.0).0 < shape.at(rim).0 - 0.5 * shape.hole.1);
            // What lies in it stays within it.
            assert!(shape.inner.off.0 + shape.inner.wide < 0.7 * shape.hole.0);
            assert!(shape.inner.deep > 0.0 && shape.inner.deep <= shape.hole.1);
            // Slopes against measured change, along the way out.
            for part in [0.1, 0.3, 0.6, 0.9] {
                let away = part * shape.reach;
                let e = 0.5;
                let measured = (shape.at(away + e).0 - shape.at(away - e).0) / (2.0 * e);
                assert!(
                    (shape.at(away).1 - measured).abs() < 0.002 + 0.01 * measured.abs(),
                    "{shape:?} at {away}: {} against {measured}",
                    shape.at(away).1
                );
            }
        }
        assert!(
            cones > 100 && holes > 20 && shields > 20,
            "{cones} {holes} {shields}"
        );
        // The whole, in space: slope against measured change.
        let m = all
            .mounts
            .iter()
            .zip(&all.shapes)
            .find(|(_, s)| s.is_some())
            .unwrap()
            .0;
        let p = (m.at + DVec3::new(0.0003, -0.0002, 0.0004)).normalize();
        let here = all.relief(p);
        assert!(here.value > 0.0);
        for axis in [DVec3::X, DVec3::Y, DVec3::Z] {
            let e = 1.0e-7;
            let measured =
                (all.relief(p + axis * e).value - all.relief(p - axis * e).value) / (2.0 * e);
            assert!(
                (here.slope.dot(axis) - measured).abs() < 1.0e-3 * (1.0 + measured.abs()),
                "{} against {measured}",
                here.slope.dot(axis)
            );
        }
        // No place is missed by the cells: asked the long way, the same.
        for i in 0..4000u64 {
            let h = mix(i ^ 0x77);
            let d =
                DVec3::new(unit(h) - 0.5, unit(mix(h)) - 0.5, unit(mix(mix(h))) - 0.5).normalize();
            // Half of them close to a volcano, where it matters.
            let d = if i % 2 == 0 {
                (all.mounts[(i as usize * 7) % all.mounts.len()].at + d * 0.002).normalize()
            } else {
                d
            };
            let long: f64 = all
                .mounts
                .iter()
                .zip(&all.shapes)
                .filter_map(|(m, s)| Some(all.one(m, s.as_ref()?, d).value))
                .sum();
            assert!((all.relief(d).value - long).abs() < 1.0e-6, "{d}");
        }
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
