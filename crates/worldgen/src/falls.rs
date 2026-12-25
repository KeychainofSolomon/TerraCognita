//! What becomes of a body that falls: the page of rules.
//!
//! One body, one row ([`Fall`]): what it is, how wide, how fast, at what
//! slant, when and where. From that row, the world's pull and the world's
//! air, everything follows by rule: whether it burns up, breaks and drops
//! stones, bursts in the air or reaches the ground; how wide and deep the
//! hole is; how far the fire, the quake and the thrown rock reach; and
//! where the body's own stuff ends up.
//!
//! The rules are those of `docs/research/what-falls.md`, sections 5, 6 and
//! 11, each with where it was read. A body is stepped through the air once,
//! when it enters, in some hundreds of steps; after that its fate is
//! numbers. Nothing here is drawn and nothing here runs in a frame.
//!
//! Left out: a body's loss of stuff to the air on the way (it is counted
//! at the end, by fate, not along the way); pieces flying apart sideways
//! one by one; a grazing body that skips out again; the curve of the
//! world under a shallow path; what the ground is made of beyond its
//! heaviness and whether it is wet.

use crate::gravity::Pull;
use crate::rubble::body::{Make, Worn};
use crate::rubble::matter::{
    METAL_BEADS, Matter, Origin, SHOCK_DIAMOND, SKY_IRON, Share, contents, ground_row,
};
use glam::DVec3;

/// Joules in a megaton, the measure great falls are told in.
pub const MEGATON: f64 = 4.18e15;
/// How hard the air drags on a blunt body.
const DRAG: f64 = 2.0;
/// A broken body bursts when it has spread to so many times its width.
const BURSTS_AT: f64 = 7.0;
/// Kilograms per cubic metre: ordinary ground.
const GROUND: f64 = 2500.0;
/// Metres per second: below this a body no longer glows.
const DARK: f64 = 3000.0;
/// Metres: the height where air is first met in earnest.
const TOP: f64 = 150_000.0;

/// The air a body falls through.
#[derive(Clone, Copy, Debug)]
pub struct Sky {
    /// Kilograms per cubic metre at the ground; nothing on a world without
    /// air.
    pub thick: f64,
    /// Metres over which it thins to about a third.
    pub thins: f64,
}

impl Sky {
    /// Air as thick at the ground as Earth's, reaching as high as the
    /// world's pull lets it.
    pub fn of(pull: Pull) -> Self {
        Self {
            thick: 1.0,
            thins: pull.air_thins(),
        }
    }

    /// No air: a moon of bare rock.
    pub fn none() -> Self {
        Self {
            thick: 0.0,
            thins: 1.0,
        }
    }

    fn at(&self, height: f64) -> f64 {
        self.thick * (-height / self.thins).exp()
    }
}

/// One fall: a row of the list of what falls.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    /// The number of the belt's rock that this is, if it is one of them.
    pub rock: Option<u32>,
    /// Years from today.
    pub when: f64,
    /// The place on the world over which it meets the air: a direction
    /// from the world's middle.
    pub over: DVec3,
    /// Radians: which way it flies, from north by east.
    pub heading: f64,
    /// Radians from level: a quarter turn is straight down.
    pub slant: f64,
    /// Metres per second where it meets the air.
    pub speed: f64,
    /// What it is: its number, width and origin.
    pub make: Make,
}

/// What became of a body in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fate {
    /// A streak of light. Nothing reaches the ground but dust.
    Burns,
    /// Slowed and broken high up: a fireball, and stones on the ground.
    Stones {
        /// Metres up where its light went out.
        dark_at: f64,
    },
    /// Burst in the air: nearly all of its force goes into the air.
    Bursts {
        /// Metres up.
        at: f64,
        /// Joules let go in the burst.
        force: f64,
    },
    /// Reached the ground still fast, and dug.
    Strikes {
        /// Metres per second at the ground.
        speed: f64,
    },
}

/// A fall, reckoned through.
#[derive(Clone, Debug)]
pub struct Story {
    /// Joules it brought to the top of the air.
    pub force: f64,
    /// Metres up where it first broke, if it did.
    pub broke_at: Option<f64>,
    pub fate: Fate,
    /// The hole, if it dug one.
    pub crater: Option<Crater>,
    /// Where its own stuff ended.
    pub strewn: Vec<Lot>,
}

/// A hole in the ground and what it did around itself.
#[derive(Clone, Copy, Debug)]
pub struct Crater {
    /// Metres: rim to rim.
    pub width: f64,
    /// Metres: from the rim's top to the floor.
    pub depth: f64,
    /// Metres the rim stands over the land around.
    pub rim: f64,
    /// A plain bowl; otherwise its floor has sprung up.
    pub bowl: bool,
    /// Cubic metres of rock melted.
    pub melt: f64,
    /// How strong a quake it makes.
    pub quake: f64,
    /// Metres: how far its ball of fire reaches.
    pub fire: f64,
    /// Metres: how wide the hole first opened, before its walls slid in.
    pub first: f64,
}

impl Crater {
    /// Metres: how thick the thrown rock lies at a distance from the middle.
    pub fn blanket(&self, distance: f64) -> f64 {
        if distance < self.width / 2.0 {
            return 0.0;
        }
        self.first.powi(4) / (112.0 * distance.powi(3))
    }
}

/// How a share of a fallen body lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lies {
    /// Whole stones with a black crust, slowed by the air.
    Stones,
    /// Torn, twisted pieces thrown out by the blow.
    Shrapnel,
    /// Drops that froze: beads of glass or metal.
    Beads,
    /// Fine dust and what was turned to vapour: carried off on the air.
    Dust,
}

/// A share of a fallen body, and where it lies.
#[derive(Clone, Copy, Debug)]
pub struct Lot {
    pub matter: Matter,
    pub lies: Lies,
    /// Kilograms.
    pub mass: f64,
    /// Metres from the middle of the fall: from where to where it lies.
    pub from: f64,
    pub to: f64,
    /// From 0, strewn evenly all round, to 1, all of it thrown the way the
    /// body was flying.
    pub ahead: f32,
}

/// A value between marks: `marks` are (where, value) pairs in rising
/// order; outside them the nearest value holds.
fn between(marks: &[(f64, f64)], x: f64) -> f64 {
    if x <= marks[0].0 {
        return marks[0].1;
    }
    for w in marks.windows(2) {
        if x <= w[1].0 {
            let t = (x - w[0].0) / (w[1].0 - w[0].0);
            return w[0].1 + t * (w[1].1 - w[0].1);
        }
    }
    marks[marks.len() - 1].1
}

/// Pascals: what a body from the sky bears before it breaks, from its
/// heaviness. Stone from space is cracked through and far weaker than the
/// pieces found on the ground.
pub fn bears(heaviness: f64) -> f64 {
    10f64.powf(2.107 + 0.0624 * heaviness.sqrt())
}

impl Fall {
    /// Joules it brings to the top of the air.
    pub fn force(&self) -> f64 {
        0.5 * self.make.mass() * self.speed * self.speed
    }

    /// The whole fall, reckoned through: on a world of this pull, through
    /// this air, onto ground that is wet or dry.
    pub fn story(&self, pull: Pull, sky: Sky, wet: bool) -> Story {
        let heavy = self.make.origin.heaviness();
        let width = self.make.width;
        // The same stuff as a ball: what the rules of the air are for.
        let mass = self.make.mass();
        let ball = (6.0 * mass / (std::f64::consts::PI * heavy)).cbrt();
        let strength = bears(heavy);
        let force = self.force();
        let sin = self.slant.sin().max(0.02);

        let mut height = TOP;
        let mut speed = self.speed;
        let mut across = ball;
        let mut spreading = 0.0;
        let mut broke_at = None;
        let mut fate = None;
        let step = 0.005;
        while height > 0.0 && sky.thick > 0.0 {
            let air = sky.at(height);
            // The air's drag on its face.
            let slows = DRAG * air * std::f64::consts::PI / 4.0 * across * across * speed * speed
                / (2.0 * mass);
            if broke_at.is_none() && air * speed * speed > strength {
                broke_at = Some(height);
            }
            if broke_at.is_some() {
                // Broken, it spreads sideways under the press of the air.
                spreading += DRAG * air * speed * speed / (heavy * across) * step;
                across += spreading * step;
                if across >= BURSTS_AT * ball {
                    fate = Some(Fate::Bursts {
                        at: height,
                        force: 0.5 * mass * speed * speed,
                    });
                    break;
                }
            }
            // The world's pull along its path speeds it a little; the air
            // slows it much.
            speed += (pull.get() * sin - slows) * step;
            height -= speed * sin * step;
            if speed < DARK {
                fate = Some(Fate::Stones {
                    dark_at: height.max(0.0),
                });
                break;
            }
        }
        let fate = match fate {
            // A grain: gone long before any of this matters.
            _ if sky.thick > 0.0 && width < 0.1 => Fate::Burns,
            Some(f) => f,
            None => Fate::Strikes { speed },
        };

        let crater = match fate {
            Fate::Strikes { speed } => Some(dig(mass, heavy, speed, self.slant, pull, wet)),
            _ => None,
        };
        let strewn = self.strew(fate, crater.as_ref(), wet);
        Story {
            force,
            broke_at,
            fate,
            crater,
            strewn,
        }
    }

    /// Where the body's own stuff ends, by its fate.
    fn strew(&self, fate: Fate, crater: Option<&Crater>, wet: bool) -> Vec<Lot> {
        let holds = contents(self.make.origin, self.make.seed, self.make.width);
        let mass = self.make.mass();
        let iron = matches!(self.make.origin, Origin::Core | Origin::Seam);
        // What a share turns into when it melts and freezes as drops:
        // metal to metal beads, all else to glass.
        let glass = ground_row("glass barrens").map(Matter::Ground);
        let bead = |m: Matter| match m {
            Matter::Sky(SKY_IRON) => Matter::Sky(METAL_BEADS),
            other => glass.unwrap_or(other),
        };
        let mut lots = Vec::new();
        let mut put = |share: &Share, lies: Lies, part: f64, from: f64, to: f64, ahead: f32| {
            let m = mass * f64::from(share.share) * part;
            if m > 0.0 {
                let matter = if lies == Lies::Beads {
                    bead(share.matter)
                } else {
                    share.matter
                };
                lots.push(Lot {
                    matter,
                    lies,
                    mass: m,
                    from,
                    to,
                    ahead,
                });
            }
        };
        let cos = self.slant.cos();
        match fate {
            Fate::Burns => {
                for h in &holds {
                    put(h, Lies::Dust, 1.0, 0.0, f64::INFINITY, 0.0);
                }
            }
            Fate::Stones { dark_at } => {
                // What is left when the light goes out falls as stones:
                // more of iron, which bears the heat, than of stone. They
                // lie in a long oval under the path, the greatest furthest
                // along.
                let lands = if iron { 0.3 } else { 0.05 };
                let long = (dark_at / self.slant.tan().max(0.05)).clamp(500.0, 60_000.0);
                for h in &holds {
                    put(h, Lies::Stones, lands, 0.0, long, 1.0);
                    put(h, Lies::Dust, 1.0 - lands, 0.0, f64::INFINITY, 0.0);
                }
            }
            Fate::Bursts { at, .. } => {
                // Nearly all of it is dust and drops. A little rains down
                // as small stones, ahead of the place under the burst.
                let lands = if iron { 0.02 } else { 0.003 };
                let far = at * cos / self.slant.sin().max(0.05) + 5_000.0;
                for h in &holds {
                    put(h, Lies::Stones, lands, 0.0, far.min(80_000.0), 1.0);
                    put(h, Lies::Beads, 0.05, 0.0, far.min(80_000.0), 0.6);
                    put(h, Lies::Dust, 1.0 - lands - 0.05, 0.0, f64::INFINITY, 0.0);
                }
            }
            Fate::Strikes { speed } => {
                // How hard the blow is: the speed straight into the ground.
                let blow = speed * self.slant.sin() / 1000.0;
                // Found for iron at 16 km/s: at 15 degrees nearly all of
                // the body stays solid, at 45 a third, steeper a fifth.
                let solid = between(
                    &[
                        (3.0, 1.0),
                        (4.1, 0.95),
                        (11.3, 0.30),
                        (16.0, 0.20),
                        (30.0, 0.05),
                        (50.0, 0.0),
                    ],
                    blow,
                );
                let vapour = between(
                    &[
                        (3.0, 0.0),
                        (4.1, 0.04),
                        (11.3, 0.25),
                        (16.0, 0.35),
                        (30.0, 0.8),
                        (50.0, 1.0),
                    ],
                    blow,
                );
                let melt = (1.0 - solid - vapour).max(0.0);
                // Half stays in the hole on dry rock; from wet ground
                // nearly all is thrown out.
                let stays = if wet { 0.02 } else { 0.5 };
                let w = crater.map_or(0.0, |c| c.width);
                // A slanting fall throws ahead of itself.
                let ahead = (0.3 + 0.7 * cos) as f32;
                for h in &holds {
                    put(h, Lies::Shrapnel, solid * stays, 0.0, 0.5 * w, 0.0);
                    put(
                        h,
                        Lies::Shrapnel,
                        solid * (1.0 - stays),
                        0.5 * w,
                        4.0 * w,
                        0.4 * ahead,
                    );
                    put(h, Lies::Beads, melt * stays, 0.0, 0.5 * w, 0.0);
                    put(
                        h,
                        Lies::Beads,
                        melt * (1.0 - stays),
                        0.5 * w,
                        2.0 * w,
                        ahead,
                    );
                    put(h, Lies::Dust, vapour, 0.0, f64::INFINITY, 0.0);
                }
                // A hard blow on a body with soot in it makes shock diamond.
                if blow > 8.0 && iron {
                    lots.push(Lot {
                        matter: Matter::Sky(SHOCK_DIAMOND),
                        lies: Lies::Shrapnel,
                        mass: mass * 1.0e-6,
                        from: 0.0,
                        to: 0.6 * w,
                        ahead: 0.0,
                    });
                }
            }
        }
        lots
    }

    /// The body as it comes through the air.
    pub fn body(&self, grade: usize) -> crate::rubble::body::Body {
        Make {
            worn: Worn::Air,
            ..self.make
        }
        .body(grade)
    }
}

impl Story {
    /// The whole fall in plain words, for a person to read.
    pub fn page(&self, fall: &Fall) -> String {
        use std::fmt::Write;
        let mut t = String::new();
        let km = |m: f64| {
            if m.is_infinite() {
                "the whole world".to_string()
            } else if m >= 1000.0 {
                format!("{:.1} km", m / 1000.0)
            } else {
                format!("{m:.0} m")
            }
        };
        let tonnes = |kg: f64| {
            let t = kg / 1000.0;
            if t >= 1.0e9 {
                format!("{:.1} thousand million tonnes", t / 1.0e9)
            } else if t >= 1.0e6 {
                format!("{:.1} million tonnes", t / 1.0e6)
            } else if t >= 1000.0 {
                format!("{:.0} thousand tonnes", t / 1000.0)
            } else {
                format!("{t:.1} tonnes")
            }
        };
        let make = fall.make;
        let _ = match fall.rock {
            Some(n) => writeln!(t, "THE FALL OF ROCK {n}"),
            None => writeln!(t, "A FALL"),
        };
        let _ = writeln!(t, "\nWHAT IT IS");
        let _ = writeln!(
            t,
            "  {}, {} across, weighing {}",
            make.origin.name(),
            km(make.width),
            tonnes(make.mass())
        );
        let _ = writeln!(t, "  It holds:");
        for h in contents(make.origin, make.seed, make.width) {
            let alive = if h.matter.was_alive() {
                " (what is left of it)"
            } else {
                ""
            };
            let _ = if h.share >= 0.001 {
                writeln!(
                    t,
                    "    {:>5.1} in 100  {}{}",
                    h.share * 100.0,
                    h.matter.name(),
                    alive
                )
            } else {
                writeln!(t, "    a trace       {}{}", h.matter.name(), alive)
            };
        }
        let _ = writeln!(t, "\nHOW IT COMES");
        let _ = writeln!(
            t,
            "  It meets the air at {:.1} km/s, {:.0} degrees from level, flying {:.0} degrees from north by east.",
            fall.speed / 1000.0,
            fall.slant.to_degrees(),
            fall.heading.to_degrees().rem_euclid(360.0)
        );
        let _ = writeln!(t, "  It brings {:.3e} megatons.", self.force / MEGATON);
        let _ = writeln!(t, "\nIN THE AIR");
        if let Some(h) = self.broke_at {
            let _ = writeln!(t, "  It breaks {} up.", km(h));
        }
        let _ = match self.fate {
            Fate::Burns => writeln!(
                t,
                "  A streak of light. Nothing reaches the ground but dust."
            ),
            Fate::Stones { dark_at } => {
                writeln!(
                    t,
                    "  A fireball. Its light goes out {} up; from there its pieces fall unseen.",
                    km(dark_at)
                )
            }
            Fate::Bursts { at, force } => writeln!(
                t,
                "  It bursts {} up and lets go {:.3e} megatons into the air. It digs nothing.",
                km(at),
                force / MEGATON
            ),
            Fate::Strikes { speed } => {
                writeln!(t, "  It reaches the ground at {:.1} km/s.", speed / 1000.0)
            }
        };
        if let Some(c) = &self.crater {
            let _ = writeln!(t, "\nTHE HOLE");
            let _ = writeln!(
                t,
                "  {} wide and {} deep, with a rim {} high: {}.",
                km(c.width),
                km(c.depth),
                km(c.rim),
                if c.bowl {
                    "a plain bowl"
                } else {
                    "its floor sprung up into hills"
                }
            );
            let _ = writeln!(t, "  Rock melted: {:.3e} cubic metres.", c.melt);
            let _ = writeln!(
                t,
                "  A quake of strength {:.1}. A ball of fire {} across.",
                c.quake,
                km(2.0 * c.fire)
            );
            for widths in [1.0, 2.0, 5.0] {
                let _ = writeln!(
                    t,
                    "  Thrown rock lies {:.2} m thick at {} from the middle.",
                    c.blanket(widths * c.width),
                    km(widths * c.width)
                );
            }
        }
        let _ = writeln!(t, "\nWHERE ITS OWN STUFF LIES");
        for lies in [Lies::Stones, Lies::Shrapnel, Lies::Beads, Lies::Dust] {
            let lots: Vec<&Lot> = self.strewn.iter().filter(|l| l.lies == lies).collect();
            if lots.is_empty() {
                continue;
            }
            let all: f64 = lots.iter().map(|l| l.mass).sum();
            let name = match lies {
                Lies::Stones => "As whole stones with a black crust",
                Lies::Shrapnel => "As torn pieces thrown by the blow",
                Lies::Beads => "As beads of glass and metal, frozen drops",
                Lies::Dust => "As dust and vapour on the air",
            };
            let _ = writeln!(t, "  {name}: {}", tonnes(all));
            // Each thing once, with how far it reaches.
            let mut seen: Vec<(Matter, f64, f64, f32)> = Vec::new();
            for l in &lots {
                match seen.iter_mut().find(|s| s.0 == l.matter) {
                    Some(s) => {
                        s.1 += l.mass;
                        s.2 = s.2.max(l.to);
                        s.3 = s.3.max(l.ahead);
                    }
                    None => seen.push((l.matter, l.mass, l.to, l.ahead)),
                }
            }
            seen.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (matter, mass, to, ahead) in seen {
                let way = if ahead > 0.5 {
                    ", mostly ahead of the fall"
                } else if ahead > 0.15 {
                    ", more of it ahead of the fall"
                } else {
                    ""
                };
                let _ = writeln!(
                    t,
                    "    {:<28} {:>28}  out to {}{}",
                    matter.name(),
                    tonnes(mass),
                    km(to),
                    way
                );
            }
        }
        t
    }
}

/// The hole a body digs. `mass` in kilograms, `heavy` in kilograms per
/// cubic metre, `speed` in metres per second at the ground, `slant` in
/// radians from level.
pub fn dig(mass: f64, heavy: f64, speed: f64, slant: f64, pull: Pull, wet: bool) -> Crater {
    let ball = (6.0 * mass / (std::f64::consts::PI * heavy)).cbrt();
    let sin = slant.sin().max(0.02);
    let into = if wet { 1.365 } else { 1.161 };
    let first = into
        * (heavy / GROUND).cbrt()
        * ball.powf(0.78)
        * speed.powf(0.44)
        * pull.get().powf(-0.22)
        * sin.cbrt();
    let turn = pull.bowls_end();
    let bowl = 1.25 * first < turn;
    let width = if bowl {
        1.25 * first
    } else {
        // In kilometres, as the rule is written.
        1.17 * (first / 1000.0).powf(1.13) / (turn / 1000.0).powf(0.13) * 1000.0
    };
    let rim = 0.07 * first.powi(4) / width.powi(3);
    let depth = if bowl {
        // The hole as it opened, less the broken rock that slid back in.
        let opened = first / (2.0 * 2f64.sqrt());
        let rubble = 0.032 * width.powi(3);
        (opened + rim - 2.8 * rubble * (opened + rim) / (opened * width * width)).max(0.12 * width)
    } else {
        0.4 * (width / 1000.0).powf(0.3) * 1000.0
    };
    let force = 0.5 * mass * speed * speed;
    Crater {
        width,
        depth,
        rim,
        bowl,
        melt: 8.9e-12 * force * sin,
        quake: 0.67 * force.log10() - 5.87,
        fire: 0.002 * force.cbrt(),
        first,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gravity::EARTH;

    /// A ball of a width and heaviness, as a fall. `Make::mass` is half a
    /// ball's, so the width is given as that of the ball that weighs as
    /// much.
    fn fall(ball: f64, origin: Origin, speed: f64, degrees: f64) -> Fall {
        let heavy = origin.heaviness();
        let mass = heavy * std::f64::consts::PI / 6.0 * ball.powi(3);
        let width = (mass / (0.5 * heavy * std::f64::consts::PI / 6.0)).cbrt();
        Fall {
            rock: None,
            when: 0.0,
            over: DVec3::X,
            heading: 1.5,
            slant: degrees.to_radians(),
            speed,
            make: Make {
                seed: 7,
                width,
                origin,
                worn: Worn::Space,
            },
        }
    }

    fn earth(f: &Fall) -> Story {
        f.story(Pull(EARTH), Sky::of(Pull(EARTH)), false)
    }

    #[test]
    fn chelyabinsk_bursts_high_with_half_a_megaton() {
        // Stone, 19 m, 19 km/s, 18 degrees. In truth: burst at 29.7 km.
        let s = earth(&fall(19.0, Origin::FirstStone, 19_000.0, 18.0));
        assert!(
            (s.force / MEGATON - 0.5).abs() < 0.1,
            "{}",
            s.force / MEGATON
        );
        let Fate::Bursts { at, .. } = s.fate else {
            panic!("{:?}", s.fate)
        };
        assert!(at > 25_000.0 && at < 38_000.0, "{at}");
        assert!(s.crater.is_none());
    }

    #[test]
    fn tunguska_bursts_low_and_digs_nothing() {
        // Stone, 55 m, 15 km/s, 35 degrees. In truth: 5 to 10 km up.
        let s = earth(&fall(55.0, Origin::FirstStone, 15_000.0, 35.0));
        let Fate::Bursts { at, .. } = s.fate else {
            panic!("{:?}", s.fate)
        };
        assert!(at > 5_000.0 && at < 13_000.0, "{at}");
        assert!(s.force / MEGATON > 5.0 && s.force / MEGATON < 12.0);
    }

    #[test]
    fn meteor_crater_is_a_bowl_of_twelve_hundred_metres() {
        // Iron, 45 m, 12.8 km/s, 45 degrees. In truth: 1.2 km wide, about
        // 170 m deep, a rim of 30 to 60 m.
        let s = earth(&fall(45.0, Origin::Core, 12_800.0, 45.0));
        let c = s.crater.expect("it reaches the ground");
        assert!(c.bowl);
        assert!((c.width - 1200.0).abs() < 120.0, "{}", c.width);
        assert!(c.depth > 120.0 && c.depth < 320.0, "{}", c.depth);
        assert!(c.rim > 25.0 && c.rim < 70.0, "{}", c.rim);
        // Thrown rock lies metres thick near the rim, about a metre a
        // crater's width beyond it, and a finger thick far out.
        assert!(c.blanket(0.6 * c.width) > 5.0);
        assert!(c.blanket(1.5 * c.width) < 3.0);
        assert!(c.blanket(5.0 * c.width) < 0.05);
    }

    #[test]
    fn the_great_fall_digs_a_crater_with_a_sprung_floor() {
        // 14 km of stone at 20 km/s. In truth about 180 km; this rule
        // gives less, and the research says so.
        let s = earth(&fall(14_000.0, Origin::Mantle, 20_000.0, 60.0));
        let c = s.crater.unwrap();
        assert!(!c.bowl);
        assert!(c.width > 130_000.0 && c.width < 200_000.0, "{}", c.width);
        assert!(c.quake > 9.5 && c.quake < 11.0);
        assert!(c.fire > 100_000.0);
    }

    #[test]
    fn size_decides_the_fate_and_a_moon_without_air_takes_every_grain() {
        let fate = |ball: f64| earth(&fall(ball, Origin::FirstStone, 17_000.0, 45.0)).fate;
        assert_eq!(fate(0.01), Fate::Burns);
        assert!(matches!(
            fate(1.0),
            Fate::Stones { .. } | Fate::Bursts { .. }
        ));
        assert!(matches!(fate(30.0), Fate::Bursts { .. }));
        assert!(matches!(fate(1000.0), Fate::Strikes { .. }));
        // The follower: a fourteenth of the pull and no air.
        let moon = Pull(0.70);
        let grain = fall(0.01, Origin::FirstStone, 13_000.0, 45.0).story(moon, Sky::none(), false);
        assert!(matches!(grain.fate, Fate::Strikes { speed } if speed == 13_000.0));
        // And the same body digs wider there than on the world.
        let rock = fall(100.0, Origin::Mantle, 13_000.0, 45.0);
        let there = rock.story(moon, Sky::none(), false).crater.unwrap().width;
        let here = dig(
            rock.make.mass(),
            3344.0,
            13_000.0,
            45f64.to_radians(),
            Pull(EARTH),
            false,
        )
        .width;
        assert!(there > 1.5 * here);
    }

    #[test]
    fn a_slow_shallow_fall_leaves_its_stuff_and_a_hard_one_turns_it_to_vapour() {
        // A belt rock: 300 m of iron at 11 km/s and 20 degrees.
        let belt = fall(300.0, Origin::Core, 11_000.0, 20.0);
        let s = earth(&belt);
        assert!(matches!(s.fate, Fate::Strikes { .. }), "{:?}", s.fate);
        let mass = belt.make.mass();
        let share = |s: &Story, lies: Lies| {
            s.strewn
                .iter()
                .filter(|l| l.lies == lies)
                .map(|l| l.mass)
                .sum::<f64>()
                / mass
        };
        assert!(
            share(&s, Lies::Shrapnel) > 0.8,
            "{}",
            share(&s, Lies::Shrapnel)
        );
        // The same rock, from the sun's realm, steep and fast.
        let hard = earth(&fall(300.0, Origin::Core, 30_000.0, 80.0));
        assert!(share(&hard, Lies::Shrapnel) < 0.1);
        assert!(share(&hard, Lies::Dust) > 0.6);
        // Either way all of it is somewhere, and nothing is made from
        // nothing but a trace of shock diamond.
        for story in [&s, &hard] {
            let all: f64 = story.strewn.iter().map(|l| l.mass).sum();
            assert!((all / mass - 1.0).abs() < 0.001, "{}", all / mass);
        }
        // Melted iron lies as metal beads, thrown ahead.
        let beads: Vec<&Lot> = hard
            .strewn
            .iter()
            .filter(|l| l.matter == Matter::Sky(METAL_BEADS))
            .collect();
        assert!(!beads.is_empty());
        assert!(beads.iter().any(|l| l.ahead > 0.3));
    }

    #[test]
    fn crust_of_the_old_moon_strews_what_the_ground_table_holds() {
        // A piece of crust of 200 m: what it carried lies about its hole,
        // as rows of the ground table.
        let f = Fall {
            make: Make {
                seed: 11,
                width: 400.0,
                origin: Origin::Crust,
                worn: Worn::Space,
            },
            ..fall(200.0, Origin::Crust, 11_000.0, 25.0)
        };
        let s = earth(&f);
        let c = s.crater.expect("it digs");
        let ground: Vec<&Lot> = s
            .strewn
            .iter()
            .filter(|l| matches!(l.matter, Matter::Ground(_)) && l.lies == Lies::Shrapnel)
            .collect();
        assert!(ground.len() >= 2);
        assert!(ground.iter().all(|l| l.to <= 4.0 * c.width + 1.0));
    }
}
