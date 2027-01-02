//! The blue one: a light that stands in no chart.
//!
//! The owner: "include 1 star, a blue dot on the night sky, which moves unlike known stars
//! across the night sky. maybe it's an ancient satellite. maybe something more
//! sinister."
//!
//! **What it is, nobody has decided.** This page says what it does. Nothing in the game may
//! explain it, and the star chart does not know of it.
//!
//! What one may find out, the longer one looks:
//!
//! 1. It goes against the stars: up in the west and down in the east, slanting across all their
//!    ways, 1.4 times as fast as they. That much a satellite would do.
//! 2. It does not shimmer, however low it stands. So it is near.
//! 3. It never goes dark, though at midnight it must pass through the planet's shadow. So
//!    the light is its own.
//! 4. Now and then it slows, and stops, and hangs for an hour and a half over one place,
//!    while the stars go on behind it. Then it leaves and makes up for the time. No thing
//!    that falls round a world can do that.
//! 5. It is always the same place. It is where the gate stands. Two who measure its height
//!    from two places while it hangs can find the gate by it.
//!
//! 6. **It does not move while it is watched.** One sees it go out of the corner of one's eye;
//!    whoever looks at it finds it still. The owner: "the first to watch it stops the
//!    'star'. those coordinates then become fixed for everyone until it's looked away from";
//!    "if two or more watch it, then it only moves until all look away". See [`Watched`].
//!    When the last has looked away it goes after the way that it should have been on.
//!
//! **An exception to gravity, and stated as one**: on its way it keeps the planet's pull to
//! the letter, as any body on that orbit; at its halts, and two hours on either side
//! of them, it does not.
//!
//! By formula, as all the sky: any moment can be asked for by itself. **But for its being
//! watched**, which no formula can know: that is remembered, once for a world and for all who
//! are in it, in so few words that they can be sent to everyone ([`Stands`]).

use super::{G, Heavens, Orbit, turn_y};
use crate::seed::{Subsystem, derive, mix};
use glam::DVec3;
use std::f64::consts::TAU;

/// Days by the stars for one round, and how far its way leans over, in degrees. It goes round
/// the way the planet turns, and so much faster that it overtakes the ground: therefore
/// it comes up in the west. (What goes round the other way only seems a hasty star.)
/// The owner, of a first one that went three times as fast: "should move more subtly",
/// "a bit faster than regular stars but not by a huge metric". So 1.4 times as fast as they.
const ROUND: f64 = 0.5227;
const LEANS: f64 = 30.0;
/// Days from one time at which it may halt to the next, and how often it does.
const APART: f64 = 3.3;
const HALTS: f64 = 0.7;
/// Seconds: half as long as it hangs, and how long it takes to slow and to be back on
/// its way.
const HANGS: f64 = 2700.0;
const SLOWS: f64 = 7200.0;

#[derive(Clone, Debug)]
pub struct Stranger {
    orbit: Orbit,
    /// Over what it halts: from the planet's centre, in the planet's frame.
    over: DVec3,
    seed: u64,
    day: f64,
    turn_at_start: f64,
}

/// Where it is at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    /// From the planet's centre, in the planet's frame, in metres.
    pub at: DVec3,
    /// From 0, on its way, to 1, hanging.
    pub hangs: f64,
}

/// What is remembered of its being watched. Times are seconds of the clock that all
/// who are in a world share, and that runs at the pace of life.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stands {
    /// Nobody holds it: it is where [`Stranger::at`] has it.
    #[default]
    Free,
    /// Watched: here, from the planet's centre, and for everyone.
    Held(DVec3),
    /// Let go there and then, and on its way back to where it should be.
    Loosed { from: DVec3, at: f64, takes: f64 },
}

/// Who watches it, and what has come of that. One for a world, however many are in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watched {
    by: std::collections::BTreeSet<u64>,
    pub stands: Stands,
}

/// Seconds that it waits after the last has looked away; degrees that it makes in a second to
/// catch up, on the whole; and the least that it takes for that.
const WAITS: f64 = 1.5;
const HURRIES: f64 = 2.0;
const LEAST: f64 = 6.0;

impl Watched {
    /// Someone looks at it, or does so no more. `truth` is where it should be now
    /// ([`Stranger::at`]). Tell it as often as you like; whoever leaves the world looks away.
    pub fn looks(&mut self, who: u64, looks: bool, truth: DVec3, seconds: f64) {
        let (was, here) = (!self.by.is_empty(), self.place(truth, seconds));
        if looks {
            self.by.insert(who);
        } else {
            self.by.remove(&who);
        }
        match (was, !self.by.is_empty()) {
            // The first fixes its place, wherever it has got to.
            (false, true) => self.stands = Stands::Held(here),
            // The last lets it go.
            (true, false) => {
                let behind = here.angle_between(truth).to_degrees();
                self.stands = Stands::Loosed {
                    from: here,
                    at: seconds,
                    takes: (behind / HURRIES).max(LEAST),
                };
            }
            _ => {}
        }
        if let Stands::Loosed { at, takes, .. } = self.stands
            && seconds > at + WAITS + takes
        {
            self.stands = Stands::Free;
        }
    }

    /// Whether this one does.
    pub fn watches(&self, who: u64) -> bool {
        self.by.contains(&who)
    }

    /// How many watch it.
    pub fn many(&self) -> usize {
        self.by.len()
    }

    /// Where it stands, from the planet's centre: the same for everyone.
    pub fn place(&self, truth: DVec3, seconds: f64) -> DVec3 {
        match self.stands {
            Stands::Free => truth,
            Stands::Held(at) => at,
            Stands::Loosed { from, at, takes } => {
                let gone = eased((seconds - at - WAITS) / takes);
                let (a, b) = (from.normalize(), truth.normalize());
                let apart = a.angle_between(b);
                if apart < 1.0e-9 || gone >= 1.0 {
                    return truth;
                }
                // (Along the shortest way over the sky; from right across, any will do.)
                let side = (b - a * a.dot(b))
                    .try_normalize()
                    .unwrap_or(a.any_orthonormal_vector());
                (a * (apart * gone).cos() + side * (apart * gone).sin()) * truth.length()
            }
        }
    }
}

/// Whether one who looks along `forward` looks at it: near the middle of the sight, not
/// from the corner of the eye. `already`: he did so a moment ago (one does not lose it at once).
/// `sight`: degrees that the picture is high, for a telescope shows little.
pub fn looked_at(forward: DVec3, to: DVec3, sight: f64, already: bool) -> bool {
    let wide: f64 = if already { 13.0 } else { 9.0 };
    forward.angle_between(to).to_degrees() < wide.min(0.5 * sight)
}

fn eased(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Stranger {
    /// `over`: the direction of the gate.
    pub fn new(heavens: &Heavens, over: DVec3) -> Self {
        let set = &heavens.settings;
        let seed = derive(set.seed, Subsystem::Stars, 1);
        let lot = |k: u64| (mix(seed ^ k) >> 11) as f64 / (1u64 << 53) as f64 * TAU;
        let mu = G * heavens.planet_mass;
        let round = ROUND * set.day;
        let a = (mu * (round / TAU).powi(2)).cbrt();
        Self {
            orbit: Orbit::new(a, 0.0, LEANS.to_radians(), lot(1), 0.0, lot(2), mu),
            over: over.normalize(),
            seed,
            day: set.day,
            turn_at_start: heavens.turn_at_start,
        }
    }

    /// Metres from the planet's centre, always.
    pub fn far(&self) -> f64 {
        self.orbit.a
    }

    /// Where it would be if it were what it seems.
    pub fn falling(&self, clock: f64) -> DVec3 {
        turn_y(
            self.orbit.at(clock),
            -(self.turn_at_start + TAU * clock / self.day),
        )
    }

    /// The middle of the halt in the stretch of days that a moment lies in, if it halts then:
    /// when its way brings it nearest to the place.
    pub fn halt(&self, clock: f64) -> Option<f64> {
        let long = APART * self.day;
        let k = (clock / long).floor();
        let lot =
            (mix(self.seed ^ 0x4a17 ^ (k as i64 as u64) << 16) >> 11) as f64 / (1u64 << 53) as f64;
        if lot > HALTS {
            return None;
        }
        let near = |t: f64| self.falling(t).dot(self.over);
        // (Well within the stretch, so that no halt runs over its end.)
        let (from, to) = ((k + 0.15) * long, (k + 0.85) * long);
        let step = (to - from) / 400.0;
        let mut best = (0..=400)
            .map(|i| from + f64::from(i) * step)
            .max_by(|a, b| near(*a).total_cmp(&near(*b)))?;
        let mut wide = step;
        for _ in 0..24 {
            wide *= 0.6;
            for t in [best - wide, best + wide] {
                if near(t) > near(best) {
                    best = t;
                }
            }
        }
        Some(best)
    }

    pub fn at(&self, clock: f64) -> Now {
        let Some(halt) = self.halt(clock) else {
            return Now {
                at: self.falling(clock),
                hangs: 0.0,
            };
        };
        let off = clock - halt;
        let x = off.abs();
        if x >= HANGS + SLOWS {
            return Now {
                at: self.falling(clock),
                hangs: 0.0,
            };
        }
        // How far along its way it is, in seconds of a true fall: none while it hangs, all of
        // it at the end, and no jerk at either.
        let gone = if x <= HANGS {
            0.0
        } else {
            let (t, all) = ((x - HANGS) / SLOWS, HANGS + SLOWS);
            t * t * (3.0 - 2.0 * t) * all + t * t * (t - 1.0) * SLOWS
        };
        let hangs = eased((HANGS + SLOWS - x) / SLOWS);
        let on_its_way = self.falling(halt + gone.copysign(off)).normalize();
        // And over to the place itself, for its way passes beside it.
        let at = (on_its_way * (1.0 - hangs) + self.over * hangs).normalize() * self.orbit.a;
        Now { at, hangs }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heavens::stars::seen;
    use crate::heavens::tests::like_ours;

    fn both() -> (Heavens, Stranger) {
        let h = Heavens::new(like_ours(), DVec3::new(0.62, 0.24, 0.75));
        let s = Stranger::new(&h, DVec3::new(-0.4, 0.45, 0.8));
        (h, s)
    }

    /// On its way it keeps to Kepler's law, and goes against the stars.
    #[test]
    fn it_goes_against_the_stars() {
        let (h, s) = both();
        let mu = G * h.planet_mass;
        let round = TAU * (s.far().powi(3) / mu).sqrt();
        assert!((round / h.settings.day - ROUND).abs() < 1.0e-9);
        println!("{:.0} km out", s.far() / 1000.0);
        // Seen from the equator while high up: a star goes to the west, this to the east.
        let (mut looked, mut sum) = (0, 0.0);
        for k in 0..2000 {
            let clock = f64::from(k) * 700.0;
            let up = DVec3::new((f64::from(k)).cos(), 0.0, (f64::from(k)).sin());
            let from = up * h.settings.planet_radius;
            let east = DVec3::Y.cross(up);
            let sight = |c: f64| (s.at(c).at - from).normalize();
            if s.at(clock).hangs > 0.0
                || s.at(clock + 60.0).hangs > 0.0
                || sight(clock).dot(up) < 0.7
            {
                continue;
            }
            looked += 1;
            sum += (sight(clock + 60.0).angle_between(sight(clock))).to_degrees();
            assert!((sight(clock + 60.0) - sight(clock)).dot(east) > 0.0);
            let star = &h.stars.all[k as usize % 50];
            let goes = h.star_at(star, clock + 60.0) - h.star_at(star, clock);
            assert!(goes.dot(DVec3::Y.cross(h.star_at(star, clock))) < 0.0);
        }
        // (A minute of the world is a second of play.)
        let pace = sum / f64::from(looked);
        println!("{pace:.2} degrees in a second of play; a star 0.25");
        assert!(
            looked > 50 && (0.29..0.38).contains(&pace),
            "{looked} {pace}"
        );
    }

    /// Now and then it hangs over the place, and only there; it never leaps.
    #[test]
    fn it_halts_over_one_place() {
        let (h, s) = both();
        let stretch = APART * h.settings.day;
        let halts: Vec<f64> = (0..60)
            .filter_map(|k| s.halt((f64::from(k) + 0.5) * stretch))
            .collect();
        println!("{} halts in {:.0} days", halts.len(), 60.0 * APART);
        assert!((25..58).contains(&halts.len()));
        for halt in &halts {
            for t in [-0.99, -0.4, 0.0, 0.7, 0.99] {
                let now = s.at(halt + t * HANGS);
                assert!(now.hangs == 1.0 && now.at.normalize().distance(s.over) < 1.0e-9);
            }
            // The stars go on behind it.
            let star = &h.stars.all[0];
            let goes = h
                .star_at(star, halt - HANGS)
                .distance(h.star_at(star, halt + HANGS));
            assert!(goes > 0.02);
        }
        // No leap at any time, and never faster than some times its own pace.
        let pace = TAU / (ROUND * h.settings.day) + TAU / h.settings.day;
        let mut last = s.at(0.0).at.normalize();
        let mut most: f64 = 0.0;
        for k in 1..60_000 {
            let now = s.at(f64::from(k) * 30.0).at.normalize();
            most = most.max(now.distance(last) / 30.0 / pace);
            last = now;
        }
        println!("at most {most:.2} times its pace");
        assert!(most < 3.0, "{most}");
    }

    /// The first to watch it fixes it for all; it goes on when the last has looked away, and
    /// comes back to its way without a leap.
    #[test]
    fn it_does_not_move_while_it_is_watched() {
        let (h, s) = both();
        // (A clock of life, and the world's, that runs sixty times as fast. Not at a halt.)
        let start = (0..400)
            .map(|k| f64::from(k) * 5000.0)
            .find(|c| (0..12).all(|k| s.at(c + f64::from(k) * 1000.0).hangs == 0.0))
            .expect("a while on its way");
        let truth = |t: f64| s.at(start + 60.0 * t).at;
        let mut w = Watched::default();
        assert_eq!(w.place(truth(5.0), 5.0), truth(5.0));
        w.looks(1, true, truth(10.0), 10.0);
        let there = truth(10.0);
        w.looks(2, true, truth(20.0), 20.0);
        w.looks(1, true, truth(25.0), 25.0);
        assert!(w.place(truth(30.0), 30.0) == there && w.many() == 2);
        // The first looks away: the other holds it yet.
        w.looks(1, false, truth(40.0), 40.0);
        assert_eq!(w.place(truth(60.0), 60.0), there);
        assert!(truth(60.0).angle_between(there) > 0.08);
        // One who never looked, and looks away, changes nothing.
        w.looks(3, false, truth(61.0), 61.0);
        assert_eq!(w.place(truth(70.0), 70.0), there);
        w.looks(2, false, truth(70.0), 70.0);
        assert!(w.place(truth(70.5), 70.5).distance(there) < 1.0);
        let (mut last, mut t) = (there, 70.0);
        while w.stands != Stands::Free {
            t += 0.05;
            w.looks(1, false, truth(t), t);
            let now = w.place(truth(t), t);
            let pace = now.angle_between(last).to_degrees() / 0.05;
            assert!(pace < 3.0 * HURRIES, "{pace}");
            last = now;
            assert!(t < 120.0);
        }
        println!("back on its way {:.1} s after", t - 70.0);
        assert_eq!(w.place(truth(t), t), truth(t));
        // Caught while it hurries, it stops there.
        w.looks(1, true, truth(200.0), 200.0);
        w.looks(1, false, truth(260.0), 260.0);
        let there = w.place(truth(261.8), 261.8);
        assert!(there.angle_between(truth(261.8)) > 0.01);
        w.looks(2, true, truth(261.8), 261.8);
        assert_eq!(w.place(truth(300.0), 300.0), there);
        assert_eq!(h.settings.seed, 1);
    }

    /// Two who measure it while it hangs find what it hangs over.
    #[test]
    fn it_gives_the_place_away() {
        let (h, s) = both();
        let halt = (0..20)
            .find_map(|k| s.halt((f64::from(k) + 0.5) * APART * h.settings.day))
            .expect("a halt");
        let at = s.at(halt).at;
        let r = h.settings.planet_radius;
        let from = |d: DVec3| {
            let up = (s.over + d).normalize();
            (up * r, (at - up * r).normalize(), up)
        };
        let (a, b) = (from(DVec3::X * 0.3), from(DVec3::Y * 0.4));
        assert!(seen(a.2, a.1).0 > 30.0 && seen(b.2, b.1).0 > 30.0);
        // Where the two lines of sight meet.
        let across = a.1.cross(b.1);
        let along = (b.0 - a.0).cross(b.1).dot(across) / across.length_squared();
        let met = (a.0 + a.1 * along).normalize();
        assert!(met.distance(s.over) * r < 1000.0);
    }
}
