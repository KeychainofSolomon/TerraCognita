//! A value together with how it changes in each direction.
//!
//! Carrying the slope along gives exact surface directions from the location
//! alone. Neighbouring patches then agree on lighting without comparing notes.

use glam::DVec3;
use std::ops::{Add, Mul};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Field {
    pub value: f64,
    pub slope: DVec3,
}

impl Field {
    pub const fn constant(value: f64) -> Self {
        Self {
            value,
            slope: DVec3::ZERO,
        }
    }

    /// Applies a function, given its result and its derivative here.
    #[inline]
    fn chain(self, value: f64, derivative: f64) -> Self {
        Self {
            value,
            slope: self.slope * derivative,
        }
    }

    /// 0 below `low`, 1 above `high`, and a smooth rise between.
    pub fn smoothstep(self, low: f64, high: f64) -> Self {
        let width = high - low;
        let t = (self.value - low) / width;
        if t <= 0.0 {
            Self::constant(0.0)
        } else if t >= 1.0 {
            Self::constant(1.0)
        } else {
            self.chain(t * t * (3.0 - 2.0 * t), 6.0 * t * (1.0 - t) / width)
        }
    }

    pub fn at_most(self, limit: f64) -> Self {
        if self.value > limit {
            Self::constant(limit)
        } else {
            self
        }
    }

    pub fn at_least(self, limit: f64) -> Self {
        if self.value < limit {
            Self::constant(limit)
        } else {
            self
        }
    }

    /// `ridge` with its crest rounded off, so that its slope never jumps.
    pub fn round_ridge(self, sharpness: f64) -> Self {
        const ROUND: f64 = 0.06;
        let away = libm::sqrt(self.value * self.value + ROUND * ROUND);
        let r = 1.0 - (away - ROUND) * sharpness;
        if r <= 0.0 {
            Self::constant(0.0)
        } else {
            self.chain(r * r, -2.0 * r * sharpness * self.value / away)
        }
    }

    /// Turns zero crossings into sharp crests: 1 at zero, falling to 0.
    pub fn ridge(self, sharpness: f64) -> Self {
        let r = 1.0 - self.value.abs() * sharpness;
        if r <= 0.0 {
            Self::constant(0.0)
        } else {
            self.chain(r * r, -2.0 * r * sharpness * self.value.signum())
        }
    }
}

impl Add for Field {
    type Output = Self;
    #[inline]
    fn add(self, o: Self) -> Self {
        Self {
            value: self.value + o.value,
            slope: self.slope + o.slope,
        }
    }
}

impl Add<f64> for Field {
    type Output = Self;
    #[inline]
    fn add(self, o: f64) -> Self {
        Self {
            value: self.value + o,
            slope: self.slope,
        }
    }
}

impl Mul for Field {
    type Output = Self;
    #[inline]
    fn mul(self, o: Self) -> Self {
        Self {
            value: self.value * o.value,
            slope: self.slope * o.value + o.slope * self.value,
        }
    }
}

impl Mul<f64> for Field {
    type Output = Self;
    #[inline]
    fn mul(self, k: f64) -> Self {
        Self {
            value: self.value * k,
            slope: self.slope * k,
        }
    }
}
