//! What the world sounds like, out of what happens in it.
//!
//! No sound is recorded and none is put anywhere. Water sounds by the power
//! that it loses, one law for a creek, a waterfall and the surf; wind by how
//! fast it goes past how thin a thing; a drop by the bubble it leaves; a
//! room by how large it is and how hard its walls. Whatever is added to the
//! world and lets water fall or stands in the wind is heard, and nothing has
//! to say so (`docs/research/sound.md`).
//!
//! The first half is the physics. The second, [`Ensemble`], makes a stream
//! of samples of it. It knows nothing of a planet, of a window or of a sound
//! card: it is told what there is to be heard ([`Heard`]).

use std::f32::consts::TAU;

// ---- The physics.

/// What the ears are in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    /// Degrees.
    pub warmth: f64,
    /// How much of it there is, 1 at the sea at home. Nought: no sound at all.
    pub thick: f64,
}

impl Default for Air {
    fn default() -> Self {
        Self {
            warmth: 15.0,
            thick: 1.0,
        }
    }
}

/// Pascals, where there is as much air as at the sea.
const PRESSES: f64 = 101_325.0;

/// Metres a second that sound goes in air so warm.
pub fn speed(warmth: f64) -> f64 {
    331.3 * (1.0 + warmth.max(-270.0) / 273.15).sqrt()
}

/// Hertz at which a bubble so many metres in radius rings, in a liquid so
/// heavy under such a pressure (Minnaert, 1933). In water at the sea, one of
/// a millimetre rings at 3.3 kilohertz.
pub fn bubble(radius: f64, pressure: f64, density: f64) -> f64 {
    (3.0 * 1.4 * pressure / density).sqrt() / (std::f64::consts::TAU * radius.max(1.0e-5))
}

/// Hertz at which wind sings that goes past a thing so many metres thick
/// (Strouhal, 1878).
pub fn sings(wind: f64, thick: f64) -> f64 {
    0.2 * wind / thick
}

/// Watts of sound from water that loses so many watts by falling. From two
/// things measured, a great waterfall and a brook, which agree: it is the
/// same bubbles in both.
pub fn of_falling(watts: f64) -> f64 {
    1.3e-8 * watts.max(0.0)
}

/// Decibels of so many watts of sound that spread over the ground, at so
/// many metres.
pub fn at_a_distance(watts: f64, metres: f64) -> f64 {
    let over = std::f64::consts::TAU * metres.max(1.0).powi(2);
    10.0 * (watts.max(1.0e-30) / over / 1.0e-12).log10()
}

/// Watts that surf spends on each metre of a beach: the waves' own energy,
/// by their height in metres and the seconds between them. `pull` in m/s².
pub fn surf(height: f64, every: f64, pull: f64) -> f64 {
    1025.0 * pull * pull * height * height * every / (64.0 * std::f64::consts::PI)
}

/// Decibels of wind among leaves. It grows with the sixth power of the wind
/// or nearly.
pub fn of_wind(wind: f64) -> f64 {
    8.0 + 55.0 * wind.max(0.1).log10()
}

/// Decibels of so many millimetres of rain an hour, on ground.
pub fn of_rain(rain: f64) -> f64 {
    35.0 + 14.0 * rain.max(0.01).log10()
}

/// Decibels a kilometre from a volcano whose column stands so many kilometres
/// high; or, with no column, that only steams, by how much from 0 to 1. What
/// goes up goes with the fourth power of the height, and the roar of a jet
/// with what goes up.
pub fn of_eruption(column: f64, steams: f64) -> f64 {
    if column > 0.0 {
        102.0 + 40.0 * (column.max(0.2) / 10.0).log10()
    } else {
        36.0 + 14.0 * steams.clamp(0.0, 1.0)
    }
}

/// Hertz over which little is left after so many metres of air: it takes
/// high sounds first, by the square of how high they are.
pub fn reaches(metres: f64) -> f64 {
    (1000.0 * (1500.0 / metres.max(1.0)).sqrt()).clamp(90.0, 18_000.0)
}

/// Seconds for which a room rings, by its volume and how much wall it has
/// (Sabine, 1922). Bare rock gives nearly all back; what is lost is lost to
/// its passages.
pub fn rings(volume: f64, wall: f64, warmth: f64) -> f64 {
    const TAKES: f64 = 0.08;
    let by_walls = 55.3 / speed(warmth) * volume / (wall * TAKES).max(0.01);
    // The air itself takes some, so that no room rings for a minute.
    1.0 / (1.0 / by_walls.max(0.01) + 1.0 / 14.0)
}

// ---- What there is to be heard.

/// Water that loses power near by: a creek, a fall, a shore.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Water {
    /// Metres off, and from which side: -1 left, 1 right.
    pub far: f64,
    pub side: f64,
    /// Watts that it loses.
    pub watts: f64,
    /// Metres of its deepest: great water holds great bubbles.
    pub deep: f64,
}

/// A stroke of lightning, by its thunder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clap {
    /// Metres to its foot along the ground, and how high it begins.
    pub far: f64,
    pub high: f64,
    pub side: f64,
    /// 1 for a middling one.
    pub strength: f64,
}

/// What a foot comes down on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tread {
    Stone,
    Earth,
    Growth,
    Sand,
    Snow,
    Ice,
    Water,
    Slime,
}

/// A foot that comes down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub on: Tread,
    /// 1 for a grown person who walks, at home. More where one runs, less
    /// where one weighs less.
    pub force: f64,
    pub side: f64,
}

/// All that reaches a pair of ears.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heard {
    pub air: Air,
    /// Metres a second at the ears.
    pub wind: f64,
    /// How much stands about that has leaves, from 0 to 1.
    pub leaves: f64,
    /// Millimetres an hour, of rain and not of snow.
    pub rain: f64,
    /// How much of the ground snow covers: it swallows sound.
    pub snow: f64,
    pub waters: [Water; 3],
    /// The surf, and the seconds from one wave to the next.
    pub surf: Water,
    pub every: f64,
    /// Lava: metres off, side, and how many metres a second it goes.
    pub lava: Option<[f64; 3]>,
    /// A volcano: metres off, side, and how loud a kilometre from it.
    pub roar: Option<[f64; 3]>,
    /// Drops a second that fall near by from a roof.
    pub drips: f64,
    /// The room one is in, if any: seconds that it rings, and metres from
    /// wall to wall.
    pub room: Option<[f64; 2]>,
    /// Whether the ears are under water.
    pub under: bool,
}

// ---- Making it.

/// How loud something of so many decibels is made. The ear is at home from
/// ten to a hundred and ten; a loudspeaker in a room is not. So the steps
/// are made smaller, and a brook is still heard beside a gale.
fn loud(decibels: f64) -> f32 {
    10.0f64.powf((decibels - 92.0) * 0.62 / 20.0) as f32
}

#[derive(Clone, Copy)]
struct Dice(u32);

impl Dice {
    fn bits(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    /// From 0 to 1.
    fn next(&mut self) -> f32 {
        (self.bits() >> 8) as f32 / 16_777_216.0
    }
    /// From -1 to 1.
    fn noise(&mut self) -> f32 {
        self.bits() as i32 as f32 / 2_147_483_648.0
    }
}

/// A band let through, whose noise is as loud wherever it lies.
#[derive(Clone, Copy, Default)]
struct Band {
    s: [f32; 2],
    g: f32,
    k: f32,
    a: f32,
    even: f32,
}

impl Band {
    fn tune(&mut self, hertz: f32, sharp: f32, rate: f32) {
        let hertz = hertz.clamp(15.0, 0.42 * rate);
        self.g = (std::f32::consts::PI * hertz / rate).tan();
        self.k = 1.0 / sharp;
        self.a = 1.0 / (1.0 + self.g * (self.g + self.k));
        // White noise of this dice, let through, has this size.
        self.even = 1.0 / (std::f32::consts::PI / 3.0 * hertz * self.k / rate).sqrt();
    }
    fn pass(&mut self, x: f32) -> f32 {
        let v = self.a * (self.s[0] + self.g * (x - self.s[1]));
        let low = self.s[1] + self.g * v;
        self.s = [2.0 * v - self.s[0], 2.0 * low - self.s[1]];
        v * self.k * self.even
    }
}

/// Lets low sounds through.
#[derive(Clone, Copy, Default)]
struct Dull {
    s: f32,
    k: f32,
}

impl Dull {
    fn tune(&mut self, hertz: f32, rate: f32) {
        self.k = 1.0 - (-TAU * hertz / rate).exp();
    }
    fn pass(&mut self, x: f32) -> f32 {
        self.s += self.k * (x - self.s);
        self.s
    }
}

/// Something that rings and dies away: a bubble, or the tick of a drop.
#[derive(Clone, Copy, Default)]
struct Ping {
    turn: f32,
    step: f32,
    rises: f32,
    size: f32,
    fades: f32,
    side: f32,
}

const PINGS: usize = 96;

/// A burst of noise that swells and dies: ground that gives under a foot.
#[derive(Clone, Copy, Default)]
struct Crush {
    band: Band,
    size: f32,
    /// From 0 to 1, and how fast it gets there.
    swell: f32,
    swells: f32,
    fades: f32,
    /// How much it is made of single grains that break.
    grains: f32,
    grain: f32,
    wait: u32,
    side: f32,
}

const CRUSHES: usize = 6;

/// A noise with a slow life of its own: how loud it is wanders.
#[derive(Clone, Copy, Default)]
struct Wander {
    now: f32,
    to: f32,
    left: f32,
}

impl Wander {
    /// From 0 to 1, steps of so many seconds.
    fn step(&mut self, seconds: f32, slow: f32, dice: &mut Dice) -> f32 {
        self.left -= seconds;
        if self.left <= 0.0 {
            self.to = dice.next();
            self.left = slow * (0.4 + 1.2 * dice.next());
        }
        self.now += (self.to - self.now) * (seconds * 2.5 / slow).min(1.0);
        self.now
    }
}

/// Running water: its great bubbles, its small ones, and the hiss.
#[derive(Clone, Copy, Default)]
struct Stream {
    bands: [Band; 3],
    dull: Dull,
    size: f32,
    to: f32,
    side: f32,
    due: f32,
    /// How much of it is one roar, against single bubbles.
    blurs: f32,
}

struct Roll {
    /// Samples from now, and how loud: each piece of the bolt by itself, as
    /// it arrives.
    pieces: Vec<(u32, f32)>,
    next: usize,
    at: u32,
    size: f32,
    dull: [Dull; 2],
    side: f32,
    until: u32,
}

/// A room, as what goes round in it.
struct Room {
    lines: [Vec<f32>; 4],
    at: [usize; 4],
    long: [usize; 4],
    keeps: [f32; 4],
    dull: [Dull; 4],
    wet: f32,
    to: f32,
}

/// Samples between two looks at what is heard.
const BLOCK: usize = 64;

/// Makes the sound. One for each pair of ears.
pub struct Ensemble {
    rate: f32,
    dice: Dice,
    streams: [Stream; 3],
    surf: Stream,
    roar: Stream,
    /// Where in a wave the surf is, and how great this wave is.
    wave: f32,
    great: f32,
    wind: [[Band; 3]; 2],
    winds: [f32; 3],
    sways: [[Wander; 3]; 2],
    rain: [[Band; 2]; 2],
    rains: f32,
    rains_due: f32,
    drips_due: f32,
    lava: [Band; 2],
    lavas: f32,
    lava_due: f32,
    grumbles: Wander,
    throbs: Wander,
    pings: [Ping; PINGS],
    last: usize,
    crushes: [Crush; CRUSHES],
    trod: usize,
    rolls: Vec<Roll>,
    room: Room,
    muffled: [Dull; 2],
    muffle: f32,
}

impl Ensemble {
    pub fn new(rate: u32) -> Self {
        let rate = rate as f32;
        Self {
            rate,
            dice: Dice(0x9e37_79b9),
            streams: Default::default(),
            surf: Stream::default(),
            roar: Stream {
                blurs: 1.0,
                ..Stream::default()
            },
            wave: 0.0,
            great: 0.7,
            wind: Default::default(),
            winds: [0.0; 3],
            sways: Default::default(),
            rain: Default::default(),
            rains: 0.0,
            rains_due: 0.0,
            drips_due: 1.0,
            lava: Default::default(),
            lavas: 0.0,
            lava_due: 1.0,
            grumbles: Wander::default(),
            throbs: Wander::default(),
            pings: [Ping::default(); PINGS],
            last: 0,
            crushes: [Crush::default(); CRUSHES],
            trod: 0,
            rolls: Vec::new(),
            room: Room {
                lines: std::array::from_fn(|_| vec![0.0; rate as usize]),
                at: [0; 4],
                long: [1000; 4],
                keeps: [0.0; 4],
                dull: Default::default(),
                wet: 0.0,
                to: 0.0,
            },
            muffled: Default::default(),
            muffle: 20_000.0,
        }
    }

    /// Lightning struck this moment: its thunder comes when it can.
    pub fn clap(&mut self, clap: Clap, air: Air) {
        let fast = speed(air.warmth);
        if clap.far > 25_000.0 || air.thick <= 0.01 || self.rolls.len() > 7 {
            return;
        }
        // A bolt is kilometres long, and no part of it is as far as another.
        // Each piece bangs at once; that it rolls is the way it lies.
        const PIECES: usize = 60;
        let mut aside = [0.0f64; 2];
        let mut pieces: Vec<(u32, f32)> = (0..PIECES)
            .map(|k| {
                let t = k as f64 / PIECES as f64;
                for a in &mut aside {
                    *a += f64::from(self.dice.noise()) * clap.high * 0.05;
                }
                let far =
                    ((clap.far + aside[0]).powi(2) + aside[1].powi(2) + (clap.high * t).powi(2))
                        .sqrt()
                        .max(30.0);
                let level = 158.0 - 20.0 * far.log10() - 0.0016 * far
                    + 8.0 * clap.strength.max(0.05).log10();
                // Those that lie along the way to the ear come together.
                let much = 0.25 + 0.75 * self.dice.next();
                (
                    (far / fast * f64::from(self.rate)) as u32,
                    loud(level) * much * 0.5,
                )
            })
            .collect();
        pieces.sort_by_key(|p| p.0);
        let mut dull = [Dull::default(); 2];
        let cut = reaches(clap.far) as f32 * 0.5;
        dull[0].tune(cut, self.rate);
        dull[1].tune(cut.min(700.0), self.rate);
        let until = pieces[PIECES - 1].0 + (2.5 * self.rate) as u32;
        self.rolls.push(Roll {
            pieces,
            next: 0,
            at: 0,
            size: 0.0,
            dull,
            side: clap.side as f32,
            until,
        });
    }

    /// A foot comes down: its heel, and then the ball of it.
    pub fn step(&mut self, step: Step, air: Air) {
        // How high the ground sounds that gives, how sharply, for how long
        // and how loud; the thud of the weight on it; and how much it is
        // grains. By ear and by kind: hard things ring high and short, soft
        // ones low, loose ones long.
        let (hertz, sharp, lasts, gives, thud, falls, grains) = match step.on {
            Tread::Stone => (2300.0, 0.7, 0.014, 45.0, 185.0, 46.0, 0.2),
            Tread::Earth => (620.0, 0.6, 0.040, 42.0, 92.0, 49.0, 0.3),
            Tread::Growth => (3400.0, 0.5, 0.075, 41.0, 84.0, 45.0, 0.6),
            Tread::Sand => (2300.0, 0.5, 0.080, 44.0, 72.0, 42.0, 0.5),
            Tread::Snow => (1450.0, 0.9, 0.105, 49.0, 78.0, 40.0, 1.0),
            Tread::Ice => (1700.0, 1.2, 0.020, 45.0, 250.0, 43.0, 0.1),
            Tread::Water => (850.0, 0.5, 0.130, 52.0, 88.0, 40.0, 0.2),
            Tread::Slime => (360.0, 1.1, 0.070, 49.0, 66.0, 46.0, 0.4),
        };
        let harder = 12.0 * step.force.max(0.05).log10();
        for (part, wait) in [(1.0, 0.0), (0.55, 0.115 / step.force.max(0.4))] {
            let size = loud(gives + harder) * part as f32 * (0.75 + 0.5 * self.dice.next());
            let mut band = Band::default();
            let own = hertz * (0.88 + 0.24 * self.dice.next());
            band.tune(own, sharp, self.rate);
            self.trod = (self.trod + 1) % CRUSHES;
            self.crushes[self.trod] = Crush {
                band,
                size,
                swell: 0.0,
                swells: 1.0 / (0.004 * self.rate),
                fades: (-1.0 / (lasts * self.rate)).exp(),
                grains,
                grain: 0.0,
                wait: (wait * f64::from(self.rate)) as u32,
                side: step.side as f32,
            };
        }
        self.ping(thud, loud(falls + harder), 0.022, -6.0, step.side as f32);
        if matches!(step.on, Tread::Water | Tread::Slime) {
            for _ in 0..7 {
                let radius = 0.001 + 0.005 * f64::from(self.dice.next());
                let tone = bubble(radius, PRESSES * air.thick.max(0.02), 1000.0) as f32;
                let size = loud(gives - 4.0) * self.dice.next();
                self.ping(tone, size, 0.012, 4.0, step.side as f32);
            }
        }
    }

    fn ping(&mut self, hertz: f32, size: f32, lasts: f32, rises: f32, side: f32) {
        if hertz > 0.4 * self.rate {
            return;
        }
        self.last = (self.last + 1) % PINGS;
        self.pings[self.last] = Ping {
            turn: 0.0,
            step: hertz / self.rate,
            rises: 1.0 + rises / self.rate,
            size,
            fades: (-1.0 / (lasts * self.rate)).exp(),
            side,
        };
    }

    /// Makes the next samples, left and right, each from -1 to 1.
    pub fn fill(&mut self, out: &mut [[f32; 2]], heard: &Heard) {
        for part in out.chunks_mut(BLOCK) {
            self.block(part, heard);
        }
    }

    fn block(&mut self, out: &mut [[f32; 2]], h: &Heard) {
        let rate = self.rate;
        let seconds = out.len() as f32 / rate;
        // What the air carries at all.
        let thick = h.air.thick.clamp(0.0, 1.5) as f32;
        let pressure = PRESSES * h.air.thick.max(0.02);
        let hushed = 1.0 - 0.45 * h.snow.clamp(0.0, 1.0) as f32;
        let snowed = 1.0 - 0.7 * h.snow.clamp(0.0, 1.0);

        // ---- Water that runs.
        for (own, w) in self.streams.iter_mut().zip(&h.waters) {
            tune_water(own, w, pressure, snowed, rate);
            own.to = if w.watts > 0.0 {
                loud(at_a_distance(of_falling(w.watts), w.far))
            } else {
                0.0
            };
        }
        for k in 0..3 {
            let w = h.waters[k];
            if w.watts <= 0.0 || w.far > 60.0 {
                continue;
            }
            // Single bubbles, where one is near enough to tell them apart.
            let own = &mut self.streams[k];
            own.due -= seconds * (6.0 + 9.0 * (w.watts as f32).max(1.0).log10().max(0.0));
            if own.due <= 0.0 {
                own.due += 0.2 + 1.6 * self.dice.next();
                let great = great_bubble(w.deep);
                let radius = 0.0012 * (great / 0.0012).powf(f64::from(self.dice.next()));
                let tone = bubble(radius, pressure, 1000.0) as f32;
                let size = self.streams[k].size
                    * (0.5 + 1.5 * self.dice.next())
                    * (1.0 - w.far as f32 / 60.0);
                let side = w.side as f32 + 0.3 * self.dice.noise();
                // A bubble dies away in some thirty turns of its own.
                let rises = 1.5 + 4.0 * self.dice.next();
                self.ping(tone, size, 12.0 / tone, rises, side);
            }
        }

        // ---- The surf: a wave rises, falls over, and runs out hissing.
        tune_water(&mut self.surf, &h.surf, pressure, snowed, rate);
        let every = h.every.max(1.0) as f32;
        self.wave += seconds / every;
        if self.wave >= 1.0 {
            self.wave -= 1.0;
            self.great = 0.35 + 0.9 * self.dice.next();
        }
        self.surf.to = if h.surf.watts > 0.0 {
            let w = self.wave;
            // One does not hear a single wave from far off, but the shore.
            let blurs = (h.surf.far as f32 / 400.0).clamp(0.0, 0.85);
            let breaks = (w / 0.14).min(1.0).powi(2) * (-(w - 0.14).max(0.0) * 4.2).exp();
            let one = breaks * self.great * 1.7;
            loud(at_a_distance(of_falling(h.surf.watts), h.surf.far))
                * (one * (1.0 - blurs) + 0.6 * blurs + 0.08)
        } else {
            0.0
        };

        // ---- A volcano: a jet, that throbs, and comes low over the land.
        self.roar.to = 0.0;
        if let Some([far, side, level]) = h.roar {
            for (band, hertz) in self.roar.bands.iter_mut().zip([38.0, 110.0, 420.0]) {
                band.tune(hertz, 0.6, rate);
            }
            self.roar.dull.tune((reaches(far) * snowed) as f32, rate);
            self.roar.side = side as f32 * 0.7;
            let throbs = 0.55 + 0.8 * self.throbs.step(seconds, 0.9, &mut self.dice);
            self.roar.to = loud(level - 20.0 * (far.max(100.0) / 1000.0).log10()) * throbs;
        }

        // ---- The wind: what it blusters at the ear, and what it sings in
        // whatever is thin.
        let v = h.wind.max(0.0);
        let mut sways = [[0.0f32; 3]; 2];
        for (side, sway) in sways.iter_mut().enumerate() {
            for (k, s) in sway.iter_mut().enumerate() {
                let slow = [0.5, 1.1, 0.45][k];
                *s = 0.35 + 1.1 * self.sways[side][k].step(seconds, slow, &mut self.dice);
            }
            // (Past the ear itself, past leaves, and past needles and grass.)
            self.wind[side][0].tune((sings(v, 0.03) as f32).max(40.0), 0.6, rate);
            let bent = 0.8 + 0.4 * sway[1];
            self.wind[side][1].tune((sings(v, 0.0016) as f32 * bent).max(200.0), 0.7, rate);
            self.wind[side][2].tune((sings(v, 0.0006) as f32 * bent).max(700.0), 0.9, rate);
        }
        let leaves = h.leaves.clamp(0.0, 1.0) as f32;
        let gale = if v > 0.3 {
            loud(of_wind(v)) * hushed
        } else {
            0.0
        };
        let winds = [
            gale * 0.8,
            gale * (0.18 + 0.95 * leaves),
            gale * (0.10 + 0.40 * leaves),
        ];

        // ---- Rain: a hiss from afar, and drops near by.
        let rains = if h.rain > 0.02 {
            loud(of_rain(h.rain) + 5.0 * h.leaves)
        } else {
            0.0
        };
        for side in 0..2 {
            self.rain[side][0].tune(1200.0, 0.45, rate);
            self.rain[side][1].tune(6500.0, 0.5, rate);
        }
        if h.rain > 0.02 && !h.under {
            self.rains_due -= seconds * (14.0 * h.rain as f32).min(170.0);
            while self.rains_due <= 0.0 {
                self.rains_due += 0.2 + 1.6 * self.dice.next();
                // Now and then one that falls in a puddle.
                let wet = self.dice.next() < 0.12;
                let size = rains * (0.15 + 1.3 * self.dice.next().powi(3));
                let side = self.dice.noise();
                if wet {
                    let tone = bubble(
                        0.0006 + 0.0012 * f64::from(self.dice.next()),
                        pressure,
                        1000.0,
                    );
                    self.ping(tone as f32, size, 0.006, 3.0, side);
                } else {
                    let tone = 1200.0 + 5200.0 * self.dice.next();
                    self.ping(tone, size, 0.0011, -160.0, side);
                }
            }
        }

        // ---- Drops from a roof into a pool: each leaves one bubble.
        if h.drips > 0.0 {
            self.drips_due -= seconds * h.drips as f32;
            if self.drips_due <= 0.0 {
                self.drips_due += 0.15 + 1.7 * self.dice.next();
                let tone = bubble(
                    0.0013 + 0.0022 * f64::from(self.dice.next()),
                    pressure,
                    1000.0,
                );
                let size = loud(34.0 + 16.0 * f64::from(self.dice.next()));
                let side = self.dice.noise();
                self.ping(tone as f32, size, 0.022, 5.0, side);
            }
        }

        // ---- Lava: it grumbles, and lets go of great bubbles.
        let lavas = h.lava.map_or(0.0, |[far, _, fast]| {
            loud(74.0 + 8.0 * fast.max(0.05).log10() - 20.0 * (far.max(4.0) / 4.0).log10())
        });
        let lavas = lavas * (0.35 + 1.1 * self.grumbles.step(seconds, 0.7, &mut self.dice));
        self.lava[0].tune(46.0, 0.6, rate);
        self.lava[1].tune(330.0, 0.4, rate);
        if let Some([far, side, _]) = h.lava.filter(|l| l[0] < 80.0) {
            self.lava_due -= seconds * 2.2;
            if self.lava_due <= 0.0 {
                self.lava_due += 0.2 + 1.6 * self.dice.next();
                let radius = 0.03 + 0.12 * f64::from(self.dice.next()).powi(2);
                let tone = bubble(radius, pressure, 2600.0) as f32;
                let size = lavas * (0.5 + 1.2 * self.dice.next()) * (1.0 - far as f32 / 80.0);
                self.ping(tone, size, 0.045, -4.0, side as f32);
            }
        }

        // ---- The room.
        let warm = h.air.warmth;
        self.room.to = 0.0;
        if let Some([rings, wide]) = h.room {
            let trip = wide.max(1.5) / speed(warm);
            for (k, part) in [0.71, 0.93, 1.17, 1.43].iter().enumerate() {
                let want = ((trip * part) as f32 * rate).clamp(40.0, rate - 2.0) as usize;
                // (A room that one walks through may not change its tune at
                // every step: that would whistle.)
                if self.room.long[k].abs_diff(want) * 5 > self.room.long[k] {
                    self.room.long[k] = want;
                }
                let one = self.room.long[k] as f32 / rate;
                self.room.keeps[k] = 10.0f32
                    .powf(-3.0 * one / (rings as f32).max(0.1))
                    .min(0.985);
                self.room.dull[k].tune(4200.0, rate);
            }
            self.room.to = 0.55 * (rings as f32 / 1.6).min(1.0);
        }

        // Under water the air is another world.
        let cut = if h.under { 420.0 } else { 20_000.0 };
        self.muffle += (cut - self.muffle) * (seconds * 9.0).min(1.0);
        for m in &mut self.muffled {
            m.tune(self.muffle, rate);
        }
        let dry = if h.under { 0.45 } else { 1.0 };

        // ---- The samples.
        let ease = 1.0 - (-1.0 / (0.12 * rate)).exp();
        for sample in out.iter_mut() {
            let mut both = [0.0f32; 2];
            for s in self
                .streams
                .iter_mut()
                .chain([&mut self.surf, &mut self.roar])
            {
                s.size += (s.to - s.size) * ease;
                if s.size > 1.0e-5 {
                    let n = self.dice.noise();
                    let x = 0.70 * s.bands[0].pass(n)
                        + 0.42 * s.bands[1].pass(n)
                        + 0.11 * s.bands[2].pass(n);
                    lay(&mut both, s.dull.pass(x) * s.size * s.blurs, s.side);
                }
            }
            for (own, to) in self.winds.iter_mut().zip(winds) {
                *own += (to - *own) * ease;
            }
            if self.winds[0] > 1.0e-5 {
                for (side, bands) in self.wind.iter_mut().enumerate() {
                    let n = self.dice.noise();
                    for ((band, size), sway) in bands.iter_mut().zip(self.winds).zip(sways[side]) {
                        both[side] += band.pass(n) * size * sway * 0.6;
                    }
                }
            }
            self.rains += (rains - self.rains) * ease;
            if self.rains > 1.0e-5 {
                for (side, bands) in self.rain.iter_mut().enumerate() {
                    let n = self.dice.noise();
                    both[side] += (0.5 * bands[0].pass(n) + 0.35 * bands[1].pass(n)) * self.rains;
                }
            }
            self.lavas += (lavas - self.lavas) * ease;
            if self.lavas > 1.0e-5 {
                let n = self.dice.noise();
                let x = 0.9 * self.lava[0].pass(n) + 0.2 * self.lava[1].pass(n);
                lay(
                    &mut both,
                    x * self.lavas,
                    h.lava.map_or(0.0, |l| l[1] as f32),
                );
            }
            for p in self.pings.iter_mut().filter(|p| p.size > 1.0e-5) {
                lay(&mut both, (p.turn * TAU).sin() * p.size, p.side);
                p.turn = (p.turn + p.step).fract();
                p.step *= p.rises;
                p.size *= p.fades;
            }
            for c in self.crushes.iter_mut().filter(|c| c.size > 1.0e-5) {
                if c.wait > 0 {
                    c.wait -= 1;
                    continue;
                }
                c.swell = (c.swell + c.swells).min(1.0);
                // A grain breaks, and is still again within a millisecond.
                c.grain *= 1.0 - 900.0 / rate;
                if self.dice.next() < 420.0 / rate {
                    c.grain = 0.4 + 2.2 * self.dice.next();
                }
                let rough = 1.0 - c.grains + c.grains * c.grain;
                let x = c.band.pass(self.dice.noise()) * c.size * c.swell * rough;
                lay(&mut both, x, c.side);
                if c.swell >= 1.0 {
                    c.size *= c.fades;
                }
            }
            for r in &mut self.rolls {
                r.at += 1;
                while r.next < r.pieces.len() && r.pieces[r.next].0 <= r.at {
                    r.size += r.pieces[r.next].1;
                    r.next += 1;
                }
                if r.size > 1.0e-5 {
                    let n = self.dice.noise();
                    let x = r.dull[0].pass(n);
                    let x = 2.2 * r.dull[1].pass(x) + 0.5 * x;
                    lay(&mut both, x * r.size, r.side * 0.6);
                    r.size *= 1.0 - 5.5 / rate;
                }
            }
            // The room gives back what it gets, crosswise.
            let room = &mut self.room;
            room.wet += (room.to - room.wet) * ease;
            if room.wet > 1.0e-4 {
                let come: [f32; 4] = std::array::from_fn(|k| {
                    let long = room.lines[k].len();
                    let back = (room.at[k] + long - room.long[k]) % long;
                    room.dull[k].pass(room.lines[k][back]) * room.keeps[k]
                });
                let half = 0.5 * (come[0] + come[1] + come[2] + come[3]);
                for k in 0..4 {
                    let at = room.at[k];
                    room.lines[k][at] = both[k % 2] * 0.5 + come[k] - half;
                    room.at[k] = (at + 1) % room.lines[k].len();
                }
                both[0] += (come[0] + come[2]) * room.wet;
                both[1] += (come[1] + come[3]) * room.wet;
            }
            for side in 0..2 {
                let x = self.muffled[side].pass(both[side]) * dry * thick;
                // Never over full: what is louder is pressed down softly.
                sample[side] = (x * 1.1).tanh();
            }
        }
        self.rolls.retain(|r| r.at < r.until);
        for p in &mut self.pings {
            if p.size <= 1.0e-5 {
                p.size = 0.0;
            }
        }
    }
}

/// Metres in radius of the greatest bubbles in water so deep.
fn great_bubble(deep: f64) -> f64 {
    (0.012 * deep).clamp(0.0022, 0.045)
}

fn tune_water(own: &mut Stream, w: &Water, pressure: f64, snowed: f64, rate: f32) {
    if w.watts <= 0.0 {
        return;
    }
    let low = bubble(great_bubble(w.deep), pressure, 1000.0) as f32;
    own.bands[0].tune(low, 0.6, rate);
    own.bands[1].tune(low * 3.4, 0.6, rate);
    own.bands[2].tune((low * 9.0).min(7000.0), 0.6, rate);
    own.dull.tune((reaches(w.far) * snowed) as f32, rate);
    // In a trickle one hears each bubble; in a torrent none.
    own.blurs = (0.13 * (w.watts as f32).max(1.0).ln() - 0.55).clamp(0.3, 1.0);
    own.side += (w.side as f32 - own.side) * 0.02;
}

/// Lays a sound between the two ears.
fn lay(both: &mut [f32; 2], x: f32, side: f32) {
    let side = side.clamp(-1.0, 1.0) * 0.75;
    both[0] += x * (0.5 * (1.0 - side)).sqrt();
    both[1] += x * (0.5 * (1.0 + side)).sqrt();
}

/// Samples as a sound file.
pub fn wav(samples: &[[f32; 2]], rate: u32) -> Vec<u8> {
    let bytes = samples.len() as u32 * 4;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * 4).to_le_bytes());
    out.extend(4u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for s in samples.iter().flatten() {
        out.extend(((s.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn play(heard: &Heard, seconds: usize) -> Vec<[f32; 2]> {
        let mut all = vec![[0.0; 2]; RATE as usize * seconds];
        Ensemble::new(RATE).fill(&mut all, heard);
        all
    }

    fn size(of: &[[f32; 2]]) -> f64 {
        let sum: f64 = of
            .iter()
            .map(|s| f64::from(s[0] * s[0] + s[1] * s[1]))
            .sum();
        (sum / of.len() as f64 / 2.0).sqrt()
    }

    /// How often it goes through nought, a second: how high it sounds.
    fn pitch(of: &[[f32; 2]]) -> f64 {
        let turns = of.windows(2).filter(|w| w[0][0] * w[1][0] < 0.0).count();
        turns as f64 / 2.0 / (of.len() as f64 / f64::from(RATE))
    }

    fn brook(far: f64, watts: f64, deep: f64) -> Heard {
        let mut h = Heard::default();
        h.waters[0] = Water {
            far,
            side: 0.0,
            watts,
            deep,
        };
        h
    }

    #[test]
    fn the_numbers_are_those_that_were_measured() {
        assert!((speed(20.0) - 343.0).abs() < 1.0);
        assert!((bubble(0.001, PRESSES, 1000.0) - 3283.0).abs() < 20.0);
        // A great waterfall from near by, and a brook at a few steps.
        let great = at_a_distance(of_falling(1.2e9), 50.0);
        let brook = at_a_distance(of_falling(2000.0), 5.0);
        assert!((85.0..95.0).contains(&great), "{great}");
        assert!((46.0..58.0).contains(&brook), "{brook}");
        // A large hall of rock.
        let hall = rings(8500.0, 2500.0, 10.0);
        assert!((3.0..9.0).contains(&hall), "{hall}");
        assert!(rings(60.0, 90.0, 10.0) < 2.0);
    }

    #[test]
    fn nothing_is_heard_where_nothing_happens_or_there_is_no_air() {
        assert_eq!(size(&play(&Heard::default(), 1)), 0.0);
        let mut h = brook(3.0, 1.0e5, 1.0);
        h.wind = 20.0;
        h.air.thick = 0.0;
        assert_eq!(size(&play(&h, 1)), 0.0);
    }

    #[test]
    fn nearer_and_greater_water_is_louder_and_far_and_deep_water_is_lower() {
        let near = play(&brook(4.0, 5000.0, 0.4), 3);
        let far = play(&brook(80.0, 5000.0, 0.4), 3);
        let great = play(&brook(4.0, 5.0e7, 6.0), 3);
        assert!(size(&near) > 2.0 * size(&far));
        assert!(size(&great) > 2.0 * size(&near));
        assert!(
            pitch(&great) < 0.5 * pitch(&near),
            "{} {}",
            pitch(&great),
            pitch(&near)
        );
    }

    #[test]
    fn wind_is_louder_and_higher_the_faster_and_leaves_help_it() {
        let blow = |wind, leaves| {
            play(
                &Heard {
                    wind,
                    leaves,
                    ..Default::default()
                },
                4,
            )
        };
        let (slow, fast) = (blow(4.0, 1.0), blow(15.0, 1.0));
        assert!(size(&fast) > 2.0 * size(&slow));
        assert!(pitch(&fast) > pitch(&slow));
        assert!(size(&blow(10.0, 1.0)) > 1.15 * size(&blow(10.0, 0.0)));
    }

    #[test]
    fn thunder_comes_after_the_light_and_far_thunder_is_long_and_low() {
        let hear = |far: f64| {
            let mut e = Ensemble::new(RATE);
            let clap = Clap {
                far,
                high: 2500.0,
                side: 0.0,
                strength: 1.0,
            };
            e.clap(clap, Air::default());
            let mut all = vec![[0.0; 2]; RATE as usize * 24];
            e.fill(&mut all, &Heard::default());
            let first = all.iter().position(|s| s[0].abs() > 1.0e-3).unwrap();
            (first as f64 / f64::from(RATE), all[first..].to_vec())
        };
        let (near, bang) = hear(400.0);
        let (far, roll) = hear(5000.0);
        assert!((0.8..2.0).contains(&near), "{near}");
        assert!((13.0..16.5).contains(&far), "{far}");
        assert!(size(&bang[..48_000]) > 2.0 * size(&roll[..48_000]));
        assert!(pitch(&bang[..48_000]) > pitch(&roll[..48_000]));
    }

    #[test]
    fn steps_sound_by_what_one_walks_on_and_are_soon_over() {
        let tread = |on: Tread, force: f64| {
            let mut e = Ensemble::new(RATE);
            let step = Step {
                on,
                force,
                side: 0.0,
            };
            e.step(step, Air::default());
            let mut all = vec![[0.0; 2]; RATE as usize];
            e.fill(&mut all, &Heard::default());
            all
        };
        let half = RATE as usize / 2;
        for on in [Tread::Stone, Tread::Snow, Tread::Water, Tread::Slime] {
            let all = tread(on, 1.0);
            let most = all.iter().map(|s| s[0].abs()).fold(0.0, f32::max);
            assert!((0.03..0.6).contains(&most), "{on:?}: {most}");
            assert!(size(&all[half..]) < 0.05 * size(&all[..half / 2]), "{on:?}");
        }
        let (stone, slime) = (tread(Tread::Stone, 1.0), tread(Tread::Slime, 1.0));
        assert!(pitch(&stone[..2400]) > pitch(&slime[..2400]));
        // On a small moon with air one would tread softly.
        assert!(size(&tread(Tread::Sand, 0.2)) < 0.7 * size(&tread(Tread::Sand, 1.0)));
    }

    #[test]
    fn a_hall_goes_on_ringing_and_does_not_run_away() {
        let mut e = Ensemble::new(RATE);
        let mut h = brook(3.0, 5000.0, 0.5);
        h.room = Some([6.0, 25.0]);
        let mut all = vec![[0.0; 2]; RATE as usize * 6];
        e.fill(&mut all, &h);
        let loud = size(&all[RATE as usize * 5..]);
        h.waters[0].watts = 0.0;
        e.fill(&mut all, &h);
        let second = |k: usize| size(&all[RATE as usize * k..RATE as usize * (k + 1)]);
        assert!(second(1) > 0.02 * loud && second(1) < loud);
        assert!(second(4) < 0.5 * second(1), "{} {}", second(1), second(4));
        assert!(loud < 0.7);
    }

    #[test]
    fn everything_at_once_stays_within_bounds_and_costs_little() {
        let mut h = brook(2.0, 1.0e7, 3.0);
        h.waters[1] = h.waters[0];
        h.waters[2] = h.waters[0];
        h.surf = Water {
            far: 20.0,
            side: 0.5,
            watts: 4.0e6,
            deep: 2.0,
        };
        h.every = 8.0;
        (h.wind, h.leaves, h.rain, h.drips) = (28.0, 1.0, 60.0, 3.0);
        h.lava = Some([5.0, -0.5, 6.0]);
        h.room = Some([4.0, 20.0]);
        let began = std::time::Instant::now();
        let all = play(&h, 10);
        let took = began.elapsed().as_secs_f64() / 10.0;
        println!("{:.1}% of one core, {:.2} loud", took * 100.0, size(&all));
        assert!(
            all.iter()
                .flatten()
                .all(|x| x.is_finite() && x.abs() <= 1.0)
        );
        assert!(took < 0.10, "{took}");
    }

    /// The same as files to listen to: `-- --ignored to_listen_to`.
    #[test]
    #[ignore = "writes files"]
    fn to_listen_to() {
        let out = std::env::var("TC_OUT").unwrap_or_else(|_| ".".into());
        let mut all: Vec<(&str, Heard)> = Vec::new();
        all.push(("brook", brook(4.0, 3000.0, 0.35)));
        all.push(("waterfall", brook(25.0, 2.0e7, 4.0)));
        let base = Heard::default();
        all.push((
            "wind-wood",
            Heard {
                wind: 9.0,
                leaves: 1.0,
                ..base
            },
        ));
        all.push(("wind-bare", Heard { wind: 16.0, ..base }));
        all.push((
            "rain-wood",
            Heard {
                wind: 3.0,
                leaves: 0.8,
                rain: 9.0,
                ..base
            },
        ));
        let shore = Water {
            far: 25.0,
            side: 0.2,
            watts: surf(1.2, 8.0, 9.0) * 60.0,
            deep: 1.2,
        };
        all.push((
            "surf",
            Heard {
                surf: shore,
                every: 8.0,
                wind: 4.0,
                ..base
            },
        ));
        all.push((
            "cave-drips",
            Heard {
                drips: 0.8,
                room: Some([5.5, 24.0]),
                ..base
            },
        ));
        let mut river = brook(18.0, 4.0e4, 1.0);
        (river.drips, river.room) = (0.5, Some([4.5, 18.0]));
        all.push(("cave-river", river));
        all.push((
            "lava",
            Heard {
                lava: Some([8.0, 0.0, 3.0]),
                ..base
            },
        ));
        all.push((
            "storm",
            Heard {
                wind: 13.0,
                leaves: 0.7,
                rain: 35.0,
                ..base
            },
        ));
        all.push((
            "volcano",
            Heard {
                roar: Some([6000.0, 0.3, of_eruption(9.0, 1.0)]),
                wind: 3.0,
                ..base
            },
        ));
        all.push(("steps", base));
        all.push((
            "steps-in-a-hall",
            Heard {
                room: Some([5.0, 22.0]),
                ..base
            },
        ));
        for (name, heard) in all {
            let mut e = Ensemble::new(RATE);
            let mut s = vec![[0.0; 2]; RATE as usize * 12];
            if name == "storm" {
                for (far, side) in [(1500.0, -0.5), (300.0, 0.6)] {
                    e.clap(
                        Clap {
                            far,
                            high: 2500.0,
                            side,
                            strength: 1.0,
                        },
                        heard.air,
                    );
                }
            }
            if name.starts_with("steps") {
                use Tread::{Earth, Growth, Ice, Sand, Slime, Snow, Stone, Water};
                let on = [Stone, Earth, Growth, Sand, Snow, Ice, Water, Slime];
                for (k, part) in s.chunks_mut(RATE as usize / 2).enumerate() {
                    let on = if heard.room.is_some() {
                        Stone
                    } else {
                        on[k / 3]
                    };
                    let side = if k % 2 == 0 { -0.2 } else { 0.2 };
                    e.step(
                        Step {
                            on,
                            force: 1.0,
                            side,
                        },
                        heard.air,
                    );
                    e.fill(part, &heard);
                }
            } else {
                e.fill(&mut s, &heard);
            }
            println!("{name}: {:.3} loud, {:.0} hertz", size(&s), pitch(&s));
            std::fs::write(format!("{out}/{name}.wav"), wav(&s, RATE)).unwrap();
        }
    }
}
