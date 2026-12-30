//! The bodies of fungi: one body told by numbers that slide, so that any
//! two can be crossed.
//!
//! The first fungi had a form each from a list, and a routine to each form:
//! nothing lay between a cup and a cap. Here every trait is a number from
//! nothing to much. A shelf is a cap that goes only half round; a goblet is
//! one that sinks where others rise; a ball has no stalk; a cage is arms that
//! bend in until they meet. So a child takes this from one parent and that
//! from the other, and always comes out as something ([`Fruit::cross`]).
//!
//! The owner's pictures gave the parents ([`PARENTS`]), and the thirteen old
//! forms are parents like them. What a crossing gives is then made to
//! stand up ([`Fruit::settled`]): a wide cap has a stout stalk, and none
//! drags on the ground. See `docs/research/fungi.md`, section 8.

use crate::flora::{Corner, Shape};
use crate::seed::mix;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// How flesh is told from wood and leaves in a corner's `part`, and which
/// marks it bears. Each kind of mark has a stretch of [`marks::WIDE`]: how far
/// into it a corner lies tells how far out it is, from the middle to the rim
/// (or from the foot of a stalk to its top). Its place on the card is then:
/// how far round, counted in gills, and how much it glows. The marks are laid
/// on by `flesh` in `planet.wgsl`; how fungi make them, and what was read off
/// the owner's pictures, stands in `docs/research/fungi.md`, section 10.
pub mod marks {
    pub const WIDE: f32 = 0.04;
    pub const PLAIN: f32 = 0.50;
    /// Threads along a stalk.
    pub const THREADS: f32 = 0.54;
    /// Gills, from the stalk out; short ones between where these part.
    pub const GILLS: f32 = 0.58;
    /// Broad bright panels between dark ribs that fork.
    pub const PANELS: f32 = 0.62;
    /// Soft veins with flecks of light.
    pub const VEINS: f32 = 0.66;
    /// From here on it is the skin of a cap, which may be of another colour
    /// than the flesh: smooth; in zones about its middle; with the scraps of
    /// a torn skin; packed with cells; cracked into tiles.
    pub const SKIN: f32 = 0.70;
    pub const SMOOTH: f32 = 0.70;
    pub const RINGS: f32 = 0.74;
    pub const SPOTS: f32 = 0.78;
    pub const COBBLE: f32 = 0.82;
    pub const CRACKED: f32 = 0.86;

    /// Which mark, and how far out.
    pub fn told(part: f32) -> (f32, f32) {
        let k = ((part - PLAIN) / WIDE).floor().clamp(0.0, 9.0);
        let from = PLAIN + k * WIDE;
        (k, ((part - from) / WIDE - 0.05) / 0.9)
    }
}

macro_rules! traits {
    ($($(#[$say:meta])* $name:ident $usual:literal $least:literal $most:literal,)*) => {
        /// What a fungus is like. Lengths are in its own heights.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Fruit {
            $($(#[$say])* pub $name: f32,)*
            /// The colour of its cap, and of its flesh beneath and its stalk.
            /// The world tints both by the plant (`hue`).
            pub cap: [f32; 3],
            pub flesh: [f32; 3],
        }
        /// Nothing but a small cap on a stalk.
        pub const USUAL: Fruit = Fruit {
            $($name: $usual,)*
            cap: [0.16, 0.14, 0.15],
            flesh: [0.55, 0.55, 0.52],
        };
        impl Fruit {
            /// Each trait's name with the least and the most it can be.
            pub const TRAITS: &[(&str, f32, f32)] = &[$((stringify!($name), $least, $most)),*];
            pub fn each(&mut self) -> Vec<&mut f32> {
                vec![$(&mut self.$name),*]
            }
        }
    };
}

traits! {
    /// How much of its height is stalk; none, and it sits on the ground.
    stalk 0.75 0.0 0.96,
    /// Half its thickness under the cap.
    thick 0.05 0.008 0.30,
    /// How many times as thick at the foot.
    flare 1.5 1.0 4.5,
    /// How far roots part from it at the foot.
    roots 0.0 0.0 1.0,
    /// Swollen in the middle.
    belly 0.0 -0.4 1.2,
    /// Bent over to one side.
    bow 0.06 0.0 0.5,
    /// How far it widens into the cap, as a trumpet does.
    fuse 0.0 0.0 1.0,
    /// So many from one foot.
    many 1.0 1.0 6.0,
    /// Half the width of its cap, and how far that rises over its rim, or
    /// sinks below it.
    wide 0.38 0.0 0.95,
    rise 0.20 -0.45 0.80,
    /// From a dome to a cone.
    point 0.0 0.0 1.0,
    /// Thick to the rim, like a cushion.
    plump 0.10 0.0 1.0,
    /// Its rim turned down, or up.
    curl 0.0 -1.0 1.0,
    /// Its rim thrown into folds.
    wave 0.06 0.0 0.8,
    /// Leaning over, up to standing on edge.
    tilt 0.06 0.0 1.5,
    /// How much of the way round its cap goes.
    sweep 1.0 0.40 1.0,
    /// Caps one over the other.
    tiers 1.0 1.0 6.0,
    /// How plain the gills are to see, and the rings and the spots on top.
    gills 0.8 0.0 1.0,
    rings 0.0 0.0 1.0,
    spots 0.0 0.0 1.0,
    /// Beneath, broad panels between ribs in place of gills, or veins.
    panels 0.0 0.0 1.0,
    veins 0.0 0.0 1.0,
    /// On top, packed with cells, or cracked into tiles.
    cobble 0.0 0.0 1.0,
    cracks 0.0 0.0 1.0,
    /// Little balls crowded under the cap.
    warts 0.0 0.0 1.0,
    /// Lobes that hang about its neck.
    teeth 0.0 0.0 1.0,
    /// Threads that hang from its rim.
    threads 0.0 0.0 1.0,
    /// A skirt of lace.
    veil 0.0 0.0 1.0,
    /// Arms that rise from its foot, and how far they bend in.
    arms 0.0 0.0 1.0,
    inward 0.2 -0.6 1.0,
    /// Young ones about its foot, still shut.
    eggs 0.0 0.0 1.0,
    /// Cups side by side, as in a comb.
    cells 0.0 0.0 1.0,
    /// Rays laid flat about its foot.
    star 0.0 0.0 1.0,
    /// How much light it gives beneath, and along its stalk.
    glow 0.35 0.0 1.0,
    lit 0.05 0.0 1.0,
    /// How far its rim is of another colour than its middle.
    edge 0.2 0.0 1.0,
}

/// What stands ready to be crossed: first what the owner's pictures show,
/// each taken for its traits and not for itself, then the old forms.
pub const PARENTS: [(&str, Fruit); 28] = [
    (
        "leaning lantern",
        Fruit {
            stalk: 0.80,
            thick: 0.085,
            flare: 1.7,
            bow: 0.20,
            wide: 0.62,
            rise: 0.11,
            curl: 0.15,
            wave: 0.10,
            tilt: 0.34,
            glow: 0.85,
            lit: 0.40,
            edge: 0.5,
            eggs: 0.4,
            veins: 0.9,
            ..USUAL
        },
    ),
    (
        "fluted dome",
        Fruit {
            stalk: 0.72,
            thick: 0.075,
            flare: 2.6,
            fuse: 0.85,
            wide: 0.46,
            rise: 0.26,
            curl: 0.1,
            gills: 1.0,
            threads: 0.55,
            glow: 0.65,
            lit: 0.28,
            ..USUAL
        },
    ),
    (
        "amber tower",
        Fruit {
            stalk: 0.82,
            thick: 0.060,
            flare: 3.4,
            roots: 1.0,
            bow: 0.03,
            wide: 0.30,
            rise: 0.13,
            curl: 0.35,
            teeth: 0.9,
            threads: 0.35,
            glow: 0.80,
            lit: 0.0,
            panels: 1.0,
            cracks: 0.6,
            ..USUAL
        },
    ),
    (
        "folded wing",
        Fruit {
            stalk: 0.62,
            thick: 0.09,
            flare: 1.8,
            fuse: 0.6,
            wide: 0.72,
            rise: -0.16,
            curl: 0.3,
            wave: 0.65,
            tilt: 0.25,
            gills: 0.9,
            glow: 0.25,
            cap: [0.55, 0.50, 0.46],
            veins: 0.8,
            ..USUAL
        },
    ),
    (
        "witch's hood",
        Fruit {
            stalk: 0.70,
            thick: 0.030,
            flare: 1.3,
            belly: 0.1,
            bow: 0.16,
            wide: 0.25,
            rise: 0.34,
            point: 0.9,
            curl: 0.3,
            wave: 0.12,
            threads: 0.4,
            glow: 0.95,
            lit: 0.12,
            cap: [0.09, 0.08, 0.10],
            cracks: 0.45,
            ..USUAL
        },
    ),
    (
        "pale candle",
        Fruit {
            stalk: 0.66,
            thick: 0.035,
            flare: 1.2,
            bow: 0.03,
            wide: 0.20,
            rise: 0.42,
            point: 0.75,
            curl: -0.25,
            gills: 1.0,
            rings: 0.3,
            eggs: 0.6,
            glow: 0.45,
            cap: [0.62, 0.58, 0.50],
            ..USUAL
        },
    ),
    (
        "red step",
        Fruit {
            stalk: 0.55,
            thick: 0.09,
            flare: 1.2,
            fuse: 0.5,
            many: 3.0,
            wide: 0.55,
            rise: 0.07,
            plump: 0.45,
            tilt: 0.12,
            rings: 0.5,
            glow: 0.05,
            cap: [0.62, 0.40, 0.38],
            ..USUAL
        },
    ),
    (
        "ember eggs",
        Fruit {
            stalk: 0.50,
            thick: 0.07,
            flare: 1.1,
            many: 5.0,
            wide: 0.24,
            rise: 0.42,
            point: 0.1,
            plump: 0.7,
            curl: 0.4,
            glow: 0.25,
            lit: 0.45,
            cap: [0.80, 0.70, 0.55],
            flesh: [0.75, 0.30, 0.25],
            ..USUAL
        },
    ),
    (
        "river cushion",
        Fruit {
            stalk: 0.62,
            thick: 0.065,
            flare: 1.1,
            wide: 0.60,
            rise: 0.18,
            plump: 1.0,
            wave: 0.02,
            gills: 0.0,
            glow: 0.15,
            lit: 0.05,
            edge: 1.0,
            cap: [0.62, 0.60, 0.66],
            veins: 0.5,
            ..USUAL
        },
    ),
    (
        "ringed ear",
        Fruit {
            stalk: 0.03,
            thick: 0.10,
            wide: 0.80,
            rise: -0.12,
            wave: 0.22,
            tilt: 1.30,
            sweep: 0.62,
            rings: 1.0,
            gills: 0.3,
            glow: 0.15,
            edge: 0.7,
            cap: [0.42, 0.36, 0.38],
            ..USUAL
        },
    ),
    (
        "warted club",
        Fruit {
            stalk: 0.70,
            thick: 0.075,
            flare: 1.3,
            fuse: 0.7,
            bow: 0.15,
            wide: 0.36,
            rise: 0.14,
            tilt: 0.35,
            warts: 1.0,
            gills: 0.0,
            glow: 0.55,
            cap: [0.34, 0.26, 0.26],
            cracks: 0.9,
            ..USUAL
        },
    ),
    (
        "ringed goblet",
        Fruit {
            stalk: 0.52,
            thick: 0.055,
            flare: 1.4,
            wide: 0.44,
            rise: -0.38,
            rings: 1.0,
            gills: 0.4,
            glow: 0.35,
            cap: [0.40, 0.32, 0.34],
            ..USUAL
        },
    ),
    (
        "comb",
        Fruit {
            stalk: 0.0,
            wide: 0.0,
            cells: 1.0,
            eggs: 0.8,
            glow: 0.40,
            cap: [0.42, 0.36, 0.38],
            cobble: 1.0,
            ..USUAL
        },
    ),
    (
        "graspers",
        Fruit {
            stalk: 0.0,
            wide: 0.12,
            rise: 0.08,
            plump: 0.6,
            arms: 1.0,
            inward: -0.35,
            glow: 0.30,
            lit: 0.35,
            cobble: 0.8,
            ..USUAL
        },
    ),
    (
        "rippled shelf",
        Fruit {
            stalk: 0.0,
            thick: 0.10,
            wide: 0.90,
            rise: -0.10,
            curl: -0.35,
            wave: 0.45,
            tilt: 0.1,
            sweep: 0.50,
            rings: 1.0,
            gills: 0.3,
            glow: 0.55,
            edge: 1.0,
            cap: [0.40, 0.34, 0.46],
            ..USUAL
        },
    ),
    (
        "bracket shelf",
        Fruit {
            stalk: 0.0,
            thick: 0.10,
            wide: 0.90,
            rise: 0.16,
            plump: 0.25,
            curl: 0.1,
            wave: 0.18,
            tilt: 0.05,
            sweep: 0.50,
            rings: 1.0,
            gills: 0.3,
            glow: 0.1,
            edge: 0.6,
            cap: [0.40, 0.30, 0.22],
            ..USUAL
        },
    ),
    // ---- The old forms.
    (
        "old cap",
        Fruit {
            stalk: 0.78,
            thick: 0.055,
            flare: 1.5,
            wide: 0.44,
            rise: 0.22,
            glow: 0.5,
            spots: 0.6,
            ..USUAL
        },
    ),
    (
        "bracket",
        Fruit {
            stalk: 0.90,
            thick: 0.05,
            wide: 0.42,
            rise: 0.05,
            plump: 0.3,
            sweep: 0.52,
            tiers: 4.0,
            rings: 0.7,
            glow: 0.1,
            ..USUAL
        },
    ),
    (
        "ball",
        Fruit {
            stalk: 0.0,
            wide: 0.48,
            rise: 0.95,
            plump: 0.2,
            spots: 0.8,
            glow: 0.1,
            cap: [0.55, 0.50, 0.42],
            cobble: 0.2,
            ..USUAL
        },
    ),
    (
        "club",
        Fruit {
            stalk: 0.0,
            wide: 0.0,
            arms: 0.7,
            inward: 0.15,
            glow: 0.15,
            lit: 0.15,
            ..USUAL
        },
    ),
    (
        "column",
        Fruit {
            stalk: 0.93,
            thick: 0.12,
            flare: 1.35,
            belly: 0.1,
            wide: 0.12,
            rise: 0.07,
            plump: 0.4,
            glow: 0.05,
            cracks: 0.8,
            panels: 0.6,
            ..USUAL
        },
    ),
    // No fungus, but built as they are: a bare trunk that ends blunt, in a skin
    // of ridges.
    (
        "bare trunk",
        Fruit {
            stalk: 0.96,
            thick: 0.062,
            flare: 1.5,
            belly: 0.06,
            wide: 0.06,
            rise: 0.035,
            plump: 0.6,
            glow: 0.0,
            cracks: 0.9,
            panels: 0.3,
            ..USUAL
        },
    ),
    (
        "cup",
        Fruit {
            stalk: 0.25,
            thick: 0.10,
            wide: 0.55,
            rise: -0.45,
            gills: 0.0,
            glow: 0.1,
            cap: [0.55, 0.40, 0.36],
            veins: 0.6,
            ..USUAL
        },
    ),
    (
        "earth star",
        Fruit {
            stalk: 0.0,
            wide: 0.40,
            rise: 0.80,
            star: 1.0,
            glow: 0.1,
            cracks: 0.6,
            ..USUAL
        },
    ),
    (
        "cage",
        Fruit {
            stalk: 0.0,
            wide: 0.0,
            arms: 0.8,
            inward: 1.0,
            glow: 0.3,
            lit: 0.4,
            ..USUAL
        },
    ),
    (
        "bride",
        Fruit {
            stalk: 0.86,
            thick: 0.05,
            wide: 0.22,
            rise: 0.14,
            point: 0.4,
            veil: 1.0,
            glow: 0.25,
            ..USUAL
        },
    ),
    (
        "icicles",
        Fruit {
            stalk: 0.80,
            thick: 0.10,
            wide: 0.45,
            rise: 0.10,
            plump: 0.4,
            teeth: 1.0,
            threads: 1.0,
            gills: 0.0,
            glow: 0.2,
            cap: [0.60, 0.58, 0.54],
            ..USUAL
        },
    ),
    (
        "jelly",
        Fruit {
            stalk: 0.0,
            wide: 0.42,
            rise: 0.55,
            plump: 0.8,
            wave: 0.75,
            eggs: 1.0,
            glow: 0.45,
            lit: 0.45,
            cap: [0.70, 0.62, 0.50],
            veins: 0.7,
            cobble: 0.6,
            ..USUAL
        },
    ),
];

/// A parent by its name.
pub fn parent(name: &str) -> Fruit {
    PARENTS.iter().find(|p| p.0 == name).map_or(USUAL, |p| p.1)
}

/// The colours that a fungus's flesh and light may take.
pub const HUES: [(&str, [f32; 3]); 9] = [
    ("teal", [0.10, 0.90, 0.72]),
    ("ice", [0.26, 0.68, 1.00]),
    ("deep blue", [0.13, 0.30, 1.00]),
    ("amber", [1.00, 0.50, 0.08]),
    ("coral", [1.00, 0.34, 0.24]),
    ("violet", [0.56, 0.26, 1.00]),
    ("magenta", [1.00, 0.16, 0.68]),
    ("lime", [0.62, 0.95, 0.20]),
    ("bone", [0.92, 0.84, 0.66]),
];

/// The colour of one fungus, as its instance carries it: the root of each
/// part of its flesh's, and how its cap stands to that - the same (255), or
/// one of the two others a third of the way round the colours.
///
/// Those of a kind that stand together are of one colour, over some hundred
/// metres; here and there one is not. `place` is where it stands, in metres.
pub fn dressed(hues: [u8; 3], place: glam::DVec3, kind: u64, lot: f32) -> [u8; 4] {
    let n = crate::noise::value(place / 190.0, kind ^ 0xf1e5) as f32;
    let stray = lot > 0.90;
    let which = match () {
        () if stray => (lot * 997.0) as usize % 3,
        () if n < -0.14 => 1,
        () if n > 0.16 => 2,
        () => 0,
    };
    let hue = HUES[usize::from(hues[which]) % HUES.len()].1;
    // No two quite the same.
    let own = |k: usize| 0.90 + 0.20 * (lot * (31.0 + 17.0 * k as f32)).fract();
    let c: [f32; 3] = std::array::from_fn(|k| (hue[k] * own(k)).clamp(0.0, 1.0).sqrt());
    let c = c.map(|c| (c * 255.0).round() as u8);
    let cap = [255, 180, 220][(kind as usize + which) % 3];
    [c[0], c[1], c[2], cap]
}

/// The dress of one that has its own colours: none but how light it is.
pub fn plain(lot: f32) -> [u8; 4] {
    let c = (235.0 + 20.0 * lot) as u8;
    [c, c, c, 255]
}

/// How thickly the fruit of a kind stands at a place. The fungus itself is a
/// web of threads in the ground some metres to tens of metres wide; it grows
/// outward, and fruits near its edge, where the food is fresh. So the caps
/// stand in arcs and troops, and between the webs there are none.
pub fn troops(at: glam::DVec3, kind: u64) -> f32 {
    let web = crate::noise::value(at / 17.0, kind ^ 0x3b1d) as f32
        + 0.30 * crate::noise::value(at / 4.3, kind ^ 0x3b1e) as f32;
    let edge = 1.0 - ((web - 0.20).abs() / 0.075).min(1.0);
    // (Within, few and scattered.)
    8.0 * edge * edge + if web > 0.20 { 0.35 } else { 0.0 }
}

/// The colour that one so dressed shines in.
pub fn light_of(dress: [u8; 4]) -> [f32; 3] {
    [0, 1, 2].map(|k| (f32::from(dress[k]) / 255.0).powi(2))
}

pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self) -> f32 {
        self.0 = mix(self.0);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
}

impl Fruit {
    /// A child of two: each trait from the one or the other, now and then
    /// between them, and none quite as it was. `leans` is the share that it
    /// has from the second.
    pub fn cross(&self, other: &Fruit, leans: f32, dice: &mut Dice) -> Fruit {
        let mut child = *self;
        let mut mate = *other;
        let limits = Self::TRAITS;
        for ((own, theirs), (_, least, most)) in
            child.each().into_iter().zip(mate.each()).zip(limits)
        {
            let lot = dice.roll();
            let t = match () {
                () if lot < 0.30 => leans,
                () if lot < 0.30 + 0.70 * leans => 1.0,
                () => 0.0,
            };
            let mid = *own + (*theirs - *own) * t;
            // (Of what neither has there comes none.)
            *own = (mid * dice.between(0.86, 1.14)).clamp(*least, *most);
        }
        let t = if dice.roll() < 0.5 {
            leans
        } else {
            dice.roll()
        };
        for k in 0..3 {
            child.cap[k] += (mate.cap[k] - child.cap[k]) * t;
            child.flesh[k] += (mate.flesh[k] - child.flesh[k]) * t;
        }
        child.settled()
    }

    /// The same, made so that it can stand: what it is to carry decides how
    /// stout it is, and no cap drags on the ground.
    pub fn settled(mut self) -> Fruit {
        // Many stalks, or many caps to one: not both.
        if self.tiers > 2.4 {
            self.many = 1.0;
        } else if self.many > 1.5 {
            self.tiers = 1.0;
        }
        if self.stalk < 0.12 {
            // Sitting on the ground it bears nothing.
            self.warts = 0.0;
            self.teeth = 0.0;
            self.veil = 0.0;
            self.threads = 0.0;
            self.many = 1.0;
            self.fuse = 0.0;
            if self.sweep > 0.9 {
                self.tilt = self.tilt.min(0.15);
            }
        } else {
            if self.sweep > 0.70 || self.tiers < 1.5 {
                // Half a cap on a stalk's end would fall off it.
                self.sweep = 1.0;
            }
            // And no stalk ends bare.
            self.wide = self.wide.max(1.25 * self.thick);
            self.tilt = self.tilt.min(0.45);
            // A cap's weight goes with the square of its width, and it bends
            // its stalk the more the longer that is.
            let bears = 0.16 * self.wide * self.wide * (0.6 + 0.6 * self.stalk) + 0.008;
            self.thick = self.thick.max(bears).min(0.75 * self.wide.max(0.13));
            self.wide = self.wide.min(self.stalk / self.tilt.sin().max(0.25) * 0.85);
            if self.rise < 0.0 {
                // A goblet narrows where it meets its stalk.
                self.fuse *= 0.35;
            }
            if self.many > 1.5 {
                // (They are a cluster already.)
                self.eggs = self.eggs.min(0.2);
                self.arms = 0.0;
                self.teeth = 0.0;
                self.warts = 0.0;
                self.threads = 0.0;
                self.wide = self.wide.min(0.60);
                self.roots = 0.0;
                self.veil = 0.0;
            }
            // Under one cap there is room for one thing.
            if self.warts > 0.3 {
                self.gills *= 0.3;
                self.teeth = 0.0;
                self.veil = 0.0;
            }
            if self.veil > 0.3 {
                self.teeth = 0.0;
                self.threads *= 0.3;
            }
        }
        if self.cells > 0.35 {
            self.many = 1.0;
            self.cells = self.cells.max(0.8);
            self.arms = 0.0;
            self.wide = 0.0;
            self.stalk = 0.0;
        } else {
            self.cells = 0.0;
        }
        if self.wide < 0.08 && self.arms < 0.3 && self.cells == 0.0 {
            self.wide = 0.3;
            self.rise = 0.3;
        }
        if self.many < 1.5 {
            self.many = 1.0;
        }
        if self.tiers < 1.5 {
            self.tiers = 1.0;
        }
        self
    }

    /// Its body, one unit tall: in full, or as a sketch of the same outline
    /// for further off.
    pub fn body(&self, fine: bool, seed: u64) -> Shape {
        let mut b = Body {
            shape: Shape::default(),
            dice: Dice(seed),
            fine,
        };
        b.grow(self);
        let low = b.shape.corners.iter().map(|c| c.at[1]);
        let low = low.fold(1.0f32, f32::min).max(0.0);
        for c in &mut b.shape.corners {
            c.at[1] -= low;
        }
        let top = b
            .shape
            .corners
            .iter()
            .map(|c| c.at[1])
            .fold(1.0e-3, f32::max);
        for c in &mut b.shape.corners {
            c.at = c.at.map(|x| x / top);
            // What would reach into the ground lies on it.
            c.at[1] = c.at[1].max(-0.05);
        }
        b.shape
    }
}

/// What the flesh of a corner is like.
#[derive(Clone, Copy)]
struct Flesh {
    tint: [f32; 3],
    glow: f32,
    mark: f32,
}

impl Flesh {
    fn toned(self, by: f32) -> Self {
        Self {
            tint: self.tint.map(|c| c * by),
            ..self
        }
    }
}

struct Body {
    shape: Shape,
    dice: Dice,
    fine: bool,
}

/// Where a round thing stands: its foot, its way up, and a way aside.
#[derive(Clone, Copy)]
struct Seat {
    at: Vec3,
    up: Vec3,
    aside: Vec3,
}

impl Seat {
    fn on(at: Vec3, up: Vec3, turn: f32) -> Self {
        let up = up.normalize_or(Vec3::Y);
        let aside = Quat::from_rotation_arc(Vec3::Y, up) * Vec3::new(turn.cos(), 0.0, turn.sin());
        Self { at, up, aside }
    }
    fn place(&self, angle: f32, r: f32, h: f32) -> Vec3 {
        let other = self.up.cross(self.aside);
        self.at + (self.aside * angle.cos() + other * angle.sin()) * r + self.up * h
    }
}

impl Body {
    fn corner(&mut self, at: Vec3, along: f32, flesh: Flesh) -> u16 {
        self.corner_at(at, along, along, flesh)
    }

    /// `along`: how far round, in gills; `out`: from the middle to the rim.
    fn corner_at(&mut self, at: Vec3, along: f32, out: f32, flesh: Flesh) -> u16 {
        self.shape.corners.push(Corner {
            at: at.to_array(),
            part: flesh.mark + marks::WIDE * (0.05 + 0.9 * out.clamp(0.0, 1.0)),
            on_card: [along, flesh.glow],
            tint: flesh.tint,
        });
        (self.shape.corners.len() - 1) as u16
    }

    fn at(&self, k: u16) -> Vec3 {
        Vec3::from(self.shape.corners[usize::from(k)].at)
    }

    /// A triangle that faces a way; none if it has no face.
    fn face(&mut self, a: u16, b: u16, c: u16, out: Vec3) {
        let facing = (self.at(b) - self.at(a)).cross(self.at(c) - self.at(a));
        if facing.length_squared() < 1.0e-14 {
            return;
        }
        if facing.dot(out) >= 0.0 {
            self.shape.triangles.extend([a, b, c]);
        } else {
            self.shape.triangles.extend([a, c, b]);
        }
    }

    /// A skin over rings: `ring(j, angle)` gives a corner's reach and height,
    /// and how far out its marks take it to be; `flesh(j)` what it is of. Faces
    /// away from the line that its rings run round, going up; going down,
    /// it faces down.
    #[allow(clippy::too_many_arguments)]
    fn skin(
        &mut self,
        seat: &Seat,
        rings: usize,
        sides: usize,
        sweep: f32,
        gills: f32,
        ring: impl Fn(usize, f32) -> (f32, f32, f32),
        flesh: impl Fn(usize, f32) -> Flesh,
    ) {
        let whole = sweep > 0.99;
        let points = sides + 1;
        let first = self.shape.corners.len() as u16;
        for j in 0..rings {
            for k in 0..points {
                // (The seam has two corners: its marks begin anew there.)
                let share = k as f32 / sides as f32;
                let turn = if whole { k % sides } else { k } as f32 / sides as f32;
                let angle = TAU * sweep * (turn - if whole { 0.0 } else { 0.5 });
                let (r, h, out) = ring(j, angle);
                let at = seat.place(angle, r.max(0.0), h);
                self.corner_at(at, share * gills, out, flesh(j, angle));
            }
        }
        let id = |j: usize, k: usize| first + (j * points + k) as u16;
        for j in 0..rings - 1 {
            for k in 0..sides {
                let angle =
                    TAU * sweep * ((k as f32 + 0.5) / sides as f32 - if whole { 0.0 } else { 0.5 });
                let (a, b) = (ring(j, angle), ring(j + 1, angle));
                let away =
                    (seat.place(angle, 1.0, 0.0) - seat.at) * (b.1 - a.1) - seat.up * (b.0 - a.0);
                self.face(id(j, k), id(j, k + 1), id(j + 1, k + 1), away);
                self.face(id(j, k), id(j + 1, k + 1), id(j + 1, k), away);
            }
        }
    }

    /// A round limb through some places, each with its thickness.
    fn limb(&mut self, way: &[(Vec3, f32)], sides: usize, flesh: impl Fn(f32) -> Flesh) {
        let first = self.shape.corners.len() as u16;
        let last = way.len() - 1;
        for (j, (at, thick)) in way.iter().enumerate() {
            let along =
                (way[(j + 1).min(last)].0 - way[j.saturating_sub(1)].0).normalize_or(Vec3::Y);
            let seat = Seat::on(*at, along, 0.3);
            let own = flesh(j as f32 / last as f32);
            for k in 0..=sides {
                let angle = TAU * (k % sides) as f32 / sides as f32;
                let at = seat.place(angle, *thick, 0.0);
                self.corner(at, 3.0 * k as f32 / sides as f32, own);
            }
        }
        let points = (sides + 1) as u16;
        for j in 0..last as u16 {
            let middle = (way[usize::from(j)].0 + way[usize::from(j) + 1].0) * 0.5;
            for k in 0..sides as u16 {
                let (a, b) = (first + j * points + k, first + j * points + k + 1);
                let (c, d) = (a + points, b + points);
                let out = (self.at(a) + self.at(d)) * 0.5 - middle;
                self.face(a, b, d, out);
                self.face(a, d, c, out);
            }
        }
    }

    /// A small shut thing: a ball drawn out along a way.
    fn bead(&mut self, at: Vec3, up: Vec3, r: f32, long: f32, flesh: Flesh, round: bool) {
        let seat = Seat::on(at, up, 0.4);
        let tips = [
            self.corner(seat.place(0.0, 0.0, long), 0.0, flesh.toned(1.12)),
            self.corner(seat.place(0.0, 0.0, -long), 0.0, flesh.toned(0.8)),
        ];
        // The larger ones are rounder.
        let (sides, rings): (usize, &[(f32, f32)]) = if round && r > 0.026 {
            (6, &[(0.90, -0.35), (0.86, 0.35)])
        } else if r > 0.026 {
            (5, &[(0.88, -0.45), (0.85, 0.45)])
        } else {
            (4, &[(1.0, -0.1)])
        };
        let ids: Vec<Vec<u16>> = rings
            .iter()
            .map(|(wide, high)| {
                (0..sides)
                    .map(|k| {
                        let angle = TAU * k as f32 / sides as f32;
                        self.corner(seat.place(angle, r * wide, high * long), 0.5, flesh)
                    })
                    .collect()
            })
            .collect();
        for k in 0..sides {
            let next = (k + 1) % sides;
            let (low, high) = (&ids[0], &ids[ids.len() - 1]);
            let out = (self.at(low[k]) + self.at(low[next])) * 0.5 - at;
            self.face(high[k], high[next], tips[0], out + seat.up * r);
            self.face(low[k], low[next], tips[1], out - seat.up * r);
            for pair in ids.windows(2) {
                let (low, high) = (&pair[0], &pair[1]);
                self.face(low[k], low[next], high[next], out);
                self.face(low[k], high[next], high[k], out);
            }
        }
    }

    fn grow(&mut self, f: &Fruit) {
        let many = if self.fine { f.many.round() } else { 1.0 } as usize;
        let around = self.dice.between(0.0, TAU);
        for k in 0..many {
            let size = if k == 0 {
                1.0
            } else {
                self.dice.between(0.42, 0.85)
            };
            let turn = around + TAU * k as f32 / many as f32 + self.dice.between(-0.4, 0.4);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let apart = if many > 1 { 0.55 * f.wide } else { 0.0 };
            let foot = out * apart * self.dice.between(0.5, 1.0);
            // Those that share a foot lean away from each other.
            let mut own = *f;
            if many > 1 {
                own.bow = own.bow.max(0.12);
            }
            if f.cells > 0.0 {
                self.comb(&own);
            } else {
                self.one(&own, foot, turn, size, k == 0);
            }
        }
        if f.arms > 0.25 {
            self.arms(f);
        }
        if self.fine && f.eggs > 0.25 {
            self.eggs(f);
        }
        if self.fine && f.star > 0.3 {
            for k in 0..6 {
                let turn = TAU * k as f32 / 6.0 + self.dice.between(-0.15, 0.15);
                let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                let side = out.cross(Vec3::Y) * f.wide.max(0.2) * 0.42;
                let flesh = Flesh {
                    tint: f.flesh.map(|c| c * 0.9),
                    glow: 0.3 * f.glow,
                    mark: marks::PLAIN,
                };
                let inner = out * f.wide.max(0.2) * 0.8 + Vec3::Y * 0.20;
                let a = self.corner(inner + side, 0.0, flesh);
                let b = self.corner(inner - side, 0.0, flesh);
                let tip = out * f.wide.max(0.2) * self.dice.between(1.7, 2.3) * f.star;
                let tip = self.corner(tip, 1.0, flesh.toned(0.7));
                self.face(a, b, tip, Vec3::Y);
            }
        }
    }

    /// One stalk with what it bears.
    fn one(&mut self, f: &Fruit, foot: Vec3, turn: f32, size: f32, first: bool) {
        let fine = self.fine;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let long = f.stalk * size;
        let thick = f.thick * size;
        let wide = f.wide * size;
        let bow = f.bow * size;
        // Bent as what grows towards the light is: out, then up again.
        let on = |t: f32| foot + Vec3::Y * long * t + out * bow * (t * t * (1.6 - 0.6 * t));
        let head = on(1.0);
        let flesh = Flesh {
            tint: f.flesh,
            glow: f.lit,
            mark: marks::THREADS,
        };
        if f.stalk > 0.02 {
            let steps: &[f32] = if !fine {
                &[0.0, 0.3, 1.0]
            } else if !first {
                &[0.0, 0.25, 0.7, 1.0]
            } else if f.roots > 0.3 || f.fuse > 0.3 {
                &[0.0, 0.05, 0.14, 0.30, 0.55, 0.80, 0.93, 1.0]
            } else {
                &[0.0, 0.10, 0.30, 0.62, 1.0]
            };
            let sides = match (fine, f.roots > 0.3) {
                (false, _) => 4,
                (true, true) => 12,
                (true, false) if !first => 5,
                _ => 9,
            };
            let phase = self.dice.between(0.0, TAU);
            // Roots as many as half its sides, so that each has a ridge.
            let ridges = (sides / 2) as f32;
            let lobes = self.dice.between(0.7, 1.0) * f.roots;
            let first_corner = self.shape.corners.len() as u16;
            for t in steps {
                let low = (1.0 - t).powi(3);
                let round = thick
                    * (1.0 + (f.flare - 1.0) * low)
                    * (1.0 + f.belly * (PI * t.powf(0.8)).sin())
                    + (wide * 0.62 - thick).max(0.0) * f.fuse * t.powi(7);
                let along =
                    (on((t + 0.02).min(1.0)) - on((t - 0.02).max(0.0))).normalize_or(Vec3::Y);
                // (The foot lies on the ground, however it leans.)
                let up = Vec3::Y.lerp(along, t.min(0.5) * 2.0);
                let seat = Seat::on(on(*t), up, phase);
                let own = Flesh {
                    // Darker below; light runs down into it from the cap.
                    tint: flesh.tint.map(|c| c * (0.45 + 0.5 * t)),
                    glow: f.lit * (0.35 + 0.65 * t) + 0.55 * f.glow * f.fuse * t.powi(4),
                    ..flesh
                };
                for k in 0..=sides {
                    let k = k % sides;
                    let ridge = if k % 2 == 0 { 1.0 } else { -0.55 };
                    let r = round * (1.0 + 1.1 * lobes * ridge * low.powf(1.4));
                    let angle = TAU * k as f32 / sides as f32;
                    // Roots reach down, and between them it is hollow.
                    let lift = if *t == 0.0 { -0.012 } else { 0.0 };
                    self.corner_at(
                        seat.place(angle, r, lift),
                        2.0 * ridges.max(4.0) * k as f32 / sides as f32,
                        *t,
                        own.toned(if ridge < 0.0 {
                            1.0 - 0.45 * lobes * low
                        } else {
                            1.0
                        }),
                    );
                }
            }
            let points = (sides + 1) as u16;
            for j in 0..steps.len() as u16 - 1 {
                let middle = on((steps[usize::from(j)] + steps[usize::from(j) + 1]) * 0.5);
                for k in 0..sides as u16 {
                    let a = first_corner + j * points + k;
                    let (b, c, d) = (a + 1, a + points, a + points + 1);
                    let mut away = (self.at(a) + self.at(d)) * 0.5 - middle;
                    away.y = 0.0;
                    self.face(a, b, d, away);
                    self.face(a, d, c, away);
                }
            }
        }
        if wide < 0.02 {
            return;
        }
        let tiers = if fine {
            f.tiers.round()
        } else {
            f.tiers.round().min(2.0)
        } as usize;
        for n in 0..tiers {
            let t = 1.0 - 0.80 * n as f32 / tiers as f32;
            let less = if n == 0 {
                1.0
            } else {
                self.dice.between(0.55, 1.05)
            };
            let side = if tiers > 1 {
                turn + 2.4 * n as f32
            } else {
                turn
            };
            let lean = Vec3::new(side.cos(), 0.0, side.sin());
            let up = Vec3::Y * f.tilt.cos() + lean * f.tilt.sin();
            // (One that stands on edge has its broken side to the ground.)
            // What grows on a wall stands out from it to a known side.
            let shelf = f.stalk < 0.1 && f.sweep < 0.99 && f.tilt < 0.6;
            let lean = if shelf { Vec3::X } else { lean };
            let up = if shelf { Vec3::Y } else { up };
            let seat = Seat {
                aside: if f.sweep < 0.99 && f.stalk < 0.1 && !shelf {
                    (Vec3::Y - up * up.y).normalize_or(lean)
                } else {
                    (lean - up * up.dot(lean)).normalize_or(Vec3::X)
                },
                ..Seat::on(on(t), up, 0.0)
            };
            self.cap(f, &seat, wide * less, thick, first && n == 0, long);
        }
        let _ = head;
    }

    fn cap(&mut self, f: &Fruit, seat: &Seat, wide: f32, neck: f32, first: bool, long: f32) {
        let fine = self.fine;
        let sides = match (fine, first) {
            (false, _) if f.tiers > 1.5 => 4,
            (false, _) => 5,
            (true, true) => 14,
            (true, false) => 7,
        };
        let size = wide / f.wide.max(0.01);
        let (rise, sweep) = (f.rise * size, f.sweep);
        let folds = self.dice.between(2.0, 4.99).floor();
        let (phase, other) = (self.dice.between(0.0, TAU), self.dice.between(0.0, TAU));
        let uneven = 0.03 + 0.10 * f.wave;
        // At a share of the way from its middle to its rim.
        let bent = move |q: f32, a: f32| {
            let end = ((q - 0.72) / 0.28).clamp(0.0, 1.0);
            f.wave * 0.34 * wide * q.powi(3) * (folds * a + phase).sin()
                - f.curl * 0.24 * wide * end * end
        };
        let over = move |q: f32| {
            if rise >= 0.0 {
                let dome = (1.0 - q * q).max(0.0).sqrt();
                // A cone's sides are hollow.
                let cone = (1.0 - q).powf(1.25);
                rise * (dome + (cone - dome) * f.point)
            } else {
                -rise * q.powf(1.8)
            }
        };
        let under = move |q: f32| {
            let cushion = 0.42 * f.plump * wide * (1.0 - q * q).max(0.0).sqrt();
            if rise >= 0.0 {
                over(q) * 0.45 * (1.0 - f.plump) - cushion
            } else {
                over(q) - 0.10 * wide * (1.0 - q) - cushion * 0.5
            }
        };
        let heart = (neck / wide).clamp(0.05, 0.7);
        // A cap that does not go all round, on a stalk of its own, draws in to
        // it at both ends as a shell does. Ending straight it would be a cake
        // with a slice cut out. (What grows on a wall or stands on its edge
        // has something there to end at.)
        let shell = sweep < 0.99 && f.stalk >= 0.1;
        let draws_in = move |q: f32, a: f32| {
            if !shell {
                return q;
            }
            let out = (a / (0.5 * TAU * sweep)).abs().min(1.0);
            let full = (1.0 - out.powi(4)).max(0.0).sqrt();
            q.min(heart) + (q - heart).max(0.0) * full
        };
        let far = move |q: f32, a: f32| {
            wide * draws_in(q, a)
                * (1.0 + uneven * q * ((2.0 * a + other).sin() + 0.6 * (3.0 * a + phase).sin()))
        };
        // It sits on its stalk where that ends.
        let sits = if f.stalk < 0.12 && f.sweep > 0.99 {
            -under(0.9).min(0.0)
        } else {
            -under(heart)
        };
        // The mark that there is most of.
        let mark = [
            (f.rings, marks::RINGS),
            (f.spots, marks::SPOTS),
            (f.cobble, marks::COBBLE),
            (f.cracks, marks::CRACKED),
        ]
        .into_iter()
        .fold((0.35, marks::SMOOTH), |a, b| if b.0 > a.0 { b } else { a })
        .1;
        // An even number: ribs and veins take two gills' room each.
        let gills = 2.0 * (if first { 14.0 } else { 9.0 } * sweep).round();
        let rim_tint = [0.75, 1.15, 1.3];
        let ways: &[f32] = match (fine, first) {
            (false, _) => &[1.0, 0.6, 0.0],
            (true, true) => &[1.0, 0.93, 0.76, 0.52, 0.26, 0.0],
            (true, false) => &[1.0, 0.85, 0.5, 0.0],
        };
        self.skin(
            seat,
            ways.len(),
            sides,
            sweep,
            gills,
            |j, a| {
                let q = ways[j];
                (far(q, a), sits + over(q) + bent(q, a), q)
            },
            |j, a| {
                let q = ways[j];
                let other = f.edge * q * q;
                Flesh {
                    tint: std::array::from_fn(|c| {
                        f.cap[c]
                            * (1.0 + (rim_tint[c] - 1.0) * other)
                            * (0.86 + 0.22 * (1.0 - q) + 0.07 * (2.0 * a + other).sin())
                    }),
                    // Thin at the rim: the light beneath shows through.
                    glow: f.glow * 0.30 * q.powi(6) * (1.0 - f.plump),
                    mark,
                }
            },
        );
        let ways: &[f32] = match (fine, first) {
            (false, _) => &[0.0, 1.0],
            (true, true) => &[0.0, 0.35, 0.70, 0.92, 1.0],
            (true, false) => &[0.0, 0.55, 1.0],
        };
        let beneath = [
            (f.gills * 0.75, marks::GILLS),
            (f.panels, marks::PANELS),
            (f.veins, marks::VEINS),
        ]
        .into_iter()
        .fold((0.2, marks::PLAIN), |a, b| if b.0 > a.0 { b } else { a })
        .1;
        self.skin(
            seat,
            ways.len(),
            sides,
            sweep,
            gills,
            |j, a| {
                let q = if j == 0 {
                    heart * 0.8
                } else {
                    ways[j].max(heart)
                };
                (far(q, a), sits + under(q) + bent(q, a), q)
            },
            |j, _| {
                let q = ways[j];
                Flesh {
                    tint: f.flesh.map(|c| c * (0.95 - 0.25 * q)),
                    glow: f.glow * (1.0 - 0.45 * q),
                    mark: beneath,
                }
            },
        );
        if fine && sweep < 0.99 {
            // The broken sides are shut.
            for end in [-0.5f32, 0.5] {
                let a = TAU * sweep * end;
                let away = (seat.place(a, 1.0, 0.0) - seat.at).cross(seat.up) * -end;
                let flesh = Flesh {
                    tint: f.flesh.map(|c| c * 0.6),
                    glow: 0.0,
                    mark: marks::PLAIN,
                };
                let mut last: Option<(u16, u16)> = None;
                for q in [heart * 0.8, 0.6, 1.0] {
                    let high = seat.place(a, far(q, a), sits + over(q) + bent(q, a));
                    let low = seat.place(a, far(q, a), sits + under(q) + bent(q, a));
                    let here = (self.corner(high, q, flesh), self.corner(low, q, flesh));
                    if let Some(l) = last {
                        self.face(l.0, l.1, here.1, away);
                        self.face(l.0, here.1, here.0, away);
                    }
                    last = Some(here);
                }
            }
        }
        if !fine || !first {
            return;
        }
        let bright = |by: f32| Flesh {
            tint: f.flesh,
            glow: f.glow * by,
            mark: marks::PLAIN,
        };
        if f.warts > 0.4 {
            let count = (12.0 * f.warts) as usize;
            for k in 0..count {
                let q = heart + (0.93 - heart) * ((k as f32 + 0.5) / count as f32).sqrt();
                let a = 2.399_963 * k as f32 + phase;
                let r = wide * 0.115 * self.dice.between(0.8, 1.25);
                let at = seat.place(a, far(q, a), sits + under(q) + bent(q, a) - 0.35 * r);
                self.bead(
                    at,
                    seat.up,
                    r,
                    r * 0.95,
                    bright(0.55 + 0.45 * self.dice.0 as u8 as f32 / 255.0),
                    false,
                );
            }
        }
        if f.teeth > 0.3 {
            let count = 11;
            let q = heart.max(0.12) + 0.16;
            for k in 0..count {
                let a = TAU * k as f32 / count as f32 + phase;
                let r = TAU * q * wide / count as f32 * 0.42;
                let at = seat.place(a, far(q, a), sits + under(q) - r * 1.5 * f.teeth);
                self.bead(
                    at,
                    seat.up,
                    r,
                    r * (1.1 + 1.6 * f.teeth),
                    bright(1.0),
                    false,
                );
            }
        }
        if f.threads > 0.25 {
            let count = (5.0 + 7.0 * f.threads) as usize;
            for k in 0..count {
                let a = TAU * k as f32 / count as f32 + self.dice.between(-0.25, 0.25);
                let q = self.dice.between(0.80, 1.0);
                let top = seat.place(a, far(q, a), sits + under(q) + bent(q, a));
                let down = (long * self.dice.between(0.12, 0.55) * f.threads).min(0.8 * top.y);
                let side = seat.place(a + 0.5 * PI, 0.006 + 0.004 * wide, 0.0) - seat.at;
                let flesh = bright(0.5).toned(0.7);
                let (l, r) = (
                    self.corner(top - side, 0.0, flesh),
                    self.corner(top + side, 0.0, flesh),
                );
                let end = self.corner(top - Vec3::Y * down, 1.0, bright(0.9));
                self.face(l, r, end, top - seat.at);
                self.face(l, r, end, seat.at - top);
            }
        }
        if f.veil > 0.4 {
            let deep = long * 0.62 * f.veil;
            for inner in [false, true] {
                self.skin(
                    seat,
                    3,
                    10,
                    1.0,
                    12.0,
                    |j, a| {
                        let j = if inner { 2 - j } else { j };
                        let t = j as f32 / 2.0;
                        let hem = if j == 2 {
                            0.10 * deep * (5.0 * a).sin()
                        } else {
                            0.0
                        };
                        (
                            wide * (0.55 + 0.75 * t.powf(0.7)) - if inner { 0.004 } else { 0.0 },
                            sits - deep * t + hem,
                            t,
                        )
                    },
                    |j, _| Flesh {
                        tint: f.flesh.map(|c| c * 1.1),
                        glow: f.glow * 0.4 * j as f32 / 2.0,
                        mark: marks::GILLS,
                    },
                );
            }
        }
    }

    fn arms(&mut self, f: &Fruit) {
        let count = if self.fine {
            // (Fewer where they are not the whole of it.)
            if f.stalk > 0.3 {
                3.0
            } else {
                (3.0 + 4.0 * f.arms).round()
            }
        } else if f.tiers > 1.5 && f.wide > 0.02 {
            0.0
        } else if f.stalk > 0.02 || f.wide > 0.25 {
            1.0
        } else if f.wide > 0.05 {
            2.0
        } else {
            3.0
        } as usize;
        let around = self.dice.between(0.0, TAU);
        // Beside a stalk they stay lower than its cap.
        let tall = if f.stalk > 0.3 { 0.5 } else { 1.0 };
        for k in 0..count {
            let turn = around + TAU * k as f32 / count as f32 + self.dice.between(-0.25, 0.25);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let side = out.cross(Vec3::Y);
            let high = tall
                * if k == 0 {
                    1.0
                } else {
                    self.dice.between(0.62, 1.0)
                };
            let thick = tall * self.dice.between(0.035, 0.055);
            let steps = if self.fine { 6 } else { 2 };
            let twist = self.dice.between(-0.10, 0.10);
            let way: Vec<(Vec3, f32)> = (0..=steps)
                .map(|n| {
                    let t = n as f32 / steps as f32;
                    // Out from the foot; then in till they meet, or over and
                    // out, with a curl at the tip.
                    let belly = (PI * t).sin() * (0.20 + 0.22 * f.inward.max(0.0));
                    let reach = 0.07 + belly - 0.05 * f.inward.max(0.0) * t
                        + (-f.inward).max(0.0) * 0.75 * t * t;
                    let curl = (-f.inward).max(0.0) * 0.30 * ((t - 0.75) / 0.25).max(0.0).powi(2);
                    (
                        out * tall * reach
                            + side * twist * (TAU * t).sin()
                            + Vec3::Y * high * (t.powf(0.85) - curl),
                        thick * (1.0 - 0.80 * t),
                    )
                })
                .collect();
            let (tint, glow) = (f.flesh, f.glow.max(f.lit));
            self.limb(&way, if self.fine { 4 } else { 3 }, |t| Flesh {
                tint: tint.map(|c| c * (0.45 + 0.6 * t)),
                glow: glow * t * t,
                mark: marks::THREADS,
            });
        }
    }

    fn eggs(&mut self, f: &Fruit) {
        let count = (2.0 + 4.0 * f.eggs) as usize;
        let around = self.dice.between(0.0, TAU);
        let foot = (f.thick * f.flare).max(0.4 * if f.stalk < 0.1 { f.wide } else { 0.0 });
        for k in 0..count {
            let turn = around + 2.4 * k as f32;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let far = foot + self.dice.between(0.05, 0.22);
            let r = self.dice.between(0.022, 0.05) * (0.7 + 0.6 * f.eggs);
            let high = r * self.dice.between(1.2, 3.4);
            let at = out * far;
            let flesh = Flesh {
                tint: f.flesh.map(|c| c * 0.7),
                glow: f.lit,
                mark: marks::THREADS,
            };
            self.limb(
                &[(at, r * 0.42), (at + Vec3::Y * high, r * 0.34)],
                4,
                |_| flesh,
            );
            let cap = Flesh {
                tint: std::array::from_fn(|c| 0.5 * (f.cap[c] + f.flesh[c])),
                glow: 0.45 * f.glow,
                mark: marks::PLAIN,
            };
            self.bead(
                at + Vec3::Y * (high + 0.5 * r),
                Vec3::Y + out * 0.2,
                r,
                r * 1.35,
                cap,
                true,
            );
        }
    }

    /// Cups side by side in rows that widen upward, all open to one side.
    fn comb(&mut self, f: &Fruit) {
        let turn = self.dice.between(0.0, TAU);
        let (out, side) = (
            Vec3::new(turn.cos(), 0.0, turn.sin()),
            Vec3::new(-turn.sin(), 0.0, turn.cos()),
        );
        // A place on the bowed sheet they sit in.
        let on = |x: f32, y: f32| side * x + Vec3::Y * y + out * (0.55 * x * x + 0.10 * y * y);
        let rows: &[(usize, f32)] = if self.fine {
            &[(2, 0.26), (4, 0.52), (5, 0.86)]
        } else {
            &[(3, 0.75)]
        };
        let sides = if self.fine { 6 } else { 4 };
        let slack = self.dice.between(0.85, 1.05);
        for (n, (count, far)) in rows.iter().enumerate() {
            for k in 0..*count {
                let spread = 2.7;
                let a = spread * ((k as f32 + 0.5) / *count as f32 - 0.5);
                let middle = (a.sin() * far * 0.92, 0.06 + a.cos().max(-0.1) * far * 0.80);
                let r = spread * far / *count as f32 * 0.54 * slack * self.dice.between(0.92, 1.12);
                let heart = on(middle.0, middle.1) - out * r * 0.55;
                let deep = Flesh {
                    tint: f.flesh.map(|c| c * 0.5),
                    glow: f.glow,
                    mark: marks::PLAIN,
                };
                let floor = self.corner(heart, 0.5, deep);
                let phase = 0.5 * n as f32;
                let ring: Vec<u16> = (0..sides)
                    .map(|s| {
                        let b = TAU * s as f32 / sides as f32 + phase;
                        let at = on(
                            middle.0 + r * b.cos(),
                            (middle.1 + r * b.sin() * 0.96).max(-0.01),
                        );
                        self.corner(
                            at,
                            1.0,
                            Flesh {
                                tint: f.cap.map(|c| c * 1.25),
                                glow: 0.10 * f.glow,
                                mark: marks::PLAIN,
                            },
                        )
                    })
                    .collect();
                // Straight walls down to a round floor, as a cup has.
                let low: Vec<u16> = ring
                    .iter()
                    .map(|k| {
                        let at = self.at(*k);
                        let flat = heart + (at - heart - out * out.dot(at - heart)) * 0.72;
                        self.corner(
                            flat,
                            1.0,
                            Flesh {
                                glow: 0.55 * f.glow,
                                ..deep
                            },
                        )
                    })
                    .collect();
                for s in 0..sides {
                    let next = (s + 1) % sides;
                    let (a, b) = (ring[s], ring[next]);
                    if self.fine {
                        self.face(a, b, low[next], out);
                        self.face(a, low[next], low[s], out);
                        self.face(low[s], low[next], floor, out);
                    } else {
                        self.face(a, b, floor, out);
                    }
                    // Seen from behind it is open too.
                    self.face(a, b, floor, -out);
                }
            }
        }
    }
}

/// A kind of the old model, told in these numbers: for the evolution lab,
/// whose fungi still choose a form from a list.
pub(crate) fn of_kind(kind: &crate::flora::Kind) -> Fruit {
    use crate::flora::Form;
    let (wide, rise, stalk) = kind.crown;
    let base = parent(match kind.form {
        Form::Plain | Form::Dome if rise < 0.0 => "ringed goblet",
        Form::Plain | Form::Dome => "old cap",
        Form::Bracket => "bracket",
        Form::Ball => "ball",
        Form::Club => "club",
        Form::Column => "column",
        Form::Cup => "cup",
        Form::Star => "earth star",
        Form::Cage => "cage",
        Form::Arms => "graspers",
        Form::Veil => "bride",
        Form::Spines => "icicles",
        Form::Jelly => "jelly",
    });
    let mut own = Fruit {
        cap: kind.foliage,
        flesh: kind.bark,
        glow: 0.15,
        lit: 0.0,
        thick: (0.5 / kind.slender).clamp(0.008, 0.3),
        ..base
    };
    if matches!(kind.form, Form::Plain | Form::Dome | Form::Veil) {
        (own.wide, own.rise, own.stalk) = (wide, rise, stalk);
        own.many = f32::from(kind.stems.clamp(1, 6));
    }
    if matches!(kind.form, Form::Ball | Form::Jelly | Form::Cup) {
        (own.wide, own.rise) = (wide, if base.rise < 0.0 { base.rise } else { rise });
    }
    if kind.form == Form::Bracket {
        own.tiers = f32::from(kind.stems.clamp(1, 6));
    }
    for ((trait_, _), (_, least, most)) in own.each().into_iter().zip(0..).zip(Fruit::TRAITS) {
        *trait_ = trait_.clamp(*least, *most);
    }
    own.settled()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn whole(s: &Shape) {
        assert_eq!(s.triangles.len() % 3, 0);
        assert!(
            s.triangles
                .iter()
                .all(|t| usize::from(*t) < s.corners.len())
        );
        for c in &s.corners {
            assert!(
                c.at.iter()
                    .chain(&c.tint)
                    .chain(&c.on_card)
                    .all(|x| x.is_finite())
            );
            assert!((0.5..1.0).contains(&c.part), "{}", c.part);
            assert!((0.0..=1.3).contains(&c.on_card[1]), "glow {}", c.on_card[1]);
        }
    }

    #[test]
    fn every_parent_and_every_cross_stands_within_budget() {
        let mut most = (0, 0, String::new());
        let mut bad = Vec::new();
        for (i, a) in PARENTS.iter().enumerate() {
            for (j, b) in PARENTS.iter().enumerate() {
                for n in 0..3u64 {
                    let seed = mix((i as u64) << 32 | (j as u64) << 8 | n);
                    let child = if i == j {
                        a.1.settled()
                    } else {
                        a.1.cross(&b.1, 0.5, &mut Dice(seed))
                    };
                    let (full, simple) = (child.body(true, seed), child.body(false, seed));
                    whole(&full);
                    whole(&simple);
                    let (f, s) = (full.triangles.len() / 3, simple.triangles.len() / 3);
                    let name = format!("{} x {} {n}", a.0, b.0);
                    if f > 860 || s > 62 || s >= f || f <= 40 {
                        bad.push(format!("{name}: {f} {s}"));
                    }
                    if f > most.0 {
                        most = (f, s, name.clone());
                    }
                    let low = full.corners.iter().map(|c| c.at[1]).fold(1.0, f32::min);
                    assert!((-0.25..0.02).contains(&low), "{name}: {low}");
                }
            }
        }
        println!("the most: {most:?}");
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn a_child_is_of_both_parents() {
        let (a, b) = (parent("witch's hood"), parent("ringed goblet"));
        let mut from = [0, 0];
        for seed in 0..40 {
            let mut c = a.cross(&b, 0.5, &mut Dice(mix(seed)));
            let (mut a, mut b) = (a, b);
            for ((c, a), b) in c.each().into_iter().zip(a.each()).zip(b.each()) {
                if (*a - *b).abs() > 0.1 {
                    from[usize::from((*c - *b).abs() < (*c - *a).abs())] += 1;
                }
            }
        }
        println!("nearer to the one {}, to the other {}", from[0], from[1]);
        assert!(from[0] * 3 > from[1] && from[1] * 3 > from[0]);
    }
}
