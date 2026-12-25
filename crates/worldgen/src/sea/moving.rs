//! How fast a body can go through water, by its shape and its strength.
//!
//! Water holds back what moves through it in two ways. It must be parted
//! and close again behind: the blunter the body and above all its hind end,
//! the more is lost there. And it clings to the skin: the longer the body
//! for its width, the more skin there is. Between a ball and a needle
//! there is a best shape, a spindle about four and a half times as long as
//! it is wide, and fast swimmers of every kind have found it. The numbers
//! here are a plain fit to that, not a measurement: see
//! `docs/research/movement-and-shore.md`.
//!
//! What a body does with speed, and what it pays for it, is the lab's to
//! say. Nothing here knows of fins or tails: this is only the hull.

/// A body as the water meets it, moving along its own length. In metres.
#[derive(Clone, Copy, Debug)]
pub struct Hull {
    pub long: f32,
    pub wide: f32,
    pub high: f32,
    /// How blunt its fore and hind ends are, from 0, a point, to 1, cut off.
    pub fore: f32,
    pub aft: f32,
    /// How far its outgrowths stand out, against its own length.
    pub rough: f32,
}

impl Hull {
    /// How hard the water holds it back at a given speed: the face it
    /// shows, times how badly that face is shaped. In square metres.
    pub fn drag(&self) -> f32 {
        let across = (self.wide * self.high).max(1e-8).sqrt();
        let fine = (self.long / across).max(0.05);
        // Parting the water: least for the long, most for a disc face on.
        let form = (0.43 / (fine * fine)).min(1.1) * (0.5 + 0.4 * self.fore + 0.8 * self.aft);
        // The water on the skin: more, the more skin for the same face.
        let skin = 0.012 * fine;
        let face = std::f32::consts::FRAC_PI_4 * self.wide * self.high;
        (form + skin) * face * (1.0 + self.rough)
    }

    /// How fast it goes, in its own lengths, for a strength. The work goes
    /// with the cube of the speed, so twice the strength is not twice as
    /// fast: about a quarter more.
    pub fn speed(&self, strength: f32) -> f32 {
        (strength.max(0.0) / self.drag().max(1e-9)).cbrt() / self.long.max(1e-4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Of bodies of one bulk and one strength, the spindle is fastest: a
    /// ball and a needle are both slower, a blunt hind end slows, and so
    /// does what stands out.
    #[test]
    fn the_spindle_is_fastest() {
        // One bulk: length times width squared the same.
        let of = |fine: f32| {
            let wide = (1.0 / fine).cbrt() * 0.1;
            Hull {
                long: fine * wide,
                wide,
                high: wide,
                fore: 0.3,
                aft: 0.2,
                rough: 0.0,
            }
        };
        // In metres a second, so that long and short can be compared.
        let goes = |h: Hull| h.speed(1e-4) * h.long;
        let (ball, spindle, needle) = (goes(of(1.0)), goes(of(4.5)), goes(of(20.0)));
        assert!(
            spindle > ball && spindle > needle,
            "{ball} {spindle} {needle}"
        );
        let blunt = Hull {
            aft: 1.0,
            ..of(4.5)
        };
        let hairy = Hull {
            rough: 1.0,
            ..of(4.5)
        };
        assert!(goes(blunt) < spindle && goes(hairy) < spindle);
        assert!(of(4.5).speed(2e-4) < 1.3 * of(4.5).speed(1e-4));
    }
}
