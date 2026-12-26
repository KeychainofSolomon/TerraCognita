//! Keeping the pace on a slower graphics card.
//!
//! When the card needs longer for a picture than a steady pace allows, the
//! costliest ornaments are left out one step at a time, and they come back
//! one step at a time when there is room again. What each costs is known
//! from the benchmark's "what costs what": hollows and mist together some
//! six parts in a hundred of a frame, shadows twenty, and the number of
//! lines of the small picture nearly all the rest.

/// What one step leaves of each ornament, and of the small picture's lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub name: &'static str,
    pub hollows: f32,
    pub mist: f32,
    pub shadows: f32,
    pub lines: f32,
}

const fn step(name: &'static str, hollows: f32, mist: f32, shadows: f32, lines: f32) -> Step {
    Step {
        name,
        hollows,
        mist,
        shadows,
        lines,
    }
}

pub const STEPS: [Step; 5] = [
    step("everything", 1.0, 1.0, 1.0, 1.0),
    step("without mist and hollows", 0.0, 0.0, 1.0, 1.0),
    step("without shadows", 0.0, 0.0, 0.0, 1.0),
    step("four fifths of the lines", 0.0, 0.0, 0.0, 0.8),
    step("two thirds of the lines", 0.0, 0.0, 0.0, 0.67),
];

/// Milliseconds of the card's work on one picture above which the pace is
/// too slow: 45 pictures a second.
pub const SLOW: f32 = 22.0;
/// Below this there is room to give back a step. The dearest step back
/// (from four fifths of the lines to all) costs a good half more, so half
/// of `SLOW` leaves it under `SLOW` afterwards.
pub const EASY: f32 = 11.0;
/// Seconds that the pace must be too slow before a step is taken, and
/// seconds of room before one is given back. Slow to give back, so that
/// the picture does not flicker between two steps.
const PATIENCE: (f32, f32) = (1.5, 8.0);
/// Seconds after a step during which nothing is judged: the card reports
/// its times a few frames late.
const SETTLES: f32 = 1.0;

#[derive(Clone, Debug, Default)]
pub struct Ease {
    at: usize,
    slow: f32,
    easy: f32,
    settling: f32,
}

impl Ease {
    pub fn step(&self) -> Step {
        STEPS[self.at]
    }

    /// Back to everything, as for a measurement.
    pub fn rest(&mut self) -> bool {
        let changed = self.at != 0;
        *self = Self::default();
        changed
    }

    /// The card took `card_ms` for a picture and `seconds` have passed since
    /// the last was told. True if the step has changed.
    pub fn told(&mut self, card_ms: f32, seconds: f32) -> bool {
        if self.settling > 0.0 {
            self.settling -= seconds;
            return false;
        }
        if card_ms > SLOW {
            self.slow += seconds;
            self.easy = 0.0;
        } else if card_ms < EASY {
            self.easy += seconds;
            self.slow = 0.0;
        } else {
            (self.slow, self.easy) = (0.0, 0.0);
        }
        let to = if self.slow > PATIENCE.0 && self.at + 1 < STEPS.len() {
            self.at + 1
        } else if self.easy > PATIENCE.1 && self.at > 0 {
            self.at - 1
        } else {
            return false;
        };
        *self = Self {
            at: to,
            settling: SETTLES,
            ..Self::default()
        };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// So many seconds of pictures that each take the card `ms`.
    fn run(e: &mut Ease, ms: f32, seconds: f32) -> usize {
        let frame = (ms / 1000.0).max(1.0 / 240.0);
        let mut changes = 0;
        let mut t = 0.0;
        while t < seconds {
            changes += usize::from(e.told(ms, frame));
            t += frame;
        }
        changes
    }

    #[test]
    fn a_fast_card_keeps_everything() {
        let mut e = Ease::default();
        assert_eq!(run(&mut e, 7.4, 600.0), 0);
        assert_eq!(e.step(), STEPS[0]);
    }

    #[test]
    fn a_slow_card_gives_up_one_thing_at_a_time_and_gets_them_back() {
        let mut e = Ease::default();
        // A single slow picture is no reason.
        assert!(!e.told(80.0, 0.08));
        run(&mut e, 12.0, 1.0);
        assert_eq!(e.step(), STEPS[0]);
        // Lasting slowness takes a step, not all at once.
        assert_eq!(run(&mut e, 30.0, 3.0), 1);
        assert_eq!(e.step(), STEPS[1]);
        // Still slow: on to the last step, and no further.
        run(&mut e, 30.0, 60.0);
        assert_eq!(e.step(), STEPS[STEPS.len() - 1]);
        // Between the two bounds nothing changes.
        assert_eq!(run(&mut e, 16.0, 120.0), 0);
        // Room: all comes back, slower than it went.
        assert_eq!(run(&mut e, 6.0, 9.5), 1);
        run(&mut e, 6.0, 60.0);
        assert_eq!(e.step(), STEPS[0]);
    }

    #[test]
    fn the_way_back_does_not_lead_straight_down_again() {
        // The dearest step back multiplies the card's work by the lines
        // that return, at most; from under EASY that stays under SLOW.
        for pair in STEPS.windows(2) {
            let more = (pair[0].lines / pair[1].lines).powi(2).max(1.4);
            assert!(EASY * more < SLOW, "{pair:?}");
        }
    }
}
