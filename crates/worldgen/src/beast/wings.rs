//! What a flier's body does while it flies: how far its wings swing, bend and
//! are drawn in, how it leans, steers and looks. It follows from what holds
//! it up (`flier.rs`), so that what is seen is what happens: a hard stroke
//! swings wide and bends the feathers, a wing that carries more stands
//! higher, and where nothing is needed it glides.
//!
//! Even a glide is never quite still. The air is uneven, the tail twists to
//! steer, the head stays level and looks about, and in a gust the wings are
//! let down for a moment, as eagles and vultures do (Reynolds and others,
//! 2014).

use super::flier::Flier;
use super::smooth;
use std::f32::consts::TAU;

/// Where in the stroke a launch hands over to flight: at its top.
pub(super) const STARTS: f32 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wings {
    /// Where in a stroke it is: level and rising at 0, down again at 0.5.
    pub stroke: f32,
    /// How far they swing: 0 in a glide, about 0.4 in a gentle stroke, 1.2 in
    /// the hardest.
    pub power: f32,
    /// What they carry above its weight, in its own weights.
    pub loads: f32,
    /// How far each wing, left and right, is lifted by uneven air, and how
    /// far it is drawn in.
    pub lifts: [f32; 2],
    pub drawn: [f32; 2],
    /// Both wings let down under the body, from 0 to 1.
    pub tucks: f32,
    /// Leaning over, the tail twisted, nose up, the head turned: radians.
    pub banks: f32,
    pub steers: f32,
    pub noses: f32,
    pub looks: f32,
    /// Metres that its body is above the middle of its up and down, which its
    /// neck takes up.
    pub bobs: f32,
}

/// Three slow waves that never quite meet: air that is not even.
fn uneven(t: f32, which: f32) -> f32 {
    0.5 * (0.83 * t + 2.1 * which).sin()
        + 0.3 * (1.91 * t + 4.3 * which).sin()
        + 0.2 * (3.37 * t + 1.7 * which).sin()
}

impl Wings {
    /// Spread and at rest.
    pub const STILL: Self = Self {
        stroke: 0.0,
        power: 0.0,
        loads: 0.0,
        lifts: [0.0; 2],
        drawn: [0.0; 2],
        tucks: 0.0,
        banks: 0.0,
        steers: 0.0,
        noses: 0.0,
        looks: 0.0,
        bobs: 0.0,
    };

    /// The last of a launch and the first of a flight: up, for the hardest
    /// stroke there is.
    pub(super) const STRIKES: Self = Self {
        stroke: STARTS,
        power: 1.2,
        loads: -0.5,
        noses: 0.22,
        ..Self::STILL
    };

    /// How this one holds itself now.
    pub fn of(f: &Flier) -> Self {
        let t = f.time as f32;
        let power = f.swing as f32;
        let rest = (1.0 - power).max(0.0);
        let banks = f.leans as f32;
        let loads = f.load as f32 - 1.0;
        // It begins from how the launch left it.
        let begun = smooth(0.0, 0.5, t);
        let from = |was: f32, is: f32| was + (is - was) * begun;
        // The tail goes first into a turn and first out of it.
        let steers = 0.25 * f.turning as f32 + rest * 0.10 * uneven(t, 3.0);
        let looks = 0.42
            * rest
            * begun
            * (smooth(0.2, 0.7, (0.5 * t).sin()) - smooth(0.2, 0.7, (-0.5 * t).sin()));
        let air = |side: f32| 0.055 * uneven(t, side) * begun;
        let drawn = |side: f32| (0.14 + 0.12 * uneven(0.6 * t, side + 5.0)) * begun;
        // Slow, it must hold its wings steeper to the wind.
        let slow = (1.0 - f.speed / f.likes()).max(0.0) as f32;
        let noses = 0.45 * f.slope as f32 + 0.35 * slow + rest * 0.025 * uneven(0.8 * t, 9.0);
        let turns = f.beats() * std::f64::consts::TAU;
        let bobs = -(f.load - 1.0) * f.pull.get() / (turns * turns);
        Self {
            // A long time on, only where in the stroke it is still counts.
            stroke: f.stroke.fract() as f32,
            power,
            loads: from(-0.5, loads),
            // Leaning over, the lower wing is drawn in and the upper lifted.
            lifts: [
                rest * (air(0.0) + 0.10 * banks),
                rest * (air(1.0) - 0.04 * banks),
            ],
            drawn: [rest * drawn(0.0), rest * (drawn(1.0) + 0.35 * banks)],
            tucks: f.tucks as f32,
            banks,
            steers,
            noses: from(0.22, noses.clamp(-0.25, 0.40)),
            looks,
            bobs: bobs as f32 * power.min(1.0) * begun,
        }
    }
}

/// Where in the swing a wing is that is so far through a stroke: hard ones go
/// down fast and come up slowly.
pub(super) fn turn_of(w: &Wings) -> f32 {
    let turn = TAU * w.stroke;
    turn - 0.26 * w.power * turn.sin()
}
