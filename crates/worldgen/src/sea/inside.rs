//! The inside of a body, as the four elements. See `docs/sea-ladder.md`,
//! section 3.
//!
//! The framework is taken as it stands: a body is earth, water, fire and
//! wind, within as without. No organ is kept or drawn. A body has **four
//! numbers, one for each element**, from 0 to 1, inherited, sliding by
//! small steps, each costing upkeep. An organ is what a high number means.
//!
//! - **Earth** bears: skin, flesh, sinew, bone. How tough the hide and how
//!   much of the body is hard; what holds it up and keeps its water in.
//! - **Water** holds together and flows: blood and all the body's fluids.
//!   How far the inside may lie from the outside and still be fed.
//! - **Fire** warms and ripens: digestion, the body's warmth. How much it
//!   draws from what it eats, and how fast it lives.
//! - **Wind** moves and swells: breath, and the winds through the limbs.
//!   Breath taken in, and force of movement.
//!
//! "Founded on the earth, held together by the water element, maintained
//! by the fire element, and spread about by the wind element": none runs
//! far ahead of those it rests on. That is [`Inside::worth`].

/// How far one element may run ahead of those it rests on and still be
/// worth what it is.
const AHEAD: f32 = 0.15;
/// The most a number changes from a kind to its variant.
const STEP: f32 = 0.03;

/// The four numbers of a body's inside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inside {
    pub earth: f32,
    pub water: f32,
    pub fire: f32,
    pub wind: f32,
}

/// The lesser of two, without a corner: small steps find every corner and
/// stop there.
fn under(x: f32, cap: f32) -> f32 {
    0.5 * (x + cap - ((x - cap) * (x - cap) + 0.0025).sqrt())
}

impl Inside {
    /// Cells together: a film of skin, and next to nothing of the rest.
    pub const FIRST: Inside = Inside {
        earth: 0.10,
        water: 0.02,
        fire: 0.02,
        wind: 0.02,
    };

    /// A child's: each number a little off its parent's. `most` is how
    /// far the build of the body lets each go: a skin without hard stuff
    /// is only so much earth, and cells that each digest for themselves
    /// only so much fire.
    pub fn slide(&self, roll: &mut dyn FnMut() -> f32, most: &Inside) -> Inside {
        let mut by = |v: f32, most: f32| (v + (roll() - 0.5) * 2.0 * STEP).clamp(0.0, most);
        Inside {
            earth: by(self.earth, most.earth),
            water: by(self.water, most.water),
            fire: by(self.fire, most.fire),
            wind: by(self.wind, most.wind),
        }
    }

    /// What each element is worth in this body: its own number, as far as
    /// those it rests on carry it. Earth is the ground of the others;
    /// water needs earth to hold it; wind needs earth to pull against and
    /// water to feed it; fire burns what wind brings and water carries.
    pub fn worth(&self) -> Inside {
        let earth = self.earth;
        let water = under(self.water, earth + AHEAD).max(0.0);
        let wind = under(self.wind, earth.min(water) + AHEAD).max(0.0);
        let fire = under(self.fire, wind.min(water) + AHEAD).max(0.0);
        Inside {
            earth,
            water,
            fire,
            wind,
        }
    }

    /// What the inside costs to keep. Earth is dearest: it is laid down
    /// and carried.
    pub fn cost(&self) -> f32 {
        0.11 * self.earth * self.earth
            + 0.05 * self.water * self.water
            + 0.07 * self.fire * self.fire
            + 0.06 * self.wind * self.wind
    }

    /// How far two insides are apart, in steps a child could take.
    pub fn apart(&self, o: &Inside) -> f32 {
        ((self.earth - o.earth).abs()
            + (self.water - o.water).abs()
            + (self.fire - o.fire).abs()
            + (self.wind - o.wind).abs())
            / STEP
    }

    /// The grade of the body, in words: what its inside amounts to. The
    /// record of life shows these grades; here they are read off, not set.
    pub fn name(&self) -> &'static str {
        let w = self.worth();
        let least = w.water.min(w.fire).min(w.wind);
        if least > 0.55 {
            "a heart, a gut and breath of its own"
        } else if least > 0.3 {
            "blood, a gut, muscle"
        } else if w.fire > 0.2 {
            "a hollow that digests"
        } else if w.water.max(w.wind) > 0.14 {
            "cells that have begun to differ"
        } else {
            "cells together"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_element_runs_ahead_of_those_it_rests_on() {
        // Wind with nothing under it is worth little.
        let windy = Inside {
            wind: 0.9,
            ..Inside::FIRST
        };
        assert!(windy.worth().wind < 0.3);
        // With earth and water under it, it is worth nearly all of itself.
        let sound = Inside {
            earth: 0.8,
            water: 0.8,
            fire: 0.5,
            wind: 0.9,
        };
        assert!(sound.worth().wind > 0.8);
        // Fire burns only what wind brings.
        let hot = Inside {
            earth: 0.8,
            water: 0.8,
            fire: 0.9,
            wind: 0.1,
        };
        assert!(hot.worth().fire < 0.35);
        // More of what a body rests on is never worth less, and nothing
        // turns on a border.
        let at = |k: u8| {
            Inside {
                earth: f32::from(k) / 100.0,
                ..sound
            }
            .worth()
            .wind
        };
        for k in 1..=100 {
            assert!(at(k) >= at(k - 1) - 1e-6 && at(k) - at(k - 1) < 0.02);
        }
        assert_eq!(Inside::FIRST.name(), "cells together");
        assert_eq!(sound.name(), "blood, a gut, muscle");
    }

    #[test]
    fn a_child_is_a_little_off_its_parent() {
        let mut h = 7u64;
        let mut roll = || {
            h = h
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (h >> 40) as f32 / (1u64 << 24) as f32
        };
        let mut at = Inside::FIRST;
        for _ in 0..2000 {
            let next = at.slide(
                &mut roll,
                &Inside {
                    earth: 0.35,
                    water: 1.0,
                    fire: 1.0,
                    wind: 1.0,
                },
            );
            assert!(at.apart(&next) <= 4.0 + 1e-3 && next.earth <= 0.35);
            at = next;
        }
    }
}
