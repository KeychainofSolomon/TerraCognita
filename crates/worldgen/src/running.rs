//! Lava as a liquid in the world: a body for each eruption that has begun.
//!
//! [`crate::flowing`] is the liquid; [`crate::flows`] says which eruptions
//! come, where and how strong. Here each one that has begun is given a
//! body over the ground as it stands round its vent, and that body is
//! stepped from the eruption's first moment to the world's time. The steps
//! are always the same, so the same moment always shows the same lava.
//!
//! The stepping is done by whoever holds the world, on a thread of its own
//! ([`Live::advance`]). The ground reads what was last shown
//! ([`Live::at`]), which is swapped in whole, so that reading never waits
//! for stepping.
//!
//! Left out: lava that leaves its square of ground; a vent anywhere but one
//! spot; keeping the stone other than by stepping the eruption through
//! again.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use glam::DVec3;

use crate::field::Field;
use crate::flowing::{Body, Matter};
use crate::flows::Coming;
use crate::terrain::Planet;

/// Cells along a side of a body, and metres from one to the next.
const SIDE: usize = 256;
const SPACING: f64 = 40.0;
/// Metres: lava as thick as this at a cell counts as covering it wholly. A
/// front of runny lava stands about so high.
const FRONT: f64 = 1.0;
/// Seconds in a step.
const STEP: f64 = 10.0;
/// Seconds after an eruption's end to which a body is stepped.
const AFTER: f64 = 2.0 * 86_400.0;
const YEAR: f64 = 31_557_600.0;
/// Steps: lava no further behind the world's time than this is keeping up
/// with it, and is shown as it moves.
const FOLLOWS: usize = 400;
/// Metres: how far from hot lava its heat kills what grows.
const SCORCHES: f64 = 120.0;
/// Metres: eruptions within this of whoever watches are run.
const NEAR: f64 = 150_000.0;

/// What the ground reads of one body: how thick lava lies on each cell,
/// and how it glows.
pub struct Shown {
    middle: DVec3,
    east: DVec3,
    north: DVec3,
    /// Metres of lava and stone on each cell.
    lies: Vec<f32>,
    /// The state of the lava on each cell ([`Body::state`]).
    glow: Vec<f32>,
    /// How surely nothing lives on each cell, from 0 to 1: all on lava,
    /// and less with distance from lava that is hot.
    scorch: Vec<f32>,
    pub silica: f64,
    /// As an angle: how far from its middle any of it lies.
    pub reach: f64,
}

impl Shown {
    /// Where a direction falls on the cells, counted from the first cell.
    fn place(&self, direction: DVec3, radius: f64) -> Option<(f64, f64)> {
        if direction.dot(self.middle) < 0.999 {
            return None;
        }
        let half = SIDE as f64 / 2.0;
        let x = direction.dot(self.east) * radius / SPACING + half;
        let y = direction.dot(self.north) * radius / SPACING + half;
        let inside = 0.0..(SIDE - 1) as f64;
        (inside.contains(&x) && inside.contains(&y)).then_some((x, y))
    }

    /// The lava at a direction: how thick it lies, with its slope, and how
    /// it glows. Between cells it is taken evenly; and it ends in a front.
    ///
    /// Lava does not thin out to nothing over the width of a cell: it ends
    /// in a steep front a metre or a few high, and the front's line is
    /// lobed, toe beside toe. So the edge is drawn where half of the ground
    /// between cells with and without lava is covered, a little further out
    /// or in from place to place, and not along the cells' own borders,
    /// which would give it corners 40 m apart.
    pub fn at(&self, direction: DVec3, radius: f64) -> Option<(Field, f32, f32)> {
        let (x, y) = self.place(direction, radius)?;
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x - i as f64, y - j as f64);
        let cell = |i: usize, j: usize| j * SIDE + i;
        let of = |from: &[f32]| {
            [
                f64::from(from[cell(i, j)]),
                f64::from(from[cell(i + 1, j)]),
                f64::from(from[cell(i, j + 1)]),
                f64::from(from[cell(i + 1, j + 1)]),
            ]
        };
        let l = of(&self.lies);
        let even = |c: [f64; 4], u: f64, v: f64| {
            c[0] * (1.0 - u) * (1.0 - v)
                + c[1] * u * (1.0 - v)
                + c[2] * (1.0 - u) * v
                + c[3] * u * v
        };
        // Each corner counts as covered by how near it is to a front's height.
        let covered = l.map(|t| (t / FRONT).min(1.0));
        let whole = covered.iter().all(|c| *c >= 1.0);
        let thick = |u: f64, v: f64| {
            let lies = even(l, u, v);
            if whole {
                return lies;
            }
            // The front's line wanders by some metres: toes.
            let (px, py) = (i as f64 + u, j as f64 + v);
            let toes = 0.13 * libm::sin(5.1 * px + 1.7 * libm::sin(3.3 * py))
                + 0.09 * libm::sin(7.9 * py + 2.3 * libm::sin(4.7 * px));
            let share = even(covered, u, v) + toes;
            let t = ((share - 0.42) / 0.16).clamp(0.0, 1.0);
            lies * t * t * (3.0 - 2.0 * t)
        };
        let value = thick(u, v);
        // The slope from a metre to either side, the front's included.
        let d = 1.0 / SPACING;
        let by_x = (thick(u + d, v) - thick(u - d, v)) / 2.0;
        let by_y = (thick(u, v + d) - thick(u, v - d)) / 2.0;
        let s = of(&self.scorch);
        let scorch = s[0] * (1.0 - u) * (1.0 - v)
            + s[1] * u * (1.0 - v)
            + s[2] * (1.0 - u) * v
            + s[3] * u * v;
        let g = of(&self.glow);
        let glow = g[0] * (1.0 - u) * (1.0 - v)
            + g[1] * u * (1.0 - v)
            + g[2] * (1.0 - u) * v
            + g[3] * u * v;
        Some((
            Field {
                value,
                slope: (self.east * by_x + self.north * by_y) * radius,
            },
            glow as f32,
            scorch as f32,
        ))
    }
}

/// One eruption being run.
struct Running {
    of: Coming,
    body: Body,
    vent: usize,
    /// Seconds of it that have been stepped.
    done: f64,
    middle: DVec3,
    east: DVec3,
    north: DVec3,
}

impl Running {
    fn begin(of: &Coming, planet: &Planet) -> Self {
        let middle = of.vent;
        let east = DVec3::Y.cross(middle).normalize_or(DVec3::X);
        let north = middle.cross(east);
        let half = SIDE as f64 / 2.0;
        let towards = |x: usize, y: usize| {
            let (dx, dy) = (x as f64 - half, y as f64 - half);
            (middle + (east * dx + north * dy) * (SPACING / planet.radius)).normalize()
        };
        let body = Body::new(SIDE, SPACING, Matter::lava(of.silica), |x, y| {
            planet.ground(towards(x, y), SPACING).value
        });
        let mut body = body;
        // Heights are counted from the sea.
        body.sea = Some(0.0);
        // The air of the country, as it is on the whole: some two metres of
        // rain a year where it is wettest.
        let climate = planet.climate(middle, 0.0);
        body.wind = 5.0;
        body.rain = 0.25 * f64::from(climate.rain);
        let vent = body.cell(SIDE / 2, SIDE / 2);
        Self {
            of: of.clone(),
            body,
            vent,
            done: 0.0,
            middle,
            east,
            north,
        }
    }

    /// Steps towards a time, in seconds from the eruption's start, by no
    /// more than so many steps. Gives how many it took.
    fn step_to(&mut self, seconds: f64, most: usize, planet: &Planet) -> usize {
        let until = seconds.min(self.of.lasts + AFTER);
        let mut taken = 0;
        while self.done + STEP <= until && taken < most {
            if self.done < self.of.lasts {
                self.body.pour(self.vent, self.of.rate * STEP);
            }
            self.body.step(STEP, planet.pull());
            self.done += STEP;
            taken += 1;
        }
        taken
    }

    fn shown(&self, radius: f64) -> Shown {
        let cells = SIDE * SIDE;
        let mut lies = Vec::with_capacity(cells);
        let mut glow = Vec::with_capacity(cells);
        for cell in 0..cells {
            let lying = self.body.lies(cell);
            lies.push(lying as f32);
            glow.push(if lying > 0.0 {
                self.body.state(cell) as f32
            } else {
                0.0
            });
        }
        // Heat kills what grows near lava: all of it on the lava and beside
        // it, less out to some [`SCORCHES`] metres from lava that is hot.
        let reach = (SCORCHES / SPACING).ceil() as isize;
        let mut scorch = vec![0.0f32; cells];
        for y in 0..SIDE as isize {
            for x in 0..SIDE as isize {
                let cell = y as usize * SIDE + x as usize;
                if lies[cell] <= 0.0 {
                    continue;
                }
                let hot = if glow[cell] > 0.2 { reach } else { 1 };
                for dy in -hot..=hot {
                    for dx in -hot..=hot {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx < 0 || ny < 0 || nx >= SIDE as isize || ny >= SIDE as isize {
                            continue;
                        }
                        let far = ((dx * dx + dy * dy) as f64).sqrt() * SPACING;
                        let kills =
                            (1.5 - 1.5 * far / (hot as f64 * SPACING + SPACING)).clamp(0.0, 1.0);
                        let there = ny as usize * SIDE + nx as usize;
                        scorch[there] = scorch[there].max(kills as f32);
                    }
                }
            }
        }
        Shown {
            scorch,
            middle: self.middle,
            east: self.east,
            north: self.north,
            lies,
            glow,
            silica: self.of.silica,
            reach: SIDE as f64 * SPACING * 0.75 / radius,
        }
    }
}

/// What whoever stands at a place stands on, where lava runs or has run
/// in this eruption.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Underfoot {
    /// No lava here, and none near enough to feel.
    Ground,
    /// No lava here, but its heat is felt: from 0 to 1.
    Near(f32),
    /// Lava that has set. How much of its warmth it still has, 0 to 1.
    Stone(f32),
    /// A skin over lava that is still liquid, thick enough to bear what
    /// stands on it. Its thickness in metres.
    Skin(f32),
    /// A skin too thin to bear it: it breaks through into the lava.
    Breaks(f32),
    /// Open lava.
    Lava,
}

impl Underfoot {
    /// How much of a life it takes in a second, from 0 to 1. Open lava and
    /// breaking through a skin take all of it at once. Stand-ins: nothing
    /// was looked up for what heat a body bears.
    pub fn harms(self) -> f32 {
        match self {
            Underfoot::Ground => 0.0,
            Underfoot::Near(heat) => 0.02 * heat,
            Underfoot::Stone(warm) => 0.25 * (warm - 0.3).max(0.0),
            Underfoot::Skin(_) => 0.2,
            Underfoot::Breaks(_) | Underfoot::Lava => 1.0,
        }
    }
}

/// The lava that is running in a world, shared by every copy of it.
#[derive(Default)]
pub struct Live {
    /// Whether any runs. Every point of ground asks, and nearly always none
    /// does: so that is told without a lock.
    runs: AtomicBool,
    shown: RwLock<Vec<Arc<Shown>>>,
    work: Mutex<Vec<Running>>,
    /// Where the ground has changed since it was last asked.
    changed: Mutex<Vec<(DVec3, f64)>>,
    /// Where someone is. Only eruptions near there are run.
    watched: Mutex<Option<DVec3>>,
}

impl Live {
    /// The lava at a direction, from whichever body lies there.
    pub fn at(&self, direction: DVec3, radius: f64) -> Option<(Field, f32, f64)> {
        if !self.any() {
            return None;
        }
        let shown = self.shown.read().ok()?;
        shown.iter().find_map(|s| {
            s.at(direction, radius)
                .filter(|(lies, _, _)| lies.value > 0.0)
                .map(|(lies, glow, _)| (lies, glow, s.silica))
        })
    }

    /// What something of a mass in kilograms, standing on so many square
    /// metres, stands on at a direction, under a world's pull. Anything may
    /// ask this at any distance: it is read from the cells, and needs no
    /// pieces. A skin bears what presses on it less than the skin
    /// withstands ([`crate::flowing::withstands`]), so a light world's
    /// walker crosses skins that an Earth's would fall through.
    pub fn underfoot(
        &self,
        direction: DVec3,
        radius: f64,
        pull: crate::gravity::Pull,
        mass: f64,
        area: f64,
    ) -> Underfoot {
        let Ok(shown) = self.shown.read() else {
            return Underfoot::Ground;
        };
        let Some((lies, state, scorch)) = shown.iter().find_map(|s| s.at(direction, radius)) else {
            return Underfoot::Ground;
        };
        if lies.value <= 0.02 {
            return if scorch > 0.0 {
                Underfoot::Near(scorch)
            } else {
                Underfoot::Ground
            };
        }
        if state > 0.80 {
            return Underfoot::Lava;
        }
        if state > 0.45 {
            // The skin's thickness, back from the state it was told as.
            let roof = -0.03 * f64::from((state - 0.45) / 0.35).max(1.0e-6).ln();
            return if pull.stands_with(mass, area) < crate::flowing::withstands(roof) {
                Underfoot::Skin(roof as f32)
            } else {
                Underfoot::Breaks(roof as f32)
            };
        }
        Underfoot::Stone(state / 0.45)
    }

    /// How surely nothing grows at a direction for the heat of lava that
    /// runs there or near, from 0 to 1.
    pub fn scorched(&self, direction: DVec3, radius: f64) -> f64 {
        if !self.any() {
            return 0.0;
        }
        let Ok(shown) = self.shown.read() else {
            return 0.0;
        };
        shown
            .iter()
            .filter_map(|s| s.at(direction, radius))
            .map(|(_, _, scorch)| f64::from(scorch))
            .fold(0.0, f64::max)
    }

    /// Says where someone is, as a direction from the planet's middle.
    /// Eruptions further than [`NEAR`] from there are not run: a world has
    /// more of them than can be stepped.
    pub fn watch(&self, from: DVec3) {
        if let Ok(mut watched) = self.watched.lock() {
            *watched = Some(from);
        }
    }

    /// Whether any lava is running.
    pub fn any(&self) -> bool {
        self.runs.load(Ordering::Acquire)
    }

    /// Brings every eruption that has begun up to the world's time, by no
    /// more than so many steps in all. Gives how many steps are still owed:
    /// nothing when the lava is as it should be at this moment.
    pub fn advance(&self, planet: &Planet, most: usize) -> usize {
        let Some(flows) = planet.flows() else {
            return 0;
        };
        let now = planet.years();
        let Some(from) = self.watched.lock().ok().and_then(|w| *w) else {
            return 0;
        };
        let near = |vent: DVec3| vent.angle_between(from) * planet.radius < NEAR;
        let Ok(mut work) = self.work.lock() else {
            return 0;
        };
        work.retain(|r| near(r.of.vent));
        // Time was turned back: begin again.
        work.retain(|r| now >= r.of.when && (now - r.of.when) * YEAR + STEP >= r.done);
        for coming in &flows.coming {
            // A vent under the sea is not run as a flow on land.
            let begun = now >= coming.when
                && near(coming.vent)
                && planet.ground(coming.vent, SPACING).value > 0.0;
            let known = work
                .iter()
                .any(|r| r.of.mount == coming.mount && r.of.when == coming.when);
            if begun && !known {
                work.push(Running::begin(coming, planet));
            }
        }
        let mut left = most;
        let mut owed = 0;
        let mut stepped = false;
        for running in work.iter_mut() {
            let wanted = (now - running.of.when) * YEAR;
            let taken = running.step_to(wanted, left, planet);
            left -= taken;
            stepped |= taken > 0;
            let until = wanted.min(running.of.lasts + AFTER);
            owed += ((until - running.done) / STEP).max(0.0) as usize;
        }
        // Lava that keeps up with the world's time is shown as it moves.
        // Lava that is being caught up with from far behind is not shown
        // until it has caught up: each showing has the ground near it made
        // anew, and whoever waits for ground to be ready would wait for as
        // long as the catching up lasts, which can be minutes.
        let behind = owed + (most - left);
        let count = self.shown.read().map_or(0, |s| s.len());
        let due = stepped && (owed == 0 || behind <= FOLLOWS);
        if due || count != work.len() {
            let shown: Vec<Arc<Shown>> = work
                .iter()
                .map(|r| Arc::new(r.shown(planet.radius)))
                .collect();
            if let Ok(mut changed) = self.changed.lock() {
                changed.extend(shown.iter().map(|s| (s.middle, s.reach)));
            }
            if let Ok(mut place) = self.shown.write() {
                self.runs.store(!shown.is_empty(), Ordering::Release);
                *place = shown;
            }
        }
        owed
    }

    /// Where the ground has changed since this was last asked: middles and
    /// reaches, as angles.
    pub fn take_changed(&self) -> Vec<(DVec3, f64)> {
        let mut all = self
            .changed
            .lock()
            .map(|mut c| std::mem::take(&mut *c))
            .unwrap_or_default();
        all.dedup_by(|a, b| a.0 == b.0);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_eruption_that_has_begun_puts_lava_on_the_ground_and_more_of_it_later() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let flows = planet.flows().expect("a world with volcanoes");
        let first = flows
            .coming
            .iter()
            // (One that comes up on land.)
            .filter(|f| planet.height(f.vent, SPACING).value > 50.0)
            .min_by(|a, b| a.when.total_cmp(&b.when))
            .expect("an eruption to come")
            .clone();
        // Before it, nothing runs.
        planet.live().watch(first.vent);
        planet.set_years(first.when - 0.001);
        assert_eq!(planet.live().advance(&planet, 100), 0);
        assert!(!planet.live().any());
        let before = planet.height(first.vent, SPACING).value;

        // Two hours in.
        planet.set_years(first.when + 7200.0 / YEAR);
        while planet.live().advance(&planet, 1000) > 0 {}
        let after = planet.height(first.vent, SPACING).value;
        assert!(after > before + 0.05, "{before} then {after}");
        assert!(
            planet.heat(first.vent) > 0.5,
            "{} with {first:?}",
            planet.heat(first.vent)
        );
        let covered = |planet: &Planet| {
            let live = planet.live();
            let shown = live.shown.read().unwrap();
            shown[0].lies.iter().filter(|&&l| l > 0.05).count()
        };
        let early = covered(&planet);
        assert!(early > 3, "{early} cells");
        // Nothing grows on it, nor 60 m from it; far off it is as it was.
        let beside = (first.vent + DVec3::Y.cross(first.vent).normalize() * (60.0 / planet.radius))
            .normalize();
        let far = (first.vent + DVec3::Y.cross(first.vent).normalize() * (4000.0 / planet.radius))
            .normalize();
        assert_eq!(planet.live().scorched(first.vent, planet.radius), 1.0);
        assert!(planet.live().scorched(beside, planet.radius) > 0.3);
        assert_eq!(planet.live().scorched(far, planet.radius), 0.0);
        eprintln!("told: {first:?}, {early} cells after two hours");

        // Whoever stands at the vent stands in open lava; beside it the
        // heat is felt; far off there is plain ground.
        let stands = |at: DVec3| {
            planet
                .live()
                .underfoot(at, planet.radius, planet.pull(), 80.0, 0.02)
        };
        assert_eq!(stands(first.vent), Underfoot::Lava);
        assert_eq!(stands(first.vent).harms(), 1.0);
        assert!(matches!(
            stands(beside),
            Underfoot::Near(_) | Underfoot::Stone(_) | Underfoot::Skin(_) | Underfoot::Breaks(_)
        ));
        assert_eq!(stands(far), Underfoot::Ground);

        // Six hours in there is more, and the changed ground was told.
        planet.set_years(first.when + 21_600.0 / YEAR);
        while planet.live().advance(&planet, 1000) > 0 {}
        eprintln!("told: {} cells after six hours", covered(&planet));
        assert!(covered(&planet) > early);
        assert!(!planet.live().take_changed().is_empty());

        // The same moment reached in one go shows the same lava.
        let again = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        again.live().watch(first.vent);
        again.set_years(first.when + 21_600.0 / YEAR);
        while again.live().advance(&again, 100_000) > 0 {}
        assert_eq!(
            again.height(first.vent, SPACING).value,
            planet.height(first.vent, SPACING).value
        );
    }
}
