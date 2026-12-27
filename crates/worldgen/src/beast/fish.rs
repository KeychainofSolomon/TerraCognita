//! Fish, by hand, of parts that others can have.
//!
//! No fish here is a model of its own. Each is a set of `Genes`: a trunk told
//! at twelve stations from nose to tail, a jaw, an eye, fins by the place
//! where they grow, a skin, and a few things that most have none of: barbels,
//! spines, frills, armour, a lure, arms about the mouth, a sword, a hammer, a
//! spiral of teeth, lobes to row with, a shell. Every part fits every other,
//! for each is told in shares of the length and grows where the trunk under
//! it is. So the forty-two that were made by hand (`fish/stock.rs`) are as
//! many places among endless ones, and there are two ways on from them:
//!
//! - **as they are**, for whoever wants that fish and no other;
//! - **as a stock of parts**: `Genes::cross` takes each part whole from one
//!   parent or the other, or mixes two of a kind, and `Genes::drift` moves
//!   the numbers of it a little, never beyond what `within` allows. What is
//!   chosen among the young is for others to say; the body only answers how
//!   it swims (`fish/swim.rs`), by its shape and nothing else.
//!
//! A squid is told the same way, though it is no fish: its nose is where its
//! arms grow, its hind end is the tip of its mantle, and it swims by blowing.
//! So a fish may have arms, and a squid a lure.
//!
//! `fish/hybrids.rs` has twenty-five more, of three sizes, that are nothing but
//! parts of these put together, and the kinds of living light to give them.
//! `fish/build.rs` makes the body of them, `fish/life.rs` lets them live.

mod build;
pub mod climate;
pub mod habits;
mod hybrids;
pub mod life;
mod stock;
pub mod swim;
#[cfg(test)]
mod tests;

pub use build::Fish;
pub use climate::{Place, Zone};
pub use habits::{Habit, Habits};
pub use hybrids::{Hybrid, Light, Size};
pub(super) use stock::ink;
pub use swim::{Able, Motion, spouts};

use super::nature::Hours;
use super::{Dice, smooth};
use crate::sea::dwellers::Span;
use glam::Vec3;

/// Where the cuts of a trunk lie, from nose to the root of the tail.
pub const STATIONS: [f32; 12] = [
    0.0, 0.03, 0.08, 0.15, 0.24, 0.34, 0.45, 0.57, 0.69, 0.80, 0.90, 1.0,
];

/// Those made by hand: the first twelve, ten that died out long ago, twenty
/// that live now, and twenty-five of all climates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stock {
    Dunkleosteus,
    FlyingFish,
    Opah,
    FightingFish,
    Cod,
    Salmon,
    Tarpon,
    Sardine,
    Puffer,
    FrilledShark,
    Monkfish,
    GiantSquid,
    // Of seas that are no more.
    Helicoprion,
    Stethacanthus,
    Xiphactinus,
    Tylosaurus,
    Ophthalmosaurus,
    Elasmosaurus,
    Endoceras,
    Anomalocaris,
    Cephalaspis,
    Tiktaalik,
    // Of the sea there is.
    BluefinTuna,
    Swordfish,
    GreatWhite,
    Hammerhead,
    Manta,
    Moray,
    Lionfish,
    Sunfish,
    Halibut,
    Clownfish,
    MoorishIdol,
    Sturgeon,
    Barracuda,
    Cowfish,
    Oarfish,
    Parrotfish,
    // Of rivers and lakes.
    Pike,
    Wels,
    Koi,
    Piranha,
    // Of the climates, from the ice to the middle of the world.
    GreenlandShark,
    ArcticChar,
    PolarCod,
    Icefish,
    ColossalSquid,
    Wolffish,
    Porbeagle,
    Redfish,
    Herring,
    Lumpsucker,
    Muskellunge,
    Garibaldi,
    LeopardShark,
    WolfEel,
    HumboldtSquid,
    MahiMahi,
    Sheepshead,
    BlueMarlin,
    PeacockFlounder,
    RibbonEel,
    Angelfish,
    YellowfinTuna,
    WhiteSpottedPuffer,
    Mandarin,
    RedtailCatfish,
}

impl Stock {
    pub const ALL: [Stock; 67] = [
        Stock::Dunkleosteus,
        Stock::FlyingFish,
        Stock::Opah,
        Stock::FightingFish,
        Stock::Cod,
        Stock::Salmon,
        Stock::Tarpon,
        Stock::Sardine,
        Stock::Puffer,
        Stock::FrilledShark,
        Stock::Monkfish,
        Stock::GiantSquid,
        Stock::Helicoprion,
        Stock::Stethacanthus,
        Stock::Xiphactinus,
        Stock::Tylosaurus,
        Stock::Ophthalmosaurus,
        Stock::Elasmosaurus,
        Stock::Endoceras,
        Stock::Anomalocaris,
        Stock::Cephalaspis,
        Stock::Tiktaalik,
        Stock::BluefinTuna,
        Stock::Swordfish,
        Stock::GreatWhite,
        Stock::Hammerhead,
        Stock::Manta,
        Stock::Moray,
        Stock::Lionfish,
        Stock::Sunfish,
        Stock::Halibut,
        Stock::Clownfish,
        Stock::MoorishIdol,
        Stock::Sturgeon,
        Stock::Barracuda,
        Stock::Cowfish,
        Stock::Oarfish,
        Stock::Parrotfish,
        Stock::Pike,
        Stock::Wels,
        Stock::Koi,
        Stock::Piranha,
        Stock::GreenlandShark,
        Stock::ArcticChar,
        Stock::PolarCod,
        Stock::Icefish,
        Stock::ColossalSquid,
        Stock::Wolffish,
        Stock::Porbeagle,
        Stock::Redfish,
        Stock::Herring,
        Stock::Lumpsucker,
        Stock::Muskellunge,
        Stock::Garibaldi,
        Stock::LeopardShark,
        Stock::WolfEel,
        Stock::HumboldtSquid,
        Stock::MahiMahi,
        Stock::Sheepshead,
        Stock::BlueMarlin,
        Stock::PeacockFlounder,
        Stock::RibbonEel,
        Stock::Angelfish,
        Stock::YellowfinTuna,
        Stock::WhiteSpottedPuffer,
        Stock::Mandarin,
        Stock::RedtailCatfish,
    ];

    /// Whether it lives in rivers and lakes, and not in the sea.
    pub fn sweet(self) -> bool {
        self.genes().way.place == Place::River
    }
}

/// How far the trunk reaches from its middle at each station, in shares of
/// its length: to the back, to the belly, and to either side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trunk {
    pub back: [f32; 12],
    pub belly: [f32; 12],
    pub side: [f32; 12],
    /// How much higher than the middle the nose is.
    pub nose: f32,
}

/// Both jaws: how far back the mouth goes, how high on the head its line is
/// (0 is the middle), how long teeth are and how many, how much larger the
/// foremost are, how far the snout hooks down, and how thick lips are. Some
/// have bare bone in place of teeth, ground to a shear against that of the
/// other jaw: `blade` is how high its foremost point stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jaw {
    pub long: f32,
    pub line: f32,
    pub teeth: f32,
    pub many: f32,
    pub front: f32,
    pub hook: f32,
    pub lips: f32,
    pub blade: f32,
    /// How large the spiral is that all teeth of its lower jaw stand in.
    pub whorl: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    /// Behind the nose; how high up its side, 0.25 being the middle and 0.5
    /// the back; and half its width.
    pub at: f32,
    pub high: f32,
    pub half: f32,
    pub iris: Vec3,
    /// How far it stands off on a stalk; and whether both are on its left
    /// side, which one that lies on its right has turned up.
    pub stalk: f32,
    pub both: f32,
}

/// A fin: rays that fan out from its root.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fin {
    /// From where to where along the trunk its root goes, and for paired ones
    /// how high up the side.
    pub from: f32,
    pub to: f32,
    pub high: f32,
    /// How long its longest ray is, and of that each from front to back.
    pub long: f32,
    pub rays: [f32; 5],
    /// How far its first and its last ray lean back, in radians: 0 stands
    /// straight off the body.
    pub lean: [f32; 2],
    /// How far beyond the skin between them the rays go.
    pub fringe: f32,
    /// How softly it trails.
    pub veil: f32,
    /// Of paired ones: 0 lies out flat as a wing, 1 stands up as a paddle.
    pub stands: f32,
    pub root: Vec3,
    pub tip: Vec3,
}

/// What a tail ends in: rays from its upper lobe round to its lower.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tail {
    pub long: f32,
    pub rays: [f32; 7],
    /// How far from straight back its outermost rays stand, in radians.
    pub spread: f32,
    pub fringe: f32,
    pub veil: f32,
    pub root: Vec3,
    pub tip: Vec3,
}

/// Where a fin may grow. Paired ones stand on both sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Dorsal,
    DorsalTwo,
    DorsalThree,
    Anal,
    AnalTwo,
    Pectoral,
    Pelvic,
}

impl Slot {
    pub const ALL: [Slot; 7] = [
        Slot::Dorsal,
        Slot::DorsalTwo,
        Slot::DorsalThree,
        Slot::Anal,
        Slot::AnalTwo,
        Slot::Pectoral,
        Slot::Pelvic,
    ];

    pub fn paired(self) -> bool {
        matches!(self, Slot::Pectoral | Slot::Pelvic)
    }

    fn above(self) -> bool {
        matches!(self, Slot::Dorsal | Slot::DorsalTwo | Slot::DorsalThree)
    }
}

/// How it is covered and coloured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coat {
    /// Back, flank, belly and head, and how much the head is of its own ink.
    pub back: Vec3,
    pub flank: Vec3,
    pub belly: Vec3,
    pub head: Vec3,
    pub masked: f32,
    /// How far down the back's ink goes (1 is the ridge, -1 the keel), and
    /// how far up the belly's.
    pub down: f32,
    pub up: f32,
    /// How large scales are, in shares of its length; 0 is bare skin.
    pub scales: f32,
    /// Spots: their ink, half their width, how many, and how far down.
    pub spots: Vec3,
    pub spot: f32,
    pub strewn: f32,
    pub reach: f32,
    /// A line along the side.
    pub line: Vec3,
    pub lined: f32,
    /// How much it shines.
    pub gloss: f32,
    /// Bands round its body: how many, how much of the way between them they
    /// take up, and their ink.
    pub bands: f32,
    pub banded: f32,
    pub band: Vec3,
    /// Stripes along it: how many on either side, and their ink.
    pub stripes: f32,
    pub stripe: Vec3,
    /// How far each spot has a ring round it, and the ink of that.
    pub rings: f32,
    pub ring: Vec3,
}

/// What few have.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rare {
    /// How long, in shares of its length.
    pub barbel: f32,
    pub spines: f32,
    /// How far it can blow itself up: 1 is to a ball.
    pub puffs: f32,
    /// How far gill frills stand off.
    pub frills: f32,
    /// How far back from the nose armour goes.
    pub armour: f32,
    /// How long the rod on its head is that it fishes with.
    pub lure: f32,
    /// How long the ragged tags are that hide its outline.
    pub tags: f32,
    /// How long its eight arms are; its two tentacles are longer.
    pub arms: f32,
    /// How plain the false eye near its hind end is, from 0 to 1: with its
    /// arms laid together behind it, a squid that swims tail first is a fish
    /// to whoever does not come too near.
    pub decoy: f32,
    /// How long the sword is that its upper jaw ends in.
    pub bill: f32,
    /// How far its head goes out to either side, as that of a hammer.
    pub hammer: f32,
    /// How high the board on its back stands, that is set with teeth.
    pub anvil: f32,
    /// How long its horns are: forward from the brow, or, below 0, back from
    /// the corners of its head.
    pub horns: f32,
    /// How large the plates of bone in rows along it are.
    pub scutes: f32,
    /// How long the lobes along its sides are that it rows with.
    pub lobes: f32,
    /// How long the two jointed limbs before its mouth are.
    pub claws: f32,
    /// How long the feelers on its lip are.
    pub whiskers: f32,
    /// Whether it lives in a shell, which is what its trunk is then.
    pub shell: f32,
}

/// The light it makes. No two that make light do it alike, and each of these
/// is a way some living thing has: see `Light`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub ink: Vec3,
    /// Lanterns in rows along its belly, on each side.
    pub rows: f32,
    /// And strewn over all of it.
    pub strewn: f32,
    /// How bright the rays of its fins are, the hems of its frills and the
    /// tips of its spines.
    pub veins: f32,
    /// A band along its side.
    pub band: f32,
    /// How large a lamp it carries, in lengths: on its lure or its barbel if
    /// it has one, or at the ends of its arms, or else under its eyes.
    pub lamp: f32,
    /// How often it swells in a second, how far it goes out between, and how
    /// much it runs along the body: 0 is all of it at once.
    pub beat: f32,
    pub ebbs: f32,
    pub runs: f32,
}

/// How it goes and lives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// How many waves are on its body at once, and how much of the sway its
    /// head has. An eel has much of both, a tunny little.
    pub waves: f32,
    pub loose: f32,
    /// How much of its push comes from its breast fins, and how much from
    /// blowing water out of itself.
    pub flaps: f32,
    pub jets: f32,
    /// How much heavier than water it is, for it has no air in it, or bone
    /// about it.
    pub sinks: f32,
    /// How many swim together, and how readily it hunts and is frightened.
    pub shoals: f32,
    /// Between which depths it lives by day and by night, in metres; and how
    /// much it keeps to the ground: 1 lies on it.
    pub day: [f32; 2],
    pub night: [f32; 2],
    pub floor: f32,
    /// How far over on its side it swims and lies, in radians.
    pub tips: f32,
    pub hunts: f32,
    pub shy: f32,
    /// Of a school: how close they keep, in lengths; how much they go all one
    /// way; how much of their time they go round and round; and how tight a
    /// ball they make when they are hunted.
    pub close: f32,
    pub lines: f32,
    pub mills: f32,
    pub balls: f32,
    pub hours: Hours,
    /// From how cold to how warm the water may be, in degrees: it rises from
    /// nothing to its best, and falls again. And what sort of place it is at
    /// home in.
    pub warmth: Span,
    pub place: Place,
}

/// How many metres of depth one metre stands for: the ways up and down of a
/// real sea do not fit into one that can be looked at.
pub const DEPTHS: f32 = 15.0;

impl Way {
    /// Between which depths it lives at an hour, in metres of this sea.
    pub fn band(&self, hour: f32) -> [f32; 2] {
        let dark = 1.0 - super::yard::daylight(hour);
        [0, 1].map(|k| mix(self.day[k], self.night[k], dark) / DEPTHS)
    }
}

/// All that a fish is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Genes {
    /// From nose to the root of its tail, in metres.
    pub long: f32,
    pub trunk: Trunk,
    pub jaw: Jaw,
    pub eye: Eye,
    pub tail: Tail,
    pub fins: [Option<Fin>; 7],
    pub coat: Coat,
    pub rare: Rare,
    pub glow: Option<Glow>,
    pub way: Way,
    pub habits: Habits,
}

/// Which parent each part is of: 0 and 1, and 0.5 of both.
pub type From2 = Vec<(&'static str, f32)>;

/// A number that may drift, with how little and how much it may be.
fn within(v: &mut f32, (least, most): (f32, f32), much: f32, dice: &mut Dice) {
    let roll = dice.roll() + dice.roll() - 1.0;
    // Of what it is, and of what it may be, so that nothing stays at nothing.
    let step = roll * much * (0.75 * v.abs() + 0.10 * (most - least));
    *v = (*v + step).clamp(least, most);
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn all<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    std::array::from_fn(|k| mix(a[k], b[k], t))
}

impl Trunk {
    fn mixed(&self, o: &Self, t: f32) -> Self {
        Self {
            back: all(self.back, o.back, t),
            belly: all(self.belly, o.belly, t),
            side: all(self.side, o.side, t),
            nose: mix(self.nose, o.nose, t),
        }
    }

    /// Its three reaches at a place between nose and tail.
    pub fn at(&self, f: f32) -> [f32; 3] {
        let f = f.clamp(0.0, 1.0);
        let k = STATIONS.partition_point(|s| *s <= f).clamp(1, 11);
        let t = (f - STATIONS[k - 1]) / (STATIONS[k] - STATIONS[k - 1]);
        [self.back, self.belly, self.side].map(|r| mix(r[k - 1], r[k], t))
    }

    /// How high its middle is there.
    pub fn axis(&self, f: f32) -> f32 {
        self.nose * (1.0 - smooth(0.0, 0.40, f))
    }
}

impl Fin {
    fn mixed(&self, o: &Self, t: f32) -> Self {
        Self {
            from: mix(self.from, o.from, t),
            to: mix(self.to, o.to, t),
            high: mix(self.high, o.high, t),
            long: mix(self.long, o.long, t),
            rays: all(self.rays, o.rays, t),
            lean: all(self.lean, o.lean, t),
            fringe: mix(self.fringe, o.fringe, t),
            veil: mix(self.veil, o.veil, t),
            stands: mix(self.stands, o.stands, t),
            root: self.root.lerp(o.root, t),
            tip: self.tip.lerp(o.tip, t),
        }
    }

    /// How long the ray at a place across it is, from 0 in front to 1.
    fn ray(&self, u: f32) -> f32 {
        let at = u.clamp(0.0, 1.0) * 4.0;
        let k = (at as usize).min(3);
        self.long * mix(self.rays[k], self.rays[k + 1], at - k as f32)
    }

    /// Of its length, squared, how much it is wide.
    pub fn area(&self) -> f32 {
        // Between each ray and the next: the wedge, and the strip of the root.
        (0..8)
            .map(|k| {
                let (a, b) = (self.ray(k as f32 / 8.0), self.ray((k + 1) as f32 / 8.0));
                let turn = (self.lean[1] - self.lean[0]).abs() / 8.0;
                let lean = mix(self.lean[0], self.lean[1], (k as f32 + 0.5) / 8.0);
                let strip = (self.to - self.from).abs() / 8.0 * lean.cos().abs();
                0.5 * a * b * turn.sin() + strip * 0.5 * (a + b)
            })
            .sum()
    }
}

impl Tail {
    fn mixed(&self, o: &Self, t: f32) -> Self {
        Self {
            long: mix(self.long, o.long, t),
            rays: all(self.rays, o.rays, t),
            spread: mix(self.spread, o.spread, t),
            fringe: mix(self.fringe, o.fringe, t),
            veil: mix(self.veil, o.veil, t),
            root: self.root.lerp(o.root, t),
            tip: self.tip.lerp(o.tip, t),
        }
    }

    fn ray(&self, u: f32) -> f32 {
        let at = u.clamp(0.0, 1.0) * 6.0;
        let k = (at as usize).min(5);
        self.long * mix(self.rays[k], self.rays[k + 1], at - k as f32)
    }

    /// Its area, and how high it is from tip to tip.
    pub fn size(&self) -> (f32, f32) {
        let turn = 2.0 * self.spread / 12.0;
        let area = (0..12)
            .map(|k| {
                let (a, b) = (self.ray(k as f32 / 12.0), self.ray((k + 1) as f32 / 12.0));
                0.5 * a * b * turn.sin()
            })
            .sum::<f32>();
        let high = (0..=12)
            .map(|k| {
                let u = k as f32 / 12.0;
                self.ray(u) * (self.spread * (1.0 - 2.0 * u)).sin()
            })
            .fold((0.0f32, 0.0f32), |(a, b), y| (a.min(y), b.max(y)));
        (area, high.1 - high.0)
    }
}

impl Genes {
    /// A young one of two: each part whole from one of them, or, where both
    /// have such a part, now and then between the two. And what is whose.
    pub fn cross(a: &Self, b: &Self, seed: u64) -> (Self, From2) {
        let mut dice = Dice(seed ^ 0x00f1_5b0d);
        let mut of = From2::new();
        // Of a third or so of all parts it has something of both.
        let mut share = |name: &'static str| {
            let t = match dice.roll() {
                r if r < 0.35 => 0.0,
                r if r < 0.70 => 1.0,
                _ => 0.3 + 0.4 * dice.roll(),
            };
            of.push((name, t));
            t
        };
        let whole = |t: f32| if t < 0.5 { a } else { b };
        let trunk = share("trunk");
        let jaw = share("jaw");
        let eye = share("eye");
        let tail = share("tail");
        let coat = share("skin");
        let rare = share("what few have");
        let light = share("light").round();
        let way = share("way of swimming");
        const NAMES: [&str; 7] = [
            "back fin",
            "second back fin",
            "third back fin",
            "belly fin",
            "second belly fin",
            "breast fins",
            "hip fins",
        ];
        let fins = std::array::from_fn(|k| match (&a.fins[k], &b.fins[k]) {
            (None, None) => None,
            (Some(p), Some(q)) => Some(p.mixed(q, share(NAMES[k]))),
            _ => whole(share(NAMES[k]).round()).fins[k],
        });
        let habits = share("habits");
        let home = share("climate").round();
        // A fin that one has and the other has not is there or it is not.
        for part in &mut of {
            let k = NAMES.iter().position(|n| *n == part.0);
            if k.is_some_and(|k| a.fins[k].is_some() != b.fins[k].is_some()) {
                part.1 = part.1.round();
            }
        }
        let (r, q) = (&a.rare, &b.rare);
        let young = Self {
            // As long as the two are, on the scale on which both are lengths.
            long: a.long.powf(0.5) * b.long.powf(0.5),
            trunk: a.trunk.mixed(&b.trunk, trunk),
            jaw: whole(jaw).jaw,
            eye: whole(eye).eye,
            tail: a.tail.mixed(&b.tail, tail),
            fins,
            coat: whole(coat).coat,
            rare: Rare {
                barbel: mix(r.barbel, q.barbel, rare),
                spines: mix(r.spines, q.spines, rare),
                puffs: mix(r.puffs, q.puffs, rare),
                frills: mix(r.frills, q.frills, rare),
                armour: mix(r.armour, q.armour, rare),
                lure: mix(r.lure, q.lure, rare),
                tags: mix(r.tags, q.tags, rare),
                arms: mix(r.arms, q.arms, rare),
                decoy: mix(r.decoy, q.decoy, rare),
                bill: mix(r.bill, q.bill, rare),
                hammer: mix(r.hammer, q.hammer, rare),
                anvil: mix(r.anvil, q.anvil, rare),
                horns: mix(r.horns, q.horns, rare),
                scutes: mix(r.scutes, q.scutes, rare),
                lobes: mix(r.lobes, q.lobes, rare),
                claws: mix(r.claws, q.claws, rare),
                whiskers: mix(r.whiskers, q.whiskers, rare),
                shell: mix(r.shell, q.shell, rare).round(),
            },
            glow: whole(light).glow,
            way: Way {
                warmth: whole(home).way.warmth,
                place: whole(home).way.place,
                ..whole(way).way
            },
            habits: Habits::NONE,
        };
        let young = Self {
            habits: a.habits.crossed(&b.habits, habits, &mut dice),
            ..young
        };
        for part in &mut of {
            if matches!(
                part.0,
                "climate" | "jaw" | "eye" | "skin" | "light" | "way of swimming"
            ) {
                part.1 = part.1.round();
            }
        }
        (young.kept(), of)
    }

    /// The same, a little otherwise in every number, and in none beyond what
    /// a body of these parts can be. `much` of 1 is a large step.
    pub fn drift(&self, much: f32, seed: u64) -> Self {
        let mut g = *self;
        let dice = &mut Dice(seed ^ 0xd21f_7000);
        let mut to = |v: &mut f32, least: f32, most: f32| within(v, (least, most), much, dice);
        let mut long = g.long.ln();
        to(&mut long, 0.03f32.ln(), 9.5f32.ln());
        g.long = long.exp();
        // A trunk is changed as a whole, in front and behind, and not cut by
        // cut, or it would be all lumps.
        for reach in [&mut g.trunk.back, &mut g.trunk.belly, &mut g.trunk.side] {
            let (mut whole, mut front, mut behind) = (1.0, 1.0, 1.0);
            to(&mut whole, 0.6, 1.6);
            to(&mut front, 0.7, 1.4);
            to(&mut behind, 0.7, 1.4);
            for (r, f) in reach.iter_mut().zip(STATIONS) {
                let by = mix(front, behind, smooth(0.15, 0.80, f));
                *r = (*r * whole * by).clamp(0.006, 0.36);
            }
        }
        to(&mut g.trunk.nose, -0.06, 0.06);
        to(&mut g.jaw.long, 0.03, 0.22);
        to(&mut g.jaw.line, -0.55, 0.45);
        to(&mut g.jaw.teeth, 0.0, 0.05);
        to(&mut g.jaw.many, 0.0, 26.0);
        to(&mut g.jaw.front, 0.0, 1.5);
        to(&mut g.jaw.hook, 0.0, 1.0);
        to(&mut g.jaw.lips, 0.0, 0.03);
        if g.jaw.blade > 0.0 {
            to(&mut g.jaw.blade, 0.03, 0.085);
        }
        if g.jaw.whorl > 0.0 {
            to(&mut g.jaw.whorl, 0.02, 0.08);
        }
        to(&mut g.eye.at, 0.03, 0.22);
        to(&mut g.eye.high, 0.24, 0.42);
        to(&mut g.eye.half, 0.006, 0.042);
        if g.tail.long > 0.0 {
            to(&mut g.tail.long, 0.05, 0.95);
        }
        to(&mut g.tail.spread, 0.03, 1.65);
        to(&mut g.tail.veil, 0.0, 1.0);
        for r in &mut g.tail.rays {
            to(r, 0.15, 1.0);
        }
        for fin in g.fins.iter_mut().flatten() {
            let wide = fin.to - fin.from;
            to(&mut fin.from, 0.12, 0.97 - wide);
            fin.to = fin.from + wide;
            to(&mut fin.long, 0.015, 1.05);
            to(&mut fin.lean[0], -0.2, 1.45);
            to(&mut fin.lean[1], 0.0, 1.55);
            to(&mut fin.veil, 0.0, 1.0);
            for r in &mut fin.rays {
                to(r, 0.10, 1.0);
            }
        }
        to(&mut g.coat.down, -0.6, 0.9);
        to(&mut g.coat.up, -0.95, 0.4);
        to(&mut g.coat.strewn, 0.0, 240.0);
        to(&mut g.coat.spot, 0.003, 0.07);
        if g.coat.bands > 0.0 {
            to(&mut g.coat.bands, 1.0, 8.0);
            to(&mut g.coat.banded, 0.1, 0.9);
        }
        for ink in [
            &mut g.coat.back,
            &mut g.coat.flank,
            &mut g.coat.belly,
            &mut g.coat.spots,
        ] {
            let mut light = 1.0;
            to(&mut light, 0.6, 1.5);
            *ink = (*ink * light).clamp(Vec3::splat(0.002), Vec3::splat(0.36));
        }
        // What it has none of does not come by a drift: that takes a parent.
        for (rare, most) in [
            (&mut g.rare.barbel, 0.20),
            (&mut g.rare.spines, 0.16),
            (&mut g.rare.puffs, 1.0),
            (&mut g.rare.frills, 0.06),
            (&mut g.rare.armour, 0.45),
            (&mut g.rare.lure, 0.6),
            (&mut g.rare.tags, 0.05),
            (&mut g.rare.arms, 1.6),
            (&mut g.rare.decoy, 1.0),
            (&mut g.rare.bill, 0.6),
            (&mut g.rare.hammer, 0.34),
            (&mut g.rare.anvil, 0.16),
            (&mut g.rare.horns, 0.2),
            (&mut g.rare.scutes, 0.05),
            (&mut g.rare.lobes, 0.3),
            (&mut g.rare.claws, 0.5),
            (&mut g.rare.whiskers, 0.5),
        ] {
            if *rare > 0.0 {
                to(rare, 0.0, most);
            }
        }
        if let Some(glow) = &mut g.glow {
            for (v, most) in [
                (&mut glow.rows, 22.0),
                (&mut glow.strewn, 120.0),
                (&mut glow.veins, 1.0),
                (&mut glow.band, 1.0),
                (&mut glow.lamp, 0.05),
            ] {
                if *v > 0.0 {
                    to(v, 0.0, most);
                }
            }
            to(&mut glow.beat, 0.05, 1.6);
            to(&mut glow.ebbs, 0.0, 1.0);
            to(&mut glow.runs, 0.0, 2.5);
            // Its colour slides along the row of what living light can be.
            let mut hue = 0.0;
            to(&mut hue, -0.35, 0.35);
            let turned = Vec3::new(glow.ink.z, glow.ink.x, glow.ink.y);
            let back = Vec3::new(glow.ink.y, glow.ink.z, glow.ink.x);
            glow.ink = glow
                .ink
                .lerp(if hue > 0.0 { turned } else { back }, hue.abs());
        }
        // Deeper or less deep, by day and by night alike.
        let mut deeper = 0.0;
        to(&mut deeper, -0.5, 0.5);
        for d in g.way.day.iter_mut().chain(&mut g.way.night) {
            *d = (*d * f32::exp(deeper)).min(950.0);
        }
        // Warmer or colder, all four alike: no broader at once.
        let mut warmer = 0.0;
        to(&mut warmer, -1.0, 1.0);
        for v in &mut g.way.warmth {
            *v = (*v + 9.0 * warmer).clamp(-3.5, 36.0);
        }
        to(&mut g.way.waves, 0.45, 1.7);
        to(&mut g.way.loose, 0.05, 0.6);
        to(&mut g.way.close, 0.45, 2.4);
        to(&mut g.way.lines, 0.0, 1.0);
        to(&mut g.way.mills, 0.0, 1.0);
        to(&mut g.way.balls, 0.0, 1.0);
        g.habits.drifted(much, dice);
        g.kept()
    }

    /// No part of it where it cannot be.
    fn kept(mut self) -> Self {
        for fin in self.fins.iter_mut().flatten() {
            let wide = (fin.to - fin.from).clamp(0.015, 0.7);
            fin.from = fin.from.clamp(0.10, 0.98 - wide);
            fin.to = fin.from + wide;
        }
        // An eye is over the mouth and not in it, and an armour ends before
        // the tail begins.
        self.eye.half = self.eye.half.min(0.55 * self.trunk.at(self.eye.at)[0]);
        self.rare.armour = self.rare.armour.min(0.45);
        self
    }
}
