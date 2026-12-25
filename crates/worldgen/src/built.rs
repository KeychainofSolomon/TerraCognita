//! Worlds that are built: shells and rings, and where their pull comes from.
//!
//! A world has one pull at its ground and carries it itself
//! ([`crate::gravity`]). A built world is no exception: however its pull is
//! made, it hands over a [`Pull`] for its ground like any other, and all
//! that weighs, falls, flows or stands on it takes its numbers from the one
//! page of rules. Nothing that lives or flows there needs to know that the
//! ground under it was made. What this page adds is only the two things a
//! built world does differently: how its pull changes away from the ground,
//! and what it weighs when seen from afar.
//!
//! Two ways of making a pull are here.
//!
//! **A shell** ([`Shell`]). A heavy core pulls as any mass does. Around it,
//! above the air, lies a shell whose weight is less than nothing. A hollow
//! shell pulls on nothing inside itself, so under it the core's pull is
//! whole; from outside it, the two are felt together and nearly cancel. So
//! the world is heavy to stand on and light from afar. Stuff of negative
//! mass is not forbidden by the laws of gravity as written; none has been
//! found. It is the one made thing here: all else follows from Newton. See
//! `docs/astronomy.md`, the green moon.
//!
//! **A ring** ([`Ring`]). No pull at all, in truth: a ring turns, and what
//! stands on its inner face is carried round and pressed against it. That
//! is felt as weight, outwards from the axle. It is all known physics.
//!
//! Each rule is the simplest true one, and says what it leaves out.

use crate::gravity::{G, Pull};
use std::f64::consts::TAU;

/// A world with a heavy core and, above its air, a shell that hides the
/// core's weight from all that is outside it. Lengths in metres from the
/// centre, masses in kilograms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shell {
    /// Where one stands.
    pub ground: f64,
    /// Where the shell lies: above the ground and the air.
    pub shell: f64,
    /// The mass of all that lies under the ground.
    pub core: f64,
    /// The mass of the shell: below nothing, if it is to hide the core.
    pub cover: f64,
}

impl Shell {
    /// A shell world that pulls as `pull` at its ground and seems, from
    /// afar, to weigh `seems` of what its core weighs: 1 hides nothing, 0
    /// hides all of it.
    pub fn hiding(ground: f64, shell: f64, pull: Pull, seems: f64) -> Shell {
        let core = pull.get() * ground * ground / G;
        Shell {
            ground,
            shell: shell.max(ground),
            core,
            cover: core * (seems - 1.0),
        }
    }

    /// The pull at its ground: the core's, whole. This is what the world
    /// hands to everything that stands on it.
    pub fn pull(&self) -> Pull {
        Pull(G * self.core / (self.ground * self.ground))
    }

    /// The mass it shows to all that is outside the shell: what raises its
    /// tide on another world, and what a thing in orbit about it is held
    /// by. Below nothing, it would push away.
    pub fn seems(&self) -> f64 {
        self.core + self.cover
    }

    /// The pull at a distance from its centre, in m/s², towards the centre
    /// where it is above nothing and away from it where below. Under the
    /// shell only the core is felt; outside it, core and shell together.
    /// Leaves out the thickness of the shell, which is taken as none, and
    /// what lies under the ground: below the ground this is not to be asked.
    pub fn at(&self, from_centre: f64) -> f64 {
        let r = from_centre.max(self.ground);
        let mass = if r < self.shell {
            self.core
        } else {
            self.seems()
        };
        G * mass / (r * r)
    }

    /// How fast a thing must be thrown up from the ground to reach the
    /// shell, in m/s: what the air under the shell would need to touch it.
    /// Of real weight all the way, so the air is held as on any world, and
    /// the shell is a lid besides.
    pub fn to_the_shell(&self) -> f64 {
        (2.0 * G * self.core * (1.0 / self.ground - 1.0 / self.shell))
            .max(0.0)
            .sqrt()
    }

    /// The weight the shell bears, for each kilogram of itself, in m/s²,
    /// towards the core: it must be held up, as any roof. Leaves out that
    /// stuff which weighs less than nothing also answers a push the other
    /// way about: how such a shell is held is not reckoned here.
    pub fn on_the_shell(&self) -> f64 {
        G * self.core / (self.shell * self.shell)
    }
}

/// A ring that turns, with its ground on the inner face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    /// From the axle to the ground, in metres.
    pub radius: f64,
    /// The time of one turn, in seconds.
    pub turn: f64,
}

impl Ring {
    /// The ring of a given size that gives a given pull at its ground.
    pub fn giving(radius: f64, pull: Pull) -> Ring {
        Ring {
            radius,
            turn: TAU * (radius / pull.get()).sqrt(),
        }
    }

    /// The pull at its ground, away from the axle. This is what the world
    /// hands to everything that stands on it.
    pub fn pull(&self) -> Pull {
        self.at(0.0)
    }

    /// The pull at a height above the ground, towards the axle: it falls
    /// off evenly and is nothing at the axle. Felt only by what turns with
    /// the ring: the air does, and what stands or flows on the ground does.
    pub fn at(&self, height: f64) -> Pull {
        let turning = TAU / self.turn;
        Pull(turning * turning * (self.radius - height).max(0.0))
    }

    /// How fast the ground goes round, in m/s.
    pub fn speed(&self) -> f64 {
        TAU * self.radius / self.turn
    }

    /// The push to one side on a thing that moves over the ground at
    /// `speed`, in m/s²: twice the turning times the speed. On a small ring
    /// it is felt in a thrown ball and a running stream; on a great one
    /// hardly. A thing that moves with the turning weighs more, against it
    /// less: this is the same push, met head on.
    pub fn aside(&self, speed: f64) -> f64 {
        2.0 * TAU / self.turn * speed
    }

    /// How fast a thing must run against the turning to weigh nothing: the
    /// speed of the ground itself.
    pub fn weightless_at(&self) -> f64 {
        self.speed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gravity::EARTH;

    /// The green moon, by the numbers of `docs/astronomy.md`, with a shell
    /// fifty kilometres up that hides nine tenths of its weight.
    fn green() -> Shell {
        Shell::hiding(1_379_000.0, 1_429_000.0, Pull(1.10), 0.1)
    }

    #[test]
    fn a_shell_world_is_heavy_to_stand_on_and_light_from_afar() {
        let moon = green();
        // At its ground it pulls as it was asked to.
        assert!((moon.pull().get() - 1.10).abs() < 1e-9);
        // Under the shell the core is felt whole, falling off with the
        // square of the distance.
        let under = moon.at(1_400_000.0);
        assert!((under - 1.10 * (1_379_000.0f64 / 1_400_000.0).powi(2)).abs() < 1e-9);
        // Outside it, a tenth of that: and so a tenth of the tide.
        let (inside, outside) = (moon.at(moon.shell - 1.0), moon.at(moon.shell + 1.0));
        assert!((outside / inside - 0.1).abs() < 1e-5, "{inside} {outside}");
        assert!((moon.seems() / moon.core - 0.1).abs() < 1e-12);
        // A shell that hides more than all of it pushes away.
        let pushes = Shell::hiding(1_379_000.0, 1_429_000.0, Pull(1.10), -0.2);
        assert!(pushes.at(pushes.shell + 1.0) < 0.0 && pushes.at(pushes.ground) > 0.0);
        // One that hides nothing is a plain world.
        let plain = Shell::hiding(1_379_000.0, 1_429_000.0, Pull(1.10), 1.0);
        assert!((plain.at(2_000_000.0) - G * plain.core / 4e12).abs() < 1e-12);
        // Its air would have to rise at some hundreds of metres a second to
        // touch a lid fifty kilometres up.
        let up = moon.to_the_shell();
        assert!((300.0..340.0).contains(&up), "{up}");
        println!(
            "the green moon: {:.2} m/s² at its ground, {:.3} just under its shell, {:.3} just over it; to reach the shell {up:.0} m/s",
            moon.pull().get(),
            inside,
            outside
        );
    }

    #[test]
    fn a_ring_gives_weight_by_turning() {
        // Earth's pull on a ring a thousand kilometres from its axle: a
        // turn in about 33 minutes.
        let ring = Ring::giving(1_000_000.0, Pull::EARTH);
        assert!((ring.pull().get() - EARTH).abs() < 1e-9);
        assert!((ring.turn - TAU * (1_000_000.0f64 / EARTH).sqrt()).abs() < 1e-6);
        assert!((1900.0..2100.0).contains(&ring.turn), "{}", ring.turn);
        // Half way to the axle, half the weight; at the axle none.
        assert!((ring.at(500_000.0).0 - 0.5 * EARTH).abs() < 1e-9);
        assert!(ring.at(1_000_000.0).0 == 0.0);
        // The ground goes round at the speed at which one weighs nothing.
        assert!((ring.speed().powi(2) / ring.radius - EARTH).abs() < 1e-9);
        // The smaller the ring, the more a moving thing is pushed aside.
        let small = Ring::giving(100.0, Pull::EARTH);
        assert!(small.aside(10.0) > 50.0 * ring.aside(10.0));
        println!(
            "a ring of 1,000 km at Earth's pull turns in {:.0} s, its ground at {:.0} m/s; a ball thrown at 10 m/s is pushed aside by {:.3} m/s², on a ring of 100 m by {:.1}",
            ring.turn,
            ring.speed(),
            ring.aside(10.0),
            small.aside(10.0)
        );
    }
}
