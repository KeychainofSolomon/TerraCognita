//! Plants that stand on the ground: which, where, and of what shape.
//!
//! This follows `docs/flora.md`.
//!
//! **Which.** [`KINDS`] is a table with a row for every kind of tree: where
//! it lives, how common it is, how tall it can grow, how stout it is, what
//! its crown, its leaves and its bark are like. A new kind is a new row.
//! Where several kinds fit a place, all of them occur, each with stretches
//! where it leads.
//!
//! **Where.** The processor decides, exactly. Every face of the planet is
//! laid out in fixed cells. Each cell holds one candidate, with a place and
//! a strength that follow from the cell alone; a candidate keeps its place
//! if no stronger one lies within the spacing. So plants keep their
//! distance, the result does not depend on any order, and two patches of
//! ground always agree. There are three storeys, each with candidates of
//! its own, and the big decide for the small: giants first, with room
//! around them; then the trees of the canopy; then small trees and shrubs
//! under them. Whether a candidate that kept its place really stands is
//! decided by the ground table: by the amount of the cover it belongs to,
//! and for a cover that lies in a band of the lie of the land, only there.
//!
//! **What shape.** Broad trees are grown by competition for space: points
//! are scattered where the crown may be, and branches grow towards them
//! and use them up. The trunk is grown in pieces of unequal length that
//! bend at their joints. Conifers of one stem are built whorl by whorl.
//! A few shapes of each kind are made once; every plant is one of them,
//! turned and scaled by its place.

use crate::cube::PatchId;
use crate::ground::{self, LAYERS, Spread};
use crate::patch::{PATCH_CELLS, SurfacePoint};
use crate::seed::{Subsystem, derive, mix};
use glam::{DVec3, Quat, Vec3};

/// What stands on a row of the ground table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    Nothing,
    /// The trees of dry land, by kind.
    Trees,
    /// Trees that stand in the tide.
    Shore,
    Caps,
}

/// The storey a kind belongs to. The big decide for the small.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Storey {
    /// Trees so large that others make room for them.
    Giant,
    Canopy,
    /// Small trees and shrubs that live under the canopy.
    Under,
}

/// How a kind is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    /// Grown by competition for space: a trunk that forks into limbs.
    Grown,
    /// One straight stem with whorls of boughs.
    Whorled,
    Cap,
}

/// The pictures in the leaf texture: sixteen places, four by four.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    /// Small broad leaves on a twig. A twig's foot is at the bottom.
    Broad = 0,
    /// A needled bough.
    Needle = 1,
    /// A whole crown of leaves, for trees in the middle distance.
    Crown = 2,
    /// A whole conifer, likewise.
    Spire = 3,
    /// Paired leaflets along stalks, as ash has.
    Pinnate = 4,
    /// Long narrow blades along a hanging twig, as willow has.
    Hanging = 5,
    /// Bursts of long needles, as pine has.
    Tuft = 6,
    /// A few large leaves, as teak has.
    Large = 7,
    /// Thick oval leaves in rosettes, as mangrove has.
    Thick = 8,
    /// Fine feathers of tiny leaflets, as poinciana and redwood have.
    Feather = 9,
}

/// A range like the ground table's: rises from nothing at the first number
/// to all at the second, stays, and falls from the third to nothing at the
/// fourth.
type Span = [f32; 4];
const ANY: Span = [-999.0, -998.0, 998.0, 999.0];

fn share(span: Span, x: f32) -> f32 {
    let step = |a: f32, b: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    step(span[0], span[1]) * (1.0 - step(span[2], span[3]))
}

/// One kind of plant. Measures are those of the living tree.
#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub name: &'static str,
    /// Which cover of the ground table it belongs to.
    pub on: Stand,
    pub storey: Storey,
    pub build: Build,
    /// Where it lives: degrees at its place, and rain from 0 to 1.
    pub warmth: Span,
    pub rain: Span,
    /// Where on the lie of the land, from 0 (low, damp) to 1 (high, dry).
    pub lie: Span,
    /// How common it is among the kinds that fit a place.
    pub common: f32,
    /// Metres: as tall as it grows on the best ground.
    pub tallest: f32,
    /// Its height over the width of its trunk at breast height, grown in a
    /// forest. A beech is about 65; a giant sequoia 12.
    pub slender: f32,
    /// Half-width and half-depth of its crown, and the height of the
    /// crown's middle, in heights of the tree, grown in a forest.
    pub crown: (f32, f32, f32),
    /// How much its trunk turns aside at a joint, in radians.
    pub bend: f32,
    pub leaf: Picture,
    /// Metres: the length of one spray of leaves.
    pub spray: f32,
    /// From 0 to 1: how much its sprays hang.
    pub hang: f32,
    /// Its foliage, as a tint on the colour its cover has from far; and its bark.
    pub foliage: [f32; 3],
    pub bark: [f32; 3],
    /// Blossom: its colour, and the share of sprays in bloom.
    pub bloom: ([f32; 3], f32),
    /// Stems from one foot.
    pub stems: u8,
    /// Roots that arch out of the trunk above the ground.
    pub stilts: bool,
    /// A dead tree: branches without leaves.
    pub bare: bool,
}

const TREE: Kind = Kind {
    name: "",
    on: Stand::Trees,
    storey: Storey::Canopy,
    build: Build::Grown,
    warmth: ANY,
    rain: ANY,
    lie: ANY,
    common: 1.0,
    tallest: 30.0,
    slender: 60.0,
    crown: (0.18, 0.18, 0.82),
    bend: 0.10,
    leaf: Picture::Broad,
    spray: 2.2,
    hang: 0.0,
    foliage: [1.0, 1.0, 1.0],
    bark: [0.085, 0.068, 0.052],
    bloom: ([0.0; 3], 0.0),
    stems: 1,
    stilts: false,
    bare: false,
};

/// Shapes made in advance for each kind: the first grew in the open, the
/// others in a forest.
pub const VARIANTS: usize = 3;

/// The kinds there are.
pub const KINDS: &[Kind] = &[
    // The tallest tree there is: to 115 m on Earth, on foggy coasts with
    // much rain and no hard frost. A straight red trunk, bare for half its
    // height, and a narrow crown of flat sprays.
    Kind {
        name: "coast redwood",
        storey: Storey::Giant,
        build: Build::Whorled,
        warmth: [8.0, 10.5, 17.0, 20.0],
        rain: [0.62, 0.74, 998.0, 999.0],
        tallest: 95.0,
        slender: 24.0,
        crown: (0.085, 0.27, 0.72),
        leaf: Picture::Feather,
        spray: 5.0,
        foliage: [0.72, 0.92, 0.80],
        bark: [0.200, 0.078, 0.046],
        ..TREE
    },
    // The most massive: to 85 m, with a trunk 8 m and more through, in
    // cool mountains with snow in winter. A cone of a crown on a red column.
    Kind {
        name: "giant sequoia",
        storey: Storey::Giant,
        build: Build::Whorled,
        warmth: [2.0, 4.5, 9.5, 12.0],
        rain: [0.40, 0.52, 0.86, 0.96],
        tallest: 82.0,
        slender: 12.0,
        crown: (0.12, 0.30, 0.68),
        leaf: Picture::Needle,
        spray: 5.5,
        foliage: [0.78, 0.95, 0.74],
        bark: [0.250, 0.098, 0.050],
        ..TREE
    },
    // Scots pine and its like: cold or poor, rather dry ground. A bare
    // trunk, red higher up, and a flat crown of tufts when old.
    Kind {
        name: "pine",
        warmth: [-11.0, -8.5, 18.0, 23.0],
        rain: [0.22, 0.36, 0.66, 0.84],
        lie: [0.25, 0.45, 998.0, 999.0],
        common: 0.9,
        tallest: 32.0,
        slender: 62.0,
        crown: (0.19, 0.12, 0.88),
        bend: 0.12,
        leaf: Picture::Tuft,
        spray: 2.0,
        foliage: [0.66, 0.88, 0.76],
        bark: [0.190, 0.098, 0.060],
        ..TREE
    },
    // Spruce: the spire of the cold forest.
    Kind {
        name: "spruce",
        build: Build::Whorled,
        warmth: [-10.0, -7.0, 6.0, 10.0],
        rain: [0.36, 0.50, 998.0, 999.0],
        tallest: 44.0,
        slender: 80.0,
        crown: (0.15, 0.36, 0.60),
        leaf: Picture::Needle,
        spray: 3.4,
        foliage: [0.74, 0.90, 0.86],
        bark: [0.075, 0.060, 0.050],
        ..TREE
    },
    // Willow: on low, wet ground. A short stout trunk and a wide crown of
    // hanging twigs with narrow, grey-green leaves.
    Kind {
        name: "willow",
        warmth: [2.0, 6.0, 18.0, 22.0],
        rain: [0.28, 0.40, 998.0, 999.0],
        lie: [-999.0, -998.0, 0.22, 0.36],
        common: 3.0,
        tallest: 22.0,
        slender: 26.0,
        crown: (0.34, 0.24, 0.70),
        bend: 0.18,
        leaf: Picture::Hanging,
        spray: 3.0,
        hang: 1.0,
        foliage: [0.95, 1.08, 0.86],
        bark: [0.100, 0.086, 0.066],
        ..TREE
    },
    // Oak: the broad tree of temperate lowland. To 40 m, stout, with
    // heavy crooked limbs.
    Kind {
        name: "oak",
        warmth: [5.0, 8.0, 16.5, 21.0],
        rain: [0.40, 0.50, 998.0, 999.0],
        tallest: 38.0,
        slender: 40.0,
        crown: (0.25, 0.21, 0.77),
        bend: 0.17,
        foliage: [0.90, 1.00, 0.74],
        ..TREE
    },
    // Teak: monsoon forest. A tall straight grey trunk and very large leaves.
    Kind {
        name: "teak",
        warmth: [16.5, 20.5, 998.0, 999.0],
        rain: [0.48, 0.60, 998.0, 999.0],
        tallest: 40.0,
        slender: 58.0,
        crown: (0.16, 0.17, 0.83),
        bend: 0.06,
        leaf: Picture::Large,
        spray: 2.8,
        foliage: [1.00, 1.05, 0.70],
        bark: [0.150, 0.128, 0.100],
        ..TREE
    },
    // Yew: a small, very dark, very old tree under others. A stout
    // fluted trunk, red-brown, and a low wide crown.
    Kind {
        name: "yew",
        storey: Storey::Under,
        warmth: [5.0, 8.0, 14.0, 17.0],
        rain: [0.46, 0.58, 998.0, 999.0],
        common: 0.35,
        tallest: 16.0,
        slender: 13.0,
        crown: (0.36, 0.28, 0.62),
        bend: 0.20,
        leaf: Picture::Needle,
        spray: 2.0,
        foliage: [0.40, 0.54, 0.50],
        bark: [0.150, 0.070, 0.058],
        ..TREE
    },
    // Royal poinciana, the flame tree: hot country with a dry season. Low,
    // with a flat umbrella wider than the tree is tall, feathery leaves
    // and scarlet blossom.
    Kind {
        name: "poinciana",
        warmth: [19.0, 22.5, 998.0, 999.0],
        rain: [0.26, 0.36, 0.60, 0.74],
        tallest: 13.0,
        slender: 17.0,
        crown: (0.50, 0.13, 0.84),
        bend: 0.20,
        leaf: Picture::Feather,
        spray: 2.4,
        foliage: [0.95, 1.14, 0.62],
        bark: [0.140, 0.120, 0.100],
        bloom: ([0.560, 0.050, 0.020], 0.38),
        ..TREE
    },
    // Red mangrove: in the tide of warm shores, on arching roots.
    Kind {
        name: "mangrove",
        on: Stand::Shore,
        tallest: 12.0,
        slender: 30.0,
        crown: (0.36, 0.22, 0.72),
        bend: 0.22,
        leaf: Picture::Thick,
        spray: 1.8,
        foliage: [0.74, 0.95, 0.60],
        bark: [0.120, 0.090, 0.070],
        stilts: true,
        ..TREE
    },
    // Wild service tree: scattered and rare among oaks, never in stands.
    // Leaves like a maple's, which turn copper.
    Kind {
        name: "wild service tree",
        warmth: [6.0, 9.0, 14.0, 17.0],
        rain: [0.44, 0.54, 0.80, 0.92],
        common: 0.07,
        tallest: 24.0,
        slender: 50.0,
        crown: (0.20, 0.19, 0.80),
        foliage: [1.30, 0.92, 0.50],
        bark: [0.095, 0.080, 0.070],
        ..TREE
    },
    // Elm: tall, its limbs rising and spreading like a fountain.
    Kind {
        name: "elm",
        warmth: [5.0, 8.0, 15.0, 18.0],
        rain: [0.50, 0.62, 998.0, 999.0],
        common: 0.6,
        tallest: 36.0,
        slender: 46.0,
        crown: (0.24, 0.23, 0.78),
        bend: 0.09,
        foliage: [0.84, 1.00, 0.70],
        ..TREE
    },
    // Ash: tall and airy, with a pale trunk and paired leaflets.
    Kind {
        name: "ash",
        warmth: [4.0, 7.0, 14.0, 17.0],
        rain: [0.50, 0.60, 998.0, 999.0],
        lie: [-999.0, -998.0, 0.60, 0.80],
        common: 0.7,
        tallest: 34.0,
        slender: 60.0,
        crown: (0.18, 0.19, 0.82),
        leaf: Picture::Pinnate,
        spray: 2.4,
        foliage: [1.06, 1.10, 0.80],
        bark: [0.160, 0.150, 0.132],
        ..TREE
    },
    // Hazel: a shrub of many stems under the trees.
    Kind {
        name: "hazel",
        storey: Storey::Under,
        warmth: [4.0, 7.0, 15.0, 18.0],
        rain: [0.40, 0.50, 998.0, 999.0],
        tallest: 7.0,
        slender: 40.0,
        crown: (0.40, 0.30, 0.64),
        bend: 0.22,
        spray: 1.5,
        foliage: [1.00, 1.10, 0.70],
        stems: 4,
        ..TREE
    },
    // A dead tree, of any kind: now and then, wherever trees stand.
    Kind {
        name: "dead tree",
        warmth: [-9.0, -6.0, 998.0, 999.0],
        common: 0.035,
        tallest: 26.0,
        slender: 45.0,
        crown: (0.22, 0.20, 0.78),
        bend: 0.16,
        bark: [0.110, 0.100, 0.090],
        bare: true,
        ..TREE
    },
    Kind {
        name: "fungal cap",
        on: Stand::Caps,
        build: Build::Cap,
        tallest: 9.0,
        ..TREE
    },
];

/// One corner of a shape. A plant is one unit tall and stands on the origin.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: [f32; 3],
    /// 0: wood. From 1 to 2: a solid mass. From 3 to 4: a card of foliage,
    /// cut out by the leaf texture. From 5 to 6: a card of blossom. The
    /// fraction tells one from the next.
    pub part: f32,
    /// Where in the leaf texture, for a card.
    pub on_card: [f32; 2],
    /// Wood and blossom: its colour; below zero, the colour of its ground.
    /// Foliage: a tint on the colour its cover has from far.
    pub tint: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u16>,
    /// The tint that corners get as they are made.
    tint: [f32; 3],
}

/// A variant of a kind in its two forms: the full plant for near, and a
/// simplified one with the same outline for the middle distance.
#[derive(Clone, Debug)]
pub struct Variant {
    pub full: Shape,
    pub simple: Shape,
}

/// One plant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    /// Metres from the patch centre, on the ground.
    pub offset: [f32; 3],
    /// Metres tall.
    pub height: f32,
    /// Radians it is turned about its own axis.
    pub turn: f32,
    /// Which shape: its kind's row in [`KINDS`] times `VARIANTS`, plus the variant.
    pub shape: u16,
    /// Its row of the ground table, which gives its colours from far.
    pub row: u8,
    /// Warmth at its height in degrees, and rain: for its colours.
    pub warmth: f32,
    pub rain: f32,
    /// From 0 to 1: tells it from its neighbours.
    pub tint: f32,
}

impl Plant {
    pub fn kind(&self) -> &'static Kind {
        &KINDS[self.shape as usize / VARIANTS]
    }
}

// ---------------------------------------------------------------- shapes

struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = mix(self.0.wrapping_add(0x9e37_79b9_7f4a_7c15));
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }

    /// A direction, evenly from all.
    fn direction(&mut self) -> Vec3 {
        loop {
            let v = Vec3::new(
                self.between(-1.0, 1.0),
                self.between(-1.0, 1.0),
                self.between(-1.0, 1.0),
            );
            if v.length_squared() <= 1.0 && v.length_squared() > 1.0e-4 {
                return v.normalize();
            }
        }
    }
}

impl Shape {
    /// An empty shape whose corners will get this tint.
    fn tinted(tint: [f32; 3]) -> Self {
        Self {
            tint,
            ..Self::default()
        }
    }

    fn corner(&mut self, at: Vec3, part: f32) -> u16 {
        self.corners.push(Corner {
            at: at.to_array(),
            part,
            on_card: [0.0; 2],
            tint: self.tint,
        });
        (self.corners.len() - 1) as u16
    }

    /// A triangle that faces away from `inside`.
    fn triangle(&mut self, a: u16, b: u16, c: u16, inside: Vec3) {
        let at = |i: u16| Vec3::from(self.corners[i as usize].at);
        let facing = (at(b) - at(a)).cross(at(c) - at(a));
        if facing.dot(at(a) - inside) >= 0.0 {
            self.triangles.extend([a, b, c]);
        } else {
            self.triangles.extend([a, c, b]);
        }
    }

    /// A piece of stem from `a` to `b`, so thick at either end. A thickness
    /// of nothing at `b` closes it to a point.
    fn stem(&mut self, a: Vec3, b: Vec3, thick: (f32, f32), sides: u16, part: f32) {
        let along = (b - a).normalize_or(Vec3::Y);
        let side = along.any_orthonormal_vector();
        let ring = |shape: &mut Shape, at: Vec3, r: f32| -> Vec<u16> {
            (0..sides)
                .map(|k| {
                    let angle = std::f32::consts::TAU * f32::from(k) / f32::from(sides);
                    let out = Quat::from_axis_angle(along, angle) * side;
                    shape.corner(at + out * r, part)
                })
                .collect()
        };
        let low = ring(self, a, thick.0);
        let inside = (a + b) * 0.5;
        if thick.1 <= 0.0 {
            let tip = self.corner(b, part);
            for k in 0..sides as usize {
                self.triangle(low[k], low[(k + 1) % sides as usize], tip, inside);
            }
            return;
        }
        let high = ring(self, b, thick.1);
        for k in 0..sides as usize {
            let next = (k + 1) % sides as usize;
            self.triangle(low[k], low[next], high[next], inside);
            self.triangle(low[k], high[next], high[k], inside);
        }
    }

    /// A limb: one unbroken skin through a row of places, so thick at each.
    /// Rings of corners are carried along the limb without twisting, so that
    /// it has no seams where it bends.
    fn limb(&mut self, places: &[(Vec3, f32)], sides: u16) {
        let mut side = Vec3::X;
        let mut last: Vec<u16> = Vec::new();
        for k in 0..places.len() {
            let before = places[k.saturating_sub(1)].0;
            let after = places[(k + 1).min(places.len() - 1)].0;
            let along = (after - before).normalize_or(Vec3::Y);
            side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
            let (at, thick) = places[k];
            let ring: Vec<u16> = (0..sides)
                .map(|n| {
                    let angle = std::f32::consts::TAU * f32::from(n) / f32::from(sides);
                    let out = Quat::from_axis_angle(along, angle) * side;
                    self.corner(at + out * thick, 0.0)
                })
                .collect();
            if !last.is_empty() {
                let inside = (at + places[k - 1].0) * 0.5;
                for n in 0..sides as usize {
                    let next = (n + 1) % sides as usize;
                    self.triangle(last[n], last[next], ring[next], inside);
                    self.triangle(last[n], ring[next], ring[n], inside);
                }
            }
            last = ring;
        }
    }

    /// A card: a flat piece showing one picture of the leaf texture. It
    /// starts at `foot`, runs `along`, and is `across` wide; both give its
    /// size too. It is seen from both sides. `part` is 3 for foliage and 5
    /// for blossom.
    fn card(
        &mut self,
        foot: Vec3,
        along: Vec3,
        across: Vec3,
        picture: Picture,
        part: f32,
        dice: &mut Dice,
    ) {
        let part = part + dice.roll() * 0.99;
        let tile = (picture as u32 % 4, picture as u32 / 4);
        // A hair inside its picture, so that the neighbours do not show.
        let (near, far) = (0.004, 0.246);
        let first = self.corners.len() as u16;
        for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let at = foot + across * (x - 0.5) + along * y;
            self.corners.push(Corner {
                at: at.to_array(),
                part,
                on_card: [
                    tile.0 as f32 * 0.25 + near + (far - near) * x,
                    tile.1 as f32 * 0.25 + near + (far - near) * (1.0 - y),
                ],
                tint: self.tint,
            });
        }
        self.triangles
            .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }

    fn add(&mut self, other: &Shape) {
        let first = self.corners.len() as u16;
        self.corners.extend(&other.corners);
        self.triangles
            .extend(other.triangles.iter().map(|i| i + first));
    }

    /// Scales the shape to stand one unit tall.
    fn stand_one_unit_tall(&mut self) {
        let top = self.corners.iter().map(|c| c.at[1]).fold(0.0, f32::max);
        for c in &mut self.corners {
            c.at = (Vec3::from(c.at) / top).to_array();
        }
    }
}

/// How one tree of a kind stands, in heights of the tree.
struct Habit {
    /// Middle and half-widths of the space the crown may fill.
    crown: (Vec3, Vec3),
    /// How far the trunk's top is pushed sideways.
    lean: Vec3,
    /// How much the trunk turns aside at each of its joints, in radians.
    bend: f32,
    /// Half the trunk's width, at the foot above the flare.
    stout: f32,
    /// The length of a spray of leaves.
    spray: f32,
    /// The thinnest limb that is drawn, in thicknesses of the trunk.
    twigs: f32,
    /// Points scattered for the crown: more make a fuller one.
    points: usize,
}

#[derive(Clone, Copy)]
struct Joint {
    at: Vec3,
    parent: usize,
    /// Half its thickness, from what it carries.
    thick: f32,
    /// How much it carries, and how many branches leave it.
    load: f32,
    children: u32,
}

/// Grows a tree's branches by competition for space (Runions, Lane and
/// Prusinkiewicz, 2007). Points are scattered where the crown may be. In
/// every round, each point pulls on the joint nearest to it; a joint that is
/// pulled puts out a new piece towards the middle of its pulls; points that
/// a branch has reached are used up. Branches so share the space out
/// between them, and none is a copy of another.
fn colonise(habit: &Habit, dice: &mut Dice) -> Vec<Joint> {
    const STEP: f32 = 0.03;
    let (middle, size) = habit.crown;
    // Wider crowns are searched with a longer arm.
    let reach = 0.14 + 0.3 * size.x.max(size.z);
    let used = 0.042;
    let joint = |at: Vec3, parent: usize| Joint {
        at,
        parent,
        thick: 0.0,
        load: 0.0,
        children: 0,
    };
    // The trunk: grown in pieces of unequal length. At each joint it turns
    // aside a little, now and then a lot, and is drawn back towards the
    // light above and towards where its crown has room.
    let top = (middle.y - 0.8 * size.y).max(0.08);
    let mut joints = vec![joint(Vec3::ZERO, 0)];
    let mut heading = (Vec3::Y + habit.lean * 0.6).normalize();
    while joints[joints.len() - 1].at.y < top {
        let here = joints[joints.len() - 1].at;
        let kink = if dice.roll() < 0.15 { 3.0 } else { 1.0 };
        let aside = dice.direction() * Vec3::new(1.0, 0.2, 1.0) * habit.bend * kink;
        let goal = Vec3::new(habit.lean.x, top, habit.lean.z) - here;
        heading = (heading + aside + Vec3::Y * 0.20 + goal.normalize_or_zero() * 0.22).normalize();
        let pieces = (top * dice.between(0.06, 0.17) / STEP).ceil() as usize;
        for _ in 0..pieces {
            let last = joints.len() - 1;
            joints.push(joint(joints[last].at + heading * STEP, last));
        }
    }
    // Where the crown may be: more points towards its outside, where the light is.
    let heart = Vec3::new(habit.lean.x, middle.y, habit.lean.z);
    let mut points: Vec<Vec3> = Vec::new();
    while points.len() < habit.points {
        let v = dice.direction() * dice.roll().powf(0.4);
        points.push(heart + v * size);
    }
    for _ in 0..110 {
        let mut pulls = vec![Vec3::ZERO; joints.len()];
        let mut pulled = false;
        for p in &points {
            let mut nearest = (reach, usize::MAX);
            for (k, j) in joints.iter().enumerate() {
                let away = j.at.distance(*p);
                if away < nearest.0 {
                    nearest = (away, k);
                }
            }
            if nearest.1 != usize::MAX {
                pulls[nearest.1] += (*p - joints[nearest.1].at).normalize_or_zero();
                pulled = true;
            }
        }
        if !pulled {
            break;
        }
        for k in 0..pulls.len() {
            if pulls[k] == Vec3::ZERO {
                continue;
            }
            // Limbs sag a little under their own weight, and no piece
            // grows quite where it was pulled.
            let astray = dice.direction() * 0.22;
            let towards =
                (pulls[k].normalize_or_zero() + astray - Vec3::Y * 0.06).normalize_or(Vec3::Y);
            let at = joints[k].at + towards * STEP;
            if joints.iter().all(|j| j.at.distance(at) > 0.3 * STEP) {
                joints.push(joint(at, k));
            }
        }
        points.retain(|p| joints.iter().all(|j| j.at.distance(*p) > used));
    }
    // Every limb is as thick as what it carries: the area of a limb's
    // cut is the areas of its branches added up, as Leonardo noted.
    for k in (1..joints.len()).rev() {
        let own = joints[k].load.max(1.0);
        joints[k].load = own;
        let parent = joints[k].parent;
        joints[parent].load += own;
        joints[parent].children += 1;
    }
    let whole = joints[0].load.max(1.0);
    for j in &mut joints {
        j.thick = habit.stout * (j.load.max(1.0) / whole).sqrt();
    }
    joints
}

/// One stem of a tree that is grown, in full and simplified.
fn grown(kind: &Kind, habit: &Habit, dice: &mut Dice) -> (Shape, Shape) {
    let joints = colonise(habit, dice);
    let mut full = Shape::tinted(kind.bark);
    let mut simple = Shape::tinted(kind.bark);
    // The foot of a tree spreads into its roots.
    let flare = |at: Vec3| 1.0 + 1.0 * (-at.y / 0.022).exp();
    let thinnest = habit.stout * habit.twigs;
    let mut branches: Vec<Vec<usize>> = vec![Vec::new(); joints.len()];
    for k in 1..joints.len() {
        branches[joints[k].parent].push(k);
    }
    // From further off, only the trunk: in two pieces, so that it keeps its lean.
    let mut fork = 0;
    while let [next] = branches[fork][..] {
        fork = next;
    }
    let half = joints[fork / 2];
    let foot = joints[0].thick * 1.8;
    simple.stem(Vec3::ZERO, half.at, (foot, half.thick), 4, 0.0);
    simple.stem(
        half.at,
        joints[fork].at,
        (half.thick, joints[fork].thick),
        4,
        0.0,
    );
    // Limbs: from each fork to the next, one unbroken skin, with a ring
    // of corners wherever it bends and at least at every third joint.
    let mut starts = vec![0usize];
    let mut tips: Vec<(Vec3, Vec3)> = Vec::new();
    while let Some(start) = starts.pop() {
        for &first in &branches[start] {
            let mut run = vec![start, first];
            while let [next] = branches[*run.last().expect("a run has joints")][..] {
                run.push(next);
            }
            let end = *run.last().expect("a run has joints");
            let mut places = vec![(
                joints[start].at,
                joints[start].thick * flare(joints[start].at),
            )];
            let mut heading = (joints[first].at - joints[start].at).normalize_or(Vec3::Y);
            let mut since = 0;
            for pair in run.windows(2).skip(1) {
                let (here, next) = (joints[pair[0]], joints[pair[1]]);
                let turned = (next.at - here.at).normalize_or(heading);
                since += 1;
                if here.thick < thinnest {
                    break;
                }
                if since >= 3 || turned.dot(heading) < 0.94 {
                    places.push((here.at, here.thick * flare(here.at)));
                    heading = turned;
                    since = 0;
                }
            }
            if joints[end].thick >= thinnest {
                places.push((joints[end].at, joints[end].thick * flare(joints[end].at)));
            }
            if places.len() >= 2 {
                let sides = if joints[start].thick > 0.7 * habit.stout {
                    6
                } else if joints[start].thick > 0.4 * habit.stout {
                    4
                } else {
                    3
                };
                full.limb(&places, sides);
            }
            if branches[end].is_empty() {
                let before = joints[joints[end].parent].at;
                tips.push((
                    joints[end].at,
                    (joints[end].at - before).normalize_or(Vec3::Y),
                ));
            }
            starts.push(end);
        }
    }
    if kind.stilts {
        // Roots that leave the trunk well above the ground and arch down.
        let roots = 7;
        for k in 0..roots {
            let angle = std::f32::consts::TAU * k as f32 / roots as f32 + dice.between(-0.3, 0.3);
            let out = Vec3::new(angle.cos(), 0.0, angle.sin());
            let from = joints[fork / 3].at.y.max(0.12) * dice.between(0.8, 1.3);
            let far = dice.between(0.14, 0.24);
            let thick = habit.stout * 0.45;
            let arch = [
                (Vec3::Y * from, thick),
                (Vec3::Y * from * 0.85 + out * far * 0.6, thick * 0.9),
                (Vec3::Y * -0.02 + out * far, thick * 0.7),
            ];
            full.limb(&arch, 3);
        }
    }
    if kind.bare {
        return (full, simple);
    }
    // Foliage: sprays of leaves at the ends of twigs, not closer together
    // than they need to be. Each is two cards: one lying, as the leaves of a
    // layer do, and one standing, so that the crown has body from the side.
    // On a tree whose twigs hang, both hang.
    let (middle, size) = habit.crown;
    let heart = Vec3::new(habit.lean.x, middle.y, habit.lean.z);
    let mut hung: Vec<Vec3> = Vec::new();
    for (at, heading) in tips {
        if hung.iter().any(|h| h.distance(at) < 0.5 * habit.spray) {
            continue;
        }
        hung.push(at);
        let blooming = dice.roll() < kind.bloom.1;
        let (part, tint) = if blooming {
            (5.0, kind.bloom.0)
        } else {
            (3.0, kind.foliage)
        };
        full.tint = tint;
        let out = (at - heart).normalize_or(heading);
        let length = habit.spray * dice.between(0.8, 1.2);
        let down = Vec3::NEG_Y * kind.hang;
        let lying =
            (out * Vec3::new(1.0, 0.25, 1.0) * (1.0 - kind.hang) + down).normalize_or(Vec3::X);
        let side = lying
            .cross(Vec3::Y)
            .normalize_or(out.cross(Vec3::Y).normalize_or(Vec3::Z));
        let tilt = Quat::from_axis_angle(lying, dice.between(-0.35, 0.35));
        let longer = 1.0 + 0.8 * kind.hang;
        full.card(
            at - lying * length * 0.3,
            lying * length * longer,
            tilt * side * length,
            kind.leaf,
            part,
            dice,
        );
        let rising = (out + Vec3::Y * dice.between(0.5, 1.1)).normalize();
        let second = (rising * (1.0 - kind.hang) + down).normalize_or(Vec3::Y);
        let flat = second.cross(dice.direction()).normalize_or(Vec3::X);
        full.card(
            at - second * length * 0.3,
            second * length * 0.9 * longer,
            flat * length * 0.9,
            kind.leaf,
            part,
            dice,
        );
    }
    // From further off: three large cards that show a whole crown each.
    simple.tint = kind.foliage;
    let wide = size.x.max(size.z) * 2.5;
    let foot = heart - Vec3::Y * size.y * (1.25 + 0.8 * kind.hang);
    let turn = dice.between(0.0, 3.0);
    for k in 0..2 {
        let across = Quat::from_rotation_y(turn + 1.57 * k as f32) * Vec3::X;
        simple.card(
            foot,
            Vec3::Y * size.y * (2.6 + 0.8 * kind.hang),
            across * wide,
            Picture::Crown,
            3.0,
            dice,
        );
    }
    simple.card(
        heart - Vec3::Z * wide * 0.5,
        Vec3::Z * wide,
        Vec3::X * wide,
        Picture::Crown,
        3.0,
        dice,
    );
    (full, simple)
}

/// A tree of one straight stem with whorls of boughs that are shorter
/// and rise more towards the top.
fn whorled(kind: &Kind, dice: &mut Dice) -> (Shape, Shape) {
    let mut full = Shape::tinted(kind.bark);
    let mut simple = Shape::tinted(kind.bark);
    let lean = Vec3::new(dice.between(-0.03, 0.03), 0.0, dice.between(-0.03, 0.03));
    let at = |h: f32| Vec3::Y * h + lean * h * h;
    let thick = 0.5 / kind.slender * dice.between(0.9, 1.1);
    let taper = |h: f32| thick * (1.03 - h).powf(0.8) * (1.0 + 0.8 * (-h / 0.03).exp());
    let stem: Vec<(Vec3, f32)> = (0..=6)
        .map(|k| {
            let h = k as f32 / 6.0 * 0.97;
            (at(h), taper(h))
        })
        .collect();
    full.limb(&stem, if kind.storey == Storey::Giant { 8 } else { 5 });
    simple.limb(&[stem[0], stem[2], stem[4]], 4);
    let (widest, deep, middle) = kind.crown;
    let bare_below = (middle - deep).max(0.1) * dice.between(0.85, 1.1);
    let whorls = if kind.storey == Storey::Giant { 13 } else { 11 };
    full.tint = kind.foliage;
    for w in 0..whorls {
        let t = w as f32 / (whorls - 1) as f32;
        let height = bare_below + (0.94 - bare_below) * t;
        // Widest a little above its lowest boughs, then narrowing.
        let reach = widest * (1.0 - t).powf(0.7) * (0.75 + 0.25 * (t * 6.0).min(1.0)) + 0.03;
        let boughs = if t > 0.7 { 4 } else { 5 };
        let turn = dice.between(0.0, std::f32::consts::TAU);
        for b in 0..boughs {
            let angle =
                turn + std::f32::consts::TAU * b as f32 / boughs as f32 + dice.between(-0.25, 0.25);
            let out = Vec3::new(angle.cos(), 0.0, angle.sin());
            // Low boughs hang, high ones rise.
            let droop = dice.between(0.15, 0.45) - 0.55 * t;
            let along = (out - Vec3::Y * droop).normalize() * reach * dice.between(0.85, 1.15);
            let across = out.cross(Vec3::Y) * reach * 0.62;
            let tilt = Quat::from_axis_angle(out, dice.between(-0.3, 0.3));
            full.card(
                at(height) + out * taper(height) * 0.5,
                along,
                tilt * across,
                kind.leaf,
                3.0,
                dice,
            );
        }
    }
    // The leading shoot, as two crossed cards.
    for k in 0..2 {
        let across = Quat::from_rotation_y(0.4 + 1.57 * k as f32) * Vec3::X * widest * 0.6;
        full.card(at(0.84), Vec3::Y * 0.17, across, kind.leaf, 3.0, dice);
    }
    simple.tint = kind.foliage;
    for k in 0..2 {
        let across = Quat::from_rotation_y(0.9 + 1.57 * k as f32) * Vec3::X * (widest * 2.3);
        simple.card(
            at(bare_below * 0.8),
            Vec3::Y * (1.0 - bare_below * 0.8),
            across,
            Picture::Spire,
            3.0,
            dice,
        );
    }
    (full, simple)
}

/// The fungal forest's cap: a stem that leans, and a dome with a rim.
fn cap(dice: &mut Dice) -> (Shape, Shape) {
    // Its stem takes the colour of its ground, which the table gives.
    let mut shape = Shape::tinted([-1.0; 3]);
    let lean = Vec3::new(dice.between(-0.12, 0.12), 0.0, dice.between(-0.12, 0.12));
    let neck = Vec3::new(0.0, 0.42, 0.0) + lean * 0.5;
    let head = Vec3::new(0.0, 0.78, 0.0) + lean;
    let thick = dice.between(0.045, 0.07);
    shape.stem(Vec3::ZERO, neck, (thick * 1.5, thick), 5, 0.0);
    shape.stem(neck, head, (thick, thick * 0.9), 5, 0.0);
    // The dome, as three rings and a crown.
    let wide = dice.between(0.36, 0.52);
    let part = 1.0 + dice.roll() * 0.99;
    let stem_ink = shape.tint;
    shape.tint = [1.0; 3];
    let sides = 7u16;
    let rings = [(wide, -0.05), (wide * 0.86, 0.07), (wide * 0.50, 0.17)];
    let mut last: Vec<u16> = Vec::new();
    let mut rim: Vec<u16> = Vec::new();
    let inside = head + Vec3::Y * 0.05;
    for (r, lift) in rings {
        let ring: Vec<u16> = (0..sides)
            .map(|k| {
                let angle = std::f32::consts::TAU * f32::from(k) / f32::from(sides);
                let wobble = dice.between(0.9, 1.1);
                let out = Vec3::new(angle.cos(), 0.0, angle.sin()) * r * wobble;
                shape.corner(head + out + Vec3::Y * lift, part)
            })
            .collect();
        for k in 0..sides as usize {
            let next = (k + 1) % sides as usize;
            if !last.is_empty() {
                shape.triangle(last[k], last[next], ring[next], inside);
                shape.triangle(last[k], ring[next], ring[k], inside);
            }
        }
        if rim.is_empty() {
            rim.clone_from(&ring);
        }
        last = ring;
    }
    let crown = shape.corner(head + Vec3::Y * 0.22, part);
    for k in 0..sides as usize {
        shape.triangle(last[k], last[(k + 1) % sides as usize], crown, inside);
    }
    // The underside, darker: it counts as wood.
    shape.tint = stem_ink;
    let under = shape.corner(head - Vec3::Y * 0.01, 0.0);
    for k in 0..sides as usize {
        shape.triangle(rim[k], rim[(k + 1) % sides as usize], under, inside);
    }
    // From further off: a stem and a pointed hat.
    let mut simple = Shape::tinted(stem_ink);
    simple.stem(Vec3::ZERO, head, (thick * 1.4, thick), 3, 0.0);
    simple.tint = [1.0; 3];
    simple.stem(
        head - Vec3::Y * 0.05,
        head + Vec3::Y * 0.22,
        (wide, 0.0),
        6,
        1.5,
    );
    (shape, simple)
}

/// Every shape there is: kind after kind, `VARIANTS` of each. The first
/// of a kind grew in the open, the others in a forest; giants and the
/// plants of the lower storey have one habit only.
pub fn variants() -> Vec<Variant> {
    let mut all = Vec::new();
    for (row, kind) in KINDS.iter().enumerate() {
        for variant in 0..VARIANTS {
            // Shapes belong to the program, not to one world.
            let mut dice = Dice(mix(0xf10a ^ (row as u64) << 8 ^ variant as u64));
            let open = variant == 0 && kind.storey == Storey::Canopy;
            let (mut full, mut simple) = match kind.build {
                Build::Cap => cap(&mut dice),
                Build::Whorled => whorled(kind, &mut dice),
                Build::Grown => {
                    // In the open a tree stays lower, so the same crown and
                    // trunk are more of its height; it is stouter, leans
                    // and bends more, and its crown starts lower.
                    let low = open_height(kind, open) / kind.tallest;
                    let (wide, deep, middle) = kind.crown;
                    let (wide, deep, middle) = if open {
                        (
                            (wide * 1.5 / low.sqrt()).min(0.52),
                            deep * 1.15,
                            middle - 0.08,
                        )
                    } else {
                        (wide, deep, middle)
                    };
                    let stems = usize::from(kind.stems);
                    let mut full = Shape::default();
                    let mut simple = Shape::default();
                    for stem in 0..stems {
                        // Several stems from one foot lean apart.
                        let apart = if stems > 1 { 0.28 } else { 0.0 };
                        let turn = if stems > 1 {
                            std::f32::consts::TAU * stem as f32 / stems as f32
                                + dice.between(-0.4, 0.4)
                        } else {
                            dice.between(0.0, std::f32::consts::TAU)
                        };
                        let reach = apart + dice.between(0.01, 0.07) * if open { 2.5 } else { 1.0 };
                        let grow = dice.between(0.9, 1.1);
                        let habit = Habit {
                            crown: (
                                Vec3::Y
                                    * middle
                                    * if stems > 1 {
                                        dice.between(0.8, 1.0)
                                    } else {
                                        1.0
                                    },
                                Vec3::new(wide * grow, deep, wide * dice.between(0.8, 1.0))
                                    / (stems as f32).sqrt(),
                            ),
                            lean: Vec3::new(turn.cos(), 0.0, turn.sin()) * reach,
                            bend: kind.bend * if open { 1.5 } else { 1.0 },
                            stout: 0.5 / kind.slender / low.sqrt() / (stems as f32).sqrt(),
                            spray: kind.spray / (kind.tallest * 0.8 * low),
                            twigs: if kind.bare {
                                0.25
                            } else {
                                0.29 * (stems as f32).sqrt()
                            },
                            points: (290.0 * (wide / 0.2).clamp(0.8, 1.1)) as usize / stems,
                        };
                        let (a, b) = grown(kind, &habit, &mut dice);
                        full.add(&a);
                        if stem < 2 {
                            simple.add(&b);
                        }
                    }
                    (full, simple)
                }
            };
            full.stand_one_unit_tall();
            simple.stand_one_unit_tall();
            all.push(Variant { full, simple });
        }
    }
    all
}

/// Metres: as tall as a kind grows on the best ground, in the open or in a
/// forest. A tree in the open does not have to race for the light.
fn open_height(kind: &Kind, open: bool) -> f32 {
    kind.tallest * if open { 0.6 } else { 1.0 }
}

/// Pixels along one side of the leaf texture, which holds sixteen pictures.
pub const LEAF_TEXTURE: u32 = 256;

/// The leaf texture, drawn by rule: its full size and three smaller ones
/// for far away, each as rows of pixels with red, green, blue (how light
/// that spot of a leaf is) and how solid it is.
pub fn leaf_texture() -> Vec<Vec<u8>> {
    const N: usize = LEAF_TEXTURE as usize;
    const T: usize = N / 4;
    let mut shade = vec![0.0f32; N * N];
    let mut solid = vec![0.0f32; N * N];
    // One leaf: a pointed oval from `foot` towards `tip`, with a dark rib.
    let mut leaf = |picture: Picture, foot: (f32, f32), tip: (f32, f32), wide: f32, light: f32| {
        let tile = (picture as usize % 4, picture as usize / 4);
        let (dx, dy) = (tip.0 - foot.0, tip.1 - foot.1);
        let long = (dx * dx + dy * dy).sqrt().max(1.0e-3);
        for y in 0..T {
            for x in 0..T {
                let (px, py) = (
                    (x as f32 + 0.5) / T as f32 - foot.0,
                    (y as f32 + 0.5) / T as f32 - foot.1,
                );
                let along = (px * dx + py * dy) / (long * long);
                let off = (px * dy - py * dx).abs() / long;
                if !(0.0..=1.0).contains(&along)
                    || off
                        > wide
                            * (4.0 * along * (1.0 - along)).sqrt().min(1.0)
                            * (1.25 - 0.5 * along)
                {
                    continue;
                }
                // The picture's top row is the far end of the card.
                let at = (tile.1 * T + (T - 1 - y)) * N + tile.0 * T + x;
                solid[at] = 1.0;
                shade[at] = light * (0.72 + 0.28 * along) * if off < 0.012 { 0.72 } else { 1.0 };
            }
        }
    };
    let mut dice = Dice(0x1eaf);
    let tau = std::f32::consts::TAU;
    // Small broad leaves: side shoots up a twig, each with a few leaves.
    for k in 0..10 {
        let h = 0.05 + 0.088 * k as f32;
        for side in [-1.0f32, 1.0] {
            let lift = dice.between(0.07, 0.14);
            let out = side * dice.between(0.24, 0.40) * (1.0 - 0.5 * (k as f32 / 9.0));
            let (foot, tip) = ((0.5, h), (0.5 + out, h + lift));
            for n in 1..=3 {
                let f = n as f32 / 3.0 * 0.8;
                let at = (foot.0 + (tip.0 - foot.0) * f, foot.1 + (tip.1 - foot.1) * f);
                let turn = dice.between(0.2, 1.1);
                let to = (at.0 + side * 0.11 * turn.sin(), at.1 + 0.11 * turn.cos());
                leaf(Picture::Broad, at, to, 0.045, dice.between(0.74, 1.0));
            }
            leaf(Picture::Broad, foot, tip, 0.01, 0.5);
        }
    }
    leaf(Picture::Broad, (0.5, 0.0), (0.5, 0.95), 0.012, 0.45);
    // A needled bough: blades off a stem, closer and shorter towards the tip.
    for k in 0..15 {
        let h = 0.03 + 0.062 * k as f32;
        for side in [-1.0f32, 1.0] {
            let out = side * (0.40 * (1.0 - h * 0.85) + 0.03) * dice.between(0.8, 1.05);
            leaf(
                Picture::Needle,
                (0.5, h),
                (0.5 + out, h + 0.10 + 0.06 * dice.roll()),
                0.036,
                dice.between(0.7, 1.0),
            );
        }
    }
    leaf(Picture::Needle, (0.5, 0.0), (0.5, 0.99), 0.022, 0.6);
    // A whole crown: many leaves in a rough oval, thinner at the rim.
    for _ in 0..150 {
        let (a, r) = (dice.between(0.0, tau), dice.roll().sqrt());
        let (cx, cy) = (0.5 + 0.44 * r * a.cos(), 0.55 + 0.40 * r * a.sin());
        if cy < 0.10 + 0.5 * (cx - 0.5).abs() {
            continue;
        }
        let turn = dice.between(0.0, tau);
        let light = (0.62 + 0.5 * cy).min(1.0) * dice.between(0.85, 1.0);
        leaf(
            Picture::Crown,
            (cx, cy),
            (cx + 0.085 * turn.cos(), cy + 0.085 * turn.sin()),
            0.05,
            light,
        );
    }
    // A whole conifer: tiers of hanging boughs, narrowing to the top.
    for tier in 0..11 {
        let h = 0.04 + 0.085 * tier as f32;
        let reach = 0.44 * (1.0 - h * 0.95) + 0.02;
        for side in [-1.0f32, 1.0] {
            for part in 0..3 {
                let f = (part as f32 + 1.0) / 3.0;
                let light = dice.between(0.65, 1.0) * (0.7 + 0.3 * h);
                leaf(
                    Picture::Spire,
                    (0.5, h + 0.05),
                    (0.5 + side * reach * f, h - 0.03 + 0.03 * dice.roll()),
                    0.05,
                    light,
                );
            }
        }
    }
    leaf(Picture::Spire, (0.5, 0.0), (0.5, 0.99), 0.03, 0.55);
    // Paired leaflets: three stalks fanning from the foot, pairs along each.
    for stalk in [-0.55f32, 0.0, 0.55] {
        let tip = (0.5 + 0.62 * stalk.sin(), 0.92 * stalk.cos());
        leaf(Picture::Pinnate, (0.5, 0.02), tip, 0.008, 0.5);
        for k in 1..=6 {
            let f = k as f32 / 6.5;
            let at = (0.5 + (tip.0 - 0.5) * f, 0.02 + (tip.1 - 0.02) * f);
            for side in [-1.0f32, 1.0] {
                let turn = stalk + side * 1.0;
                let to = (at.0 + 0.15 * turn.sin(), at.1 + 0.15 * turn.cos());
                leaf(Picture::Pinnate, at, to, 0.032, dice.between(0.75, 1.0));
            }
        }
    }
    // Hanging blades: long narrow leaves that point along the twig.
    for k in 0..13 {
        let h = 0.03 + 0.07 * k as f32;
        for side in [-1.0f32, 1.0] {
            let to = (
                0.5 + side * dice.between(0.10, 0.22),
                h + dice.between(0.18, 0.26),
            );
            leaf(
                Picture::Hanging,
                (0.5, h),
                to,
                0.022,
                dice.between(0.75, 1.0),
            );
        }
    }
    leaf(Picture::Hanging, (0.5, 0.0), (0.5, 0.98), 0.008, 0.5);
    // Tufts: bursts of long needles at the ends of short shoots.
    for (cx, cy) in [
        (0.5, 0.74),
        (0.24, 0.56),
        (0.76, 0.56),
        (0.36, 0.28),
        (0.64, 0.28),
    ] {
        leaf(Picture::Tuft, (0.5, 0.0), (cx, cy), 0.012, 0.5);
        for n in 0..16 {
            let turn = tau * n as f32 / 16.0 + dice.between(-0.15, 0.15);
            let long = dice.between(0.16, 0.24);
            leaf(
                Picture::Tuft,
                (cx, cy),
                (cx + long * turn.sin(), cy + long * turn.cos()),
                0.012,
                dice.between(0.7, 1.0),
            );
        }
    }
    // A few large leaves.
    for (h, side) in [
        (0.10, -1.0f32),
        (0.22, 1.0),
        (0.40, -1.0),
        (0.52, 1.0),
        (0.66, 0.0),
    ] {
        let to = (0.5 + side * 0.36, h + 0.30);
        leaf(Picture::Large, (0.5, h), to, 0.16, dice.between(0.8, 1.0));
    }
    leaf(Picture::Large, (0.5, 0.0), (0.5, 0.7), 0.012, 0.45);
    // Thick leaves in rosettes.
    for (cx, cy) in [(0.5, 0.70), (0.25, 0.38), (0.75, 0.42)] {
        leaf(Picture::Thick, (0.5, 0.0), (cx, cy), 0.014, 0.5);
        for n in 0..7 {
            let turn = tau * n as f32 / 7.0 + dice.between(-0.2, 0.2);
            leaf(
                Picture::Thick,
                (cx, cy),
                (cx + 0.21 * turn.sin(), cy + 0.21 * turn.cos()),
                0.085,
                dice.between(0.78, 1.0),
            );
        }
    }
    // Feathers: stalks with rows of tiny leaflets, fanning from the foot.
    for stalk in [-0.9f32, -0.45, 0.0, 0.45, 0.9] {
        let tip = (0.5 + 0.60 * stalk.sin(), 0.04 + 0.90 * stalk.cos());
        leaf(Picture::Feather, (0.5, 0.02), tip, 0.006, 0.5);
        for k in 1..=13 {
            let f = k as f32 / 13.5;
            let at = (0.5 + (tip.0 - 0.5) * f, 0.02 + (tip.1 - 0.02) * f);
            for side in [-1.0f32, 1.0] {
                let turn = stalk + side * 1.15;
                let long = 0.085 * (1.0 - 0.5 * f);
                leaf(
                    Picture::Feather,
                    at,
                    (at.0 + long * turn.sin(), at.1 + long * turn.cos()),
                    0.016,
                    dice.between(0.75, 1.0),
                );
            }
        }
    }

    // Smaller copies for far away. A leaf that is half there still counts,
    // or crowns would thin out with distance.
    let mut sizes = Vec::new();
    let (mut size, mut shade, mut solid) = (N, shade, solid);
    for _ in 0..4 {
        let mut bytes = Vec::with_capacity(size * size * 4);
        for k in 0..size * size {
            let light = (shade[k] / solid[k].max(1.0e-3)).clamp(0.0, 1.0);
            let level = (light * 255.0) as u8;
            bytes.extend([level, level, level, (solid[k].min(1.0) * 255.0) as u8]);
        }
        sizes.push(bytes);
        let half = size / 2;
        let mut next = (vec![0.0f32; half * half], vec![0.0f32; half * half]);
        for y in 0..half {
            for x in 0..half {
                let four =
                    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| (2 * y + j) * size + 2 * x + i);
                next.0[y * half + x] = four.iter().map(|k| shade[*k]).sum::<f32>() / 4.0 * 1.35;
                next.1[y * half + x] = four.iter().map(|k| solid[*k]).sum::<f32>() / 4.0 * 1.35;
            }
        }
        (size, shade, solid) = (half, next.0, next.1);
    }
    sizes
}

// ------------------------------------------------------------- placement

/// Metres between candidates, about.
const CELL: f64 = 2.5;
/// A patch carries plants if it is at most so many cells wide.
const WIDEST: u32 = 64;
/// Up to this width in cells, plants are drawn in full.
pub const FULL_WITHIN: u32 = 32;

/// The candidates of one storey: how many cells of the planet's faces one
/// of them has to itself, and within how many of its own cells the
/// stronger wins.
struct Lattice {
    cell: i64,
    spacing: f32,
    salt: u64,
}

/// Giants: a candidate to about 10 m, at least 13 m apart.
const GIANTS: Lattice = Lattice {
    cell: 4,
    spacing: 1.4,
    salt: 0x61a7,
};
/// The canopy: at least 3.8 m apart, about 137 trees to the hectare. Old
/// forests hold a few hundred stems to the hectare, of which only tens are
/// large; this leaves room for all else that grows in a forest.
const CANOPY: Lattice = Lattice {
    cell: 1,
    spacing: 1.6,
    salt: 0,
};
/// Under the trees: small trees and shrubs, sparser.
const UNDER: Lattice = Lattice {
    cell: 1,
    spacing: 2.2,
    salt: 0x0de5,
};
/// Metres that the trees of the canopy keep clear of a giant's middle.
const ROOM_FOR_A_GIANT: f32 = 6.5;

/// The level at which a face's patches are one cell wide.
fn cell_level(radius: f64) -> u8 {
    (std::f64::consts::FRAC_PI_2 * radius / CELL).log2().ceil() as u8
}

/// How many cells wide a patch is, if it carries plants.
pub fn cells_across(radius: f64, id: PatchId) -> Option<u32> {
    let level = cell_level(radius);
    let wide = 1u32.checked_shl(u32::from(level.checked_sub(id.level)?))?;
    (wide <= WIDEST).then_some(wide)
}

/// Metres across the widest patch that carries plants.
pub fn widest_patch(radius: f64) -> f64 {
    let cell = std::f64::consts::FRAC_PI_2 * radius / (1u64 << cell_level(radius)) as f64;
    cell * f64::from(WIDEST)
}

/// What a cell's candidate is like. All of it follows from the cell.
struct Candidate {
    /// Where in its cell, from 0 to 1 each way.
    at: (f32, f32),
    strength: u32,
    /// Numbers from 0 to 1 for what else is decided by chance.
    lots: [f32; 4],
}

fn candidate(seed: u64, face: u64, x: i64, y: i64) -> Candidate {
    let h = mix(seed
        ^ face.wrapping_mul(0xa24b_aed4_963e_e407)
        ^ mix(x as u64)
        ^ mix(y as u64).rotate_left(21));
    let part = |n: u32| ((mix(h ^ u64::from(n)) >> 40) as f32) / (1u64 << 24) as f32;
    Candidate {
        at: (0.15 + 0.7 * part(1), 0.15 + 0.7 * part(2)),
        strength: (h >> 32) as u32,
        lots: [part(3), part(4), part(5), part(6)],
    }
}

/// The candidates of a lattice that keep their place, on a patch and a
/// margin of so many of the lattice's cells around it: where each stands,
/// in the patch's own cells from its corner, and what it is like.
fn kept(
    lattice: &Lattice,
    seed: u64,
    id: PatchId,
    wide: i64,
    margin: i64,
) -> Vec<((f32, f32), Candidate)> {
    let seed = seed ^ lattice.salt;
    let face = id.face as u64;
    let step = lattice.cell;
    // The lattice's cells that touch the patch, and the margin.
    let (x0, y0) = (i64::from(id.x) * wide, i64::from(id.y) * wide);
    let first = |c: i64| c.div_euclid(step) - margin;
    let last = |c: i64| (c + wide - 1).div_euclid(step) + margin;
    let reach = lattice.spacing.ceil() as i64;
    let mut out = Vec::new();
    for j in first(y0)..=last(y0) {
        for i in first(x0)..=last(x0) {
            let own = candidate(seed, face, i, j);
            let (px, py) = (i as f32 + own.at.0, j as f32 + own.at.1);
            let mut keeps = true;
            'near: for dj in -reach..=reach {
                for di in -reach..=reach {
                    if (di, dj) == (0, 0) {
                        continue;
                    }
                    let other = candidate(seed, face, i + di, j + dj);
                    let (ox, oy) = ((i + di) as f32 + other.at.0, (j + dj) as f32 + other.at.1);
                    let apart = ((ox - px) * (ox - px) + (oy - py) * (oy - py)).sqrt();
                    if apart < lattice.spacing && other.strength > own.strength {
                        keeps = false;
                        break 'near;
                    }
                }
            }
            if keeps {
                // In the patch's own cells, counted from its corner.
                let place = (px * step as f32 - x0 as f32, py * step as f32 - y0 as f32);
                out.push((place, own));
            }
        }
    }
    out
}

/// The plants that stand on a patch, given its ground. `points` are the
/// patch's rows of `PATCH_CELLS + 1` points.
pub fn stand(
    seed: u64,
    radius: f64,
    id: PatchId,
    center: DVec3,
    points: &[SurfacePoint],
) -> Vec<Plant> {
    let Some(wide) = cells_across(radius, id) else {
        return Vec::new();
    };
    let seed = derive(seed, Subsystem::Flora, 0);
    let (wide, n) = (i64::from(wide), PATCH_CELLS as usize);
    let cell = (std::f64::consts::FRAC_PI_2 * radius / (1u64 << cell_level(radius)) as f64) as f32;
    let rows: Vec<usize> = (0..LAYERS.len())
        .filter(|r| LAYERS[*r].stand != Stand::Nothing)
        .collect();

    // What stands at a place of the patch, if a candidate of a storey has
    // kept it. Places beyond the patch's edge are judged by the ground at
    // the edge.
    let judge = |place: (f32, f32), own: &Candidate, storey: Storey| -> Option<Plant> {
        let (gx, gy) = (
            (place.0 / wide as f32 * n as f32).clamp(0.0, n as f32),
            (place.1 / wide as f32 * n as f32).clamp(0.0, n as f32),
        );
        let (cx, cy) = ((gx as usize).min(n - 1), (gy as usize).min(n - 1));
        let (fx, fy) = (gx - cx as f32, gy - cy as f32);
        let corner = |a: usize, b: usize| &points[(cy + b) * (n + 1) + cx + a];
        let blend = |of: &dyn Fn(&SurfacePoint) -> f32| {
            let low = of(corner(0, 0)) * (1.0 - fx) + of(corner(1, 0)) * fx;
            let high = of(corner(0, 1)) * (1.0 - fx) + of(corner(1, 1)) * fx;
            low * (1.0 - fy) + high * fy
        };
        let height = blend(&|p| p.height);
        let offset = Vec3::new(
            blend(&|p| p.offset[0]),
            blend(&|p| p.offset[1]),
            blend(&|p| p.offset[2]),
        );
        let facing = Vec3::new(
            blend(&|p| p.normal[0]),
            blend(&|p| p.normal[1]),
            blend(&|p| p.normal[2]),
        );
        let up = (center + offset.as_dvec3()).normalize().as_vec3();
        let slope = 1.0 - facing.normalize_or(up).dot(up).clamp(0.0, 1.0);
        let steep = ((slope - 0.05) / 0.15).clamp(0.0, 1.0);
        let climate = crate::biome::Climate {
            warmth: blend(&|p| p.climate[0]) - height.max(0.0) * 0.0065,
            rain: blend(&|p| p.climate[1]),
            strange: blend(&|p| p.climate[2]),
            crystal: blend(&|p| p.climate[3]),
            pocket: blend(&|p| p.climate[4]),
            kind: blend(&|p| p.climate[5]),
        };
        let amounts = ground::amounts(climate, height, steep);
        // Where on the planet, repeating as the drawing code's patterns do.
        let spot = (center + offset.as_dvec3())
            .rem_euclid(DVec3::splat(1024.0))
            .as_vec3();
        let bands = ground::bands(&amounts);
        let lie = ground::lie_of_the_land(spot);
        // Which cover's plant this is, if any: each takes its share of the lot.
        let mut lot = own.lots[0];
        for &row in &rows {
            let layer = &LAYERS[row];
            let mut cover = match layer.spread {
                Spread::Single => amounts[row],
                Spread::Patches => {
                    let (start, width) = bands[row];
                    if lie >= start && lie <= start + width {
                        layer.fill
                    } else {
                        0.0
                    }
                }
            };
            // Dry-land trees do not stand in the tide; the lower storey
            // and giants need a forest about them.
            if layer.stand != Stand::Shore && height < 1.0 {
                cover = 0.0;
            }
            if storey != Storey::Canopy {
                cover *= ((amounts[row] - 0.35) / 0.3).clamp(0.0, 1.0);
            }
            // Which kinds fit here, and how well. Each has stretches of a
            // few hundred metres where it leads and others where it is scarce.
            let fits: Vec<f32> = KINDS
                .iter()
                .enumerate()
                .map(|(k, kind)| {
                    if kind.on != layer.stand || kind.storey != storey {
                        return 0.0;
                    }
                    let grove = ground::grove(spot, k as f32);
                    kind.common
                        * share(kind.warmth, climate.warmth)
                        * share(kind.rain, climate.rain)
                        * share(kind.lie, lie)
                        * (0.25 + 1.5 * grove * grove)
                })
                .collect();
            // Dead trees stand only where living ones do.
            let best = fits
                .iter()
                .zip(KINDS)
                .filter(|(_, kind)| !kind.bare)
                .map(|(f, _)| *f)
                .fold(0.0, f32::max);
            let total: f32 = fits.iter().sum();
            // Where nothing fits well, fewer stand; giants only where
            // their place is right.
            let fit = if storey == Storey::Giant {
                best.min(1.0)
            } else {
                (best * 4.0).min(1.0)
            };
            let stands = cover * fit;
            if lot >= stands || total <= 0.0 {
                lot -= stands.min(lot);
                continue;
            }
            let mut pick = own.lots[1] * total;
            let which = fits.iter().position(|f| {
                pick -= f;
                pick < 0.0
            })?;
            let kind = &KINDS[which];
            // How it grew: in the open where its cover is thin, in a forest
            // where it is thick.
            let open = amounts[row] < 0.55 && kind.storey == Storey::Canopy;
            let any = own.strength as usize >> 3;
            let variant = if open { 0 } else { 1 + any % (VARIANTS - 1) };
            // No tree grows taller than its kind can, and that only where
            // it is warm and wet enough. Most are not full-grown.
            let site = (0.6 + 0.4 * ((climate.rain - 0.4) / 0.5).clamp(0.0, 1.0))
                * ((climate.warmth + 6.0) / 16.0).clamp(0.5, 1.0);
            let grew = 0.55 + 0.45 * own.lots[2];
            let tall = match kind.build {
                Build::Cap => 3.0 + 6.0 * own.lots[2] * own.lots[2],
                _ => open_height(kind, open) * site * grew,
            };
            return Some(Plant {
                offset: offset.to_array(),
                height: tall,
                turn: own.lots[3] * std::f32::consts::TAU,
                shape: (which * VARIANTS + variant) as u16,
                row: row as u8,
                warmth: climate.warmth,
                rain: climate.rain,
                tint: own.lots[1],
            });
        }
        None
    };

    let inside = |place: (f32, f32)| {
        place.0 >= 0.0 && place.0 < wide as f32 && place.1 >= 0.0 && place.1 < wide as f32
    };
    let mut plants = Vec::new();
    // Giants first, and those just beyond the patch's edge too: the trees
    // of the canopy make room for them.
    let mut giants: Vec<(f32, f32)> = Vec::new();
    for (place, own) in kept(&GIANTS, seed, id, wide, 1) {
        if let Some(plant) = judge(place, &own, Storey::Giant) {
            giants.push(place);
            if inside(place) {
                plants.push(plant);
            }
        }
    }
    let clear = |place: (f32, f32), room: f32| {
        giants.iter().all(|g| {
            let (dx, dy) = ((g.0 - place.0) * cell, (g.1 - place.1) * cell);
            (dx * dx + dy * dy).sqrt() > room
        })
    };
    // Then the canopy.
    let mut trunks: Vec<(f32, f32)> = Vec::new();
    for (place, own) in kept(&CANOPY, seed, id, wide, 0) {
        if !inside(place) || !clear(place, ROOM_FOR_A_GIANT) {
            continue;
        }
        if let Some(plant) = judge(place, &own, Storey::Canopy) {
            trunks.push(place);
            plants.push(plant);
        }
    }
    // Then what lives under it, clear of every trunk.
    for (place, own) in kept(&UNDER, seed, id, wide, 0) {
        let free = trunks.iter().all(|t| {
            let (dx, dy) = ((t.0 - place.0) * cell, (t.1 - place.1) * cell);
            (dx * dx + dy * dy).sqrt() > 1.5
        });
        if !inside(place) || !free || !clear(place, 4.0) {
            continue;
        }
        if let Some(plant) = judge(place, &own, Storey::Under) {
            plants.push(plant);
        }
    }
    plants.sort_by_key(|p| p.shape);
    plants
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch::PatchData;
    use crate::terrain::Planet;

    #[test]
    fn every_kind_is_grown_whole_and_within_budget() {
        let all = variants();
        assert_eq!(all.len(), KINDS.len() * VARIANTS);
        for (k, v) in all.iter().enumerate() {
            let kind = &KINDS[k / VARIANTS];
            let (full, simple) = (v.full.triangles.len() / 3, v.simple.triangles.len() / 3);
            println!(
                "{} {}: {full} triangles in full, {simple} simplified",
                kind.name,
                k % VARIANTS
            );
            assert!(
                full <= 760 && simple <= 60 && simple < full,
                "{}",
                kind.name
            );
            for shape in [&v.full, &v.simple] {
                let top = shape.corners.iter().map(|c| c.at[1]).fold(0.0, f32::max);
                let low = shape.corners.iter().map(|c| c.at[1]).fold(1.0, f32::min);
                // One unit tall, standing on the ground, with wood.
                assert!(
                    (top - 1.0).abs() < 1.0e-3 && low > -0.25 && low < 0.02,
                    "{}: {low} {top}",
                    kind.name
                );
                assert!(shape.corners.iter().any(|c| c.part == 0.0));
                assert!(
                    shape
                        .triangles
                        .iter()
                        .all(|i| (*i as usize) < shape.corners.len())
                );
            }
            // All have foliage but the dead tree.
            let leafy = v.full.corners.iter().any(|c| c.part >= 1.0);
            assert_eq!(leafy, !kind.bare, "{}", kind.name);
        }
        // The same every time.
        let again = variants();
        assert_eq!(all[3].full.triangles, again[3].full.triangles);
    }

    #[test]
    fn branches_share_the_space_out() {
        let mut dice = Dice(7);
        let habit = Habit {
            crown: (Vec3::Y * 0.75, Vec3::new(0.4, 0.2, 0.4)),
            lean: Vec3::new(0.1, 0.0, 0.0),
            bend: 0.08,
            stout: 0.011,
            spray: 0.1,
            twigs: 0.29,
            points: 300,
        };
        let joints = colonise(&habit, &mut dice);
        let tips = joints.iter().filter(|j| j.children == 0).count();
        println!(
            "{} joints, {tips} tips, trunk {:.3} thick at the foot",
            joints.len(),
            joints[0].thick
        );
        assert!(joints.len() > 120 && tips > 25);
        for (k, j) in joints.iter().enumerate().skip(1) {
            // One tree: every joint hangs on an earlier one, a step away.
            assert!(j.parent < k);
            let step = j.at.distance(joints[j.parent].at);
            assert!(step > 0.008 && step < 0.05, "{step}");
            // Thinner than what bears it, or as thick.
            assert!(j.thick <= joints[j.parent].thick + 1.0e-6);
        }
        // The crown is filled on all sides of its middle.
        let middle = habit.crown.0 + habit.lean;
        for side in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            assert!(
                joints.iter().any(|j| (j.at - middle).dot(side) > 0.2),
                "{side}"
            );
        }
    }

    #[test]
    fn the_leaf_texture_has_its_pictures() {
        let sizes = leaf_texture();
        assert_eq!(sizes.len(), 4);
        let n = LEAF_TEXTURE as usize;
        assert_eq!(sizes[0].len(), n * n * 4);
        for picture in 0..10 {
            let (tx, ty) = (picture % 4, picture / 4);
            let mut solid = 0;
            for y in 0..n / 4 {
                for x in 0..n / 4 {
                    if sizes[0][((ty * n / 4 + y) * n + tx * n / 4 + x) * 4 + 3] > 127 {
                        solid += 1;
                    }
                }
            }
            let share = solid as f32 / (n * n / 16) as f32;
            println!("picture {picture}: {:.0}% leaf", share * 100.0);
            // Leaves with sky between them: neither empty nor a solid block.
            assert!(share > 0.10 && share < 0.75, "{picture}: {share}");
        }
    }

    #[test]
    fn every_kind_has_a_place_and_every_forest_has_kinds() {
        // Over all warmth and rain where trees grow, and all lies of the land.
        let mut found = vec![false; KINDS.len()];
        for warmth in -8..=30 {
            for rain in 4..=10 {
                let (w, r) = (warmth as f32, rain as f32 / 10.0);
                let mut canopy = 0.0f32;
                for (k, kind) in KINDS.iter().enumerate() {
                    for lie in [0.1, 0.5, 0.9] {
                        let fit =
                            share(kind.warmth, w) * share(kind.rain, r) * share(kind.lie, lie);
                        if fit > 0.5 {
                            found[k] = true;
                        }
                        if kind.storey == Storey::Canopy
                            && kind.on == Stand::Trees
                            && !kind.bare
                            && lie == 0.5
                        {
                            canopy = canopy.max(fit);
                        }
                    }
                }
                assert!(
                    canopy > 0.3,
                    "no tree for {w} degrees and rain {r}: {canopy}"
                );
            }
        }
        for (k, kind) in KINDS.iter().enumerate() {
            assert!(found[k], "{} grows nowhere", kind.name);
        }
    }

    fn forest(d: DVec3) -> (Planet, DVec3) {
        static EARTH: std::sync::OnceLock<Planet> = std::sync::OnceLock::new();
        let planet = EARTH
            .get_or_init(|| Planet::new(1, 6_371_000.0, 0.0, 9.81))
            .clone();
        (planet, d.normalize())
    }

    #[test]
    fn plants_keep_their_distance_and_patches_agree() {
        let (planet, d) = forest(DVec3::new(-0.55248, 0.60486, -0.57350));
        let level = cell_level(planet.radius) - 5;
        let id = PatchId::containing(d, level);
        let began = std::time::Instant::now();
        let patch = PatchData::generate(&planet, id);
        let whole = began.elapsed().as_secs_f64() * 1000.0;
        let began = std::time::Instant::now();
        let again = stand(planet.seed, planet.radius, id, patch.center, &patch.points);
        let plants = began.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(again, patch.plants);
        println!("making the patch took {whole:.1} ms, of which its plants {plants:.2} ms");
        let mut kinds = std::collections::BTreeMap::new();
        for p in &patch.plants {
            *kinds.entry(p.kind().name).or_insert(0) += 1;
        }
        println!(
            "{} plants on a patch 32 cells wide: {kinds:?}",
            patch.plants.len()
        );
        assert!(patch.plants.len() > 20, "{}", patch.plants.len());
        let place = |p: &PatchData, plant: &Plant| p.center + Vec3::from(plant.offset).as_dvec3();
        let mut nearest = f64::MAX;
        for a in &patch.plants {
            for b in &patch.plants {
                if a != b {
                    nearest = nearest.min(place(&patch, a).distance(place(&patch, b)));
                }
            }
        }
        println!("the two closest stand {nearest:.2} m apart");
        assert!(nearest > 1.2, "{nearest}");

        // The four patches of the next finer level hold the same plants, at
        // the same places within a hand's breadth, except where the finer
        // ground decides otherwise at the edge of a cover.
        let finer: Vec<PatchData> = id
            .children()
            .into_iter()
            .map(|c| PatchData::generate(&planet, c))
            .collect();
        let mut found = 0;
        for a in &patch.plants {
            let at = place(&patch, a);
            if finer.iter().any(|f| {
                f.plants
                    .iter()
                    .any(|b| place(f, b).distance(at) < 0.5 && b.shape == a.shape)
            }) {
                found += 1;
            }
        }
        let children: usize = finer.iter().map(|f| f.plants.len()).sum();
        println!(
            "{found} of {} found again among the {children} plants of the four finer patches",
            patch.plants.len()
        );
        assert!(found * 10 >= patch.plants.len() * 9);
        assert!(children.abs_diff(patch.plants.len()) * 10 <= patch.plants.len());
    }

    #[test]
    fn mangroves_stand_in_the_tide_and_nothing_on_the_sea_floor() {
        let (planet, d) = forest(DVec3::new(0.13905, 0.23337, 0.96240));
        let level = cell_level(planet.radius) - 6;
        let near = PatchId::containing(d, level);
        let mut patches = vec![near];
        patches.extend(crate::cube::Edge::ALL.map(|e| near.neighbour(e)));
        let (mut mangroves, mut others) = (0, 0);
        for id in patches {
            let patch = PatchData::generate(&planet, id);
            for plant in &patch.plants {
                let up = (patch.center + Vec3::from(plant.offset).as_dvec3()).normalize();
                let height = planet.height(up, 2.0).value;
                assert!(
                    height > -1.3,
                    "{} stands {height:.1} m under water",
                    plant.kind().name
                );
                if plant.kind().on == Stand::Shore {
                    assert!(height < 2.8, "a mangrove at {height:.1} m");
                    mangroves += 1;
                } else {
                    others += 1;
                }
            }
        }
        println!(
            "{mangroves} mangroves between 1.3 m under and 2.8 m over the sea, {others} other plants"
        );
        assert!(mangroves > 20);
    }

    #[test]
    fn coarse_ground_carries_no_plants() {
        let (planet, d) = forest(DVec3::new(0.40318, 0.86938, 0.28569));
        let level = cell_level(planet.radius) - 8;
        assert!(
            PatchData::generate(&planet, PatchId::containing(d, level))
                .plants
                .is_empty()
        );
    }
}
