//! Flight as it happens: what holds a flier up from moment to moment, and
//! what it does about it. One set of rules for everything with wings, from a
//! jackdaw to the roc; what differs is its [`Flight`].
//!
//! It is a weight on wings. Air that goes by carries it and slows it. A
//! stroke pushes down on the air: that throws it up and on for as long as the
//! wing goes down, and it falls a little while the wing comes up. How hard
//! each stroke is, it chooses at the top of it: with all it has when it is
//! low or slow, gently to keep its height, not at all in air that rises. So
//! height is won by strokes, and lost without them.

use super::flight::{ARMS, BURSTS, Flight, LIFTS};
use crate::caves::smooth;
use crate::gravity::Pull;
use std::f64::consts::{PI, TAU};

/// How much a wing holds for as long as a stroke lasts (Witton and Habib,
/// 2010, take 2.2 for pterosaurs).
const THROWS: f64 = 2.2;
/// What of a stroke's work comes to anything.
const USEFUL: f64 = 0.7;
/// Seconds it can keep up its hardest strokes.
const WIND: f64 = 60.0;
/// Seconds between two gusts that make it let its wings down. A choice.
const GUSTS: f64 = 33.0;

/// What a flier is after, and what the air does where it is.
#[derive(Clone, Copy, Debug)]
pub struct Wants {
    /// Metres up.
    pub height: f64,
    /// How fast the air rises, in m/s.
    pub rising: f64,
    /// How far it leans into a turn, in radians.
    pub leans: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Flier {
    pub flight: Flight,
    pub pull: Pull,
    air: f64,
    /// Seconds in the air, and metres gone.
    pub time: f64,
    pub gone: f64,
    pub height: f64,
    /// Through the air, in m/s, and how steeply up, in radians.
    pub speed: f64,
    pub slope: f64,
    /// What its wings carry, in its own weights.
    pub load: f64,
    /// Strokes made; where in one it is: 0.25 at the top, 0.75 at the bottom.
    pub stroke: f64,
    /// How hard this stroke is, from 0 to 1; and how far the wings swing.
    pub effort: f64,
    pub swing: f64,
    /// How far its wings are let down in a gust.
    pub tucks: f64,
    pub leans: f64,
    /// How fast it leans over further.
    pub turning: f64,
    /// What it has left for hard strokes.
    pub breath: f64,
    /// In a spell of strokes, until it is where it wants to be.
    climbs: bool,
    /// How hard the strokes of this spell are at the least.
    vigour: f64,
}

impl Flier {
    /// Thrown into the air: so high, so fast, so steeply, its wings up for
    /// the first stroke.
    pub fn thrown(flight: Flight, pull: Pull, air: f64, height: f64, on: f64, up: f64) -> Self {
        Self {
            flight,
            pull,
            air,
            time: 0.0,
            gone: 0.0,
            height,
            speed: on.hypot(up),
            slope: up.atan2(on),
            load: 0.0,
            stroke: 0.25,
            effort: 1.0,
            swing: 1.2,
            tucks: 0.0,
            leans: 0.0,
            turning: 0.0,
            breath: 1.0,
            climbs: true,
            vigour: 0.4,
        }
    }

    /// The speed at which it likes to be: a safe piece above the slowest.
    pub fn likes(&self) -> f64 {
        1.22 * self.flight.slowest
    }

    /// Strokes in a second: more when it works hard.
    pub fn beats(&self) -> f64 {
        self.flight.beats * (0.85 + 0.45 * self.effort)
    }

    /// How hard the next stroke shall be.
    fn chooses(&mut self, wants: &Wants) -> (bool, f64) {
        let climb = self.speed * self.slope.sin() + wants.rising;
        // Where it will be in a moment, if it does nothing.
        let short = wants.height - (self.height + 1.5 * climb);
        let slow = 1.0 - self.speed / self.flight.slowest;
        // In spells: it lets itself sink a good way, and then goes higher
        // than it need be.
        let enough = if self.climbs { -0.45 } else { 0.30 } * self.flight.span;
        if slow > 0.0 {
            return (true, 1.0);
        }
        if short < enough {
            return (false, 0.0);
        }
        if !self.climbs {
            // One spell is a few heavy strokes, the next is many light ones.
            self.vigour = 0.30 + 0.62 * (self.stroke.floor() * 0.618_034).fract();
        }
        // No two strokes are the same.
        let own = 0.88 + 0.24 * (self.stroke.floor() * 0.754_878).fract();
        let need = smooth(0.0, 1.4 * self.flight.span, short).max(self.vigour);
        (true, (need * own).min(0.25 + 0.75 * self.breath).min(1.0))
    }

    /// So many seconds on.
    pub fn step(&mut self, seconds: f64, wants: &Wants) {
        let steps = (seconds * 120.0).ceil().max(1.0);
        for _ in 0..steps as usize {
            self.moment(seconds / steps, wants);
        }
    }

    fn moment(&mut self, dt: f64, wants: &Wants) {
        let before = (self.stroke - 0.25).floor();
        self.stroke += dt * self.beats();
        if (self.stroke - 0.25).floor() > before {
            (self.climbs, self.effort) = self.chooses(wants);
        }
        self.pushed(dt, wants);
    }

    /// What air and weight do to it in a moment.
    fn pushed(&mut self, dt: f64, wants: &Wants) {
        let f = &self.flight;
        let (g, likes, low) = (self.pull.get(), self.likes(), self.height < f.span);
        self.time += dt;
        let swings = if self.effort > 0.0 {
            0.35 + 0.85 * self.effort
        } else {
            0.0
        };
        self.swing += (swings - self.swing) * (dt * 5.0).min(1.0);
        self.turning = (wants.leans - self.leans) * 0.9;
        self.leans += self.turning * dt;
        // An eagle lets its wings down for a third of a second; a larger
        // flier takes longer.
        let gust = (self.time % GUSTS - 0.62 * GUSTS) / (0.35 * (f.span / 2.0).sqrt());
        self.tucks =
            0.8 * smooth(-0.5, 0.0, gust) * smooth(0.9, 0.0, gust) * (1.0 - self.swing).max(0.0);

        // The wing on its way down: how fast, and how much of the push.
        let down = (-(TAU * self.stroke).cos()).max(0.0);
        let sweeps = TAU * self.beats() * 0.55 * self.swing * 0.3 * f.span * down;
        let by = self.speed.powi(2) + sweeps.powi(2);
        let weight = f.mass * g;
        let holds = if down * self.effort > 0.0 {
            THROWS
        } else {
            LIFTS
        };
        let most = 0.5 * self.air * f.area * holds * by / weight;
        // It keeps its speed: too fast, it goes up with it; too slow, it lets
        // itself fall into it, but not close to the ground.
        let fast = ((self.speed - likes) / likes).clamp(if low { 0.0 } else { -0.35 }, 0.5);
        let steady = 1.0 + 1.1 * fast - 1.6 * self.slope;
        let throw = 0.62 * self.effort * (PI * down - 1.0);
        self.load = ((steady + throw) * (1.0 - self.tucks)).clamp(0.0, most.min(3.5));

        let work = self.effort * ARMS * f.mass * BURSTS * USEFUL * PI * down;
        let thrust = work / self.speed.max(0.6 * f.slowest);
        let drag = f.drag(self.speed, self.load, by, self.air, self.pull);
        self.speed += dt * ((thrust - drag) / f.mass - g * self.slope.sin());
        self.speed = self.speed.max(1.0);
        self.slope += dt * g * (self.load - self.slope.cos()) / self.speed.max(4.0);
        self.slope = self.slope.clamp(-1.2, 1.2);
        self.gone += dt * self.speed * self.slope.cos();
        self.height += dt * (self.speed * self.slope.sin() + wants.rising);
        let spent = self.effort - 0.12;
        self.breath = (self.breath - dt * spent / if spent > 0.0 { WIND } else { 0.5 * WIND })
            .clamp(0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{GREAT, Kind, LEAPS};
    use super::*;

    fn roc(pull: Pull) -> Flight {
        Kind::RocAloft.grown(true, pull).flight(pull, 1.2)
    }

    /// Strokes of one strength for so long, from a glide: metres won.
    fn wins(flight: Flight, pull: Pull, effort: f64) -> f64 {
        let mut f = Flier::thrown(flight, pull, 1.2, 1000.0, 0.0, 0.0);
        (f.speed, f.load, f.swing) = (f.likes(), 1.0, 0.0);
        f.slope = 0.0;
        let still = Wants {
            height: 0.0,
            rising: 0.0,
            leans: 0.0,
        };
        let mut from = 0.0;
        for n in 0..120 * 24 {
            f.effort = effort;
            f.stroke += f.beats() / 120.0;
            f.pushed(1.0 / 120.0, &still);
            if n == 120 * 12 {
                from = f.height;
            }
        }
        (f.height - from) / 12.0
    }

    /// Height is won by strokes, the more the harder they are, and lost
    /// without them; for the roc and for small birds alike.
    #[test]
    fn strokes_lift() {
        let fliers = [
            ("roc", roc(Pull::EARTH)),
            ("condor", Flight::of(11.0, 3.0, 1.05, Pull::EARTH, 1.2)),
            ("jackdaw", Flight::of(0.24, 0.68, 0.062, Pull::EARTH, 1.2)),
        ];
        for (name, flight) in fliers {
            let up = [0.0, 0.3, 0.6, 1.0].map(|e| wins(flight, Pull::EARTH, e));
            println!(
                "{name}: {up:.2?} m/s up by effort, {:.1} strokes a second",
                flight.beats
            );
            assert!(up[0] < -0.2 && up[0] > -2.5, "{name}");
            assert!(up.windows(2).all(|w| w[1] > w[0] + 0.3), "{name}");
            assert!(up[3] > 1.5, "{name}");
        }
    }

    /// Thrown up by its arms, the roc sags, catches itself and climbs; it
    /// does not touch the ground. Then it holds its height with strokes now
    /// and then, hard ones and gentle ones; over rising air with none.
    #[test]
    fn it_gets_away_and_stays_up() {
        let pull = Pull::EARTH;
        let flight = roc(pull);
        let leap = (2.0 * pull.get() * flight.leaps(pull, true)).sqrt();
        let great = f64::from(GREAT);
        assert!(
            (f64::from(LEAPS.length()) * great / leap - 1.0).abs() < 0.08,
            "{leap}"
        );
        let run = |rising: f64, seconds: usize| {
            let mut f = Flier::launched(flight, pull, 1.2);
            let h = f.height;
            let wants = Wants {
                height: 25.0,
                rising,
                leans: 0.0,
            };
            let (mut least, mut efforts, mut beats) = (h, Vec::new(), 0);
            for n in 0..seconds * 30 {
                let before = f.stroke;
                f.step(
                    1.0 / 30.0,
                    &Wants {
                        rising: if n < 300 { 0.0 } else { rising },
                        ..wants
                    },
                );
                least = least.min(f.height);
                beats += usize::from(n > 600 && f.effort > 0.0);
                if (f.stroke - 0.25).floor() > (before - 0.25).floor() && f.effort > 0.0 && n > 600
                {
                    efforts.push(f.effort);
                }
                if n < 330 && n % 15 == 0 {
                    println!(
                        "{:.1} s: {:.1} m, {:.1} m/s, {:.2}, effort {:.2}",
                        f.time, f.height, f.speed, f.slope, f.effort
                    );
                }
            }
            (
                least,
                f,
                efforts,
                beats as f64 / (seconds * 30 - 600) as f64,
            )
        };
        let (least, f, efforts, share) = run(0.0, 300);
        let softest = efforts.iter().copied().fold(1.0, f64::min);
        let hardest = efforts.iter().copied().fold(0.0, f64::max);
        println!(
            "lowest {least:.1} m; after five minutes {:.0} m up, beat {:.0} in a hundred, {softest:.2} to {hardest:.2} hard",
            f.height,
            share * 100.0
        );
        assert!(least > 0.27 * flight.span);
        assert!((14.0..38.0).contains(&f.height));
        assert!(share < 0.45 && hardest > softest + 0.15);
        let (_, f, _, share) = run(1.6, 300);
        println!(
            "where the air rises: {:.0} m up, beat {:.1} in a hundred",
            f.height,
            share * 100.0
        );
        assert!(share < 0.03 && f.height > 60.0);
    }
}
