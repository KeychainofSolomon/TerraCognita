//! A fall as a flight: where the body is at every moment on its way down,
//! how fast, how much of it is left, how brightly it shines, how it turns,
//! and what it leaves behind it in the air.
//!
//! The body is stepped through the air once ([`Fall::flight`]) and what
//! was found is kept as a short table of moments. After that any moment of
//! the flight is read off the table ([`Flight::at`]) without stepping: the
//! same fall is the same flight, whoever asks and in whatever order.
//!
//! The rules, each the simplest true one
//! (`docs/research/what-falls.md`, section 12):
//!
//! - **The air slows it** by the air it must push aside; the world's pull
//!   speeds it a little along its path.
//! - **It wears away** as it slows: the stuff lost goes with the speed lost
//!   times the speed. A slow body keeps more of itself than a fast one.
//! - **It shines** with a small share of the force it loses each second.
//! - **It breaks** when the press of the air is more than it bears, then
//!   spreads, and bursts when it has spread sevenfold.
//! - **It turns** as it turned in space, about its own axis; the air turns
//!   an uneven body faster, and a small one far faster than a great one.
//! - **It leaves a trail**: glowing air high up, smoke lower down, as much
//!   of it as the body lost there.
//!
//! Left out: the world turning under it during the seconds of its flight;
//! a body that skips out of the air again; pieces flying apart one by one;
//! lift; the wind's push on the body itself (the trail's drift on the wind
//! is for whoever draws it).

use super::{BURSTS_AT, DARK, DRAG, Fall, Fate, Sky, TOP, bears};
use crate::gravity::Pull;
use crate::rubble::body::way;
use crate::rubble::matter::{Matter, Origin, SKY_IRON, contents};
use glam::{DQuat, DVec3};
use std::f64::consts::{PI, TAU};

/// Share of the force a body loses that becomes light. Found between one
/// and five in a hundred; brighter for the great and the fast.
const SHINES: f64 = 0.05;
/// Watts that a meteor of the first rank (rank 0) sends out, seen from
/// 100 km.
const RANK_ZERO: f64 = 1500.0;
/// Metres: above this (on a world like Earth) what a body leaves behind
/// is glowing air; below it, smoke.
const GLOWS_ABOVE: f64 = 80_000.0;
/// How strongly the air turns a body that is not even.
const TWISTS: f64 = 0.15;

/// How fast a body wears away as it slows, in seconds squared per square
/// metre: stuff lost, for each kilogram, per (m/s)² of speed shed.
fn wears(origin: Origin) -> f64 {
    match origin {
        // Found for stones that reach the ground: 0.004 to 0.008 s²/km².
        Origin::Crust | Origin::Mantle | Origin::FirstStone | Origin::Seam | Origin::Core => {
            0.006e-6
        }
        // Soft bodies crumble far faster. Not looked up.
        Origin::Coaly => 0.03e-6,
        Origin::Comet => 0.08e-6,
    }
}

/// One moment of a flight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Seconds since it met the air.
    pub time: f64,
    /// Metres above the ground.
    pub height: f64,
    /// Metres it has come over the ground.
    pub along: f64,
    /// Metres per second.
    pub speed: f64,
    /// Kilograms that are left of it.
    pub mass: f64,
    /// Metres across: the body, or the swarm of its pieces once broken.
    pub across: f64,
    /// Watts of light.
    pub light: f64,
    /// Radians it has turned about its axis since it met the air.
    pub turned: f64,
    pub broken: bool,
}

/// A whole flight.
#[derive(Clone, Debug)]
pub struct Flight {
    /// The table: moments in order of time, the first where it met the air.
    pub moments: Vec<Moment>,
    pub fate: Fate,
    /// Metres up where it first broke, if it did.
    pub broke_at: Option<f64>,
    /// The axis it turns about, in its own body's frame.
    pub axis: DVec3,
    /// The colour of its fire.
    pub flame: [f32; 3],
    over: DVec3,
    heading: f64,
    /// Metres above which its trail glows: higher on a world whose air
    /// reaches higher.
    glows_above: f64,
}

/// A stretch of the trail behind a body.
#[derive(Clone, Copy, Debug)]
pub struct Wisp {
    /// Where on the flight it was laid: read the place with [`Flight::at`].
    pub laid: f64,
    /// Metres across now.
    pub width: f64,
    /// From 1, fresh, to 0, gone.
    pub strength: f32,
    /// Smoke, which the sun lights; otherwise glowing air, which lights
    /// itself.
    pub smoke: bool,
}

impl Fall {
    /// Seconds for one turn of the body about itself, as it drifts in
    /// space. A body wider than some 200 m is a heap that would fly apart
    /// if it turned faster than once in 2.2 hours; a small one is one
    /// stone and may turn in minutes or seconds.
    pub fn turns_in(&self) -> f64 {
        self.make.turns_in()
    }

    /// The colour of the fire: from what the body is made of, and redder
    /// when slow, bluer when fast.
    pub fn flame(&self) -> [f32; 3] {
        let holds = contents(self.make.origin, self.make.seed, self.make.width);
        let iron: f32 = holds
            .iter()
            .filter(|h| h.matter == Matter::Sky(SKY_IRON))
            .map(|h| h.share)
            .sum();
        // Stone burns yellow with its sodium and blue-white with its
        // magnesium; iron yellow, with the green of its nickel.
        let stone = [1.0f32, 0.78, 0.42];
        let metal = [0.86f32, 1.0, 0.55];
        let base = [0, 1, 2].map(|k| stone[k] * (1.0 - iron) + metal[k] * iron);
        // From 0 at the slowest to 1 at 60 km/s.
        let fast = ((self.speed - 11_000.0) / 49_000.0).clamp(0.0, 1.0) as f32;
        let red = [1.0f32, 0.55, 0.25];
        let blue = [0.70f32, 0.85, 1.0];
        let slow = (1.0 - 3.0 * fast).max(0.0) * 0.5;
        [0, 1, 2]
            .map(|k| base[k] * (1.0 - slow - 0.7 * fast) + red[k] * slow + blue[k] * 0.7 * fast)
    }

    /// A fall aimed to come down on a place: a body, how fast it meets
    /// the air, when (in years from today), the place it is to strike (a
    /// direction from the world's middle), the way it flies there and its
    /// slant. Where it must meet the air for that follows from its flight.
    #[allow(clippy::too_many_arguments)]
    pub fn onto(
        make: crate::rubble::body::Make,
        rock: Option<u32>,
        speed: f64,
        when: f64,
        target: DVec3,
        heading: f64,
        slant: f64,
        pull: Pull,
        sky: Sky,
        radius: f64,
    ) -> Fall {
        let target = target.normalize();
        let mut fall = Fall {
            rock,
            when,
            over: target,
            heading,
            slant,
            speed,
            make,
        };
        // How far it comes over the ground on its way down, and the way it
        // flies at the end of that.
        let flight = fall.flight(pull, sky);
        let angle = flight.moments.last().map_or(0.0, |m| m.along) / radius;
        let course = flight.course();
        // Back along that way by as much: there it meets the air, flying
        // the same great circle.
        let over = target * angle.cos() - course * angle.sin();
        let flying = target * angle.sin() + course * angle.cos();
        let east = DVec3::Y.cross(over);
        let east = if east.length() < 1e-9 {
            DVec3::X
        } else {
            east.normalize()
        };
        let north = over.cross(east);
        fall.over = over;
        fall.heading = flying.dot(east).atan2(flying.dot(north));
        fall
    }

    /// The whole flight through the air of a world.
    pub fn flight(&self, pull: Pull, sky: Sky) -> Flight {
        let heavy = self.make.origin.heaviness();
        let whole = self.make.mass();
        let ball = |mass: f64| (6.0 * mass / (PI * heavy)).cbrt();
        let first = ball(whole);
        let strength = bears(heavy);
        let wear = wears(self.make.origin);
        let sin = self.slant.sin().max(0.02);
        let cos = self.slant.cos();
        // An uneven body is turned by the air; how uneven, by its number.
        let uneven = 0.3 + 0.7 * crate::rubble::body::dice(self.make.seed, 601);

        let mut m = Moment {
            time: 0.0,
            height: TOP,
            along: 0.0,
            speed: self.speed,
            mass: whole,
            across: first,
            light: 0.0,
            turned: 0.0,
            broken: false,
        };
        let mut turning = TAU / self.make.turns_in();
        let mut spread = 1.0;
        let mut spreading = 0.0;
        let mut broke_at = None;
        let mut fate = None;
        let mut moments = vec![m];
        let mut kept = 0.0;
        let step = 0.005;
        if sky.thick <= 0.0 {
            // No air: a straight fall to the ground, sped by the pull.
            let time = TOP / (self.speed * sin);
            m.time = time;
            m.height = 0.0;
            m.along = TOP * cos / sin;
            m.turned = turning * time;
            moments.push(m);
        }
        while m.height > 0.0 && sky.thick > 0.0 {
            let air = sky.at(m.height);
            let body = ball(m.mass);
            let across = body * spread;
            // The air's drag on its face.
            let slows =
                DRAG * air * PI / 4.0 * across * across * m.speed * m.speed / (2.0 * m.mass);
            if broke_at.is_none() && air * m.speed * m.speed > strength {
                broke_at = Some(m.height);
                m.broken = true;
            }
            if m.broken {
                // Broken, it spreads sideways under the press of the air.
                spreading += DRAG * air * m.speed * m.speed / (heavy * across) * step;
                spread += spreading * step / body;
            }
            // What it loses to the air each second, in force and in stuff.
            let shed = slows * step;
            let lost = m.mass * (1.0 - (-wear * m.speed * shed).exp());
            let force_lost = m.mass * slows * m.speed + 0.5 * lost / step * m.speed * m.speed;
            m.light = SHINES * force_lost;
            m.mass -= lost;
            // The air turns it: the smaller the body, the faster. Once
            // broken, it is its pieces that turn.
            let piece = if m.broken { body / 3.0 } else { body };
            turning += TWISTS * uneven * air * m.speed * m.speed / (heavy * piece * piece) * step;
            // No stone holds together faster than its own strength lets it.
            turning = turning.min((strength / heavy).sqrt() / (0.5 * piece));
            m.turned += turning * step;
            m.speed += (pull.get() * sin - slows) * step;
            m.height -= m.speed * sin * step;
            m.along += m.speed * cos * step;
            m.time += step;
            m.across = ball(m.mass) * spread;
            if spread >= BURSTS_AT {
                // All that is left of its force goes into the air at once:
                // a flash that lasts as long as its pieces take to stop.
                let force = 0.5 * m.mass * m.speed * m.speed;
                fate = Some(Fate::Bursts {
                    at: m.height,
                    force,
                });
                m.light = SHINES * force / (sky.thins / (m.speed * sin)).clamp(0.2, 5.0);
                moments.push(m);
                break;
            }
            if m.speed < DARK {
                fate = Some(Fate::Stones {
                    dark_at: m.height.max(0.0),
                });
                m.light = 0.0;
                moments.push(m);
                break;
            }
            if m.time - kept >= 0.05 {
                kept = m.time;
                moments.push(m);
            }
        }
        let last = *moments.last().unwrap_or(&m);
        let fate = match fate {
            // A grain: gone long before any of this matters.
            _ if sky.thick > 0.0 && self.make.width < 0.1 => Fate::Burns,
            Some(f) => f,
            None => {
                if last != m {
                    moments.push(Moment { height: 0.0, ..m });
                }
                Fate::Strikes { speed: m.speed }
            }
        };
        // A table of at most some hundreds of moments, the last one kept.
        if moments.len() > 512 {
            let stride = moments.len().div_ceil(512);
            let end = moments[moments.len() - 1];
            moments = moments.into_iter().step_by(stride).collect();
            if moments[moments.len() - 1] != end {
                moments.push(end);
            }
        }
        Flight {
            moments,
            fate,
            broke_at,
            axis: way(self.make.seed, 600),
            flame: self.flame(),
            over: self.over.normalize(),
            heading: self.heading,
            glows_above: GLOWS_ABOVE * pull.reach(),
        }
    }
}

impl Flight {
    /// Seconds from meeting the air to its end.
    pub fn lasts(&self) -> f64 {
        self.moments.last().map_or(0.0, |m| m.time)
    }

    /// The flight at a moment, in seconds since it met the air. Before
    /// the start it is the start, after the end the end.
    pub fn at(&self, time: f64) -> Moment {
        let i = self.moments.partition_point(|m| m.time <= time);
        if i == 0 {
            return self.moments[0];
        }
        if i >= self.moments.len() {
            return self.moments[self.moments.len() - 1];
        }
        let (a, b) = (self.moments[i - 1], self.moments[i]);
        let t = ((time - a.time) / (b.time - a.time).max(1e-12)).clamp(0.0, 1.0);
        let mix = |x: f64, y: f64| x + (y - x) * t;
        Moment {
            time,
            height: mix(a.height, b.height),
            along: mix(a.along, b.along),
            speed: mix(a.speed, b.speed),
            mass: mix(a.mass, b.mass),
            across: mix(a.across, b.across),
            light: mix(a.light, b.light),
            turned: mix(a.turned, b.turned),
            broken: a.broken,
        }
    }

    /// Which way it flies over the ground, where it met the air: a
    /// direction along the ground. In the frame the moons are told in, the
    /// world's axis is `Y`, and east is the way the ground turns.
    pub fn course(&self) -> DVec3 {
        let up = self.over;
        let east = DVec3::Y.cross(up);
        let east = if east.length() < 1e-9 {
            DVec3::X
        } else {
            east.normalize()
        };
        let north = up.cross(east);
        north * self.heading.cos() + east * self.heading.sin()
    }

    /// Where the body is at a moment: metres from the world's middle, for
    /// a world of a radius. It flies a great circle over the ground.
    pub fn place(&self, time: f64, radius: f64) -> DVec3 {
        let m = self.at(time);
        self.above(m.along, radius) * (radius + m.height)
    }

    /// The direction from the world's middle of the place so many metres
    /// along its way over the ground.
    pub fn above(&self, along: f64, radius: f64) -> DVec3 {
        let angle = along / radius;
        self.over * angle.cos() + self.course() * angle.sin()
    }

    /// How the body has turned at a moment, from how it lay when it met
    /// the air.
    pub fn turn(&self, time: f64) -> DQuat {
        DQuat::from_axis_angle(self.axis, self.at(time).turned)
    }

    /// Turns each second at a moment.
    pub fn turning(&self, time: f64) -> f64 {
        let (a, b) = (self.at(time - 0.05), self.at(time + 0.05));
        (b.turned - a.turned) / (b.time - a.time).max(1e-9) / TAU
    }

    /// The moment it shines brightest, and its rank then as seen from
    /// 100 km: 0 is a star of the first rank, each 5 below is a hundred
    /// times brighter. The full moon is about -13, the sun about -27.
    pub fn brightest(&self) -> (f64, f64) {
        self.moments
            .iter()
            .max_by(|a, b| a.light.total_cmp(&b.light))
            .map_or((0.0, 99.0), |m| (m.time, rank(m.light, 100_000.0)))
    }

    /// The trail behind the body at a moment: stretches of glowing air
    /// and of smoke, from the newest to the oldest that still shows.
    /// `after` may run on past the end of the flight: the trail outlasts
    /// the body.
    pub fn trail(&self, after: f64) -> Vec<Wisp> {
        let mut wisps = Vec::new();
        for pair in self.moments.windows(2).rev() {
            let (a, b) = (pair[0], pair[1]);
            if b.time > after {
                continue;
            }
            let age = after - b.time;
            // What it lost on this stretch, for each metre of its way.
            let way = ((b.along - a.along).hypot(a.height - b.height)).max(1.0);
            let lost = (a.mass - b.mass).max(0.0) / way;
            let smoke = b.height < self.glows_above;
            // Glowing air fades in a second or so, longer behind a fast
            // body. Smoke stays for minutes, the longer the more of it.
            let stays = if smoke {
                (60.0 * lost.sqrt()).clamp(4.0, 7200.0)
            } else {
                (0.6 * (b.speed / 20_000.0).powi(4)).clamp(0.3, 300.0)
            };
            if age >= stays || (lost <= 0.0 && b.light <= 0.0) {
                continue;
            }
            wisps.push(Wisp {
                laid: b.time,
                // It starts as wide as the body's own wake and widens as
                // the air stirs it.
                width: 2.0 * b.across + 2.0 * age,
                strength: (1.0 - age / stays) as f32,
                smoke,
            });
        }
        wisps
    }
}

impl Flight {
    /// The flight in plain words, for a person to read: `turns_in` is the
    /// seconds the body took for one turn in space.
    pub fn page(&self, turns_in: f64) -> String {
        use std::fmt::Write;
        let mut t = String::from("\nTHE FLIGHT\n");
        let whole = self.moments[0].mass;
        let _ = writeln!(
            t,
            "  From meeting the air to its end: {:.1} seconds, {:.0} km over the ground.",
            self.lasts(),
            self.at(self.lasts()).along / 1000.0
        );
        let _ = writeln!(
            t,
            "    seconds   km up   km/s   left of it   as bright as (seen from 100 km)"
        );
        for i in 0..=8 {
            let m = self.at(self.lasts() * f64::from(i) / 8.0);
            let _ = writeln!(
                t,
                "    {:>7.1} {:>7.1} {:>6.1} {:>8.0} in 100   {}",
                m.time,
                m.height / 1000.0,
                m.speed / 1000.0,
                100.0 * m.mass / whole,
                seen(rank(m.light, 100_000.0))
            );
        }
        let (when, best) = self.brightest();
        let _ = writeln!(t, "  Brightest after {when:.1} seconds: {}.", seen(best));
        let _ = writeln!(
            t,
            "  Its fire: {:.0} red, {:.0} green, {:.0} blue in 100.",
            self.flame[0] * 100.0,
            self.flame[1] * 100.0,
            self.flame[2] * 100.0
        );
        let _ = writeln!(t, "\nHOW IT TURNS");
        let space = if turns_in >= 3600.0 {
            format!("{:.1} hours", turns_in / 3600.0)
        } else if turns_in >= 60.0 {
            format!("{:.1} minutes", turns_in / 60.0)
        } else {
            format!("{turns_in:.1} seconds")
        };
        let _ = writeln!(t, "  In space: once in {space}.");
        let end = self.turning(0.95 * self.lasts());
        let _ = if end >= 0.05 {
            writeln!(
                t,
                "  Near the end of its flight the air has spun it up to {end:.1} turns a second."
            )
        } else {
            writeln!(
                t,
                "  The air does not change that: in its whole flight it turns {:.3} of a turn.",
                self.at(self.lasts()).turned / TAU
            )
        };
        let _ = writeln!(t, "\nWHAT IT LEAVES IN THE AIR");
        for (name, after) in [
            ("As it ends", 0.0),
            ("A minute later", 60.0),
            ("An hour later", 3600.0),
        ] {
            let trail = self.trail(self.lasts() + after);
            let glow = trail.iter().filter(|w| !w.smoke).count();
            let smoke: Vec<&Wisp> = trail.iter().filter(|w| w.smoke).collect();
            let _ = if trail.is_empty() {
                writeln!(t, "  {name}: nothing.")
            } else {
                let from = smoke
                    .iter()
                    .map(|w| self.at(w.laid).height)
                    .fold(0.0, f64::max);
                let to = smoke
                    .iter()
                    .map(|w| self.at(w.laid).height)
                    .fold(f64::INFINITY, f64::min);
                let wide = smoke.iter().map(|w| w.width).fold(0.0, f64::max);
                writeln!(
                    t,
                    "  {name}: {}{}.",
                    if glow > 0 {
                        "glowing air high up; "
                    } else {
                        ""
                    },
                    if smoke.is_empty() {
                        "no smoke".to_string()
                    } else {
                        format!(
                            "a trail of smoke from {:.0} km down to {:.0} km up, up to {:.0} m wide",
                            from / 1000.0,
                            to / 1000.0,
                            wide
                        )
                    }
                )
            };
        }
        t
    }
}

/// A rank in words a person knows.
fn seen(rank: f64) -> String {
    let like = match rank {
        r if r > 90.0 => return "dark".into(),
        r if r > 6.0 => "too faint for the eye",
        r if r > 2.0 => "a faint star",
        r if r > -2.0 => "a bright star",
        r if r > -6.0 => "the brightest planet",
        r if r > -10.0 => "a fireball",
        r if r > -15.0 => "the full moon",
        r if r > -24.0 => "far brighter than the full moon",
        r if r > -29.0 => "as bright as the sun",
        _ => "brighter than the sun",
    };
    format!("{like} (rank {rank:.0})")
}

/// The rank of a light of so many watts seen from so many metres: 0 for
/// a star of the first rank, lower for brighter.
pub fn rank(watts: f64, metres: f64) -> f64 {
    if watts <= 0.0 {
        return 99.0;
    }
    -2.5 * (watts / RANK_ZERO).log10() + 5.0 * (metres / 100_000.0).log10()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::falls::tests::fall;
    use crate::gravity::EARTH;

    fn fly(f: &Fall) -> Flight {
        f.flight(Pull(EARTH), Sky::of(Pull(EARTH)))
    }

    #[test]
    fn a_flight_runs_down_and_forward_and_is_the_same_whoever_asks() {
        let f = fall(19.0, Origin::FirstStone, 19_000.0, 18.0);
        let a = fly(&f);
        assert!(a.moments.len() > 20 && a.moments.len() <= 513);
        for w in a.moments.windows(2) {
            assert!(w[1].time > w[0].time);
            assert!(w[1].height <= w[0].height);
            assert!(w[1].along >= w[0].along);
            assert!(w[1].mass <= w[0].mass);
            assert!(w[1].turned >= w[0].turned);
        }
        // Any moment, in any order, and between the kept ones.
        let late = a.at(0.8 * a.lasts());
        let early = a.at(0.1 * a.lasts());
        assert_eq!(late, a.at(0.8 * a.lasts()));
        assert!(early.height > late.height && early.along < late.along);
        let b = fly(&f);
        assert_eq!(a.moments, b.moments);
    }

    #[test]
    fn chelyabinsk_outshines_the_sun_for_a_moment_and_lasts_some_seconds() {
        // In truth: brighter than the sun, burst near 30 km, a flight of
        // some 16 seconds from first light.
        let a = fly(&fall(19.0, Origin::FirstStone, 19_000.0, 18.0));
        let (when, rank) = a.brightest();
        assert!(rank < -25.0 && rank > -31.0, "{rank}");
        assert!(when > 0.5 * a.lasts());
        assert!(a.lasts() > 10.0 && a.lasts() < 40.0, "{}", a.lasts());
        // It has come some hundreds of kilometres over the ground.
        assert!(a.at(a.lasts()).along > 200_000.0);
    }

    #[test]
    fn a_pebble_is_a_shooting_star_and_a_grazer_takes_its_time() {
        // A pebble of a centimetre at 30 km/s: a bright shooting star,
        // gone in a second or two of light.
        let star = fly(&fall(0.01, Origin::FirstStone, 30_000.0, 45.0));
        let (_, rank) = star.brightest();
        assert!(rank < 2.0 && rank > -6.0, "{rank}");
        // The same stone from the belt, slow and shallow, takes far longer
        // over the sky than a steep one.
        let steep = fly(&fall(1.0, Origin::Mantle, 11_000.0, 45.0));
        let grazer = fly(&fall(1.0, Origin::Mantle, 11_000.0, 6.0));
        assert!(grazer.lasts() > 4.0 * steep.lasts());
    }

    #[test]
    fn a_slow_body_keeps_more_of_itself_than_a_fast_one() {
        let left = |speed: f64| {
            // A lump of iron as wide as a hand: strong enough to slow
            // down whole.
            let f = fall(0.1, Origin::Core, speed, 45.0);
            let a = fly(&f);
            a.at(a.lasts()).mass / f.make.mass()
        };
        assert!(
            left(11_000.0) > 1.3 * left(25_000.0),
            "{} {}",
            left(11_000.0),
            left(25_000.0)
        );
        // A mountain loses nothing worth telling.
        let f = fall(1000.0, Origin::Mantle, 17_000.0, 45.0);
        let a = fly(&f);
        assert!(a.at(a.lasts()).mass / f.make.mass() > 0.99);
    }

    #[test]
    fn it_flies_a_great_circle_the_way_it_is_headed() {
        // Over the equator, heading east: it stays over the equator and
        // goes the way the ground turns.
        let f = Fall {
            over: DVec3::X,
            heading: std::f64::consts::FRAC_PI_2,
            ..fall(300.0, Origin::Core, 11_000.0, 20.0)
        };
        let a = fly(&f);
        let radius = 6_371_000.0;
        let start = a.place(0.0, radius);
        let end = a.place(a.lasts(), radius);
        assert!((start.length() - radius - 150_000.0).abs() < 1.0);
        assert!(
            (end.length() - radius).abs() < 200.0,
            "{}",
            end.length() - radius
        );
        assert!(end.y.abs() < 1.0);
        // East of X is -Z in this frame: the way a point at X is carried.
        assert!(end.z < -100_000.0);
        // Heading north instead, it climbs in latitude.
        let north = fly(&Fall { heading: 0.0, ..f });
        assert!(north.place(north.lasts(), radius).y > 100_000.0);
    }

    #[test]
    fn a_great_rock_turns_as_in_space_and_a_small_one_is_spun_by_the_air() {
        // 300 m: once in hours, before and after.
        let great = fall(300.0, Origin::Mantle, 17_000.0, 45.0);
        assert!(great.turns_in() >= 2.2 * 3600.0);
        let a = fly(&great);
        assert!(a.at(a.lasts()).turned < 0.2);
        // Half a metre: the air spins it to many turns a second.
        let small = fall(0.5, Origin::Mantle, 17_000.0, 45.0);
        assert!(small.turns_in() < 3600.0);
        let b = fly(&small);
        assert!(
            b.turning(0.9 * b.lasts()) > 1.0,
            "{}",
            b.turning(0.9 * b.lasts())
        );
        // How it lies is a turn about its axis, the same on every asking.
        let q = b.turn(0.5 * b.lasts());
        assert!((q.length() - 1.0).abs() < 1e-9);
        assert_eq!(q, b.turn(0.5 * b.lasts()));
    }

    #[test]
    fn the_trail_glows_high_up_smokes_lower_and_outlasts_the_body() {
        let a = fly(&fall(19.0, Origin::FirstStone, 19_000.0, 18.0));
        let end = a.lasts();
        let now = a.trail(end);
        assert!(!now.is_empty());
        assert!(now.iter().any(|w| w.smoke));
        // Newest first, and none from after this moment.
        assert!(now.windows(2).all(|w| w[0].laid >= w[1].laid));
        // A minute later the smoke still hangs, wider and fainter; the
        // glow of the high air is gone.
        let later = a.trail(end + 60.0);
        assert!(later.iter().all(|w| w.smoke));
        assert!(!later.is_empty());
        let width = |t: &[Wisp]| t.iter().map(|w| w.width).fold(0.0, f64::max);
        assert!(width(&later) > width(&now));
        // After half a day nothing is left.
        assert!(a.trail(end + 43_200.0).is_empty());
    }

    #[test]
    fn fire_is_yellow_for_stone_greener_for_iron_and_bluer_when_fast() {
        let stone = fall(1.0, Origin::Mantle, 15_000.0, 45.0).flame();
        let iron = fall(1.0, Origin::Core, 15_000.0, 45.0).flame();
        let fast = fall(1.0, Origin::Mantle, 60_000.0, 45.0).flame();
        assert!(stone[0] > stone[2]);
        assert!(iron[1] / iron[0] > stone[1] / stone[0]);
        assert!(fast[2] / fast[0] > 2.0 * stone[2] / stone[0]);
    }
}
