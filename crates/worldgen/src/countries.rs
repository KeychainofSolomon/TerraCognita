//! Countries under the ground: what a place in a cave is like, and so what is
//! there.
//!
//! The owner: "make it so fungi only grow where it makes sense for them to in
//! caves. it keeps the biomes feeling unique." So nothing here is laid down by
//! hand. A place is asked how warm it is, how wet, whether floods reach it,
//! what there is to eat, how sour the water; and its country is what follows.
//! See docs/research/cave-biomes.md.

use crate::caves::{Air, Cause, Cave, smooth};
use crate::noise::gradient;
use glam::DVec3;

/// What a cave has from the country over it: the year's mean in degrees, the
/// coldest of the year, how much it rains, and how the rock warms, in
/// degrees a metre.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Above {
    pub mean: f64,
    pub winter: f64,
    pub rain: f64,
    pub warms: f64,
    /// Metres over its foot that the high water of an ordinary year reaches.
    pub floods: f64,
    pub pull: f64,
}

/// What a place is like: each from 0 to 1, but for the warmth, in degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub warmth: f64,
    /// Whether anything here is wet, and whether there is something to eat.
    pub damp: f64,
    pub food: f64,
    /// Under the high water of every year: scoured, and left with silt.
    pub flooded: f64,
    /// Cold air has sunk in here in winter, and does not get out again.
    pub ice: f64,
    /// Sour water from below eats the rock, and feeds what lives on it.
    pub sour: f64,
    pub slime: f64,
    /// What was cut by hands.
    pub hewn: f64,
    /// Whether water drips through lime here, and leaves some of it.
    pub lime: bool,
    /// How much of the day falls on it, by a hole in the roof.
    pub lit: f64,
}

/// The countries, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Country {
    Ruins,
    /// Under a roof that has come down: day, and what grows by it.
    Skylight,
    IcePocket,
    FloodZone,
    Sour,
    Slime,
    HotRoom,
    LakeShore,
    FungusWood,
    Dripstone,
    Bare,
}

impl Country {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ruins => "Ruins of the builders",
            Self::Skylight => "Fallen roof",
            Self::IcePocket => "Ice pocket",
            Self::FloodZone => "Flood zone",
            Self::Sour => "Sour cave",
            Self::Slime => "Slime",
            Self::HotRoom => "Hot dry room",
            Self::LakeShore => "Lake shore",
            Self::FungusWood => "Fungus wood",
            Self::Dripstone => "Dripstone",
            Self::Bare => "Bare rock",
        }
    }
}

impl Place {
    /// How well fungi do here. They need damp and something to eat, neither
    /// frost nor heat; what floods scour, sour water eats, slime covers or
    /// was dressed smooth, they hardly take.
    pub fn fungi(&self) -> f64 {
        smooth(0.15, 0.55, self.damp)
            * smooth(0.15, 0.55, self.food)
            * smooth(1.0, 7.0, self.warmth)
            * (1.0 - smooth(29.0, 37.0, self.warmth))
            * (1.0 - self.ice)
            * (1.0 - 0.95 * self.flooded)
            * (1.0 - 0.95 * self.sour)
            * (1.0 - 0.75 * self.slime)
            * (1.0 - 0.80 * self.hewn)
            * (1.0 - self.lit)
    }

    /// The country it belongs to: what is most of its own first.
    pub fn country(&self) -> Country {
        match () {
            () if self.hewn > 0.5 => Country::Ruins,
            () if self.lit > 0.35 => Country::Skylight,
            () if self.ice > 0.5 => Country::IcePocket,
            () if self.flooded > 0.5 => Country::FloodZone,
            () if self.sour > 0.5 => Country::Sour,
            () if self.slime > 0.5 => Country::Slime,
            () if self.warmth > 37.0 && self.damp < 0.4 => Country::HotRoom,
            () if self.damp > 0.85 && self.fungi() > 0.5 => Country::LakeShore,
            () if self.fungi() > 0.3 => Country::FungusWood,
            () if self.lime && self.damp > 0.4 && self.warmth < 45.0 => Country::Dripstone,
            () => Country::Bare,
        }
    }
}

impl Cave {
    /// What a place in it is like. `air`: what `Cave::air` says of it.
    pub fn place(&self, p: DVec3, air: &Air) -> Place {
        let above = &self.above;
        let deep = (-p.z).max(0.0);
        let rock = above.mean + above.warms * deep;
        let water = above.mean + above.pull * deep / 4186.0;
        let warmth = rock + (water - rock) * self.washed(air.flow);
        let wide = |size: f64, salt: u64| gradient(p / size, self.seed ^ salt).value;
        let great = self.deep;
        // How high over its foot, for what the water does.
        let over = p.z - self.foot();
        let flooded = if great {
            1.0 - smooth(above.floods, above.floods + 1.5, over)
        } else {
            0.0
        };
        let shore = if great {
            1.0 - smooth(above.floods + 8.0, above.floods + 26.0, over)
        } else {
            0.0
        };
        let runs = f64::from(u8::from(air.flow > 0.0));
        // Lime lets drops through everywhere; under dry country little comes.
        let seeps = match self.cause {
            Cause::Water => 0.45 + 0.5 * above.rain,
            Cause::Below => 0.25 + 0.5 * above.rain,
            Cause::Veins => 0.45,
            Cause::Lava => 0.35,
            Cause::Frost => 0.10,
        };
        let damp = (seeps + 0.35 * wide(38.0, 0xda) + 0.45 * runs + 0.6 * shore)
            * (1.0 - 0.85 * smooth(34.0, 46.0, warmth) * (1.0 - runs));
        let damp = damp.clamp(0.0, 1.0);
        // All that lives in the dark lives on what is brought in: by water,
        // by what goes in and out near the mouth, by roots over a thin roof.
        // (And by its own light, the deeper the more: `Cave::wonder`.)
        let mouth = 1.0 - smooth(60.0, 260.0, air.way);
        let food = (0.55 * runs
            + 0.6 * shore
            + 0.75 * mouth
            + 0.45 * self.wonder(p)
            // (Rain washes some through the cracks.)
            + 0.15
            + 0.30 * above.rain
            + 0.25 * wide(55.0, 0xf0))
        .clamp(0.0, 1.0);
        // Cold air is heavy. Where a cave goes down from its mouth it runs in
        // in winter and lies there all summer long.
        let ice = if self.cause == Cause::Frost {
            1.0
        } else {
            (1.0 - smooth(-7.0, 0.0, above.winter))
                * (1.0 - smooth(6.0, 11.0, above.mean))
                * smooth(6.0, 16.0, deep)
                * (1.0 - smooth(70.0, 110.0, deep))
                * (1.0 - smooth(110.0, 170.0, air.way))
        };
        let sour = if self.cause == Cause::Below && great {
            smooth(0.05, 0.22, wide(70.0, 0x50))
                * (1.0 - smooth(90.0, 170.0, over))
                * smooth(12.0, 20.0, warmth)
                * (1.0 - smooth(44.0, 52.0, warmth))
                * (1.0 - flooded)
        } else {
            0.0
        };
        let hewn = f64::from(u8::from(air.hewn));
        let slime = smooth(0.14, 0.26, wide(48.0, 0x51))
            * smooth(0.45, 0.70, damp)
            * smooth(6.0, 12.0, warmth)
            * (1.0 - smooth(32.0, 38.0, warmth))
            * smooth(40.0, 75.0, air.way)
            * (1.0 - flooded)
            * (1.0 - ice)
            * (1.0 - sour)
            * (1.0 - hewn);
        Place {
            warmth: warmth + (-2.0 - warmth) * ice,
            damp,
            food,
            flooded,
            ice,
            sour,
            slime,
            hewn,
            lime: self.cause == Cause::Water,
            lit: self
                .halls
                .iter()
                .filter(|h| h.shape.open && p.z < h.at.z + h.high)
                .map(|h| 1.0 - smooth(0.35, 0.95, (p - h.at).with_z(0.0).length() / h.half))
                .fold(0.0, f64::max),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fungi_keep_to_where_they_can_live() {
        let good = Place {
            warmth: 16.0,
            damp: 0.9,
            food: 0.8,
            ..Place::default()
        };
        assert!(good.fungi() > 0.9);
        for bad in [
            Place {
                warmth: 45.0,
                ..good
            },
            Place {
                warmth: -2.0,
                ice: 1.0,
                ..good
            },
            Place { damp: 0.05, ..good },
            Place { food: 0.0, ..good },
            Place {
                flooded: 1.0,
                ..good
            },
            Place { sour: 1.0, ..good },
        ] {
            assert!(bad.fungi() < 0.1, "{bad:?}");
        }
    }
}
