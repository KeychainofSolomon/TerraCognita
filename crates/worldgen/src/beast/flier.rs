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
//!
//! It turns by leaning. What its wings carry then points aside as well as up,
//! and the part that points aside takes it round; less is left to hold it, so
//! a turn costs height. The faster it is, the wider the circle.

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

/// How far it leans to soar in a circle, in radians. A choice.
const CIRCLES: f64 = 0.50;

/// Where it means to go. Leaning to its right is more than 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Course {
    /// Leaning so far, round and round.
    Leans(f64),
    /// To that heading, and on.
    To(f64),
    /// Round in air that rises, looking for the best of it: where the lift
    /// grows it leans less and goes on, where it fades it leans more and
    /// comes back. (So glider pilots do; it knows nothing but what it feels.)
    Soars,
}

/// What a flier is after, and what the air does where it is.
#[derive(Clone, Copy, Debug)]
pub struct Wants {
    /// Metres up.
    pub height: f64,
    /// How fast the air rises, in m/s.
    pub rising: f64,
    pub course: Course,
}

#[derive(Clone, Copy, Debug)]
pub struct Flier {
    pub flight: Flight,
    pub pull: Pull,
    air: f64,
    /// Seconds in the air.
    pub time: f64,
    /// Metres along x and z from where it began, and which way it heads: from
    /// x towards z, in radians.
    pub at: [f64; 2],
    pub heads: f64,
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
    /// The rising air it has got used to.
    felt: f64,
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
            at: [0.0; 2],
            heads: 0.0,
            felt: 0.0,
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

    /// The speed at which it likes to be: a safe piece above the slowest,
    /// which is more when it leans.
    pub fn likes(&self) -> f64 {
        1.22 * self.flight.slowest / self.leans.cos().sqrt()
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

    /// How far it shall lean now.
    fn leaning(&self, wants: &Wants) -> f64 {
        let g = self.pull.get();
        let far = match wants.course {
            Course::Leans(far) => far,
            Course::To(heading) => {
                let off = (heading - self.heads + PI).rem_euclid(TAU) - PI;
                // So far that it would be there in a few seconds.
                let within = 3.0 / self.nimble();
                (self.speed * off / (within * g)).atan()
            }
            Course::Soars => {
                let grows = (wants.rising - self.felt) * 1.4;
                CIRCLES - grows.clamp(-0.22, 0.26)
            }
        };
        // No further than its wings can carry it, nor so far that one of them
        // would touch the ground.
        let holds = 0.85 * (self.speed / self.flight.slowest).powi(2);
        let room = ((self.height - 0.15 * self.flight.span) / (0.5 * self.flight.span)).max(0.0);
        let most = (1.0 / holds.max(1.0))
            .acos()
            .min(0.8 * room.min(1.0).asin());
        far.clamp(-most, most)
    }

    /// How quickly it leans over: small ones are quick.
    fn nimble(&self) -> f64 {
        (self.pull.get() / self.flight.span).sqrt()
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
        let f = self.flight;
        let (g, likes, low) = (self.pull.get(), self.likes(), self.height < f.span);
        self.time += dt;
        let swings = if self.effort > 0.0 {
            0.35 + 0.85 * self.effort
        } else {
            0.0
        };
        self.swing += (swings - self.swing) * (dt * 5.0).min(1.0);
        self.felt += (wants.rising - self.felt) * (dt / 2.5).min(1.0);
        self.turning = (self.leaning(wants) - self.leans) * self.nimble();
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
        // Leaning, it must carry more to be held up as before.
        let steady = 1.0 / self.leans.cos() + 1.1 * fast - 1.6 * (self.slope + 1.0 / f.glides);
        let throw = 0.62 * self.effort * (PI * down - 1.0);
        self.load = ((steady + throw) * (1.0 - self.tucks)).clamp(0.0, most.min(3.5));

        let work = self.effort * ARMS * f.mass * BURSTS * USEFUL * PI * down;
        let thrust = work / self.speed.max(0.6 * f.slowest);
        let drag = f.drag(self.speed, self.load, by, self.air, self.pull);
        self.speed += dt * ((thrust - drag) / f.mass - g * self.slope.sin());
        self.speed = self.speed.max(1.0);
        let (aside, up) = self.leans.sin_cos();
        self.slope += dt * g * (self.load * up - self.slope.cos()) / self.speed.max(4.0);
        self.slope = self.slope.clamp(-1.2, 1.2);
        let on = self.speed * self.slope.cos();
        self.heads += dt * g * self.load * aside / on.max(4.0);
        let (z, x) = self.heads.sin_cos();
        self.at[0] += dt * on * x;
        self.at[1] += dt * on * z;
        self.height += dt * (self.speed * self.slope.sin() + wants.rising);
        let spent = self.effort - 0.12;
        self.breath = (self.breath - dt * spent / if spent > 0.0 { WIND } else { 0.5 * WIND })
            .clamp(0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{GREAT, LEAPS, Shape};
    use super::*;

    fn roc(pull: Pull) -> Flight {
        Shape::RocAloft.grown(true, pull).flight(pull, 1.2)
    }

    /// Strokes of one strength for so long, from a glide: metres won.
    fn wins(flight: Flight, pull: Pull, effort: f64) -> f64 {
        let mut f = Flier::thrown(flight, pull, 1.2, 1000.0, 0.0, 0.0);
        (f.speed, f.load, f.swing) = (f.likes(), 1.0, 0.0);
        f.slope = 0.0;
        let still = Wants {
            height: 0.0,
            rising: 0.0,
            course: Course::Leans(0.0),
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

    /// Every bird of the table by the same rules: it sinks without strokes and
    /// climbs the more the harder they are; and it likes to fly about as fast
    /// as those did that were timed (Pennycuick and others, 2013; they were on
    /// their way south, and in a hurry).
    #[test]
    fn all_birds_fly_by_these() {
        use crate::lives::table::Bird;
        let timed = |b| match b {
            Bird::Starling => Some(15.4),
            Bird::Kestrel => Some(12.6),
            Bird::Goshawk => Some(16.1),
            Bird::Gull => Some(13.4),
            Bird::Mallard => Some(19.7),
            Bird::Heron => Some(12.7),
            Bird::Goose => Some(19.0),
            Bird::Eagle => Some(14.4),
            _ => None,
        };
        for bird in Bird::ALL {
            let flight = bird.flight(Pull::EARTH, 1.2);
            let up = [0.0, 0.35, 1.0].map(|e| wins(flight, Pull::EARTH, e));
            let cruises = flight.cruises;
            println!(
                "{bird:?}: {up:.1?} m/s up; cruises at {cruises:.1} m/s, timed {:?}; {:.1} strokes a second, {:.0} on for 1 down",
                timed(bird),
                flight.beats,
                flight.glides
            );
            assert!(
                up[0] < -0.2 && up[1] > up[0] && up[2] > up[1] && up[2] > 1.0,
                "{bird:?}"
            );
            if let Some(was) = timed(bird) {
                assert!((0.65..1.1).contains(&(cruises / was)), "{bird:?}");
            }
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
                course: Course::Leans(0.0),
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

    fn flying(flight: Flight, height: f64) -> Flier {
        let mut f = Flier::thrown(flight, Pull::EARTH, 1.2, height, 0.0, 0.0);
        (f.speed, f.load, f.swing, f.slope) = (f.likes(), 1.0, 0.0, 0.0);
        f
    }

    /// Leaning takes it round, in the circle that speed and pull make of it
    /// (speed squared over pull and the tangent of the lean), and costs
    /// height; the jackdaw turns in a far smaller one than the roc.
    #[test]
    fn leaning_turns() {
        let jackdaw = Flight::of(0.24, 0.68, 0.062, Pull::EARTH, 1.2);
        let round = |flight: Flight, lean: f64| {
            let mut f = flying(flight, 1000.0);
            let glides = Wants {
                height: 0.0,
                rising: 0.0,
                course: Course::Leans(lean),
            };
            f.step(12.0, &glides);
            let (high, heads, mut far, mut speed) = (f.height, f.heads, 0.0, 0.0);
            for _ in 0..500 {
                let was = f.at;
                f.step(0.02, &glides);
                far += (f.at[0] - was[0]).hypot(f.at[1] - was[1]);
                speed += f.speed / 500.0;
            }
            let turned = f.heads - heads;
            let ought = speed * speed / (Pull::EARTH.get() * lean.tan());
            (far / turned, ought, (high - f.height) / 10.0)
        };
        let mut last = f64::MAX;
        for (name, flight) in [("roc", roc(Pull::EARTH)), ("jackdaw", jackdaw)] {
            let (wide, ought, sinks) = round(flight, 0.45);
            let straight = round(flight, 1e-4).2;
            println!(
                "{name}: a circle {wide:.1} m to its middle ({ought:.1} by rule), sinks {sinks:.2} m/s, straight on {straight:.2}"
            );
            assert!((wide / ought - 1.0).abs() < 0.12, "{name}");
            assert!(sinks > 1.08 * straight, "{name}");
            assert!(wide < 0.5 * last);
            last = wide;
        }
        let left = round(roc(Pull::EARTH), -0.45).0;
        assert!(left < 0.0);
    }

    /// It comes round to where it means to go, the short way, and stays so.
    #[test]
    fn it_goes_where_it_means_to() {
        for to in [-2.6, -0.8, 0.4, 1.5, 3.0] {
            let mut f = flying(roc(Pull::EARTH), 60.0);
            let wants = Wants {
                height: 60.0,
                rising: 0.0,
                course: Course::To(to),
            };
            let mut past = 0.0f64;
            for _ in 0..40 * 30 {
                f.step(1.0 / 30.0, &wants);
                past = past.max((f.heads - to) * to.signum());
            }
            println!("to {to}: at {:.2}, went {past:.2} past it", f.heads);
            assert!((f.heads - to).abs() < 0.05 && past < 0.12);
            assert!(f.height > 40.0);
        }
    }

    /// A column of air rises, 100 m to its edge. It flies in off the middle,
    /// circles, finds the best of it by feel alone, and is carried up without
    /// a stroke. One that flies straight on is out of it in no time.
    #[test]
    fn it_rides_rising_air() {
        let middle = [150.0, 60.0];
        let ride = |circles: bool| {
            let mut f = flying(roc(Pull::EARTH), 60.0);
            let (mut off, mut beats, mut inside) = (0.0, 0, false);
            for n in 0..120 * 30 {
                let r = (f.at[0] - middle[0]).hypot(f.at[1] - middle[1]);
                let rising = 3.0 * (-(r / 100.0).powi(2)).exp();
                inside |= rising > 1.0;
                let course = if circles && inside {
                    Course::Soars
                } else {
                    Course::To(0.0)
                };
                f.step(
                    1.0 / 30.0,
                    &Wants {
                        height: 30.0,
                        rising,
                        course,
                    },
                );
                beats += usize::from(f.effort > 0.0 && n > 60);
                if n > 60 * 30 {
                    off += r / (60.0 * 30.0);
                }
            }
            (f.height, off, beats)
        };
        let (up, off, beats) = ride(true);
        let (low, ..) = ride(false);
        println!(
            "circling: {up:.0} m up after two minutes, {off:.0} m from the middle, {beats} beats; straight on: {low:.0} m"
        );
        assert!(up > 140.0 && off < 80.0 && beats == 0);
        assert!(low < 75.0);
    }
}
