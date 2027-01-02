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

use crate::bark::{Bark, Skin};
use crate::cube::PatchId;
use crate::ground::{self, LAYERS, Pattern, Spread};
use crate::patch::{PATCH_CELLS, SurfacePoint};
use crate::seed::{Subsystem, derive, mix};
use glam::{DVec3, Quat, Vec3};

mod dead;
pub(crate) mod homes;

/// What stands on a row of the ground table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    Nothing,
    /// The trees of dry land, by kind.
    Trees,
    /// Trees that stand in the tide.
    Shore,
    Caps,
    /// Not a cover of its own: what grows on open ground and beneath
    /// trees. On a row of the table it means that brush stands thick there.
    Floor,
    /// What grows in a marsh, in its pools and on their banks.
    Marsh,
    /// What lives on the sea floor. See `sea/dwellers.rs`.
    Sea,
    /// What hangs down cliffs. See `crags.rs`.
    Cliff,
    /// No plants: crystals, each sort on its own mineral ground.
    Gypsum,
    Quartz,
    Frost,
    Glade,
    Glass,
    /// No plant: loose stone, by its colour. Drawn as plants are, because
    /// moss and snow take to both. See `fresh.rs`.
    Stone,
    /// No plants: what dripping water leaves in caves, on the floor and at
    /// the roof; first of lime, then of ice. See `hollows.rs`.
    Drip,
    Hang,
    /// Where sour water eats the rock, and where slime covers it: what stands
    /// there. What hangs is of `Hang`. See `countries.rs`.
    Sour,
    Slime,
    /// Fungi of the dark, in caves.
    Deep,
    /// Neither plant nor fungus: what stood on land before there were trees.
    Before,
    /// Fungi on the trunks of living trees.
    Trunk,
    /// Fairy rings. See `fairy.rs`.
    Ring,
    /// What lives on the water under a desert. See `oases.rs`.
    Oasis,
    /// Dead wood: what has fallen and what is left standing. Laid by
    /// `deadwood.rs`, of the pieces in `flora/dead.rs`.
    Fallen,
    /// What beasts build. Laid by `homes.rs`, of the pieces in
    /// `flora/homes.rs`.
    Homes,
}

/// The storey a kind belongs to. The big decide for the small.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Storey {
    /// Trees so large that others make room for them.
    Giant,
    Canopy,
    /// Small trees and shrubs that live under the canopy.
    Under,
    /// Bushes, and what else stands as high as a person or lies as large.
    Brush,
    /// Grasses, ferns, flowers and creepers.
    Herb,
}

/// Where a kind has its feet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feet {
    /// On ground, never in a pool.
    Dry,
    /// Rooted, in a pool or out of it.
    Wading,
    /// Only on a pool.
    Afloat,
}

/// Which piece of dead wood a kind is, if it is one. See `flora/dead.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dead {
    No,
    /// A trunk that fell not long ago.
    Windfall,
    /// One that has lain for years, under moss.
    Mossed,
    /// One that is coming apart.
    Crumbling,
    /// One whose heart has rotted out.
    Hollow,
    /// A great old tree, gone over with its roots.
    Great,
    Branch,
    MossedBranch,
    /// The roots of one that went over, on their edge.
    RootPlate,
    /// A tall broken stem.
    Snag,
    Stump,
    MossedStump,
    /// A stump gone to a heap.
    Mound,
    /// A standing stem that is all shell, open down one side.
    HollowSnag,
    /// What a fire left: a black stem that stands, and one that fell.
    CharredSnag,
    CharredTrunk,
    /// A hollow in the foot of a living tree: its mouth, with the lip of bark
    /// that has grown round it.
    Niche,
}

/// Which work of a beast a kind is, if it is one. See `flora/homes.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    No,
    AntHill,
    /// Termites: a spire, a turret beside one, and a low dome.
    Spire,
    Turret,
    Dome,
    MoleHill,
    /// The open comb of wild bees, under a limb.
    Combs,
    /// A nest of reeds at the water; of sticks on a rock.
    ReedNest,
    StickNest,
    /// The hole in a trunk through which bees go in to their combs.
    BeeHole,
}

/// How a kind is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    /// Grown by competition for space: a trunk that forks into limbs.
    Grown,
    /// One straight stem with whorls of boughs.
    Whorled,
    Cap,
    /// Blades or leaves from one foot, with flowers above them if it has any.
    Tuft,
    /// Fronds that arch out of one heart, on the ground or on a stem.
    Rosette,
    /// A few stems and a dome of sprays.
    Bush,
    /// A blanket of leaves over the ground or over whatever it has buried.
    Mound,
    /// Leaves that lie on water, and a flower that stands out of it.
    Pad,
    /// A trunk that lies. Its measure is its length.
    Log,
    /// Canes from one foot, with leaves towards their tops: bamboo.
    Cane,
    /// Strands that hang from where it is rooted, down a wall. Its measure
    /// is its length.
    Drape,
    /// A block of rock, partly in the ground.
    Stone,
    /// Crystals from one foot, as many as it has stems. `slender`: how many
    /// times as high as wide each is; `bend`: how far the outer ones lean, in
    /// radians. Its crown is: how far apart their feet are, in its own
    /// heights; how flat each is, from 1 for six equal sides to a thin
    /// blade; and how sharply it runs out, from 0 for a crystal's blunt
    /// roof to 1 for a needle.
    Crystal,
    /// Stone that water has built up drop by drop, layer on layer. Its crown
    /// is: how thick its foot is, in its own heights; and 1 if it hangs.
    Drip,
    /// A palm: a bare stem and a head of long fronds, the outer ones
    /// hanging. Its crown is: how far they reach, in its own heights, and
    /// how much of it is stem.
    Palm,
    /// What is left standing of a dead tree: a broken stem, a stump, a shell.
    Stump,
    /// What a beast built: a hill, a mound, a comb, a nest.
    Home,
}

/// The form of a fungus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The one fungus the world has had from the start, of fixed shape.
    Plain,
    /// A cap on a stalk. Its crown is: half the cap's width in its own
    /// heights; how far the cap's middle stands over its rim, or below it
    /// for a funnel; and the share of its height that is stalk.
    Dome,
    /// Shelves on a trunk, as many as it has stems.
    Bracket,
    /// A ball on the ground, or a crust if it is flat.
    Ball,
    /// Fingers from one foot, as many as it has stems.
    Club,
    /// One trunk with a blunt top and no cap.
    Column,
    /// A bowl that rain empties.
    Cup,
    /// A ball in the middle of a star of rays.
    Star,
    /// A hollow ball of lattice.
    Cage,
    /// Arms that arch out of a short stalk, as many as it has stems.
    Arms,
    /// A cap on a stalk with a skirt of lace beneath it.
    Veil,
    /// Spines that hang, as icicles do.
    Spines,
    /// Soft lobes, as many as it has stems.
    Jelly,
}

/// The pictures in the leaf texture: sixteen places, four by four, all taken.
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
    /// Blades of grass from one foot.
    Blades = 10,
    /// One frond of a fern: a rib with leaflets, shorter towards the tip.
    Frond = 11,
    /// Flower heads on thin stalks.
    Bloom = 12,
    /// Flowers up a spike, as foxglove and lupin have.
    Spike = 13,
    /// Broad leaves that overlap, as ivy, kudzu and water lilies have.
    Vine = 14,
    /// A mass of very small leaves on fine twigs, as heather has.
    Twiggy = 15,
}

/// A range like the ground table's: rises from nothing at the first number
/// to all at the second, stays, and falls from the third to nothing at the
/// fourth.
type Span = [f32; 4];
const ANY: Span = [-999.0, -998.0, 998.0, 999.0];

pub(crate) fn share(span: Span, x: f32) -> f32 {
    let step = |a: f32, b: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    step(span[0], span[1]) * (1.0 - step(span[2], span[3]))
}

/// The roots of a kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roots {
    /// From 0, a plate just under the surface, to 1, a tap root.
    pub deep: f32,
    /// How far they run, in widths of the crown.
    pub wide: f32,
    /// How much of the plant is root, from 0 to 1. At 0 the grower makes none.
    pub share: f32,
    /// Moss grows on those that show.
    pub mossy: bool,
    /// Walls of root at the foot of the trunk, from 0 to 1.
    pub wall: f32,
    /// How far the trunk stands above the ground on its roots, from 0 to 1.
    pub stand: f32,
    /// Roots let down from the boughs, from 0 to 1.
    pub hang: f32,
}

impl Roots {
    pub const NONE: Self = Self {
        deep: 0.0,
        wide: 0.0,
        share: 0.0,
        mossy: false,
        wall: 0.0,
        stand: 0.0,
        hang: 0.0,
    };
}

/// What is odd about the trunk of a kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trunk {
    /// How much it swells, from 0: at 1 it is well over twice as thick
    /// there as a plain trunk.
    pub swell: f32,
    /// Where it swells most, in heights of the tree.
    pub at: f32,
    /// How thickly it is set with thorns, from 0 to 1.
    pub thorns: f32,
}

impl Trunk {
    pub const NONE: Self = Self {
        swell: 0.0,
        at: 0.15,
        thorns: 0.0,
    };

    /// How many times thicker the trunk is at this height for its swelling.
    /// `through` is how thick it is without, in heights of the tree: a
    /// trunk that is stout already has less room to swell.
    fn swollen(&self, high: f32, through: f32) -> f32 {
        let room = (0.13 / through - 1.0).clamp(0.0, 1.6);
        1.0 + room * self.swell * (-((high - self.at) / 0.16).powi(2)).exp()
    }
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
    /// How that bark is built: its pattern, how large and how deep.
    pub skin: Bark,
    /// Blossom: its colour, and the share of sprays in bloom.
    pub bloom: ([f32; 3], f32),
    /// Stems from one foot.
    pub stems: u8,
    /// Roots that arch out of the trunk above the ground.
    pub stilts: bool,
    /// A dead tree: branches without leaves.
    pub bare: bool,
    /// Dead wood: which piece.
    pub dead: Dead,
    /// The work of a beast: which.
    pub home: Home,
    /// How much tree cover it lives under, from 0 (open) to 1 (deep forest).
    pub shade: Span,
    /// How far it is drawn, as a share of the distance that trees are.
    pub reach: f32,
    /// The picture its flowers are drawn with.
    pub flower: Picture,
    pub feet: Feet,
    /// It also climbs the trunks of the trees where it lives.
    pub climbs: bool,
    /// How full its crown is, against a usual one.
    pub dense: f32,
    /// It grows as a sward and not as a tuft: its blades stand each on its
    /// own foot all over the ground that it has, and run into its
    /// neighbours' without a seam. (Meadow grass does; bunch grass does not.)
    pub sod: bool,
    /// A fungus: its form. Its cap has the colour `foliage`, taken as it
    /// is, and its stalk the colour `bark`.
    pub form: Form,
    /// A fungus of the world: the two parents it is crossed of, by name
    /// (`fruit::PARENTS`), and the colours it comes in (`fruit::HUES`).
    pub strain: (&'static str, &'static str),
    pub hues: [u8; 3],
    /// Or the colours of its cap and its flesh, if they are always the same.
    pub paint: Option<([f32; 3], [f32; 3])>,
    pub roots: Roots,
    pub trunk: Trunk,
    /// How many times a stem forks on its way up.
    pub forks: u8,
    /// How alike the two arms of a fork are, from 0 (one leads, and the
    /// other is a side twig) to 1 (two equal arms).
    pub even: f32,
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
    skin: Bark::of(Skin::Furrowed, 0.85, 1.7, 0.9),
    bloom: ([0.0; 3], 0.0),
    stems: 1,
    stilts: false,
    bare: false,
    dead: Dead::No,
    home: Home::No,
    shade: ANY,
    reach: 1.0,
    flower: Picture::Bloom,
    feet: Feet::Dry,
    climbs: false,
    dense: 1.0,
    sod: false,
    form: Form::Plain,
    strain: ("", ""),
    hues: [0; 3],
    paint: None,
    roots: Roots::NONE,
    trunk: Trunk::NONE,
    forks: 0,
    even: 0.5,
};

/// Lives in the open.
const SUN: Span = [-2.0, -1.0, 0.30, 0.55];
/// Lives where the wood is thin and at its edges.
const EDGE: Span = [0.12, 0.28, 0.62, 0.85];
/// Lives under trees.
const SHADE: Span = [0.42, 0.68, 998.0, 999.0];

/// How high a propped piece of dead wood lies at its raised end, in its own
/// lengths: the top end of its second form, the butt of its third.
pub const PROPPED: [f32; 2] = [0.08, 0.06];

/// What dead wood shares: old grey-brown bark, and no place among what grows.
const DEAD: Kind = Kind {
    on: Stand::Fallen,
    storey: Storey::Under,
    build: Build::Stump,
    common: 0.0,
    bark: [0.074, 0.060, 0.047],
    skin: Bark::of(Skin::Fibrous, 0.70, 2.2, 0.8),
    reach: 0.5,
    ..TREE
};

/// What the works of beasts share: no bark, one colour, and no place among
/// what grows.
const HOME: Kind = Kind {
    on: Stand::Homes,
    storey: Storey::Under,
    build: Build::Home,
    common: 0.0,
    skin: Bark::NONE,
    reach: 0.4,
    ..TREE
};

/// What the low plants share. A herb's crown is: half its width in its own
/// heights, half the width of its flowers, and how much of its height is leaf.
const HERB: Kind = Kind {
    on: Stand::Floor,
    storey: Storey::Herb,
    build: Build::Tuft,
    common: 0.04,
    tallest: 0.4,
    crown: (0.6, 0.3, 0.55),
    leaf: Picture::Blades,
    reach: 0.2,
    skin: Bark::NONE,
    ..TREE
};
const CAP: Kind = Kind {
    on: Stand::Caps,
    build: Build::Cap,
    skin: Bark::NONE,
    ..TREE
};
const CRYSTAL: Kind = Kind {
    build: Build::Crystal,
    skin: Bark::NONE,
    ..TREE
};
const STONE: Kind = Kind {
    on: Stand::Stone,
    storey: Storey::Brush,
    build: Build::Stone,
    bare: true,
    tallest: 4.0,
    reach: 0.6,
    ..HERB
};
/// (The number of its stems says which three of `boulders::shapes` it is.)
const BOULDER: Kind = Kind {
    storey: Storey::Giant,
    tallest: 7.0,
    reach: 1.0,
    ..STONE
};
const GRASS: Kind = Kind {
    crown: (0.7, 0.0, 1.0),
    sod: true,
    ..HERB
};
const FERN: Kind = Kind {
    build: Build::Rosette,
    leaf: Picture::Frond,
    crown: (0.85, 0.0, 0.0),
    ..HERB
};
/// A bush's crown is half its width in its own heights.
const BUSH: Kind = Kind {
    on: Stand::Floor,
    storey: Storey::Brush,
    build: Build::Bush,
    common: 0.3,
    tallest: 1.5,
    crown: (0.6, 0.0, 0.0),
    leaf: Picture::Twiggy,
    spray: 0.8,
    stems: 3,
    reach: 0.5,
    ..TREE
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
        skin: Bark::of(Skin::Fibrous, 2.6, 7.0, 1.0),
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
        skin: Bark::of(Skin::Fibrous, 4.2, 9.0, 1.0),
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
        skin: Bark {
            young: Some([0.300, 0.135, 0.060]),
            ..Bark::of(Skin::Plated, 0.95, 1.7, 1.0)
        },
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
        skin: Bark::of(Skin::Plated, 0.55, 0.60, 0.85),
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
        skin: Bark::of(Skin::Furrowed, 1.15, 2.0, 1.0),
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
        skin: Bark::of(Skin::Furrowed, 0.80, 1.2, 1.0),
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
        skin: Bark::of(Skin::Fibrous, 0.60, 1.5, 0.40),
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
        skin: Bark {
            young: Some([0.210, 0.085, 0.060]),
            ..Bark::of(Skin::Fibrous, 1.10, 2.2, 0.75)
        },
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
        skin: Bark::of(Skin::Fibrous, 0.70, 0.55, 0.22),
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
        skin: Bark::of(Skin::Plated, 0.60, 0.9, 0.45),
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
        skin: Bark::of(Skin::Plated, 0.55, 0.65, 0.80),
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
        skin: Bark::of(Skin::Furrowed, 0.95, 1.5, 0.95),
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
        skin: Bark::of(Skin::Furrowed, 0.62, 1.4, 0.70),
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
        skin: Bark::of(Skin::Fibrous, 0.40, 0.45, 0.22),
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
        skin: Bark::of(Skin::Fibrous, 0.90, 3.0, 0.85),
        ..TREE
    },
    // ---- Grasses.
    Kind {
        name: "meadow grass",
        warmth: [-6.0, 2.0, 26.0, 32.0],
        rain: [0.22, 0.36, 998.0, 999.0],
        shade: [-2.0, -1.0, 0.45, 0.80],
        common: 0.85,
        tallest: 0.45,
        crown: (1.0, 0.0, 1.0),
        ..GRASS
    },
    Kind {
        name: "hay grass",
        warmth: [0.0, 6.0, 22.0, 28.0],
        rain: [0.34, 0.46, 998.0, 999.0],
        shade: SUN,
        common: 0.55,
        tallest: 1.0,
        crown: (0.5, 0.10, 0.8),
        bloom: ([0.30, 0.29, 0.15], 0.4),
        flower: Picture::Spike,
        ..GRASS
    },
    Kind {
        name: "wild rye",
        warmth: [4.0, 9.0, 24.0, 29.0],
        rain: [0.24, 0.32, 0.56, 0.68],
        shade: SUN,
        common: 0.35,
        tallest: 1.4,
        crown: (0.32, 0.07, 0.75),
        foliage: [1.05, 1.0, 0.75],
        bloom: ([0.40, 0.33, 0.14], 0.5),
        flower: Picture::Spike,
        ..GRASS
    },
    Kind {
        name: "feather grass",
        sod: false,
        warmth: [-2.0, 5.0, 24.0, 30.0],
        rain: [0.10, 0.16, 0.34, 0.44],
        shade: SUN,
        common: 0.40,
        tallest: 0.8,
        crown: (0.5, 0.2, 0.7),
        foliage: [1.0, 1.0, 0.85],
        bloom: ([0.50, 0.48, 0.38], 0.5),
        flower: Picture::Blades,
        ..GRASS
    },
    Kind {
        name: "steppe grass",
        warmth: [0.0, 7.0, 998.0, 999.0],
        rain: [0.09, 0.15, 0.34, 0.46],
        shade: SUN,
        common: 0.60,
        tallest: 0.25,
        crown: (1.2, 0.0, 1.0),
        ..GRASS
    },
    Kind {
        name: "tundra sedge",
        warmth: [-24.0, -16.0, -3.0, 3.0],
        rain: [0.12, 0.20, 998.0, 999.0],
        shade: [-2.0, -1.0, 0.6, 0.9],
        common: 0.75,
        tallest: 0.16,
        crown: (1.4, 0.0, 1.0),
        foliage: [0.95, 0.95, 0.8],
        ..GRASS
    },
    Kind {
        name: "elephant grass",
        sod: false,
        storey: Storey::Brush,
        warmth: [18.0, 23.0, 998.0, 999.0],
        rain: [0.42, 0.56, 998.0, 999.0],
        shade: SUN,
        common: 0.9,
        tallest: 3.2,
        crown: (0.3, 0.10, 0.9),
        bloom: ([0.40, 0.33, 0.22], 0.4),
        flower: Picture::Blades,
        reach: 0.5,
        ..GRASS
    },
    Kind {
        name: "pampas grass",
        sod: false,
        storey: Storey::Brush,
        warmth: [9.0, 14.0, 24.0, 29.0],
        rain: [0.28, 0.38, 0.70, 0.85],
        shade: SUN,
        common: 0.25,
        tallest: 2.6,
        crown: (0.45, 0.16, 0.6),
        bloom: ([0.66, 0.64, 0.56], 0.8),
        flower: Picture::Blades,
        reach: 0.5,
        ..GRASS
    },
    Kind {
        name: "bamboo",
        sod: false,
        storey: Storey::Brush,
        build: Build::Cane,
        warmth: [12.0, 17.0, 998.0, 999.0],
        rain: [0.52, 0.64, 998.0, 999.0],
        shade: [0.10, 0.30, 998.0, 999.0],
        common: 0.35,
        tallest: 12.0,
        slender: 120.0,
        crown: (0.22, 0.0, 0.0),
        leaf: Picture::Hanging,
        spray: 2.4,
        foliage: [0.85, 1.05, 0.6],
        bark: [0.30, 0.36, 0.12],
        stems: 5,
        reach: 1.0,
        ..GRASS
    },
    Kind {
        name: "tussock grass",
        sod: false,
        warmth: [-16.0, -8.0, 22.0, 30.0],
        rain: [0.07, 0.13, 0.32, 0.44],
        shade: SUN,
        common: 0.40,
        tallest: 0.5,
        crown: (0.5, 0.0, 1.0),
        foliage: [1.0, 0.98, 0.86],
        ..GRASS
    },
    Kind {
        name: "savanna grass",
        warmth: [15.0, 21.0, 998.0, 999.0],
        rain: [0.15, 0.25, 998.0, 999.0],
        shade: [-2.0, -1.0, 0.45, 0.75],
        common: 0.70,
        tallest: 1.8,
        crown: (0.32, 0.0, 1.0),
        foliage: [1.05, 1.0, 0.8],
        ..GRASS
    },
    Kind {
        name: "wood sedge",
        rain: [0.36, 0.48, 998.0, 999.0],
        warmth: [-4.0, 3.0, 998.0, 999.0],
        shade: SHADE,
        common: 0.16,
        tallest: 0.3,
        foliage: [0.78, 0.9, 0.7],
        ..GRASS
    },
    Kind {
        name: "cotton grass",
        warmth: [-18.0, -11.0, 3.0, 8.0],
        rain: [0.22, 0.34, 998.0, 999.0],
        lie: [-2.0, -1.0, 0.42, 0.58],
        shade: SUN,
        common: 0.25,
        tallest: 0.4,
        crown: (0.45, 0.4, 0.6),
        bloom: ([0.93, 0.92, 0.86], 1.0),
        ..HERB
    },
    // ---- Ferns.
    Kind {
        name: "bracken",
        warmth: [1.0, 6.0, 19.0, 24.0],
        rain: [0.38, 0.50, 998.0, 999.0],
        shade: [0.10, 0.35, 0.90, 1.10],
        common: 0.22,
        tallest: 1.1,
        foliage: [0.9, 1.0, 0.7],
        ..FERN
    },
    Kind {
        name: "sword fern",
        warmth: [4.0, 9.0, 21.0, 26.0],
        rain: [0.58, 0.72, 998.0, 999.0],
        shade: SHADE,
        common: 0.24,
        tallest: 1.0,
        foliage: [0.62, 0.86, 0.6],
        ..FERN
    },
    Kind {
        name: "tree fern",
        storey: Storey::Brush,
        warmth: [16.0, 21.0, 998.0, 999.0],
        rain: [0.58, 0.72, 998.0, 999.0],
        shade: SHADE,
        common: 0.25,
        tallest: 4.0,
        crown: (0.5, 0.0, 0.78),
        foliage: [0.7, 0.95, 0.6],
        bark: [0.07, 0.05, 0.035],
        reach: 0.5,
        skin: Bark::of(Skin::Plated, 0.35, 0.30, 1.0),
        ..FERN
    },
    // ---- Flowers of the woods and their edges.
    Kind {
        name: "bluebell",
        warmth: [3.0, 8.0, 16.0, 20.0],
        rain: [0.45, 0.55, 998.0, 999.0],
        shade: SHADE,
        common: 0.14,
        tallest: 0.3,
        crown: (0.5, 0.3, 0.5),
        bloom: ([0.20, 0.22, 0.72], 1.0),
        flower: Picture::Spike,
        ..HERB
    },
    Kind {
        name: "wood anemone",
        warmth: [2.0, 7.0, 15.0, 19.0],
        rain: [0.45, 0.55, 998.0, 999.0],
        shade: SHADE,
        common: 0.08,
        tallest: 0.18,
        crown: (0.9, 0.8, 0.6),
        leaf: Picture::Vine,
        bloom: ([0.95, 0.94, 0.90], 1.0),
        ..HERB
    },
    Kind {
        name: "foxglove",
        warmth: [4.0, 9.0, 18.0, 22.0],
        rain: [0.42, 0.52, 998.0, 999.0],
        shade: EDGE,
        common: 0.035,
        tallest: 1.3,
        crown: (0.22, 0.12, 0.3),
        leaf: Picture::Large,
        bloom: ([0.72, 0.22, 0.52], 1.0),
        flower: Picture::Spike,
        ..HERB
    },
    Kind {
        name: "heliconia",
        warmth: [18.0, 23.0, 998.0, 999.0],
        rain: [0.58, 0.70, 998.0, 999.0],
        shade: SHADE,
        common: 0.10,
        tallest: 1.5,
        crown: (0.45, 0.2, 0.8),
        leaf: Picture::Large,
        bloom: ([0.92, 0.26, 0.06], 0.7),
        flower: Picture::Spike,
        ..HERB
    },
    Kind {
        name: "elephant ear",
        warmth: [17.0, 22.0, 998.0, 999.0],
        rain: [0.55, 0.68, 998.0, 999.0],
        shade: [0.30, 0.55, 998.0, 999.0],
        common: 0.30,
        tallest: 1.1,
        crown: (0.6, 0.0, 1.0),
        leaf: Picture::Large,
        foliage: [0.7, 1.0, 0.6],
        ..HERB
    },
    Kind {
        name: "bilberry",
        warmth: [-18.0, -11.0, 12.0, 17.0],
        rain: [0.30, 0.42, 998.0, 999.0],
        shade: [0.15, 0.40, 998.0, 999.0],
        common: 0.35,
        tallest: 0.3,
        crown: (0.8, 0.7, 1.0),
        leaf: Picture::Twiggy,
        foliage: [0.7, 0.9, 0.6],
        bloom: ([0.12, 0.13, 0.35], 0.4),
        flower: Picture::Twiggy,
        ..HERB
    },
    Kind {
        name: "ginger lily",
        warmth: [17.0, 22.0, 998.0, 999.0],
        rain: [0.42, 0.54, 998.0, 999.0],
        shade: [0.25, 0.50, 998.0, 999.0],
        common: 0.10,
        tallest: 1.6,
        crown: (0.35, 0.14, 0.75),
        leaf: Picture::Hanging,
        bloom: ([0.95, 0.90, 0.70], 0.8),
        flower: Picture::Spike,
        ..HERB
    },
    Kind {
        name: "bromeliad",
        build: Build::Rosette,
        warmth: [18.0, 23.0, 998.0, 999.0],
        rain: [0.40, 0.52, 998.0, 999.0],
        shade: [0.30, 0.55, 998.0, 999.0],
        common: 0.10,
        tallest: 0.6,
        crown: (0.8, 0.0, 0.0),
        leaf: Picture::Hanging,
        foliage: [1.1, 0.85, 0.6],
        ..HERB
    },
    // ---- Flowers of open ground.
    Kind {
        name: "buttercup",
        warmth: [1.0, 6.0, 18.0, 24.0],
        rain: [0.38, 0.50, 998.0, 999.0],
        lie: [-2.0, -1.0, 0.50, 0.70],
        shade: SUN,
        common: 0.06,
        tallest: 0.35,
        bloom: ([0.95, 0.80, 0.08], 1.0),
        ..HERB
    },
    Kind {
        name: "poppy",
        warmth: [9.0, 14.0, 24.0, 29.0],
        rain: [0.20, 0.30, 0.52, 0.62],
        shade: SUN,
        common: 0.05,
        tallest: 0.5,
        bloom: ([0.85, 0.09, 0.05], 1.0),
        ..HERB
    },
    Kind {
        name: "ox-eye daisy",
        warmth: [3.0, 8.0, 20.0, 25.0],
        rain: [0.30, 0.40, 0.72, 0.85],
        shade: SUN,
        common: 0.05,
        tallest: 0.5,
        bloom: ([0.96, 0.95, 0.88], 1.0),
        ..HERB
    },
    Kind {
        name: "lupin",
        warmth: [-3.0, 2.0, 12.0, 17.0],
        rain: [0.32, 0.42, 998.0, 999.0],
        shade: SUN,
        common: 0.04,
        tallest: 0.9,
        crown: (0.4, 0.14, 0.45),
        bloom: ([0.33, 0.28, 0.80], 1.0),
        flower: Picture::Spike,
        ..HERB
    },
    Kind {
        name: "fireweed",
        warmth: [-9.0, -4.0, 10.0, 15.0],
        rain: [0.28, 0.38, 998.0, 999.0],
        shade: [-2.0, -1.0, 0.50, 0.80],
        common: 0.04,
        tallest: 1.2,
        crown: (0.25, 0.12, 0.4),
        bloom: ([0.80, 0.20, 0.58], 1.0),
        flower: Picture::Spike,
        ..HERB
    },
    // ---- Creepers and climbers.
    Kind {
        name: "ivy",
        build: Build::Mound,
        warmth: [2.0, 7.0, 18.0, 23.0],
        rain: [0.48, 0.58, 998.0, 999.0],
        shade: SHADE,
        common: 0.16,
        tallest: 0.22,
        crown: (3.2, 0.0, 0.0),
        leaf: Picture::Vine,
        foliage: [0.55, 0.78, 0.55],
        climbs: true,
        ..HERB
    },
    Kind {
        name: "kudzu",
        storey: Storey::Brush,
        build: Build::Mound,
        warmth: [13.0, 18.0, 29.0, 35.0],
        rain: [0.50, 0.62, 998.0, 999.0],
        shade: EDGE,
        common: 0.45,
        tallest: 2.2,
        crown: (1.2, 0.0, 0.0),
        leaf: Picture::Vine,
        foliage: [0.85, 1.05, 0.6],
        climbs: true,
        reach: 0.5,
        ..HERB
    },
    // ---- Bushes.
    Kind {
        name: "gorse",
        warmth: [3.0, 8.0, 18.0, 23.0],
        rain: [0.30, 0.40, 0.72, 0.88],
        shade: SUN,
        tallest: 1.8,
        leaf: Picture::Needle,
        foliage: [0.7, 0.85, 0.6],
        bloom: ([0.95, 0.78, 0.05], 0.6),
        ..BUSH
    },
    Kind {
        name: "heather",
        warmth: [-5.0, 1.0, 14.0, 18.0],
        rain: [0.36, 0.46, 998.0, 999.0],
        shade: SUN,
        common: 0.55,
        tallest: 0.5,
        crown: (1.0, 0.0, 0.0),
        spray: 0.4,
        foliage: [0.72, 0.8, 0.62],
        bloom: ([0.58, 0.28, 0.58], 0.8),
        flower: Picture::Twiggy,
        ..BUSH
    },
    Kind {
        name: "rhododendron",
        warmth: [5.0, 10.0, 20.0, 24.0],
        rain: [0.56, 0.68, 998.0, 999.0],
        shade: SHADE,
        tallest: 3.0,
        spray: 1.2,
        leaf: Picture::Thick,
        foliage: [0.55, 0.8, 0.5],
        bloom: ([0.80, 0.24, 0.50], 0.5),
        ..BUSH
    },
    Kind {
        name: "bramble",
        warmth: [-2.0, 4.0, 22.0, 26.0],
        rain: [0.38, 0.48, 998.0, 999.0],
        shade: [0.12, 0.28, 998.0, 999.0],
        tallest: 1.2,
        crown: (1.0, 0.0, 0.0),
        spray: 0.9,
        leaf: Picture::Broad,
        foliage: [0.75, 0.92, 0.6],
        ..BUSH
    },
    Kind {
        name: "holly",
        warmth: [3.0, 8.0, 18.0, 22.0],
        rain: [0.48, 0.58, 998.0, 999.0],
        shade: SHADE,
        common: 0.15,
        tallest: 4.0,
        crown: (0.35, 0.0, 0.0),
        spray: 1.1,
        leaf: Picture::Thick,
        foliage: [0.42, 0.7, 0.42],
        bloom: ([0.80, 0.07, 0.05], 0.3),
        stems: 1,
        ..BUSH
    },
    Kind {
        name: "sagebrush",
        warmth: [-3.0, 4.0, 22.0, 28.0],
        rain: [0.07, 0.12, 0.28, 0.38],
        shade: SUN,
        common: 0.5,
        tallest: 0.9,
        crown: (0.75, 0.0, 0.0),
        spray: 0.55,
        foliage: [0.80, 0.92, 0.88],
        ..BUSH
    },
    Kind {
        name: "juniper",
        warmth: [-17.0, -11.0, 12.0, 18.0],
        rain: [0.14, 0.22, 998.0, 999.0],
        shade: [-2.0, -1.0, 0.45, 0.75],
        tallest: 1.6,
        crown: (0.5, 0.0, 0.0),
        leaf: Picture::Needle,
        foliage: [0.5, 0.72, 0.6],
        ..BUSH
    },
    Kind {
        name: "oleander",
        warmth: [15.0, 20.0, 30.0, 36.0],
        rain: [0.14, 0.22, 0.46, 0.56],
        shade: SUN,
        tallest: 2.5,
        crown: (0.5, 0.0, 0.0),
        spray: 1.0,
        leaf: Picture::Hanging,
        foliage: [0.85, 1.0, 0.75],
        bloom: ([0.90, 0.42, 0.55], 0.5),
        ..BUSH
    },
    Kind {
        name: "dwarf willow",
        warmth: [-20.0, -13.0, -1.0, 4.0],
        rain: [0.16, 0.26, 998.0, 999.0],
        shade: SUN,
        common: 0.4,
        tallest: 0.4,
        crown: (1.3, 0.0, 0.0),
        spray: 0.35,
        leaf: Picture::Broad,
        ..BUSH
    },
    Kind {
        name: "labrador tea",
        warmth: [-19.0, -13.0, 6.0, 11.0],
        rain: [0.28, 0.40, 998.0, 999.0],
        shade: [0.20, 0.45, 998.0, 999.0],
        tallest: 0.9,
        crown: (0.7, 0.0, 0.0),
        spray: 0.5,
        leaf: Picture::Thick,
        foliage: [0.6, 0.8, 0.55],
        bloom: ([0.93, 0.93, 0.88], 0.5),
        ..BUSH
    },
    Kind {
        name: "hibiscus",
        warmth: [15.0, 20.0, 998.0, 999.0],
        rain: [0.44, 0.56, 998.0, 999.0],
        shade: [-2.0, -1.0, 0.62, 0.88],
        tallest: 2.4,
        spray: 1.0,
        leaf: Picture::Broad,
        foliage: [0.8, 1.0, 0.65],
        bloom: ([0.86, 0.10, 0.16], 0.4),
        ..BUSH
    },
    Kind {
        name: "lantana",
        warmth: [16.0, 21.0, 998.0, 999.0],
        rain: [0.26, 0.38, 998.0, 999.0],
        shade: [-2.0, -1.0, 998.0, 999.0],
        tallest: 1.6,
        crown: (0.8, 0.0, 0.0),
        spray: 0.7,
        leaf: Picture::Broad,
        foliage: [0.8, 1.0, 0.65],
        bloom: ([0.93, 0.45, 0.08], 0.6),
        ..BUSH
    },
    Kind {
        name: "croton",
        warmth: [19.0, 23.0, 998.0, 999.0],
        rain: [0.50, 0.62, 998.0, 999.0],
        shade: SHADE,
        tallest: 2.0,
        crown: (0.5, 0.0, 0.0),
        spray: 0.9,
        leaf: Picture::Large,
        foliage: [1.15, 0.85, 0.45],
        ..BUSH
    },
    // ---- What lies.
    Kind {
        name: "fallen trunk",
        storey: Storey::Brush,
        build: Build::Log,
        shade: SHADE,
        common: 0.07,
        tallest: 9.0,
        slender: 24.0,
        foliage: [0.7, 0.95, 0.55],
        reach: 0.5,
        skin: Bark::of(Skin::Furrowed, 0.85, 1.5, 0.8),
        ..HERB
    },
    // ---- The marsh: in its pools and on their banks.
    Kind {
        name: "reeds",
        on: Stand::Marsh,
        feet: Feet::Wading,
        common: 0.40,
        tallest: 2.1,
        crown: (0.2, 0.05, 0.85),
        bloom: ([0.16, 0.09, 0.04], 0.7),
        flower: Picture::Spike,
        ..HERB
    },
    Kind {
        name: "sedge",
        on: Stand::Marsh,
        common: 0.6,
        tallest: 0.7,
        ..GRASS
    },
    Kind {
        name: "water lily",
        on: Stand::Marsh,
        build: Build::Pad,
        feet: Feet::Afloat,
        warmth: [2.0, 7.0, 998.0, 999.0],
        common: 0.3,
        tallest: 0.14,
        crown: (4.0, 0.9, 0.0),
        leaf: Picture::Vine,
        foliage: [0.8, 1.0, 0.7],
        bloom: ([0.96, 0.86, 0.90], 0.6),
        ..HERB
    },
    Kind {
        name: "marsh marigold",
        on: Stand::Marsh,
        warmth: [-4.0, 2.0, 18.0, 24.0],
        common: 0.07,
        tallest: 0.4,
        crown: (0.6, 0.5, 0.5),
        leaf: Picture::Vine,
        bloom: ([0.96, 0.76, 0.05], 1.0),
        ..HERB
    },
    Kind {
        name: "rotting trunk",
        on: Stand::Marsh,
        storey: Storey::Brush,
        build: Build::Log,
        feet: Feet::Wading,
        common: 0.30,
        tallest: 8.0,
        slender: 20.0,
        bark: [0.045, 0.040, 0.034],
        foliage: [0.7, 0.95, 0.5],
        reach: 0.5,
        skin: Bark::of(Skin::Fibrous, 0.90, 2.4, 1.0),
        ..HERB
    },
    Kind {
        name: "drowned tree",
        on: Stand::Marsh,
        feet: Feet::Wading,
        common: 0.20,
        tallest: 15.0,
        slender: 40.0,
        crown: (0.14, 0.2, 0.72),
        bend: 0.14,
        bark: [0.10, 0.095, 0.085],
        bare: true,
        skin: Bark::of(Skin::Fibrous, 0.80, 3.0, 0.9),
        ..TREE
    },
    Kind {
        name: "alder",
        on: Stand::Marsh,
        feet: Feet::Wading,
        warmth: [-6.0, 0.0, 15.0, 20.0],
        common: 0.15,
        tallest: 20.0,
        slender: 55.0,
        crown: (0.14, 0.26, 0.68),
        spray: 1.6,
        foliage: [0.8, 0.95, 0.75],
        bark: [0.06, 0.055, 0.05],
        skin: Bark::of(Skin::Plated, 0.50, 0.70, 0.60),
        ..TREE
    },
    Kind {
        name: "swamp cypress",
        on: Stand::Marsh,
        feet: Feet::Wading,
        warmth: [10.0, 15.0, 998.0, 999.0],
        common: 0.15,
        tallest: 32.0,
        slender: 26.0,
        crown: (0.13, 0.22, 0.74),
        bend: 0.05,
        leaf: Picture::Feather,
        spray: 2.0,
        hang: 0.3,
        foliage: [0.9, 1.0, 0.7],
        bark: [0.10, 0.07, 0.055],
        skin: Bark::of(Skin::Fibrous, 1.30, 4.0, 0.85),
        ..TREE
    },
    // ---- Climbers that hang down cliffs (placed by `crags.rs`).
    // ---- No plants: crystals that stand on mineral ground.
    Kind {
        name: "gypsum blades",
        on: Stand::Gypsum,
        bark: [0.205, 0.175, 0.125],
        storey: Storey::Canopy,
        common: 1.0,
        tallest: 2.6,
        stems: 7,
        crown: (0.42, 0.26, 0.0),
        slender: 4.0,
        bend: 0.55,
        foliage: [1.0, 1.0, 1.0],
        ..CRYSTAL
    },
    Kind {
        name: "gypsum sheaf",
        on: Stand::Gypsum,
        bark: [0.205, 0.175, 0.125],
        storey: Storey::Under,
        common: 1.0,
        tallest: 1.1,
        stems: 9,
        crown: (0.75, 0.22, 0.0),
        slender: 3.0,
        bend: 0.95,
        foliage: [1.08, 1.0, 0.86],
        ..CRYSTAL
    },
    Kind {
        name: "gypsum beams",
        on: Stand::Gypsum,
        bark: [0.205, 0.175, 0.125],
        storey: Storey::Giant,
        common: 1.0,
        tallest: 11.0,
        stems: 5,
        crown: (0.30, 0.45, 0.0),
        slender: 9.0,
        bend: 0.62,
        foliage: [1.05, 1.02, 0.95],
        ..CRYSTAL
    },
    Kind {
        name: "quartz cluster",
        on: Stand::Quartz,
        bark: [0.120, 0.116, 0.112],
        storey: Storey::Canopy,
        common: 1.0,
        tallest: 2.4,
        stems: 8,
        crown: (0.34, 1.0, 0.0),
        slender: 4.5,
        bend: 0.42,
        foliage: [1.0, 1.0, 1.0],
        ..CRYSTAL
    },
    Kind {
        name: "smoky quartz",
        on: Stand::Quartz,
        bark: [0.120, 0.116, 0.112],
        storey: Storey::Canopy,
        common: 0.35,
        tallest: 1.8,
        stems: 5,
        crown: (0.30, 1.0, 0.0),
        slender: 3.4,
        bend: 0.36,
        foliage: [0.42, 0.36, 0.33],
        ..CRYSTAL
    },
    Kind {
        name: "amethyst",
        on: Stand::Quartz,
        bark: [0.120, 0.116, 0.112],
        storey: Storey::Under,
        common: 1.0,
        tallest: 0.9,
        stems: 10,
        crown: (0.75, 1.0, 0.0),
        slender: 2.6,
        bend: 0.55,
        foliage: [0.62, 0.42, 0.95],
        ..CRYSTAL
    },
    Kind {
        name: "quartz spire",
        on: Stand::Quartz,
        bark: [0.120, 0.116, 0.112],
        storey: Storey::Giant,
        common: 1.0,
        tallest: 14.0,
        stems: 6,
        crown: (0.20, 1.0, 0.0),
        slender: 6.5,
        bend: 0.22,
        foliage: [0.96, 1.0, 1.04],
        ..CRYSTAL
    },
    Kind {
        name: "ice needles",
        on: Stand::Frost,
        bark: [0.150, 0.160, 0.170],
        storey: Storey::Canopy,
        common: 1.0,
        tallest: 1.5,
        stems: 12,
        crown: (0.40, 1.0, 1.0),
        slender: 15.0,
        bend: 0.42,
        foliage: [1.6, 1.7, 1.75],
        ..CRYSTAL
    },
    Kind {
        name: "ice blade",
        on: Stand::Frost,
        bark: [0.150, 0.160, 0.170],
        storey: Storey::Giant,
        common: 1.0,
        tallest: 5.0,
        stems: 6,
        crown: (0.34, 0.20, 1.0),
        slender: 5.0,
        bend: 0.16,
        foliage: [1.6, 1.75, 1.85],
        ..CRYSTAL
    },
    Kind {
        name: "glade crystal",
        on: Stand::Glade,
        bark: [0.085, 0.092, 0.080],
        storey: Storey::Canopy,
        common: 1.0,
        tallest: 2.2,
        stems: 6,
        crown: (0.32, 1.0, 0.0),
        slender: 4.2,
        bend: 0.4,
        foliage: [1.0, 1.0, 1.0],
        ..CRYSTAL
    },
    Kind {
        name: "great glade crystal",
        on: Stand::Glade,
        bark: [0.085, 0.092, 0.080],
        storey: Storey::Canopy,
        common: 0.18,
        tallest: 5.5,
        stems: 4,
        crown: (0.20, 1.0, 0.0),
        slender: 5.5,
        bend: 0.25,
        foliage: [0.8, 1.05, 1.0],
        ..CRYSTAL
    },
    Kind {
        name: "glass shards",
        on: Stand::Glass,
        bark: [0.046, 0.044, 0.048],
        storey: Storey::Canopy,
        common: 1.0,
        tallest: 2.2,
        stems: 5,
        crown: (0.36, 0.34, 1.0),
        slender: 4.5,
        bend: 0.6,
        foliage: [0.75, 0.75, 0.8],
        ..CRYSTAL
    },
    Kind {
        name: "glass fang",
        on: Stand::Glass,
        bark: [0.046, 0.044, 0.048],
        storey: Storey::Giant,
        common: 1.0,
        tallest: 8.0,
        stems: 3,
        crown: (0.16, 0.42, 1.0),
        slender: 5.0,
        bend: 0.24,
        foliage: [0.6, 0.62, 0.7],
        ..CRYSTAL
    },
    // ---- Loose stone, by its colour (placed by `fresh.rs`).
    Kind {
        name: "limestone",
        stems: 8,
        ..STONE
    },
    Kind {
        name: "granite",
        stems: 2,
        ..STONE
    },
    Kind {
        name: "basalt",
        stems: 11,
        ..STONE
    },
    Kind {
        name: "sandstone",
        stems: 5,
        ..STONE
    },
    Kind {
        name: "hanging ivy",
        on: Stand::Cliff,
        storey: Storey::Brush,
        build: Build::Drape,
        warmth: [2.0, 7.0, 19.0, 24.0],
        rain: [0.42, 0.58, 998.0, 999.0],
        common: 0.5,
        tallest: 5.0,
        crown: (0.30, 0.0, 0.0),
        leaf: Picture::Vine,
        foliage: [0.55, 0.78, 0.55],
        climbs: true,
        reach: 0.5,
        ..HERB
    },
    Kind {
        name: "curtain vine",
        on: Stand::Cliff,
        storey: Storey::Brush,
        build: Build::Drape,
        warmth: [15.0, 20.0, 998.0, 999.0],
        rain: [0.45, 0.62, 998.0, 999.0],
        common: 0.6,
        tallest: 9.0,
        crown: (0.20, 0.0, 0.0),
        leaf: Picture::Hanging,
        foliage: [0.75, 1.0, 0.55],
        climbs: true,
        reach: 0.6,
        ..HERB
    },
    Kind {
        name: "dripstone",
        on: Stand::Drip,
        build: Build::Drip,
        tallest: 2.2,
        crown: (0.17, 0.0, 0.0),
        bark: [0.265, 0.215, 0.150],
        ..STONE
    },
    Kind {
        name: "standing ice",
        on: Stand::Drip,
        build: Build::Drip,
        tallest: 2.0,
        crown: (0.15, 0.0, 0.0),
        bark: [0.42, 0.52, 0.58],
        ..STONE
    },
    Kind {
        name: "hanging dripstone",
        on: Stand::Hang,
        build: Build::Drip,
        tallest: 2.4,
        crown: (0.10, 1.0, 0.0),
        bark: [0.290, 0.240, 0.170],
        ..STONE
    },
    Kind {
        name: "icicle",
        on: Stand::Hang,
        build: Build::Drip,
        tallest: 2.0,
        crown: (0.07, 1.0, 0.0),
        bark: [0.46, 0.56, 0.62],
        ..STONE
    },
    // Of living slime as sour as the acid of a battery: they drip.
    Kind {
        name: "snottite",
        on: Stand::Hang,
        build: Build::Drip,
        tallest: 0.9,
        crown: (0.06, 1.0, 0.0),
        bark: [0.52, 0.50, 0.34],
        ..STONE
    },
    Kind {
        name: "slime strand",
        on: Stand::Hang,
        build: Build::Drip,
        tallest: 3.4,
        crown: (0.045, 1.0, 0.0),
        bark: [0.075, 0.300, 0.060],
        ..STONE
    },
    Kind {
        name: "sulphur needles",
        on: Stand::Sour,
        bark: [0.36, 0.29, 0.05],
        storey: Storey::Canopy,
        common: 1.0,
        tallest: 0.55,
        stems: 9,
        crown: (0.70, 0.9, 0.0),
        slender: 7.0,
        bend: 0.85,
        foliage: [1.75, 1.35, 0.16],
        ..CRYSTAL
    },
    Kind {
        name: "slime bladder",
        on: Stand::Slime,
        storey: Storey::Brush,
        common: 1.0,
        tallest: 1.5,
        strain: ("jelly", "river cushion"),
        hues: [7, 7, 0],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "date palm",
        on: Stand::Oasis,
        storey: Storey::Brush,
        build: Build::Palm,
        tallest: 15.0,
        slender: 24.0,
        bend: 0.16,
        crown: (0.27, 0.80, 0.0),
        leaf: Picture::Frond,
        foliage: [0.62, 0.82, 0.42],
        bark: [0.150, 0.110, 0.072],
        skin: Bark::NONE,
        reach: 1.2,
        ..TREE
    },
    Kind {
        name: "palm scrub",
        on: Stand::Oasis,
        storey: Storey::Brush,
        build: Build::Palm,
        tallest: 3.4,
        slender: 9.0,
        crown: (0.72, 0.12, 0.0),
        leaf: Picture::Frond,
        foliage: [0.50, 0.74, 0.36],
        bark: [0.130, 0.098, 0.066],
        skin: Bark::NONE,
        reach: 0.7,
        ..TREE
    },
    Kind {
        name: "umbrella thorn",
        on: Stand::Oasis,
        tallest: 8.5,
        slender: 26.0,
        stems: 2,
        bend: 0.22,
        crown: (0.44, 0.09, 0.88),
        leaf: Picture::Feather,
        spray: 1.3,
        dense: 0.8,
        foliage: [0.86, 0.90, 0.46],
        bark: [0.110, 0.085, 0.066],
        ..TREE
    },
    Kind {
        name: "mudstone",
        stems: 14,
        ..STONE
    },
    Kind {
        name: "granite boulder",
        stems: 0,
        ..BOULDER
    },
    Kind {
        name: "granite boulder",
        stems: 1,
        ..BOULDER
    },
    Kind {
        name: "sandstone boulder",
        stems: 3,
        ..BOULDER
    },
    Kind {
        name: "sandstone boulder",
        stems: 4,
        ..BOULDER
    },
    Kind {
        name: "limestone boulder",
        stems: 6,
        ..BOULDER
    },
    Kind {
        name: "limestone boulder",
        stems: 7,
        ..BOULDER
    },
    Kind {
        name: "basalt boulder",
        stems: 9,
        ..BOULDER
    },
    Kind {
        name: "basalt boulder",
        stems: 10,
        ..BOULDER
    },
    Kind {
        name: "mudstone boulder",
        stems: 12,
        ..BOULDER
    },
    Kind {
        name: "mudstone boulder",
        stems: 13,
        ..BOULDER
    },
    // ---- Fungi, each a crossing of two parents of `fruit.rs`: the first of
    // its shapes takes after the one, the last after the other. By the
    // owner's word those under the sky are small, as flowers are; the great
    // ones live under the ground.
    Kind {
        name: "redcap",
        on: Stand::Floor,
        storey: Storey::Herb,
        common: 0.03,
        tallest: 0.24,
        warmth: [-2.0, 3.0, 19.0, 24.0],
        rain: [0.36, 0.50, 998.0, 999.0],
        shade: EDGE,
        strain: ("old cap", "ember eggs"),
        paint: Some(([0.62, 0.045, 0.028], [0.74, 0.7, 0.6])),
        reach: 0.2,
        ..CAP
    },
    Kind {
        name: "blackcap",
        on: Stand::Floor,
        storey: Storey::Herb,
        common: 0.03,
        tallest: 0.2,
        warmth: [-14.0, -6.0, 14.0, 20.0],
        rain: [0.36, 0.50, 998.0, 999.0],
        shade: SHADE,
        strain: ("witch's hood", "old cap"),
        paint: Some(([0.045, 0.038, 0.042], [0.4, 0.36, 0.31])),
        reach: 0.2,
        ..CAP
    },
    Kind {
        name: "brown button",
        on: Stand::Floor,
        storey: Storey::Herb,
        common: 0.045,
        tallest: 0.13,
        warmth: [-4.0, 2.0, 24.0, 29.0],
        rain: [0.34, 0.46, 998.0, 999.0],
        shade: ANY,
        strain: ("ember eggs", "old cap"),
        paint: Some(([0.27, 0.15, 0.07], [0.58, 0.5, 0.38])),
        reach: 0.2,
        ..CAP
    },
    Kind {
        name: "golden trumpet",
        on: Stand::Floor,
        storey: Storey::Herb,
        common: 0.025,
        tallest: 0.15,
        warmth: [8.0, 13.0, 30.0, 36.0],
        rain: [0.44, 0.58, 998.0, 999.0],
        shade: SHADE,
        strain: ("folded wing", "ringed goblet"),
        paint: Some(([0.72, 0.38, 0.05], [0.8, 0.5, 0.12])),
        reach: 0.2,
        ..CAP
    },
    Kind {
        name: "wood embers",
        on: Stand::Floor,
        storey: Storey::Herb,
        common: 0.025,
        tallest: 0.11,
        warmth: [2.0, 6.0, 25.0, 30.0],
        rain: [0.44, 0.58, 998.0, 999.0],
        shade: SHADE,
        strain: ("ember eggs", "pale candle"),
        paint: Some(([0.74, 0.27, 0.05], [0.62, 0.36, 0.2])),
        reach: 0.2,
        ..CAP
    },
    Kind {
        name: "lace bride",
        on: Stand::Floor,
        storey: Storey::Herb,
        common: 0.012,
        tallest: 0.24,
        warmth: [14.0, 18.0, 32.0, 38.0],
        rain: [0.48, 0.62, 998.0, 999.0],
        shade: SHADE,
        strain: ("bride", "old cap"),
        paint: Some(([0.36, 0.33, 0.24], [0.8, 0.78, 0.7])),
        reach: 0.2,
        ..CAP
    },
    Kind {
        name: "puffball",
        on: Stand::Floor,
        storey: Storey::Herb,
        common: 0.012,
        tallest: 0.16,
        warmth: [-2.0, 3.0, 22.0, 27.0],
        rain: [0.30, 0.42, 998.0, 999.0],
        shade: SUN,
        strain: ("ball", "earth star"),
        paint: Some(([0.66, 0.62, 0.52], [0.6, 0.55, 0.45])),
        reach: 0.2,
        ..CAP
    },
    Kind {
        name: "coral fingers",
        on: Stand::Floor,
        storey: Storey::Herb,
        common: 0.018,
        tallest: 0.12,
        warmth: [4.0, 8.0, 26.0, 31.0],
        rain: [0.46, 0.60, 998.0, 999.0],
        shade: SHADE,
        strain: ("club", "graspers"),
        paint: Some(([0.7, 0.3, 0.18], [0.78, 0.42, 0.26])),
        reach: 0.2,
        ..CAP
    },
    Kind {
        name: "foxfire cap",
        on: Stand::Floor,
        storey: Storey::Herb,
        common: 0.022,
        tallest: 0.16,
        warmth: [0.0, 5.0, 27.0, 32.0],
        rain: [0.46, 0.60, 998.0, 999.0],
        shade: SHADE,
        strain: ("pale candle", "witch's hood"),
        hues: [0, 7, 1],
        reach: 0.2,
        ..CAP
    },
    Kind {
        name: "jelly cup",
        on: Stand::Floor,
        storey: Storey::Herb,
        common: 0.015,
        tallest: 0.08,
        warmth: [0.0, 4.0, 24.0, 29.0],
        rain: [0.48, 0.62, 998.0, 999.0],
        shade: SHADE,
        strain: ("jelly", "cup"),
        paint: Some(([0.6, 0.16, 0.06], [0.66, 0.24, 0.12])),
        reach: 0.2,
        ..CAP
    },
    // On living trunks: see `shelves`.
    Kind {
        name: "trunk shelf",
        on: Stand::Trunk,
        storey: Storey::Herb,
        common: 1.0,
        tallest: 0.075,
        strain: ("bracket shelf", "bracket shelf"),
        paint: Some(([0.36, 0.21, 0.11], [0.7, 0.64, 0.52])),
        reach: 0.35,
        ..CAP
    },
    Kind {
        name: "bright shelf",
        on: Stand::Trunk,
        storey: Storey::Herb,
        common: 1.0,
        tallest: 0.06,
        strain: ("bracket shelf", "rippled shelf"),
        paint: Some(([0.7, 0.33, 0.06], [0.78, 0.52, 0.18])),
        reach: 0.35,
        ..CAP
    },
    // Fairy rings: a sort of their own. See `fairy.rs`.
    Kind {
        name: "fairy ring, meadow",
        on: Stand::Ring,
        storey: Storey::Herb,
        common: 1.0,
        tallest: 0.17,
        strain: ("old cap", "pale candle"),
        paint: Some(([0.62, 0.52, 0.36], [0.74, 0.68, 0.55])),
        reach: 0.35,
        ..CAP
    },
    Kind {
        name: "fairy ring, redcap",
        on: Stand::Ring,
        storey: Storey::Herb,
        common: 1.0,
        tallest: 0.3,
        strain: ("old cap", "ember eggs"),
        paint: Some(([0.66, 0.04, 0.03], [0.78, 0.74, 0.64])),
        reach: 0.35,
        ..CAP
    },
    Kind {
        name: "fairy ring, blackcap",
        on: Stand::Ring,
        storey: Storey::Herb,
        common: 1.0,
        tallest: 0.24,
        strain: ("witch's hood", "old cap"),
        paint: Some(([0.05, 0.042, 0.05], [0.46, 0.42, 0.36])),
        reach: 0.35,
        ..CAP
    },
    Kind {
        name: "fairy ring, golden",
        on: Stand::Ring,
        storey: Storey::Herb,
        common: 1.0,
        tallest: 0.2,
        strain: ("ringed goblet", "old cap"),
        paint: Some(([0.74, 0.42, 0.06], [0.8, 0.56, 0.18])),
        reach: 0.35,
        ..CAP
    },
    Kind {
        name: "fairy ring, foxfire",
        on: Stand::Ring,
        storey: Storey::Herb,
        common: 1.0,
        tallest: 0.28,
        strain: ("pale candle", "fluted dome"),
        hues: [0, 1, 5],
        reach: 0.35,
        ..CAP
    },
    // Under the ground: see `hollows.rs`. What is of the storey `Under`
    // stands out from walls.
    Kind {
        name: "deep tower",
        on: Stand::Deep,
        storey: Storey::Giant,
        common: 1.0,
        tallest: 26.0,
        strain: ("amber tower", "column"),
        hues: [3, 5, 4],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep lantern",
        on: Stand::Deep,
        storey: Storey::Giant,
        common: 1.0,
        tallest: 17.0,
        strain: ("fluted dome", "leaning lantern"),
        hues: [0, 1, 6],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep hood",
        on: Stand::Deep,
        storey: Storey::Brush,
        common: 1.0,
        tallest: 4.5,
        strain: ("witch's hood", "pale candle"),
        hues: [1, 3, 0],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep wing",
        on: Stand::Deep,
        storey: Storey::Brush,
        common: 0.6,
        tallest: 4.0,
        strain: ("folded wing", "cup"),
        hues: [4, 3, 8],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep cushion",
        on: Stand::Deep,
        storey: Storey::Brush,
        common: 0.7,
        tallest: 2.6,
        strain: ("river cushion", "warted club"),
        hues: [2, 6, 1],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep warts",
        on: Stand::Deep,
        storey: Storey::Brush,
        common: 0.7,
        tallest: 3.2,
        strain: ("warted club", "jelly"),
        hues: [6, 7, 4],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep stairs",
        on: Stand::Deep,
        storey: Storey::Brush,
        common: 0.6,
        tallest: 3.4,
        strain: ("bracket", "red step"),
        hues: [4, 5, 3],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep goblet",
        on: Stand::Deep,
        storey: Storey::Brush,
        common: 0.7,
        tallest: 2.4,
        strain: ("ringed goblet", "witch's hood"),
        hues: [5, 1, 3],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep ear",
        on: Stand::Deep,
        storey: Storey::Brush,
        common: 0.7,
        tallest: 2.4,
        strain: ("ringed ear", "folded wing"),
        hues: [6, 2, 3],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep comb",
        on: Stand::Deep,
        storey: Storey::Brush,
        common: 0.6,
        tallest: 1.9,
        strain: ("comb", "ringed ear"),
        hues: [6, 1, 3],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep graspers",
        on: Stand::Deep,
        storey: Storey::Brush,
        common: 0.7,
        tallest: 1.8,
        strain: ("graspers", "cage"),
        hues: [5, 6, 7],
        reach: 1.0,
        ..CAP
    },
    Kind {
        name: "deep embers",
        on: Stand::Deep,
        storey: Storey::Herb,
        common: 1.0,
        tallest: 0.5,
        strain: ("ember eggs", "pale candle"),
        hues: [3, 0, 4],
        reach: 0.4,
        ..CAP
    },
    Kind {
        name: "deep jelly",
        on: Stand::Deep,
        storey: Storey::Herb,
        common: 0.7,
        tallest: 0.4,
        strain: ("jelly", "earth star"),
        hues: [6, 3, 7],
        reach: 0.4,
        ..CAP
    },
    Kind {
        name: "deep candles",
        on: Stand::Deep,
        storey: Storey::Herb,
        common: 0.8,
        tallest: 0.7,
        strain: ("pale candle", "bride"),
        hues: [0, 1, 8],
        reach: 0.4,
        ..CAP
    },
    Kind {
        name: "deep shelf",
        on: Stand::Deep,
        storey: Storey::Under,
        common: 1.0,
        tallest: 0.55,
        strain: ("rippled shelf", "rippled shelf"),
        hues: [6, 1, 5],
        reach: 0.4,
        ..CAP
    },
    Kind {
        name: "deep steps",
        on: Stand::Deep,
        storey: Storey::Under,
        common: 0.8,
        tallest: 0.45,
        strain: ("rippled shelf", "bracket shelf"),
        hues: [3, 4, 0],
        reach: 0.4,
        ..CAP
    },
    // ---- Of ages that are over, where the world still has a place like theirs
    // (`docs/research/biomes.md`).
    // The coal swamps: straight clubmoss trees that fork only at the very top,
    // in a bark of scales; and horsetails as tall as birches.
    Kind {
        name: "scale tree",
        on: Stand::Marsh,
        feet: Feet::Wading,
        warmth: [15.0, 19.0, 998.0, 999.0],
        common: 0.34,
        tallest: 36.0,
        slender: 34.0,
        crown: (0.13, 0.09, 0.90),
        bend: 0.03,
        leaf: Picture::Tuft,
        spray: 2.2,
        hang: 0.25,
        foliage: [0.62, 0.92, 0.50],
        bark: [0.092, 0.082, 0.058],
        skin: Bark::of(Skin::Plated, 0.30, 0.34, 1.0),
        ..TREE
    },
    Kind {
        name: "great horsetail",
        on: Stand::Marsh,
        feet: Feet::Wading,
        build: Build::Whorled,
        warmth: [10.0, 14.0, 998.0, 999.0],
        common: 0.26,
        tallest: 13.0,
        slender: 46.0,
        crown: (0.15, 0.40, 0.56),
        leaf: Picture::Needle,
        spray: 1.1,
        foliage: [0.80, 1.05, 0.55],
        bark: [0.060, 0.088, 0.040],
        skin: Bark::of(Skin::Fibrous, 0.24, 1.2, 0.8),
        ..TREE
    },
    // The steppe of the mammoths: cold and dry, and yet thick with grass and herbs.
    Kind {
        name: "cold steppe grass",
        warmth: [-17.0, -11.0, 2.0, 7.0],
        rain: [0.10, 0.15, 0.36, 0.46],
        shade: SUN,
        common: 0.80,
        tallest: 0.42,
        foliage: [1.25, 1.05, 0.62],
        ..GRASS
    },
    Kind {
        name: "silver sage",
        warmth: [-15.0, -10.0, 3.0, 8.0],
        rain: [0.09, 0.14, 0.32, 0.42],
        shade: SUN,
        common: 0.42,
        tallest: 0.38,
        foliage: [1.10, 1.22, 1.12],
        bark: [0.10, 0.09, 0.075],
        ..BUSH
    },
    Kind {
        name: "pasqueflower",
        warmth: [-13.0, -8.0, 4.0, 9.0],
        rain: [0.13, 0.19, 0.40, 0.52],
        shade: SUN,
        common: 0.07,
        tallest: 0.22,
        crown: (0.6, 0.45, 0.5),
        bloom: ([0.42, 0.24, 0.62], 1.0),
        flower: Picture::Bloom,
        ..HERB
    },
    // Before there were trees this stood on land: bare columns as high as a
    // house, that lived on no light.
    Kind {
        name: "bare column",
        on: Stand::Before,
        warmth: [-14.0, -9.0, 5.0, 9.0],
        common: 1.0,
        tallest: 8.0,
        strain: ("bare trunk", "bare trunk"),
        paint: Some(([0.150, 0.112, 0.078], [0.128, 0.096, 0.068])),
        reach: 0.6,
        ..CAP
    },
    // ---- More trees, so that no wood is of one kind. The owner: "more variation
    // in our forests", and "biome variety is as important as variety within
    // biomes." Each has a place of its own on the slope, in the damp or the dry,
    // in the light of a gap or in deep shade, so that they sort themselves
    // (`docs/research/biome-variety.md`). (Added at the end: the numbers of
    // the kinds before them stay.)
    //
    // Cold and cool woods. Light crowns among dark ones.
    Kind {
        name: "birch",
        dense: 0.8,
        warmth: [-9.5, -6.0, 10.0, 14.0],
        rain: [0.32, 0.42, 998.0, 999.0],
        common: 0.8,
        tallest: 22.0,
        slender: 78.0,
        crown: (0.15, 0.30, 0.66),
        bend: 0.10,
        spray: 1.5,
        hang: 0.5,
        foliage: [1.12, 1.20, 0.72],
        bark: [0.400, 0.390, 0.360],
        skin: Bark {
            young: Some([0.520, 0.510, 0.480]),
            ..Bark::of(Skin::Plated, 0.45, 0.50, 0.35)
        },
        ..TREE
    },
    Kind {
        name: "larch",
        build: Build::Whorled,
        warmth: [-11.5, -9.0, 3.0, 7.0],
        rain: [0.28, 0.38, 998.0, 999.0],
        lie: [0.40, 0.60, 998.0, 999.0],
        common: 0.8,
        tallest: 30.0,
        slender: 62.0,
        crown: (0.18, 0.30, 0.62),
        leaf: Picture::Tuft,
        spray: 2.2,
        hang: 0.3,
        foliage: [1.10, 1.14, 0.66],
        bark: [0.130, 0.090, 0.066],
        skin: Bark::of(Skin::Plated, 0.80, 1.3, 0.9),
        ..TREE
    },
    Kind {
        name: "fir",
        build: Build::Whorled,
        warmth: [-6.0, -3.0, 9.0, 13.0],
        rain: [0.50, 0.62, 998.0, 999.0],
        lie: [-999.0, -998.0, 0.60, 0.80],
        common: 0.8,
        tallest: 50.0,
        slender: 70.0,
        crown: (0.12, 0.42, 0.55),
        leaf: Picture::Needle,
        spray: 3.0,
        foliage: [0.52, 0.72, 0.68],
        bark: [0.105, 0.100, 0.095],
        skin: Bark::of(Skin::Plated, 0.40, 0.55, 0.5),
        ..TREE
    },
    Kind {
        name: "beech",
        dense: 0.62,
        warmth: [4.0, 7.0, 13.0, 16.0],
        rain: [0.50, 0.60, 998.0, 999.0],
        lie: [0.18, 0.34, 0.76, 0.92],
        tallest: 36.0,
        slender: 55.0,
        crown: (0.26, 0.25, 0.72),
        bend: 0.07,
        foliage: [0.82, 1.10, 0.66],
        bark: [0.200, 0.200, 0.190],
        skin: Bark::of(Skin::Plated, 0.30, 0.45, 0.25),
        ..TREE
    },
    Kind {
        name: "maple",
        dense: 0.58,
        warmth: [3.0, 6.0, 15.0, 19.0],
        rain: [0.44, 0.54, 998.0, 999.0],
        common: 0.6,
        tallest: 28.0,
        slender: 38.0,
        crown: (0.30, 0.24, 0.74),
        bend: 0.13,
        foliage: [1.08, 1.02, 0.56],
        bark: [0.120, 0.105, 0.090],
        skin: Bark::of(Skin::Furrowed, 0.60, 1.0, 0.8),
        ..TREE
    },
    // Warm dry country.
    Kind {
        name: "cypress",
        build: Build::Whorled,
        warmth: [10.0, 13.0, 22.0, 26.0],
        rain: [0.22, 0.30, 0.52, 0.64],
        common: 0.5,
        tallest: 24.0,
        slender: 50.0,
        crown: (0.07, 0.45, 0.55),
        leaf: Picture::Needle,
        spray: 1.6,
        foliage: [0.50, 0.70, 0.62],
        bark: [0.130, 0.105, 0.085],
        skin: Bark::of(Skin::Fibrous, 0.70, 1.8, 0.7),
        ..TREE
    },
    Kind {
        name: "gum tree",
        dense: 0.55,
        warmth: [12.0, 15.0, 24.0, 28.0],
        rain: [0.28, 0.38, 0.62, 0.76],
        common: 0.7,
        tallest: 45.0,
        slender: 65.0,
        crown: (0.20, 0.12, 0.86),
        bend: 0.12,
        leaf: Picture::Hanging,
        spray: 2.4,
        hang: 0.7,
        foliage: [0.78, 0.94, 0.84],
        bark: [0.300, 0.280, 0.240],
        skin: Bark {
            young: Some([0.420, 0.400, 0.350]),
            ..Bark::of(Skin::Fibrous, 0.50, 2.4, 0.3)
        },
        ..TREE
    },
    Kind {
        name: "bottle tree",
        dense: 0.28,
        warmth: [20.0, 23.0, 998.0, 999.0],
        rain: [0.16, 0.24, 0.42, 0.55],
        common: 0.3,
        tallest: 16.0,
        slender: 14.0,
        crown: (0.44, 0.10, 0.90),
        bend: 0.08,
        leaf: Picture::Feather,
        spray: 2.2,
        foliage: [0.90, 0.98, 0.56],
        bark: [0.210, 0.170, 0.150],
        skin: Bark::of(Skin::Plated, 0.40, 0.9, 0.3),
        trunk: Trunk {
            swell: 0.8,
            at: 0.22,
            thorns: 0.0,
        },
        ..TREE
    },
    // Hot wet woods: one that stands over all the rest, one of many stems
    // in the damp, a dark one of the ridges, and one that comes first where
    // light gets in.
    Kind {
        name: "kapok",
        dense: 0.34,
        warmth: [18.0, 21.5, 998.0, 999.0],
        rain: [0.55, 0.68, 998.0, 999.0],
        common: 0.25,
        tallest: 56.0,
        slender: 30.0,
        crown: (0.34, 0.10, 0.90),
        bend: 0.08,
        leaf: Picture::Feather,
        spray: 3.0,
        foliage: [0.92, 1.06, 0.62],
        bark: [0.200, 0.190, 0.170],
        skin: Bark::of(Skin::Plated, 0.50, 1.2, 0.3),
        trunk: Trunk {
            swell: 0.7,
            at: 0.04,
            thorns: 0.3,
        },
        ..TREE
    },
    Kind {
        name: "strangler fig",
        dense: 0.3,
        warmth: [17.0, 20.0, 998.0, 999.0],
        rain: [0.50, 0.62, 998.0, 999.0],
        lie: [-999.0, -998.0, 0.45, 0.65],
        common: 0.4,
        tallest: 28.0,
        slender: 18.0,
        stems: 2,
        crown: (0.32, 0.22, 0.72),
        bend: 0.22,
        leaf: Picture::Thick,
        spray: 2.0,
        foliage: [0.70, 0.96, 0.60],
        bark: [0.130, 0.115, 0.100],
        skin: Bark::of(Skin::Fibrous, 0.50, 1.6, 0.5),
        ..TREE
    },
    Kind {
        name: "ironwood",
        dense: 0.68,
        warmth: [16.0, 19.5, 998.0, 999.0],
        rain: [0.44, 0.56, 998.0, 999.0],
        lie: [0.40, 0.60, 998.0, 999.0],
        common: 0.8,
        tallest: 32.0,
        slender: 50.0,
        crown: (0.20, 0.30, 0.66),
        bend: 0.05,
        leaf: Picture::Thick,
        spray: 1.8,
        foliage: [0.55, 0.78, 0.50],
        bark: [0.085, 0.070, 0.060],
        skin: Bark::of(Skin::Furrowed, 0.70, 1.1, 0.9),
        ..TREE
    },
    Kind {
        name: "trumpet tree",
        dense: 0.4,
        warmth: [17.0, 20.0, 998.0, 999.0],
        rain: [0.48, 0.58, 998.0, 999.0],
        common: 0.5,
        tallest: 18.0,
        slender: 72.0,
        crown: (0.30, 0.08, 0.92),
        bend: 0.06,
        leaf: Picture::Large,
        spray: 2.6,
        foliage: [1.16, 1.22, 0.80],
        bark: [0.260, 0.250, 0.220],
        skin: Bark::of(Skin::Plated, 0.30, 0.6, 0.2),
        ..TREE
    },
    // ---- Dead wood. Laid by `deadwood.rs`; shapes in `flora/dead.rs`. For a
    // lying piece `tallest` is its usual length; its thickness follows from
    // `slender`. (A fallen trunk is shorter than the tree was: the top broke.)
    Kind {
        name: "windfall",
        build: Build::Log,
        dead: Dead::Windfall,
        tallest: 13.0,
        slender: 23.0,
        bark: [0.100, 0.082, 0.064],
        foliage: [1.05, 0.80, 0.50],
        ..DEAD
    },
    Kind {
        name: "mossed trunk",
        build: Build::Log,
        dead: Dead::Mossed,
        tallest: 12.0,
        slender: 19.0,
        ..DEAD
    },
    Kind {
        name: "crumbling trunk",
        build: Build::Log,
        dead: Dead::Crumbling,
        tallest: 9.0,
        slender: 15.0,
        bark: [0.062, 0.046, 0.034],
        ..DEAD
    },
    Kind {
        name: "hollow trunk",
        build: Build::Log,
        dead: Dead::Hollow,
        tallest: 7.0,
        slender: 6.5,
        ..DEAD
    },
    Kind {
        name: "great fallen trunk",
        build: Build::Log,
        dead: Dead::Great,
        tallest: 17.0,
        slender: 13.0,
        ..DEAD
    },
    Kind {
        name: "fallen limb",
        build: Build::Log,
        dead: Dead::Branch,
        tallest: 4.5,
        slender: 30.0,
        bark: [0.100, 0.082, 0.064],
        foliage: [1.05, 0.80, 0.50],
        reach: 0.3,
        ..DEAD
    },
    Kind {
        name: "mossed limb",
        build: Build::Log,
        dead: Dead::MossedBranch,
        tallest: 4.0,
        slender: 24.0,
        reach: 0.3,
        ..DEAD
    },
    Kind {
        name: "root plate",
        build: Build::Log,
        dead: Dead::RootPlate,
        tallest: 3.6,
        slender: 8.0,
        ..DEAD
    },
    Kind {
        name: "broken stem",
        dead: Dead::Snag,
        tallest: 6.0,
        slender: 10.0,
        bark: [0.095, 0.085, 0.075],
        ..DEAD
    },
    Kind {
        name: "stump",
        dead: Dead::Stump,
        tallest: 0.9,
        slender: 1.15,
        bark: [0.100, 0.082, 0.064],
        reach: 0.3,
        ..DEAD
    },
    Kind {
        name: "mossed stump",
        dead: Dead::MossedStump,
        tallest: 1.0,
        slender: 1.05,
        reach: 0.3,
        ..DEAD
    },
    Kind {
        name: "stump mound",
        dead: Dead::Mound,
        tallest: 0.7,
        slender: 0.62,
        reach: 0.3,
        ..DEAD
    },
    Kind {
        name: "hollow stem",
        dead: Dead::HollowSnag,
        tallest: 4.5,
        slender: 4.2,
        ..DEAD
    },
    Kind {
        name: "hollow in a trunk",
        build: Build::Log,
        dead: Dead::Niche,
        tallest: 0.9,
        slender: 8.0,
        reach: 0.3,
        ..DEAD
    },
    Kind {
        name: "charred stem",
        dead: Dead::CharredSnag,
        tallest: 9.0,
        slender: 17.0,
        bark: [0.020, 0.018, 0.017],
        skin: Bark::of(Skin::Plated, 0.9, 1.4, 0.9),
        ..DEAD
    },
    Kind {
        name: "charred trunk",
        build: Build::Log,
        dead: Dead::CharredTrunk,
        tallest: 11.0,
        slender: 22.0,
        bark: [0.020, 0.018, 0.017],
        skin: Bark::of(Skin::Plated, 0.9, 1.4, 0.9),
        ..DEAD
    },
    // ---- What beasts build. Laid by `homes.rs`; shapes in `flora/homes.rs`.
    // `tallest` is its usual height, its width follows from `slender`.
    Kind {
        name: "ant hill",
        home: Home::AntHill,
        tallest: 1.0,
        slender: 0.55,
        bark: [0.110, 0.075, 0.045],
        ..HOME
    },
    Kind {
        name: "termite spire",
        home: Home::Spire,
        tallest: 3.5,
        slender: 2.6,
        bark: [0.200, 0.105, 0.060],
        reach: 0.7,
        ..HOME
    },
    Kind {
        name: "termite turret",
        home: Home::Turret,
        tallest: 1.2,
        slender: 1.9,
        bark: [0.200, 0.105, 0.060],
        ..HOME
    },
    Kind {
        name: "termite dome",
        home: Home::Dome,
        tallest: 1.1,
        slender: 0.9,
        bark: [0.150, 0.100, 0.070],
        ..HOME
    },
    Kind {
        name: "mole hill",
        home: Home::MoleHill,
        tallest: 0.25,
        slender: 0.42,
        bark: [0.050, 0.040, 0.030],
        reach: 0.2,
        ..HOME
    },
    Kind {
        name: "wild combs",
        home: Home::Combs,
        tallest: 0.7,
        slender: 0.6,
        // (Not the wax is seen but the bees that cover it.)
        bark: [0.200, 0.108, 0.042],
        reach: 0.3,
        ..HOME
    },
    Kind {
        name: "reed nest",
        home: Home::ReedNest,
        tallest: 0.35,
        slender: 0.30,
        bark: [0.300, 0.250, 0.120],
        reach: 0.3,
        ..HOME
    },
    Kind {
        name: "stick nest",
        home: Home::StickNest,
        tallest: 0.6,
        slender: 0.38,
        bark: [0.100, 0.080, 0.060],
        ..HOME
    },
    Kind {
        name: "bees' hole",
        home: Home::BeeHole,
        tallest: 0.35,
        slender: 0.8,
        // (Bare wood, worn smooth by their feet.)
        bark: [0.300, 0.215, 0.140],
        reach: 0.3,
        ..HOME
    },
];

/// One corner of a shape. A plant is one unit tall and stands on the origin.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: [f32; 3],
    /// Below 0.5: wood; tenths say which bark, the rest how deep (see
    /// `bark.rs`). From 1 to 2: a solid mass. From 3 to 4: a card of foliage,
    /// cut out by the leaf texture. From 5 to 6: a card of blossom. From 7
    /// to 8: a card of a climber, there only on plants that carry one. The
    /// fraction tells one from the next.
    pub part: f32,
    /// Where in the leaf texture, for a card; on wood, where in the picture
    /// of its bark, which repeats.
    pub on_card: [f32; 2],
    /// Wood and blossom: its colour; below zero, the colour of its ground.
    /// Foliage: a tint on the colour its cover has from far.
    pub tint: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u16>,
    /// Dead wood: the lines that its beams are built on, middle and half the
    /// thickness from place to place; and how much of their height is left.
    /// One can stand on these (`trunks::Standing::floor`).
    pub deck: Vec<Vec<(Vec3, f32)>>,
    pub flat: f32,
    /// A grown tree: the straight runs of its limbs, middle and half the
    /// thickness at either end. What hangs in a tree hangs on these.
    pub boughs: Vec<[(Vec3, f32); 2]>,
    /// The tint that corners get as they are made.
    tint: [f32; 3],
    /// The bark that wood gets as it is made.
    skin: Wood,
}

/// How bark lies on a shape that is one unit tall.
#[derive(Clone, Copy, Debug)]
struct Wood {
    bark: Bark,
    /// Metres to the unit, and half the thickness of a grown trunk, in units.
    metres: f32,
    stout: f32,
}

impl Default for Wood {
    fn default() -> Self {
        Self {
            bark: Bark::NONE,
            metres: 1.0,
            stout: 1.0,
        }
    }
}

impl Wood {
    fn of(kind: &Kind) -> Self {
        Self {
            bark: kind.skin,
            // Most trees stand at about four fifths of the tallest.
            metres: kind.tallest * 0.8,
            stout: 0.5 / kind.slender,
        }
    }

    /// How often the picture goes around a limb: a whole number, or it
    /// would not close.
    fn around(&self, thick: f32) -> f32 {
        let girth = std::f32::consts::TAU * thick * self.metres;
        (girth / self.bark.wide).round().max(1.0)
    }

    /// How far the picture runs along a length, for a limb it goes around so
    /// often: on thin limbs its figures are smaller, as on young wood.
    fn along(&self, length: f32, thick: f32) -> f32 {
        let girth = std::f32::consts::TAU * thick * self.metres;
        let size = (girth / self.around(thick) / self.bark.wide).min(1.0);
        length * self.metres / (self.bark.long * size.max(0.05))
    }

    /// What a corner of wood carries: old, thick wood is torn deep, young
    /// limbs are nearly smooth.
    fn part(&self, thick: f32) -> f32 {
        self.bark
            .packed((thick / self.stout).sqrt().clamp(0.25, 1.0))
    }

    /// Its colour at a height, where the kind's bark changes with age.
    fn tint(&self, old: [f32; 3], height: f32) -> [f32; 3] {
        let Some(young) = self.bark.young else {
            return old;
        };
        let t = ((height - 0.28) / 0.30).clamp(0.0, 1.0);
        std::array::from_fn(|c| old[c] + (young[c] - old[c]) * t)
    }
}

/// A variant of a kind in its two forms: the full plant for near, and a
/// simplified one with the same outline for the middle distance.
#[derive(Clone, Debug)]
pub struct Variant {
    pub full: Shape,
    pub simple: Shape,
    /// A grown tree: the twigs between its limbs and its leaves, drawn along
    /// with the full shape. They are apart, for they are nothing to climb or to
    /// bump into.
    pub twigs: Shape,
    /// Its roots under the ground, in the same measure, for whoever asks.
    /// The world does not: its ground hides them.
    pub under: Shape,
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
    /// Its row of the ground table, which gives its colours from far, or
    /// [`OPEN_GROUND`].
    pub row: u8,
    /// Warmth at its height in degrees, and rain: for its colours.
    pub warmth: f32,
    pub rain: f32,
    /// From 0 to 1: tells it from its neighbours.
    pub tint: f32,
    /// A climber grows up its trunk.
    pub clad: bool,
    /// A tuft of the far layer of grass: drawn wide, and only from some
    /// way off, where single tufts can no longer be told apart.
    pub far: bool,
    /// The colour of the rock it is of, if it is a loose rock
    /// (`boulders::packed`); else noughts.
    pub stone: [u8; 4],
}

impl Plant {
    /// How far it is drawn, as a share of the distance that trees are.
    pub fn reach(&self) -> f32 {
        if self.far {
            return FAR_REACH;
        }
        let kind = self.kind();
        if kind.build == Build::Stone {
            kind.reach.max(crate::boulders::seen_for(self.height))
        } else {
            kind.reach
        }
    }

    pub fn kind(&self) -> &'static Kind {
        &KINDS[self.shape as usize / VARIANTS]
    }
}

impl Kind {
    /// Whether no wind bends it: stone, and wood that is dead and down.
    pub fn stiff(&self) -> bool {
        self.dead != Dead::No
            || matches!(
                self.build,
                Build::Stone | Build::Drip | Build::Crystal | Build::Home
            )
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

    /// An empty shape of this kind's wood.
    fn wooden(kind: &Kind) -> Self {
        Self {
            tint: kind.bark,
            skin: Wood::of(kind),
            ..Self::default()
        }
    }

    /// A ring of corners around a limb. The first stands twice, where the
    /// picture of the bark begins and ends.
    #[allow(clippy::too_many_arguments)]
    fn ring(
        &mut self,
        at: Vec3,
        along: Vec3,
        side: Vec3,
        thick: f32,
        sides: u16,
        around: f32,
        up: f32,
    ) -> Vec<u16> {
        let part = self.skin.part(thick);
        let tint = self.skin.tint(self.tint, at.y);
        (0..=sides)
            .map(|n| {
                let turn = f32::from(n) / f32::from(sides);
                let out = Quat::from_axis_angle(along, std::f32::consts::TAU * turn) * side;
                let corner = self.corner(at + out * thick, part);
                let made = self.corners.last_mut().expect("made just now");
                made.on_card = [turn * around, up];
                if tint[0] >= 0.0 {
                    made.tint = tint;
                }
                corner
            })
            .collect()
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
    /// of nothing at `b` closes it to a point. `part` 0: wood, in the bark of
    /// the kind; above that, what its corners carry instead (see `Corner`).
    fn stem(&mut self, a: Vec3, b: Vec3, thick: (f32, f32), sides: u16, part: f32) {
        let along = (b - a).normalize_or(Vec3::Y);
        let side = along.any_orthonormal_vector();
        let middle = (thick.0 + thick.1) * 0.5;
        let around = self.skin.around(middle);
        let start = self.skin.along(a.y, middle);
        let end = start + self.skin.along((b - a).length(), middle);
        let first = self.corners.len();
        let low = self.ring(a, along, side, thick.0, sides, around, start);
        let inside = (a + b) * 0.5;
        if thick.1 <= 0.0 {
            let end = self.skin.part(0.0);
            let tip = self.corner(b, end);
            for k in 0..sides as usize {
                self.triangle(low[k], low[k + 1], tip, inside);
            }
        } else {
            let high = self.ring(b, along, side, thick.1, sides, around, end);
            for k in 0..sides as usize {
                self.triangle(low[k], low[k + 1], high[k + 1], inside);
                self.triangle(low[k], high[k + 1], high[k], inside);
            }
        }
        if part > 0.0 {
            // No wood: no bark, and one colour all the way up.
            for corner in &mut self.corners[first..] {
                corner.part = part;
                corner.on_card = [0.0; 2];
                corner.tint = self.tint;
            }
        }
    }

    /// A stem that bows: from `a` to `b` through two places between, set
    /// aside by `bend`, which is the share of its length it may stray.
    fn bowed(
        &mut self,
        a: Vec3,
        b: Vec3,
        thick: (f32, f32),
        sides: u16,
        bend: f32,
        dice: &mut Dice,
    ) {
        let along = b - a;
        let side = along.any_orthonormal_vector();
        let other = along.normalize_or(Vec3::Y).cross(side);
        let turn = dice.between(0.0, std::f32::consts::TAU);
        let aside = (side * turn.cos() + other * turn.sin()) * along.length() * bend;
        // One way first, then back past the line: a stem sways as it grows.
        let sway = dice.between(-0.5, 0.2);
        self.limb(
            &[
                (a, thick.0),
                (
                    a + along * 0.35 + aside,
                    thick.0 + (thick.1 - thick.0) * 0.35,
                ),
                (
                    a + along * 0.7 + aside * sway,
                    thick.0 + (thick.1 - thick.0) * 0.7,
                ),
                (b, thick.1),
            ],
            sides,
        );
    }

    /// A limb: one unbroken skin through a row of places, so thick at each.
    /// Rings of corners are carried along the limb without twisting, so that
    /// it has no seams where it bends.
    fn limb(&mut self, places: &[(Vec3, f32)], sides: u16) {
        let mut side = Vec3::X;
        let mut last: Vec<u16> = Vec::new();
        // The picture goes around as often as fits the limb's middle. Where
        // the limb is thicker its figures are wider, as on a real foot.
        let middle = places[places.len() / 2].1;
        let around = self.skin.around(middle);
        let mut up = self.skin.along(places[0].0.y, middle);
        for k in 0..places.len() {
            let before = places[k.saturating_sub(1)].0;
            let after = places[(k + 1).min(places.len() - 1)].0;
            let along = (after - before).normalize_or(Vec3::Y);
            side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
            let (at, thick) = places[k];
            up += self.skin.along((at - before).length(), middle);
            let ring = self.ring(at, along, side, thick, sides, around, up);
            if !last.is_empty() {
                let inside = (at + places[k - 1].0) * 0.5;
                for n in 0..sides as usize {
                    self.triangle(last[n], last[n + 1], ring[n + 1], inside);
                    self.triangle(last[n], ring[n + 1], ring[n], inside);
                }
            }
            last = ring;
        }
    }

    /// A flat slip of wood along so many places, for what is too thin to be seen
    /// round. At its end it closes to a point, if it is to.
    fn slip(&mut self, places: &[(Vec3, f32)], pointed: bool) {
        let mut last: Option<[u16; 2]> = None;
        let mut up = 0.0;
        for k in 0..places.len() {
            let (at, thick) = places[k];
            let before = places[k.saturating_sub(1)].0;
            let after = places[(k + 1).min(places.len() - 1)].0;
            let along = (after - before).normalize_or(Vec3::Y);
            // (Lying: it is mostly seen from below, or from above.)
            let side = along
                .cross(Vec3::Y)
                .normalize_or(along.any_orthonormal_vector());
            up += self.skin.along((at - before).length(), thick);
            let part = self.skin.part(thick);
            let mut corner = |across: f32| {
                let k = self.corner(at + side * across * thick, part);
                self.corners[usize::from(k)].on_card = [0.5 + 0.5 * across, up];
                k
            };
            let ends = pointed && k + 1 == places.len();
            let here = if ends {
                let k = corner(0.0);
                [k, k]
            } else {
                [corner(-1.0), corner(1.0)]
            };
            if let Some([a, b]) = last {
                self.triangles.extend([a, b, here[1]]);
                if !ends {
                    self.triangles.extend([a, here[1], here[0]]);
                }
            }
            last = Some(here);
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

    /// Puts another shape to it, after its own corners and triangles.
    pub fn add(&mut self, other: &Shape) {
        let first = self.corners.len() as u16;
        self.corners.extend(&other.corners);
        self.triangles
            .extend(other.triangles.iter().map(|i| i + first));
        self.boughs.extend(&other.boughs);
    }

    /// Scales the shape to stand one unit tall. Tells how tall it was.
    fn stand_one_unit_tall(&mut self) -> f32 {
        let top = self.corners.iter().map(|c| c.at[1]).fold(0.0, f32::max);
        self.shrink(top);
        top
    }

    /// Makes it so many times smaller.
    fn shrink(&mut self, top: f32) {
        for c in &mut self.corners {
            c.at = (Vec3::from(c.at) / top).to_array();
        }
        for (at, thick) in self.deck.iter_mut().flatten() {
            (*at, *thick) = (*at / top, *thick / top);
        }
        for (at, thick) in self.boughs.iter_mut().flatten() {
            (*at, *thick) = (*at / top, *thick / top);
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

/// One stem of a tree that is grown, in full and simplified, and its twigs.
fn grown(kind: &Kind, habit: &Habit, dice: &mut Dice) -> (Shape, Shape, Shape) {
    let joints = colonise(habit, dice);
    let mut full = Shape::wooden(kind);
    let mut simple = Shape::wooden(kind);
    // The foot of a tree spreads into its roots.
    let odd = kind.trunk;
    let lift = kind.roots.stand * 0.2;
    let flare = |at: Vec3| {
        // Only the trunk swells, not a bough that passes the same height.
        let swell = if odd.swell > 0.0 && at.x.hypot(at.z) < 0.1 {
            odd.swollen(at.y, habit.stout)
        } else {
            1.0
        };
        // A bottle is widest above its foot: the more it swells, the less
        // it spreads at the ground.
        (1.0 + (1.0 - odd.swell) * (-at.y / 0.022).exp()) * swell
    };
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
    let mut tips: Vec<(usize, Vec3)> = Vec::new();
    // Joints that the skin of no limb reaches.
    let mut fine = vec![false; joints.len()];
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
            let mut reached = start;
            for pair in run.windows(2).skip(1) {
                let (here, next) = (joints[pair[0]], joints[pair[1]]);
                let turned = (next.at - here.at).normalize_or(heading);
                since += 1;
                if here.thick < thinnest {
                    break;
                }
                // A swelling needs corners to show.
                let swells = odd.swell > 0.0 && here.at.y < odd.at + 0.3;
                if since >= 3 || swells || turned.dot(heading) < 0.94 {
                    places.push((here.at, here.thick * flare(here.at)));
                    reached = pair[0];
                    heading = turned;
                    since = 0;
                }
            }
            if joints[end].thick >= thinnest {
                places.push((joints[end].at, joints[end].thick * flare(joints[end].at)));
                reached = end;
            }
            for &k in run.iter().rev().take_while(|&&k| k != reached) {
                fine[k] = true;
            }
            if places.len() >= 2 {
                let sides = if joints[start].thick > 0.7 * habit.stout {
                    6
                } else if joints[start].thick > 0.4 * habit.stout {
                    4
                } else {
                    3
                };
                // A trunk that stands on its roots begins above the ground.
                if start == 0 && lift > 0.0 {
                    let (low, thick) = places[0];
                    places.retain(|p| p.0.y > lift);
                    places.insert(0, (Vec3::new(low.x, lift, low.z), thick * 0.6));
                }
                if places.len() >= 2 {
                    full.limb(&places, sides);
                    full.boughs
                        .extend(places.windows(2).map(|pair| [pair[0], pair[1]]));
                }
            }
            if branches[end].is_empty() {
                let before = joints[joints[end].parent].at;
                tips.push((end, (joints[end].at - before).normalize_or(Vec3::Y)));
            }
            starts.push(end);
        }
    }
    if odd.thorns > 0.0 {
        // Thorns up the trunk, to where it forks.
        let ink = full.tint;
        full.tint = kind.bark.map(|c| c.max(0.0) * 0.6 + 0.22);
        let count = (odd.thorns * 36.0) as usize;
        let top = joints[fork].at.y.max(0.1);
        let mut at = 0;
        for k in 0..count {
            let high = 0.03 + (top - 0.03) * k as f32 / count as f32;
            while at != fork && joints[at].at.y < high {
                at = branches[at][0];
            }
            let turn = 2.4 * k as f32 + dice.between(-0.5, 0.5);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let through = joints[at].thick * flare(joints[at].at);
            let long = (through * 0.9).clamp(0.008, 0.035);
            let base = joints[at].at + out * through * 0.85;
            full.stem(
                base,
                base + (out + Vec3::Y * 0.25) * long,
                (long * 0.22, 0.0),
                3,
                0.0,
            );
        }
        full.tint = ink;
    }
    if !kind.bare && kind.storey != Storey::Under {
        // A climber up the trunk, drawn only on trees that carry one.
        let ink = full.tint;
        full.tint = [0.58, 0.80, 0.55];
        let long = 1.1 / (kind.tallest * 0.8);
        let mut at = 0;
        for k in 0..12 {
            let high = 0.012 + 0.020 * k as f32;
            while at != fork && joints[at].at.y < high {
                at = branches[at][0];
            }
            let turn = 2.4 * k as f32 + dice.between(-0.4, 0.4);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let size = long * dice.between(0.8, 1.1);
            full.card(
                joints[at].at + out * joints[at].thick * flare(joints[at].at) * 0.8,
                Vec3::Y * size * 0.9 + out * size * 0.3,
                out.cross(Vec3::Y) * size,
                Picture::Vine,
                7.0,
                dice,
            );
        }
        full.tint = ink;
    }
    let through = joints[0].thick;
    if lift > 0.0 {
        // The legs it stands on: thick, arched, with a hollow between.
        let legs = 5 + (kind.roots.stand * 3.0) as usize;
        let first = dice.between(0.0, std::f32::consts::TAU);
        for k in 0..legs {
            let angle =
                first + std::f32::consts::TAU * k as f32 / legs as f32 + dice.between(-0.3, 0.3);
            let out = Vec3::new(angle.cos(), 0.0, angle.sin());
            let reach = through * 3.0 + lift * dice.between(0.7, 1.2);
            // Thick enough to carry it, however slender the trunk.
            let leg = (through * 0.75).max(lift * 0.09);
            full.limb(
                &[
                    (out * through * 0.5 + Vec3::Y * lift * 1.15, leg),
                    (out * reach * 0.6 + Vec3::Y * lift * 0.7, leg * 0.8),
                    (out * reach - Vec3::Y * 0.01, leg * 0.56),
                ],
                5,
            );
        }
    }
    if kind.roots.hang > 0.0 {
        // Roots let down from the boughs. Those that reach the ground
        // thicken into props; the rest hang.
        let hang = kind.roots.hang;
        let boughs: Vec<usize> = (0..joints.len())
            .filter(|&k| {
                let at = joints[k].at;
                at.y > 0.25 && at.y < 0.75 && at.x.hypot(at.z) > 0.07 && joints[k].thick >= thinnest
            })
            .collect();
        if !boughs.is_empty() {
            let props = (hang * 7.0) as usize;
            for n in 0..props + (hang * 12.0) as usize {
                let from =
                    joints[boughs[(dice.roll() * boughs.len() as f32) as usize % boughs.len()]];
                let sway = Vec3::new(dice.between(-0.02, 0.02), 0.0, dice.between(-0.02, 0.02));
                if n < props {
                    let thick = (from.thick * 0.6).max(through * 0.25);
                    full.limb(
                        &[
                            (from.at, thick * 0.7),
                            (from.at * Vec3::new(1.0, 0.5, 1.0) + sway, thick),
                            (
                                from.at * Vec3::new(1.0, 0.0, 1.0) - Vec3::Y * 0.01,
                                thick * 1.3,
                            ),
                        ],
                        4,
                    );
                } else {
                    let end = from.at * Vec3::new(1.0, dice.between(0.25, 0.8), 1.0) + sway;
                    full.stem(from.at, end, (through * 0.1, 0.0), 3, 0.0);
                }
            }
        }
    }
    {
        // By chance, and more often on a thick trunk: a hollow, and knots.
        // Their dice are apart, so that the tree is the same without them.
        let mut chance = Dice(dice.0 ^ 0x401e_b011);
        let likely = (through * 14.0).clamp(0.03, 0.6);
        let top = joints[fork].at.y.max(0.1);
        let ink = full.tint;
        let on_trunk = |chance: &mut Dice| {
            let high = chance.between(0.05, 0.85) * top;
            let mut at = 0;
            while at != fork && joints[at].at.y < high {
                at = branches[at][0];
            }
            let turn = chance.between(0.0, std::f32::consts::TAU);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            (joints[at].at, out, joints[at].thick * flare(joints[at].at))
        };
        if chance.roll() < likely {
            let (middle, out, r) = on_trunk(&mut chance);
            if middle.y > lift {
                // A hollow: a dark mouth lying on the bark.
                full.tint = [0.02, 0.015, 0.012];
                let across = out.cross(Vec3::Y) * r * 0.42;
                let centre = middle + out * r * 1.03;
                let hub = full.corner(centre, 0.0);
                let rim: Vec<u16> = (0..7)
                    .map(|k| {
                        let a = std::f32::consts::TAU * k as f32 / 7.0;
                        full.corner(centre + across * a.cos() + Vec3::Y * r * 0.7 * a.sin(), 0.0)
                    })
                    .collect();
                for k in 0..7 {
                    full.triangle(hub, rim[k], rim[(k + 1) % 7], middle);
                }
                full.tint = ink;
            }
        }
        for _ in 0..3 {
            if chance.roll() < likely {
                let (middle, out, r) = on_trunk(&mut chance);
                if middle.y > lift {
                    // A knot: a wart of wood.
                    let size = r * chance.between(0.35, 0.7);
                    let from = middle + out * (r - size * 0.3);
                    full.stem(from, from + out * size * 0.9, (size, size * 0.45), 5, 0.0);
                    full.stem(
                        from + out * size * 0.9,
                        from + out * size * 1.15,
                        (size * 0.45, 0.0),
                        5,
                        0.0,
                    );
                }
            }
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
        return (full, simple, Shape::default());
    }
    // Foliage: sprays of leaves at the ends of twigs, not closer together
    // than they need to be. Each is two cards: one lying, as the leaves of a
    // layer do, and one standing, so that the crown has body from the side.
    // On a tree whose twigs hang, both hang.
    let (middle, size) = habit.crown;
    let heart = Vec3::new(habit.lean.x, middle.y, habit.lean.z);
    let mut hung: Vec<Vec3> = Vec::new();
    let mut bears: Vec<usize> = Vec::new();
    for (tip, heading) in tips {
        let at = joints[tip].at;
        if hung.iter().any(|h| h.distance(at) < 0.5 * habit.spray) {
            continue;
        }
        hung.push(at);
        bears.push(tip);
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
    let twigs = twigs(kind, &joints, &fine, &bears, thinnest);
    (full, simple, twigs)
}

/// The twigs of a tree: from where the skin of its limbs ends to every spray of
/// leaves, along the way that they grew. (`fine`: the joints that no limb
/// reaches; `bears`: those that carry a spray.) They are many and thin, so the
/// thicker are three-sided and the last are slips, seen from both sides.
fn twigs(kind: &Kind, joints: &[Joint], fine: &[bool], bears: &[usize], thinnest: f32) -> Shape {
    let mut shape = Shape::wooden(kind);
    // Only those that lead to leaves.
    let mut leads = vec![false; joints.len()];
    for &tip in bears {
        let mut k = tip;
        while fine[k] && !leads[k] {
            leads[k] = true;
            k = joints[k].parent;
        }
    }
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); joints.len()];
    for k in (1..joints.len()).filter(|&k| leads[k]) {
        next[joints[k].parent].push(k);
    }
    for start in 0..joints.len() {
        // From a limb or a fork, to the next fork or the end.
        if leads[start] && next[start].len() == 1 {
            continue;
        }
        for &first in &next[start] {
            let mut run = vec![start, first];
            while let [on] = next[*run.last().expect("a run has joints")][..] {
                run.push(on);
            }
            // No thicker at its foot than a twig is, though it leaves a trunk.
            let thick = |k: usize| joints[k].thick.min(joints[first].thick * 1.15);
            let places: Vec<(Vec3, f32)> = (straightened(joints, &run).into_iter())
                .map(|k| (joints[k].at, thick(k)))
                .collect();
            let ends = next[run[run.len() - 1]].is_empty();
            if joints[first].thick > 0.6 * thinnest {
                shape.limb(&places, 3);
            } else {
                shape.slip(&places, ends);
            }
        }
    }
    shape
}

/// Of the joints of a run, those that are needed to keep to its way within a
/// hundredth of the tree's height.
fn straightened(joints: &[Joint], run: &[usize]) -> Vec<usize> {
    let (a, b) = (joints[run[0]].at, joints[run[run.len() - 1]].at);
    let way = b - a;
    let off = |k: usize| {
        let to = joints[k].at - a;
        let along = (to.dot(way) / way.length_squared().max(1.0e-9)).clamp(0.0, 1.0);
        (to - way * along).length()
    };
    let far = (1..run.len() - 1).max_by(|&x, &y| off(run[x]).total_cmp(&off(run[y])));
    match far {
        Some(k) if off(run[k]) > 0.013 => {
            let mut all = straightened(joints, &run[..=k]);
            all.pop();
            all.extend(straightened(joints, &run[k..]));
            all
        }
        _ => vec![run[0], run[run.len() - 1]],
    }
}

/// A tree of one straight stem with whorls of boughs that are shorter
/// and rise more towards the top.
fn whorled(kind: &Kind, dice: &mut Dice) -> (Shape, Shape) {
    let mut full = Shape::wooden(kind);
    let mut simple = Shape::wooden(kind);
    let lean = Vec3::new(dice.between(-0.03, 0.03), 0.0, dice.between(-0.03, 0.03));
    let at = |h: f32| Vec3::Y * h + lean * h * h;
    let thick = 0.5 / kind.slender * dice.between(0.9, 1.1);
    let taper = |h: f32| {
        thick
            * (1.03 - h).powf(0.8)
            * (1.0 + 0.8 * (-h / 0.03).exp())
            * kind.trunk.swollen(h, thick)
    };
    let stem: Vec<(Vec3, f32)> = (0..=6)
        .map(|k| {
            let h = k as f32 / 6.0 * 0.97;
            (at(h), taper(h))
        })
        .collect();
    full.limb(&stem, if kind.storey == Storey::Giant { 8 } else { 5 });
    if kind.trunk.thorns > 0.0 {
        let ink = full.tint;
        full.tint = kind.bark.map(|c| c.max(0.0) * 0.6 + 0.22);
        let count = (kind.trunk.thorns * 36.0) as usize;
        for k in 0..count {
            let h = 0.03 + 0.5 * k as f32 / count as f32;
            let turn = 2.4 * k as f32 + dice.between(-0.5, 0.5);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let long = (taper(h) * 0.9).clamp(0.008, 0.035);
            let base = at(h) + out * taper(h) * 0.85;
            full.stem(
                base,
                base + (out + Vec3::Y * 0.25) * long,
                (long * 0.22, 0.0),
                3,
                0.0,
            );
        }
        full.tint = ink;
    }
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

/// A tuft: blades or leaves from one foot, and flowers above them.
fn tuft(kind: &Kind, dice: &mut Dice) -> Shape {
    let mut shape = Shape::tinted(kind.foliage);
    let (wide, head, leafy) = kind.crown;
    let first = dice.between(0.0, std::f32::consts::PI);
    if kind.sod {
        // A sward (the owner: "the grass doesn't feel propper grassy like the
        // images i sent you. you make it clump together"): no middle that
        // all blades come from. Rows of them stand each on its own foot, all
        // over a square of ground that reaches into its neighbours'; each
        // row turned its own way, some taller, some leaning.
        let side = (wide * 2.0).max(1.25 / kind.tallest);
        let rows = if kind.bloom.1 > 0.0 { 5 } else { 6 };
        for k in 0..rows {
            let turn = first + 2.4 * k as f32 + dice.between(-0.5, 0.5);
            let across = Vec3::new(turn.cos(), 0.0, turn.sin());
            // Spread evenly over the square, not strewn: no gap, no heap.
            let (i, j) = ((k % 3) as f32 - 1.0, (k / 3) as f32 - 0.5);
            let foot = Vec3::new(
                (i * 0.31 + dice.between(-0.1, 0.1)) * side,
                0.0,
                (j * 0.44 + dice.between(-0.12, 0.12)) * side,
            );
            let lean = across.cross(Vec3::Y) * dice.between(-0.22, 0.22);
            shape.card(
                foot,
                Vec3::Y * leafy * dice.between(0.7, 1.0) + lean,
                across * side * dice.between(0.7, 0.95),
                kind.leaf,
                3.0,
                dice,
            );
        }
        if dice.roll() < kind.bloom.1 {
            shape.tint = kind.bloom.0;
            for _ in 0..2 {
                let turn = dice.between(0.0, std::f32::consts::PI);
                let across = Vec3::new(turn.cos(), 0.0, turn.sin());
                let foot = Vec3::new(
                    dice.between(-0.35, 0.35),
                    leafy * 0.35,
                    dice.between(-0.35, 0.35),
                ) * Vec3::new(side, 1.0, side);
                shape.card(
                    foot,
                    Vec3::Y * (1.0 - leafy * 0.35),
                    across * head * 2.0,
                    kind.flower,
                    5.0,
                    dice,
                );
            }
        }
        return shape;
    }
    // Grass closes over the ground: four cards; leafy herbs make do with three.
    let cards = if kind.leaf == Picture::Blades { 4 } else { 3 };
    for k in 0..cards {
        let turn = first + std::f32::consts::PI * k as f32 / cards as f32 + dice.between(-0.2, 0.2);
        let across = Vec3::new(turn.cos(), 0.0, turn.sin());
        let out = across.cross(Vec3::Y) * dice.between(-0.25, 0.25) * wide;
        shape.card(
            out * 0.3,
            Vec3::Y * leafy * dice.between(0.8, 1.0) + out,
            across * wide * 2.0,
            kind.leaf,
            3.0,
            dice,
        );
    }
    if dice.roll() < kind.bloom.1 {
        shape.tint = kind.bloom.0;
        for k in 0..2 {
            let turn = first + 0.4 + std::f32::consts::FRAC_PI_2 * k as f32;
            let across = Vec3::new(turn.cos(), 0.0, turn.sin());
            let foot = Vec3::Y * leafy * 0.35;
            shape.card(
                foot,
                Vec3::Y - foot,
                across * head * 2.0,
                kind.flower,
                5.0,
                dice,
            );
        }
    }
    shape
}

/// Fronds out of one heart, which sits on the ground or on a stem.
fn rosette(kind: &Kind, dice: &mut Dice) -> Shape {
    let (wide, _, heart) = kind.crown;
    let mut shape = Shape::wooden(kind);
    let top = Vec3::Y * heart;
    if heart > 0.05 {
        // As thick as the kind is stout, and bowed as it bends.
        let thick = (0.84 / kind.slender).clamp(0.012, 0.09);
        shape.bowed(
            Vec3::ZERO,
            top,
            (thick * 1.25, thick),
            5,
            kind.bend * 0.6,
            dice,
        );
        // Closed to a point among its leaves: nothing that grows ends flat.
        shape.stem(top, top + Vec3::Y * thick * 2.0, (thick, 0.0), 5, 0.0);
    }
    shape.tint = kind.foliage;
    let fronds = 7;
    let first = dice.between(0.0, std::f32::consts::TAU);
    for k in 0..fronds {
        let turn =
            first + std::f32::consts::TAU * k as f32 / fronds as f32 + dice.between(-0.25, 0.25);
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        // Outer fronds lie low and reach far; inner ones stand.
        let (far, rise) = if k % 2 == 0 { (1.0, 0.5) } else { (0.5, 1.0) };
        let along = out * wide * far * dice.between(0.85, 1.0)
            + Vec3::Y * (1.0 - heart) * rise * dice.between(0.85, 1.0);
        let across = out.cross(Vec3::Y) * along.length() * 0.5;
        shape.card(top, along, across, kind.leaf, 3.0, dice);
    }
    shape
}

/// A palm. Of its fronds the young ones stand, the old ones arch over and
/// hang: each is two cards, the outer one bent down.
fn palm(kind: &Kind, dice: &mut Dice) -> Shape {
    let (wide, heart, _) = kind.crown;
    let mut shape = Shape::wooden(kind);
    let top = Vec3::new(
        dice.between(-1.0, 1.0) * kind.bend * heart,
        heart,
        dice.between(-1.0, 1.0) * kind.bend * heart,
    );
    let thick = (0.42 / kind.slender).clamp(0.012, 0.10);
    shape.bowed(Vec3::ZERO, top, (thick * 1.5, thick), 4, kind.bend, dice);
    shape.tint = kind.foliage;
    const FRONDS: usize = 13;
    for k in 0..FRONDS {
        // Round and round, each a golden turn on from the last.
        let turn = 2.4 * k as f32 + dice.between(-0.2, 0.2);
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let old = k as f32 / (FRONDS - 1) as f32;
        let long = wide * dice.between(0.85, 1.05);
        let rise = (1.0 - heart) * (1.05 - 1.25 * old);
        let first = out * long * (0.35 + 0.30 * old) + Vec3::Y * rise;
        let then = out * long * (0.45 - 0.10 * old) - Vec3::Y * long * (0.10 + 0.75 * old);
        // (Not into the ground.)
        let hangs = (top + first).y;
        let then = Vec3::new(then.x, then.y.max(0.05 - hangs), then.z);
        let across = out.cross(Vec3::Y) * long * 0.21;
        shape.card(top, first, across, kind.leaf, 3.0, dice);
        shape.card(
            top + first * 0.97,
            then,
            across * 0.95,
            kind.leaf,
            3.0,
            dice,
        );
    }
    shape
}

/// A bush: a few stems and a dome of sprays, some in flower.
fn bush(kind: &Kind, full: bool, dice: &mut Dice) -> Shape {
    bush_and_twigs(kind, full, dice).0
}

/// A bush: stems from one foot, each forking as often as its kind does
/// and as a bush's handful of triangles allows, with its leaves on the
/// last twigs. Returns the shape and, for each last twig, the line it
/// follows from its foot to its tip.
fn bush_and_twigs(kind: &Kind, full: bool, dice: &mut Dice) -> (Shape, Vec<[Vec3; 2]>) {
    let wide = kind.crown.0;
    let size = (kind.spray / kind.tallest).min(0.8);
    let mut shape = Shape::wooden(kind);
    let first = dice.between(0.0, std::f32::consts::TAU);
    // What it may spend: see `every_kind_is_grown_whole_and_within_budget`.
    // A herb is a handful of triangles, so its stems are slim: every piece
    // of them a point of three.
    let slim = kind.storey == Storey::Herb;
    let budget = match (full, slim) {
        (true, true) => 14,
        (true, false) => 84,
        (false, true) => 10,
        (false, false) => 24,
    };
    let stems = if !full {
        1
    } else if slim {
        // A leaf on every stem must still be paid for.
        usize::from(kind.stems.max(1)).min(budget / 5)
    } else {
        usize::from(kind.stems.max(1))
    };
    // A stem that does not fork bows and ends in a point: nine triangles.
    // One that forks is six for every piece that bears two arms and three
    // for every last twig.
    let wood = |forks: u32| {
        if slim {
            stems * 3 * ((2 << forks) - 1)
        } else if forks == 0 {
            stems * 9
        } else {
            stems * (6 * ((1 << forks) - 1) + 3 * (1 << forks))
        }
    };
    let mut forks = u32::from(kind.forks).min(if full { 3 } else { 1 });
    // Every last twig bears a leaf; where that cannot be paid for, the
    // stems fork once less.
    while forks > 0 && wood(forks) + 2 * (stems << forks) > budget {
        forks -= 1;
    }
    let tips = stems << forks;
    let cards = ((budget - wood(forks)) / 2)
        .min((2 * tips).max(8))
        .min(if full { 14 } else { 4 });
    // A kind that flowers keeps some of its leaves' triangles for blossom,
    // but never a twig's one leaf.
    let cards = if kind.bloom.1 > 0.0 {
        (cards - cards / 4).max(tips.min(cards))
    } else {
        cards
    };
    let mut left = budget - wood(forks) - 2 * cards;
    // As thick as the kind is stout, and never a thread.
    let thick = (0.72 / kind.slender).max(0.012);
    let mut twigs: Vec<[Vec3; 2]> = Vec::new();
    for k in 0..stems {
        let turn = first + std::f32::consts::TAU * k as f32 / stems as f32;
        let lean = if kind.stems > 1 { wide * 0.45 } else { 0.0 };
        let top = Vec3::new(turn.cos() * lean, 0.6, turn.sin() * lean);
        arm(
            &mut shape,
            kind,
            Vec3::ZERO,
            top,
            thick,
            forks,
            (forks == 0 && !slim, slim),
            &mut twigs,
            dice,
        );
    }
    for k in 0..cards {
        // Each twig in turn: first one leaf at its end, then a second
        // across the first, then leaves lower down it.
        let [foot, tip] = twigs[k % twigs.len()];
        let round = k / twigs.len();
        // Low on the twig, so that the twig stands in its leaves.
        let along = match round {
            0 | 1 => 0.4,
            n => (0.4 - 0.15 * (n - 1) as f32).max(0.05),
        };
        // A leaf sits on a twig: at a point of the twig's own line.
        let at = foot.lerp(tip, along);
        let way = (tip - foot).normalize_or(Vec3::Y);
        let heading = (way + Vec3::Y * 0.6).normalize_or(Vec3::Y);
        let flat = heading.cross(Vec3::Y).normalize_or(Vec3::X);
        let across = if round.is_multiple_of(2) {
            flat
        } else {
            heading.cross(flat).normalize_or(Vec3::Z)
        } * size
            * 1.1;
        shape.tint = kind.foliage;
        shape.card(at, heading * size, across, kind.leaf, 3.0, dice);
        if left >= 2 && dice.roll() < kind.bloom.1 {
            left -= 2;
            shape.tint = kind.bloom.0;
            shape.card(
                at + heading * size * 0.12,
                heading * size * 0.9,
                across * 0.9,
                kind.flower,
                5.0,
                dice,
            );
        }
    }
    (shape, twigs)
}

/// A stem that forks: from `a` towards `b`, and `forks` times on the way
/// into two arms. The arms are thinner, so that together they are as thick
/// through as what bears them; how alike they are is the kind's (`even`:
/// two equal arms, or one that leads and a side twig). The last twigs end
/// in a point: nothing that grows ends flat.
#[allow(clippy::too_many_arguments)]
fn arm(
    shape: &mut Shape,
    kind: &Kind,
    a: Vec3,
    b: Vec3,
    thick: f32,
    forks: u32,
    (bows, slim): (bool, bool),
    twigs: &mut Vec<[Vec3; 2]>,
    dice: &mut Dice,
) {
    let along = b - a;
    let way = along.normalize_or(Vec3::Y);
    let side = Quat::from_axis_angle(way, dice.between(0.0, std::f32::consts::TAU))
        * way.any_orthonormal_vector();
    if forks == 0 {
        if bows {
            // A stem that never forks: one bow, and on to a point.
            let bow = a + along * 0.5 + side * along.length() * kind.bend * dice.between(-0.9, 0.9);
            shape.stem(a, bow, (thick, thick * 0.6), 3, 0.0);
            shape.stem(bow, b, (thick * 0.6, 0.0), 3, 0.0);
            twigs.push([bow, b]);
        } else {
            shape.stem(a, b, (thick, 0.0), 3, 0.0);
            twigs.push([a, b]);
        }
        return;
    }
    let fork = a + along * 0.45;
    // A slim stem narrows to a point where it forks.
    let above = if slim { 0.0 } else { thick * 0.85 };
    shape.stem(a, fork, (thick, above), 3, 0.0);
    // Of the stem's thickness through, the lesser arm takes this share.
    let share = 0.15 + 0.35 * kind.even.clamp(0.0, 1.0);
    let open = 0.35 + 0.5 * kind.crown.0.min(1.2);
    let rest = along.length() * 0.62;
    for (turn, part, long) in [
        (open * 0.5 * kind.even, 1.0 - share, rest),
        (
            -open * (1.0 - 0.5 * kind.even),
            share,
            rest * (0.6 + 0.4 * kind.even),
        ),
    ] {
        let to = way * turn.cos() + side * turn.sin();
        arm(
            shape,
            kind,
            fork,
            fork + to * long,
            thick * 0.85 * part.sqrt(),
            forks - 1,
            (false, slim),
            twigs,
            dice,
        );
    }
}

/// A blanket of leaves over a low dome.
fn mound(kind: &Kind, dice: &mut Dice) -> Shape {
    let wide = kind.crown.0;
    let mut shape = Shape::tinted(kind.foliage);
    let first = dice.between(0.0, std::f32::consts::TAU);
    let sides = 6;
    for k in 0..sides {
        let turn =
            first + std::f32::consts::TAU * k as f32 / sides as f32 + dice.between(-0.2, 0.2);
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let far = wide * dice.between(0.85, 1.1);
        shape.card(
            out * far,
            Vec3::Y * dice.between(0.8, 1.0) - out * far * 0.75,
            out.cross(Vec3::Y) * far * 1.25,
            kind.leaf,
            3.0,
            dice,
        );
    }
    let across = Vec3::new(first.cos(), 0.0, first.sin());
    shape.card(
        Vec3::Y - across.cross(Vec3::Y) * wide * 0.6,
        across.cross(Vec3::Y) * wide * 1.2,
        across * wide * 1.2,
        kind.leaf,
        3.0,
        dice,
    );
    shape
}

/// Crystals that grew from one foot: a tall one in the middle, the others
/// round it, the lower the further out and leaning away. Each is a column of
/// six sides that all meet at the same angle, with a roof over it, for that
/// is how quartz grows; pressed flat it is a blade, as gypsum's are; drawn
/// out to nothing it is a needle or a shard.
fn crystals(kind: &Kind, many: usize, dice: &mut Dice) -> Shape {
    // They grew out of rock, and that rock is still there: a low rough lump
    // from which they stand up.
    let mut shape = if many > 3 {
        // (Granite fresh from its cracks, in this kind's own colour.)
        let rock = Kind { stems: 2, ..*kind };
        let mut host = stone(&rock, 2).0;
        let wide = kind.crown.0 * 0.62 + 0.10;
        for c in &mut host.corners {
            c.at = [
                c.at[0] * wide * 0.62,
                c.at[1] * 0.17 - 0.03,
                c.at[2] * wide * 0.78,
            ];
            c.tint = std::array::from_fn(|k| kind.bark[k] * c.tint[k]);
        }
        host
    } else {
        Shape::default()
    };
    let (apart, flat, sharp) = kind.crown;
    // Some have broken off and lie about.
    let fallen = if many > 3 { 3 } else { 0 };
    for k in 0..many + fallen {
        let lies = k >= many;
        let turn = 2.4 * k as f32 + dice.between(-0.4, 0.4);
        // From the middle outward.
        let out = if k == 0 {
            0.0
        } else {
            (k as f32 / kind.stems as f32).sqrt()
        };
        let high = if k == 0 {
            1.0
        } else if lies {
            dice.between(0.16, 0.34)
        } else {
            (1.0 - 0.55 * out) * dice.between(0.55, 1.0)
        };
        let away = Vec3::new(turn.cos(), 0.0, turn.sin());
        let lean = if k == 0 {
            0.08
        } else if lies {
            1.45
        } else {
            kind.bend * (0.35 + 0.65 * out)
        } * dice.between(0.7, 1.2);
        let up = (Vec3::Y * lean.cos() + away * lean.sin()).normalize();
        let side = up
            .cross(Vec3::new(-turn.sin(), 0.0, turn.cos()).cross(up))
            .normalize_or(Vec3::X);
        let side = side.cross(up).normalize();
        let front = up.cross(side);
        let wide = 0.5 * high / kind.slender * dice.between(0.85, 1.35);
        let foot = if lies {
            away * (apart * dice.between(0.75, 1.15) + 0.06) + Vec3::Y * wide * 0.5
        } else {
            away * out * apart * 0.55 - up * (0.10 + 1.5 * wide)
        };
        let long = high + 0.10 + 1.5 * wide;
        // Where the roof begins; sharp ones taper all the way.
        let roof = long * (1.0 - sharp * 0.75) - 1.5 * wide * (1.0 - sharp);
        // No roof has its ridge quite in the middle.
        let tip = up * long
            + side * wide * dice.between(-0.55, 0.55) * (1.0 - 0.6 * sharp)
            + front * wide * flat * dice.between(-0.4, 0.4);
        let first = shape.corners.len() as u16;
        let part = 2.0 + 0.45 * dice.roll();
        let mut corner = |at: Vec3| {
            shape.corners.push(Corner {
                at: at.to_array(),
                part,
                on_card: [0.0, 0.0],
                tint: kind.foliage,
            });
        };
        for level in 0..2 {
            let taper = if level == 0 { 1.0 } else { 0.94 - 0.35 * sharp };
            for s in 0..6 {
                let a = std::f32::consts::TAU * s as f32 / 6.0;
                let ring = side * a.cos() * wide * taper + front * a.sin() * wide * flat * taper;
                // The roof's lower edge runs up and down from face to face.
                let step = if level == 1 && s % 2 == 0 {
                    0.5 * wide
                } else {
                    0.0
                };
                corner(foot + ring + up * if level == 0 { 0.0 } else { roof - step });
            }
        }
        corner(foot + tip);
        for s in 0..6u16 {
            let (a, b) = (first + s, first + (s + 1) % 6);
            shape.triangles.extend([a, a + 6, b, b, a + 6, b + 6]);
            shape.triangles.extend([a + 6, first + 12, b + 6]);
        }
    }
    shape
}

/// A stone, one unit high over the ground and a third of that beneath it.
/// The first of a kind is a rounded boulder, as rivers make them; the second
/// a block with flat faces, fresh from a cliff; the third a slab.
fn stone(kind: &Kind, variant: usize) -> (Shape, Shape) {
    let made = &crate::boulders::shapes()[usize::from(kind.stems) * 3 + variant];
    let clothe = |skin: &crate::boulders::Skin| Shape {
        corners: skin
            .corners
            .iter()
            .zip(&skin.shade)
            .map(|(at, shade)| Corner {
                at: at.to_array(),
                part: 0.0,
                on_card: [0.0; 2],
                // (How light or dark it is against its rock.)
                tint: [*shade; 3],
            })
            .collect(),
        triangles: skin.triangles.clone(),
        ..Shape::default()
    };
    (clothe(&made.skins[0]), clothe(&made.skins[1]))
}

/// Stone that has grown drop by drop. What stands is blunt, for the drop
/// bursts on it; what hangs is slim and runs out to where the drop hangs.
/// Both swell and shrink with wet and dry years.
fn drip(kind: &Kind, dice: &mut Dice) -> Shape {
    let (thick, hangs, _) = kind.crown;
    let hangs = hangs > 0.5;
    let mut shape = Shape::tinted(kind.bark);
    const AROUND: usize = 6;
    let rings: &[f32] = if hangs {
        &[-0.015, 0.06, 0.24, 0.46, 0.72, 0.97]
    } else {
        &[-0.08, 0.08, 0.26, 0.48, 0.70, 0.88, 0.98]
    };
    let lean = Vec3::new(dice.between(-0.05, 0.05), 0.0, dice.between(-0.05, 0.05));
    let mut corners: Vec<Vec<Vec3>> = Vec::new();
    for &h in rings {
        let t = h.max(0.0);
        let own = if hangs {
            (1.0 - t).powf(1.35) + 0.02
        } else if t > 0.95 {
            0.12
        } else {
            0.34 + 0.66 * (1.0 - t).powf(1.6)
        };
        let wide = thick * own * dice.between(0.85, 1.18);
        let flat = dice.between(0.85, 1.15);
        let ring = (0..AROUND)
            .map(|k| {
                let turn = std::f32::consts::TAU * k as f32 / AROUND as f32 + 0.45 * h;
                let own = wide * dice.between(0.90, 1.10);
                let y = if hangs { -h } else { h };
                Vec3::new(turn.cos() * own * flat, y, turn.sin() * own / flat) + lean * t
            })
            .collect();
        corners.push(ring);
    }
    let mut face = |three: [Vec3; 3]| {
        let first = shape.corners.len() as u16;
        for at in three {
            shape.corners.push(Corner {
                at: at.to_array(),
                part: 0.0,
                on_card: [0.0, 0.0],
                tint: kind.bark,
            });
        }
        shape.triangles.extend([first, first + 1, first + 2]);
    };
    for pair in corners.windows(2) {
        for k in 0..AROUND {
            let n = (k + 1) % AROUND;
            let (a, b, c, d) = (pair[0][k], pair[0][n], pair[1][n], pair[1][k]);
            face([a, c, b]);
            face([a, d, c]);
        }
    }
    let end = &corners[corners.len() - 1];
    let tip = end.iter().sum::<Vec3>() / AROUND as f32 + Vec3::Y * if hangs { -0.03 } else { 0.02 };
    for k in 0..AROUND {
        face([end[k], tip, end[(k + 1) % AROUND]]);
    }
    shape
}

/// Strands of leaves that hang from the origin, side by side along a wall:
/// the wall lies along x, and z points away from it.
fn drape(kind: &Kind, dice: &mut Dice) -> Shape {
    let wide = kind.crown.0;
    let mut shape = Shape::tinted(kind.foliage);
    let strands = 6;
    for k in 0..strands {
        // One of them is as long as the plant is said to be.
        let long = if k == 2 { 1.0 } else { dice.between(0.4, 0.95) };
        let x = wide * (2.0 * (k as f32 + dice.between(0.2, 0.8)) / strands as f32 - 1.0);
        let parts = if long > 0.65 { 3 } else { 2 };
        let mut at = Vec3::new(x, 0.0, dice.between(-0.01, 0.02));
        for part in 0..parts {
            // It falls over the edge, and hangs plumb from there.
            let out = if part == 0 {
                0.10
            } else {
                dice.between(-0.05, 0.03)
            };
            let down = Vec3::new(dice.between(-0.05, 0.05), -1.0, out) * (long / parts as f32);
            let down = Vec3::new(down.x, -long / parts as f32, down.z);
            let turn = dice.between(-0.5, 0.5);
            // Narrower towards its end.
            let broad = wide * dice.between(0.55, 0.8) * (1.0 - 0.25 * part as f32);
            shape.card(
                at,
                down * 1.08,
                Vec3::new(turn.cos(), 0.0, turn.sin()) * broad,
                kind.leaf,
                3.0,
                dice,
            );
            at += down;
        }
    }
    // The laps between the parts reach a little past the end.
    let low = shape.corners.iter().map(|c| c.at[1]).fold(0.0, f32::min);
    for c in &mut shape.corners {
        c.at[1] /= -low;
    }
    shape
}

/// Leaves that lie on the water, and a flower that stands out of it.
fn pad(kind: &Kind, dice: &mut Dice) -> Shape {
    let (wide, head, _) = kind.crown;
    let mut shape = Shape::tinted(kind.foliage);
    for _ in 0..3 {
        let turn = dice.between(0.0, std::f32::consts::TAU);
        let along = Vec3::new(turn.cos(), 0.0, turn.sin());
        let size = wide * dice.between(0.7, 1.0);
        let middle = Vec3::new(dice.between(-0.5, 0.5), 0.0, dice.between(-0.5, 0.5)) * wide;
        shape.card(
            middle - along * size * 0.5 + Vec3::Y * dice.between(0.18, 0.28),
            along * size,
            along.cross(Vec3::Y) * size,
            kind.leaf,
            3.0,
            dice,
        );
    }
    // Something of it always stands one unit tall: a bud, or a flower.
    let open = dice.roll() < kind.bloom.1;
    shape.tint = kind.bloom.0;
    for k in 0..2 {
        let turn = std::f32::consts::FRAC_PI_2 * k as f32 + 0.3;
        let across = Vec3::new(turn.cos(), 0.0, turn.sin()) * if open { head } else { 0.2 };
        shape.card(Vec3::ZERO, Vec3::Y, across * 2.0, kind.flower, 5.0, dice);
    }
    shape
}

/// Canes that rise together from one foot and lean apart, leafy above.
fn cane(kind: &Kind, full: bool, dice: &mut Dice) -> Shape {
    let wide = kind.crown.0;
    let mut shape = Shape::wooden(kind);
    let canes = if full { kind.stems } else { 2 };
    for k in 0..canes {
        let turn = 2.4 * f32::from(k) + dice.between(-0.3, 0.3);
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let foot = out * wide * 0.25 * dice.roll();
        let tall = dice.between(0.7, 1.0);
        let top = foot + out * wide * dice.between(0.3, 1.0) * tall + Vec3::Y * tall;
        let knee = foot.lerp(top, 0.5) - out * wide * 0.12;
        let thick = 0.5 / kind.slender;
        shape.tint = kind.bark;
        // Up to its bend as one skin, and from there on to a point.
        shape.limb(&[(foot, thick), (knee, thick * 0.8)], 3);
        shape.stem(knee, top, (thick * 0.8, 0.0), 3, 0.0);
        shape.tint = kind.foliage;
        let size = kind.spray / kind.tallest;
        for n in 0..2 {
            let at = knee.lerp(top, 0.3 + 0.4 * n as f32);
            let side = Quat::from_rotation_y(2.1 * n as f32) * out;
            shape.card(
                at,
                (side + Vec3::Y * 0.5).normalize() * size,
                side.cross(Vec3::Y) * size * 0.8,
                kind.leaf,
                3.0,
                dice,
            );
        }
    }
    shape
}

/// A trunk that lies, one unit long, with moss on it.
fn log(kind: &Kind, dice: &mut Dice) -> Shape {
    let mut shape = Shape::wooden(kind);
    let thick = 0.5 / kind.slender;
    let sag = dice.between(-0.3, 0.3) * thick;
    shape.limb(
        &[
            (Vec3::new(-0.5, thick * 0.55, 0.0), thick),
            (Vec3::new(0.0, thick * 0.6, sag), thick * 0.95),
            (Vec3::new(0.5, thick * 0.5, 0.0), thick * 0.8),
        ],
        5,
    );
    // What is left of a limb.
    let foot = Vec3::new(dice.between(-0.2, 0.3), thick, 0.0);
    shape.stem(
        foot,
        foot + Vec3::new(0.05, thick * 2.5, thick * dice.between(-1.5, 1.5)),
        (thick * 0.35, thick * 0.2),
        3,
        0.0,
    );
    shape.tint = kind.foliage;
    let at = dice.between(-0.4, 0.0);
    shape.card(
        Vec3::new(at, thick * 1.62, 0.0),
        Vec3::X * 0.4,
        Vec3::Z * thick * 2.2,
        Picture::Twiggy,
        3.0,
        dice,
    );
    shape
}

/// What a kind of fungus is crossed to, and the seed of its body.
fn strain_of(kind: &Kind, row: u64, variant: usize) -> (crate::fruit::Fruit, u64) {
    let own = mix(0xf09a ^ row << 8 ^ variant as u64);
    let leans = [0.12, 0.45, 0.80][variant % 3];
    let fruit = crate::fruit::parent(kind.strain.0).cross(
        &crate::fruit::parent(kind.strain.1),
        leans,
        &mut crate::fruit::Dice(own),
    );
    (fruit, own)
}

/// Every shape there is: kind after kind, `VARIANTS` of each. The first
/// of a kind grew in the open, the others in a forest; giants and the
/// plants of the lower storey have one habit only.
pub fn variants() -> Vec<Variant> {
    let mut all = Vec::new();
    for (row, kind) in KINDS.iter().enumerate() {
        for variant in 0..VARIANTS {
            all.push(grow(kind, row as u64, variant));
        }
    }
    all
}

/// One shape of one kind, which need not be in [`KINDS`]. `row` tells its
/// dice from those of other kinds; variant 0 grew in the open.
pub fn grow(kind: &Kind, row: u64, variant: usize) -> Variant {
    // Shapes belong to the program, not to one world.
    let mut dice = Dice(mix(0xf10a ^ row << 8 ^ variant as u64));
    let open = variant == 0 && kind.storey == Storey::Canopy;
    let mut twigs = Shape::default();
    let (mut full, mut simple) = match kind.build {
        Build::Cap => {
            let (mut fruit, own) = if kind.strain.0.is_empty() {
                let own = mix(0xf09a ^ row << 8 ^ variant as u64);
                (crate::fruit::of_kind(kind), own)
            } else {
                strain_of(kind, row, variant)
            };
            if let Some((cap, flesh)) = kind.paint {
                // Kinds of the open wood: their own colours, and no light.
                (fruit.cap, fruit.flesh) = (cap, flesh);
                (fruit.glow, fruit.lit, fruit.edge) = (0.0, 0.0, 0.0);
                fruit.threads = 0.0;
            }
            // Those that stand by the hundred underfoot are drawn plainly.
            let many = kind.storey == Storey::Herb && kind.on == Stand::Floor;
            (fruit.body(!many, own), fruit.body(false, own))
        }
        Build::Whorled => whorled(kind, &mut dice),
        // Low plants are only ever seen from near: one form.
        Build::Tuft => twice(tuft(kind, &mut dice)),
        Build::Rosette => twice(rosette(kind, &mut dice)),
        Build::Mound => twice(mound(kind, &mut dice)),
        Build::Pad => twice(pad(kind, &mut dice)),
        Build::Drape => twice(drape(kind, &mut dice)),
        Build::Stone => stone(kind, variant),
        Build::Drip => twice(drip(kind, &mut dice)),
        Build::Palm => twice(palm(kind, &mut dice)),
        Build::Crystal => {
            let mut again = Dice(dice.0);
            (
                crystals(kind, usize::from(kind.stems), &mut dice),
                crystals(kind, 2, &mut again),
            )
        }
        Build::Log if kind.dead != Dead::No => dead::lying(kind, variant, &mut dice),
        Build::Log => twice(log(kind, &mut dice)),
        Build::Stump => dead::standing(kind, variant, &mut dice),
        Build::Home => homes::built(kind, variant, &mut dice),
        Build::Cane => (cane(kind, true, &mut dice), cane(kind, false, &mut dice)),
        Build::Bush => {
            let full = bush(kind, true, &mut dice);
            (full, bush(kind, false, &mut dice))
        }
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
                    std::f32::consts::TAU * stem as f32 / stems as f32 + dice.between(-0.4, 0.4)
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
                    points: (290.0 * (wide / 0.2).clamp(0.8, 1.1) * kind.dense) as usize / stems,
                };
                let (a, b, fine) = grown(kind, &habit, &mut dice);
                full.add(&a);
                twigs.add(&fine);
                if stem < 2 {
                    simple.add(&b);
                }
            }
            (full, simple)
        }
    };
    if !matches!(
        kind.build,
        Build::Log | Build::Drape | Build::Stone | Build::Drip
    ) {
        let top = full.stand_one_unit_tall();
        twigs.shrink(top);
        simple.stand_one_unit_tall();
    }
    let mut under = Shape::default();
    if kind.roots.share > 0.0 {
        // Roots take their own dice, so that the plant above is the same
        // with them and without.
        let mut dice = Dice(mix(0x4007 ^ row << 8 ^ variant as u64));
        let foot = foot_of(kind, &full);
        full.add(&roots_shown(kind, foot, &mut dice));
        under = roots_under(kind, foot, &mut dice);
    }
    Variant {
        full,
        simple,
        twigs,
        under,
    }
}

/// Degrees over which a wood thins out before the cold ends it: some 700 m
/// of climb on a world as heavy as the Earth.
const THINS_OVER: f32 = 4.5;

/// Of the trees that soil and age would let stand, the share that the cold
/// leaves: all of them well below the tree line, ever fewer towards it, none
/// at it. The line is where the hardiest tree of all gives up, so it follows
/// from the kinds and moves with them.
pub fn towards_the_tree_line(warmth: f32) -> f32 {
    ((warmth - tree_line()) / THINS_OVER).clamp(0.0, 1.0)
}

/// Degrees over the year at which the hardiest tree gives up.
pub fn tree_line() -> f32 {
    static LINE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *LINE.get_or_init(|| {
        (KINDS.iter())
            .filter(|k| k.on == Stand::Trees && !k.bare && k.dead == Dead::No)
            .filter(|k| matches!(k.build, Build::Grown | Build::Whorled))
            .map(|k| k.warmth[0])
            .fold(f32::MAX, f32::min)
    })
}

/// How wide a plant's wood is where it meets the ground, flare and all.
/// A tree's follows from its kind, so that legs and props are not taken
/// for its trunk; anything else is measured.
fn foot_of(kind: &Kind, shape: &Shape) -> f32 {
    if matches!(kind.build, Build::Grown | Build::Whorled) {
        let through = 0.5 / kind.slender / f32::from(kind.stems.max(1)).sqrt();
        return (through * 2.0 * kind.trunk.swollen(0.0, through)).clamp(0.012, 0.16);
    }
    shape
        .corners
        .iter()
        .filter(|c| c.part < 1.0 && c.at[1] < 0.012)
        .map(|c| (c.at[0] * c.at[0] + c.at[2] * c.at[2]).sqrt())
        .fold(0.012, f32::max)
        .min(0.12)
}

fn has_a_trunk(kind: &Kind) -> bool {
    matches!(kind.build, Build::Grown | Build::Whorled | Build::Bush)
        || (kind.build == Build::Rosette && kind.storey != Storey::Herb)
}

/// How far the roots of a kind run from its foot, in its heights.
fn root_reach(kind: &Kind) -> f32 {
    let crown = match kind.build {
        Build::Grown | Build::Whorled => kind.crown.0,
        _ => 0.3,
    };
    (crown * kind.roots.wide).clamp(0.05, 1.2)
}

const MOSS: [f32; 3] = [0.17, 0.3, 0.1];

/// The roots that show. A trunk spreads into ridges that run out over the
/// ground before they go under: more of them the shallower its roots, the
/// taller the tree and the wetter its ground. In standing water roots come
/// up for air as pegs around the tree.
fn roots_shown(kind: &Kind, foot: f32, dice: &mut Dice) -> Shape {
    let mut shape = Shape::tinted(kind.bark);
    let roots = kind.roots;
    if !has_a_trunk(kind) || kind.feet == Feet::Afloat {
        return shape;
    }
    let wet = kind.feet == Feet::Wading;
    let show = (((1.0 - roots.deep) * 0.5
        + (kind.tallest / 50.0).min(1.0) * 0.35
        + if wet { 0.4 } else { 0.0 })
        * (roots.share / 0.3).min(1.3))
    .clamp(0.0, 1.0);
    if show < 0.15 {
        return shape;
    }
    // Moss over bark: the bark still shows through.
    let mossed = [0, 1, 2].map(|k| kind.bark[k].max(0.0) * 0.5 + MOSS[k] * 0.5);
    let mut outer = Shape::tinted(if roots.mossy { mossed } else { kind.bark });
    // A tree that stands on its roots has legs in place of these.
    let ridges = if roots.stand > 0.15 {
        0
    } else {
        3 + (show * 4.0) as usize
    };
    let out = root_reach(kind) * show * 1.3;
    let first = dice.between(0.0, std::f32::consts::TAU);
    for k in 0..ridges {
        let angle =
            first + std::f32::consts::TAU * k as f32 / ridges as f32 + dice.between(-0.35, 0.35);
        let dir = Vec3::new(angle.cos(), 0.0, angle.sin());
        let side = Vec3::new(-dir.z, 0.0, dir.x);
        let length = (foot * 2.0 + out) * dice.between(0.6, 1.0);
        // As thick as a bough where it leaves the trunk.
        let thick = (foot * (0.22 + 0.25 * show)).min(0.035);
        // It snakes: aside one way, then the other.
        let bend = dice.between(0.12, 0.3) * if dice.roll() < 0.5 { -1.0 } else { 1.0 };
        let place = |far: f32, aside: f32, high: f32| {
            dir * (foot + (length - foot) * far) + side * length * aside + Vec3::Y * high
        };
        let on_trunk = (
            dir * foot * 0.5 + Vec3::Y * (foot * 3.0 * show).min(0.08),
            thick,
        );
        let knee = (dir * foot * 1.3 + Vec3::Y * thick * 0.7, thick * 0.9);
        let second = (place(0.35, bend, thick * 0.35), thick * 0.7);
        let third = (place(0.7, -bend * 0.6, thick * 0.15), thick * 0.45);
        let gone = (place(1.0, bend * 0.4, -thick * 0.5), thick * 0.2);
        shape.limb(&[on_trunk, knee], 5);
        outer.limb(&[knee, second, third, gone], 5);
        // A fork, off to the other side.
        let turn = Quat::from_rotation_y(-bend.signum() * dice.between(0.5, 0.9)) * dir;
        outer.limb(
            &[
                (second.0, second.1 * 0.7),
                (second.0 + turn * length * 0.3, second.1 * 0.45),
                (
                    second.0 + turn * length * 0.55 - Vec3::Y * thick * 0.5,
                    second.1 * 0.15,
                ),
            ],
            4,
        );
        if roots.wall > 0.15 {
            // A wall of root: a thin fin from high on the trunk to the ground.
            let high = (0.05 + 0.12 * roots.wall).max(foot * 1.2);
            let far = foot + high * (0.9 + 0.8 * roots.wall);
            let half = side * foot * 0.12;
            let inside = dir * foot * 0.5 + Vec3::Y * high * 0.3;
            let corners: Vec<u16> = [
                dir * foot * 0.6 + Vec3::Y * high,
                dir * foot * 0.6 - Vec3::Y * 0.01,
                dir * far - Vec3::Y * 0.01,
            ]
            .iter()
            .flat_map(|at| [*at + half, *at - half])
            .map(|at| shape.corner(at, 0.0))
            .collect();
            shape.triangle(corners[0], corners[2], corners[4], inside - half * 4.0);
            shape.triangle(corners[1], corners[3], corners[5], inside + half * 4.0);
            shape.triangle(corners[0], corners[4], corners[5], inside);
            shape.triangle(corners[0], corners[5], corners[1], inside);
        }
    }
    if wet {
        let pegs = 5 + (roots.share * 10.0) as usize;
        for _ in 0..pegs {
            let angle = dice.between(0.0, std::f32::consts::TAU);
            let far = foot * 1.5 + root_reach(kind) * dice.between(0.1, 0.8);
            let at = Vec3::new(angle.cos(), 0.0, angle.sin()) * far;
            let tall = (foot * dice.between(1.5, 3.5)).min(0.06);
            outer.stem(
                at - Vec3::Y * 0.005,
                at + Vec3::Y * tall,
                (foot * 0.18, 0.0),
                4,
                0.0,
            );
        }
    }
    shape.add(&outer);
    shape
}

/// The roots under the ground, in heights of the plant: a tap root where
/// they go deep, and laterals that run out, sink and fork. What floats
/// hangs its roots in the water.
fn roots_under(kind: &Kind, foot: f32, dice: &mut Dice) -> Shape {
    let roots = kind.roots;
    let pale = [0, 1, 2].map(|k| kind.bark[k].max(0.0) * 0.5 + [0.5, 0.42, 0.3][k] * 0.5);
    let mut shape = Shape::tinted(pale);
    let much = (roots.share / 0.3).clamp(0.2, 1.6);
    if kind.feet == Feet::Afloat {
        for _ in 0..5 + (much * 3.0) as usize {
            let from = Vec3::new(dice.between(-0.6, 0.6), 0.0, dice.between(-0.6, 0.6));
            let drift = Vec3::new(dice.between(-0.4, 0.4), 0.0, dice.between(-0.4, 0.4));
            let long = (1.0 + 3.0 * roots.deep) * much * dice.between(0.6, 1.0);
            shape.stem(from, from + drift - Vec3::Y * long, (0.05, 0.0), 3, 0.0);
        }
        return shape;
    }
    let trunk = has_a_trunk(kind);
    // A herb's roots go deeper than it stands tall; a tree's do not.
    let deep = ((0.15 + 0.85 * roots.deep) * much * if trunk { 0.35 } else { 1.2 }).min(2.5);
    let wide = root_reach(kind) * if trunk { 1.0 } else { 1.5 };
    let thick = if trunk { foot * 0.45 } else { foot * 0.5 };
    if roots.deep > 0.45 {
        let sway = Vec3::new(dice.between(-0.05, 0.05), 0.0, dice.between(-0.05, 0.05)) * deep;
        shape.limb(
            &[
                (Vec3::ZERO, foot * 0.9),
                (sway - Vec3::Y * deep * 0.5, foot * 0.45),
                (sway * 2.0 - Vec3::Y * deep, foot * 0.05),
            ],
            4,
        );
    }
    let laterals = 4 + (roots.wide * 2.0) as usize + (roots.share * 8.0) as usize;
    let first = dice.between(0.0, std::f32::consts::TAU);
    for k in 0..laterals.min(14) {
        let angle =
            first + std::f32::consts::TAU * k as f32 / laterals as f32 + dice.between(-0.3, 0.3);
        let dir = Vec3::new(angle.cos(), 0.0, angle.sin());
        let long = wide * dice.between(0.55, 1.0);
        let sink = deep * (0.15 + 0.85 * roots.deep) * dice.between(0.3, 0.9) + foot * 0.4;
        let middle = dir * long * 0.5 - Vec3::Y * sink * 0.6;
        let end = dir * long - Vec3::Y * sink;
        // Next to a trunk a root is wood with bark on it; further out it
        // is bare root.
        let from = (dir * foot * 0.4 - Vec3::Y * foot * 0.3, thick);
        if trunk {
            let barked = (from.0.lerp(middle, 0.55), thick * 0.7);
            let mut wood = Shape::tinted(kind.bark);
            wood.limb(&[from, barked], 4);
            shape.add(&wood);
            shape.limb(&[barked, (middle, thick * 0.5), (end, thick * 0.08)], 4);
        } else {
            shape.limb(&[from, (middle, thick * 0.5), (end, thick * 0.08)], 4);
        }
        // Each forks once, and the fork goes down.
        let turn = dice.between(0.4, 0.9) * if dice.roll() < 0.5 { -1.0 } else { 1.0 };
        let side = Quat::from_rotation_y(turn) * dir;
        shape.stem(
            middle,
            middle + side * long * 0.4 - Vec3::Y * (sink * 0.5 + deep * 0.15),
            (thick * 0.35, 0.0),
            3,
            0.0,
        );
    }
    shape
}

fn twice(shape: Shape) -> (Shape, Shape) {
    (shape.clone(), shape)
}

/// Metres: as tall as a kind grows on the best ground, in the open or in a
/// forest. A tree in the open does not have to race for the light.
fn open_height(kind: &Kind, open: bool) -> f32 {
    kind.tallest * if open { 0.6 } else { 1.0 }
}

/// Pixels along one side of the leaf texture, which holds sixteen pictures.
pub const LEAF_TEXTURE: u32 = 512;

/// The leaf texture, drawn by rule: its full size and three smaller ones
/// for far away, each as rows of pixels with red, green, blue (how light
/// that spot of a leaf is) and how solid it is.
pub fn leaf_texture() -> Vec<Vec<u8>> {
    const N: usize = LEAF_TEXTURE as usize;
    const T: usize = N / 4;
    let mut shade = vec![0.0f32; N * N];
    let mut solid = vec![0.0f32; N * N];
    // One leaf: a pointed oval from `foot` towards `tip`. Those that are broad have
    // teeth along their edge, a pale rib and veins that go off from it, and one half
    // that turns from the light: flat ones look cut out of paper from near by.
    // (The first dots were three centimetres wide on a tree; the owner had them as
    // big flat pictures with edges of blocks.)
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
                let aside = (px * dy - py * dx) / long;
                let off = aside.abs();
                if !(0.0..=1.0).contains(&along) {
                    continue;
                }
                let broad = matches!(
                    picture,
                    Picture::Broad
                        | Picture::Pinnate
                        | Picture::Large
                        | Picture::Thick
                        | Picture::Vine
                ) && wide > 0.028;
                let edge =
                    wide * (4.0 * along * (1.0 - along)).sqrt().min(1.0) * (1.25 - 0.5 * along);
                // (Teeth point towards the tip. Thick leaves have none.)
                let teeth = if broad && picture != Picture::Thick {
                    let many = if picture == Picture::Large { 9.0 } else { 6.0 };
                    1.06 - 0.24 * (along * many + 0.5).fract()
                } else {
                    1.0
                };
                if off > edge * teeth {
                    continue;
                }
                // The picture's top row is the far end of the card.
                let at = (tile.1 * T + (T - 1 - y)) * N + tile.0 * T + x;
                solid[at] = 1.0;
                // Grass is dark at its feet, where blade shades blade: a field
                // of it then stands on the ground as one, not as cards on it.
                let feet = if picture == Picture::Blades {
                    0.5 + 0.5 * ((y as f32 + 0.5) / T as f32).min(1.0)
                } else {
                    1.0
                };
                let drawn = if broad {
                    let share = off / edge.max(1.0e-4);
                    // Veins leave the rib forwards, and sink in the leaf a little.
                    let vein = (along * 6.0 - 0.9 * share).rem_euclid(1.0) < 0.17;
                    // (The rib's half width, as a share of the picture: 6.5
                    // thousandths. Written so, for it is no rate of cooling,
                    // which the check of gravity takes that number for.)
                    if off < 6.5e-3 {
                        1.12
                    } else {
                        (if aside > 0.0 { 1.04 } else { 0.84 })
                            * if vein { 0.87 } else { 1.0 }
                            * (1.0 - 0.12 * share * share)
                    }
                } else if off < 0.012 {
                    0.72
                } else {
                    1.0
                };
                shade[at] = (feet * light * (0.72 + 0.28 * along) * drawn).min(1.0);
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
            for n in 1..=4 {
                let f = n as f32 / 4.0 * 0.9;
                let at = (foot.0 + (tip.0 - foot.0) * f, foot.1 + (tip.1 - foot.1) * f);
                let turn = dice.between(0.2, 1.1);
                let to = (at.0 + side * 0.105 * turn.sin(), at.1 + 0.105 * turn.cos());
                leaf(Picture::Broad, at, to, 0.036, dice.between(0.70, 1.0));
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

    // Blades of grass, each on its own foot all along the ground, upright or
    // nearly, none as tall as the next (the owner, of grass that fanned out
    // of one foot: "you keep doing this clustered clumping"). Thin: a pixel
    // or two. A card of them is a row of grass and not a tuft; a tuft is made
    // of such rows by how they are set (`tuft`).
    for k in 0..46 {
        let foot = (0.03 + 0.94 * (k as f32 + dice.roll()) / 46.0, 0.0);
        let tall = if k % 5 == 0 {
            dice.between(0.82, 0.99)
        } else {
            dice.between(0.42, 0.86)
        };
        let lean = dice.between(-0.10, 0.10) * tall;
        leaf(
            Picture::Blades,
            foot,
            ((foot.0 + lean).clamp(0.02, 0.98), tall),
            dice.between(0.009, 0.015),
            dice.between(0.62, 1.0),
        );
    }
    // One frond: a rib with leaflets that shorten towards the tip.
    leaf(Picture::Frond, (0.5, 0.0), (0.5, 0.98), 0.010, 0.5);
    for k in 0..15 {
        let h = 0.06 + 0.06 * k as f32;
        let long = 0.40 * (1.0 - h).powf(0.8) + 0.03;
        for side in [-1.0f32, 1.0] {
            leaf(
                Picture::Frond,
                (0.5, h),
                (0.5 + side * long, h + 0.06 + 0.12 * (1.0 - h)),
                0.040,
                dice.between(0.72, 1.0),
            );
        }
    }
    // Flower heads on thin stalks: petals about a middle.
    for (cx, cy) in [
        (0.50, 0.84),
        (0.22, 0.70),
        (0.78, 0.72),
        (0.36, 0.50),
        (0.66, 0.48),
        (0.14, 0.40),
        (0.86, 0.36),
    ] {
        leaf(Picture::Bloom, (0.5, 0.0), (cx, cy), 0.008, 0.25);
        for n in 0..6 {
            let turn = tau * n as f32 / 6.0 + dice.between(-0.2, 0.2);
            leaf(
                Picture::Bloom,
                (cx, cy),
                (cx + 0.105 * turn.sin(), cy + 0.105 * turn.cos()),
                0.05,
                dice.between(0.85, 1.0),
            );
        }
    }
    // Spikes: bells close together up the top of a stalk.
    for (x, top) in [(0.5f32, 0.98f32), (0.24, 0.80), (0.76, 0.86)] {
        leaf(Picture::Spike, (0.5, 0.0), (x, top), 0.010, 0.3);
        for k in 0..12 {
            let f = 0.36 + 0.64 * k as f32 / 12.0;
            let at = (0.5 + (x - 0.5) * f, top * f);
            for side in [-1.0f32, 1.0] {
                let long = 0.085 * (1.25 - f);
                leaf(
                    Picture::Spike,
                    at,
                    (at.0 + side * long, at.1 - 0.02 + 0.04 * dice.roll()),
                    0.045,
                    dice.between(0.8, 1.0),
                );
            }
        }
    }
    // Broad leaves that overlap, with gaps between.
    for _ in 0..34 {
        let (cx, cy) = (dice.between(0.08, 0.92), dice.between(0.06, 0.92));
        let turn = dice.between(0.0, tau);
        leaf(
            Picture::Vine,
            (cx, cy),
            (cx + 0.15 * turn.sin(), cy + 0.15 * turn.cos()),
            0.085,
            dice.between(0.7, 1.0),
        );
    }
    // Very small leaves on fine twigs, in a dome.
    for k in 0..9 {
        let lean = (k as f32 / 8.0 - 0.5) * 1.9;
        let tip = (0.5 + 0.46 * lean.sin(), 0.92 * lean.cos().max(0.35));
        leaf(Picture::Twiggy, (0.5, 0.0), tip, 0.007, 0.4);
        for n in 1..=11 {
            let f = n as f32 / 11.5;
            let at = (0.5 + (tip.0 - 0.5) * f, tip.1 * f);
            for side in [-1.0f32, 1.0] {
                let turn = lean + side * dice.between(0.5, 1.2);
                leaf(
                    Picture::Twiggy,
                    at,
                    (at.0 + 0.07 * turn.sin(), at.1 + 0.07 * turn.cos()),
                    0.022,
                    dice.between(0.7, 1.0),
                );
            }
        }
    }

    // Smaller copies for far away. A leaf that is half there still counts,
    // or crowns would thin out with distance.
    let mut sizes = Vec::new();
    let (mut size, mut shade, mut solid) = (N, shade, solid);
    for _ in 0..5 {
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
/// Lattices are laid out in quarters of a cell.
const FINE: i64 = 4;
/// A patch carries plants if it is at most so many cells wide.
pub const WIDEST: u32 = 64;
/// Up to this width in cells, plants are drawn in full.
pub const FULL_WITHIN: u32 = 32;
/// Up to this width in cells, a patch carries herbs.
pub const HERBS_WITHIN: u32 = 16;
/// The row that a plant of open ground carries in place of a row of the
/// ground table: it takes the open ground's colour.
pub const OPEN_GROUND: u8 = 255;

/// The candidates of one storey: how many quarters of a cell of the
/// planet's faces one of them has to itself, and within how many of its own
/// cells the stronger wins. With no spacing, every candidate keeps its place.
struct Lattice {
    cell: i64,
    spacing: f32,
    salt: u64,
}

/// Giants: a candidate to about 10 m, at least 13 m apart.
const GIANTS: Lattice = Lattice {
    cell: 16,
    spacing: 1.4,
    salt: 0x61a7,
};
/// The canopy: at least 3.8 m apart, about 137 trees to the hectare. Old
/// forests hold a few hundred stems to the hectare, of which only tens are
/// large; this leaves room for all else that grows in a forest.
const CANOPY: Lattice = Lattice {
    cell: 4,
    spacing: 1.6,
    salt: 0,
};
/// Under the trees: small trees and shrubs, sparser.
const UNDER: Lattice = Lattice {
    cell: 4,
    spacing: 2.2,
    salt: 0x0de5,
};
/// Bushes and what lies: at least 3 m apart.
const BRUSH: Lattice = Lattice {
    cell: 4,
    spacing: 1.25,
    salt: 0xb054,
};
/// Herbs: one place to about 0.6 m each way.
const HERBS: Lattice = Lattice {
    cell: 1,
    spacing: 0.0,
    salt: 0x4e2b,
};
/// The far layer of grass: one wide tuft to a cell.
const FAR: Lattice = Lattice {
    cell: 4,
    spacing: 0.0,
    salt: 0xfa57,
};
/// How far the far layer is drawn, as a share of the distance that trees are.
pub const FAR_REACH: f32 = 0.6;
/// Metres that the trees of the canopy keep clear of a giant's middle.
const ROOM_FOR_A_GIANT: f32 = 6.5;

/// The level at which a face's patches are one cell wide.
pub fn cell_level(radius: f64) -> u8 {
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
    let span = wide * FINE;
    let (x0, y0) = (i64::from(id.x) * span, i64::from(id.y) * span);
    let first = |c: i64| c.div_euclid(step) - margin;
    let last = |c: i64| (c + span - 1).div_euclid(step) + margin;
    let reach = lattice.spacing.ceil() as i64;
    let mut out = Vec::new();
    for j in first(y0)..=last(y0) {
        for i in first(x0)..=last(x0) {
            let own = candidate(seed, face, i, j);
            let mut keeps = true;
            'near: for dj in -reach..=reach {
                for di in -reach..=reach {
                    if (di, dj) == (0, 0) {
                        continue;
                    }
                    let other = candidate(seed, face, i + di, j + dj);
                    // Measured from this candidate, so that it is as exact
                    // far along a face as at its corner.
                    let (dx, dy) = (
                        di as f32 + other.at.0 - own.at.0,
                        dj as f32 + other.at.1 - own.at.1,
                    );
                    if (dx * dx + dy * dy).sqrt() < lattice.spacing && other.strength > own.strength
                    {
                        keeps = false;
                        break 'near;
                    }
                }
            }
            if keeps {
                // In the patch's own cells, counted from its corner.
                let along = |c: i64, c0: i64, at: f32| {
                    ((c * step - c0) as f32 + at * step as f32) / FINE as f32
                };
                out.push(((along(i, x0, own.at.0), along(j, y0, own.at.1)), own));
            }
        }
    }
    out
}

/// Those of a lattice that keep their place on a patch and whose own lot lies
/// under a share, with that lot. The lot is drawn first: of a million places all
/// but a few are passed over without looking at their neighbours.
fn kept_few(
    lattice: &Lattice,
    seed: u64,
    id: PatchId,
    wide: i64,
    share: f32,
) -> Vec<((f32, f32), Candidate, f32)> {
    let seed = seed ^ lattice.salt;
    let face = id.face as u64;
    let step = lattice.cell;
    let span = wide * FINE;
    let (x0, y0) = (i64::from(id.x) * span, i64::from(id.y) * span);
    let reach = lattice.spacing.ceil() as i64;
    let limit = (f64::from(share) * (1u64 << 40) as f64) as u64;
    let mut out = Vec::new();
    for j in y0.div_euclid(step)..=(y0 + span - 1).div_euclid(step) {
        for i in x0.div_euclid(step)..=(x0 + span - 1).div_euclid(step) {
            let lot = mix(seed ^ 0x10f7 ^ (face << 61) ^ ((i as u64) << 30) ^ j as u64) >> 24;
            if lot >= limit {
                continue;
            }
            let own = candidate(seed, face, i, j);
            let beaten = (-reach..=reach)
                .flat_map(|dj| (-reach..=reach).map(move |di| (di, dj)))
                .filter(|d| *d != (0, 0))
                .any(|(di, dj)| {
                    let other = candidate(seed, face, i + di, j + dj);
                    let (dx, dy) = (
                        di as f32 + other.at.0 - own.at.0,
                        dj as f32 + other.at.1 - own.at.1,
                    );
                    (dx * dx + dy * dy).sqrt() < lattice.spacing && other.strength > own.strength
                });
            let along = |c: i64, c0: i64, at: f32| {
                ((c * step - c0) as f32 + at * step as f32) / FINE as f32
            };
            let place = (along(i, x0, own.at.0), along(j, y0, own.at.1));
            let inside = |c: f32| (0.0..wide as f32).contains(&c);
            if !beaten && inside(place.0) && inside(place.1) {
                out.push((place, own, lot as f32 / (1u64 << 40) as f32));
            }
        }
    }
    out
}

/// What changes slowly over the ground, worked out once for every two
/// cells each way and shared by all that stands near. The places it is
/// worked out for are the same on a patch and on the patches it splits
/// into, so that a plant is judged alike on both.
struct Region {
    /// Metres over the sea to which it often comes (`Planet::floods`).
    floods: f32,
    steep: f32,
    climate: crate::biome::Climate,
    soil: crate::soil::Soil,
    /// Of what age the trees are.
    stand: crate::soil::Stand,
    /// How easily a storm makes gaps in a wood there.
    tears: f64,
    /// Metres that it lies lower than the country round it; below nought on a ridge.
    hollow: f32,
    /// How much of each row of the ground table there is here.
    amounts: Vec<f32>,
    bands: Vec<(f32, f32)>,
    /// Where on the planet, repeating as the drawing code's patterns do.
    spot: Vec3,
    /// How thick each kind stands in this stretch, once it has been asked.
    groves: Vec<std::cell::Cell<f32>>,
    /// The kinds that the climate and the light here suit, and how well:
    /// by the sort of ground and the storey, once they have been asked.
    suited: std::cell::RefCell<Vec<(Stand, Storey, Suited)>>,
}

type Suited = std::rc::Rc<[(usize, f32)]>;

impl Region {
    fn grove(&self, kind: usize) -> f32 {
        if self.groves[kind].get().is_nan() {
            self.groves[kind].set(ground::grove(self.spot, kind as f32));
        }
        self.groves[kind].get()
    }

    /// The share of the ground under trees, under bushes, and taken by
    /// other covers that stand as single figures.
    fn cover(&self) -> (f32, f32, f32) {
        let (mut shade, mut brush, mut taken) = (0.0f32, 0.0f32, 0.0f32);
        for (row, layer) in LAYERS.iter().enumerate() {
            match (layer.spread, layer.stand) {
                (Spread::Single, Stand::Trees | Stand::Caps) => shade += self.amounts[row],
                (Spread::Single, Stand::Floor) => brush += self.amounts[row],
                (Spread::Single, _) => taken += self.amounts[row],
                (Spread::Patches, _) => {}
            }
        }
        (shade.min(1.0), brush, taken)
    }

    /// The kinds of a storey that suit this stretch on ground of one sort,
    /// wherever on the lie of the land. Each kind has stretches of a few
    /// hundred metres where it leads and others where it is scarce.
    fn suited(&self, on: Stand, storey: Storey) -> Suited {
        let mut known = self.suited.borrow_mut();
        if let Some((_, _, list)) = known.iter().find(|(o, s, _)| (*o, *s) == (on, storey)) {
            return list.clone();
        }
        let shade = self.cover().0;
        // (What the ground makes of the rain. Where that is another country's,
        // some of what the climate would have still stands.)
        let wet = 0.25 * self.climate.rain + 0.75 * self.soil.wet as f32;
        let list: Suited = KINDS
            .iter()
            .enumerate()
            .filter(|(_, kind)| kind.on == on && kind.storey == storey)
            .filter_map(|(k, kind)| {
                let fit = kind.common
                    * share(kind.warmth, self.climate.warmth)
                    * share(kind.rain, wet)
                    * share(kind.shade, shade);
                (fit > 0.0).then(|| {
                    let grove = self.grove(k);
                    // Trees mix; flowers and bushes come in drifts, with
                    // little of a kind between them.
                    let thick = match storey {
                        Storey::Herb | Storey::Brush => 0.04 + 2.8 * grove * grove * grove,
                        _ => 0.25 + 1.5 * grove * grove,
                    };
                    (k, fit * thick)
                })
            })
            .collect();
        known.push((on, storey, list.clone()));
        list
    }
}

/// What the ground is like at one place of a patch.
struct Site<'a> {
    /// Metres from the patch centre, and the centre from the planet's.
    offset: Vec3,
    center: DVec3,
    /// Where on the planet, repeating as the drawing code's patterns do.
    place: Vec3,
    height: f32,
    lie: f32,
    /// Whether a river's water stands there.
    wet: bool,
    /// Of what age the trees are: by the region, or closer than that.
    stand: crate::soil::Stand,
    region: &'a Region,
}

impl std::ops::Deref for Site<'_> {
    type Target = Region;
    fn deref(&self) -> &Region {
        self.region
    }
}

impl Site<'_> {
    /// How far across a row's band this place lies, from 0 at its low rim
    /// to 1 at its high one; nothing if the place is outside the band.
    fn within(&self, row: usize) -> Option<f32> {
        let (start, width) = self.bands[row];
        (width > 0.0 && self.lie >= start && self.lie <= start + width)
            .then(|| (self.lie - start) / width)
    }

    /// Whether this place lies in a row's pool: its liquid gathers in the
    /// low part of its band, by the same rule as in the drawing code.
    fn pool(&self, row: usize) -> bool {
        let layer = &LAYERS[row];
        layer.pattern == Pattern::Pools
            && layer.spread == Spread::Patches
            && self.within(row).is_some_and(|across| across < layer.fill)
    }

    /// How well each kind of a storey fits here, on ground of one sort.
    fn fits(&self, on: Stand, storey: Storey, pool: bool) -> Vec<(usize, f32)> {
        self.suited(on, storey)
            .iter()
            .filter_map(|&(k, fit)| {
                let kind = &KINDS[k];
                let feet = match kind.feet {
                    Feet::Dry => !pool,
                    Feet::Wading => true,
                    Feet::Afloat => pool,
                };
                let mut fit = fit * share(kind.lie, self.lie);
                if kind.build == Build::Tuft && kind.bloom.1 > 0.0 && kind.leaf != Picture::Blades {
                    // Flowers stand in clumps of a few metres, with few
                    // of their kind between the clumps. Grasses spread evenly.
                    let block =
                        (self.offset.as_dvec3() + self.center).div_euclid(DVec3::splat(3.0));
                    let lot = mix(mix(block.x as i64 as u64)
                        ^ mix(block.y as i64 as u64).rotate_left(17)
                        ^ mix(block.z as i64 as u64).rotate_left(39)
                        ^ k as u64);
                    fit *= if lot % 16 < 3 { 2.4 } else { 0.03 };
                }
                (feet && fit > 0.0).then_some((k, fit))
            })
            .collect()
    }

    /// One of the kinds that fit, each as likely as it fits well.
    fn pick(fits: &[(usize, f32)], lot: f32) -> Option<usize> {
        let mut left = lot * fits.iter().map(|(_, f)| f).sum::<f32>();
        fits.iter()
            .find(|(_, f)| {
                left -= f;
                left < 0.0
            })
            .map(|(k, _)| *k)
    }

    /// How deep in an outcrop of crystals a place lies, from 0 outside to 1
    /// in its heart.
    fn outcrop(&self) -> f32 {
        let at = (self.center + self.offset.as_dvec3()) / 26.0;
        let near = crate::noise::value(at, 0x0c7a) as f32;
        let ragged = crate::noise::value(at * 3.7, 0x0c7b) as f32;
        let x = ((near + 0.22 * ragged - 0.10) / 0.34).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    }

    /// A tree or a cap, if a candidate of a storey has kept this place.
    fn tree(&self, own: &Candidate, storey: Storey) -> Option<Plant> {
        // Whatever the cover, no dry-footed tree stands in a pool.
        let pool = (0..LAYERS.len()).any(|row| self.pool(row));
        // Which cover's plant this is, if any: each takes its share of the lot.
        let mut lot = own.lots[0];
        let mut heart = 0.0;
        let common = LAYERS
            .iter()
            .position(|l| l.stand == Stand::Trees)
            .unwrap_or(0);
        for (row, layer) in LAYERS.iter().enumerate() {
            if matches!(layer.stand, Stand::Nothing | Stand::Floor) {
                continue;
            }
            let mut cover = match layer.spread {
                Spread::Single => self.amounts[row],
                Spread::Patches => {
                    if self.within(row).is_some() {
                        layer.fill
                    } else {
                        0.0
                    }
                }
            };
            // Crystals stand thicker than their painted figures tell, for
            // most of them are small.
            if matches!(
                layer.stand,
                Stand::Gypsum | Stand::Quartz | Stand::Frost | Stand::Glade | Stand::Glass
            ) {
                // They come in outcrops some tens of metres across, thick in
                // the heart and with bare ground between.
                heart = self.outcrop();
                cover = (cover * 4.5 * heart).min(0.9);
                if storey == Storey::Giant && heart < 0.7 {
                    cover = 0.0;
                }
            }
            // Dry-land trees do not stand in the tide; the lower storey
            // and giants need a forest about them.
            if layer.stand != Stand::Shore && self.height < self.floods {
                cover = 0.0;
            }
            if storey != Storey::Canopy {
                cover *= ((self.amounts[row] - 0.35) / 0.3).clamp(0.0, 1.0);
            }
            // A fungal wood is a wood: its trees are those that would stand
            // there on common soil. What is odd grows beneath them.
            let (on, row) = if layer.stand == Stand::Caps {
                (Stand::Trees, common)
            } else {
                (layer.stand, row)
            };
            let fits = self.fits(on, storey, pool);
            // Dead trees stand only where living ones do.
            let best = fits
                .iter()
                .filter(|(k, _)| !KINDS[*k].bare)
                .map(|(_, f)| *f)
                .fold(0.0, f32::max);
            // Where nothing fits well, fewer stand; giants only where
            // their place is right.
            let fit = if storey == Storey::Giant {
                best.min(1.0)
            } else {
                (best * 4.0).min(1.0)
            };
            let grown = matches!(on, Stand::Trees) && !matches!(storey, Storey::Giant);
            // Soil and age decide how close they stand.
            let close = if grown {
                // (Near the tree line they hold out in sheltered hollows, and
                // give up first on the ridges, where the wind is.)
                let shelter = 1.2 * (self.hollow / 5.0).clamp(-1.0, 1.0);
                (self.soil.holds * self.stand.share) as f32
                    * towards_the_tree_line(self.climate.warmth + shelter)
            } else {
                1.0
            };
            let stands = cover * fit * close;
            if lot >= stands || fits.is_empty() {
                lot -= stands.min(lot);
                continue;
            }
            let which = Self::pick(&fits, own.lots[1])?;
            let kind = &KINDS[which];
            // How it grew: in the open where its cover is thin, in a forest
            // where it is thick.
            let open = self.amounts[row] < 0.55 && kind.storey == Storey::Canopy;
            let any = own.strength as usize >> 3;
            let variant = if open { 0 } else { 1 + any % (VARIANTS - 1) };
            // No tree grows taller than its kind can, and that only where
            // it is warm and wet enough. Most are not full-grown.
            let site = self.soil.grows.min(1.0) as f32
                * ((self.climate.warmth + 6.0) / 16.0).clamp(0.5, 1.0);
            let (from, to) = (self.stand.from as f32, self.stand.to as f32);
            let grew = if grown {
                from + (to - from) * own.lots[2]
            } else {
                0.55 + 0.45 * own.lots[2]
            };
            let tall = match kind.build {
                Build::Cap => kind.tallest * (0.34 + 0.66 * own.lots[2] * own.lots[2]),
                // Many small ones and few large: they grow as long as they
                // are left alone, whatever the weather.
                Build::Crystal => {
                    // The largest in the heart of the outcrop.
                    let grown = own.lots[2] * own.lots[2];
                    kind.tallest * (0.16 + 0.34 * heart * heart + 0.50 * grown * heart)
                }
                _ => open_height(kind, open) * site * grew,
            };
            // Climbers take to some trees where they live, in the same
            // stretches where they cover the ground.
            let chance = KINDS
                .iter()
                .enumerate()
                .filter(|(_, climber)| climber.climbs)
                .map(|(k, climber)| {
                    let grove = self.grove(k);
                    share(climber.warmth, self.climate.warmth)
                        * share(climber.rain, self.climate.rain)
                        * grove
                        * grove
                })
                .fold(0.0, f32::max);
            let clad = kind.build == Build::Grown
                && !kind.bare
                && kind.storey != Storey::Under
                && ((own.strength >> 9) & 0xff) as f32 / 256.0 < chance * 1.3;
            return Some(Plant {
                offset: self.offset.to_array(),
                height: tall,
                turn: own.lots[3] * std::f32::consts::TAU,
                shape: (which * VARIANTS + variant) as u16,
                row: row as u8,
                warmth: self.climate.warmth,
                rain: self.climate.rain,
                tint: own.lots[1],
                clad,
                far: false,
                stone: self.dress(which, own.lots[3]),
            });
        }
        None
    }

    /// A bush or a herb, if a candidate has kept this place. These grow on
    /// open ground and under trees, and in marshes; never on a cover that
    /// has no plants of its own, such as glass, salt, snow or bare rock.
    ///
    /// With `far`, only grasses are chosen: they are the far layer, which
    /// carries a meadow on beyond where its herbs are drawn one by one.
    fn low(&self, own: &Candidate, storey: Storey, far: bool) -> Option<Plant> {
        if self.height < self.floods || self.steep > 0.8 {
            return None;
        }
        let (mut on, mut pool, mut row_of) = (Stand::Floor, false, OPEN_GROUND);
        let mut before = false;
        for (row, layer) in LAYERS.iter().enumerate() {
            if layer.spread != Spread::Patches || self.within(row).is_none() {
                continue;
            }
            // On odd soil grows what would grow there otherwise, in the
            // soil's own colour; not in its pools.
            let odd = matches!(
                layer.cover,
                Some(
                    crate::biome::Cover::RedWeed
                        | crate::biome::Cover::SeepHeath
                        | crate::biome::Cover::Glowmire
                )
            );
            if odd && !self.pool(row) {
                row_of = row as u8;
                continue;
            }
            // Under great fungi, and where the land is as it was before
            // there were trees, the floor is not bare either: what grows in
            // the shade of a wood grows there, in that ground's colour.
            if matches!(layer.stand, Stand::Caps | Stand::Before) && !self.pool(row) {
                row_of = row as u8;
                before |= layer.stand == Stand::Before;
                continue;
            }
            if layer.stand != Stand::Marsh {
                return None;
            }
            (on, pool, row_of) = (layer.stand, self.pool(row), row as u8);
        }
        let (shade, brush, taken) = self.cover();
        let room = (1.0 - taken).max(0.0);
        // Brush is thin in the open, thick where the table has bushes, and
        // middling under trees.
        let cover = match (on, storey) {
            (Stand::Floor, Storey::Brush) => room * (0.12 + 3.0 * brush + 0.5 * shade).min(1.0),
            _ => room,
        };
        let mut fits = self.fits(on, storey, pool);
        if storey == Storey::Herb && on == Stand::Floor {
            // Fungi: not strewn, but where the edge of their threads is, in
            // arcs and troops; and thick in a fungal wood.
            let caps: f32 = LAYERS
                .iter()
                .zip(&self.amounts)
                .filter(|(l, _)| l.stand == Stand::Caps)
                .map(|(_, a)| *a)
                .sum();
            let at = self.center + self.offset.as_dvec3();
            for (k, fit) in &mut fits {
                if KINDS[*k].build == Build::Cap {
                    *fit *= crate::fruit::troops(at, *k as u64) * (1.0 + 9.0 * caps);
                }
            }
        }
        if on == Stand::Floor {
            // Among what stood there before there were trees nothing flowers.
            let old: f32 = LAYERS
                .iter()
                .zip(&self.amounts)
                .filter(|(l, _)| l.stand == Stand::Before)
                .map(|(_, a)| *a)
                .sum();
            if old > 0.0 {
                for (k, fit) in &mut fits {
                    if KINDS[*k].bloom.1 > 0.0 {
                        *fit *= 1.0 - old;
                    }
                }
            }
        }
        if before {
            // (Neither grass nor flower was there yet: fern, moss and fungus.)
            fits.retain(|(k, _)| KINDS[*k].leaf != Picture::Blades && KINDS[*k].bloom.1 == 0.0);
        }
        if far {
            fits.retain(|(k, _)| KINDS[*k].leaf == Picture::Blades);
        }
        let mut covered = false;
        if on == Stand::Floor {
            // Grass is the cover that the ground is painted with: it stands
            // where that cover lies, and hardly where the earth shows.
            let closed =
                ground::closed_cover(self.climate.rain, self.climate.warmth, shade, self.steep);
            covered = ground::thatch(self.place) < closed;
            if !covered {
                for (k, fit) in &mut fits {
                    if KINDS[*k].leaf == Picture::Blades {
                        *fit *= 0.1;
                    }
                }
            }
        }
        let total: f32 = fits.iter().map(|(_, f)| f).sum();
        // Where the cover lies it is whole (the owner: "largely uninterrupted
        // grassfields", "densely vegetated forest floor"): every place of it
        // has its plant, of whatever grows there. Where the earth shows, only
        // as many stand as fit.
        let stands = if covered && storey == Storey::Herb && total > 0.0 {
            room
        } else {
            cover * total.min(1.0)
        };
        if own.lots[0] >= stands {
            return None;
        }
        let which = Self::pick(&fits, own.lots[1])?;
        Some(Plant {
            offset: self.offset.to_array(),
            // Grass stands higher and lower in clumps of a few metres.
            height: KINDS[which].tallest
                * (0.55 + 0.45 * own.lots[2])
                * if KINDS[which].leaf == Picture::Blades {
                    0.7 + 0.6
                        * ground::grove(
                            ((self.center + self.offset.as_dvec3()) * 60.0)
                                .rem_euclid(DVec3::splat(1024.0))
                                .as_vec3(),
                            77.0,
                        )
                } else {
                    1.0
                },
            turn: own.lots[3] * std::f32::consts::TAU,
            shape: (which * VARIANTS + (own.strength as usize >> 3) % VARIANTS) as u16,
            row: row_of,
            warmth: self.climate.warmth,
            rain: self.climate.rain,
            tint: own.lots[1],
            clad: false,
            far,
            stone: self.dress(which, own.lots[3]),
        })
    }

    /// The colours of a fungus that stands here; nothing for other plants.
    fn dress(&self, kind: usize, lot: f32) -> [u8; 4] {
        if KINDS[kind].build != Build::Cap {
            return [0; 4];
        }
        let at = self.center + self.offset.as_dvec3();
        if KINDS[kind].paint.is_some() {
            return crate::fruit::plain(lot);
        }
        crate::fruit::dressed(KINDS[kind].hues, at, kind as u64, lot)
    }
}

/// The shelf fungi on a tree: some to a trunk, one above the other on the
/// side that the weather comes to, and most trees have none.
fn shelves(tree: &Plant, center: DVec3) -> Vec<Plant> {
    let kind = tree.kind();
    if kind.build != Build::Grown || kind.stilts || tree.height < 5.0 {
        return Vec::new();
    }
    let seed = mix(u64::from(tree.turn.to_bits()) << 20 ^ u64::from(tree.height.to_bits()));
    let lot = |n: u64| (mix(seed ^ n) >> 40) as f32 / (1u64 << 24) as f32;
    let damp = ((tree.rain - 0.40) / 0.35).clamp(0.0, 1.0);
    if lot(0) > damp * if kind.bare { 0.9 } else { 0.22 } {
        return Vec::new();
    }
    let sorts: Vec<usize> = KINDS
        .iter()
        .enumerate()
        .filter(|(_, k)| k.on == Stand::Trunk)
        .map(|(k, _)| k)
        .collect();
    let which = sorts[(lot(1) * 0.999 * sorts.len() as f32) as usize];
    let foot = center + Vec3::from(tree.offset).as_dvec3();
    let up = foot.normalize();
    let east = up.cross(DVec3::Y).normalize_or(DVec3::X);
    let north = up.cross(east);
    let side = lot(2) * std::f32::consts::TAU;
    (0..2 + (lot(3) * 5.0) as u64)
        .map(|n| {
            let at = |k: u64| lot(16 + 8 * n + k);
            let turn = side + 1.3 * (at(0) - 0.5);
            let high = 0.35 + 0.32 * n as f32 + 0.22 * at(1);
            // Half as thick as the trunk is there, and a little within it.
            let part = high / tree.height;
            let thick = 0.5 / kind.slender * tree.height;
            let r = thick * (1.0 + 0.5 * (-part * 28.0).exp()) * (1.0 - 0.5 * part) * 0.80;
            let out = east * f64::from(turn.cos()) + north * f64::from(turn.sin());
            let place = foot + up * f64::from(high) + out * f64::from(r);
            Plant {
                offset: (place - center).as_vec3().to_array(),
                height: KINDS[which].tallest * (0.6 + 0.7 * at(2)),
                turn,
                shape: (which * VARIANTS + (at(3) * 2.999) as usize) as u16,
                row: OPEN_GROUND,
                tint: at(4) * 0.99,
                clad: false,
                far: false,
                stone: crate::fruit::plain(at(5)),
                ..*tree
            }
        })
        .collect()
}

/// Steps of far wood: the last is seen some thirty times as far as single trees
/// are. See [`Clump`].
pub const FAR_STEPS: u32 = 5;

/// A clump of far wood.
///
/// Of the trees too far off to be drawn one by one a quarter is kept at each
/// doubling of the distance, by a lot that is the tree's own, and drawn twice as
/// wide: so as much ground lies under wood as before, a tree of a further step is
/// always one of the nearer ones too, and none ever moves. It is not drawn
/// higher, for the line of the woods against the sky must stay where it is.
/// (After Cook, Halstead, Planck and Ryu, 2007, "Stochastic simplification of
/// aggregate detail".)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clump {
    /// From 1: how often the distance has doubled.
    pub step: u32,
    /// Whether it is of conifers.
    pub spires: bool,
    /// Whether of giants among them, whose trunks are seen from afar.
    pub giants: bool,
    /// Whether it is of bushes and tall grass, not of trees.
    pub low: bool,
    /// Metres from the patch centre, on the ground; how high; how far out.
    pub offset: [f32; 3],
    pub height: f32,
    pub reach: f32,
    pub turn: f32,
    pub row: u8,
    pub warmth: f32,
    pub rain: f32,
    pub tint: f32,
    /// The tint of its kind's leaves on the colour of its ground.
    pub leaves: [f32; 3],
}

/// The far wood on a patch: that of the two steps for which patches of its size
/// are drawn.
///
/// Step k is seen between 0.4 and 0.8 times the quality times the width of a patch
/// of 64 cells doubled k times. Ground there is of patches half and a quarter as
/// wide as that.
#[allow(clippy::too_many_arguments)]
pub fn far_wood(
    seed: u64,
    radius: f64,
    pull: crate::gravity::Pull,
    floods: f32,
    id: PatchId,
    center: DVec3,
    points: &[SurfacePoint],
    // As for `stand`: the country at large, and its rock.
    under: &dyn Fn(DVec3) -> (f64, crate::rock::Kind),
) -> Vec<Clump> {
    let Some(cells) = cell_level(radius)
        .checked_sub(id.level)
        .and_then(|l| 1u32.checked_shl(u32::from(l)))
        .filter(|c| (WIDEST / 2..=WIDEST << (FAR_STEPS - 1)).contains(c))
    else {
        return Vec::new();
    };
    // (Half the width of the widest patch with trees carries the first step.)
    let nearer = (2 * cells / WIDEST).ilog2();
    let steps = [nearer, nearer + 1].map(|k| (1..=FAR_STEPS).contains(&k).then_some(k));
    let share = |k: u32| 0.25f32.powi(k as i32);
    let most = steps
        .iter()
        .flatten()
        .map(|k| share(*k))
        .fold(0.0, f32::max);
    let high = center.normalize().y.powi(2) as f32;
    let floods = floods * (1.0 - 1.5 * high).max(0.3);
    let seed = derive(seed, Subsystem::Flora, 0);
    let ground = Lie {
        pull,
        floods,
        center,
        points,
        id,
        seed,
        under,
    };
    let taller = crate::laws::stands_taller(pull);
    let mut out = Vec::new();
    ground.asked(cells, |site| {
        for (lattice, storey) in [(&GIANTS, Storey::Giant), (&CANOPY, Storey::Canopy)] {
            for (place, own, lot) in kept_few(lattice, seed, id, i64::from(cells), most) {
                let site = site(place);
                if site.wet {
                    continue;
                }
                let Some(tree) = site.tree(&own, storey) else {
                    continue;
                };
                let kind = tree.kind();
                let spires = kind.build == Build::Whorled;
                let leafy = spires || matches!(kind.build, Build::Grown | Build::Palm);
                if !leafy || kind.bare || tree.height < 3.0 {
                    continue;
                }
                // In the open they grow wider (`grow`).
                let open = !spires && (tree.shape as usize).is_multiple_of(VARIANTS);
                let crown = kind.crown.0 * if open { 1.4 } else { 1.1 };
                for step in steps.into_iter().flatten().filter(|k| lot < share(*k)) {
                    out.push(Clump {
                        step,
                        spires,
                        giants: spires && storey == Storey::Giant,
                        low: false,
                        offset: tree.offset,
                        height: tree.height * taller,
                        reach: crown * tree.height * (1u32 << step) as f32,
                        turn: tree.turn,
                        row: tree.row,
                        warmth: tree.warmth,
                        rain: tree.rain,
                        tint: tree.tint,
                        leaves: kind.foliage,
                    });
                }
            }
        }
        // Bushes and tall grass, for the two nearest steps: from where trees
        // stand as bodies no more, the land between them is not paint alone
        // (the owner: "pick the same optimised answer to them as we did for
        // trees"). Farther off nobody tells a bush from the ground.
        let near = steps.into_iter().flatten().filter(|k| *k <= 2);
        if near.clone().next().is_some() {
            for (place, own, lot) in kept_few(&BRUSH, seed, id, i64::from(cells), most) {
                let site = site(place);
                if site.wet {
                    continue;
                }
                let Some(bush) = site.low(&own, Storey::Brush, false) else {
                    continue;
                };
                let kind = bush.kind();
                let leafy = matches!(kind.build, Build::Bush | Build::Tuft | Build::Mound);
                if !leafy || kind.bare || kind.dead != Dead::No || bush.height < 0.8 {
                    continue;
                }
                for step in near.clone().filter(|k| lot < share(*k)) {
                    out.push(Clump {
                        step,
                        spires: false,
                        giants: false,
                        low: true,
                        offset: bush.offset,
                        height: bush.height * taller,
                        reach: kind.crown.0.max(0.5) * bush.height * (1u32 << step) as f32,
                        turn: bush.turn,
                        row: bush.row,
                        warmth: bush.warmth,
                        rain: bush.rain,
                        tint: bush.tint,
                        leaves: kind.foliage,
                    });
                }
            }
        }
    });
    out.sort_by_key(|c| (c.step, c.spires, c.giants, c.low));
    out
}

/// How many shapes far wood has: bushes, three of conifers, three of giant ones,
/// and three of broad crowns.
pub const CLUMPS: usize = 10;

/// Which of them a clump is. A clump of a further step stands for more trees: for
/// four, for sixteen, for sixty-four and more. It shows more of them, and each
/// slimmer. (Once all showed four, as wide as it took: pyramids on the skyline,
/// of which the owner said "the triangles look fugly too".)
pub fn clump_shape(clump: &Clump) -> usize {
    if clump.low {
        return 0;
    }
    let first = match (clump.spires, clump.giants) {
        (true, false) => 0,
        (true, true) => 3,
        _ => 6,
    };
    first + clump.step.clamp(1, 3) as usize
}

/// The shapes of far wood, broad crowns and then conifers: from -1 to 1 along the
/// ground and one unit tall. They go on beneath the ground, which is not level
/// under something so wide.
pub fn clumps() -> [Shape; CLUMPS] {
    [
        bushes(),
        conifers(4, false),
        conifers(16, false),
        conifers(40, false),
        conifers(4, true),
        conifers(16, true),
        conifers(40, true),
        crowns(4),
        crowns(16),
        crowns(28),
    ]
}

/// A stand of conifers: so many slim trees, unlike in height, and the dark of
/// the wood between them. Each is a few skirts of boughs, one above the other and
/// each turned against the last, so that its outline is ragged. (Bodies and not
/// pictures, for they are flown over.)
///
/// `giants`: a great red trunk, bare for a good part of its height, and boughs
/// about it thin enough to see it between them. (The owner, of the first, which
/// were all green: "you dont notice the wooden texture in the back-rows".)
fn conifers(many: usize, giants: bool) -> Shape {
    let mut dice = Dice(mix(0xfa51 ^ many as u64));
    let mut shape = Shape::tinted([1.0; 3]);
    let (skirts, sides) = match many {
        0..=4 if giants => (7, 5),
        5..=16 if giants => (4, 3),
        _ if giants => (3, 3),
        0..=4 => (5, 5),
        5..=16 => (3, 3),
        _ => (2, 3),
    };
    let corner = |shape: &mut Shape, at: Vec3, part: f32| shape.corner(at, part);
    roof(&mut shape, 0.40, &mut dice);
    // As much ground lies under all as under four broad ones.
    let wide = 0.86 / (many as f32).sqrt();
    for k in 0..many {
        // Spread evenly, each a little astray.
        let turn = 2.399_963 * k as f32 + dice.between(-0.25, 0.25);
        let out = ((k as f32 + 0.5) / many as f32).sqrt() * 0.92;
        let foot = Vec3::new(turn.cos(), 0.0, turn.sin()) * out;
        // (The first is the tree that the clump stands on.)
        let tall = if k == 0 { 1.0 } else { dice.between(0.60, 1.0) };
        let wide = wide * dice.between(0.75, 1.2);
        let lean = Vec3::new(dice.between(-1.0, 1.0), 0.0, dice.between(-1.0, 1.0)) * 0.05 * wide;
        let part = 1.0 + dice.roll() * 0.99;
        let first = dice.between(0.0, std::f32::consts::TAU);
        if giants {
            // (A quarter as thick at its foot as its crown is wide, as both of
            // the giant kinds are; in the red of their bark.)
            let green = std::mem::replace(&mut shape.tint, [0.225, 0.088, 0.048]);
            let thick = 0.30 * wide;
            let sides = if many <= 4 { 5 } else { 3 };
            let top = corner(&mut shape, foot + Vec3::Y * 0.97 * tall, 0.15);
            let ring: Vec<u16> = (0..sides)
                .map(|side| {
                    let a = first + std::f32::consts::TAU * side as f32 / sides as f32;
                    let out = Vec3::new(a.cos(), 0.0, a.sin()) * thick;
                    corner(&mut shape, foot + out, 0.15)
                })
                .collect();
            for side in 0..sides {
                shape.triangle(ring[side], ring[(side + 1) % sides], top, foot);
            }
            shape.tint = green;
        }
        let low = if giants { 0.36 * tall } else { 0.14 };
        for n in 0..skirts {
            // From below: each narrower, and its top well within the next.
            let t = n as f32 / skirts as f32;
            let hem = low + (tall - low) * t;
            let peak = if n + 1 == skirts {
                tall
            } else if giants {
                hem + 0.045
            } else {
                low + (tall - low) * (t + 1.75 / skirts as f32).min(0.97)
            };
            let reach = wide * (1.0 - t).powf(0.85) * dice.between(0.88, 1.1);
            let tip = corner(&mut shape, foot + lean * n as f32 + Vec3::Y * peak, part);
            let hems: Vec<u16> = (0..sides)
                .map(|side| {
                    let a = first
                        + std::f32::consts::TAU * (side as f32 + 0.5 * n as f32) / sides as f32;
                    let droop = (tall - low) / skirts as f32
                        * dice.between(0.0, 0.35)
                        * if giants { 0.4 } else { 1.0 };
                    let out = Vec3::new(a.cos(), 0.0, a.sin()) * reach * dice.between(0.75, 1.15);
                    corner(&mut shape, foot + out + Vec3::Y * (hem - droop), part)
                })
                .collect();
            for side in 0..sides {
                shape.triangle(
                    hems[side],
                    hems[(side + 1) % sides],
                    tip,
                    foot + Vec3::Y * (hem - 0.1),
                );
            }
        }
    }
    shape
}

/// The wood between the trees of a clump: a low roof over all, and its edge down
/// into the ground.
fn roof(shape: &mut Shape, high: f32, dice: &mut Dice) {
    let part = 1.05;
    let top = shape.corner(Vec3::Y * high, part);
    let rims: Vec<[u16; 2]> = (0..7)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / 7.0;
            let out = Vec3::new(a.cos(), 0.0, a.sin()) * dice.between(0.84, 1.0);
            let high = high * dice.between(0.40, 0.75);
            [high, -0.6].map(|y| shape.corner(out + Vec3::Y * y, part))
        })
        .collect();
    for k in 0..7 {
        let (a, b) = (rims[k], rims[(k + 1) % 7]);
        shape.triangle(a[0], b[0], top, Vec3::Y * -0.6);
        shape.triangle(a[1], b[1], b[0], Vec3::Y * -0.6);
        shape.triangle(a[1], b[0], a[0], Vec3::Y * -0.6);
    }
}

/// A tree or a bush of a clump: round rings one above the other, from below (how
/// far out, how high), and its top.
fn lump(
    shape: &mut Shape,
    foot: Vec3,
    wide: f32,
    rings: &[(f32, f32)],
    sides: u16,
    dice: &mut Dice,
) {
    let part = 1.0 + dice.roll() * 0.99;
    let lean = dice.between(0.0, 1.2);
    let ring = |shape: &mut Shape, (r, high): (f32, f32), dice: &mut Dice| -> Vec<u16> {
        (0..sides)
            .map(|side| {
                let a = std::f32::consts::TAU * f32::from(side) / f32::from(sides) + lean;
                let out = Vec3::new(a.cos(), 0.0, a.sin()) * r * wide * dice.between(0.86, 1.12);
                shape.corner(foot + out + Vec3::Y * high, part)
            })
            .collect()
    };
    let (top, rings) = rings.split_last().expect("a top");
    let all: Vec<Vec<u16>> = rings.iter().map(|at| ring(shape, *at, dice)).collect();
    let tip = shape.corner(foot + Vec3::Y * top.1, part);
    let sides = usize::from(sides);
    for (n, low) in all.iter().enumerate() {
        let inside = foot + Vec3::Y * (rings[n].1 - 0.3);
        for side in 0..sides {
            let next = (side + 1) % sides;
            if let Some(up) = all.get(n + 1) {
                shape.triangle(low[side], up[side], low[next], inside);
                shape.triangle(low[next], up[side], up[next], inside);
            } else {
                shape.triangle(low[side], tip, low[next], inside);
            }
        }
    }
}

/// Bushes, four of them. They are low and far and many, so they are plain.
fn bushes() -> Shape {
    let mut dice = Dice(mix(0xfa52));
    let mut shape = Shape::tinted([1.0; 3]);
    for k in 0..4 {
        let turn = std::f32::consts::FRAC_PI_2 * k as f32 + dice.between(-0.3, 0.3);
        let foot = Vec3::new(turn.cos(), 0.0, turn.sin()) * dice.between(0.42, 0.58);
        let wide = dice.between(0.50, 0.62);
        let top = if k == 0 {
            1.0
        } else {
            dice.between(0.74, 0.96)
        };
        lump(
            &mut shape,
            foot,
            wide,
            &[(0.9, -0.6), (0.9, 0.6 * top), (0.0, top)],
            4,
            &mut dice,
        );
    }
    shape
}

/// Broad crowns, so many of them, unlike in size and height. Four stand each on
/// its own; of more the lower parts are not seen, and a roof is under them.
fn crowns(many: usize) -> Shape {
    let mut dice = Dice(mix(0xfa50 ^ (many as u64 & !4)));
    let mut shape = Shape::tinted([1.0; 3]);
    if many > 4 {
        roof(&mut shape, 0.52, &mut dice);
    }
    for k in 0..many {
        // Spread evenly, each a little astray.
        let turn = 2.399_963 * k as f32 + dice.between(-0.25, 0.25);
        let out = ((k as f32 + 0.5) / many as f32).sqrt() * 0.86;
        let foot = Vec3::new(turn.cos(), 0.0, turn.sin()) * out;
        // As much ground lies under many as under four.
        let wide = 1.06 / (many as f32).sqrt() * dice.between(0.84, 1.14);
        // (The first is the tree that the clump stands on.)
        let top = if k == 0 {
            1.0
        } else {
            dice.between(0.70, 0.98)
        };
        let at = |r: f32, high: f32| (r, if high > 0.0 { high * top } else { high });
        // (From the second step on a tree is some ten dots wide: a low dome.)
        let (rings, sides): (&[(f32, f32)], u16) = match many {
            0..=4 => (
                &[at(0.80, -0.6), at(1.0, 0.45), at(0.66, 0.84), at(0.0, 1.0)],
                5,
            ),
            5..=16 => (&[at(1.0, 0.62), at(0.0, 1.0)], 5),
            _ => (&[at(1.0, 0.68), at(0.0, 1.0)], 4),
        };
        lump(&mut shape, foot, wide, rings, sides, &mut dice);
    }
    shape
}

/// The plants that stand on a patch, given its ground. `points` are the
/// patch's rows of `PATCH_CELLS + 1` points.
#[allow(clippy::too_many_arguments)]
pub fn stand(
    seed: u64,
    radius: f64,
    pull: crate::gravity::Pull,
    floods: f32,
    id: PatchId,
    center: DVec3,
    points: &[SurfacePoint],
    // Of a direction: how high the country lies at large there, and on what
    // rock.
    under: &dyn Fn(DVec3) -> (f64, crate::rock::Kind),
) -> Vec<Plant> {
    let Some(cells) = cells_across(radius, id) else {
        return Vec::new();
    };
    // The tide is less the further from the equator (`Sky::tide`).
    let high = center.normalize().y.powi(2) as f32;
    let floods = floods * (1.0 - 1.5 * high).max(0.3);
    let seed = derive(seed, Subsystem::Flora, 0);
    let wide = i64::from(cells);
    let cell = (std::f64::consts::FRAC_PI_2 * radius / (1u64 << cell_level(radius)) as f64) as f32;
    let ground = Lie {
        pull,
        floods,
        center,
        points,
        id,
        seed,
        under,
    };
    ground.asked(cells, |site| {
        strewn(site, seed, id, cells, wide, cell, center)
    })
}

/// The ground of a patch, for whoever wants to know what would grow on it.
struct Lie<'a> {
    pull: crate::gravity::Pull,
    floods: f32,
    center: DVec3,
    /// The patch's rows of `PATCH_CELLS + 1` points.
    points: &'a [SurfacePoint],
    id: PatchId,
    seed: u64,
    /// Of a direction: how high the country lies at large there, and on what
    /// rock.
    under: &'a dyn Fn(DVec3) -> (f64, crate::rock::Kind),
}

impl Lie<'_> {
    /// Hands over who can tell what the ground is like at a place, told in cells
    /// from the corner of a patch so many cells wide.
    fn asked<T>(
        &self,
        cells: u32,
        run: impl for<'r> FnOnce(&'r dyn Fn((f32, f32)) -> Site<'r>) -> T,
    ) -> T {
        let Self {
            pull,
            floods,
            center,
            points,
            id,
            seed,
            under,
        } = *self;
        let (wide, n) = (i64::from(cells), PATCH_CELLS as usize);

        // The country at large, every eight cells: the same places on a patch
        // and on those that it splits into, as far as those are wide enough.
        let coarse = (cells / 8).max(1) as usize;
        let country: Vec<std::cell::OnceCell<(f64, crate::rock::Kind)>> = (0..(coarse + 1).pow(2))
            .map(|_| std::cell::OnceCell::new())
            .collect();
        let country = |x: f64, y: f64| {
            let at = |i: usize, j: usize| {
                *country[j * (coarse + 1) + i]
                    .get_or_init(|| under(id.direction(i as u32, j as u32, coarse as u32)))
            };
            let (x, y) = (x * coarse as f64, y * coarse as f64);
            let (i, j) = ((x as usize).min(coarse - 1), (y as usize).min(coarse - 1));
            let (fx, fy) = (x - i as f64, y - j as f64);
            let row = |j: usize| at(i, j).0 * (1.0 - fx) + at(i + 1, j).0 * fx;
            let high = row(j) * (1.0 - fy) + row(j + 1) * fy;
            let near = |f: f64| usize::from(f > 0.5);
            (high, at(i + near(fx), j + near(fy)).1)
        };

        // Regions: every two cells each way, at points of the patch's ground.
        let stride = (n * 2 / cells as usize).clamp(1, n);
        let across = n / stride + 1;
        let regions: Vec<std::cell::OnceCell<Region>> = (0..across * across)
            .map(|_| std::cell::OnceCell::new())
            .collect();
        let region = |i: usize, j: usize| -> &Region {
            regions[j * across + i].get_or_init(|| {
                let p = &points[j * stride * (n + 1) + i * stride];
                let offset = Vec3::from(p.offset);
                let up = (center + offset.as_dvec3()).normalize().as_vec3();
                let facing = Vec3::from(p.normal);
                let slope = 1.0 - facing.normalize_or(up).dot(up).clamp(0.0, 1.0);
                let steep = ((slope - 0.05) / 0.15).clamp(0.0, 1.0);
                let climate = crate::biome::Climate {
                    warmth: p.climate[0] - p.height.max(0.0) * pull.cools() as f32,
                    rain: p.climate[1],
                    strange: p.climate[2],
                    crystal: p.climate[3],
                    pocket: p.climate[4],
                    kind: p.climate[5],
                };
                let amounts = ground::amounts(climate, p.height, steep);
                let share = |k: usize| (k * stride) as f64 / n as f64;
                let (high, rock) = country(share(i), share(j));
                let below = crate::soil::Under {
                    rain: f64::from(climate.rain),
                    warmth: f64::from(climate.warmth),
                    lean: libm::acos(f64::from(facing.normalize_or(up).dot(up).clamp(0.0, 1.0))),
                    hollow: high - f64::from(p.height),
                    over_water: f64::from(-p.river[0]),
                    rock,
                };
                let soil = crate::soil::Soil::of(&below);
                let tears = crate::soil::tears(&below, soil.deep);
                Region {
                    soil,
                    stand: crate::soil::Stand::at(center + offset.as_dvec3(), tears, seed),
                    tears,
                    hollow: below.hollow as f32,
                    floods,
                    steep,
                    climate,
                    bands: ground::bands(&amounts),
                    amounts,
                    spot: (center + offset.as_dvec3())
                        .rem_euclid(DVec3::splat(1024.0))
                        .as_vec3(),
                    groves: vec![std::cell::Cell::new(f32::NAN); KINDS.len()],
                    suited: std::cell::RefCell::default(),
                }
            })
        };
        // The ground at a place of the patch. Places beyond the patch's edge
        // are judged by the ground at the edge.
        let site = |place: (f32, f32)| -> Site {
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
            let offset = Vec3::new(
                blend(&|p| p.offset[0]),
                blend(&|p| p.offset[1]),
                blend(&|p| p.offset[2]),
            );
            let spot = (center + offset.as_dvec3())
                .rem_euclid(DVec3::splat(1024.0))
                .as_vec3();
            let near = |g: f32| ((g / stride as f32).round() as usize).min(across - 1);
            let region = region(near(gx), near(gy));
            // From afar the regions are wider than two cells, and the gaps of a
            // wood would lie elsewhere than from near: they are asked for where
            // the near ground asks, at every second cell.
            let stand = if stride * cells as usize > n * 2 {
                let of = |g: f32, own: f32| {
                    ((own / 2.0).round() * 2.0 / wide as f32 * n as f32).clamp(0.0, n as f32) - g
                };
                let (east, south) = (
                    Vec3::from(corner(1, 0).offset) - Vec3::from(corner(0, 0).offset),
                    Vec3::from(corner(0, 1).offset) - Vec3::from(corner(0, 0).offset),
                );
                let to = offset + east * of(gx, place.0) + south * of(gy, place.1);
                crate::soil::Stand::at(center + to.as_dvec3(), region.tears, seed)
            } else {
                region.stand
            };
            Site {
                stand,
                offset,
                center,
                place: spot,
                height: blend(&|p| p.height),
                lie: ground::lie_of_the_land(spot),
                wet: corner(0, 0).river[0] > -0.4,
                region,
            }
        };

        run(&site)
    }
}

#[allow(clippy::too_many_arguments)]
fn strewn<'r>(
    site: &'r dyn Fn((f32, f32)) -> Site<'r>,
    seed: u64,
    id: PatchId,
    cells: u32,
    wide: i64,
    cell: f32,
    center: DVec3,
) -> Vec<Plant> {
    let inside = |place: (f32, f32)| {
        place.0 >= 0.0 && place.0 < wide as f32 && place.1 >= 0.0 && place.1 < wide as f32
    };
    let mut plants = Vec::new();
    // Giants first, and those just beyond the patch's edge too: the trees
    // of the canopy make room for them.
    let mut giants: Vec<(f32, f32)> = Vec::new();
    for (place, own) in kept(&GIANTS, seed, id, wide, 1) {
        if let Some(plant) = site(place).tree(&own, Storey::Giant) {
            giants.push(place);
            if inside(place) {
                plants.push(plant);
            }
        }
    }
    let clear = |place: (f32, f32), of: &[(f32, f32)], room: f32| {
        of.iter().all(|g| {
            let (dx, dy) = ((g.0 - place.0) * cell, (g.1 - place.1) * cell);
            (dx * dx + dy * dy).sqrt() > room
        })
    };
    // Then the canopy.
    let mut trunks: Vec<(f32, f32)> = Vec::new();
    for (place, own) in kept(&CANOPY, seed, id, wide, 0) {
        if !inside(place) || !clear(place, &giants, ROOM_FOR_A_GIANT) {
            continue;
        }
        if let Some(plant) = site(place).tree(&own, Storey::Canopy) {
            trunks.push(place);
            plants.push(plant);
        }
    }
    // Shelves on some of the trunks, where it is damp.
    let shelved: Vec<Plant> = if cells <= HERBS_WITHIN {
        plants.iter().flat_map(|p| shelves(p, center)).collect()
    } else {
        Vec::new()
    };
    plants.extend(shelved);
    // Then what lives under it, clear of every trunk.
    for (place, own) in kept(&UNDER, seed, id, wide, 0) {
        if !inside(place) || !clear(place, &trunks, 1.5) || !clear(place, &giants, 4.0) {
            continue;
        }
        if let Some(plant) = site(place).tree(&own, Storey::Under) {
            plants.push(plant);
        }
    }
    // Then bushes and what lies, between the trunks.
    for (place, own) in kept(&BRUSH, seed, id, wide, 0) {
        if !inside(place) || !clear(place, &trunks, 1.2) || !clear(place, &giants, 3.5) {
            continue;
        }
        if let Some(plant) = site(place).low(&own, Storey::Brush, false) {
            plants.push(plant);
        }
    }
    // And herbs, on the finest ground only: they are seen from near.
    if cells <= HERBS_WITHIN {
        for (place, own) in kept(&HERBS, seed, id, wide, 0) {
            if !inside(place) {
                continue;
            }
            if let Some(plant) = site(place).low(&own, Storey::Herb, false) {
                plants.push(plant);
            }
        }
    }
    // And the far layer of grass, on ground one step coarser too. (Tried on
    // the widest patches as well, every other tuft: a view from above over
    // a wood then asked for more memory than the machine had. Not done.)
    if cells <= FULL_WITHIN {
        for (place, own) in kept(&FAR, seed, id, wide, 0) {
            if !inside(place) {
                continue;
            }
            if let Some(plant) = site(place).low(&own, Storey::Herb, true) {
                plants.push(plant);
            }
        }
    }
    plants.sort_by_key(|p| (p.far, p.shape));
    plants
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Far wood is the near wood, thinned: every clump stands where a tree
    /// stands, whichever patch it is told by; and each step hides as much ground
    /// as the trees that it is drawn for.
    #[test]
    // (A wood of broad crowns. Among redwoods and sequoias a tenth of the far
    // crowns belong to trees that the giants have no room for near by.)
    fn far_wood_is_the_same_wood() {
        use crate::patch::PatchData;
        let planet = crate::Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let finest = cell_level(planet.radius);
        // 512 cells wide: steps 4 and 5.
        let wide = |d: DVec3| PatchData::generate(&planet, PatchId::containing(d, finest - 9));
        let wooded = (0..6000u32)
            .map(|k| {
                // (Strewn, so that the search ends soon.)
                let k = (k * 1009) % 6000;
                let y = 0.85 - 1.7 * f64::from(k) / 6000.0;
                let (a, r) = (2.399_963 * f64::from(k), (1.0 - y * y).sqrt());
                DVec3::new(r * a.sin(), y, r * a.cos())
            })
            .filter(|d| planet.height(*d, 400.0).value > 10.0)
            .map(wide)
            .find(|p| p.wood.iter().filter(|c| c.step == 4).count() > 100)
            .expect("a wood");
        let at = |p: &PatchData, o: [f32; 3]| p.center + Vec3::from(o).as_dvec3();
        let flat = |d: DVec3| d.normalize() * planet.radius;
        // The finer patches under it, down to those that carry trees.
        let mut under = vec![wooded.id];
        let mut tiers = vec![vec![wooded]];
        for _ in 0..3 {
            under = under.iter().flat_map(|id| id.children()).collect();
            let made = under.iter().map(|id| PatchData::generate(&planet, *id));
            tiers.push(made.collect());
        }
        let clumps = |tier: usize, step: u32| -> Vec<(DVec3, Clump)> {
            tiers[tier]
                .iter()
                .flat_map(|p| p.wood.iter().map(move |c| (flat(at(p, c.offset)), *c)))
                // (Of trees: bushes stand in it too, and have no trees by them.)
                .filter(|(_, c)| c.step == step && !c.low)
                .collect()
        };
        let trees: Vec<(DVec3, f32)> = (tiers[3].iter())
            .flat_map(|p| p.plants.iter().map(move |t| (flat(at(p, t.offset)), t)))
            .filter(|(_, t)| {
                let k = t.kind();
                t.height > 3.0
                    && !k.bare
                    && matches!(k.storey, Storey::Giant | Storey::Canopy)
                    && matches!(k.build, Build::Grown | Build::Whorled | Build::Palm)
            })
            .map(|(d, t)| {
                let open =
                    t.kind().build != Build::Whorled && (t.shape as usize).is_multiple_of(VARIANTS);
                (
                    d,
                    t.height * t.kind().crown.0 * if open { 1.4 } else { 1.1 },
                )
            })
            .collect();
        let hides = |r: &mut dyn Iterator<Item = f32>| r.map(|r| f64::from(r * r)).sum::<f64>();
        let near = hides(&mut trees.iter().map(|t| t.1));
        println!("{} trees", trees.len());
        // Patches twice as fine tell the same step; and further steps lie among
        // the nearer ones.
        let mut wrong = Vec::new();
        for (tier, step) in [(0, 4), (1, 4), (1, 3), (2, 3), (2, 2), (3, 2), (3, 1)] {
            let these = clumps(tier, step);
            let stray = (these.iter())
                .filter(|(d, _)| !trees.iter().any(|(t, _)| t.distance_squared(*d) < 0.25))
                .count();
            let far = hides(&mut these.iter().map(|c| c.1.reach));
            println!(
                "step {step} on tier {tier}: {} clumps, {stray} stray, hides {:.2} of near",
                these.len(),
                far / near
            );
            let off = if step == 4 { 0.35 } else { 0.2 };
            // (Two in a hundred, and one more: of a hundred clumps, one is chance.)
            if stray * 50 > these.len() + 50 || (far / near - 1.0).abs() >= off {
                wrong.push((step, tier, stray, far / near));
            }
        }
        assert!(wrong.is_empty(), "step, tier, no trees, hides: {wrong:?}");
    }

    /// However wide its crown, however many its stems and however often
    /// they fork, a bush has no leaf hanging in the air, spends no more
    /// triangles than a bush may, and no stem of it ends flat.
    #[test]
    fn the_leaves_of_a_bush_sit_on_its_twigs() {
        let from = KINDS
            .iter()
            .find(|k| k.build == Build::Bush)
            .expect("a bush");
        let mut forked = 0;
        for stems in 1..=7u8 {
            for forks in 0..=3u8 {
                for (wide, bend, spray, even) in [
                    (0.3, 0.1, 1.0, 1.0),
                    (0.9, 0.3, 1.0, 0.5),
                    (1.4, 0.3, 3.0, 0.0),
                    (0.6, 0.0, 0.3, 0.7),
                ] {
                    let mut kind = *from;
                    kind.crown.0 = wide;
                    kind.stems = stems;
                    kind.forks = forks;
                    kind.even = even;
                    kind.bend = bend;
                    kind.spray = kind.tallest * spray * 0.3;
                    for (full, storey) in [
                        (true, Storey::Brush),
                        (false, Storey::Brush),
                        (true, Storey::Herb),
                        (false, Storey::Herb),
                    ] {
                        kind.storey = storey;
                        let herb = storey == Storey::Herb;
                        let (shape, twigs) = bush_and_twigs(&kind, full, &mut Dice(7));
                        let what =
                            format!("{stems} stems, {forks} forks, crown {wide}, {storey:?}");
                        let most = if herb { 14 } else { 84 };
                        assert!(
                            shape.triangles.len() / 3 <= most,
                            "{what}: {} triangles",
                            shape.triangles.len() / 3
                        );
                        if full && stems == 1 {
                            // One stem alone can always afford to fork: twice
                            // as a bush, once as a herb.
                            let can = if herb { 1 } else { 2 };
                            assert!(
                                twigs.len() >= 1 << forks.min(can),
                                "{what}: it does not fork"
                            );
                        }
                        forked += usize::from(twigs.len() > usize::from(stems));
                        let to_line = |p: Vec3, a: Vec3, b: Vec3| {
                            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                            p.distance(a.lerp(b, t))
                        };
                        let mut leaves = 0;
                        // The wood comes first, then the cards, four corners each.
                        let wood = shape
                            .corners
                            .iter()
                            .position(|c| c.part >= 3.0)
                            .expect("a leaf");
                        for card in shape.corners[wood..]
                            .chunks_exact(4)
                            .filter(|c| c[0].part < 5.0)
                        {
                            let foot = (Vec3::from(card[0].at) + Vec3::from(card[1].at)) * 0.5;
                            let off = twigs
                                .iter()
                                .map(|[a, b]| to_line(foot, *a, *b))
                                .fold(f32::MAX, f32::min);
                            assert!(off < 0.01, "{what}: a leaf {off} from its twig");
                            leaves += 1;
                        }
                        // Every last twig bears a leaf.
                        assert!(
                            leaves >= twigs.len(),
                            "{what}: {leaves} leaves on {} twigs",
                            twigs.len()
                        );
                    }
                }
            }
        }
        assert!(forked > 50, "bushes hardly ever fork: {forked}");
    }

    use crate::patch::PatchData;
    use crate::terrain::Planet;

    /// The owner: "there should be gradual thinning toward the tree line".
    #[test]
    fn a_wood_thins_out_towards_the_tree_line() {
        // Warm country keeps all its trees; the coldest that any tree bears, none.
        assert_eq!(towards_the_tree_line(12.0), 1.0);
        assert_eq!(towards_the_tree_line(-30.0), 0.0);
        let shares: Vec<f32> = (0..60)
            .map(|k| towards_the_tree_line(4.0 - 0.3 * k as f32))
            .collect();
        // Ever fewer on the way up, by small steps, and at some height half.
        assert!(
            shares
                .windows(2)
                .all(|w| w[1] <= w[0] && w[0] - w[1] < 0.08)
        );
        assert!(shares.iter().any(|s| (0.4..0.6).contains(s)));
        assert!(shares[0] == 1.0 && shares[59] == 0.0);
    }

    /// Far wood is of slim trees, not of pyramids, at every step; the giants
    /// among them show their trunks; and none costs much.
    #[test]
    fn far_trees_are_slim_and_cheap() {
        let all = clumps();
        for (n, shape) in all.iter().enumerate() {
            let triangles = shape.triangles.len() / 3;
            let top = shape.corners.iter().map(|c| c.at[1]).fold(0.0, f32::max);
            let out = (shape.corners.iter())
                .map(|c| c.at[0].hypot(c.at[2]))
                .fold(0.0, f32::max);
            let wood = shape.corners.iter().any(|c| c.part < 0.5);
            println!("{n}: {triangles} triangles, {top:.2} high, {out:.2} out");
            assert!(triangles <= 520 && (top - 1.0).abs() < 0.05 && out < 1.45);
            assert_eq!(
                wood,
                (4..7).contains(&n),
                "trunks of giants, and only theirs"
            );
        }
        let of = |step, spires, giants, low| {
            clump_shape(&Clump {
                step,
                spires,
                giants,
                low,
                offset: [0.0; 3],
                height: 1.0,
                reach: 1.0,
                turn: 0.0,
                row: 0,
                warmth: 0.0,
                rain: 0.0,
                tint: 0.0,
                leaves: [0.0; 3],
            })
        };
        assert_eq!(of(2, false, false, true), 0);
        assert_eq!(of(5, true, true, false), 6);
        assert_eq!(of(5, false, false, false), CLUMPS - 1);
        // The further the step, the more trees.
        for first in [1, 4, 7] {
            let many = |n: usize| all[n].triangles.len();
            assert!(many(first) < many(first + 1) && many(first + 1) < many(first + 2));
        }
    }

    /// The owner: "looks like some leaves float free of the tree". Every spray
    /// of leaves on a grown tree now touches wood that is drawn.
    #[test]
    fn no_leaves_float_free_of_their_tree() {
        let (mut sprays, mut loose, mut most) = (0, 0, 0);
        for (k, v) in variants().iter().enumerate() {
            let kind = &KINDS[k / VARIANTS];
            if kind.build != Build::Grown || kind.bare {
                continue;
            }
            let (full, twigs) = (&v.full, &v.twigs);
            let count = |s: &Shape| s.triangles.len() / 3;
            most = most.max(count(full) + count(twigs));
            println!(
                "{} {}: {} triangles and {} of twigs",
                kind.name,
                k % VARIANTS,
                count(full),
                count(twigs)
            );
            assert!(count(twigs) <= 700, "{}: {}", kind.name, count(twigs));
            let at = |s: &Shape, i: u16| Vec3::from(s.corners[usize::from(i)].at);
            // Points of the edges of all wood, close together.
            let mut wood: Vec<Vec3> = Vec::new();
            for s in [full, twigs] {
                for t in s.triangles.chunks_exact(3) {
                    if s.corners[usize::from(t[0])].part >= 1.0 {
                        continue;
                    }
                    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                        let (a, b) = (at(s, t[a]), at(s, t[b]));
                        let steps = (a.distance(b) / 0.004).ceil().max(1.0) as usize;
                        wood.extend((0..=steps).map(|n| a.lerp(b, n as f32 / steps as f32)));
                    }
                }
            }
            for t in full.triangles.chunks_exact(6) {
                let c = &full.corners[usize::from(t[0])];
                if !(3.0..6.5).contains(&c.part) {
                    continue;
                }
                // A card is drawn from its foot: the twig ends a third up.
                let first = *t.iter().min().expect("six");
                let [a, b, far, _] = [0, 1, 2, 3].map(|n| at(full, first + n));
                let foot = (a + b) * 0.5;
                let along = far - b;
                let gap = (0..=12)
                    .map(|n| foot + along * (n as f32 / 24.0))
                    .flat_map(|p| wood.iter().map(move |w| w.distance(p)))
                    .fold(f32::MAX, f32::min);
                sprays += 1;
                loose += usize::from(gap > 0.012);
            }
        }
        println!("{loose} of {sprays} cards of leaves loose; {most} triangles at most");
        assert!(sprays > 3000 && loose == 0);
    }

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
            let small =
                matches!(kind.storey, Storey::Brush | Storey::Herb) && kind.build != Build::Cap;
            if small {
                // Low plants are many: a herb is a handful of triangles.
                // (A small cap is a cap still, and there are few of them.)
                let most = match kind.build {
                    Build::Cap => 150,
                    _ if kind.storey == Storey::Herb => 14,
                    _ => 84,
                };
                assert!(full <= most && simple <= full, "{}: {full}", kind.name);
            } else {
                let most = if kind.build == Build::Cap {
                    860
                } else if kind.build == Build::Stone {
                    1500
                } else {
                    790
                };
                assert!(
                    full <= most && simple <= 64 && simple <= full,
                    "{}",
                    kind.name
                );
            }
            for shape in [&v.full, &v.simple] {
                let top = shape.corners.iter().map(|c| c.at[1]).fold(0.0, f32::max);
                let low = shape.corners.iter().map(|c| c.at[1]).fold(1.0, f32::min);
                // One unit tall, standing on the ground; a lying trunk is
                // one unit long.
                let hangs = kind.build == Build::Drape || kind.on == Stand::Hang;
                let size = if hangs {
                    -low
                } else if kind.build == Build::Log {
                    let ends = shape.corners.iter().map(|c| c.at[0]);
                    ends.clone().fold(0.0, f32::max) - ends.fold(0.0, f32::min)
                } else {
                    top
                };
                assert!(
                    (size - 1.0).abs() < 1.0e-3
                        && (hangs
                            || matches!(kind.build, Build::Stone | Build::Crystal)
                            || low > -0.25)
                        // (Dead wood is made lifted by what the drawing code
                        // sinks every plant into the ground: `flora/dead.rs`.)
                        && low < if kind.dead == Dead::No { 0.02 } else { 0.07 },
                    "{}: {low} {size}",
                    kind.name
                );
                // Trees have wood.
                let wood = shape.corners.iter().any(|c| c.part < 0.5);
                assert!(
                    wood || small || matches!(kind.build, Build::Crystal | Build::Cap),
                    "{}",
                    kind.name
                );
                assert!(
                    shape
                        .triangles
                        .iter()
                        .all(|i| (*i as usize) < shape.corners.len())
                );
            }
            // All have foliage but the dead tree.
            let leafy = v.full.corners.iter().any(|c| c.part >= 1.0);
            if kind.build != Build::Cap && kind.dead == Dead::No && kind.home == Home::No {
                assert_eq!(leafy, !kind.bare, "{}", kind.name);
            }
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
        assert_eq!(sizes.len(), 5);
        let n = LEAF_TEXTURE as usize;
        assert_eq!(sizes[0].len(), n * n * 4);
        for picture in 0..16 {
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
            for rain in 1..=10 {
                let (w, r) = (warmth as f32, rain as f32 / 10.0);
                let mut canopy = 0.0f32;
                for (k, kind) in KINDS.iter().enumerate() {
                    for lie in [0.1, 0.5, 0.9] {
                        let lit = [0.0, 0.5, 1.0]
                            .iter()
                            .map(|shade| share(kind.shade, *shade))
                            .fold(0.0, f32::max);
                        let fit = lit
                            * share(kind.warmth, w)
                            * share(kind.rain, r)
                            * share(kind.lie, lie);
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
                    canopy > 0.3 || rain < 4,
                    "no tree for {w} degrees and rain {r}: {canopy}"
                );
            }
        }
        for (k, kind) in KINDS.iter().enumerate() {
            assert!(found[k], "{} grows nowhere", kind.name);
        }
    }

    #[test]
    fn wherever_plants_cover_the_ground_something_low_grows() {
        // From tundra to rainforest and from dry scrub up: in the open,
        // at the wood's edge and in deep shade, on the middle of the lie
        // of the land.
        for warmth in -12..=30 {
            for rain in 2..=10 {
                for shade in [0.0, 0.5, 1.0] {
                    // No forest stands where it is dry.
                    if shade > 0.0 && rain < 5 {
                        continue;
                    }
                    let (w, r) = (warmth as f32, rain as f32 / 10.0);
                    let grows = |storey: Storey| -> Vec<&str> {
                        KINDS
                            .iter()
                            .filter(|kind| {
                                kind.on == Stand::Floor
                                    && kind.storey == storey
                                    && share(kind.warmth, w)
                                        * share(kind.rain, r)
                                        * share(kind.lie, 0.5)
                                        * share(kind.shade, shade)
                                        > 0.3
                            })
                            .map(|kind| kind.name)
                            .collect()
                    };
                    let (herbs, brush) = (grows(Storey::Herb), grows(Storey::Brush));
                    assert!(
                        !herbs.is_empty(),
                        "no herb at {w} degrees, rain {r}, shade {shade}"
                    );
                    assert!(
                        !brush.is_empty(),
                        "no bush at {w} degrees, rain {r}, shade {shade}"
                    );
                }
            }
        }
    }

    /// The plants of a few patches of the finest ground that carries
    /// herbs, around a place, each with the height of its ground.
    fn low_ground(d: DVec3) -> Vec<(Plant, f32)> {
        let (planet, d) = forest(d);
        let level = cell_level(planet.radius) - 4;
        let near = PatchId::containing(d, level);
        let mut patches = vec![near];
        patches.extend(crate::cube::Edge::ALL.map(|e| near.neighbour(e)));
        let mut out = Vec::new();
        for id in patches {
            let started = std::time::Instant::now();
            let patch = PatchData::generate(&planet, id);
            let whole = started.elapsed();
            let started = std::time::Instant::now();
            let again = stand(
                planet.seed,
                planet.radius,
                planet.pull(),
                planet.floods as f32,
                id,
                patch.center,
                &patch.points,
                &|to| planet.under_soil(to),
            );
            if id == near {
                println!(
                    "a patch 16 cells wide took {:.1} ms, of which its {} plants {:.1} ms",
                    whole.as_secs_f64() * 1000.0,
                    again.len(),
                    started.elapsed().as_secs_f64() * 1000.0
                );
            }
            // (Loose rocks take the place of what stood where they lie.)
            let grown = patch
                .plants
                .iter()
                .filter(|p| p.kind().build != Build::Stone && p.kind().on != Stand::Ring)
                // (Nor is dead wood, nor what beasts built: they are laid after.)
                .filter(|p| !matches!(p.kind().on, Stand::Fallen | Stand::Homes));
            // (Nor is what stands by a creek laid out with the rest.)
            // Nor what hangs from the steps of the rock.
            let grown = grown.filter(|p| !matches!(p.kind().on, Stand::Marsh | Stand::Cliff));
            let left: Vec<_> = grown.collect();
            for p in &left {
                assert!(again.contains(p), "{}", p.kind().name);
            }
            assert!(left.len() * 10 > again.len() * 9 || patch.plants.len() > left.len());
            for plant in &patch.plants {
                let up = (patch.center + Vec3::from(plant.offset).as_dvec3()).normalize();
                out.push((*plant, planet.height(up, 2.0).value as f32));
            }
        }
        out
    }

    fn tally(plants: &[(Plant, f32)]) -> Vec<(&'static str, usize)> {
        let mut counts: Vec<(&str, usize)> = Vec::new();
        for (plant, _) in plants {
            match counts
                .iter_mut()
                .find(|(name, _)| *name == plant.kind().name)
            {
                Some(entry) => entry.1 += 1,
                None => counts.push((plant.kind().name, 1)),
            }
        }
        counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        counts
    }

    #[test]
    fn floors_are_mixtures() {
        for (name, d) in [
            ("oak wood", DVec3::new(-0.56636, 0.70892, 0.42032)),
            ("mixed wood", DVec3::new(-0.32030, 0.67339, 0.66629)),
            ("teak forest", DVec3::new(0.01815, -0.14956, -0.98859)),
            ("open woodland", DVec3::new(-0.37029, 0.57168, 0.73216)),
            ("poinciana country", DVec3::new(-0.04705, -0.20276, 0.97810)),
        ] {
            let plants = low_ground(d);
            let counts = tally(&plants);
            let herbs = plants
                .iter()
                .filter(|(p, _)| p.kind().storey == Storey::Herb)
                .count();
            // Five patches of 16 cells.
            let (planet, _) = forest(d);
            let side = widest_patch(planet.radius) / 4.0;
            let each = herbs as f64 / (5.0 * side * side);
            println!("{name}: {each:.2} herbs to the square metre; {counts:?}");
            let low = counts
                .iter()
                .filter(|(kind, n)| {
                    *n >= 3
                        && KINDS.iter().any(|k| {
                            k.name == *kind && matches!(k.storey, Storey::Herb | Storey::Brush)
                        })
                })
                .count();
            assert!(low >= 5, "{name}: only {low} low kinds");
            assert!(each > 0.2 && each < 3.0, "{name}: {each}");
        }
    }

    /// Looks for places of a kind over the planet, on a spiral of points.
    #[test]
    #[ignore = "a search, for finding places to look at"]
    fn where_marshes_and_meadows_lie() {
        let (planet, _) = forest(DVec3::X);
        let marsh = LAYERS
            .iter()
            .position(|l| l.stand == Stand::Marsh)
            .expect("a marsh");
        let (mut marshes, mut meadows, mut heaths, mut scrubs) = (0, 0, 0, 0);
        for k in 0..400_000 {
            let y = 1.0 - 2.0 * (k as f64 + 0.5) / 400_000.0;
            let turn = k as f64 * 2.399_963;
            let d = DVec3::new(
                (1.0 - y * y).sqrt() * turn.cos(),
                y,
                (1.0 - y * y).sqrt() * turn.sin(),
            );
            let height = planet.height(d, 50.0).value as f32;
            if !(3.0..600.0).contains(&height) {
                continue;
            }
            let c = planet.climate(d, height);
            let amounts = ground::amounts(c, height, 0.0);
            let trees: f32 = LAYERS
                .iter()
                .zip(&amounts)
                .filter(|(l, _)| l.stand == Stand::Trees)
                .map(|(_, a)| *a)
                .sum();
            let others: f32 = amounts.iter().sum::<f32>() - trees;
            let show = |name: &str, n: &mut i32| {
                *n += 1;
                if *n <= 4 {
                    println!(
                        "{name}: {:.5} {:.5} {:.5}  height {height:.0}, {:.0} degrees, rain {:.2}",
                        d.x, d.y, d.z, c.warmth, c.rain
                    );
                }
            };
            if amounts[marsh] > 0.7 && c.warmth > 8.0 {
                show("marsh", &mut marshes);
            } else if others < 0.3
                && trees < 0.05
                && (0.30..0.44).contains(&c.rain)
                && (8.0..18.0).contains(&c.warmth)
            {
                show("meadow", &mut meadows);
            } else if others < 0.3
                && trees < 0.3
                && c.rain > 0.36
                && (-4.0..4.0).contains(&c.warmth)
            {
                show("heath", &mut heaths);
            } else if others < 0.3
                && trees < 0.05
                && (0.16..0.26).contains(&c.rain)
                && c.warmth > 18.0
            {
                show("scrub", &mut scrubs);
            }
        }
    }

    #[test]
    fn a_marsh_has_its_own_plants_by_where_the_water_is() {
        let plants = low_ground(DVec3::new(0.98585, 0.14758, 0.07951));
        println!("marsh: {:?}", tally(&plants));
        let count = |name: &str| plants.iter().filter(|(p, _)| p.kind().name == name).count();
        // Afloat on the pools, dry-footed on the banks, and the dead
        // standing among them.
        assert!(count("water lily") > 50 && count("sedge") > 50 && count("reeds") > 50);
        // The rule for where the pool lies is the drawing code's own; here
        // it is enough that floating and dry-footed kinds never share a place.
        let (planet, _) = forest(DVec3::X);
        let marsh = LAYERS
            .iter()
            .position(|l| l.stand == Stand::Marsh)
            .expect("a marsh");
        for (plant, height) in &plants {
            if plant.row as usize != marsh {
                continue;
            }
            assert!(*height > 0.9, "{} at {height}", plant.kind().name);
            assert_eq!(plant.kind().on, Stand::Marsh);
        }
        let _ = planet;
    }

    fn forest(d: DVec3) -> (Planet, DVec3) {
        static EARTH: std::sync::OnceLock<Planet> = std::sync::OnceLock::new();
        let planet = EARTH
            .get_or_init(|| Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH))
            .clone();
        (planet, d.normalize())
    }

    #[test]
    fn plants_keep_their_distance_and_patches_agree() {
        let (planet, d) = forest(DVec3::new(-0.745380, 0.649082, 0.151992));
        let level = cell_level(planet.radius) - 5;
        let id = PatchId::containing(d, level);
        let began = std::time::Instant::now();
        let patch = PatchData::generate(&planet, id);
        let whole = began.elapsed().as_secs_f64() * 1000.0;
        let began = std::time::Instant::now();
        let again = stand(
            planet.seed,
            planet.radius,
            planet.pull(),
            planet.floods as f32,
            id,
            patch.center,
            &patch.points,
            &|to| planet.under_soil(to),
        );
        let plants = began.elapsed().as_secs_f64() * 1000.0;
        // (Loose rocks take the place of what stood where they lie.)
        let grown = patch
            .plants
            .iter()
            // (Nor is dead wood laid with the rest, nor what stands in water:
            // a brook runs through here.)
            .filter(|p| p.kind().build != Build::Stone)
            .filter(|p| !matches!(p.kind().on, Stand::Fallen | Stand::Marsh | Stand::Homes));
        for p in grown.clone() {
            assert!(again.contains(p), "{}", p.kind().name);
        }
        // (A brook runs through here, and nothing of the land stands in it or
        // on its banks.)
        let wet = patch.points.iter().filter(|p| p.river[0] > -0.4).count();
        let grown = grown.count();
        assert!(
            grown * 10 > again.len() * 8,
            "{grown} of {}; {} in all, {wet} of {} points by water",
            again.len(),
            patch.plants.len(),
            patch.points.len()
        );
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
        // Trees keep their distance; what is low grows between them.
        let trees: Vec<&Plant> = patch
            .plants
            .iter()
            .filter(|p| !matches!(p.kind().storey, Storey::Brush | Storey::Herb))
            .collect();
        for a in &trees {
            for b in &trees {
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
        // Herbs stand on the finer patches only.
        let herb = |p: &&Plant| p.kind().storey != Storey::Herb;
        let children: usize = finer
            .iter()
            .map(|f| f.plants.iter().filter(herb).count())
            .sum();
        println!(
            "{found} of {} found again among the {children} plants of the four finer patches",
            patch.plants.len()
        );
        assert!(found * 10 >= patch.plants.len() * 9);
        let own = patch.plants.iter().filter(herb).count();
        assert!(children.abs_diff(own) * 10 <= own, "{children} {own}");
    }

    #[test]
    fn mangroves_stand_in_the_tide_and_nothing_on_the_sea_floor() {
        let (planet, d) = forest(DVec3::new(0.16315, -0.20544, 0.96497));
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
