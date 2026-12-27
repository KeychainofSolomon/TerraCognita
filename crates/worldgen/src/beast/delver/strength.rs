//! What bodies can bear. Weight goes with the cube of a size, and strength,
//! which is how thick a thing is, with its square: so whatever is twice as
//! long bears half as many times its own weight. And weight goes with the
//! pull of the world, and strength does not.

use super::pose::{Pose, Waves};
use super::{Genes, Goes, Sort};
use crate::colony::Form;
use crate::gravity::Pull;

/// How much the muscles of an animal pull, for each square metre across them.
/// Three tenths of a million newtons is what most have, large or small.
const MUSCLE: f32 = 3.0e5;
/// Kilograms of air to a cubic metre, and how much of what the wind gives a
/// flapping wing turns into lift at most.
const AIR: f32 = 1.2;
const LIFT: f32 = 1.6;

impl Genes {
    /// How many times over the muscles in its legs hold it up, with half of
    /// them on the ground. Nothing, if it stands on none.
    pub fn stands_up(&self, pull: Pull) -> Option<f32> {
        if matches!(self.way.goes, Goes::Air | Goes::Water) || self.rare.swarm > 0 {
            return None;
        }
        let p = Pose::formed(self, 0.0, 0.0, 0.0, &Waves::default(), 0.0, Form::Strider);
        let roots = super::pose::roots(self);
        let walks =
            |r: &&super::pose::Root| self.limbs[r.sort].is_some_and(|l| l.sort == Sort::Walk);
        let legs = roots.iter().filter(walks).count();
        if legs == 0 {
            return None;
        }
        let bears = (legs as f32 / 2.0).max(2.0);
        // It does not push straight up, but along its legs, as far as the ground
        // lets it without slipping. That takes half of the turn from its joints.
        const LEANS: f32 = 0.5;
        let force = self.mass() * pull.get() as f32 / bears;
        let mut least = f32::MAX;
        for (r, c) in roots.iter().zip(&p.limbs) {
            let l = self.limbs[r.sort].expect("a root is of a limb");
            if l.sort != Sort::Walk {
                continue;
            }
            // How far aside of each joint its foot pushes up.
            for (joint, t) in [(1usize, 0.0f32), (3, 0.5)] {
                let d = c.at[6] - c.at[joint];
                let arm = d.x.hypot(d.z).max(0.02 * self.long);
                let half = (l.thick[0] + (l.thick[1] - l.thick[0]) * t) * self.long;
                // Half of the limb is muscle, and pulls so far off the joint.
                let turns = MUSCLE * 0.5 * std::f32::consts::PI * half * half * 0.7 * half;
                least = least.min(turns / (force * arm * LEANS));
            }
        }
        Some(least)
    }

    /// The same body with legs as thick as it needs them where the world pulls
    /// so: half as strong again as when it stands on half of them.
    pub fn braced(mut self, pull: Pull) -> Genes {
        const SPARE: f32 = 1.5;
        for _ in 0..12 {
            // Thicker legs weigh more, so it takes a few rounds.
            let Some(m) = self.stands_up(pull).filter(|m| *m < SPARE) else {
                break;
            };
            let by = (SPARE / m).cbrt().min(1.5) * 1.01;
            for l in self.limbs.iter_mut().flatten() {
                if l.sort == Sort::Walk {
                    l.thick = l.thick.map(|t| t * by);
                }
            }
        }
        self
    }

    /// How often it has to beat its wings, in beats a second, to stay up at its
    /// own pace: what going on does not give, the beat must.
    pub fn beats(&self, pull: Pull) -> Option<f32> {
        let needs = self.stays_up(pull)?;
        let arm = self.limbs().filter(|(_, l)| l.sort == Sort::Wing);
        let arm = arm.map(|(_, l)| l.long * self.long).fold(0.0, f32::max);
        let more = (needs * needs - self.way.cruise * self.way.cruise).max(0.0);
        // Down and up again through a radian and a half, felt at three fifths
        // of its length.
        Some((more.sqrt() / (2.0 * 1.5 * 0.6 * arm)).max(1.5))
    }

    /// The slowest it can fly without a beat, in metres a second: its wings must throw down
    /// as much air as it weighs. Nothing, if it has none.
    pub fn stays_up(&self, pull: Pull) -> Option<f32> {
        // As `build.rs` cuts them: their skin is two fifths as deep as long at
        // the arm, less towards the tip, and torn.
        let area: f32 = self
            .limbs()
            .filter(|(_, l)| l.sort == Sort::Wing)
            .map(|(_, l)| 2.0 * l.many as f32 * 0.25 * (l.long * self.long).powi(2))
            .sum();
        let weight = self.mass() * pull.get() as f32;
        (area > 0.0).then(|| (2.0 * weight / (AIR * LIFT * area)).sqrt())
    }
}
