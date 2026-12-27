//! What one does that others do not.
//!
//! Every habit is a number from 0 to 1: how keen it is on that. So a habit is
//! handed down as a fin is, a young one can have some of either parent, and
//! what is chosen among the young can be chosen by it. What a habit looks
//! like is in `life/acts.rs`, for those that are done in peace, and in
//! `life/hunt.rs`, for those that belong to a hunt.
//!
//! They were taken from what is known of the living. Of those that died out
//! long ago they are guesses, by their build or by their nearest kin.

use crate::beast::Dice;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    /// Lies on its side at the top, in the sun, after it was in the cold.
    Basks,
    /// Has to come up for air.
    Breathes,
    /// Goes down far below where it lives, and comes back.
    Dives,
    /// Hangs upright in the water, head up.
    Hangs,
    /// Stands still in the water for a while.
    Hovers,
    /// Looks for small things in the ground, head down.
    Grubs,
    /// Has a hole among the rocks, where it is when it does not hunt.
    Dens,
    /// Covers itself with sand.
    Buries,
    /// Has a home that it stays by, and drives others from.
    Guards,
    /// Turns over backwards again and again where there is much to sift.
    Loops,
    /// Spreads all it has before one that is its match.
    Flares,
    /// Bites at what grows on rocks.
    Grazes,
    /// Sleeps in a cocoon of slime.
    Cocoons,
    /// Props itself up on its fins.
    Props,
    /// Comes to look at who looks at it.
    Peers,
    /// Goes round a rock with its own by day.
    Rounds,
    /// Comes for food from afar, and mouths at the top.
    Begs,
    /// Opens and shuts its mouth all the time.
    Gapes,
    /// Starts off to one side and to the other, for no reason to be seen.
    Darts,
    /// Lies over a rock, to be cleaned by whoever lives there.
    Cleans,
    // And of a hunt.
    /// Strikes about it with its sword.
    Slashes,
    /// Spreads its fans before its prey, and blows water at it.
    Corners,
    /// Comes straight up from below, and out of the water.
    Breaches,
    /// Comes so that hardly more than its head is seen.
    Sneaks,
    /// Bends like a spring, and lets go.
    Springs,
    /// Would rather have squid than anything.
    Squids,
    /// Goes for what is too large for it, and is slow after that.
    Gorges,
    /// Blood makes it, and all of its own, forget to be afraid.
    Frenzies,
    // And of being hunted.
    /// Leaves a cloud of ink where it was.
    Inks,
    /// Whoever takes it into the mouth is sorry.
    Poisons,
    // And what comes only of two that did not have it: `life/risen.rs`.
    /// Many of them keep the shape of one that is large.
    Masses,
    /// There is poison in its ink.
    Blights,
    /// Lets the small hide under it.
    Shelters,
    /// Lets go all its light at once, at whoever is about to have it.
    Dazzles,
    /// Leaves its tail to whoever has caught it.
    Sheds,
    /// Goes round a shoal and shuts it in with bubbles.
    Nets,
    /// Whoever comes near it goes numb.
    Chills,
    /// Cleans the wounds of others, and is spared for that.
    Mends,
    /// Stands on the ground like weed that others hide in.
    Feigns,
    /// One drives, and the others wait on the far side.
    Drives,
}

impl Habit {
    pub const ALL: [Habit; 40] = [
        Habit::Basks,
        Habit::Breathes,
        Habit::Dives,
        Habit::Hangs,
        Habit::Hovers,
        Habit::Grubs,
        Habit::Dens,
        Habit::Buries,
        Habit::Guards,
        Habit::Loops,
        Habit::Flares,
        Habit::Grazes,
        Habit::Cocoons,
        Habit::Props,
        Habit::Peers,
        Habit::Rounds,
        Habit::Begs,
        Habit::Gapes,
        Habit::Darts,
        Habit::Cleans,
        Habit::Slashes,
        Habit::Corners,
        Habit::Breaches,
        Habit::Sneaks,
        Habit::Springs,
        Habit::Squids,
        Habit::Gorges,
        Habit::Frenzies,
        Habit::Inks,
        Habit::Poisons,
        Habit::Masses,
        Habit::Blights,
        Habit::Shelters,
        Habit::Dazzles,
        Habit::Sheds,
        Habit::Nets,
        Habit::Chills,
        Habit::Mends,
        Habit::Feigns,
        Habit::Drives,
    ];

    /// Whether it has to be close to the ground, or to stone, for that.
    pub fn touches(self) -> bool {
        matches!(
            self,
            Habit::Grubs
                | Habit::Dens
                | Habit::Buries
                | Habit::Guards
                | Habit::Grazes
                | Habit::Cocoons
                | Habit::Props
                | Habit::Cleans
                | Habit::Feigns
        )
    }
}

/// Below this it does not do it.
const FAINT: f32 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habits([f32; Habit::ALL.len()]);

impl Habits {
    pub const NONE: Habits = Habits([0.0; Habit::ALL.len()]);

    /// How keen it is on one: 0 if hardly at all.
    pub fn keen(&self, on: Habit) -> f32 {
        let much = self.0[on as usize];
        if much < FAINT { 0.0 } else { much }
    }

    pub fn has(&self, one: Habit) -> bool {
        self.keen(one) > 0.0
    }

    /// The same, with these besides.
    #[must_use]
    pub fn and(mut self, more: &[(Habit, f32)]) -> Self {
        for (habit, much) in more {
            self.0[*habit as usize] = *much;
        }
        self
    }

    /// Those of two: all of the first at 0, all of the second at 1, and
    /// between those each from one or from the other.
    pub(super) fn crossed(&self, other: &Self, t: f32, dice: &mut Dice) -> Self {
        Self(std::array::from_fn(|k| {
            let second = t >= 1.0 || t > 0.0 && dice.roll() < t;
            if second { other.0[k] } else { self.0[k] }
        }))
    }

    /// Each a little more or less, and now and then the beginning of a new
    /// one, too faint to be seen until it has grown.
    pub(super) fn drifted(&mut self, much: f32, dice: &mut Dice) {
        for v in &mut self.0 {
            let (step, starts) = (2.0 * dice.roll() - 1.0, dice.roll() < 0.03);
            if *v > 0.0 {
                *v = (*v + 0.22 * much * step).clamp(0.0, 1.0);
            } else if starts {
                *v = 0.12 * much * step.abs();
            }
        }
    }
}
