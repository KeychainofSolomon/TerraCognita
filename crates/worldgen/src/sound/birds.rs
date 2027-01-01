//! Voices of birds at their nests.
//!
//! None is recorded. A bird's voice is a string of overtones over one low note, let
//! through its throat, which is a tube and favours some of them; it breaks and is
//! rough by how hard it is blown. So each call here is a few notes, and each note a
//! pitch that rises and falls, a throat, and a roughness.
//!
//! What was read: among falcons the highest pitch falls clearly with size, while how
//! long the notes are does not go by size (Scientific Reports 13, 27716, 2023). The
//! figures for each call are round ones from common description, set by numbers and not
//! yet held against recordings by ear. The roc has no living voice to go by: it is a
//! jackdaw's, brought down by the cube root of its weight.

use super::{Air, Band, Dice, Dull, behind, loud, reaches};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Call {
    #[default]
    Gull,
    Eagle,
    Kestrel,
    Goose,
    Mallard,
    Roc,
}

/// Somebody at a nest who calls.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Caller {
    /// Which one: nought is nobody.
    pub id: u32,
    pub calls: Call,
    pub far: f64,
    pub side: f64,
    /// Metres that the way to the ear is longer than the straight one.
    pub longer: f64,
    /// How much it has to say, from 0 to 1: 1 is alarm.
    pub eager: f64,
}

/// What a kind of call is made of.
struct Manner {
    /// Decibels a metre off.
    loud: f64,
    /// Hertz at the start of a note, at its height and at its end.
    pitch: [f32; 3],
    /// How long a note is and the rest after it, in seconds; and how many there are.
    long: f32,
    rest: f32,
    many: [f32; 2],
    /// What the throat favours, in hertz, and how widely, in octaves.
    throat: f32,
    wide: f32,
    /// How much of it is breath and break.
    rough: f32,
    /// How much of its loudness and its pitch the last note has against the first.
    fades: f32,
    sinks: f32,
    /// Seconds from one call to the next, when it has little to say and much.
    waits: [f32; 2],
}

/// Kilograms of a jackdaw and of the roc, and the hertz of the first one's call.
const JACKDAW: (f64, f64) = (0.24, 1150.0);
const ROC: f64 = 293.0;

/// Hertz of a voice, brought from one weight to another.
pub fn pitch_by_weight(hertz: f64, from: f64, to: f64) -> f64 {
    hertz * (from / to).cbrt()
}

impl Call {
    pub const ALL: [Self; 6] = [
        Self::Gull,
        Self::Eagle,
        Self::Kestrel,
        Self::Goose,
        Self::Mallard,
        Self::Roc,
    ];

    /// Decibels a metre off.
    pub fn loudness(self) -> f64 {
        self.manner().loud
    }

    fn manner(self) -> Manner {
        match self {
            // The long "kyow", now and then a whole row of them.
            Self::Gull => Manner {
                loud: 96.0,
                pitch: [880.0, 1240.0, 760.0],
                long: 0.34,
                rest: 0.13,
                many: [1.0, 7.0],
                throat: 2100.0,
                wide: 1.0,
                rough: 0.22,
                fades: 0.7,
                sinks: 0.92,
                waits: [26.0, 2.5],
            },
            // A quick yelping, higher than so large a bird should have.
            Self::Eagle => Manner {
                loud: 94.0,
                pitch: [1050.0, 1420.0, 1120.0],
                long: 0.12,
                rest: 0.11,
                many: [7.0, 14.0],
                throat: 2500.0,
                wide: 0.8,
                rough: 0.25,
                fades: 0.8,
                sinks: 0.88,
                waits: [95.0, 5.0],
            },
            Self::Kestrel => Manner {
                loud: 88.0,
                pitch: [2650.0, 3150.0, 2700.0],
                long: 0.085,
                rest: 0.085,
                many: [5.0, 12.0],
                throat: 3600.0,
                wide: 0.6,
                rough: 0.14,
                fades: 0.9,
                sinks: 1.0,
                waits: [60.0, 2.0],
            },
            Self::Goose => Manner {
                loud: 95.0,
                pitch: [400.0, 560.0, 430.0],
                long: 0.17,
                rest: 0.07,
                many: [2.0, 5.0],
                throat: 1250.0,
                wide: 0.75,
                rough: 0.42,
                fades: 0.85,
                sinks: 1.05,
                waits: [48.0, 2.2],
            },
            // The falling row of the duck.
            Self::Mallard => Manner {
                loud: 88.0,
                pitch: [230.0, 262.0, 205.0],
                long: 0.15,
                rest: 0.11,
                many: [3.0, 9.0],
                throat: 1500.0,
                wide: 0.7,
                rough: 0.50,
                fades: 0.35,
                sinks: 0.93,
                waits: [55.0, 3.0],
            },
            Self::Roc => {
                let low = pitch_by_weight(JACKDAW.1, JACKDAW.0, ROC) as f32;
                Manner {
                    loud: 118.0,
                    pitch: [0.85 * low, 1.25 * low, 0.70 * low],
                    // (What is large is slow as well.)
                    long: 0.95,
                    rest: 0.55,
                    many: [1.0, 4.0],
                    throat: 4.2 * low,
                    wide: 1.1,
                    rough: 0.55,
                    fades: 0.8,
                    sinks: 0.90,
                    waits: [130.0, 12.0],
                }
            }
        }
    }
}

/// Decibels of a caller at the ear: with the way the sound spreads, and what the air
/// takes and what stands between, at the pitch that its throat favours.
pub fn at_the_ear(c: &Caller, air: Air) -> f64 {
    let m = c.calls.manner();
    let far = c.far.max(1.0);
    let hertz = f64::from(m.throat);
    let lost = (3.0 * (hertz / reaches(far)).powi(2)).min(60.0);
    m.loud - 20.0 * far.log10() - lost - behind(c.longer, hertz, air.warmth)
}

/// Overtones that are reckoned.
const TONES: usize = 9;

/// The organ of one that calls. It keeps its own time from one call to the next.
#[derive(Clone, Copy, Default)]
pub(super) struct Syrinx {
    pub of: u32,
    calls: Call,
    eager: f32,
    /// Seconds until the next note, or into this one if that is under way.
    waits: f32,
    into: f32,
    sounds: bool,
    /// Notes of this call that are left, and how many it has.
    left: u32,
    many: u32,
    /// How long this note is, and how high and loud against others.
    long: f32,
    high: f32,
    strong: f32,
    turn: f32,
    breaks: f32,
    parts: [f32; TONES],
    breath: Band,
    dull: Dull,
    pub size: f32,
    pub to: f32,
    pub side: f32,
}

impl Syrinx {
    /// One who has come within hearing: somewhere between two of its calls.
    pub fn new(c: &Caller, dice: &mut Dice) -> Self {
        let m = c.calls.manner();
        let every = m.waits[0] + (m.waits[1] - m.waits[0]) * c.eager as f32;
        Self {
            of: c.id,
            waits: every * dice.next(),
            side: c.side as f32,
            ..Self::default()
        }
    }

    pub fn hears(&mut self, c: &Caller, air: Air, hushed: f32, rate: f32) {
        self.calls = c.calls;
        // (Somebody has come: it does not finish waiting first.)
        let eager = c.eager.clamp(0.0, 1.0) as f32;
        if eager > self.eager + 0.4 {
            self.waits = self.waits.min(0.4);
        }
        self.eager = eager;
        self.side += (c.side as f32 - self.side) * 0.05;
        self.to = loud(at_the_ear(c, air)) * hushed;
        self.dull.tune(reaches(c.far.max(1.0)) as f32, rate);
    }

    /// Whether it is heard at this moment, or could be in the next.
    pub fn busy(&self) -> bool {
        self.sounds && self.size > 1.0e-5
    }

    /// What it is about in the next `seconds`; and the overtones of its note as its
    /// pitch is now.
    pub fn block(&mut self, seconds: f32, rate: f32, dice: &mut Dice) {
        let m = self.calls.manner();
        if !self.sounds {
            self.waits -= seconds;
            if self.waits > 0.0 || self.to <= 0.0 {
                return;
            }
            if self.left == 0 {
                self.many = (m.many[0]
                    + (m.many[1] - m.many[0]) * dice.next().powf(1.5 - self.eager))
                .round() as u32;
                self.left = self.many.max(1);
            }
            self.sounds = true;
            self.into = 0.0;
            let gone = 1.0 - self.left as f32 / self.many.max(1) as f32;
            self.long = m.long * (0.88 + 0.24 * dice.next());
            self.high = (1.0 + (m.sinks - 1.0) * gone)
                * (0.95 + 0.10 * dice.next())
                * (1.0 + 0.08 * self.eager);
            self.strong = (1.0 + (m.fades - 1.0) * gone) * (0.85 + 0.3 * dice.next());
            self.breath.tune(m.throat, 1.2, rate);
        }
        let hertz = self.pitch(&m);
        // Each overtone by how near it lies to what the throat favours.
        let mut whole = 0.0;
        for (n, part) in self.parts.iter_mut().enumerate() {
            let tone = hertz * (n + 1) as f32;
            let off = (tone / m.throat).log2() / m.wide;
            *part = if tone < 0.42 * rate {
                (-off * off).exp() + 0.10 / (n + 1) as f32
            } else {
                0.0
            };
            whole += *part * *part;
        }
        let even = 1.0 / whole.sqrt().max(1.0e-6);
        self.parts.iter_mut().for_each(|p| *p *= even);
    }

    /// How high it is now.
    fn pitch(&self, m: &Manner) -> f32 {
        let t = (self.into / self.long.max(1.0e-3)).clamp(0.0, 1.0);
        let [a, b, c] = m.pitch;
        // Up quickly, and down slowly.
        let hertz = if t < 0.35 {
            a + (b - a) * (std::f32::consts::FRAC_PI_2 * t / 0.35).sin()
        } else {
            b + (c - b) * ((t - 0.35) / 0.65).powf(1.6)
        };
        hertz * self.high
    }

    pub fn sing(&mut self, rate: f32, dice: &mut Dice) -> f32 {
        let m = self.calls.manner();
        self.into += 1.0 / rate;
        if self.into >= self.long {
            self.sounds = false;
            self.left = self.left.saturating_sub(1);
            self.waits = if self.left > 0 {
                m.rest * (0.85 + 0.3 * dice.next())
            } else {
                let every = m.waits[0] + (m.waits[1] - m.waits[0]) * self.eager;
                every * (0.35 + 1.3 * dice.next())
            };
            return 0.0;
        }
        self.turn = (self.turn + self.pitch(&m) / rate).fract();
        // It breaks: some seventy times in a second the voice gives way.
        self.breaks = (self.breaks + (58.0 + 26.0 * self.high) / rate).fract();
        let gives = 1.0 - 0.75 * m.rough * (0.5 - 0.5 * (TAU * self.breaks).cos());
        // Sines of all the overtones from that of the first (each from the two
        // before it).
        let a = TAU * self.turn;
        let twice = 2.0 * a.cos();
        let (mut before, mut now) = (0.0, a.sin());
        let mut voice = 0.0;
        for part in self.parts {
            voice += part * now;
            (before, now) = (now, twice * now - before);
        }
        let breath = self.breath.pass(dice.noise());
        let t = self.into / self.long;
        let swells = (t / 0.08).min(1.0) * ((1.0 - t) / 0.30).min(1.0);
        let x = (voice * gives * (1.0 - 0.4 * m.rough) + 0.8 * m.rough * breath) * swells;
        self.dull.pass(x * self.strong * self.size)
    }
}
