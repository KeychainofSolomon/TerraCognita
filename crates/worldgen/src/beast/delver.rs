//! What lives in caves, designed and not evolved.
//!
//! A world so much like the Earth has the same rock, water, air and weight,
//! and what lives on it is chosen by the same trials. So whatever pays there
//! pays here: that is why eyes, wings and running legs were each found many
//! times over. What was settled early and by chance is what may differ: how
//! many legs, round what a body is even, whether one body is one animal. Each
//! kind here takes one such rule from what people of science have thought or
//! found (`docs/research/cave-life.md`), an animal of the Earth that shows
//! that it can be done, and what the cave then makes of it.
//!
//! One language for all bodies: a spine that bends, limbs of so many sorts
//! on it, a head, a coat. `build.rs` makes the body, `pose.rs` moves it, `hall.rs` is
//! the cave it is in and `life.rs` what it does there. The one that has
//! no body of its own takes its shapes from `crate::colony`.
//!
//! In the world they are let into real caves by `dens.rs` of the app.

mod build;
pub mod diet;
pub mod hall;
pub mod life;
pub mod mushroom;
pub mod pose;
mod stock;
pub mod strength;
#[cfg(test)]
mod tests;
pub mod touch;
pub mod wickling;

pub use build::Delver;
pub use stock::Kin;

use crate::colony::{Member, shapes};
use crate::gravity::Pull;
use crate::vapour::Air;
use glam::Vec3;

/// Cuts of a trunk from its nose to its end.
pub const CUTS: usize = 9;
/// Sorts of limbs one can have.
pub const SORTS: usize = 7;

/// Under what country of the caves one lives. The names are those of
/// `countries.rs`, which has them by what a place is like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Country {
    Ruins,
    Skylight,
    IcePocket,
    FloodZone,
    Sour,
    Slime,
    HotRoom,
    LakeShore,
    FungusWood,
    Dripstone,
    Bare,
}

impl Country {
    pub const ALL: [Country; 11] = [
        Country::Ruins,
        Country::Skylight,
        Country::IcePocket,
        Country::FloodZone,
        Country::Sour,
        Country::Slime,
        Country::HotRoom,
        Country::LakeShore,
        Country::FungusWood,
        Country::Dripstone,
        Country::Bare,
    ];

    /// How warm it is there, in degrees, and how high its water stands over
    /// the lowest of the floor, in metres.
    pub fn is_like(self) -> (f32, f32) {
        match self {
            Country::Ruins => (13.0, 0.0),
            Country::Skylight => (15.0, 0.35),
            Country::IcePocket => (-2.0, 0.0),
            Country::FloodZone => (10.0, 1.1),
            Country::Sour => (21.0, 0.7),
            Country::Slime => (14.0, 0.25),
            Country::HotRoom => (52.0, 0.0),
            Country::LakeShore => (12.0, 2.1),
            Country::FungusWood => (16.0, 0.3),
            Country::Dripstone => (11.0, 0.4),
            Country::Bare => (9.0, 0.0),
        }
    }

    /// Its air. Hardly any cave is dry, for its water has nowhere to go: only
    /// where a draught comes through.
    pub fn air(self) -> Air {
        let damp = match self {
            Country::Ruins => 0.86,
            Country::Bare => 0.78,
            Country::HotRoom => 0.92,
            Country::Skylight => 0.92,
            _ => 0.98,
        };
        Air::new(self.is_like().0, damp)
    }

    /// How warm its water and its rock are. Where a spring rises the water is
    /// warmer than the air; and the rock over a lake is a little colder.
    pub fn water_and_rock(self) -> (f32, f32) {
        let air = self.is_like().0;
        match self {
            Country::LakeShore => (air + 7.0, air - 1.5),
            Country::Sour => (air + 11.0, air - 2.0),
            Country::Slime => (air + 5.0, air - 1.0),
            Country::FloodZone => (air - 3.0, air - 1.0),
            Country::Skylight => (air - 2.0, air - 2.0),
            Country::Ruins | Country::Bare => (air, air),
            Country::HotRoom => (air, air + 4.0),
            _ => (air, air - 1.0),
        }
    }

    /// What air comes in from elsewhere, if any does: day air through a hole
    /// in the ceiling, or that of the caves above, over a pool of cold.
    pub fn comes_in(self) -> Option<Air> {
        match self {
            Country::Skylight => Some(Air::new(27.0, 0.88)),
            Country::IcePocket => Some(Air::new(9.0, 0.97)),
            _ => None,
        }
    }
}

/// Its trunk. All in shares of its length; the cuts lie evenly along it.
#[derive(Clone, Copy, Debug)]
pub struct Trunk {
    /// Of each cut: how far it reaches up, down and aside, and how far its
    /// middle lies over the straight line.
    pub cuts: [[f32; 4]; CUTS],
    /// It stands on end: its first cut is above and its last below, and its
    /// limbs go round it.
    pub round: bool,
    /// Into how many rings it is parted, and how deep between them.
    pub rings: f32,
    pub deep: f32,
    /// How far a plate on each ring stands out over the next.
    pub plates: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// Bears it, with a knee.
    Walk,
    /// Bears it, soft and without one.
    Stub,
    /// Feels.
    Whip,
    /// Takes hold.
    Grasp,
    /// Rows.
    Oar,
    /// Breathes: a feather of blood.
    Gill,
    /// Skin between it and the body.
    Wing,
    /// One before its face, that bends every way and has a claw.
    Trunk,
    /// Hangs down.
    Thread,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foot {
    None,
    Point,
    /// Holds on smooth stone.
    Pad,
    Claw,
    /// A fan for water.
    Fan,
    /// Long toes with skin between them; the hand lies flat.
    Web,
    /// Bulb with light in it.
    Bulb,
}

/// One sort of its limbs.
#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub sort: Sort,
    /// How many pairs; or, on one that is round, how many.
    pub many: usize,
    /// From where to where along the trunk, from 0 to 1.
    pub from: f32,
    pub to: f32,
    /// How far up its side they grow, from -1 under it to 1 on its back.
    pub high: f32,
    /// How long, and how that is parted: hip, thigh, shin, foot.
    pub long: f32,
    pub parts: [f32; 4],
    /// Half as wide as this at its root and at its end.
    pub thick: [f32; 2],
    /// How far aside its foot stands, in shares of how long it is; and which
    /// way the first and the last of them point, from -1 back to 1 ahead.
    pub wide: f32,
    pub fan: [f32; 2],
    pub foot: Foot,
    /// How long the thorns on it are.
    pub thorns: f32,
    pub root: Vec3,
    pub tip: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouth {
    /// None to be seen, or under it.
    Under,
    /// Two that close from the sides.
    Fangs,
    /// Jaws one over the other, with teeth.
    Jaws,
    /// A ring of teeth.
    Ring,
    /// Lips that scrape.
    Rasp,
}

#[derive(Clone, Copy, Debug)]
pub struct Head {
    pub mouth: Mouth,
    /// How large that is.
    pub gape: f32,
    /// How many eyes, how wide each is, and how much of them is left: 0 for a
    /// scar under the skin, 1 for one that sees.
    pub eyes: usize,
    pub eye: f32,
    pub sees: f32,
    pub iris: Vec3,
    /// Pits that feel warmth, on each side.
    pub pits: usize,
    /// How long its ears are.
    pub ears: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skin {
    /// Never dry, and light goes into it.
    Wet,
    /// Plates and joints, as of a crab.
    Shell,
    /// Thick and cracked.
    Hide,
    /// Hair in strands.
    Fleece,
    Scales,
}

#[derive(Clone, Copy, Debug)]
pub struct Coat {
    pub skin: Skin,
    pub back: Vec3,
    pub flank: Vec3,
    pub belly: Vec3,
    pub head: Vec3,
    /// Bands round it: how many, how wide each is, and in what.
    pub bands: f32,
    pub banded: f32,
    pub band: Vec3,
    /// Spots: how many, how wide, and in what.
    pub strewn: f32,
    pub spot: f32,
    pub spots: Vec3,
    /// How much of what is in it can be seen, and what colour that is.
    pub glass: f32,
    pub gut: Vec3,
    /// How long its hair is.
    pub fur: f32,
}

/// What few have.
#[derive(Clone, Copy, Debug)]
pub struct Rare {
    /// A shell of two halves on its back, flat enough for things to grow on:
    /// half how wide.
    pub shell: f32,
    /// A sail along its back, and how high.
    pub sail: f32,
    /// Horns as a stag beetle's, and how long.
    pub horns: f32,
    /// It carries hewn stone, with a lamp that still burns: how large.
    pub stone: f32,
    /// It is not one but so many.
    pub swarm: usize,
    /// How large each of those is, and how many times its own weight it bears.
    pub mote: f32,
    pub holds: f32,
    /// Spines along its back.
    pub spines: f32,
    /// Broken plates on its back and flanks: how large.
    pub shards: f32,
    /// Chimneys on its back that let steam out: how high.
    pub vents: f32,
    /// What ran down its flanks and set: how far.
    pub drips: f32,
    /// A fold of thin skin along its back, round its tail and under it: how
    /// high.
    pub fin: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Glow {
    pub ink: Vec3,
    /// How much its bulbs, its spots and its edges give.
    pub bulbs: f32,
    pub spots: f32,
    pub edges: f32,
    pub beat: f32,
}

/// Where it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    /// On floors that are not too steep.
    Floor,
    /// Wherever there is rock, over one's head too.
    Rock,
    /// It stays on the roof.
    Roof,
    Water,
    Air,
}

/// What it notices by. None of it is light, but for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    /// What it can reach with its feelers.
    Touch,
    /// What makes the rock or the water shake.
    Tremor,
    Sound,
    Warmth,
    /// The current every muscle gives off in water.
    Current,
    Scent,
    Sight,
}

/// What one kind does that others do not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quirk {
    /// Taps before it with its whips, and strikes at what they find.
    Taps,
    /// It hardly moves for hours: whoever eats once in years must not.
    Fasts,
    /// Swims on its back.
    Upturned,
    /// Hangs threads with light, and hauls in what sticks to them.
    Angles,
    /// Picks slime up with its trunk, and brings it to its mouth.
    Picks,
    /// Leaves slime behind it, which others eat.
    Smears,
    /// Goes to whoever has caught something: the web is everybody's.
    Shares,
    /// Goes to and fro between bad air and good.
    Commutes,
    /// Turns with no front to turn: any leg can lead.
    Headless,
    /// Lifts two feet at a time off the hot ground, and shows its sail.
    Cools,
    /// Stands close to its own for warmth.
    Huddles,
    /// Sits still under the light, and leaps.
    Ambushes,
    /// Calls, and hears where the walls are.
    Calls,
    /// Clicks back at whoever calls, and spoils what that hears.
    Jams,
    /// Falls apart, and comes together again.
    Scatters,
    /// Shuts its stone and is a piece of the ruin.
    Pretends,
    /// Carries spores to where it eats.
    Sows,
}

#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub goes: Goes,
    pub sense: Sense,
    pub quirk: Quirk,
    /// How fast it goes when nothing is the matter, and when something is,
    /// in metres a second.
    pub cruise: f32,
    pub burst: f32,
    /// How far over the rock its middle is, in shares of its length.
    pub stands: f32,
    /// How easily it is frightened, and how much it eats others, from 0 to 1.
    pub shy: f32,
    pub hunts: f32,
    /// How many there are together.
    pub together: usize,
    /// How far ahead a foot is set, in shares of how long a leg is.
    pub stride: f32,
    /// How long it is hard in its spine: 0 bends as a rope, 1 not at all.
    pub stiff: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Genes {
    /// In metres, from its nose to its end.
    pub long: f32,
    pub trunk: Trunk,
    pub limbs: [Option<Limb>; SORTS],
    pub head: Head,
    pub coat: Coat,
    pub rare: Rare,
    pub glow: Option<Glow>,
    pub way: Way,
    /// Where it lives, the first most of all.
    pub homes: [Option<Country>; 3],
}

impl Genes {
    pub fn limbs(&self) -> impl Iterator<Item = (usize, &Limb)> {
        self.limbs
            .iter()
            .enumerate()
            .filter_map(|(k, l)| l.as_ref().map(|l| (k, l)))
    }

    /// Its trunk at a share of its length: up, down, aside and the middle.
    pub fn cut(&self, f: f32) -> [f32; 4] {
        let at = f.clamp(0.0, 1.0) * (CUTS - 1) as f32;
        let k = (at as usize).min(CUTS - 2);
        let t = at - k as f32;
        std::array::from_fn(|n| {
            self.trunk.cuts[k][n] + (self.trunk.cuts[k + 1][n] - self.trunk.cuts[k][n]) * t
        })
    }

    /// One of a colony.
    pub fn member(&self) -> Member {
        Member::beetle(self.rare.mote * self.long)
    }

    /// The same colony with so many in it, on a world that pulls so. Each
    /// stays as large as it is.
    ///
    /// Its body is a skin of members, so its length goes with the root of how
    /// many they are. Its legs have to bear it: twice as many need legs of
    /// twice as many abreast, so what is over for their length is always the
    /// same, and only a weaker pull makes them longer.
    pub fn crowd(&self, many: usize, pull: Pull) -> Genes {
        let one = self.member();
        let (size, holds) = (one.half, one.holds(pull));
        let long = shapes::trunk_long(many) * size;
        let mut limbs = self.limbs;
        let mut high = 0.0;
        for l in limbs.iter_mut().flatten().filter(|l| l.sort == Sort::Walk) {
            let (leg, _) = shapes::leg(many, holds);
            l.long = leg * size / long;
            high = 0.72 * l.long;
        }
        Genes {
            long,
            limbs,
            rare: Rare {
                swarm: many,
                mote: size / long,
                holds,
                ..self.rare
            },
            way: Way {
                stands: high + 0.09,
                ..self.way
            },
            ..*self
        }
    }

    /// How far its trunk reaches up, down and aside there, in metres.
    /// A place on top of its shell, seen from the spine there, in lengths:
    /// `aside` from -1 to 1. Nearly flat, and lower at its rim.
    pub fn shelf(&self, f: f32, aside: f32) -> Vec3 {
        let t = ((f - 0.30) / 0.62).clamp(0.0, 1.0);
        let wide = self.rare.shell * (0.78 + 0.62 * t - 1.02 * t * t * t);
        let top = 0.072 + 0.020 * (t * std::f32::consts::PI).sin() - 0.030 * t * t;
        Vec3::new(0.0, top - 0.016 * aside * aside, aside * wide)
    }

    pub fn trunk_at(&self, f: f32) -> [f32; 3] {
        let [up, down, side, _] = self.cut(f);
        [up * self.long, down * self.long, side * self.long]
    }

    /// In kilograms: a body weighs what its water does.
    pub fn mass(&self) -> f32 {
        let step = self.long / (CUTS - 1) as f32;
        let area = |c: &[f32; 4]| 1.571 * (c[0] + c[1]) * c[2] * self.long * self.long;
        let trunk: f32 = self
            .trunk
            .cuts
            .windows(2)
            .map(|w| 0.5 * (area(&w[0]) + area(&w[1])) * step)
            .sum();
        let limbs: f32 = self
            .limbs()
            .map(|(_, l)| {
                let half = 0.5 * (l.thick[0] + l.thick[1]);
                let sides = if self.trunk.round { 1.0 } else { 2.0 };
                l.many as f32
                    * sides
                    * std::f32::consts::PI
                    * half
                    * half
                    * l.long
                    * self.long.powi(3)
            })
            .sum();
        let swarm = self.rare.swarm as f32 * self.member().mass() / 1000.0;
        let body = if self.rare.swarm > 0 {
            0.0
        } else {
            trunk + limbs
        };
        // And stone is two and a half times as heavy as water; but its house is
        // hollowed out to a wall, or it could not lift it.
        1000.0 * (body + swarm) + 2500.0 * 0.22 * (self.rare.stone * self.long).powi(3)
    }
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
