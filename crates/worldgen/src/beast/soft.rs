//! The flesh that sways. Belly, throat, the root of the tail, thighs and
//! upper arms hang on the bones as weights on springs, and come after them.
//! What springs they are follows from how deep the loose flesh is there: a
//! deep layer is slow and swings far, a thin one hardly stirs. So a starved
//! one is still where a heavy one rolls, and nobody told either.
//!
//! It is by formula: how far a place is off at a time is the sum of what
//! pushed it in the moments before, each as far as it still rings. Nothing
//! is kept from one picture to the next.

use super::flesh::{Loose, Stuff};
use super::motion::{Bone, HIPS, LEG, Move, NECK, Rig, TAIL, UPPER_ARM};
use super::upright::{Upright, leg_at};
use super::{Rib, smooth};
use crate::gravity::Pull;
use glam::Vec3;
use std::f32::consts::TAU;

/// How fast a tremor runs through loose flesh, in metres a second. It is what
/// its stiffness comes to: between fat, which is near 1, and slack muscle,
/// which is near 3.
const RUNS: f32 = 1.75;
/// How much of a swing is lost: 1 comes to rest without a second one.
const LOST: f32 = 0.26;
/// How many moments are looked back on, and how many times it swings in them.
const BACK: usize = 28;
const SWINGS: f32 = 2.2;

pub const SOFTS: usize = 7;

/// A place that sways.
#[derive(Clone, Copy, Debug)]
pub struct Soft {
    /// The bone it hangs on, and which others next to it.
    pub bone: usize,
    pub with: [usize; 2],
    /// Its middle at rest, and how far round that the flesh goes with it.
    pub at: Vec3,
    pub reach: f32,
    /// How deep it is, in metres: further than a part of that it cannot go.
    pub deep: f32,
}

impl Soft {
    /// How often it swings in a second.
    pub fn swings(&self) -> f32 {
        // A layer fast at its root and free at its skin.
        RUNS / (4.0 * self.deep.max(0.004))
    }

    /// How much a corner at rest at `p` goes with it, that hangs on bones.
    pub fn much(&self, p: Vec3, (on, much): &([u8; 4], [f32; 4])) -> f32 {
        let far = p.distance(self.at) / self.reach;
        if far >= 1.0 {
            return 0.0;
        }
        let own = [self.bone, self.with[0], self.with[1]];
        let hung = (0..4).filter(|k| own.contains(&(on[*k] as usize)));
        let hung: f32 = hung.map(|k| much[k]).sum();
        (1.0 - far * far).powi(2) * hung
    }

    pub(super) fn scaled(self, by: f32) -> Self {
        Self {
            at: self.at * by,
            reach: self.reach * by,
            deep: self.deep * by,
            ..self
        }
    }
}

/// The places that sway on a body.
pub(super) fn softs(kind: &Upright, spine: &[Rib], shoulders: [Vec3; 2]) -> [Soft; SOFTS] {
    let stuff = Stuff::of(kind);
    // On the spine: where, how far down from its middle, how deep.
    let hung = |k: usize, reach: f32, bone: usize, with: [usize; 2]| {
        let r = &spine[k];
        let common = super::upright::SPINE[k].5;
        Soft {
            bone,
            with,
            at: Vec3::new(r.0 + 0.6 * r.5, r.1 - 0.45 * r.5, 0.0),
            reach,
            deep: stuff.loose(Loose::Trunk(k as f32, common)),
        }
    };
    let leg = |k: usize| {
        let (places, _) = leg_at(if k == 0 { -1.0 } else { 1.0 });
        Soft {
            bone: LEG + 4 * k,
            with: [HIPS, HIPS],
            at: places[3].0,
            reach: 0.30,
            deep: stuff.loose(Loose::Limb(places[3].1)),
        }
    };
    let arm = |k: usize| Soft {
        bone: UPPER_ARM + 4 * k,
        with: [UPPER_ARM + 4 * k; 2],
        at: shoulders[k] - Vec3::Y * 0.17,
        reach: 0.22,
        deep: stuff.loose(Loose::Limb(0.112)),
    };
    let rump = {
        let r = &spine[6];
        Soft {
            bone: TAIL,
            with: [HIPS, TAIL + 1],
            at: Vec3::new(r.0, r.1, 0.0),
            reach: 0.34,
            deep: stuff.loose(Loose::Trunk(6.0, super::upright::SPINE[6].5)),
        }
    };
    [
        hung(10, 0.36, HIPS + 1, [HIPS, HIPS + 2]),
        hung(16, 0.26, NECK, [NECK - 1, NECK + 1]),
        rump,
        leg(0),
        leg(1),
        arm(0),
        arm(1),
    ]
}

impl Rig {
    /// How far each of the soft places is off at a time in a movement, in
    /// metres, on a world with such a pull.
    pub fn sways(&self, what: Move, female: bool, seconds: f32, pull: Pull) -> [Vec3; SOFTS] {
        let down = Vec3::NEG_Y * pull.get() as f32;
        // Slower flesh is looked back on for longer.
        let slowest = self.softs.iter().map(|s| s.swings()).fold(9.0, f32::min);
        let step = SWINGS / slowest / BACK as f32;
        let back: Vec<_> = (0..BACK + 2)
            .map(|n| {
                self.moved(what, female, seconds - (n as f32 - 1.0) * step)
                    .0
            })
            .collect();
        std::array::from_fn(|k| {
            let soft = &self.softs[k];
            let on = |b: &[Bone]| {
                let bone = &b[soft.bone];
                bone.at + bone.turn * (soft.at - self.from[soft.bone])
            };
            let turn = TAU * soft.swings();
            let (dies, rings) = (LOST * turn, (1.0 - LOST * LOST).sqrt() * turn);
            // What is too quick for such steps has settled within one.
            let (mut off, mut weighed) = (Vec3::ZERO, 0.0);
            for n in 0..BACK {
                let ago = (n as f32 + 0.5) * step;
                let still = (-dies * ago).exp() * (rings * ago).sin() / rings * step;
                let still = still * smooth(BACK as f32, 0.6 * BACK as f32, n as f32);
                let (a, b, c) = (on(&back[n]), on(&back[n + 1]), on(&back[n + 2]));
                let pushed = (a + c - 2.0 * b) / (step * step);
                // At rest it already hangs as it stands; turned over it falls
                // the other way.
                let hangs = down - back[n + 1][soft.bone].turn * down;
                off += (hangs - pushed) * still;
                weighed += still;
            }
            let right = 1.0 / (turn * turn);
            let off = off * (right / weighed.max(0.5 * right)).min(1.0);
            // It is held by its skin.
            let most = 0.62 * soft.deep;
            off * most / (most + off.length())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Beast, Flesh, Race};
    use super::*;

    fn most(kind: &Upright, what: Move, pull: Pull) -> [f32; SOFTS] {
        let beast = Beast::upright(kind, true);
        let rig = beast.rig.as_ref().expect("bones");
        let long = what.time(kind.female).0;
        let mut most = [0.0f32; SOFTS];
        for n in 0..60 {
            let t = long * n as f32 / 60.0;
            let off = rig.sways(what, kind.female, t, pull);
            for (m, o) in most.iter_mut().zip(off) {
                *m = m.max(o.length());
            }
        }
        most
    }

    /// The more loose flesh, the further it goes; and never out of the body.
    #[test]
    fn the_heavy_sway_and_the_starved_do_not() {
        let her = Upright::new(Race::Umber, true);
        let fat = Upright {
            flesh: Flesh {
                fat: 1.0,
                ..Flesh::default()
            },
            ..her
        };
        let thin = Upright::new(Race::Slate, false);
        for what in [Move::Walk, Move::Attack] {
            let [a, b, c] = [&fat, &her, &thin].map(|k| most(k, what, Pull::EARTH));
            println!(
                "{what:?} in cm: {:.1?} {:.1?} {:.1?}",
                a.map(|v| v * 100.0),
                b.map(|v| v * 100.0),
                c.map(|v| v * 100.0)
            );
            assert!(a[0] > b[0] && b[0] > c[0]);
            assert!(c.iter().all(|v| *v < 0.012));
            assert!(a.iter().all(|v| *v < 0.10));
        }
    }

    /// It goes round with the walk, without a jump.
    #[test]
    fn it_rolls_and_does_not_leap() {
        let kind = Upright {
            flesh: Flesh {
                fat: 1.0,
                ..Flesh::default()
            },
            ..Upright::new(Race::Umber, true)
        };
        let beast = Beast::upright(&kind, true);
        let rig = beast.rig.as_ref().expect("bones");
        for what in Move::ALL {
            let long = what.time(true).0;
            let at = |t: f32| rig.sways(what, true, t, Pull::EARTH);
            for n in 0..120 {
                let t = long * n as f32 / 120.0;
                for (a, b) in at(t).iter().zip(at(t + 0.008)) {
                    assert!(
                        a.distance(b) / 0.008 < 2.5,
                        "{what:?} at {t}: {}",
                        a.distance(b) / 0.008
                    );
                }
            }
        }
    }
}
