//! The solid body of a beast: what one bumps into. A few rounded rods, each
//! from a place to a place with half its width at either end, taken from the
//! very numbers that draw it, so that the two cannot differ. They are used
//! for all that touches: a walker, the ground, another beast, and the beast
//! itself.

use super::Beast;
use glam::{Quat, Vec3};

/// Which part of a beast a rod is of. Rods of one part, and of parts that
/// grow out of each other, may lie in each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Trunk,
    /// A limb, by its number.
    Limb(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Rod {
    pub part: Part,
    pub ends: [Vec3; 2],
    pub half: [f32; 2],
}

/// Where a beast stands in the world: its foot, and how it is turned.
#[derive(Clone, Copy, Debug)]
pub struct Stands {
    pub at: Vec3,
    pub turn: Quat,
}

impl Default for Stands {
    fn default() -> Self {
        Self {
            at: Vec3::ZERO,
            turn: Quat::IDENTITY,
        }
    }
}

impl Stands {
    fn place(&self, p: Vec3) -> Vec3 {
        self.at + self.turn * p
    }
}

impl Rod {
    /// The place on its middle line that is nearest to a point, and its half
    /// width there.
    pub fn nearest(&self, p: Vec3) -> (Vec3, f32) {
        let [a, b] = self.ends;
        let way = b - a;
        let t = ((p - a).dot(way) / way.length_squared().max(1e-9)).clamp(0.0, 1.0);
        (
            a + way * t,
            self.half[0] + (self.half[1] - self.half[0]) * t,
        )
    }

    /// How far apart the skins of two rods are: less than nothing if they
    /// lie in each other. And the way from the other to this one.
    pub fn apart(&self, other: &Rod) -> (f32, Vec3) {
        // Back and forth between the two until it rests: they are short.
        let mut p = (self.ends[0] + self.ends[1]) * 0.5;
        let mut q = other.nearest(p);
        for _ in 0..12 {
            p = self.nearest(q.0).0;
            q = other.nearest(p);
        }
        let own = self.nearest(q.0);
        let way = own.0 - q.0;
        (way.length() - own.1 - q.1, way.normalize_or(Vec3::Y))
    }
}

impl Beast {
    /// How much room its body takes, in cubic metres: where two parts of it
    /// overlap, that is counted once.
    pub fn bulk(&self) -> f64 {
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for r in &self.solid {
            for k in 0..2 {
                low = low.min(r.ends[k] - r.half[k]);
                high = high.max(r.ends[k] + r.half[k]);
            }
        }
        let size = (high - low).max(Vec3::splat(1e-3));
        // Cubes: a hundred thousand of them, whatever its shape.
        let step = (size.x * size.y * size.z / 100_000.0).cbrt();
        let many = (size / step).ceil().as_uvec3().max(glam::UVec3::ONE);
        let mut full = 0usize;
        for x in 0..many.x {
            for y in 0..many.y {
                for z in 0..many.z {
                    let p = low + (glam::UVec3::new(x, y, z).as_vec3() + 0.5) * step;
                    full += usize::from(self.solid.iter().any(|r| {
                        let (on, own) = r.nearest(p);
                        on.distance_squared(p) < own * own
                    }));
                }
            }
        }
        full as f64 * f64::from(step).powi(3)
    }

    /// Set down so that its lowest corner is on the ground, all of it.
    pub(super) fn grounded(mut self) -> Self {
        let low = self.corners.iter().map(|c| c.at.y).fold(f32::MAX, f32::min);
        self.low += low;
        let down = |p: &mut Vec3| p.y -= low;
        self.corners.iter_mut().for_each(|c| down(&mut c.at));
        self.dabs.iter_mut().for_each(|d| down(&mut d.at));
        self.strokes
            .iter_mut()
            .for_each(|l| l.ends.iter_mut().for_each(down));
        self.solid
            .iter_mut()
            .for_each(|r| r.ends.iter_mut().for_each(down));
        self
    }

    /// Rods along a line of places, with no more of them than its bends ask.
    pub(super) fn bone(&mut self, part: Part, places: &[(Vec3, f32)]) {
        let mut from = 0;
        while from + 1 < places.len() {
            // As far on as the rod still lies within a fifth of its width of
            // all that it stands for.
            let mut to = from + 1;
            while to + 1 < places.len() {
                let rod = Rod {
                    part,
                    ends: [places[from].0, places[to + 1].0],
                    half: [places[from].1, places[to + 1].1],
                };
                let fits = places[from..=to + 1].iter().all(|(p, half)| {
                    let (on, own) = rod.nearest(*p);
                    let most = 0.22 * half.max(own) + 0.004;
                    on.distance(*p) < most && (own - half).abs() < most
                });
                if !fits {
                    break;
                }
                to += 1;
            }
            self.solid.push(Rod {
                part,
                ends: [places[from].0, places[to].0],
                half: [places[from].1, places[to].1],
            });
            from = to;
        }
    }

    /// The rods of a trunk along its spine, each as thick as it is deep; what
    /// is wider than deep has two side by side.
    pub(super) fn trunk(&mut self, spine: &[super::Rib]) {
        let line = |side: f32| -> Vec<(Vec3, f32)> {
            (0..spine.len())
                .map(|k| {
                    let r = spine[k];
                    let (mid, _, aside, up) = Self::rib(spine, k);
                    let half = (0.5 * (r.4 + r.5)).min(r.3);
                    let mid = mid + up * 0.5 * (r.4 - r.5);
                    (mid + aside * side * (r.3 - half).max(0.0), half)
                })
                .collect()
        };
        let broad = spine.iter().any(|r| r.3 > 0.62 * (r.4 + r.5));
        for side in if broad { &[-1.0, 1.0][..] } else { &[0.0][..] } {
            self.bone(Part::Trunk, &line(*side));
        }
    }

    /// Whoever is at a place, `half` a metre wide or whatever it may be: how
    /// they are to be moved so that they no longer stand in the beast. Nothing
    /// if they do not.
    pub fn pushes(&self, stands: Stands, at: Vec3, half: f32) -> Option<Vec3> {
        let p = stands.turn.inverse() * (at - stands.at);
        let deepest = self
            .solid
            .iter()
            .map(|rod| {
                let (on, own) = rod.nearest(p);
                let way = p - on;
                (way.length() - own - half, way.normalize_or(Vec3::Y))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        (deepest.0 < 0.0).then(|| stands.turn * deepest.1 * -deepest.0)
    }

    /// Where one ends up who is at a place and goes so far: past it, along
    /// its skin, or no further.
    pub fn walks(&self, stands: Stands, from: Vec3, step: Vec3, half: f32) -> Vec3 {
        let mut at = from + step;
        for _ in 0..8 {
            let Some(push) = self.pushes(stands, at, half) else {
                return at;
            };
            at += push * 1.01;
        }
        // Wedged between two parts of it.
        from
    }

    /// The same for another beast: how that one is to be moved.
    pub fn bumps(&self, stands: Stands, other: &Beast, theirs: Stands) -> Option<Vec3> {
        let set = |rods: &[Rod], s: Stands| -> Vec<Rod> {
            rods.iter()
                .map(|r| Rod {
                    ends: r.ends.map(|p| s.place(p)),
                    ..*r
                })
                .collect()
        };
        let (own, others) = (set(&self.solid, stands), set(&other.solid, theirs));
        // As far as the deepest pair lies in each other, the way that all of
        // them push together: one by one they would send it to and fro.
        let (mut far, mut way) = (0.0f32, Vec3::ZERO);
        for (deep, out) in others
            .iter()
            .flat_map(|a| own.iter().map(move |b| a.apart(b)))
            .filter(|(apart, _)| *apart < 0.0)
        {
            far = far.max(-deep);
            way -= out * deep;
        }
        let between = theirs.at - stands.at;
        (far > 0.0).then(|| way.try_normalize().unwrap_or(between.normalize_or(Vec3::X)) * far)
    }

    /// Where its weight lies, and the places on which it stands: the lowest
    /// end of every limb that reaches the ground.
    pub fn balance(&self) -> (Vec3, Vec<Vec3>) {
        let (mut sum, mut all) = (Vec3::ZERO, 0.0);
        for rod in &self.solid {
            let half = 0.5 * (rod.half[0] + rod.half[1]);
            let weight = half * half * (rod.ends[0].distance(rod.ends[1]) + 1.33 * half);
            sum += (rod.ends[0] + rod.ends[1]) * 0.5 * weight;
            all += weight;
        }
        let feet = self
            .solid
            .iter()
            .flat_map(|r| [0, 1].map(|n| (r.ends[n], r.half[n])))
            .filter(|(p, half)| p.y - half < 0.035)
            .map(|(p, _)| p)
            .collect();
        (sum / all, feet)
    }

    /// Limbs that pass through the trunk far from where they grow, or through
    /// each other: how deep, for the worst.
    pub fn crosses_itself(&self) -> f32 {
        let limbs: Vec<Vec<&Rod>> = {
            let mut by: std::collections::BTreeMap<u8, Vec<&Rod>> = Default::default();
            for rod in &self.solid {
                if let Part::Limb(n) = rod.part {
                    by.entry(n).or_default().push(rod);
                }
            }
            by.into_values().collect()
        };
        let mut worst = 0.0f32;
        for (k, limb) in limbs.iter().enumerate() {
            // What lies past the middle of a limb is clear of the trunk.
            for rod in limb.iter().skip(limb.len().div_ceil(2)) {
                for other in &self.solid {
                    if other.part == Part::Trunk {
                        worst = worst.max(-rod.apart(other).0);
                    }
                }
                for other in limbs.iter().skip(k + 1).flatten() {
                    worst = worst.max(-rod.apart(other).0);
                }
            }
        }
        worst
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Hide, Shape};
    use super::*;
    use crate::gravity::Pull;

    /// Every beast there is, by name.
    fn all() -> impl Iterator<Item = (&'static str, Beast)> {
        Shape::SOLID
            .into_iter()
            .map(|k| (k.name(), k.grown(true, Pull::EARTH)))
    }

    fn standing() -> impl Iterator<Item = (&'static str, Beast)> {
        Shape::SOLID
            .into_iter()
            .filter(|k| k.stands())
            .map(|k| (k.name(), k.grown(true, Pull::EARTH)))
    }

    fn box_of(places: impl Iterator<Item = (Vec3, f32)>) -> (Vec3, Vec3) {
        places.fold((Vec3::MAX, Vec3::MIN), |(low, high), (p, half)| {
            (low.min(p - half), high.max(p + half))
        })
    }

    /// The solid body is the drawn one: it reaches no further, and what is
    /// drawn lies near it, but for spines, hair and feathers.
    #[test]
    fn the_body_is_the_one_that_is_drawn() {
        for (name, b) in all() {
            let drawn = box_of(b.corners.iter().map(|c| (c.at, 0.0)));
            let solid = box_of(
                b.solid
                    .iter()
                    .flat_map(|r| [0, 1].map(|n| (r.ends[n], r.half[n]))),
            );
            let out = (drawn.0 - solid.0).max(solid.1 - drawn.1).max_element();
            let size = (drawn.1 - drawn.0).max_element();
            let mut off: Vec<f32> = b
                .corners
                .iter()
                .filter(|c| !matches!(c.hide, Hide::Horn | Hide::Coat | Hide::Quill))
                .map(|c| {
                    b.solid
                        .iter()
                        .map(|r| {
                            let (on, own) = r.nearest(c.at);
                            on.distance(c.at) - own
                        })
                        .fold(f32::MAX, f32::min)
                })
                .collect();
            off.sort_by(f32::total_cmp);
            let most = off[off.len() * 9 / 10];
            println!(
                "{name}: {} rods, {:.0} cm past the drawing, nine in ten within {:.0} cm of {size:.1} m",
                b.solid.len(),
                out * 100.0,
                most * 100.0
            );
            assert!(b.solid.len() < 90, "{name}");
            assert!(out < 0.03 * size, "{name}");
            assert!(most < 0.05 * size, "{name}");
        }
    }

    /// It would not fall over, and no limb of it passes through the rest.
    #[test]
    fn it_can_stand_so() {
        for (name, b) in standing() {
            let (weight, feet) = b.balance();
            let (low, high) = box_of(feet.iter().map(|p| (*p, 0.02)));
            let deep = b.crosses_itself();
            println!("{name}: weight at {weight:.2}, feet from {low:.2} to {high:.2}, {deep:.3} m");
            assert!(!feet.is_empty(), "{name}");
            assert!(weight.x > low.x && weight.x < high.x, "{name}");
            assert!(weight.z > low.z && weight.z < high.z, "{name}");
            assert!(deep < 0.02, "{name}");
        }
    }

    /// Whoever walks at a beast from any side is stopped at its skin, however
    /// the beast is turned; and two beasts do not stand in each other.
    #[test]
    fn nobody_walks_through_it() {
        let stands = Stands {
            at: Vec3::new(40.0, 3.0, -7.0),
            turn: Quat::from_rotation_y(0.9),
        };
        for (name, b) in standing() {
            let middle = stands.place(b.balance().0);
            for n in 0..16 {
                let turn = n as f32 * std::f32::consts::TAU / 16.0;
                let way = Vec3::new(turn.cos(), 0.0, turn.sin());
                let mut p = middle - way * 12.0;
                for _ in 0..600 {
                    let next = b.walks(stands, p, way * 0.02, 0.25);
                    // Never in it, and never thrown.
                    assert!(b.pushes(stands, next, 0.25).is_none(), "{name}");
                    assert!(next.distance(p) < 0.30, "{name}");
                    p = next;
                }
                let aside = (p - middle) - way * (p - middle).dot(way);
                let far = (p - middle).dot(way);
                assert!(
                    far < 0.0 || aside.length() > 0.10,
                    "{name}: straight through from {turn}"
                );
            }
            assert!(
                b.pushes(stands, middle + Vec3::X * 20.0, 0.25).is_none(),
                "{name}"
            );
            // The same beast, put half into it.
            let mut other = Stands {
                at: stands.at + Vec3::new(0.3, 0.0, 0.2),
                ..stands
            };
            let mut steps = 0;
            while let Some(push) = b.bumps(stands, &b, other) {
                other.at += push * 1.02 + push.normalize_or(Vec3::X) * 0.001;
                steps += 1;
                assert!(steps < 60, "{name} does not come free");
            }
            println!(
                "{name}: free after {steps} pushes, {:.2} m off",
                other.at.distance(stands.at)
            );
        }
    }
}
