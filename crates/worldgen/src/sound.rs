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

pub mod birds;
pub mod blaze;
pub mod meadow;

use std::f32::consts::TAU;

pub use birds::{Call, Caller};
pub use blaze::Blaze;
pub use meadow::Sward;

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

/// Decibels that are lost at so many hertz where something stands between, by
/// how many metres longer the way round it is than the straight one (Maekawa,
/// 1968). A deep sound bends round a hill that stops a high one.
pub fn behind(longer: f64, hertz: f64, warmth: f64) -> f64 {
    if longer <= 0.0 {
        return 0.0;
    }
    let turns = 2.0 * longer * hertz / speed(warmth);
    (10.0 * (3.0 + 20.0 * turns).log10()).min(26.0)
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
    /// Metres that it falls at one go, if it falls: that too makes them great.
    pub tall: f64,
    /// Metres from side to side, as one stands before it: what is wide comes
    /// from all about.
    pub wide: f64,
    /// Metres that the way to the ear is longer than the straight one, which
    /// something stands in.
    pub longer: f64,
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

/// How somebody small sings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Song {
    /// Three or four scrapes and a rest: a cricket.
    #[default]
    Chirps,
    /// On and on for many breaths: a tree cricket.
    Trills,
    /// The dry rattle of a cicada in the heat of the day.
    Buzzes,
}

/// Somebody small that sings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Singer {
    /// Which one: nought is nobody.
    pub id: u32,
    pub sings: Song,
    pub hertz: f64,
    pub far: f64,
    pub side: f64,
}

/// How many birds are heard at once.
pub const CALLERS: usize = 6;

/// All that reaches a pair of ears.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heard {
    pub air: Air,
    /// Metres a second at the ears.
    pub wind: f64,
    /// How much stands about that has leaves, from 0 to 1.
    pub leaves: f64,
    /// And the grass that the wind goes through.
    pub grass: Sward,
    /// Millimetres an hour, of rain and not of snow.
    pub rain: f64,
    /// How much of the ground snow covers: it swallows sound.
    pub snow: f64,
    pub waters: [Water; 4],
    /// The surf, and the seconds from one wave to the next.
    pub surf: Water,
    pub every: f64,
    /// The fire that burns near by.
    pub blaze: Blaze,
    /// Lava: metres off, side, and how many metres a second it goes.
    pub lava: Option<[f64; 3]>,
    /// A volcano: metres off, side, and how loud a kilometre from it.
    pub roar: Option<[f64; 3]>,
    /// The nearest of those that sing in the grass and the trees.
    pub singers: [Singer; 8],
    /// The loudest of the birds that call at their nests.
    pub callers: [Caller; CALLERS],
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
    /// Samples until it begins, and how far it has swelled.
    wait: u32,
    swell: f32,
}

const PINGS: usize = 160;

/// A burst of noise that swells and dies: ground that gives under a foot.
#[derive(Clone, Copy, Default)]
struct Crush {
    band: Band,
    /// Nothing sharp comes out of what is soft.
    dull: Dull,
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

const CRUSHES: usize = 12;

/// A place on a roof that drips.
#[derive(Clone, Copy, Default)]
struct Drip {
    radius: f32,
    every: f32,
    side: f32,
    size: f32,
    left: u32,
    due: f32,
}

const DRIPS: usize = 5;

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

/// A roar in three bands.
#[derive(Clone, Copy, Default)]
struct Stream {
    bands: [Band; 3],
    /// The same again of another noise, for what differs between the ears.
    others: [Band; 3],
    parts: [f32; 3],
    /// From 0, all from one point, to 1.
    spread: f32,
    dull: Dull,
    wide: Dull,
    size: f32,
    to: f32,
    side: f32,
}

impl Stream {
    fn tune(&mut self, k: usize, hertz: f32, rate: f32) {
        self.bands[k].tune(hertz, 0.6, rate);
        self.others[k].tune(hertz, 0.6, rate);
    }
}

/// Samples a second in a board.
const BOARD_RATE: f32 = 24_000.0;

/// The boards that running water is laid from: a stream, a river, a fall.
///
/// Nobody recorded them. Each was reckoned beforehand out of plain noise,
/// bent some hundred times until thousands of numbers about it came out as
/// they do in real water: how each pitch flickers, what sounds together, and
/// what follows what (`docs/research/sound.md`). One simple formula for each
/// moment was tried twice, and both times heard to be false.
fn boards() -> &'static [Vec<f32>; 3] {
    static BOARDS: std::sync::OnceLock<[Vec<f32>; 3]> = std::sync::OnceLock::new();
    BOARDS.get_or_init(|| {
        [
            &include_bytes!("boards/stream.pcm")[..],
            &include_bytes!("boards/river.pcm")[..],
            &include_bytes!("boards/fall.pcm")[..],
        ]
        .map(|bytes| {
            bytes
                .chunks_exact(2)
                .map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 3276.8)
                .collect()
        })
    })
}

/// A piece of a board that is being played.
#[derive(Clone, Copy, Default)]
struct Piece {
    /// Where in the board, and how much of it goes by in a sample.
    at: f32,
    goes: f32,
    size: f32,
    /// Samples since it began, and that it lasts, with both its slopes.
    age: f32,
    long: f32,
}

/// Lays pieces of a board one over the end of the other, never the same twice
/// running: so that it goes on without end and nobody hears it come round.
#[derive(Clone, Copy, Default)]
struct Shuffle {
    pieces: [Piece; 2],
    last: [f32; 4],
}

impl Shuffle {
    /// Seconds in which one piece gives way to the next.
    const SLOPE: f32 = 0.12;

    fn next(&mut self, board: &[f32], high: f32, rate: f32, dice: &mut Dice) -> f32 {
        let slope = Self::SLOPE * rate;
        let mut sum = 0.0;
        for k in 0..2 {
            // The other one begins as this one starts to go.
            let other = self.pieces[1 - k];
            if self.pieces[k].age >= self.pieces[k].long
                && (other.long == 0.0 || other.age >= other.long - slope)
                && (k == 0 || other.long > 0.0)
            {
                self.pieces[k] = self.pick(board, high, rate, dice);
            }
            let p = &mut self.pieces[k];
            if p.age < p.long {
                let fades = (p.age.min(p.long - p.age) / slope).min(1.0);
                // (As loud together while they cross as each is alone.)
                let fades = (fades * std::f32::consts::FRAC_PI_2).sin();
                sum += read(board, p.at) * p.size * fades;
                p.at += p.goes;
                p.age += 1.0;
            }
        }
        sum
    }

    fn pick(&mut self, board: &[f32], high: f32, rate: f32, dice: &mut Dice) -> Piece {
        let goes = BOARD_RATE / rate * high * (0.95 + 0.10 * dice.next());
        let long = (0.45 + 0.75 * dice.next()) * rate;
        let room = (board.len() as f32 - long * goes - 8.0).max(1.0);
        let mut at = dice.next() * room;
        for _ in 0..12 {
            // Not what was heard just now.
            if self.last.iter().all(|l| (l - at).abs() > 0.5 * BOARD_RATE) {
                break;
            }
            at = dice.next() * room;
        }
        self.last.rotate_right(1);
        self.last[0] = at;
        Piece {
            at: at + 2.0,
            goes,
            size: 0.92 + 0.16 * dice.next(),
            age: 0.0,
            long,
        }
    }
}

/// A board between its samples (Catmull and Rom).
fn read(board: &[f32], at: f32) -> f32 {
    let k = at as usize;
    let Some(&[a, b, c, d]) = board.get(k.saturating_sub(1)..k + 3) else {
        return 0.0;
    };
    let t = at - k as f32;
    b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
}

/// Running water, as it is heard from one place.
#[derive(Clone, Copy, Default)]
struct Flow {
    size: f32,
    to: f32,
    side: f32,
    spread: f32,
    /// How many times as high as in the boards all of it lies.
    high: f32,
    /// How much there is in it of a stream, a river and a fall.
    parts: [f32; 3],
    wants: [f32; 3],
    /// From the middle, and what differs between the ears.
    shuffles: [[Shuffle; 3]; 2],
    /// What the way to the ear takes: of the deep, of the rest, and all that
    /// is higher than it carries.
    deep: [Dull; 2],
    dull: [Dull; 2],
    takes: [f32; 2],
}

impl Flow {
    fn tune(&mut self, w: &Water, air: Air, snowed: f64, rate: f32) {
        if w.watts <= 0.0 {
            return;
        }
        // From a brook to a river by the power it spends, and to a fall by
        // how high it falls.
        let torrent = ((w.watts.max(1.0).log10() - 3.8) / 2.4).clamp(0.0, 1.0) as f32;
        let fall = (w.tall / (w.tall + 10.0)) as f32;
        let runs = 1.0 - fall;
        self.wants = [(1.0 - torrent) * runs, torrent * runs, fall].map(f32::sqrt);
        // Bubbles ring lower where less air presses on them, and higher falls
        // beat greater ones into the water.
        let tall = (50.0 / w.tall.max(1.0)).powf(0.25).clamp(0.75, 1.8) as f32;
        self.high = air.thick.max(0.02).sqrt() as f32 * (1.0 + (tall - 1.0) * fall);
        let carries = (reaches(w.far) * snowed) as f32;
        for ear in 0..2 {
            self.deep[ear].tune(500.0, rate);
            self.dull[ear].tune(carries, rate);
        }
        self.takes = [150.0, 1800.0].map(|hertz| {
            let lost = behind(w.longer, hertz, air.warmth) * 0.62;
            10.0f32.powf(-lost as f32 / 20.0)
        });
        let fills = 2.0 / std::f64::consts::PI * (0.5 * w.wide / w.far.max(1.0)).atan();
        self.spread += ((fills * 0.75).sin() as f32 - self.spread) * 0.02;
        self.side += (w.side as f32 - self.side) * 0.02;
    }

    fn sound(&mut self, both: &mut [f32; 2], rate: f32, dice: &mut Dice) {
        for (part, wants) in self.parts.iter_mut().zip(self.wants) {
            *part += (wants - *part) * 0.0002;
        }
        let near = (1.0 - self.spread * self.spread).sqrt();
        let x = self.pass(0, rate, dice) * self.size * near;
        lay(both, x, self.side);
        if self.spread > 0.02 {
            let x = self.pass(1, rate, dice) * self.size * self.spread * 0.707;
            both[0] += x;
            both[1] -= x;
        }
    }

    fn pass(&mut self, which: usize, rate: f32, dice: &mut Dice) -> f32 {
        let mut x = 0.0;
        for (k, board) in boards().iter().enumerate() {
            if self.parts[k] > 0.01 {
                x += self.parts[k] * self.shuffles[which][k].next(board, self.high, rate, dice);
            }
        }
        let x = self.dull[which].pass(x);
        let deep = self.deep[which].pass(x);
        deep * self.takes[0] + (x - deep) * self.takes[1]
    }
}

/// Chirps a second of a cricket, by how warm it is (Dolbear, 1897). Under ten
/// degrees it is too stiff to sing at all.
pub fn chirps(warmth: f64) -> f64 {
    if warmth < 10.0 {
        return 0.0;
    }
    (7.2 * warmth.min(36.0) - 32.0) / 60.0
}

/// Somebody small that sings, and has a voice as it was the last moment.
#[derive(Clone, Copy, Default)]
struct Throat {
    of: u32,
    turn: f32,
    /// Seconds into its verse, how long this one is, and until it goes on.
    at: f32,
    verse: f32,
    rests: f32,
    size: f32,
    to: f32,
    side: f32,
    hums: Band,
}

impl Throat {
    /// How loud it is to be, from where it sits.
    fn hears(&mut self, s: &Singer, sings: f64, h: &Heard) {
        self.side += (s.side as f32 - self.side) * 0.05;
        // It falls silent when somebody comes near, and in the cold.
        if s.far < 3.5 || (sings <= 0.0 && s.sings != Song::Buzzes) || h.under {
            return;
        }
        let from = if s.sings == Song::Buzzes { 68.0 } else { 60.0 };
        let lost = (3.0 * (s.hertz / reaches(s.far)).powi(2)).min(40.0);
        self.to = loud(from - 20.0 * s.far.log10() - lost);
    }

    /// One sample. `quick`: how many times as fast as at twenty degrees.
    fn sing(&mut self, s: &Singer, quick: f32, rate: f32, dice: &mut Dice) -> f32 {
        self.size += (self.to - self.size) * (4.0 / rate);
        if self.size < 1.0e-5 {
            return 0.0;
        }
        self.at += 1.0 / rate;
        let hertz = s.hertz as f32 * (0.90 + 0.10 * quick);
        // How a scrape of its wings swells and dies: a sine, and still for a
        // while before the next.
        let scrape = |every: f32, part: f32, at: f32| {
            let t = (at / every).fract() / part;
            if t < 1.0 {
                (std::f32::consts::PI * t).sin().powi(2)
            } else {
                0.0
            }
        };
        let swells = match s.sings {
            Song::Chirps => {
                // (Each keeps a beat of its own.)
                let own = 0.86 + 0.28 * ((s.id.wrapping_mul(2_654_435_761) >> 20) as f32 / 4096.0);
                let every = own / quick / 1.87;
                if self.at > self.verse {
                    self.at = 0.0;
                    // Now and then it stops to listen.
                    let rests = if dice.next() < 0.03 { 5.0 } else { 0.0 };
                    self.verse = every * (0.95 + 0.10 * dice.next()) + rests * dice.next();
                    self.rests = 0.85 + 0.15 * dice.next();
                }
                let one = 0.036 / quick;
                let many = 3.0 + (s.id % 2) as f32;
                if self.at < one * many {
                    // (The first scrape is the softest.)
                    let grows = 0.6 + 0.4 * (self.at / one / 1.5).min(1.0);
                    scrape(one, 0.62, self.at) * grows * self.rests
                } else {
                    0.0
                }
            }
            Song::Trills => {
                if self.at > self.verse + self.rests {
                    self.at = 0.0;
                    self.verse = 4.0 + 14.0 * dice.next();
                    self.rests = 1.0 + 5.0 * dice.next();
                }
                let ends = (self.at.min(self.verse - self.at) / 0.5).clamp(0.0, 1.0);
                0.4 * scrape(1.0 / (38.0 * quick), 0.7, self.at) * ends
            }
            Song::Buzzes => {
                if self.at > self.verse + self.rests {
                    self.at = 0.0;
                    self.verse = 6.0 + 10.0 * dice.next();
                    self.rests = 3.0 + 14.0 * dice.next();
                    self.hums.tune(hertz, 3.5, rate);
                }
                let t = (self.at / self.verse).min(1.0);
                // It winds itself up, holds, and lets go.
                let ends = (t / 0.35).min(1.0).powi(2) * ((1.0 - t) / 0.15).min(1.0);
                scrape(1.0 / 190.0, 0.8, self.at) * ends * (0.8 + 0.2 * (self.at * 40.0).sin())
            }
        };
        if swells < 1.0e-4 && s.sings != Song::Buzzes {
            return 0.0;
        }
        let x = if s.sings == Song::Buzzes {
            self.hums.pass(dice.noise()) * 0.8
        } else {
            // (Each scrape sinks a little as the wing slows.)
            self.turn = (self.turn + hertz * (0.985 + 0.03 * swells) / rate).fract();
            let a = self.turn * TAU;
            a.sin() + 0.06 * (2.0 * a).sin()
        };
        x * swells * self.size
    }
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
    streams: [Flow; 4],
    surf: Flow,
    throats: [Throat; 8],
    birds: [birds::Syrinx; CALLERS],
    meadow: meadow::Meadow,
    hearth: blaze::Hearth,
    roar: Stream,
    /// Where in a wave the surf is, and how great this wave is.
    wave: f32,
    great: f32,
    wind: [[Band; 3]; 2],
    winds: [f32; 3],
    sways: [[Wander; 3]; 2],
    gusts: Wander,
    howl: [Band; 2],
    howls: f32,
    hum: [Band; 2],
    hums: f32,
    rain: [[Band; 2]; 2],
    rains: f32,
    rains_due: f32,
    drips: [Drip; DRIPS],
    lava: [Band; 2],
    lavas: f32,
    lava_due: f32,
    thick: [Dull; 2],
    thicker: [Dull; 2],
    cracks_due: f32,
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
            surf: Flow::default(),
            throats: Default::default(),
            birds: Default::default(),
            meadow: Default::default(),
            hearth: Default::default(),
            roar: Stream {
                ..Stream::default()
            },
            wave: 0.0,
            great: 0.7,
            wind: Default::default(),
            winds: [0.0; 3],
            sways: Default::default(),
            gusts: Wander::default(),
            howl: Default::default(),
            howls: 0.0,
            hum: Default::default(),
            hums: 0.0,
            rain: Default::default(),
            rains: 0.0,
            rains_due: 0.0,
            drips: std::array::from_fn(|k| Drip {
                due: 0.05 + 0.23 * k as f32,
                ..Drip::default()
            }),
            lava: Default::default(),
            lavas: 0.0,
            lava_due: 1.0,
            thick: Default::default(),
            thicker: Default::default(),
            cracks_due: 0.5,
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
            // (Wading, measured: a swash of a third of a second.)
            Tread::Water => (640.0, 0.45, 0.150, 53.0, 88.0, 38.0, 0.2),
            Tread::Slime => (360.0, 1.1, 0.070, 49.0, 66.0, 46.0, 0.4),
        };
        let harder = 12.0 * step.force.max(0.05).log10();
        for (part, wait) in [(1.0, 0.0), (0.55, 0.115 / step.force.max(0.4))] {
            let size = loud(gives + harder) * part as f32 * (0.75 + 0.5 * self.dice.next());
            let mut band = Band::default();
            let own = hertz * (0.88 + 0.24 * self.dice.next());
            band.tune(own, sharp, self.rate);
            self.trod = (self.trod + 1) % CRUSHES;
            let mut dull = Dull::default();
            let soft = matches!(step.on, Tread::Water | Tread::Slime | Tread::Earth);
            dull.tune(if soft { 1.8 * hertz } else { 9000.0 }, self.rate);
            self.crushes[self.trod] = Crush {
                band,
                dull,
                size,
                swell: 0.0,
                swells: 1.0 / (if step.on == Tread::Water { 0.06 } else { 0.004 } * self.rate),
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
                let size = 0.45 * loud(gives - 4.0) * self.dice.next().powi(2);
                self.ping(tone, size, 6.0 / tone, 4.0, step.side as f32);
                self.pings[self.last].wait = (0.25 * self.dice.next() * self.rate) as u32;
            }
        }
    }

    /// A short dry noise.
    fn tick(&mut self, hertz: f32, size: f32, lasts: f32, side: f32) {
        let mut band = Band::default();
        band.tune(hertz, 0.4, self.rate);
        self.trod = (self.trod + 1) % CRUSHES;
        self.crushes[self.trod] = Crush {
            band,
            dull: Dull { s: 0.0, k: 1.0 },
            size,
            swell: 0.0,
            swells: 1.0 / (0.0006 * self.rate),
            fades: (-1.0 / (lasts * self.rate)).exp(),
            grains: 0.0,
            grain: 0.0,
            wait: 0,
            side,
        };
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
            wait: 0,
            swell: 0.0,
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
            own.tune(w, h.air, snowed, rate);
            own.to = if w.watts > 0.0 {
                loud(at_a_distance(of_falling(w.watts), w.far))
            } else {
                0.0
            };
        }
        // ---- The surf: a wave rises, falls over, and runs out hissing.
        self.surf.tune(&h.surf, h.air, snowed, rate);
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
            for (k, hertz) in [38.0, 110.0, 420.0].into_iter().enumerate() {
                self.roar.tune(k, hertz, rate);
            }
            self.roar.parts = [0.70, 0.42, 0.11];
            self.roar.spread = 0.3;
            self.roar.dull.tune((reaches(far) * snowed) as f32, rate);
            self.roar.wide.tune((reaches(far) * snowed) as f32, rate);
            self.roar.side = side as f32 * 0.7;
            let throbs = 0.55 + 0.8 * self.throbs.step(seconds, 0.9, &mut self.dice);
            self.roar.to = loud(level - 20.0 * (far.max(100.0) / 1000.0).log10()) * throbs;
        }

        // ---- The wind: what it blusters at the ear, and what it sings in
        // whatever is thin.
        // It comes in gusts, and with each the whole of it goes up, in loudness
        // and in height.
        let gust = 0.48 + 1.08 * f64::from(self.gusts.step(seconds, 2.6, &mut self.dice));
        let v = h.wind.max(0.0) * gust;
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
            gale * (0.05 + 1.08 * leaves),
            gale * (0.04 + 0.46 * leaves),
        ];
        // Where it is bare it howls: past edges of rock and stems as thick as
        // a pencil, one note that wanders, some hundred hertz wide. (Desert
        // wind, measured: 340 to 560 hertz.)
        // (Grass lies over the edges that it would howl past.)
        let clad = leaves.max(0.8 * h.grass.much.clamp(0.0, 1.0) as f32);
        let bare = (1.0 - 0.8 * clad) * ((v as f32 - 3.0) / 7.0).clamp(0.0, 1.0);
        let howls = gale * bare * 0.62;
        for (side, band) in self.howl.iter_mut().enumerate() {
            let bent = 0.86 + 0.09 * sways[side][1] + 0.12 * sways[0][0];
            band.tune((sings(v, 0.0048) as f32 * bent).max(120.0), 5.5, rate);
        }

        // ---- And in grass, each ear its own gust.
        self.meadow
            .tune(&h.grass, hushed * (0.25 + 0.75 * snowed as f32), rate);

        // ---- Fire.
        self.hearth
            .tune(&h.blaze, hushed, seconds, rate, &mut self.dice);

        // ---- Rain: a hiss from afar, and drops near by.
        let rains = if h.rain > 0.02 {
            loud(of_rain(h.rain) + 5.0 * h.leaves)
        } else {
            0.0
        };
        for side in 0..2 {
            self.rain[side][0].tune(520.0, 0.4, rate);
            self.rain[side][1].tune(4200.0, 0.4, rate);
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
                    self.ping(tone as f32, 0.5 * size, 0.0015, 3.0, side);
                } else {
                    let tone = 1200.0 + 5200.0 * self.dice.next();
                    self.ping(tone, size, 0.0011, -160.0, side);
                }
            }
        }

        // ---- Drops from a roof into a pool. Each place that drips has a note
        // of its own, by how large its drops grow, and an even beat. (A cave,
        // measured: 1055 hertz, again and again, every 0.85 seconds.)
        if h.drips > 0.0 {
            for k in 0..DRIPS {
                let mut spot = self.drips[k];
                spot.due -= seconds * h.drips as f32 / DRIPS as f32;
                if spot.due <= 0.0 {
                    if spot.left == 0 {
                        spot = Drip {
                            radius: 0.0011 * 3.0f32.powf(self.dice.next()),
                            every: 0.5 * 4.0f32.powf(self.dice.next()),
                            side: self.dice.noise(),
                            size: loud(34.0 + 15.0 * f64::from(self.dice.next())),
                            left: 20 + (self.dice.next() * 60.0) as u32,
                            due: 0.0,
                        };
                    }
                    spot.left -= 1;
                    spot.due += spot.every * (0.97 + 0.06 * self.dice.next());
                    let tone = bubble(f64::from(spot.radius), pressure, 1000.0) as f32;
                    let size = spot.size * (0.7 + 0.5 * self.dice.next());
                    self.ping(tone, size, 0.022, 0.6, spot.side);
                    let hertz = 3400.0 + 2600.0 * self.dice.next();
                    self.tick(hertz, size * 0.22, 0.004, spot.side);
                }
                self.drips[k] = spot;
            }
        }

        // ---- Whoever sings. Each keeps its own voice, wherever in the list
        // it comes.
        let sings = chirps(h.air.warmth);
        let quick = (sings / 1.87) as f32;
        let mut singers = h.singers;
        for t in &mut self.throats {
            t.to = 0.0;
            if let Some(s) = singers.iter_mut().find(|s| s.id != 0 && s.id == t.of) {
                t.hears(s, sings, h);
                s.id = 0;
            }
        }
        for s in singers.iter().filter(|s| s.id != 0) {
            if let Some(t) = self
                .throats
                .iter_mut()
                .find(|t| t.to == 0.0 && t.size < 1.0e-4)
            {
                *t = Throat {
                    of: s.id,
                    // (Each begins somewhere in its song.)
                    at: 0.7 * self.dice.next(),
                    verse: 0.6,
                    side: s.side as f32,
                    ..Throat::default()
                };
                t.hears(s, sings, h);
            }
        }
        let known = self
            .throats
            .map(|t| h.singers.iter().find(|s| s.id == t.of).copied());

        // ---- Birds at their nests, each with a time of its own as well.
        let mut callers = h.callers;
        for b in &mut self.birds {
            b.to = 0.0;
            if let Some(c) = (callers.iter_mut()).find(|c| c.id != 0 && c.id == b.of) {
                b.hears(c, h.air, hushed, rate);
                c.id = 0;
            }
        }
        for c in callers.iter().filter(|c| c.id != 0) {
            if let Some(b) = (self.birds.iter_mut()).find(|b| b.to == 0.0 && b.size < 1.0e-4) {
                *b = birds::Syrinx::new(c, &mut self.dice);
                b.hears(c, h.air, hushed, rate);
            }
        }
        for b in &mut self.birds {
            if h.under {
                b.to = 0.0;
            }
            b.block(seconds, rate, &mut self.dice);
        }

        // ---- Lava: it grumbles, and lets go of great bubbles.
        let lavas = h.lava.map_or(0.0, |[far, _, fast]| {
            loud(74.0 + 8.0 * fast.max(0.05).log10() - 20.0 * (far.max(4.0) / 4.0).log10())
        });
        // (It hardly swells and sinks over seconds, but shudders many times
        // in one: Kilauea, measured.)
        let lavas = lavas * (0.75 + 0.5 * self.grumbles.step(seconds, 0.7, &mut self.dice));
        for (side, band) in self.lava.iter_mut().enumerate() {
            band.tune([62.0, 66.0][side], 0.55, rate);
            self.thick[side].tune(190.0, rate);
            self.thicker[side].tune(260.0, rate);
        }
        // Its skin turns to glass where it cools, and cracks.
        if let Some([far, side, fast]) = h.lava.filter(|l| l[0] < 40.0) {
            self.cracks_due -= seconds * (2.5 + 2.0 * fast.min(3.0) as f32);
            if self.cracks_due <= 0.0 {
                self.cracks_due += 0.1 + 1.8 * self.dice.next();
                let near = (4.0 / far.max(4.0)) as f32;
                let size = loud(50.0) * near.sqrt() * (0.2 + 1.3 * self.dice.next().powi(2));
                let hertz = 1800.0 + 4200.0 * self.dice.next();
                let side = side as f32 + 0.5 * self.dice.noise();
                self.tick(hertz, size, 0.002, side);
            }
        }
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
        let mut hums = 0.0;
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
                // Uneven rock and the air take high sounds first: some 25
                // decibels in a second at four thousand hertz, however often
                // it goes round in that second.
                let hertz = 4000.0 / (10.0f32.powf(2.5 * one) - 1.0).sqrt();
                self.room.dull[k].tune(hertz.clamp(600.0, 16_000.0), rate);
            }
            self.room.to = 0.42 * (rings as f32 / 1.6).min(1.0);
            // A cave that draws breath hums, as a bottle does that one blows
            // over: the lower the wider it is.
            if h.wind > 0.03 {
                hums = loud(47.0 + 20.0 * h.wind.log10().min(1.2));
                for (band, off) in self.hum.iter_mut().zip([1.0, 1.06]) {
                    let own = (speed(warm) / (4.0 * wide.max(1.0))).clamp(30.0, 85.0);
                    band.tune(own as f32 * off, 1.6, rate);
                }
            }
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
        let grassy = self.meadow.sounds();
        let burns = self.hearth.sounds();
        for sample in out.iter_mut() {
            let mut both = [0.0f32; 2];
            for f in self.streams.iter_mut().chain([&mut self.surf]) {
                f.size += (f.to - f.size) * ease;
                if f.size > 1.0e-5 {
                    f.sound(&mut both, rate, &mut self.dice);
                }
            }
            let s = &mut self.roar;
            s.size += (s.to - s.size) * ease;
            if s.size > 1.0e-5 {
                let mut heard = [0.0f32; 2];
                for (x, bands) in heard.iter_mut().zip([&mut s.bands, &mut s.others]) {
                    let n = self.dice.noise();
                    for (band, part) in bands.iter_mut().zip(s.parts) {
                        *x += band.pass(n) * part;
                    }
                }
                let near = (1.0 - s.spread * s.spread).sqrt();
                lay(&mut both, s.dull.pass(heard[0]) * s.size * near, s.side);
                let x = s.wide.pass(heard[1]) * s.size * s.spread * 0.707;
                both[0] += x;
                both[1] -= x;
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
            if grassy {
                self.meadow.pass(&mut both, ease, rate, &mut self.dice);
            }
            if burns {
                self.hearth.pass(&mut both, ease, rate, &mut self.dice);
            }
            self.howls += (howls - self.howls) * ease;
            if self.howls > 1.0e-5 {
                for (side, band) in self.howl.iter_mut().enumerate() {
                    let x = band.pass(self.dice.noise()) * self.howls;
                    both[side] += 0.8 * x;
                    both[1 - side] += 0.35 * x;
                }
            }
            self.hums += (hums - self.hums) * ease;
            if self.hums > 1.0e-5 {
                let n = self.dice.noise();
                for (side, band) in self.hum.iter_mut().enumerate() {
                    both[side] += band.pass(n) * self.hums;
                }
            }
            self.rains += (rains - self.rains) * ease;
            if self.rains > 1.0e-5 {
                for (side, bands) in self.rain.iter_mut().enumerate() {
                    let n = self.dice.noise();
                    both[side] += (0.42 * bands[0].pass(n) + 0.09 * bands[1].pass(n)) * self.rains;
                }
            }
            self.lavas += (lavas - self.lavas) * ease;
            if self.lavas > 1.0e-5 {
                // Thick stuff swallows what is high.
                let side = h.lava.map_or(0.0, |l| l[1] as f32);
                let same = self.dice.noise();
                for ear in 0..2 {
                    let n = 0.86 * same + 0.5 * self.dice.noise();
                    let x = self.thick[ear].pass(self.lava[ear].pass(n));
                    let x = 1.35 * self.thicker[ear].pass(x);
                    let part = 1.0 + [-0.45, 0.45][ear] * side.clamp(-1.0, 1.0);
                    both[ear] += 1.15 * x * self.lavas * part;
                }
            }
            for (t, s) in self.throats.iter_mut().zip(&known) {
                let s = s.unwrap_or_default();
                if t.size > 1.0e-5 || t.to > 0.0 {
                    let x = t.sing(&s, quick.max(0.2), rate, &mut self.dice);
                    lay(&mut both, x, t.side);
                }
            }
            for b in &mut self.birds {
                b.size += (b.to - b.size) * ease;
                if b.busy() {
                    let x = b.sing(rate, &mut self.dice);
                    lay(&mut both, x, b.side);
                }
            }
            for p in self.pings.iter_mut().filter(|p| p.size > 1.0e-5) {
                if p.wait > 0 {
                    p.wait -= 1;
                    continue;
                }
                // (It does not begin at once, or it would click.)
                p.swell = (p.swell + 2.0 * p.step).min(1.0);
                lay(&mut both, (p.turn * TAU).sin() * p.size * p.swell, p.side);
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
                let x = c.band.pass(self.dice.noise());
                let x = c.dull.pass(x) * c.size * c.swell * rough;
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
            wide: 0.5 * far,
            ..Water::default()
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
    fn nearer_and_greater_water_is_louder() {
        let near = play(&brook(4.0, 5000.0, 0.4), 3);
        let far = play(&brook(80.0, 5000.0, 0.4), 3);
        let great = play(&brook(4.0, 5.0e7, 6.0), 3);
        assert!(size(&near) > 2.0 * size(&far));
        assert!(size(&great) > 2.0 * size(&near));
    }

    #[test]
    fn crickets_go_by_the_warmth_and_hush_when_one_comes_near() {
        // Dolbear: some 112 in a minute at twenty degrees.
        assert!((chirps(20.0) * 60.0 - 112.0).abs() < 3.0);
        assert_eq!(chirps(5.0), 0.0);
        let hear = |warmth: f64, far: f64| {
            let mut h = Heard::default();
            h.air.warmth = warmth;
            h.singers[0] = Singer {
                id: 7,
                sings: Song::Chirps,
                hertz: 4500.0,
                far,
                side: 0.0,
            };
            play(&h, 8)
        };
        let warm = hear(20.0, 8.0);
        assert!(size(&warm) > 1.0e-3 && size(&warm) > 1.5 * size(&hear(20.0, 40.0)));
        assert_eq!(size(&hear(20.0, 2.0)), 0.0);
        assert_eq!(size(&hear(4.0, 8.0)), 0.0);
        // As many chirps as the law says.
        let count = |all: &[[f32; 2]]| {
            let mut loud = false;
            let mut still = 0;
            let mut many = 0;
            for s in all {
                if s[0].abs() > 0.003 {
                    if !loud {
                        many += 1;
                    }
                    (loud, still) = (true, 0);
                } else {
                    still += 1;
                    if still > 4800 {
                        loud = false;
                    }
                }
            }
            many
        };
        let many = count(&warm);
        assert!((9..=17).contains(&many), "{many}");
        assert!(count(&hear(30.0, 8.0)) > many);
    }

    #[test]
    fn a_hill_between_takes_the_high_sounds_and_leaves_the_low_ones() {
        assert_eq!(behind(0.0, 500.0, 15.0), 0.0);
        assert!(behind(2.0, 4000.0, 15.0) > behind(2.0, 80.0, 15.0) + 8.0);
        let open = brook(100.0, 5.0e6, 1.0);
        let mut hidden = open;
        hidden.waters[0].longer = 0.3;
        let (open, hidden) = (play(&open, 3), play(&hidden, 3));
        assert!(size(&hidden) < 0.75 * size(&open));
        assert!(pitch(&hidden) < pitch(&open));
    }

    #[test]
    fn a_high_fall_is_deeper_and_wide_water_comes_from_all_about() {
        let mut fall = brook(30.0, 1.0e6, 0.4);
        let low = play(&fall, 3);
        fall.waters[0].tall = 60.0;
        assert!(pitch(&play(&fall, 3)) < 0.6 * pitch(&low));
        // How alike the two ears are.
        let alike = |wide: f64| {
            let mut h = brook(10.0, 1.0e6, 2.0);
            h.waters[0].wide = wide;
            let all = play(&h, 3);
            let sum =
                |f: &dyn Fn(&[f32; 2]) -> f32| all.iter().map(|s| f64::from(f(s))).sum::<f64>();
            sum(&|s| s[0] * s[1]) / (sum(&|s| s[0] * s[0]) * sum(&|s| s[1] * s[1])).sqrt()
        };
        assert!(alike(0.0) > 0.95);
        assert!(alike(200.0) < 0.6, "{}", alike(200.0));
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
            assert!(size(&all[half..]) < 0.15 * size(&all[..half / 2]), "{on:?}");
        }
        let (stone, slime) = (tread(Tread::Stone, 1.0), tread(Tread::Slime, 1.0));
        assert!(pitch(&stone[..2400]) > pitch(&slime[..2400]));
        // On a small moon with air one would tread softly.
        assert!(size(&tread(Tread::Sand, 0.2)) < 0.7 * size(&tread(Tread::Sand, 1.0)));
    }

    #[test]
    fn whatever_stops_falls_silent_and_stays_so() {
        let mut h = brook(2.0, 3000.0, 0.4);
        h.waters[1] = Water {
            watts: 1.0e7,
            far: 20.0,
            tall: 30.0,
            ..h.waters[0]
        };
        h.surf = h.waters[1];
        h.every = 8.0;
        h.roar = Some([3000.0, 0.0, 100.0]);
        h.lava = Some([5.0, 0.0, 2.0]);
        (h.wind, h.rain, h.drips) = (18.0, 30.0, 3.0);
        let mut e = Ensemble::new(RATE);
        let mut all = vec![[0.0; 2]; RATE as usize * 4];
        e.fill(&mut all, &h);
        assert!(size(&all) > 0.05);
        // For a minute after.
        let nothing = Heard::default();
        for k in 0..15 {
            e.fill(&mut all, &nothing);
            assert!(k == 0 || size(&all) < 1.0e-4, "{k}: {}", size(&all));
        }
        // And back again as it was, not louder.
        e.fill(&mut all, &h);
        assert!(all.iter().all(|s| s[0].abs() <= 1.0) && size(&all) < 0.9);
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
            wide: 40.0,
            ..Water::default()
        };
        h.every = 8.0;
        (h.wind, h.leaves, h.rain, h.drips) = (28.0, 1.0, 60.0, 3.0);
        h.lava = Some([5.0, -0.5, 6.0]);
        h.room = Some([4.0, 20.0]);
        h.grass = Sward {
            much: 1.0,
            tall: 1.0,
            blows: [25.0; 2],
        };
        for (k, c) in h.callers.iter_mut().enumerate() {
            *c = Caller {
                id: 1 + k as u32,
                calls: Call::ALL[k % Call::ALL.len()],
                far: 5.0,
                eager: 1.0,
                ..Caller::default()
            };
        }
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

    /// A meadow is louder the harder it blows, the more grass and the taller it is,
    /// and on the side where the gust is; it hisses higher than leaves do.
    #[test]
    fn grass_answers_the_gust() {
        let field = |much: f64, tall: f64, blows: [f64; 2]| {
            let grass = Sward { much, tall, blows };
            play(
                &Heard {
                    grass,
                    ..Heard::default()
                },
                6,
            )
        };
        let of = |v: f64| size(&field(1.0, 0.6, [v; 2]));
        println!(
            "grass at 2, 5 and 10 m/s: {:.4} {:.4} {:.4}",
            of(2.0),
            of(5.0),
            of(10.0)
        );
        assert!(of(5.0) > 1.6 * of(2.0) && of(10.0) > 1.4 * of(5.0));
        assert!(size(&field(0.2, 0.6, [5.0; 2])) < 0.7 * of(5.0));
        assert!(size(&field(1.0, 0.1, [5.0; 2])) < 0.85 * of(5.0));
        assert_eq!(size(&field(0.0, 0.6, [9.0; 2])), 0.0);
        let ear = |all: &[[f32; 2]], k: usize| {
            (all.iter().map(|s| f64::from(s[k] * s[k])).sum::<f64>() / all.len() as f64).sqrt()
        };
        let left = field(1.0, 0.6, [8.0, 3.0]);
        assert!(ear(&left, 0) > 1.5 * ear(&left, 1));
        let leaves = play(
            &Heard {
                wind: 5.0,
                leaves: 1.0,
                ..Heard::default()
            },
            6,
        );
        let (grass, leaves) = (pitch(&field(1.0, 0.6, [5.0; 2])), pitch(&leaves));
        println!("grass {grass:.0} hertz, leaves {leaves:.0}");
        assert!(grass > 1.3 * leaves);
    }

    /// The gust that is heard is the one that bends what is seen.
    #[test]
    fn the_gust_heard_is_the_gust_seen() {
        use glam::{DVec3, Vec3};
        let up = DVec3::new(0.3, 0.8, 0.5).normalize();
        let along = up.cross(DVec3::X).normalize();
        let (mut both, mut heard, mut seen) = (0.0, [0.0; 2], [0.0; 2]);
        let many = 400;
        for n in 0..many {
            let foot = up * 6.4e6 + along * f64::from(n) * 1.7;
            let t = 31.0 + 0.37 * f64::from(n);
            let a = meadow::gust(foot, along, t);
            // How far the drawing code leans something there, in a gale.
            let bent = crate::trunks::sway(
                foot,
                up.as_vec3(),
                Vec3::new(0.5, 1.0, 0.0),
                1.0,
                0.0,
                along.as_vec3() * 20.0,
                false,
                t as f32,
            );
            let b = f64::from(bent.dot(along.as_vec3()));
            both += a * b;
            for (sums, v) in [(&mut heard, a), (&mut seen, b)] {
                sums[0] += v;
                sums[1] += v * v;
            }
        }
        let n = f64::from(many);
        let spread = |s: [f64; 2]| (s[1] / n - (s[0] / n).powi(2)).sqrt();
        let alike = (both / n - heard[0] * seen[0] / n / n) / (spread(heard) * spread(seen));
        println!("alike by {alike:.3}");
        assert!(alike > 0.93);
    }

    fn calling(calls: Call, far: f64, eager: f64) -> Heard {
        let mut h = Heard::default();
        h.callers[0] = Caller {
            id: 7,
            calls,
            far,
            side: 0.0,
            longer: 0.0,
            eager,
        };
        h
    }

    /// Birds call now and then and more in alarm, fainter from afar and from behind
    /// a hill; the small ones high and the great one low.
    #[test]
    fn birds_call_at_their_nests() {
        let share = |all: &[[f32; 2]]| {
            let parts = all.chunks(RATE as usize / 20);
            let many = parts.len();
            parts.filter(|p| size(p) > 1.0e-4).count() as f64 / many as f64
        };
        let mut high = Vec::new();
        for call in Call::ALL {
            let calm = play(&calling(call, 12.0, 0.2), 60);
            let alarm = play(&calling(call, 12.0, 1.0), 60);
            let hertz = pitch(&alarm);
            println!(
                "{call:?}: heard {:.0} parts of 100, in alarm {:.0}; {hertz:.0} hertz, {:.3} loud",
                100.0 * share(&calm),
                100.0 * share(&alarm),
                size(&alarm)
            );
            assert!(
                alarm
                    .iter()
                    .flatten()
                    .all(|x| x.is_finite() && x.abs() <= 1.0)
            );
            assert!(share(&alarm) > 0.05 && share(&alarm) > 1.5 * share(&calm));
            assert!(size(&play(&calling(call, 200.0, 1.0), 30)) < 0.6 * size(&alarm));
            high.push((call, hertz));
        }
        let of = |c: Call| high.iter().find(|h| h.0 == c).expect("a call").1;
        assert!(of(Call::Kestrel) > of(Call::Eagle) && of(Call::Eagle) > of(Call::Goose));
        assert!(of(Call::Roc) < 0.6 * of(Call::Goose));
        let mut hidden = calling(Call::Gull, 40.0, 1.0);
        let open = size(&play(&hidden, 30));
        hidden.callers[0].longer = 5.0;
        assert!(size(&play(&hidden, 30)) < 0.8 * open);
        // Under water none is heard.
        let mut under = calling(Call::Gull, 12.0, 1.0);
        under.under = true;
        assert!(size(&play(&under, 20)) < 1.0e-4);
    }

    /// A fire is louder the nearer and the greater it is; grass knocks faster than
    /// wood; one in the crowns is a deep roar; and where none burns none is heard.
    #[test]
    fn fire_roars_and_crackles() {
        let fire = |far: f64, watts: f64, wood: f64, crowns: f64| Heard {
            blaze: Blaze {
                far,
                side: 0.0,
                watts,
                wide: 0.3,
                wood,
                crowns,
            },
            ..Heard::default()
        };
        let plays = |h: &Heard| play(h, 300);
        let (near, off) = (
            plays(&fire(5.0, 2.0e7, 0.0, 0.0)),
            plays(&fire(80.0, 2.0e7, 0.0, 0.0)),
        );
        let small = plays(&fire(5.0, 2.5e5, 0.0, 0.0));
        let crowns = plays(&fire(40.0, 1.2e10, 1.0, 1.0));
        println!(
            "near {:.4} at {:.0} hertz, far {:.4} at {:.0}, small {:.4}, in the crowns {:.4} at \
             {:.0}",
            size(&near),
            pitch(&near),
            size(&off),
            pitch(&off),
            size(&small),
            size(&crowns),
            pitch(&crowns)
        );
        assert!(size(&near) > 1.5 * size(&off) && size(&near) > 1.5 * size(&small));
        assert!(pitch(&crowns) < pitch(&near) && pitch(&off) < pitch(&near));
        assert!(size(&plays(&Heard::default())) < 1.0e-4);
        assert!(blaze::knocks(2.0e7, 0.0) > 2.0 * blaze::knocks(2.0e7, 1.0));
        // A camp fire at three steps is as loud as people who talk.
        let level = at_a_distance(blaze::of_burning(2.5e5), 3.0);
        assert!((55.0..72.0).contains(&level), "{level}");
    }

    /// The same as files to listen to: `-- --ignored to_listen_to`.
    #[test]
    #[ignore = "writes files"]
    fn to_listen_to() {
        let out = std::env::var("TC_OUT").unwrap_or_else(|_| ".".into());
        let mut all: Vec<(&str, Heard)> = Vec::new();
        all.push(("brook", brook(4.0, 3000.0, 0.35)));
        all.push(("great-river", brook(30.0, 3.0e6, 3.5)));
        let mut great = brook(60.0, 1.0e9, 3.0);
        (great.waters[0].tall, great.waters[0].wide) = (50.0, 200.0);
        all.push(("waterfall", great));
        let mut hidden = great;
        hidden.waters[0].longer = 6.0;
        all.push(("waterfall-behind-a-hill", hidden));
        let base = Heard::default();
        let mut night = Heard {
            wind: 1.5,
            leaves: 0.7,
            ..base
        };
        for k in 0..8 {
            night.singers[k] = Singer {
                id: 100 + k as u32,
                sings: if k % 4 == 3 {
                    Song::Trills
                } else {
                    Song::Chirps
                },
                hertz: if k % 4 == 3 {
                    2900.0
                } else {
                    4100.0 + 130.0 * k as f64
                },
                far: 5.0 + 5.0 * k as f64,
                side: (k as f64 * 2.4).sin(),
            };
        }
        all.push(("night-in-a-wood", night));
        let mut noon = night;
        noon.air.warmth = 29.0;
        for s in &mut noon.singers {
            (s.sings, s.hertz) = (Song::Buzzes, 5200.0 + 9.0 * f64::from(s.id));
        }
        all.push(("noon-in-a-wood", noon));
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
            wide: 60.0,
            ..Water::default()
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
        let field = |v: f64, tall: f64| Heard {
            wind: v,
            grass: Sward {
                much: 1.0,
                tall,
                blows: [v; 2],
            },
            ..base
        };
        all.push(("wind-in-tall-grass", field(6.0, 0.9)));
        all.push(("wind-in-short-grass", field(6.0, 0.15)));
        all.push(("a-gust-over-a-meadow", field(4.0, 0.6)));
        for (name, call, far) in [
            ("gulls", Call::Gull, 35.0),
            ("eagle", Call::Eagle, 60.0),
            ("kestrel", Call::Kestrel, 30.0),
            ("geese", Call::Goose, 25.0),
            ("mallards", Call::Mallard, 15.0),
            ("roc", Call::Roc, 120.0),
        ] {
            let mut h = field(2.5, 0.3);
            let many = if matches!(call, Call::Gull | Call::Goose) {
                5
            } else {
                1
            };
            for k in 0..many {
                h.callers[k] = Caller {
                    id: 50 + k as u32,
                    calls: call,
                    far: far * (1.0 + 0.4 * k as f64),
                    side: 0.7 * (2.4 * k as f64).sin(),
                    longer: 0.0,
                    eager: 0.85,
                };
            }
            all.push((name, h));
        }
        let fire = |far: f64, watts: f64, wood: f64, crowns: f64, wide: f64| Heard {
            wind: 2.5,
            blaze: Blaze {
                far,
                side: 0.2,
                watts,
                wide,
                wood,
                crowns,
            },
            ..base
        };
        all.push(("camp-fire", fire(3.0, 2.5e5, 1.0, 0.0, 0.1)));
        all.push(("grass-fire", fire(8.0, 2.0e7, 0.0, 0.0, 0.7)));
        all.push(("wood-fire", fire(12.0, 1.2e8, 1.0, 0.1, 0.7)));
        all.push(("crown-fire", fire(60.0, 1.2e10, 1.0, 1.0, 0.8)));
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
            } else if name.starts_with("a-gust") {
                // One comes from the left, and goes over.
                for (k, part) in s.chunks_mut(RATE as usize / 20).enumerate() {
                    let t = k as f64 / 20.0;
                    let rush = |late: f64| 2.0 + 8.0 * (-((t - 5.0 - late) / 1.6).powi(2)).exp();
                    let mut now = heard;
                    now.grass.blows = [rush(0.0), rush(1.2)];
                    e.fill(part, &now);
                }
            } else {
                e.fill(&mut s, &heard);
            }
            println!("{name}: {:.3} loud, {:.0} hertz", size(&s), pitch(&s));
            std::fs::write(format!("{out}/{name}.wav"), wav(&s, RATE)).unwrap();
        }
    }
}
