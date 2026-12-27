//! Where on a world one lives: in how warm a water, and in which sort of
//! place.
//!
//! The warmth of the water is the sea's own (`crate::sea::warmth`): at the top
//! it goes with the climate, and far down it is as cold everywhere. So nobody
//! has a list of zones. One that lives in the deep stands every climate, one
//! of the warm top only its own, and one that is at the top in the cold is
//! met far down where it is warm.

use super::{Way, smooth};
use crate::biome::Cover;
use crate::sea::dwellers::Span;

/// The climates of a world's seas, by the warmth of their top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Polar,
    Cold,
    Mild,
    Warm,
    Tropic,
}

impl Zone {
    pub const ALL: [Zone; 5] = [
        Zone::Polar,
        Zone::Cold,
        Zone::Mild,
        Zone::Warm,
        Zone::Tropic,
    ];

    /// How warm its water is at the top, in degrees, over the year.
    pub fn top(self) -> f32 {
        match self {
            Zone::Polar => -1.0,
            Zone::Cold => 7.0,
            Zone::Mild => 14.5,
            Zone::Warm => 22.0,
            Zone::Tropic => 28.0,
        }
    }
}

/// What sort of place one keeps to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Water with nothing in it.
    Open,
    /// Just under the ice, and along its edge.
    Ice,
    /// Ground without much on it.
    Shelf,
    Kelp,
    Seagrass,
    Reef,
    /// Where there is no light any more.
    Deep,
    /// Not the sea at all.
    River,
}

impl Place {
    /// The covers of the sea floor that it is over, for a world to put it
    /// there.
    pub fn covers(self) -> &'static [Cover] {
        match self {
            Place::Open | Place::River => &[],
            Place::Ice => &[Cover::PolarGarden, Cover::Ice],
            Place::Shelf => &[Cover::SeaFloor, Cover::ShellBed, Cover::Maerl],
            Place::Kelp => &[Cover::Kelp, Cover::Wrack],
            Place::Seagrass => &[Cover::Seagrass],
            Place::Reef => &[Cover::Reef, Cover::SeaRock],
            Place::Deep => &[Cover::Ooze, Cover::ColdCoral, Cover::SpongeGarden],
        }
    }
}

/// From how cold to how warm: a little beyond that it fails.
pub(super) const fn from_to(least: f32, most: f32) -> Span {
    [least - 1.5, least + 0.5, most - 0.5, most + 1.5]
}

impl Way {
    /// How well it stands water that is so warm, from 0 to 1.
    pub fn bears(&self, warmth: f32) -> f32 {
        crate::sea::dwellers::share(self.warmth, warmth)
    }

    /// How well it can live where the top of the sea is so warm: by day and
    /// by night, in how much of the depths it keeps to.
    pub fn lives_under(&self, top: f32) -> f32 {
        if self.place == Place::River {
            return self.bears(top);
        }
        let share = |band: [f32; 2]| {
            let at = |k: i32| band[0] + (band[1] - band[0]) * k as f32 / 6.0;
            (0..=6)
                .map(|k| self.bears(crate::sea::warmth(top, at(k))))
                .sum::<f32>()
                / 7.0
        };
        // All of its depths are not needed, but more than a corner of them.
        smooth(0.15, 0.65, share(self.day).min(share(self.night)))
    }
}
