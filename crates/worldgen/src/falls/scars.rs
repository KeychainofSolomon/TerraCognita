//! The holes that falls leave in the ground: their shape, and the list of
//! them that a world keeps.
//!
//! A crater is a stamp: a formula for a shape, set on the ground at the
//! moment of the fall, as a volcano's mountain is ([`crate::volcano`]).
//! The world's ground adds the stamps of every fall that has happened by
//! the moment asked for, so a crater is there from its fall on and not
//! before, on every copy of the world and whoever asks.
//!
//! **The shape** ([`Crater::shape`]). A small crater is a bowl with a
//! raised rim. A wider one has slid in on itself: a flat floor, walls in
//! steps, and a hill in the middle where the floor sprang back; wider
//! still, a ring of hills half as wide as the rim in place of the one.
//! Around any of them the thrown rock lies as a blanket that thins with
//! the cube of the distance, thicker ahead of a slanting fall than behind.
//!
//! **In play.** A fall that happens while the world runs adds its stamp
//! here ([`Fallen::add`]) and says where the ground has changed
//! ([`Fallen::take_changed`]), by the same door through which running
//! lava says so: whoever draws the ground makes it anew there.
//!
//! Left out: wear by rain and time (an old crater is as sharp as a new
//! one: step F4); a long hole from a grazing fall; rays and the small
//! craters of thrown blocks; the melt as a body of its own (it glows, by
//! [`Fallen::heat`], and is not a liquid).

use super::Crater;
use crate::field::Field;
use glam::DVec3;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, RwLock};

/// How many times its own half-width a crater's stamp reaches: beyond,
/// the blanket is thinner than a two-hundredth of the rim.
const REACH: f64 = 6.0;
const YEAR: f64 = 31_557_600.0;

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Crater {
    /// Metres by which the ground stands higher (or, below nothing, lower)
    /// than before the fall, at a distance from the crater's middle.
    /// `ahead` says where round the crater: 1 straight ahead of the fall,
    /// -1 straight behind, 0 to either side.
    pub fn shape(&self, away: f64, ahead: f64) -> f64 {
        let half = self.width / 2.0;
        let x = away / half;
        if x >= REACH {
            return 0.0;
        }
        // The floor lies this far under the old ground; the rim stands
        // over it, the same all round: it is ground pushed up, not thrown.
        let floor = -(self.depth - self.rim);
        let rim = self.rim;
        if x >= 1.0 {
            // The blanket of thrown rock, thicker ahead of a slanting fall
            // than behind it, fading to nothing at its reach.
            let thrown = 1.0 + self.ahead * ahead.clamp(-1.0, 1.0) * smooth((x - 1.0) / 0.5);
            return rim / (x * x * x) * thrown * smooth((REACH - x) / 1.0);
        }
        if self.bowl {
            return floor + (rim - floor) * x * x;
        }
        // A floor, then walls that rise in three steps.
        let mut h = floor;
        if x > 0.55 {
            let t = (x - 0.55) / 0.45 * 3.0;
            // Each step a steep rise and then a level bench, where a slab of
            // the wall slid down and came to rest.
            let step = (t.floor() + smooth(t.fract() / 0.55)).min(3.0) / 3.0;
            h += (rim - floor) * step;
        }
        if self.ring {
            // A ring of hills half as wide as the rim.
            h += 0.3 * -floor * (-((x - 0.5) / 0.09).powi(2)).exp();
        } else if x < 0.22 {
            // One hill in the middle, where the floor sprang back.
            let t = 1.0 - (x / 0.22).powi(2);
            h += 0.45 * -floor * t * t;
        }
        h
    }

    /// The crater's shape in plain words: a cut through it along the way
    /// the body flew.
    pub fn page(&self) -> String {
        use std::fmt::Write;
        let mut t = String::from("\nA CUT THROUGH THE HOLE, ALONG THE WAY IT FLEW\n");
        let _ = writeln!(
            t,
            "  {}.",
            if self.bowl {
                "A plain bowl with a raised rim"
            } else if self.ring {
                "A flat floor, walls in steps, and a ring of hills half as wide as the rim"
            } else {
                "A flat floor, walls in steps, and a hill in the middle"
            }
        );
        let _ = writeln!(
            t,
            "    from the middle      behind the fall    ahead of the fall"
        );
        let half = self.width / 2.0;
        for x in [0.0, 0.2, 0.4, 0.6, 0.8, 1.0, 1.25, 1.5, 2.0, 3.0, 5.0] {
            let km = x * half / 1000.0;
            let _ = writeln!(
                t,
                "    {:>8.2} km {:>18.0} m {:>18.0} m{}",
                km,
                self.shape(x * half, -1.0),
                self.shape(x * half, 1.0),
                if x == 1.0 { "   the rim" } else { "" }
            );
        }
        let _ = writeln!(
            t,
            "  Melted rock lies {:.1} m thick on its floor and glows for {}.",
            self.melt_lies(),
            if self.cools_in() >= 1.0 {
                format!("{:.0} years", self.cools_in())
            } else {
                format!("{:.0} days", self.cools_in() * 365.25)
            }
        );
        t
    }

    /// Metres: how thick the sheet of melted rock lies on the floor.
    pub fn melt_lies(&self) -> f64 {
        let floor = std::f64::consts::PI * (0.5 * self.width / 2.0).powi(2);
        self.melt / floor
    }

    /// Years the melt on its floor takes to cool: a sheet cools from its
    /// faces inward, so in the measure of its thickness squared.
    pub fn cools_in(&self) -> f64 {
        self.melt_lies().powi(2) / 1.0e-6 / YEAR
    }
}

/// One crater on a world.
#[derive(Clone, Copy, Debug)]
pub struct Scar {
    /// Its middle: a direction from the world's middle.
    pub at: DVec3,
    /// The way the body was flying when it struck: a direction along the
    /// ground there.
    pub course: DVec3,
    /// Years from today when it was dug.
    pub when: f64,
    pub crater: Crater,
    /// The number of the belt's rock that dug it, if it was one.
    pub rock: Option<u32>,
}

/// The craters of a world, shared by every copy of it.
#[derive(Debug, Default)]
pub struct Fallen {
    scars: RwLock<Vec<Scar>>,
    /// How many there are: so that a world without craters, which is
    /// nearly every world nearly always, pays nothing to ask.
    count: AtomicUsize,
    /// Where the ground will have changed, and from when.
    changed: Mutex<Vec<(f64, DVec3, f64)>>,
}

impl Fallen {
    /// A fall has dug: its crater is on the world from its moment on.
    /// `radius` is the world's, in metres.
    pub fn add(&self, scar: Scar, radius: f64) {
        if let Ok(mut scars) = self.scars.write() {
            scars.push(scar);
            self.count.store(scars.len(), Ordering::Release);
        }
        if let Ok(mut changed) = self.changed.lock() {
            changed.push((scar.when, scar.at, REACH * scar.crater.width / 2.0 / radius));
        }
    }

    pub(crate) fn scars_so_far(&self) -> usize {
        self.count.load(Ordering::Acquire)
    }

    /// Every crater there is, whenever dug.
    pub fn scars(&self) -> Vec<Scar> {
        self.scars.read().map(|s| s.clone()).unwrap_or_default()
    }

    /// Where the ground has changed by a moment, in years from today,
    /// since this was last asked: middles and reaches, as angles. The same
    /// as running lava gives. A crater whose fall is still to come is kept
    /// back until its moment.
    pub fn take_changed(&self, years: f64) -> Vec<(DVec3, f64)> {
        if self.count.load(Ordering::Acquire) == 0 {
            return Vec::new();
        }
        let Ok(mut changed) = self.changed.lock() else {
            return Vec::new();
        };
        let (due, later): (Vec<_>, Vec<_>) = changed.drain(..).partition(|c| c.0 <= years);
        *changed = later;
        due.into_iter().map(|c| (c.1, c.2)).collect()
    }

    /// The craters that reach a place and were dug by a moment, each with
    /// the distance in metres from its middle and how far ahead of the
    /// fall the place lies (1 straight ahead, -1 behind).
    fn reaching(&self, direction: DVec3, radius: f64, years: f64) -> Vec<(Scar, f64, f64, DVec3)> {
        if self.count.load(Ordering::Acquire) == 0 {
            return Vec::new();
        }
        let Ok(scars) = self.scars.read() else {
            return Vec::new();
        };
        scars
            .iter()
            .filter(|s| s.when <= years)
            .filter_map(|s| {
                let to = direction - s.at;
                let away = to.length() * radius;
                if away >= REACH * s.crater.width / 2.0 {
                    return None;
                }
                let out = if away > 0.0 {
                    to / to.length()
                } else {
                    s.course
                };
                Some((*s, away, out.dot(s.course), out))
            })
            .collect()
    }

    /// What the craters add to the height of the ground at a place, at a
    /// moment in years from today, with how it changes from there.
    pub fn relief(&self, direction: DVec3, radius: f64, years: f64) -> Field {
        let mut sum = Field::constant(0.0);
        for (scar, away, ahead, out) in self.reaching(direction, radius, years) {
            let here = scar.crater.shape(away, ahead);
            // How it changes outward, taken over half a metre.
            let change = (scar.crater.shape(away + 0.5, ahead) - here) / 0.5;
            sum = sum
                + Field {
                    value: here,
                    slope: out * (radius * change),
                };
        }
        sum
    }

    /// How hot the ground is at a place from a fall, from 0 for cold rock
    /// to 1 for molten: the sheet of melt on a young crater's floor.
    pub fn heat(&self, direction: DVec3, radius: f64, years: f64) -> f32 {
        self.reaching(direction, radius, years)
            .into_iter()
            .filter(|(scar, away, _, _)| *away < 0.5 * scar.crater.width / 2.0)
            .map(|(scar, _, _, _)| {
                (-(years - scar.when) / scar.crater.cools_in().max(1e-9)).exp() as f32
            })
            .fold(0.0, f32::max)
    }

    /// Where the ground is new from a fall, in its hole or under the thick
    /// of its blanket: how many years ago the fall was.
    pub fn young(&self, direction: DVec3, radius: f64, years: f64) -> Option<f64> {
        self.reaching(direction, radius, years)
            .into_iter()
            .filter(|(scar, away, _, _)| *away < 2.0 * scar.crater.width / 2.0)
            .map(|(scar, _, _, _)| years - scar.when)
            .min_by(f64::total_cmp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::falls::dig;
    use crate::gravity::{EARTH, Pull};

    fn bowl() -> Crater {
        // Meteor Crater's fall.
        dig(
            3.7e8,
            7800.0,
            9_000.0,
            45f64.to_radians(),
            Pull(EARTH),
            false,
        )
    }

    fn great() -> Crater {
        dig(
            5.0e12,
            3344.0,
            17_000.0,
            45f64.to_radians(),
            Pull(EARTH),
            false,
        )
    }

    #[test]
    fn a_bowl_is_deepest_in_the_middle_highest_at_its_rim_and_fades_away() {
        let c = bowl();
        assert!(c.bowl);
        let half = c.width / 2.0;
        assert!((c.shape(0.0, 0.0) + (c.depth - c.rim)).abs() < 1e-9);
        assert!((c.shape(half, 0.0) - c.rim).abs() < 1e-6);
        // It rises all the way out to the rim, and falls from there on.
        let mut last = c.shape(0.0, 0.0);
        for i in 1..=100 {
            let h = c.shape(half * f64::from(i) / 100.0, 0.0);
            assert!(h >= last);
            last = h;
        }
        for i in 101..700 {
            let h = c.shape(half * f64::from(i) / 100.0, 0.0);
            assert!(h <= last + 1e-9 && h >= 0.0);
            last = h;
        }
        assert_eq!(c.shape(7.0 * half, 0.0), 0.0);
        // As the rule of the blanket has it, a crater's width out.
        assert!((c.shape(c.width, 0.0) / c.blanket(c.width) - 0.57).abs() < 0.45);
    }

    #[test]
    fn what_was_thrown_out_is_about_what_was_dug() {
        // Rock thrown out lies looser than it lay, so somewhat more comes
        // out than the hole holds; and not all of a rim is thrown rock.
        for c in [bowl(), great()] {
            let half = c.width / 2.0;
            let (mut dug, mut heaped) = (0.0, 0.0);
            let n = 6000;
            for i in 0..n {
                let r = (f64::from(i) + 0.5) / f64::from(n) * 6.0 * half;
                let ring = std::f64::consts::TAU * r * (6.0 * half / f64::from(n));
                let h = c.shape(r, 0.0);
                if h < 0.0 {
                    dug -= h * ring;
                } else {
                    heaped += h * ring;
                }
            }
            let share = heaped / dug;
            assert!(
                share > 0.3 && share < 3.0,
                "{share} for a crater {} m wide",
                c.width
            );
        }
    }

    #[test]
    fn a_wide_crater_has_a_flat_floor_stepped_walls_and_a_hill_or_a_ring() {
        let c = great();
        assert!(!c.bowl && !c.ring, "{}", c.width);
        let half = c.width / 2.0;
        let floor = -(c.depth - c.rim);
        // A flat floor between the hill and the walls.
        assert!((c.shape(0.3 * half, 0.0) - floor).abs() < 1e-9);
        assert!((c.shape(0.5 * half, 0.0) - floor).abs() < 1e-9);
        // The hill in the middle stands up from it and stays under the rim.
        let hill = c.shape(0.0, 0.0);
        assert!(hill > floor + 0.2 * -floor && hill < 0.0);
        // The walls rise in steps: there are level stretches on the way.
        let level = (0..200)
            .filter(|i| {
                let r = (0.56 + 0.43 * f64::from(*i) / 200.0) * half;
                (c.shape(r + 0.002 * half, 0.0) - c.shape(r, 0.0)).abs() < 0.0005 * -floor
            })
            .count();
        assert!(level > 10, "{level}");
        // Far wider, a ring of hills half as wide as the rim, and none in
        // the middle.
        let basin = dig(
            4.0e15,
            3344.0,
            20_000.0,
            60f64.to_radians(),
            Pull(EARTH),
            false,
        );
        assert!(basin.ring, "{}", basin.width);
        let h = basin.width / 2.0;
        assert!(
            basin.shape(0.5 * h, 0.0) > basin.shape(0.0, 0.0) + 0.1 * (basin.depth - basin.rim)
        );
    }

    #[test]
    fn a_slanting_fall_throws_ahead_and_one_from_straight_above_all_round() {
        let slant = dig(
            3.7e8,
            7800.0,
            9_000.0,
            20f64.to_radians(),
            Pull(EARTH),
            false,
        );
        let r = 0.8 * slant.width;
        assert!(slant.shape(r, 1.0) > 1.5 * slant.shape(r, -1.0));
        let down = dig(
            3.7e8,
            7800.0,
            9_000.0,
            90f64.to_radians(),
            Pull(EARTH),
            false,
        );
        assert!((down.shape(r, 1.0) - down.shape(r, -1.0)).abs() < 1e-9);
    }

    #[test]
    fn a_crater_is_on_the_world_from_its_fall_on_and_says_where_it_changed() {
        let fallen = Fallen::default();
        let radius = 6_371_000.0;
        let scar = Scar {
            at: DVec3::X,
            course: DVec3::NEG_Z,
            when: 5.0,
            crater: bowl(),
            rock: Some(3),
        };
        fallen.add(scar, radius);
        // Before the fall, nothing. After, a hole, with a slope that
        // leads down into it from the rim.
        assert_eq!(fallen.relief(DVec3::X, radius, 4.0).value, 0.0);
        let middle = fallen.relief(DVec3::X, radius, 6.0);
        assert!((middle.value + (scar.crater.depth - scar.crater.rim)).abs() < 1e-6);
        let on_wall = DVec3::new(1.0, 0.0, -0.3 * scar.crater.width / radius).normalize();
        let wall = fallen.relief(on_wall, radius, 6.0);
        assert!(wall.value < 0.0 && wall.value > middle.value);
        // Outward is uphill there: the slope points away from the middle.
        assert!(wall.slope.dot(on_wall - DVec3::X) > 0.0);
        // Far away, nothing.
        assert_eq!(fallen.relief(DVec3::Y, radius, 6.0).value, 0.0);
        // It says where the ground changed: not before the fall, and
        // then once.
        assert!(fallen.take_changed(4.0).is_empty());
        let changed = fallen.take_changed(6.0);
        assert_eq!(changed.len(), 1);
        assert!(changed[0].1 > 0.0 && changed[0].1 < 0.01);
        assert!(fallen.take_changed(7.0).is_empty());
    }

    /// The whole chain on a whole world: a rock of the belt is called down
    /// onto a place, and the ground there is a hole from then on.
    #[test]
    fn a_rock_called_down_onto_a_world_digs_its_ground() {
        use crate::falls::{Fall, Fate, Sky};
        use crate::rubble::body::{Make, Worn};
        use crate::rubble::matter::Origin;
        use crate::terrain::Planet;
        // A world of its own: craters are shared by every copy of a world.
        let world = Planet::new(4242, 6_371_000.0, 0.0, EARTH);
        // Somewhere on its land.
        let target = (0..4000)
            .map(|i| crate::rubble::body::way(9, i))
            .find(|d| world.ground(*d, 1000.0).value > 200.0)
            .expect("a world has land");
        let before = world.ground(target, 100.0).value;
        // A rock of 300 m, as slowly and shallowly as the belt sends them,
        // aimed to come down there, a year from today.
        let make = Make {
            seed: 5,
            width: 300.0,
            origin: Origin::Core,
            worn: Worn::Space,
        };
        let sky = Sky::of(world.pull());
        let fall = Fall::onto(
            make,
            None,
            11_000.0,
            1.0,
            target,
            1.2,
            25f64.to_radians(),
            world.pull(),
            sky,
            world.radius,
        );
        let story = world.strike(&fall, sky);
        assert!(
            matches!(story.fate, Fate::Strikes { .. }),
            "{:?}",
            story.fate
        );
        let crater = story.crater.expect("it digs");
        // It came down where it was aimed, within a tenth of its width.
        let scar = world.fallen().scars()[0];
        assert!(scar.at.angle_between(target) * world.radius < 0.1 * crater.width);
        // Today the ground is as it was. After the fall it is a hole
        // there, as deep as the crater is said to be.
        // A place on its floor, between the hill in its middle and its
        // walls.
        let floor = (scar.at + scar.course * (0.4 * crater.width / 2.0 / world.radius)).normalize();
        world.set_years(0.5);
        assert_eq!(world.ground(target, 100.0).value, before);
        let was = world.ground(floor, 100.0).value;
        assert!(world.fallen().take_changed(0.5).is_empty());
        world.set_years(1.5);
        let dug = was - world.ground(floor, 100.0).value;
        assert!(
            (dug - (crater.depth - crater.rim)).abs() < 0.02 * crater.depth,
            "{dug} of {}",
            crater.depth - crater.rim
        );
        // In its middle the floor has sprung up into a hill.
        assert!(!crater.bowl);
        assert!(
            world.ground(target, 100.0).value
                > world.ground(floor, 100.0).value - was + before + 50.0
        );
        // The floor glows with melt, and is new rock for what grows.
        assert!(world.heat(target) > 0.0);
        assert!(
            world
                .young_rock(target)
                .is_some_and(|(since, _)| (since - 0.5).abs() < 0.01)
        );
        // The ground says that it has changed, as lava's does.
        assert_eq!(world.fallen().take_changed(1.5).len(), 1);
        // A copy of the world has the same crater.
        let copy = world.with_sea(0.0);
        assert_eq!(
            copy.ground(target, 100.0).value,
            world.ground(target, 100.0).value
        );
    }

    #[test]
    fn a_young_crater_glows_and_is_new_ground_and_a_great_one_stays_hot_far_longer() {
        let fallen = Fallen::default();
        let radius = 6_371_000.0;
        let small = bowl();
        fallen.add(
            Scar {
                at: DVec3::X,
                course: DVec3::NEG_Z,
                when: 0.0,
                crater: small,
                rock: None,
            },
            radius,
        );
        assert!(fallen.heat(DVec3::X, radius, 0.0) > 0.99);
        assert!(fallen.heat(DVec3::X, radius, 50.0) < 0.01);
        assert_eq!(fallen.young(DVec3::X, radius, 30.0), Some(30.0));
        assert_eq!(fallen.young(DVec3::Y, radius, 30.0), None);
        // Metres of melt cool in days to years; a hundred metres in
        // centuries.
        assert!(small.cools_in() < 5.0, "{}", small.cools_in());
        let basin = dig(
            2.0e14,
            7800.0,
            11_000.0,
            20f64.to_radians(),
            Pull(EARTH),
            false,
        );
        assert!(basin.cools_in() > 50.0 * small.cools_in());
    }
}
