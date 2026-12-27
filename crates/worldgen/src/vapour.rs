//! Water in the air: how much of it a warm and a cold air hold, and what
//! falls out as fine drops when two airs meet. Mist over a lake, steam, breath
//! in the cold and wet rock are all the same thing, seen at other places.
//! It is all by formula, and nothing here is kept from one moment to the next.

/// Air as it is somewhere: how warm, in degrees, and which share it has of the
/// water it could hold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    pub warm: f32,
    pub damp: f32,
}

/// How many grams of water a cubic metre holds at most, by Magnus' formula.
pub fn holds(warm: f32) -> f32 {
    let press = 611.2 * (17.62 * warm / (243.12 + warm)).exp();
    2.1667 * press / (273.15 + warm)
}

impl Air {
    pub const fn new(warm: f32, damp: f32) -> Self {
        Self { warm, damp }
    }

    /// Grams of water to a cubic metre.
    pub fn water(self) -> f32 {
        self.damp * holds(self.warm)
    }

    /// How cold a thing has to be for this air to leave its water on it.
    pub fn dew(self) -> f32 {
        let press = self.damp * (17.62 * self.warm / (243.12 + self.warm)).exp();
        let l = press.max(1e-6).ln();
        243.12 * l / (17.62 - l)
    }

    /// Grams of drops to a cubic metre once `share` of this air is mixed with
    /// the rest of another. A line between two airs can pass over what air
    /// holds, for that bends upward: so two clear airs make a cloud.
    pub fn drops(self, other: Air, share: f32) -> f32 {
        let mix = |a: f32, b: f32| a * share + b * (1.0 - share);
        let water = mix(self.water(), other.water());
        (water - holds(mix(self.warm, other.warm))).max(0.0)
    }

    /// The most that comes of such a mixing, whatever the shares.
    pub fn cloud(self, other: Air) -> f32 {
        (1..32)
            .map(|k| self.drops(other, k as f32 / 32.0))
            .fold(0.0, f32::max)
    }
}

/// How often an animal breathes in a second, and how many cubic metres each
/// time, by its weight in kilograms: small ones pant and large ones sigh.
pub fn breath(mass: f32) -> (f32, f32) {
    (0.89 * mass.powf(-0.26), 7.7e-6 * mass.powf(1.04))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn air_holds_what_it_is_known_to_hold() {
        // Out of tables: grams to a cubic metre at 0, 20 and 30 degrees.
        for (warm, grams) in [(0.0, 4.85), (20.0, 17.3), (30.0, 30.4)] {
            assert!((holds(warm) - grams).abs() < 0.02 * grams, "{warm}");
        }
        let room = Air::new(20.0, 0.5);
        assert!((room.dew() - 9.3).abs() < 0.2, "{}", room.dew());
        assert!((Air::new(12.0, 1.0).dew() - 12.0).abs() < 0.01);
    }

    #[test]
    fn breath_shows_in_the_cold_and_not_in_the_warm() {
        let out = Air::new(34.0, 0.97);
        assert!(out.cloud(Air::new(-2.0, 0.95)) > 3.0);
        assert_eq!(out.cloud(Air::new(30.0, 0.40)), 0.0);
        // And it thins out to nothing where the air can still take some.
        assert_eq!(out.drops(Air::new(9.0, 0.80), 0.005), 0.0);
        // Neither air was a cloud before.
        assert_eq!(out.drops(Air::new(-2.0, 0.95), 0.0), 0.0);
    }

    #[test]
    fn a_man_breathes_as_a_man_does() {
        let (often, much) = breath(70.0);
        assert!((0.2..0.35).contains(&often) && (5e-4..8e-4).contains(&much));
    }
}
