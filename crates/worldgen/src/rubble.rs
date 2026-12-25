//! The great rocks of the belt, each known by its number.
//!
//! The belt of rubble is not a backdrop. Its great rocks are things: each
//! has a number, a width, a stuff it is made of, a path of its own and a
//! day on which it leaves, if it ever does. What is drawn as a glint in the
//! belt is one of these, and when one falls it is gone from the sky.
//!
//! **Where they are.** Rubble strewn all the way round the green moon's
//! path does not stay there: the green moon and the follower sweep it up or
//! throw it out within years (`docs/research/what-falls.md`, "This world's
//! own sky": half of it is gone in about two years). What was still there
//! after two hundred years stood in two swarms on that path: one about 59
//! degrees behind the green moon, where the world's pull and the moon's
//! balance, and one about 90 degrees ahead of it. The balancing place ahead
//! is taken by the follower, which keeps its own neighbourhood clear and
//! so pushes that swarm on. Each rock swings slowly to and fro about its
//! swarm's middle.
//!
//! **How many of which size.** Rubble that has ground itself down by
//! knocking together has a known make-up: for each rock of a width there
//! are about 5.7 of half that width. The greatest is set; the rest follow.
//!
//! **By formula.** A rock's place at any moment is worked out from its
//! numbers, without stepping (rule 4). So is the list of what leaves in any
//! stretch of time. A rock is given a body to look at only by whoever needs
//! one, which is when it meets the air.
//!
//! Left out: rocks pulling on each other; the slow change of a path over
//! the Ages; rocks breaking one another (planned: a dated list, as leaving
//! is); everything smaller than [`LISTED_FROM`], which is told by number
//! and not by name (see [`Rubble::smaller`]).

pub mod body;
pub mod matter;

use crate::falls::Fall;
use crate::heavens::Heavens;
use crate::seed::{Subsystem, derive, mix};
use body::{Make, Worn};
use glam::DVec3;
use matter::Origin;
use std::f64::consts::TAU;

/// Metres: the width of the greatest rock of the belt.
pub const GREATEST: f64 = 12_000.0;
/// Metres: rocks from this width up are listed one by one. From about here
/// a rock shows to the naked eye as a faint star.
pub const LISTED_FROM: f64 = 1_000.0;
/// How steeply numbers rise as width falls: so many times more rocks for
/// each halving are `2^SLOPE`. 2.5 is what rubble that grinds itself has.
pub const SLOPE: f64 = 2.5;
/// Share of the listed rocks that stand in the swarm behind the green
/// moon: 14 of the 23 grains that lasted.
pub const BEHIND: f64 = 0.6;
/// Degrees ahead of the green moon where each swarm's middle stands, and
/// the widest swing to either side of it, as the grains that lasted stood.
const SWARM_BEHIND: (f64, f64) = (-59.0, 12.0);
const SWARM_AHEAD: (f64, f64) = (90.0, 13.0);
/// Years a listed rock stays, on average, before something works it loose.
/// The swarms are where rubble can stay for the Ages, so this is long.
pub const STAYS: f64 = 1.0e8;
/// Of every hundred rocks, how many are of the old moon's crust, of the
/// seam where its stone met its iron, and of its iron heart. The rest are
/// of the stone between. A setting: by room alone the heart would be one
/// in a hundred, but iron outlasts stone in the grinding.
const OF_CRUST: f64 = 0.10;
const OF_SEAM: f64 = 0.02;
const OF_CORE: f64 = 0.04;

/// Where a rock that leaves the belt ends. The shares are those of rubble
/// followed through 200 years among this world's moons: 321 grains that
/// left, of 380.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Thrown out of the world's reach. It goes round the sun from then on.
    FlungOut,
    /// Onto a moon: its number in the family, greatest first.
    Moon(usize),
    /// Onto the world.
    World,
}

/// Of each thousand rocks that leave: how many end where.
const ENDS: [(End, u32); 6] = [
    (End::FlungOut, 452),
    (End::Moon(2), 271),
    (End::Moon(0), 218),
    (End::Moon(1), 37),
    (End::World, 19),
    (End::Moon(3), 3),
];

/// A place over the equator, in the frame the moons are told in: where a
/// rock is called down when nothing says where.
pub const OVER_THE_EQUATOR: DVec3 = DVec3::X;

/// A rock that was brought down in play, and when: years from today. What
/// the running world must keep so that the rock stays gone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Called {
    pub number: u32,
    pub when: f64,
}

/// One great rock.
#[derive(Clone, Copy, Debug)]
pub struct Rock {
    /// Its number: 1 is the greatest. A number is never given twice.
    pub number: u32,
    /// Metres across.
    pub width: f64,
    /// Which part of the old moon it is a piece of. What it holds follows
    /// from that and its number ([`matter::contents`]).
    pub origin: Origin,
    /// The number its body and its contents are made from.
    pub seed: u64,
    /// Radians ahead of the green moon where its swarm's middle stands;
    /// below nothing for the swarm behind.
    pub middle: f64,
    /// Radians by which it swings to either side of that, and where in
    /// its swing it is when the clock reads zero.
    pub swing: f64,
    pub swing_start: f64,
    /// How oval its path is, and where on its oval it starts.
    pub oval: f64,
    pub oval_start: f64,
    /// Radians by which its path tilts out of the belt's plane, and where
    /// it rises through it.
    pub tilt: f64,
    pub tilt_start: f64,
    /// Hours for one tumble: how fast it glints.
    pub tumble: f64,
    /// Years from today when it leaves the belt, and where it ends; `None`
    /// for one that stays beyond any time worth asking for.
    pub leaves: Option<(f64, End)>,
}

impl Rock {
    /// What its body is made from: as it drifts in the belt.
    pub fn make(&self) -> Make {
        Make {
            seed: self.seed,
            width: self.width,
            origin: self.origin,
            worn: Worn::Space,
        }
    }

    /// Kilograms.
    pub fn mass(&self) -> f64 {
        self.make().mass()
    }

    /// Whether it is still in the belt at a moment, in years from today.
    pub fn there(&self, years: f64) -> bool {
        self.leaves.is_none_or(|(when, _)| years < when)
    }
}

/// A number from 0 to 1 that belongs to a rock and a purpose.
fn dice(seed: u64, number: u32, purpose: u64) -> f64 {
    let bits = mix(seed ^ (u64::from(number) << 8) ^ purpose.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    (bits >> 11) as f64 / (1u64 << 53) as f64
}

/// The belt's great rocks.
#[derive(Clone, Debug)]
pub struct Rubble {
    pub rocks: Vec<Rock>,
    /// Seconds for one swing of a rock about its swarm's middle.
    pub swing_time: f64,
}

impl Rubble {
    /// The rocks of a world's belt. The same world always has the same.
    pub fn of(heavens: &Heavens) -> Self {
        let seed = derive(heavens.settings.seed, Subsystem::Falls, 0);
        let Some(green) = heavens.moons.first() else {
            return Self {
                rocks: Vec::new(),
                swing_time: 0.0,
            };
        };
        // A rock in a swarm swings about its middle in a time that follows
        // from how heavy the moon is against the world: the month over the
        // root of 27/4 of that share.
        let world =
            heavens.settings.gravity * heavens.settings.planet_radius.powi(2) / crate::gravity::G;
        let swing_time = green.orbit.period() / (6.75 * green.mass / world).sqrt();

        let count = (GREATEST / LISTED_FROM).powf(SLOPE).floor() as u32;
        let rocks = (1..=count)
            .map(|number| {
                let d = |purpose| dice(seed, number, purpose);
                // The n-th greatest rock, by the rule of numbers, a little
                // uneven so that no two are alike.
                let width =
                    (GREATEST * f64::from(number).powf(-1.0 / SLOPE) * (0.94 + 0.12 * d(1)))
                        .max(LISTED_FROM);
                let origin = match d(2) {
                    x if x < OF_CORE => Origin::Core,
                    x if x < OF_CORE + OF_SEAM => Origin::Seam,
                    x if x < OF_CORE + OF_SEAM + OF_CRUST => Origin::Crust,
                    _ => Origin::Mantle,
                };
                let (middle, widest) = if d(3) < BEHIND {
                    SWARM_BEHIND
                } else {
                    SWARM_AHEAD
                };
                // How long it stays: most outlast any stretch of play.
                let stays = -STAYS * (1.0 - d(9)).ln();
                let mut pick = (d(10) * 1000.0) as u32;
                let end = ENDS
                    .iter()
                    .find(|(_, share)| {
                        let here = pick < *share;
                        pick = pick.saturating_sub(*share);
                        here
                    })
                    .map_or(End::FlungOut, |e| e.0);
                Rock {
                    number,
                    width,
                    origin,
                    seed: mix(seed ^ u64::from(number).wrapping_mul(0xd1b5_4a32_d192_ed03)),
                    middle: middle.to_radians(),
                    // More would bring it within reach of a moon.
                    swing: (1.5 + (widest - 1.5) * d(4)).to_radians(),
                    swing_start: TAU * d(5),
                    oval: 0.04 * d(6),
                    oval_start: TAU * d(7),
                    tilt: (2.5 * d(8)).to_radians(),
                    tilt_start: TAU * d(11),
                    // As its body turns: one rule for a rock in the belt
                    // and for the same rock when it falls.
                    tumble: Make {
                        seed: mix(seed ^ u64::from(number).wrapping_mul(0xd1b5_4a32_d192_ed03)),
                        width,
                        origin,
                        worn: Worn::Space,
                    }
                    .turns_in()
                        / 3600.0,
                    leaves: Some((stays, end)),
                }
            })
            .collect();
        Self { rocks, swing_time }
    }

    /// Where a rock is at a moment: metres from the world's middle, in the
    /// frame the moons are told in. `clock` is in seconds, as for
    /// [`Heavens::at`].
    ///
    /// The simplest true way: the rock keeps the green moon's month, stands
    /// ahead of it by its swarm's place and its swing, and goes a little in
    /// and out and up and down about that by its own oval and tilt. Left
    /// out: that a swing is not quite even, and wider on the far side.
    pub fn place(&self, heavens: &Heavens, rock: &Rock, clock: f64) -> DVec3 {
        let Some(green) = heavens.moons.first() else {
            return DVec3::ZERO;
        };
        let [toward, axis, across] = green.orbit.axes;
        let month = green.orbit.mean_motion;
        let swing = rock.swing * (TAU * clock / self.swing_time + rock.swing_start).sin();
        let along = green.orbit.start + month * clock + rock.middle + swing;
        // An oval path, seen from one that goes evenly: nearer and farther
        // by its ovalness, and ahead and behind by twice that.
        let turn = month * clock + rock.oval_start;
        let out = green.orbit.a * (1.0 - rock.oval * turn.cos());
        let angle = along + 2.0 * rock.oval * turn.sin();
        let up = out * rock.tilt.sin() * (month * clock + rock.tilt_start).sin();
        (toward * angle.cos() + across * angle.sin()) * out + axis * up
    }

    /// The rocks that are in the belt at a moment, in years from today.
    pub fn there(&self, years: f64) -> impl Iterator<Item = &Rock> {
        self.rocks.iter().filter(move |r| r.there(years))
    }

    /// What leaves the belt between two moments, in years from today, in
    /// the order it leaves.
    pub fn leaving(&self, from: f64, to: f64) -> Vec<(f64, &Rock, End)> {
        let mut list: Vec<(f64, &Rock, End)> = self
            .rocks
            .iter()
            .filter_map(|r| r.leaves.map(|(when, end)| (when, r, end)))
            .filter(|(when, _, _)| *when >= from && *when < to)
            .collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        list
    }

    /// Metres per second: how fast a rock let fall from the belt meets the
    /// world's air. Its path has its far end at the belt and its near end
    /// at the ground.
    pub fn lands_at(heavens: &Heavens) -> f64 {
        let s = &heavens.settings;
        let world = s.gravity * s.planet_radius.powi(2) / crate::gravity::G;
        let belt = heavens.moons.first().map_or(s.planet_radius, |m| m.orbit.a);
        (crate::gravity::G * world * (2.0 / s.planet_radius - 2.0 / (belt + s.planet_radius)))
            .sqrt()
    }

    /// The rocks that fall onto the world of themselves between two
    /// moments, in years from today, each as a row of the list of what
    /// falls. Where and how each arrives is as rubble did that was
    /// followed from the belt to the world: slowly, mostly at a shallow
    /// slant, mostly near the equator and flying east.
    pub fn falls(&self, heavens: &Heavens, from: f64, to: f64) -> Vec<Fall> {
        self.leaving(from, to)
            .into_iter()
            .filter(|(_, _, end)| *end == End::World)
            .map(|(when, rock, _)| {
                let d = |purpose| dice(rock.seed, rock.number, purpose);
                // Degrees from the equator: most within 13, few beyond 40.
                let north = 46.0 * d(21).powi(3) * if d(22) < 0.5 { -1.0 } else { 1.0 };
                let east = TAU * d(23);
                let (ns, nc) = north.to_radians().sin_cos();
                // In the moons' frame the world's axis is `Y`.
                let over = DVec3::new(nc * east.cos(), ns, nc * east.sin());
                // Seven in nine fly east, give or take; the rest any way.
                let heading = if d(24) < 0.78 {
                    (90.0 + 60.0 * (d(25) - 0.5)).to_radians()
                } else {
                    TAU * d(25)
                };
                // From 6 degrees up; half under 22; one in nine steep.
                let slant = if d(26) < 0.89 {
                    6.0 + 30.0 * d(27).powf(1.3)
                } else {
                    40.0 + 30.0 * d(27)
                };
                Fall {
                    rock: Some(rock.number),
                    when,
                    over,
                    heading,
                    slant: slant.to_radians(),
                    speed: Self::lands_at(heavens) * (0.985 + 0.02 * d(28)),
                    make: rock.make(),
                }
            })
            .collect()
    }

    /// A rock brought down by something that happens in play: at a moment,
    /// over a place, flying a way, at a slant. This is the door for an
    /// event. `None` if there is no such rock or it has left the belt by
    /// then. The rock is gone from the belt from that moment: whoever
    /// called it keeps the call ([`Called`]) with the world.
    pub fn call(
        &self,
        heavens: &Heavens,
        number: u32,
        when: f64,
        over: DVec3,
        heading: f64,
        slant: f64,
    ) -> Option<(Fall, Called)> {
        let rock = self
            .rocks
            .iter()
            .find(|r| r.number == number && r.there(when))?;
        Some((
            Fall {
                rock: Some(number),
                when,
                over: over.normalize(),
                heading,
                slant,
                speed: Self::lands_at(heavens),
                make: rock.make(),
            },
            Called { number, when },
        ))
    }

    /// A rock of the belt too small to be listed, by the same rules as the
    /// listed ones: so many metres across, and which of the many of that
    /// size it is. For a fall in play that is to be watched and lived
    /// through: the listed rocks are a kilometre and more.
    pub fn loose(&self, heavens: &Heavens, width: f64, which: u64) -> Make {
        let seed = mix(derive(heavens.settings.seed, Subsystem::Falls, 1)
            ^ which.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let d = (mix(seed ^ 2) >> 11) as f64 / (1u64 << 53) as f64;
        let origin = match d {
            x if x < OF_CORE => Origin::Core,
            x if x < OF_CORE + OF_SEAM => Origin::Seam,
            x if x < OF_CORE + OF_SEAM + OF_CRUST => Origin::Crust,
            _ => Origin::Mantle,
        };
        Make {
            seed,
            width,
            origin,
            worn: Worn::Space,
        }
    }

    /// The rocks in the belt at a moment, less those that were called down
    /// before it.
    pub fn there_but<'a>(
        &'a self,
        years: f64,
        called: &'a [Called],
    ) -> impl Iterator<Item = &'a Rock> {
        self.there(years).filter(move |r| {
            !called
                .iter()
                .any(|c| c.number == r.number && c.when <= years)
        })
    }

    /// How many rocks of at least a width the belt holds, by the rule of
    /// numbers: the listed ones and those too small to list alike.
    pub fn smaller(width: f64) -> f64 {
        (GREATEST / width).powf(SLOPE)
    }

    /// Kilograms: the listed rocks together.
    pub fn mass(&self) -> f64 {
        self.rocks.iter().map(Rock::mass).sum()
    }

    /// For a person to read: what the belt holds, and its greatest rocks.
    pub fn page(&self) -> String {
        let mut text = String::from("\nTHE GREAT ROCKS OF THE BELT\n");
        let row = |what: &str, value: String| format!("  {what:<66}{value:>14}\n");
        text.push_str(&row(
            "Listed one by one, each with its number",
            self.rocks.len().to_string(),
        ));
        text.push_str(&row(
            "Listed from a width of (m)",
            format!("{LISTED_FROM:.0}"),
        ));
        let behind = self.rocks.iter().filter(|r| r.middle < 0.0).count();
        text.push_str(&row(
            "In the swarm behind the green moon",
            behind.to_string(),
        ));
        text.push_str(&row(
            "In the swarm ahead of it, beyond the follower",
            (self.rocks.len() - behind).to_string(),
        ));
        text.push_str(&row(
            "Their weight together (kg)",
            format!("{:.3e}", self.mass()),
        ));
        text.push_str(&row(
            "Days for one swing about a swarm's middle",
            format!("{:.1}", self.swing_time / 86_400.0),
        ));
        text.push_str("  Too small to list, by the rule of numbers:\n");
        for width in [300.0, 100.0, 30.0, 10.0] {
            text.push_str(&row(
                &format!("    rocks of {width:.0} m and more"),
                format!("{:.0}", Self::smaller(width)),
            ));
        }
        text.push_str("  The twelve greatest:\n");
        for r in self.rocks.iter().take(12) {
            text.push_str(&row(
                &format!(
                    "    Rock {}: {}, {}",
                    r.number,
                    r.origin.name(),
                    if r.middle < 0.0 { "behind" } else { "ahead" }
                ),
                format!("{:.1} km", r.width / 1000.0),
            ));
        }
        text
    }

    /// One line for each rock, for a tool to read.
    pub fn data(&self) -> String {
        let mut text = String::from(
            "# The great rocks of the belt. Each line: number, metres across, its part of the old moon,\n\
             # degrees ahead of the green moon (its swarm's middle), degrees of swing,\n\
             # ovalness, degrees of tilt, hours to a tumble, years until it leaves, where it ends.\n",
        );
        for r in &self.rocks {
            let (when, end) = r.leaves.map_or((f64::INFINITY, "stays".into()), |(w, e)| {
                (
                    w,
                    match e {
                        End::FlungOut => "flung out".to_string(),
                        End::World => "the world".to_string(),
                        End::Moon(i) => format!("moon {}", i + 1),
                    },
                )
            });
            text.push_str(&format!(
                "{} {:.0} {:?} {:.0} {:.1} {:.4} {:.2} {:.1} {:.3e} {}\n",
                r.number,
                r.width,
                r.origin,
                r.middle.to_degrees(),
                r.swing.to_degrees(),
                r.oval,
                r.tilt.to_degrees(),
                r.tumble,
                when,
                end
            ));
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heavens::{FAMILY, MoonSettings, Settings};

    fn heavens(seed: u64) -> Heavens {
        let settings = Settings {
            seed,
            day: 86_164.1,
            year: 365.25 * 86_400.0,
            tilt: 23.44f64.to_radians(),
            planet_radius: 6_371_000.0,
            gravity: crate::gravity::EARTH,
            sun_distance: crate::gravity::orbit(1.989e30, 365.25 * 86_400.0),
            sun_radius: 6.957e8,
            sun_mass: 1.989e30,
            tide_strength: 1.0,
            moon: MoonSettings {
                radius: 1_737_400.0,
                density: 3344.0,
                distance: 210_000_000.0,
                family: FAMILY.to_vec(),
            },
        };
        Heavens::new(settings, DVec3::new(0.62, 0.24, 0.75))
    }

    #[test]
    fn the_same_world_has_the_same_rocks_and_another_has_others() {
        let a = Rubble::of(&heavens(1));
        let b = Rubble::of(&heavens(1));
        let c = Rubble::of(&heavens(2));
        assert_eq!(a.data(), b.data());
        assert_ne!(a.data(), c.data());
    }

    #[test]
    fn numbers_follow_the_rule_of_sizes() {
        let r = Rubble::of(&heavens(1));
        // About 500 from a kilometre up, the greatest near twelve.
        assert_eq!(r.rocks.len(), 498);
        assert!(r.rocks[0].width > 11_000.0 && r.rocks[0].width < 13_000.0);
        assert!(r.rocks.iter().all(|k| k.width >= LISTED_FROM));
        // Halving the width gives 2^2.5 times as many, within a fifth.
        let wider = |w: f64| r.rocks.iter().filter(|k| k.width >= w).count() as f64;
        let ratio = wider(2_000.0) / wider(4_000.0);
        assert!((ratio / 2f64.powf(SLOPE) - 1.0).abs() < 0.2, "{ratio}");
        // Numbers are their own.
        assert!(r.rocks.windows(2).all(|w| w[0].number < w[1].number));
    }

    #[test]
    fn rocks_keep_to_their_swarms_and_clear_of_the_moons() {
        let h = heavens(1);
        let r = Rubble::of(&h);
        let green = &h.moons[0];
        let follower = &h.moons[2];
        // How far the green moon's pull holds against the world's.
        let world = h.settings.gravity * h.settings.planet_radius.powi(2) / crate::gravity::G;
        let reach = green.orbit.a * (green.mass / (3.0 * world)).cbrt();
        // Through four swings, at steps of half a day.
        let steps = (4.0 * r.swing_time / 43_200.0) as usize;
        for rock in r.rocks.iter().step_by(7) {
            for i in 0..steps {
                let clock = i as f64 * 43_200.0;
                let at = r.place(&h, rock, clock);
                // On the green moon's path, within a twentieth.
                assert!((at.length() / green.orbit.a - 1.0).abs() < 0.05);
                // Never within three times a moon's reach.
                let g = (at - green.orbit.at(clock)).length();
                let f = (at - follower.orbit.at(clock)).length();
                assert!(g > 3.0 * reach, "rock {} near the green moon", rock.number);
                let follows = follower.orbit.a * (follower.mass / (3.0 * world)).cbrt();
                assert!(f > 2.5 * follows, "rock {} near the follower", rock.number);
            }
        }
    }

    #[test]
    fn a_rock_is_where_it_was_whoever_asks_and_in_whatever_order() {
        let h = heavens(1);
        let r = Rubble::of(&h);
        let rock = &r.rocks[40];
        let late = r.place(&h, rock, 9.0e8);
        let early = r.place(&h, rock, 1.0e3);
        assert_eq!(late, r.place(&h, rock, 9.0e8));
        assert_eq!(early, r.place(&h, rock, 1.0e3));
        // And it moves: about a turn of the world in a month.
        let month = h.moons[0].orbit.period();
        let half = r.place(&h, rock, 1.0e3 + 0.5 * month);
        assert!(early.normalize().dot(half.normalize()) < -0.8);
    }

    #[test]
    fn what_leaves_is_gone_from_then_on_and_few_leave_soon() {
        let r = Rubble::of(&heavens(1));
        // In a thousand years of play, next to nothing.
        assert!(r.leaving(0.0, 1.0e3).len() <= 1);
        // In the Ages, most of it, and in the shares that were found.
        let all = r.leaving(0.0, f64::INFINITY);
        assert_eq!(all.len(), r.rocks.len());
        let (when, first, _) = all[0];
        assert!(first.there(when - 1.0));
        assert!(!first.there(when + 1.0));
        assert_eq!(r.there(when + 1.0).count(), r.rocks.len() - 1);
        let on_world = all.iter().filter(|x| x.2 == End::World).count();
        assert!(on_world <= 25, "{on_world} of {} onto the world", all.len());
        let flung = all.iter().filter(|x| x.2 == End::FlungOut).count() as f64;
        assert!((flung / all.len() as f64 - 0.452).abs() < 0.08);
    }

    #[test]
    fn the_listed_rocks_weigh_what_a_small_moon_weighs() {
        // Far less than what the old moon lost: see the research.
        let m = Rubble::of(&heavens(1)).mass();
        assert!(m > 1.0e15 && m < 2.0e16, "{m:e}");
    }

    #[test]
    fn a_rock_called_down_is_a_fall_and_is_gone_from_the_belt() {
        let h = heavens(1);
        let r = Rubble::of(&h);
        let (fall, called) = r
            .call(&h, 7, 2.5, DVec3::new(0.3, 0.1, 0.9), 1.6, 0.4)
            .expect("rock 7 is in the belt");
        assert_eq!(fall.rock, Some(7));
        assert_eq!(fall.make.width, r.rocks[6].width);
        assert!((fall.over.length() - 1.0).abs() < 1e-12);
        // As slow as anything can arrive.
        assert!(
            fall.speed > 10_800.0 && fall.speed < 11_200.0,
            "{}",
            fall.speed
        );
        // Before the call it is there, after it is not, and it cannot be
        // called twice.
        let kept = [called];
        assert_eq!(r.there_but(2.0, &kept).count(), r.rocks.len());
        assert_eq!(r.there_but(3.0, &kept).count(), r.rocks.len() - 1);
        assert!(r.there_but(3.0, &kept).all(|k| k.number != 7));
        // Its body is its own, the same on every asking.
        assert_eq!(fall.body(2).as_obj(), fall.body(2).as_obj());
        assert!(r.call(&h, 9_999, 1.0, DVec3::X, 0.0, 0.5).is_none());
    }

    #[test]
    fn rocks_that_fall_of_themselves_come_as_rubble_from_the_belt_does() {
        let h = heavens(1);
        let r = Rubble::of(&h);
        let falls = r.falls(&h, 0.0, f64::INFINITY);
        assert!(!falls.is_empty());
        for f in &falls {
            assert!(f.speed > 10_700.0 && f.speed < 11_200.0);
            assert!(f.slant.to_degrees() >= 6.0 && f.slant.to_degrees() <= 70.0);
            assert!(f.over.y.abs() < 0.73);
            assert!((f.over.length() - 1.0).abs() < 1e-9);
        }
        // The same world, the same falls.
        let again = r.falls(&h, 0.0, f64::INFINITY);
        assert!(
            falls
                .iter()
                .zip(&again)
                .all(|(a, b)| a.when == b.when && a.over == b.over)
        );
    }
}
