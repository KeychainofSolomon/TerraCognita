//! Fire that burns.
//!
//! Two things sound in it. Flames swell the air that they burn in, unevenly, and
//! that is the roar: deep, and the louder the more heat there is. And what burns
//! bursts: water boils in a stalk or under bark until it splits, and each is one
//! short dry knock. Grass is thin and dry and bursts small, fast and high; wood
//! seldom, harder and lower. That is the crackle.
//!
//! Measured in fires of the land: one along the ground is heard from the deepest
//! sounds up to 15 kilohertz, one in the crowns hardly over 400 hertz (Zhang and
//! others, 2019); the knocks of burning plants lie for the greater part between 6
//! and 15 kilohertz, by kind and by how wet they are.

use super::{Band, Dice, Dull, Wander, at_a_distance, lay, loud, reaches};

/// A fire, as it is heard from one place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blaze {
    /// Metres to the nearest of it, and from -1, left, to 1, right.
    pub far: f64,
    pub side: f64,
    /// Watts of heat of as much of it as would sound like all of it, were it all
    /// as near as the nearest. Nought: no fire.
    pub watts: f64,
    /// From 0, all from one side, to 1, all about.
    pub wide: f64,
    /// How much of what burns is wood and not grass, and how much of the heat is
    /// of flames in the crowns, both from 0 to 1.
    pub wood: f64,
    pub crowns: f64,
}

/// Watts of heat from each metre of a fire's front, by how long its flames are
/// (Byram, 1959).
pub fn of_flames(long: f64) -> f64 {
    259.0e3 * long.max(0.0).powf(2.17)
}

/// Watts of sound of so many watts of heat. That it goes with the heat is known; how
/// much of it was not found measured for fires of the land, and is set so that a camp
/// fire is as loud at three steps as people who talk.
pub fn of_burning(watts: f64) -> f64 {
    1.0e-9 * watts.max(0.0)
}

/// Knocks a second that are heard one by one, by the heat and by what burns.
pub fn knocks(watts: f64, wood: f64) -> f64 {
    ((34.0 - 20.0 * wood) * (watts.max(0.0) * 1.0e-6).sqrt()).min(240.0)
}

/// One that bursts.
#[derive(Clone, Copy, Default)]
struct Knock {
    band: Band,
    size: f32,
    fades: f32,
    side: f32,
}

const KNOCKS: usize = 24;

#[derive(Clone, Copy, Default)]
pub(super) struct Hearth {
    size: f32,
    to: f32,
    side: f32,
    wide: f32,
    /// The roar in three bands, for each ear; and how the flames flap.
    roar: [[Band; 3]; 2],
    parts: [f32; 3],
    flaps: [Wander; 2],
    swells: Wander,
    now: [f32; 2],
    /// What the air lets through.
    dull: [Dull; 2],
    knocks: [Knock; KNOCKS],
    last: usize,
    due: f32,
    often: f32,
    wood: f32,
    dry: f32,
}

impl Hearth {
    /// `snowed`: what snow leaves of it. `seconds`: until it is asked again.
    pub fn tune(&mut self, b: &Blaze, snowed: f32, seconds: f32, rate: f32, dice: &mut Dice) {
        if b.watts <= 0.0 {
            (self.to, self.often) = (0.0, 0.0);
            return;
        }
        self.to = loud(at_a_distance(of_burning(b.watts), b.far)) * snowed;
        self.side += (b.side as f32 - self.side) * 0.05;
        self.wide += (b.wide.clamp(0.0, 1.0) as f32 - self.wide) * 0.05;
        let crowns = b.crowns.clamp(0.0, 1.0) as f32;
        // (The greater the fire, the deeper; in the crowns hardly anything high.)
        self.parts = [0.40 + 0.12 * crowns, 0.25, 0.13 * (1.0 - 0.9 * crowns)];
        for bands in &mut self.roar {
            for (band, hertz) in bands.iter_mut().zip([58.0, 190.0, 620.0]) {
                band.tune(hertz * (1.0 - 0.3 * crowns), 0.55 + 0.35 * crowns, rate);
            }
        }
        for dull in &mut self.dull {
            dull.tune(reaches(b.far) as f32, rate);
        }
        // Flames flap some times a second, the larger the slower (Cetegen and Ahmed,
        // 1993), and the wind makes the whole of it come and go.
        let slow = 0.10 + 0.22 * crowns;
        let swells = 0.72 + 0.56 * self.swells.step(seconds, 1.7, dice);
        for (now, flaps) in self.now.iter_mut().zip(&mut self.flaps) {
            *now = swells * (0.62 + 0.76 * flaps.step(seconds, slow, dice));
        }
        self.wood = b.wood.clamp(0.0, 1.0) as f32;
        // From afar single knocks are lost in the roar, and their height in the air.
        self.dry = (1.0 - 0.85 * crowns) * (30.0 / (30.0 + b.far as f32)).sqrt();
        self.often = knocks(b.watts, b.wood) as f32;
    }

    pub fn sounds(&self) -> bool {
        self.size > 1.0e-5 || self.to > 0.0
    }

    fn burst(&mut self, rate: f32, dice: &mut Dice) {
        // Now and then one of wood is a real bang.
        let bang = dice.next() < 0.07 * self.wood;
        let hertz = if bang {
            700.0 + 1500.0 * dice.next()
        } else {
            let (low, high) = (3400.0 - 1500.0 * self.wood, 11_500.0 - 4000.0 * self.wood);
            low * (high / low).powf(dice.next())
        };
        let lasts = if bang {
            0.007 + 0.006 * dice.next()
        } else {
            0.0007 + (0.0012 + 0.0022 * self.wood) * dice.next()
        };
        // Most are faint and a few are sharp.
        let size = 0.18 + 3.4 * dice.next().powi(6) + if bang { 1.6 } else { 0.0 };
        self.last = (self.last + 1) % KNOCKS;
        let spread = 0.25 + 0.75 * self.wide;
        let knock = &mut self.knocks[self.last];
        *knock = Knock {
            size: size * self.dry * (1.0 + 0.5 * self.wood),
            fades: (-1.0 / (lasts * rate)).exp(),
            side: (self.side + spread * dice.noise()).clamp(-0.95, 0.95),
            band: Band::default(),
        };
        knock.band.tune(hertz, 0.6, rate);
    }

    /// One sample for each ear.
    pub fn pass(&mut self, both: &mut [f32; 2], ease: f32, rate: f32, dice: &mut Dice) {
        self.size += (self.to - self.size) * ease;
        if self.size < 1.0e-5 {
            return;
        }
        // ---- The roar: one noise in the middle of it, and one that differs.
        let mut roar = [0.0f32; 2];
        for ((x, bands), now) in roar.iter_mut().zip(&mut self.roar).zip(self.now) {
            let n = dice.noise();
            for (band, part) in bands.iter_mut().zip(self.parts) {
                *x += band.pass(n) * part;
            }
            *x *= now;
        }
        let near = (1.0 - self.wide * self.wide * 0.5).sqrt();
        let mut own = [0.0f32; 2];
        lay(&mut own, roar[0] * near, self.side);
        let apart = roar[1] * self.wide * 0.707;
        (own[0], own[1]) = (own[0] + apart, own[1] - apart);
        // ---- The crackle: at no even beat, but by chance.
        self.due -= self.often / rate;
        if self.due <= 0.0 {
            self.burst(rate, dice);
            // (Exponential: what falls by chance comes in flurries.)
            self.due = (-(dice.next().max(1.0e-4)).ln()).min(5.0);
        }
        for k in &mut self.knocks {
            if k.size > 1.0e-3 {
                let x = k.band.pass(dice.noise()) * k.size;
                k.size *= k.fades;
                lay(&mut own, x, k.side);
            }
        }
        for ((out, x), dull) in both.iter_mut().zip(own).zip(&mut self.dull) {
            *out += dull.pass(x) * self.size;
        }
    }
}
