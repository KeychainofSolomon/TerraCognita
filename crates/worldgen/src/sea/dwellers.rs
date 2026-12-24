//! What lives on the sea floor: one row for every kind.
//!
//! Every row is after a living species, with the size it reaches and the
//! depth, warmth and food it lives in. Where the figures come from, and
//! which of them were looked up, stands in `docs/research/sea.md`. A new
//! kind is a new row.
//!
//! The sea's plants are weeds and grasses. All the rest, corals and
//! sponges included, are animals: the first in this world.

use super::medusa::{MEDUSA, Medusa, Plan, Seat};
use super::skins::{Skin, Traits};
use crate::biome::Cover::{self, *};

/// Rises from nothing at the first number to all at the second, stays, and
/// falls from the third to nothing at the fourth.
pub type Span = [f32; 4];
const ANY: Span = [-9999.0, -9998.0, 99998.0, 99999.0];

/// How large a kind is, which decides how far apart it stands and how far
/// off it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// Taller or wider than a person.
    Large,
    Middle,
    /// Up to about a foot.
    Small,
    /// It has no place on the floor: it swims. Its `depth` is then its own.
    Swims,
}

/// How a kind gives light, if it does. Few glow all the time: light costs
/// much and shows one to hunters. Most wait until they are touched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glow {
    None = 0,
    /// Always, faintly, and swelling slowly: a lure.
    Steady = 1,
    /// When touched, a wave runs along the body from its foot.
    Wave = 2,
    /// When touched, light races around it: an alarm that calls for
    /// whatever eats the one that touched it.
    Ring = 3,
    /// Points that flash here and there.
    Points = 4,
}

/// How a kind gets its food.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// It lives by light: weeds and grasses.
    Light,
    /// It catches what drifts by, and keeps algae in its flesh that feed
    /// it by light: reef corals, giant clams.
    Garden,
    /// It strains the water, or catches what drifts by.
    Strain,
    /// It eats the mud, or what has settled on it.
    Mud,
    /// It grazes on weeds and crusts.
    Graze,
    /// It eats other animals.
    Hunt,
    /// It is fed by microbes that live on what comes out of hot or
    /// seeping ground.
    Vent,
    /// It takes what is dissolved in the water through its skin, as the
    /// first bodies of many cells did. Only what has neither mouth nor
    /// canals lives so: none of the kinds of the table, but the crusts of
    /// the lab.
    Soak,
}

/// How a kind is built. `many`, `wide` and `thick` of its row mean
/// something else for each; see `body.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Stems that rise to the light with blades all along them.
    Kelp,
    /// A stem with a crown of blades.
    Palm,
    /// A few broad blades from one foot.
    Blade,
    /// Ribbons from one foot.
    Grass,
    /// A soft bush.
    Weed,
    /// Branches that fork.
    Branch,
    /// A dome.
    Dome,
    /// Blunt pillars from one foot.
    Pillar,
    /// A wide flat top on a short stalk.
    Table,
    /// Overlapping plates.
    Leafy,
    /// Branches that fork in one plane, across the current.
    Fan,
    /// Unbranched rods.
    Whip,
    /// Open pipes from one foot.
    Pipes,
    /// A great cup with thick walls.
    Vase,
    /// A body with a ring of tentacles.
    Anemone,
    /// A round thing that lies flat.
    Disc,
    /// A quill: a stem with leaves on both sides.
    Pen,
    /// Feathered arms, on a stalk or without one.
    Lily,
    /// A long soft body that lies.
    Cucumber,
    /// The same on legs.
    SeaPig,
    /// Two valves that open and close.
    Clam,
    /// Many small ones together.
    Shells,
    /// A ball of spines.
    Urchin,
    /// Arms from a middle.
    Star,
    /// Lumps that lie on the ground.
    Lumps,
    /// Tubes with a plume that draws back.
    Plumes,
    /// A bell that beats, with arms and tentacles below. It swims.
    Jelly,
    /// A coiled shell with many arms in its mouth. It swims.
    Nautilus,
}

#[derive(Clone, Copy, Debug)]
pub struct Dweller {
    pub name: &'static str,
    /// The living species it is after.
    pub after: &'static str,
    /// The covers of the sea floor it lives on, and how common it is there
    /// among the kinds of its size. `SeaFloor` is ground without a cover.
    pub homes: &'static [(Cover, f32)],
    /// Degrees of the water where it stands; food from 0 to 1; metres down.
    pub warmth: Span,
    pub food: Span,
    pub depth: Span,
    pub size: Size,
    /// Metres: as high as it grows, or as long if it lies.
    pub tallest: f32,
    pub form: Form,
    pub many: u8,
    pub wide: f32,
    pub thick: f32,
    /// Its colours: each plant or animal has one of them.
    pub colours: [[f32; 3]; 3],
    /// The colour of its tips, tentacles or mantle.
    pub tip: [f32; 3],
    /// Its surface, and the numbers that is grown from.
    pub skin: Skin,
    pub traits: Traits,
    /// The surface of its blades, plume, arms or flesh.
    pub frill: Skin,
    pub frill_traits: Traits,
    pub glow: Glow,
    pub way: Way,
    /// The numbers of a jellyfish or its kin.
    pub medusa: Option<Medusa>,
    /// A frame of its own (`frame.rs`): then it is grown from that and its
    /// form is only a word. The kinds of the table have none.
    pub frame: Option<super::frame::Frame>,
}

pub(super) const BASE: Dweller = Dweller {
    name: "",
    after: "",
    homes: &[],
    warmth: ANY,
    food: ANY,
    depth: ANY,
    size: Size::Middle,
    tallest: 0.5,
    form: Form::Branch,
    many: 4,
    wide: 0.5,
    thick: 0.05,
    colours: [[0.2, 0.15, 0.1]; 3],
    tip: [0.4, 0.35, 0.3],
    skin: Skin::Plain,
    traits: Skin::Cups.usual(),
    frill: Skin::Plain,
    frill_traits: Skin::Plain.usual(),
    glow: Glow::None,
    way: Way::Strain,
    medusa: None,
    frame: None,
};
const WEED: Dweller = Dweller {
    skin: Skin::Blade,
    way: Way::Light,
    depth: [0.3, 1.0, 22.0, 34.0],
    ..BASE
};
/// Corals that keep algae: warm, lit water.
const CORAL: Dweller = Dweller {
    homes: &[(Reef, 1.0)],
    warmth: [18.0, 20.0, 999.0, 1000.0],
    depth: [0.8, 2.0, 30.0, 50.0],
    skin: Skin::Cups,
    way: Way::Garden,
    ..BASE
};
/// What lives in the dark on what falls from above.
const DEEP: Dweller = Dweller {
    depth: [150.0, 300.0, 4000.0, 6000.0],
    size: Size::Middle,
    ..BASE
};

/// What swims. A home on open floor only says how common it is.
const SWIMMER: Dweller = Dweller {
    size: Size::Swims,
    ..BASE
};

const fn one(c: [f32; 3]) -> [[f32; 3]; 3] {
    [c, c, c]
}

pub const DWELLERS: &[Dweller] = &[
    // ======== Weeds of cool, rich water.
    Dweller {
        name: "giant kelp",
        after: "Macrocystis pyrifera",
        homes: &[(Kelp, 1.0)],
        warmth: [4.0, 7.0, 17.0, 20.0],
        depth: [3.0, 6.0, 26.0, 32.0],
        size: Size::Large,
        tallest: 32.0,
        form: Form::Kelp,
        many: 4,
        wide: 0.062,
        thick: 0.0011,
        colours: [
            [0.125, 0.085, 0.018],
            [0.150, 0.100, 0.020],
            [0.100, 0.078, 0.020],
        ],
        tip: [0.190, 0.140, 0.030],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Blade,
        frill_traits: Skin::Blade.usual(),
        ..WEED
    },
    Dweller {
        name: "bull kelp",
        after: "Nereocystis luetkeana",
        homes: &[(Kelp, 0.5)],
        warmth: [2.0, 5.0, 13.0, 16.0],
        depth: [3.0, 5.0, 16.0, 21.0],
        size: Size::Large,
        tallest: 18.0,
        form: Form::Palm,
        many: 12,
        wide: 0.22,
        thick: 0.0022,
        colours: [
            [0.115, 0.085, 0.025],
            [0.130, 0.098, 0.030],
            [0.100, 0.070, 0.020],
        ],
        tip: [0.150, 0.105, 0.025],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Blade,
        frill_traits: Skin::Blade.usual(),
        ..WEED
    },
    Dweller {
        name: "tangle",
        after: "Laminaria hyperborea",
        homes: &[(Kelp, 1.0)],
        warmth: [0.0, 3.0, 14.0, 17.0],
        depth: [1.5, 3.0, 24.0, 34.0],
        size: Size::Middle,
        tallest: 2.6,
        form: Form::Palm,
        many: 9,
        wide: 0.42,
        thick: 0.014,
        colours: [
            [0.110, 0.068, 0.020],
            [0.092, 0.058, 0.018],
            [0.130, 0.080, 0.024],
        ],
        tip: [0.135, 0.085, 0.022],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Blade,
        frill_traits: Skin::Blade.usual(),
        ..WEED
    },
    Dweller {
        name: "sugar kelp",
        after: "Saccharina latissima",
        homes: &[(Kelp, 0.7), (Wrack, 0.3), (SeaFloor, 0.04)],
        warmth: [-1.8, 0.0, 14.0, 17.0],
        depth: [1.0, 2.0, 22.0, 32.0],
        size: Size::Middle,
        tallest: 2.2,
        form: Form::Blade,
        many: 3,
        wide: 0.10,
        thick: 0.5,
        colours: [
            [0.140, 0.095, 0.022],
            [0.118, 0.080, 0.022],
            [0.160, 0.110, 0.030],
        ],
        tip: [0.175, 0.125, 0.035],
        skin: Skin::Blade,
        traits: Skin::Blade.usual(),
        ..WEED
    },
    Dweller {
        name: "sea palm",
        after: "Postelsia palmaeformis",
        homes: &[(Wrack, 0.7), (Kelp, 0.3)],
        warmth: [6.0, 9.0, 15.0, 18.0],
        depth: [0.3, 0.6, 5.0, 8.0],
        size: Size::Middle,
        tallest: 0.7,
        form: Form::Palm,
        many: 14,
        wide: 0.40,
        thick: 0.030,
        colours: [
            [0.120, 0.098, 0.028],
            [0.105, 0.088, 0.030],
            [0.135, 0.110, 0.032],
        ],
        tip: [0.130, 0.110, 0.030],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Blade,
        frill_traits: Skin::Blade.usual(),
        ..WEED
    },
    Dweller {
        name: "bladder wrack",
        after: "Fucus vesiculosus",
        homes: &[(Wrack, 1.0)],
        warmth: [-1.0, 1.0, 16.0, 20.0],
        depth: [0.2, 0.4, 4.0, 8.0],
        size: Size::Small,
        tallest: 0.5,
        form: Form::Weed,
        many: 4,
        wide: 0.55,
        thick: 0.06,
        colours: [
            [0.070, 0.062, 0.018],
            [0.090, 0.072, 0.020],
            [0.058, 0.055, 0.020],
        ],
        tip: [0.130, 0.110, 0.030],
        skin: Skin::Bubbles,
        traits: Skin::Bubbles.usual(),
        ..WEED
    },
    Dweller {
        name: "gulfweed",
        after: "Sargassum",
        homes: &[(Reef, 0.10), (Wrack, 0.5), (SeaFloor, 0.05)],
        warmth: [15.0, 18.0, 999.0, 1000.0],
        depth: [0.6, 1.2, 9.0, 15.0],
        size: Size::Middle,
        tallest: 1.4,
        form: Form::Weed,
        many: 6,
        wide: 0.35,
        thick: 0.035,
        colours: [
            [0.165, 0.110, 0.022],
            [0.140, 0.095, 0.020],
            [0.180, 0.130, 0.032],
        ],
        tip: [0.210, 0.160, 0.040],
        skin: Skin::Bubbles,
        traits: Skin::Bubbles.usual(),
        ..WEED
    },
    Dweller {
        name: "sea lettuce",
        after: "Ulva lactuca",
        homes: &[(Wrack, 0.7), (ShellBed, 0.2), (SeaFloor, 0.03)],
        warmth: [0.0, 4.0, 26.0, 30.0],
        food: [0.30, 0.45, 999.0, 1000.0],
        depth: [0.3, 0.6, 8.0, 14.0],
        size: Size::Small,
        tallest: 0.25,
        form: Form::Leafy,
        many: 6,
        wide: 0.7,
        thick: 0.9,
        colours: [
            [0.075, 0.210, 0.030],
            [0.095, 0.240, 0.036],
            [0.060, 0.175, 0.030],
        ],
        tip: [0.130, 0.290, 0.050],
        skin: Skin::Blade,
        traits: Skin::Blade.usual(),
        ..WEED
    },
    Dweller {
        name: "dulse",
        after: "Palmaria palmata",
        homes: &[(Kelp, 1.0), (Wrack, 0.4)],
        warmth: [-1.5, 1.0, 13.0, 16.0],
        depth: [0.5, 1.0, 18.0, 25.0],
        size: Size::Small,
        tallest: 0.32,
        form: Form::Blade,
        many: 7,
        wide: 0.16,
        thick: 0.6,
        colours: [
            [0.170, 0.022, 0.040],
            [0.130, 0.016, 0.038],
            [0.210, 0.040, 0.050],
        ],
        tip: [0.240, 0.050, 0.070],
        skin: Skin::Blade,
        traits: Skin::Blade.usual(),
        ..WEED
    },
    Dweller {
        name: "coral weed",
        after: "Corallina officinalis",
        homes: &[(Kelp, 1.0), (Wrack, 0.5), (Maerl, 0.2)],
        warmth: [1.0, 4.0, 22.0, 26.0],
        depth: [0.3, 0.8, 24.0, 35.0],
        size: Size::Small,
        tallest: 0.12,
        form: Form::Weed,
        many: 4,
        wide: 0.7,
        thick: 0.05,
        colours: [
            [0.330, 0.120, 0.160],
            [0.280, 0.095, 0.140],
            [0.400, 0.190, 0.220],
        ],
        tip: [0.500, 0.340, 0.350],
        skin: Skin::Joints,
        traits: Skin::Joints.usual(),
        ..WEED
    },
    Dweller {
        name: "grape weed",
        after: "Caulerpa racemosa",
        homes: &[(Reef, 0.10), (SeaFloor, 0.05), (Seagrass, 0.1)],
        warmth: [17.0, 20.0, 999.0, 1000.0],
        depth: [0.8, 1.5, 25.0, 40.0],
        size: Size::Small,
        tallest: 0.15,
        form: Form::Lumps,
        many: 12,
        wide: 0.16,
        thick: 1.0,
        colours: [
            [0.090, 0.230, 0.040],
            [0.115, 0.250, 0.060],
            [0.070, 0.190, 0.045],
        ],
        tip: [0.150, 0.300, 0.080],
        skin: Skin::Bubbles,
        traits: Skin::Bubbles.usual(),
        ..WEED
    },
    Dweller {
        name: "maerl",
        after: "Lithothamnion corallioides",
        homes: &[(Maerl, 1.6), (SeaFloor, 0.02)],
        warmth: [3.0, 6.0, 20.0, 25.0],
        depth: [12.0, 18.0, 55.0, 85.0],
        size: Size::Small,
        tallest: 0.10,
        form: Form::Lumps,
        many: 9,
        wide: 0.22,
        thick: 0.7,
        colours: [
            [0.310, 0.090, 0.140],
            [0.360, 0.130, 0.160],
            [0.250, 0.075, 0.120],
        ],
        tip: [0.460, 0.250, 0.270],
        skin: Skin::Crust,
        traits: Skin::Crust.usual(),
        ..WEED
    },
    // ======== Grasses: land plants that went back.
    Dweller {
        name: "eelgrass",
        after: "Zostera marina",
        homes: &[(Seagrass, 1.0)],
        warmth: [0.0, 3.0, 19.0, 23.0],
        depth: [0.5, 1.0, 9.0, 14.0],
        size: Size::Small,
        tallest: 0.9,
        form: Form::Grass,
        many: 8,
        wide: 0.012,
        thick: 0.18,
        colours: [
            [0.045, 0.125, 0.028],
            [0.055, 0.140, 0.032],
            [0.040, 0.105, 0.028],
        ],
        tip: [0.085, 0.165, 0.040],
        skin: Skin::Veins,
        traits: Skin::Veins.usual(),
        ..WEED
    },
    Dweller {
        name: "Neptune grass",
        after: "Posidonia oceanica",
        homes: &[(Seagrass, 1.0)],
        warmth: [11.0, 14.0, 23.0, 27.0],
        food: [-1.0, 0.0, 0.35, 0.55],
        depth: [0.6, 1.2, 32.0, 42.0],
        size: Size::Small,
        tallest: 0.8,
        form: Form::Grass,
        many: 9,
        wide: 0.016,
        thick: 0.16,
        colours: [
            [0.035, 0.115, 0.040],
            [0.042, 0.130, 0.045],
            [0.050, 0.120, 0.034],
        ],
        tip: [0.100, 0.130, 0.050],
        skin: Skin::Veins,
        traits: Skin::Veins.usual(),
        ..WEED
    },
    Dweller {
        name: "turtle grass",
        after: "Thalassia testudinum",
        homes: &[(Seagrass, 1.0), (Reef, 0.08)],
        warmth: [19.0, 22.0, 999.0, 1000.0],
        depth: [0.5, 1.0, 12.0, 20.0],
        size: Size::Small,
        tallest: 0.35,
        form: Form::Grass,
        many: 7,
        wide: 0.036,
        thick: 0.25,
        colours: [
            [0.060, 0.150, 0.035],
            [0.075, 0.160, 0.038],
            [0.050, 0.130, 0.035],
        ],
        tip: [0.120, 0.165, 0.050],
        skin: Skin::Veins,
        traits: Skin::Veins.usual(),
        ..WEED
    },
    Dweller {
        name: "paddle weed",
        after: "Halophila ovalis",
        homes: &[(Seagrass, 0.6), (SeaFloor, 0.05)],
        warmth: [17.0, 20.0, 999.0, 1000.0],
        depth: [0.8, 2.0, 30.0, 45.0],
        size: Size::Small,
        tallest: 0.08,
        form: Form::Blade,
        many: 8,
        wide: 0.32,
        thick: 0.9,
        colours: [
            [0.075, 0.170, 0.040],
            [0.090, 0.185, 0.045],
            [0.062, 0.145, 0.038],
        ],
        tip: [0.110, 0.200, 0.055],
        skin: Skin::Veins,
        traits: Skin::Veins.usual(),
        ..WEED
    },
    // ======== Corals of warm, lit water.
    Dweller {
        name: "staghorn coral",
        after: "Acropora cervicornis",
        size: Size::Middle,
        tallest: 1.2,
        form: Form::Branch,
        many: 7,
        wide: 0.55,
        thick: 0.022,
        depth: [0.8, 2.0, 20.0, 30.0],
        colours: [
            [0.260, 0.160, 0.070],
            [0.180, 0.140, 0.240],
            [0.150, 0.210, 0.130],
        ],
        tip: [0.560, 0.520, 0.440],
        skin: Skin::Tubes,
        traits: Skin::Tubes.usual(),
        ..CORAL
    },
    Dweller {
        name: "elkhorn coral",
        after: "Acropora palmata",
        homes: &[(Reef, 0.8)],
        size: Size::Large,
        tallest: 2.0,
        form: Form::Branch,
        many: 5,
        wide: 0.75,
        thick: 0.055,
        depth: [0.5, 1.0, 6.0, 12.0],
        colours: [
            [0.270, 0.165, 0.060],
            [0.300, 0.190, 0.080],
            [0.230, 0.140, 0.055],
        ],
        tip: [0.520, 0.440, 0.300],
        skin: Skin::Tubes,
        traits: Skin::Tubes.usual(),
        ..CORAL
    },
    Dweller {
        name: "table coral",
        after: "Acropora hyacinthus",
        homes: &[(Reef, 1.0)],
        size: Size::Large,
        tallest: 0.9,
        form: Form::Table,
        many: 14,
        wide: 1.4,
        thick: 0.14,
        depth: [1.0, 2.5, 18.0, 28.0],
        colours: [
            [0.190, 0.150, 0.080],
            [0.140, 0.170, 0.110],
            [0.230, 0.140, 0.170],
        ],
        tip: [0.420, 0.380, 0.280],
        skin: Skin::Tubes,
        traits: Skin::Tubes.usual(),
        ..CORAL
    },
    Dweller {
        name: "brain coral",
        after: "Diploria labyrinthiformis",
        size: Size::Middle,
        tallest: 0.9,
        form: Form::Dome,
        many: 1,
        wide: 0.78,
        thick: 0.03,
        depth: [0.8, 2.0, 30.0, 45.0],
        colours: [
            [0.230, 0.180, 0.060],
            [0.150, 0.190, 0.080],
            [0.250, 0.200, 0.110],
        ],
        tip: [0.120, 0.170, 0.060],
        skin: Skin::Maze,
        traits: Skin::Maze.usual(),
        ..CORAL
    },
    Dweller {
        name: "boulder coral",
        after: "Porites lobata",
        homes: &[(Reef, 0.22)],
        size: Size::Large,
        tallest: 1.7,
        form: Form::Dome,
        many: 3,
        wide: 0.75,
        thick: 0.16,
        depth: [0.8, 2.0, 25.0, 45.0],
        colours: [
            [0.210, 0.170, 0.070],
            [0.170, 0.140, 0.190],
            [0.150, 0.170, 0.080],
        ],
        tip: [0.300, 0.250, 0.130],
        skin: Skin::Knobs,
        traits: Traits {
            scale: 1.6,
            relief: 0.6,
            ..Skin::Knobs.usual()
        },
        ..CORAL
    },
    Dweller {
        name: "star coral",
        after: "Orbicella faveolata",
        size: Size::Middle,
        tallest: 0.8,
        form: Form::Dome,
        many: 5,
        wide: 0.70,
        thick: 0.22,
        depth: [1.0, 3.0, 35.0, 55.0],
        colours: [
            [0.160, 0.190, 0.080],
            [0.210, 0.150, 0.070],
            [0.120, 0.180, 0.120],
        ],
        tip: [0.250, 0.300, 0.150],
        skin: Skin::Cups,
        traits: Skin::Cups.usual(),
        ..CORAL
    },
    Dweller {
        name: "pillar coral",
        after: "Dendrogyra cylindrus",
        homes: &[(Reef, 0.35)],
        size: Size::Large,
        tallest: 2.6,
        form: Form::Pillar,
        many: 6,
        wide: 0.40,
        thick: 0.075,
        depth: [1.0, 2.0, 20.0, 28.0],
        colours: [
            [0.190, 0.140, 0.070],
            [0.160, 0.130, 0.075],
            [0.210, 0.170, 0.100],
        ],
        tip: [0.260, 0.210, 0.130],
        skin: Skin::Maze,
        traits: Skin::Maze.usual(),
        ..CORAL
    },
    Dweller {
        name: "lettuce coral",
        after: "Agaricia agaricites",
        size: Size::Middle,
        tallest: 0.55,
        form: Form::Leafy,
        many: 9,
        wide: 0.85,
        thick: 0.5,
        depth: [2.0, 6.0, 45.0, 70.0],
        colours: [
            [0.210, 0.120, 0.050],
            [0.260, 0.105, 0.100],
            [0.170, 0.110, 0.060],
        ],
        tip: [0.420, 0.320, 0.210],
        skin: Skin::Plates,
        traits: Skin::Plates.usual(),
        ..CORAL
    },
    Dweller {
        name: "finger coral",
        after: "Porites porites",
        size: Size::Small,
        tallest: 0.28,
        form: Form::Pillar,
        many: 9,
        wide: 0.62,
        thick: 0.085,
        colours: [
            [0.250, 0.200, 0.120],
            [0.190, 0.160, 0.210],
            [0.260, 0.210, 0.090],
        ],
        tip: [0.340, 0.300, 0.220],
        skin: Skin::Honeycomb,
        traits: Skin::Honeycomb.usual(),
        ..CORAL
    },
    Dweller {
        name: "cauliflower coral",
        after: "Pocillopora damicornis",
        size: Size::Small,
        tallest: 0.26,
        form: Form::Branch,
        many: 6,
        wide: 0.62,
        thick: 0.055,
        colours: [
            [0.340, 0.130, 0.160],
            [0.250, 0.170, 0.080],
            [0.360, 0.200, 0.200],
        ],
        tip: [0.500, 0.300, 0.300],
        skin: Skin::Knobs,
        traits: Skin::Knobs.usual(),
        ..CORAL
    },
    Dweller {
        name: "mushroom coral",
        after: "Fungia fungites",
        homes: &[(Reef, 0.5), (SeaFloor, 0.04)],
        size: Size::Small,
        tallest: 0.22,
        form: Form::Disc,
        many: 14,
        wide: 0.5,
        thick: 0.24,
        colours: [
            [0.240, 0.150, 0.070],
            [0.140, 0.200, 0.110],
            [0.250, 0.130, 0.190],
        ],
        tip: [0.360, 0.270, 0.160],
        skin: Skin::Plates,
        traits: Skin::Plates.usual(),
        ..CORAL
    },
    Dweller {
        name: "fire coral",
        after: "Millepora complanata",
        size: Size::Small,
        tallest: 0.4,
        form: Form::Leafy,
        many: 7,
        wide: 0.55,
        thick: 0.12,
        depth: [0.5, 1.0, 14.0, 22.0],
        colours: [
            [0.370, 0.200, 0.040],
            [0.330, 0.170, 0.040],
            [0.400, 0.240, 0.060],
        ],
        tip: [0.620, 0.560, 0.420],
        skin: Skin::Knobs,
        traits: Skin::Knobs.usual(),
        ..CORAL
    },
    Dweller {
        name: "leather coral",
        after: "Sarcophyton glaucum",
        homes: &[(Reef, 0.7)],
        size: Size::Middle,
        tallest: 0.45,
        form: Form::Table,
        many: 10,
        wide: 0.62,
        thick: 0.32,
        colours: [
            [0.230, 0.200, 0.100],
            [0.190, 0.200, 0.130],
            [0.260, 0.210, 0.150],
        ],
        tip: [0.400, 0.370, 0.250],
        skin: Skin::Cups,
        traits: Skin::Cups.usual(),
        ..CORAL
    },
    Dweller {
        name: "sea fan",
        after: "Gorgonia ventalina",
        homes: &[(Reef, 0.8), (SpongeGarden, 0.2)],
        size: Size::Middle,
        tallest: 1.4,
        form: Form::Fan,
        many: 2,
        wide: 0.62,
        thick: 0.013,
        depth: [1.0, 3.0, 30.0, 60.0],
        colours: [
            [0.230, 0.070, 0.240],
            [0.300, 0.220, 0.050],
            [0.190, 0.060, 0.170],
        ],
        tip: [0.360, 0.170, 0.360],
        skin: Skin::Knobs,
        traits: Skin::Knobs.usual(),
        ..CORAL
    },
    Dweller {
        name: "organ pipe coral",
        after: "Tubipora musica",
        homes: &[(Reef, 0.6)],
        size: Size::Small,
        tallest: 0.22,
        form: Form::Pipes,
        many: 12,
        wide: 0.6,
        thick: 0.055,
        colours: [
            [0.350, 0.025, 0.025],
            [0.300, 0.030, 0.030],
            [0.390, 0.040, 0.035],
        ],
        tip: [0.300, 0.340, 0.250],
        skin: Skin::Rings,
        traits: Skin::Rings.usual(),
        ..CORAL
    },
    // ======== Corals that need no light.
    Dweller {
        name: "sun coral",
        after: "Tubastraea coccinea",
        homes: &[(Reef, 0.35), (SpongeGarden, 0.5), (SeaRock, 0.6)],
        warmth: [16.0, 18.0, 999.0, 1000.0],
        depth: [2.0, 8.0, 90.0, 140.0],
        size: Size::Small,
        tallest: 0.14,
        form: Form::Plumes,
        many: 7,
        wide: 0.7,
        thick: 0.14,
        colours: [
            [0.540, 0.150, 0.020],
            [0.600, 0.220, 0.020],
            [0.480, 0.110, 0.030],
        ],
        tip: [0.760, 0.440, 0.040],
        skin: Skin::Cups,
        traits: Skin::Cups.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
    Dweller {
        name: "red coral",
        after: "Corallium rubrum",
        homes: &[(SpongeGarden, 0.4), (SeaRock, 0.8), (ColdCoral, 0.2)],
        warmth: [9.0, 11.0, 18.0, 22.0],
        depth: [25.0, 40.0, 220.0, 700.0],
        size: Size::Small,
        tallest: 0.25,
        form: Form::Branch,
        many: 3,
        wide: 0.6,
        thick: 0.040,
        colours: one([0.440, 0.022, 0.020]),
        tip: [0.700, 0.560, 0.520],
        skin: Skin::Cups,
        traits: Skin::Cups.usual(),
        ..BASE
    },
    Dweller {
        name: "black coral",
        after: "Antipathes",
        homes: &[(SpongeGarden, 0.7), (ColdCoral, 0.4), (GlowGarden, 0.3)],
        warmth: [4.0, 8.0, 999.0, 1000.0],
        depth: [35.0, 60.0, 500.0, 1200.0],
        size: Size::Large,
        tallest: 2.4,
        form: Form::Weed,
        many: 6,
        wide: 0.42,
        thick: 0.018,
        colours: [
            [0.160, 0.070, 0.030],
            [0.190, 0.150, 0.110],
            [0.110, 0.100, 0.040],
        ],
        tip: [0.260, 0.140, 0.070],
        skin: Skin::Thorns,
        traits: Skin::Thorns.usual(),
        ..BASE
    },
    Dweller {
        name: "wire coral",
        after: "Cirrhipathes",
        homes: &[(SpongeGarden, 0.6), (Reef, 0.10)],
        warmth: [14.0, 17.0, 999.0, 1000.0],
        depth: [15.0, 30.0, 250.0, 500.0],
        size: Size::Middle,
        tallest: 1.8,
        form: Form::Whip,
        many: 3,
        wide: 0.30,
        thick: 0.007,
        colours: [
            [0.260, 0.240, 0.070],
            [0.190, 0.150, 0.070],
            [0.160, 0.200, 0.110],
        ],
        tip: [0.340, 0.320, 0.140],
        skin: Skin::Thorns,
        traits: Skin::Thorns.usual(),
        ..BASE
    },
    Dweller {
        name: "reef lophelia",
        after: "Desmophyllum pertusum (Lophelia)",
        homes: &[(ColdCoral, 2.0)],
        warmth: [3.0, 4.0, 12.0, 14.0],
        depth: [80.0, 180.0, 1000.0, 2000.0],
        size: Size::Middle,
        tallest: 1.6,
        form: Form::Branch,
        many: 9,
        wide: 0.68,
        thick: 0.018,
        colours: [
            [0.560, 0.530, 0.480],
            [0.560, 0.380, 0.300],
            [0.480, 0.450, 0.400],
        ],
        tip: [0.700, 0.560, 0.460],
        skin: Skin::Cups,
        traits: Skin::Cups.usual(),
        ..BASE
    },
    Dweller {
        name: "bubblegum coral",
        after: "Paragorgia arborea",
        homes: &[(ColdCoral, 1.0), (PolarGarden, 0.2)],
        warmth: [1.5, 3.0, 9.0, 12.0],
        depth: [150.0, 250.0, 1100.0, 1600.0],
        size: Size::Large,
        tallest: 3.5,
        form: Form::Fan,
        many: 3,
        wide: 0.60,
        thick: 0.030,
        colours: [
            [0.500, 0.120, 0.150],
            [0.450, 0.060, 0.060],
            [0.540, 0.300, 0.290],
        ],
        tip: [0.640, 0.300, 0.330],
        skin: Skin::Bubbles,
        traits: Skin::Bubbles.usual(),
        glow: Glow::Wave,
        ..BASE
    },
    Dweller {
        name: "bamboo coral",
        after: "Keratoisis",
        homes: &[(ColdCoral, 0.6), (PenField, 0.12), (Ooze, 0.02)],
        depth: [400.0, 700.0, 2800.0, 4000.0],
        size: Size::Middle,
        tallest: 1.3,
        form: Form::Branch,
        many: 2,
        wide: 0.35,
        thick: 0.010,
        colours: [
            [0.540, 0.430, 0.340],
            [0.480, 0.280, 0.200],
            [0.560, 0.480, 0.420],
        ],
        tip: [0.200, 0.480, 0.620],
        glow: Glow::Wave,
        skin: Skin::Joints,
        traits: Skin::Joints.usual(),
        ..DEEP
    },
    Dweller {
        name: "sea pen",
        after: "Pennatula phosphorea",
        homes: &[(PenField, 1.2), (SeaFloor, 0.05)],
        warmth: [1.0, 3.0, 14.0, 17.0],
        depth: [25.0, 60.0, 1500.0, 2300.0],
        size: Size::Small,
        tallest: 0.35,
        form: Form::Pen,
        many: 11,
        wide: 0.22,
        thick: 0.020,
        colours: [
            [0.420, 0.070, 0.060],
            [0.460, 0.180, 0.100],
            [0.400, 0.300, 0.250],
        ],
        tip: [0.180, 0.620, 0.480],
        glow: Glow::Wave,
        skin: Skin::Column,
        traits: Skin::Column.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
    Dweller {
        name: "tall sea pen",
        after: "Funiculina quadrangularis",
        homes: &[(PenField, 0.8)],
        warmth: [2.0, 4.0, 13.0, 16.0],
        depth: [60.0, 100.0, 1800.0, 2500.0],
        size: Size::Middle,
        tallest: 1.8,
        form: Form::Pen,
        many: 20,
        wide: 0.035,
        thick: 0.004,
        colours: one([0.480, 0.420, 0.340]),
        tip: [0.560, 0.480, 0.380],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
    Dweller {
        name: "sea pansy",
        after: "Renilla reniformis",
        homes: &[(SeaFloor, 0.05), (ShellBed, 0.15)],
        warmth: [12.0, 15.0, 999.0, 1000.0],
        depth: [1.0, 3.0, 40.0, 70.0],
        size: Size::Small,
        tallest: 0.09,
        form: Form::Disc,
        many: 16,
        wide: 0.5,
        thick: 0.14,
        colours: [
            [0.330, 0.100, 0.250],
            [0.280, 0.080, 0.230],
            [0.380, 0.150, 0.290],
        ],
        tip: [0.160, 0.560, 0.420],
        glow: Glow::Wave,
        skin: Skin::Cups,
        traits: Skin::Cups.usual(),
        ..BASE
    },
    // ======== Anemones and their kin.
    Dweller {
        name: "plumose anemone",
        after: "Metridium senile",
        homes: &[
            (Kelp, 0.6),
            (SpongeGarden, 0.3),
            (SeaRock, 1.0),
            (ShellBed, 0.2),
        ],
        warmth: [-1.0, 1.0, 14.0, 17.0],
        depth: [1.0, 3.0, 120.0, 200.0],
        size: Size::Small,
        tallest: 0.35,
        form: Form::Anemone,
        many: 26,
        wide: 0.30,
        thick: 0.17,
        colours: [
            [0.560, 0.530, 0.480],
            [0.500, 0.210, 0.060],
            [0.330, 0.220, 0.130],
        ],
        tip: [0.660, 0.620, 0.560],
        way: Way::Hunt,
        skin: Skin::Column,
        traits: Skin::Column.usual(),
        ..BASE
    },
    Dweller {
        name: "carpet anemone",
        after: "Stichodactyla gigantea",
        homes: &[(Reef, 0.35), (Seagrass, 0.05)],
        warmth: [20.0, 22.0, 999.0, 1000.0],
        depth: [0.8, 1.5, 15.0, 25.0],
        size: Size::Small,
        tallest: 0.5,
        form: Form::Anemone,
        many: 34,
        wide: 0.75,
        thick: 0.45,
        colours: [
            [0.200, 0.150, 0.080],
            [0.160, 0.130, 0.110],
            [0.220, 0.160, 0.130],
        ],
        tip: [0.180, 0.280, 0.150],
        way: Way::Garden,
        skin: Skin::Column,
        traits: Skin::Column.usual(),
        ..BASE
    },
    Dweller {
        name: "dahlia anemone",
        after: "Urticina felina",
        homes: &[
            (Kelp, 0.80),
            (Wrack, 0.40),
            (SeaRock, 0.70),
            (ShellBed, 0.20),
        ],
        warmth: [-1.0, 1.0, 15.0, 18.0],
        depth: [0.4, 1.0, 60.0, 100.0],
        size: Size::Small,
        tallest: 0.18,
        form: Form::Anemone,
        many: 40,
        wide: 0.72,
        thick: 0.42,
        colours: [
            [0.360, 0.050, 0.050],
            [0.200, 0.240, 0.120],
            [0.420, 0.200, 0.160],
        ],
        tip: [0.560, 0.360, 0.300],
        skin: Skin::Column,
        traits: Skin::Column.usual(),
        way: Way::Hunt,
        ..BASE
    },
    Dweller {
        name: "giant green anemone",
        after: "Anthopleura xanthogrammica",
        homes: &[(Wrack, 0.90), (Kelp, 0.50)],
        warmth: [4.0, 7.0, 18.0, 22.0],
        depth: [0.3, 0.5, 12.0, 20.0],
        size: Size::Small,
        tallest: 0.25,
        form: Form::Anemone,
        many: 44,
        wide: 0.62,
        thick: 0.34,
        colours: [
            [0.090, 0.170, 0.090],
            [0.120, 0.190, 0.100],
            [0.100, 0.130, 0.090],
        ],
        tip: [0.140, 0.460, 0.220],
        skin: Skin::Column,
        traits: Skin::Column.usual(),
        way: Way::Garden,
        ..BASE
    },
    Dweller {
        name: "snakelocks anemone",
        after: "Anemonia viridis",
        homes: &[(Wrack, 0.50), (Seagrass, 0.30), (Kelp, 0.20)],
        warmth: [8.0, 11.0, 23.0, 27.0],
        depth: [0.3, 0.6, 15.0, 25.0],
        size: Size::Small,
        tallest: 0.16,
        form: Form::Anemone,
        many: 46,
        wide: 0.95,
        thick: 0.24,
        colours: [
            [0.140, 0.130, 0.080],
            [0.160, 0.120, 0.080],
            [0.120, 0.130, 0.090],
        ],
        tip: [0.240, 0.340, 0.120],
        skin: Skin::Column,
        traits: Skin::Column.usual(),
        way: Way::Garden,
        ..BASE
    },
    Dweller {
        name: "bubble-tip anemone",
        after: "Entacmaea quadricolor",
        homes: &[(Reef, 0.50)],
        warmth: [20.0, 22.0, 999.0, 1000.0],
        depth: [1.0, 2.0, 30.0, 45.0],
        size: Size::Small,
        tallest: 0.35,
        form: Form::Anemone,
        many: 38,
        wide: 0.7,
        thick: 0.3,
        colours: [
            [0.300, 0.090, 0.100],
            [0.180, 0.120, 0.080],
            [0.280, 0.140, 0.100],
        ],
        tip: [0.420, 0.240, 0.120],
        skin: Skin::Column,
        traits: Skin::Column.usual(),
        way: Way::Garden,
        ..BASE
    },
    Dweller {
        name: "jewel anemones",
        after: "Corynactis viridis",
        homes: &[(SeaRock, 1.20), (Kelp, 0.50), (SpongeGarden, 0.40)],
        warmth: [8.0, 10.0, 18.0, 21.0],
        depth: [1.0, 3.0, 80.0, 120.0],
        size: Size::Small,
        tallest: 0.05,
        form: Form::Plumes,
        many: 14,
        wide: 0.75,
        thick: 0.075,
        colours: [
            [0.550, 0.080, 0.300],
            [0.300, 0.500, 0.200],
            [0.550, 0.280, 0.080],
        ],
        tip: [0.660, 0.500, 0.560],
        skin: Skin::Column,
        traits: Skin::Column.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        way: Way::Hunt,
        ..BASE
    },
    Dweller {
        name: "flytrap anemone",
        after: "Actinoscyphia aurelia",
        homes: &[(PenField, 0.30), (Ooze, 0.06), (ColdCoral, 0.30)],
        depth: [500.0, 900.0, 2200.0, 3000.0],
        size: Size::Small,
        tallest: 0.30,
        form: Form::Anemone,
        many: 54,
        wide: 0.92,
        thick: 0.62,
        colours: [
            [0.480, 0.240, 0.160],
            [0.440, 0.180, 0.140],
            [0.500, 0.320, 0.240],
        ],
        tip: [0.600, 0.420, 0.320],
        skin: Skin::Gills,
        traits: Skin::Gills.usual(),
        way: Way::Hunt,
        ..BASE
    },
    Dweller {
        name: "tube anemone",
        after: "Cerianthus membranaceus",
        homes: &[(SeaFloor, 0.06), (PenField, 0.25), (Maerl, 0.2)],
        warmth: [7.0, 10.0, 24.0, 28.0],
        depth: [4.0, 8.0, 150.0, 400.0],
        size: Size::Small,
        tallest: 0.35,
        form: Form::Anemone,
        many: 28,
        wide: 0.85,
        thick: 0.07,
        colours: [
            [0.120, 0.090, 0.070],
            [0.100, 0.070, 0.090],
            [0.140, 0.110, 0.080],
        ],
        tip: [0.460, 0.300, 0.520],
        way: Way::Hunt,
        skin: Skin::Rings,
        traits: Skin::Rings.usual(),
        ..BASE
    },
    Dweller {
        name: "giant hydroid",
        after: "Branchiocerianthus imperator",
        homes: &[(PenField, 0.10), (Ooze, 0.020), (GlowGarden, 0.4)],
        depth: [50.0, 200.0, 5000.0, 5500.0],
        size: Size::Middle,
        tallest: 1.6,
        form: Form::Lily,
        many: 18,
        wide: 0.20,
        thick: 0.008,
        colours: [
            [0.450, 0.140, 0.130],
            [0.500, 0.250, 0.220],
            [0.420, 0.110, 0.160],
        ],
        tip: [0.620, 0.460, 0.420],
        way: Way::Hunt,
        skin: Skin::Gills,
        traits: Skin::Gills.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        glow: Glow::Ring,
        ..DEEP
    },
    // ======== Sponges.
    Dweller {
        name: "barrel sponge",
        after: "Xestospongia muta",
        homes: &[(Reef, 0.30), (SpongeGarden, 0.8)],
        warmth: [17.0, 20.0, 999.0, 1000.0],
        depth: [6.0, 12.0, 90.0, 130.0],
        size: Size::Large,
        tallest: 1.8,
        form: Form::Vase,
        many: 10,
        wide: 0.46,
        thick: 0.10,
        colours: [
            [0.260, 0.110, 0.075],
            [0.230, 0.130, 0.090],
            [0.290, 0.140, 0.110],
        ],
        tip: [0.330, 0.190, 0.140],
        skin: Skin::Scutes,
        traits: Skin::Scutes.usual(),
        ..BASE
    },
    Dweller {
        name: "yellow tube sponge",
        after: "Aplysina fistularis",
        homes: &[(Reef, 0.5), (SpongeGarden, 0.8)],
        warmth: [18.0, 21.0, 999.0, 1000.0],
        depth: [4.0, 9.0, 70.0, 110.0],
        size: Size::Middle,
        tallest: 0.7,
        form: Form::Pipes,
        many: 6,
        wide: 0.42,
        thick: 0.080,
        colours: [
            [0.500, 0.340, 0.030],
            [0.440, 0.300, 0.040],
            [0.300, 0.110, 0.330],
        ],
        tip: [0.560, 0.420, 0.090],
        skin: Skin::Sponge,
        traits: Skin::Sponge.usual(),
        ..BASE
    },
    Dweller {
        name: "breadcrumb sponge",
        after: "Halichondria panicea",
        homes: &[
            (Kelp, 0.6),
            (SeaRock, 0.6),
            (Wrack, 0.3),
            (SpongeGarden, 0.3),
        ],
        warmth: [-1.0, 2.0, 16.0, 19.0],
        depth: [0.5, 1.0, 90.0, 300.0],
        size: Size::Small,
        tallest: 0.16,
        form: Form::Lumps,
        many: 8,
        wide: 0.30,
        thick: 0.6,
        colours: [
            [0.440, 0.290, 0.060],
            [0.250, 0.270, 0.070],
            [0.500, 0.340, 0.100],
        ],
        tip: [0.540, 0.390, 0.140],
        skin: Skin::Sponge,
        traits: Skin::Sponge.usual(),
        ..BASE
    },
    Dweller {
        name: "Venus' flower basket",
        after: "Euplectella aspergillum",
        homes: &[
            (SpongeGarden, 0.4),
            (PenField, 0.15),
            (Ooze, 0.03),
            (GlowGarden, 0.4),
        ],
        depth: [90.0, 180.0, 1000.0, 2000.0],
        size: Size::Small,
        tallest: 0.30,
        form: Form::Vase,
        many: 8,
        wide: 0.17,
        thick: 0.03,
        colours: one([0.620, 0.640, 0.640]),
        tip: [0.740, 0.760, 0.760],
        skin: Skin::Glass,
        traits: Skin::Glass.usual(),
        ..DEEP
    },
    Dweller {
        name: "volcano sponge",
        after: "Anoxycalyx joubini",
        homes: &[(PolarGarden, 0.9)],
        warmth: [-3.0, -2.5, 0.5, 2.0],
        depth: [15.0, 30.0, 300.0, 450.0],
        size: Size::Large,
        tallest: 1.9,
        form: Form::Vase,
        many: 9,
        wide: 0.38,
        thick: 0.13,
        colours: [
            [0.560, 0.520, 0.440],
            [0.480, 0.430, 0.330],
            [0.600, 0.570, 0.500],
        ],
        tip: [0.640, 0.600, 0.520],
        skin: Skin::Sponge,
        traits: Skin::Sponge.usual(),
        ..BASE
    },
    Dweller {
        name: "stalked glass sponge",
        after: "Hyalonema",
        homes: &[(Ooze, 0.10), (Nodules, 0.35)],
        depth: [600.0, 1200.0, 5500.0, 6500.0],
        size: Size::Middle,
        tallest: 0.7,
        form: Form::Palm,
        many: 9,
        wide: 0.16,
        thick: 0.008,
        colours: one([0.560, 0.560, 0.530]),
        tip: [0.640, 0.620, 0.560],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Glass,
        frill_traits: Skin::Glass.usual(),
        ..DEEP
    },
    Dweller {
        name: "harp sponge",
        after: "Chondrocladia lyra",
        homes: &[(Ooze, 0.04), (GlowGarden, 0.4), (Nodules, 0.12)],
        depth: [1500.0, 2800.0, 4200.0, 5000.0],
        size: Size::Middle,
        tallest: 0.45,
        form: Form::Whip,
        many: 16,
        wide: 0.60,
        thick: 0.012,
        colours: one([0.560, 0.520, 0.450]),
        tip: [0.700, 0.660, 0.560],
        way: Way::Hunt,
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        glow: Glow::Steady,
        ..DEEP
    },
    // ======== Clams and their kin: the shells.
    Dweller {
        name: "giant clam",
        after: "Tridacna gigas",
        homes: &[(Reef, 0.40), (SeaFloor, 0.02), (Seagrass, 0.03)],
        warmth: [21.0, 23.0, 999.0, 1000.0],
        depth: [1.5, 2.5, 18.0, 24.0],
        size: Size::Middle,
        tallest: 1.2,
        form: Form::Clam,
        many: 5,
        wide: 0.62,
        thick: 0.9,
        colours: [
            [0.420, 0.400, 0.350],
            [0.380, 0.350, 0.290],
            [0.440, 0.420, 0.390],
        ],
        tip: [0.050, 0.200, 0.270],
        way: Way::Garden,
        skin: Skin::Scutes,
        traits: Skin::Scutes.usual(),
        frill: Skin::Maze,
        frill_traits: Skin::Maze.usual(),
        ..BASE
    },
    Dweller {
        name: "small giant clam",
        after: "Tridacna maxima",
        homes: &[(Reef, 0.45)],
        warmth: [20.0, 22.0, 999.0, 1000.0],
        depth: [0.8, 1.5, 12.0, 20.0],
        size: Size::Small,
        tallest: 0.30,
        form: Form::Clam,
        many: 5,
        wide: 0.55,
        thick: 1.0,
        colours: [
            [0.360, 0.330, 0.270],
            [0.400, 0.360, 0.280],
            [0.340, 0.320, 0.280],
        ],
        tip: [0.040, 0.260, 0.480],
        way: Way::Garden,
        skin: Skin::Scutes,
        traits: Skin::Scutes.usual(),
        frill: Skin::Maze,
        frill_traits: Skin::Maze.usual(),
        ..BASE
    },
    Dweller {
        name: "blue mussels",
        after: "Mytilus edulis",
        homes: &[(ShellBed, 1.5), (Wrack, 0.6), (Kelp, 0.1)],
        warmth: [-1.0, 2.0, 18.0, 22.0],
        depth: [0.2, 0.5, 14.0, 30.0],
        size: Size::Small,
        tallest: 0.30,
        form: Form::Shells,
        many: 16,
        wide: 0.24,
        thick: 0.5,
        colours: [
            [0.032, 0.036, 0.068],
            [0.044, 0.044, 0.060],
            [0.060, 0.046, 0.040],
        ],
        tip: [0.140, 0.140, 0.190],
        skin: Skin::Shell,
        traits: Traits {
            count: 0,
            ..Skin::Shell.usual()
        },
        ..BASE
    },
    Dweller {
        name: "oysters",
        after: "Crassostrea virginica",
        homes: &[(ShellBed, 1.3)],
        warmth: [8.0, 12.0, 999.0, 1000.0],
        depth: [0.3, 0.6, 10.0, 18.0],
        size: Size::Small,
        tallest: 0.36,
        form: Form::Shells,
        many: 12,
        wide: 0.36,
        thick: 0.9,
        colours: [
            [0.250, 0.230, 0.200],
            [0.200, 0.190, 0.170],
            [0.300, 0.270, 0.230],
        ],
        tip: [0.420, 0.390, 0.350],
        skin: Skin::Flakes,
        traits: Skin::Flakes.usual(),
        ..BASE
    },
    Dweller {
        name: "scallop",
        after: "Pecten maximus",
        homes: &[(SeaFloor, 0.05), (Maerl, 0.5), (ShellBed, 0.3)],
        warmth: [3.0, 6.0, 18.0, 22.0],
        depth: [5.0, 10.0, 80.0, 140.0],
        size: Size::Small,
        tallest: 0.15,
        form: Form::Clam,
        many: 11,
        wide: 0.92,
        thick: 0.35,
        colours: [
            [0.420, 0.170, 0.110],
            [0.480, 0.300, 0.200],
            [0.340, 0.130, 0.120],
        ],
        tip: [0.560, 0.360, 0.200],
        skin: Skin::Shell,
        traits: Traits {
            count: 8,
            ..Skin::Shell.usual()
        },
        frill: Skin::Gills,
        frill_traits: Skin::Gills.usual(),
        ..BASE
    },
    Dweller {
        name: "vent clam",
        after: "Calyptogena magnifica",
        homes: &[(Vents, 1.0), (ColdSeep, 1.2)],
        depth: [300.0, 500.0, 4500.0, 5500.0],
        size: Size::Small,
        tallest: 0.25,
        form: Form::Clam,
        many: 0,
        wide: 0.50,
        thick: 0.55,
        colours: [
            [0.620, 0.600, 0.550],
            [0.560, 0.530, 0.460],
            [0.640, 0.620, 0.590],
        ],
        tip: [0.460, 0.040, 0.035],
        way: Way::Vent,
        skin: Skin::Shell,
        traits: Traits {
            count: 0,
            ..Skin::Shell.usual()
        },
        frill: Skin::Gills,
        frill_traits: Skin::Gills.usual(),
        ..BASE
    },
    Dweller {
        name: "vent mussels",
        after: "Bathymodiolus thermophilus",
        homes: &[(Vents, 1.0), (ColdSeep, 1.0)],
        depth: [300.0, 500.0, 3600.0, 4600.0],
        size: Size::Small,
        tallest: 0.40,
        form: Form::Shells,
        many: 14,
        wide: 0.30,
        thick: 0.6,
        colours: [
            [0.170, 0.100, 0.035],
            [0.210, 0.130, 0.050],
            [0.130, 0.080, 0.035],
        ],
        tip: [0.300, 0.200, 0.080],
        way: Way::Vent,
        skin: Skin::Shell,
        traits: Traits {
            count: 0,
            ..Skin::Shell.usual()
        },
        ..BASE
    },
    // ======== Cucumbers.
    Dweller {
        name: "lollyfish",
        after: "Holothuria atra",
        homes: &[(SeaFloor, 0.07), (Reef, 0.20), (Seagrass, 0.12)],
        warmth: [18.0, 21.0, 999.0, 1000.0],
        depth: [0.5, 1.0, 20.0, 30.0],
        size: Size::Small,
        tallest: 0.40,
        form: Form::Cucumber,
        many: 0,
        wide: 0.17,
        thick: 0.0,
        colours: [
            [0.020, 0.016, 0.018],
            [0.030, 0.020, 0.018],
            [0.040, 0.034, 0.030],
        ],
        tip: [0.090, 0.050, 0.050],
        way: Way::Mud,
        skin: Skin::Warts,
        traits: Skin::Warts.usual(),
        ..BASE
    },
    Dweller {
        name: "pineapple cucumber",
        after: "Thelenota ananas",
        homes: &[(Reef, 0.12), (SeaFloor, 0.03)],
        warmth: [20.0, 22.0, 999.0, 1000.0],
        depth: [2.0, 5.0, 25.0, 35.0],
        size: Size::Small,
        tallest: 0.70,
        form: Form::Cucumber,
        many: 30,
        wide: 0.20,
        thick: 0.6,
        colours: [
            [0.330, 0.110, 0.040],
            [0.290, 0.090, 0.040],
            [0.360, 0.140, 0.060],
        ],
        tip: [0.460, 0.190, 0.070],
        way: Way::Mud,
        skin: Skin::Warts,
        traits: Skin::Warts.usual(),
        ..BASE
    },
    Dweller {
        name: "red cucumber",
        after: "Apostichopus californicus",
        homes: &[
            (Kelp, 0.25),
            (SeaFloor, 0.04),
            (SpongeGarden, 0.15),
            (Maerl, 0.2),
        ],
        warmth: [2.0, 5.0, 14.0, 17.0],
        depth: [1.0, 3.0, 110.0, 250.0],
        size: Size::Small,
        tallest: 0.48,
        form: Form::Cucumber,
        many: 18,
        wide: 0.16,
        thick: 0.8,
        colours: [
            [0.270, 0.055, 0.030],
            [0.220, 0.070, 0.040],
            [0.300, 0.090, 0.050],
        ],
        tip: [0.480, 0.220, 0.110],
        way: Way::Mud,
        skin: Skin::Warts,
        traits: Skin::Warts.usual(),
        ..BASE
    },
    Dweller {
        name: "sea pig",
        after: "Scotoplanes globosa",
        homes: &[(Ooze, 0.55), (Nodules, 0.2)],
        depth: [1000.0, 1500.0, 6000.0, 6800.0],
        size: Size::Small,
        tallest: 0.17,
        form: Form::SeaPig,
        many: 6,
        wide: 0.25,
        thick: 0.5,
        colours: [
            [0.500, 0.300, 0.290],
            [0.540, 0.380, 0.360],
            [0.460, 0.280, 0.310],
        ],
        tip: [0.580, 0.400, 0.390],
        way: Way::Mud,
        skin: Skin::Warts,
        traits: Skin::Warts.usual(),
        ..DEEP
    },
    Dweller {
        name: "gummy squirrel",
        after: "Psychropotes longicauda",
        homes: &[(Ooze, 0.12), (Nodules, 0.35)],
        depth: [2000.0, 3000.0, 5400.0, 6200.0],
        size: Size::Small,
        tallest: 0.55,
        form: Form::Cucumber,
        many: 1,
        wide: 0.17,
        thick: 0.9,
        colours: [
            [0.480, 0.340, 0.050],
            [0.440, 0.380, 0.110],
            [0.280, 0.080, 0.190],
        ],
        tip: [0.300, 0.040, 0.060],
        way: Way::Mud,
        skin: Skin::Warts,
        traits: Skin::Warts.usual(),
        glow: Glow::Points,
        ..DEEP
    },
    // ======== Urchins, stars and lilies.
    Dweller {
        name: "long-spined urchin",
        after: "Diadema antillarum",
        homes: &[(Reef, 0.45), (Seagrass, 0.08), (SeaFloor, 0.02)],
        warmth: [18.0, 20.0, 999.0, 1000.0],
        depth: [0.8, 1.5, 25.0, 45.0],
        size: Size::Small,
        tallest: 0.42,
        form: Form::Urchin,
        many: 48,
        wide: 0.14,
        thick: 0.010,
        colours: one([0.014, 0.012, 0.018]),
        tip: [0.024, 0.020, 0.040],
        way: Way::Graze,
        skin: Skin::Test,
        traits: Skin::Test.usual(),
        ..BASE
    },
    Dweller {
        name: "green urchin",
        after: "Strongylocentrotus droebachiensis",
        homes: &[(Kelp, 1.0), (Wrack, 0.3), (SeaFloor, 0.04), (SeaRock, 0.4)],
        warmth: [-1.5, 0.0, 12.0, 15.0],
        depth: [0.6, 1.5, 60.0, 200.0],
        size: Size::Small,
        tallest: 0.09,
        form: Form::Urchin,
        many: 40,
        wide: 0.36,
        thick: 0.022,
        colours: [
            [0.130, 0.170, 0.070],
            [0.180, 0.100, 0.190],
            [0.100, 0.130, 0.070],
        ],
        tip: [0.230, 0.270, 0.130],
        way: Way::Graze,
        skin: Skin::Test,
        traits: Skin::Test.usual(),
        ..BASE
    },
    Dweller {
        name: "sand dollar",
        after: "Echinarachnius parma",
        homes: &[(SeaFloor, 0.10)],
        warmth: [-1.0, 1.0, 20.0, 25.0],
        depth: [0.8, 2.0, 60.0, 200.0],
        size: Size::Small,
        tallest: 0.08,
        form: Form::Disc,
        many: 0,
        wide: 0.5,
        thick: 0.10,
        colours: [
            [0.180, 0.100, 0.100],
            [0.210, 0.140, 0.120],
            [0.340, 0.310, 0.260],
        ],
        tip: [0.120, 0.070, 0.080],
        way: Way::Mud,
        skin: Skin::Petals,
        traits: Skin::Petals.usual(),
        ..BASE
    },
    Dweller {
        name: "cushion star",
        after: "Oreaster reticulatus",
        homes: &[(Seagrass, 0.15), (SeaFloor, 0.04), (Reef, 0.08)],
        warmth: [19.0, 21.0, 999.0, 1000.0],
        depth: [0.6, 1.0, 25.0, 40.0],
        size: Size::Small,
        tallest: 0.40,
        form: Form::Star,
        many: 5,
        wide: 0.34,
        thick: 0.20,
        colours: [
            [0.480, 0.200, 0.060],
            [0.420, 0.110, 0.060],
            [0.380, 0.290, 0.130],
        ],
        tip: [0.600, 0.420, 0.180],
        way: Way::Graze,
        skin: Skin::Net,
        traits: Skin::Net.usual(),
        ..BASE
    },
    Dweller {
        name: "sunflower star",
        after: "Pycnopodia helianthoides",
        homes: &[(Kelp, 0.22), (SeaFloor, 0.02), (ShellBed, 0.2)],
        warmth: [2.0, 4.0, 14.0, 17.0],
        depth: [0.8, 2.0, 120.0, 400.0],
        size: Size::Small,
        tallest: 0.80,
        form: Form::Star,
        many: 20,
        wide: 0.20,
        thick: 0.09,
        colours: [
            [0.460, 0.170, 0.060],
            [0.330, 0.120, 0.260],
            [0.420, 0.260, 0.100],
        ],
        tip: [0.560, 0.330, 0.200],
        way: Way::Hunt,
        skin: Skin::Net,
        traits: Skin::Net.usual(),
        ..BASE
    },
    Dweller {
        name: "brittle star",
        after: "Ophiothrix fragilis",
        homes: &[
            (ShellBed, 0.4),
            (Maerl, 0.4),
            (PenField, 0.4),
            (Ooze, 0.12),
            (SpongeGarden, 0.3),
        ],
        depth: [5.0, 15.0, 5000.0, 6000.0],
        size: Size::Small,
        tallest: 0.24,
        form: Form::Star,
        many: 5,
        wide: 0.05,
        thick: 0.07,
        colours: [
            [0.310, 0.140, 0.120],
            [0.250, 0.200, 0.170],
            [0.360, 0.230, 0.110],
        ],
        tip: [0.420, 0.300, 0.240],
        skin: Skin::Net,
        traits: Skin::Net.usual(),
        glow: Glow::Wave,
        ..BASE
    },
    Dweller {
        name: "feather star",
        after: "Cenometra / Promachocrinus",
        homes: &[
            (Reef, 0.30),
            (PolarGarden, 0.4),
            (SpongeGarden, 0.4),
            (ColdCoral, 0.3),
        ],
        depth: [3.0, 8.0, 900.0, 1500.0],
        size: Size::Small,
        tallest: 0.26,
        form: Form::Lily,
        many: 14,
        wide: 0.80,
        thick: 0.0,
        colours: [
            [0.430, 0.270, 0.040],
            [0.330, 0.050, 0.050],
            [0.070, 0.060, 0.070],
        ],
        tip: [0.560, 0.410, 0.130],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
    Dweller {
        name: "passion flower star",
        after: "Ptilometra australis",
        homes: &[(Reef, 0.20), (SpongeGarden, 0.40), (SeaFloor, 0.02)],
        warmth: [13.0, 16.0, 999.0, 1000.0],
        depth: [5.0, 10.0, 120.0, 250.0],
        size: Size::Small,
        tallest: 0.22,
        form: Form::Lily,
        many: 18,
        wide: 0.85,
        thick: 0.0,
        colours: [
            [0.400, 0.030, 0.060],
            [0.330, 0.020, 0.050],
            [0.460, 0.100, 0.050],
        ],
        tip: [0.550, 0.120, 0.100],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
    Dweller {
        name: "Bennett's feather star",
        after: "Anneissia bennetti",
        homes: &[(Reef, 0.35)],
        warmth: [20.0, 22.0, 999.0, 1000.0],
        depth: [3.0, 6.0, 40.0, 60.0],
        size: Size::Small,
        tallest: 0.32,
        form: Form::Lily,
        many: 28,
        wide: 0.75,
        thick: 0.0,
        colours: [
            [0.480, 0.360, 0.050],
            [0.120, 0.220, 0.080],
            [0.100, 0.080, 0.100],
        ],
        tip: [0.620, 0.520, 0.100],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
    Dweller {
        name: "common feather star",
        after: "Antedon bifida",
        homes: &[
            (Kelp, 0.50),
            (SpongeGarden, 0.40),
            (Maerl, 0.30),
            (SeaRock, 0.60),
        ],
        warmth: [5.0, 7.0, 16.0, 19.0],
        depth: [4.0, 8.0, 200.0, 450.0],
        size: Size::Small,
        tallest: 0.12,
        form: Form::Lily,
        many: 10,
        wide: 0.95,
        thick: 0.0,
        colours: [
            [0.420, 0.100, 0.080],
            [0.450, 0.240, 0.100],
            [0.400, 0.330, 0.280],
        ],
        tip: [0.520, 0.260, 0.200],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
    Dweller {
        name: "antarctic feather star",
        after: "Promachocrinus kerguelensis",
        homes: &[(PolarGarden, 0.90)],
        warmth: [-3.0, -2.5, 1.5, 3.0],
        depth: [12.0, 25.0, 1000.0, 2000.0],
        size: Size::Small,
        tallest: 0.34,
        form: Form::Lily,
        many: 20,
        wide: 0.8,
        thick: 0.0,
        colours: [
            [0.460, 0.360, 0.200],
            [0.340, 0.180, 0.090],
            [0.400, 0.320, 0.240],
        ],
        tip: [0.580, 0.460, 0.280],
        skin: Skin::Plain,
        traits: Skin::Plain.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
    Dweller {
        name: "sea lily",
        after: "Neocrinus decorus",
        homes: &[
            (ColdCoral, 0.5),
            (PenField, 0.15),
            (Ooze, 0.03),
            (SpongeGarden, 0.2),
        ],
        depth: [150.0, 220.0, 2500.0, 5000.0],
        size: Size::Middle,
        tallest: 0.8,
        form: Form::Lily,
        many: 16,
        wide: 0.30,
        thick: 0.010,
        colours: [
            [0.500, 0.420, 0.220],
            [0.460, 0.340, 0.250],
            [0.520, 0.470, 0.340],
        ],
        tip: [0.580, 0.510, 0.310],
        skin: Skin::Joints,
        traits: Skin::Joints.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        glow: Glow::Points,
        ..DEEP
    },
    // ======== Worms in tubes.
    Dweller {
        name: "giant tube worms",
        after: "Riftia pachyptila",
        homes: &[(Vents, 1.6)],
        depth: [1000.0, 1500.0, 3200.0, 4200.0],
        size: Size::Middle,
        tallest: 1.9,
        form: Form::Plumes,
        many: 12,
        wide: 0.36,
        thick: 0.020,
        colours: [
            [0.600, 0.590, 0.550],
            [0.560, 0.540, 0.480],
            [0.620, 0.600, 0.570],
        ],
        tip: [0.560, 0.020, 0.024],
        way: Way::Vent,
        skin: Skin::Rings,
        traits: Skin::Rings.usual(),
        frill: Skin::Gills,
        frill_traits: Skin::Gills.usual(),
        ..BASE
    },
    Dweller {
        name: "seep tube worms",
        after: "Lamellibrachia luymesi",
        homes: &[(ColdSeep, 1.4)],
        depth: [250.0, 450.0, 1800.0, 2400.0],
        size: Size::Middle,
        tallest: 1.5,
        form: Form::Plumes,
        many: 18,
        wide: 0.60,
        thick: 0.009,
        colours: [
            [0.400, 0.340, 0.240],
            [0.360, 0.300, 0.210],
            [0.440, 0.390, 0.290],
        ],
        tip: [0.480, 0.040, 0.040],
        way: Way::Vent,
        skin: Skin::Rings,
        traits: Skin::Rings.usual(),
        frill: Skin::Gills,
        frill_traits: Skin::Gills.usual(),
        ..BASE
    },
    Dweller {
        name: "peacock worm",
        after: "Sabella pavonina",
        homes: &[
            (SeaFloor, 0.05),
            (Maerl, 0.3),
            (ShellBed, 0.3),
            (PolarGarden, 0.4),
        ],
        warmth: [-2.0, -1.5, 18.0, 22.0],
        depth: [2.0, 5.0, 60.0, 250.0],
        size: Size::Small,
        tallest: 0.25,
        form: Form::Plumes,
        many: 4,
        wide: 0.45,
        thick: 0.024,
        colours: [
            [0.160, 0.130, 0.095],
            [0.140, 0.115, 0.085],
            [0.180, 0.150, 0.110],
        ],
        tip: [0.430, 0.180, 0.140],
        skin: Skin::Rings,
        traits: Skin::Rings.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
    // ======== What swims: jellyfish and their kin, and one with a shell.
    Dweller {
        name: "moon jelly",
        after: "Aurelia aurita",
        homes: &[(SeaFloor, 1.00)],
        warmth: [3.0, 6.0, 24.0, 29.0],
        food: [0.2, 0.3, 999.0, 1000.0],
        depth: [0.8, 2.0, 40.0, 120.0],
        form: Form::Jelly,
        colours: [
            [0.340, 0.380, 0.440],
            [0.400, 0.380, 0.440],
            [0.300, 0.380, 0.420],
        ],
        tip: [0.520, 0.420, 0.520],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Gills,
        frill_traits: Skin::Gills.usual(),
        glow: Glow::None,
        way: Way::Strain,
        medusa: Some(Medusa {
            across: 0.3,
            fine: 0.34,
            flare: 0.15,
            lobes: 8,
            cut: 0.05,
            tentacles: 48,
            long: 0.35,
            arm_long: 0.6,
            arm_wide: 0.2,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "lion's mane jelly",
        after: "Cyanea capillata",
        homes: &[(SeaFloor, 0.35)],
        warmth: [-2.0, -1.0, 12.0, 16.0],
        depth: [1.5, 4.0, 50.0, 100.0],
        form: Form::Jelly,
        colours: [
            [0.500, 0.220, 0.080],
            [0.480, 0.140, 0.070],
            [0.520, 0.320, 0.120],
        ],
        tip: [0.500, 0.100, 0.050],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Gills,
        frill_traits: Skin::Gills.usual(),
        glow: Glow::None,
        way: Way::Hunt,
        medusa: Some(Medusa {
            across: 0.8,
            fine: 0.28,
            flare: 0.35,
            lobes: 16,
            cut: 0.14,
            tentacles: 64,
            seat: Seat::Bunches,
            long: 7.0,
            arm_long: 1.6,
            arm_wide: 0.42,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "compass jelly",
        after: "Chrysaora hysoscella",
        homes: &[(SeaFloor, 0.60)],
        warmth: [6.0, 9.0, 20.0, 24.0],
        depth: [1.0, 2.5, 30.0, 60.0],
        form: Form::Jelly,
        colours: [
            [0.520, 0.400, 0.220],
            [0.500, 0.340, 0.180],
            [0.540, 0.460, 0.320],
        ],
        tip: [0.340, 0.130, 0.050],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Gills,
        frill_traits: Skin::Gills.usual(),
        glow: Glow::None,
        way: Way::Hunt,
        medusa: Some(Medusa {
            across: 0.22,
            fine: 0.5,
            flare: 0.1,
            lobes: 32,
            cut: 0.05,
            tentacles: 24,
            long: 3.0,
            arm_long: 4.5,
            arm_wide: 0.3,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "barrel jelly",
        after: "Rhizostoma pulmo",
        homes: &[(SeaFloor, 0.50)],
        warmth: [7.0, 10.0, 24.0, 28.0],
        food: [0.2, 0.4, 999.0, 1000.0],
        depth: [1.0, 2.5, 25.0, 50.0],
        form: Form::Jelly,
        colours: [
            [0.420, 0.440, 0.500],
            [0.460, 0.460, 0.480],
            [0.380, 0.420, 0.520],
        ],
        tip: [0.200, 0.140, 0.460],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Bubbles,
        frill_traits: Skin::Bubbles.usual(),
        glow: Glow::None,
        way: Way::Strain,
        medusa: Some(Medusa {
            across: 0.55,
            fine: 0.58,
            flare: 0.0,
            lobes: 16,
            cut: 0.04,
            tentacles: 0,
            arms: 8,
            arm_long: 0.85,
            arm_wide: 0.26,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "sea wasp",
        after: "Chironex fleckeri",
        homes: &[(SeaFloor, 0.30)],
        warmth: [23.0, 25.0, 999.0, 1000.0],
        depth: [0.6, 1.5, 12.0, 25.0],
        form: Form::Jelly,
        colours: [
            [0.360, 0.440, 0.500],
            [0.380, 0.460, 0.500],
            [0.340, 0.420, 0.480],
        ],
        tip: [0.420, 0.380, 0.560],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        glow: Glow::None,
        way: Way::Hunt,
        medusa: Some(Medusa {
            plan: Plan::Box,
            across: 0.25,
            fine: 0.95,
            flare: 0.0,
            lobes: 4,
            cut: 0.03,
            tentacles: 28,
            arms: 0,
            long: 8.0,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "crystal jelly",
        after: "Aequorea victoria",
        homes: &[(SeaFloor, 0.60)],
        warmth: [3.0, 6.0, 18.0, 22.0],
        depth: [2.0, 6.0, 120.0, 250.0],
        form: Form::Jelly,
        colours: [
            [0.360, 0.440, 0.500],
            [0.380, 0.460, 0.520],
            [0.340, 0.420, 0.480],
        ],
        tip: [0.100, 0.620, 0.420],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        glow: Glow::Points,
        way: Way::Hunt,
        medusa: Some(Medusa {
            across: 0.12,
            fine: 0.4,
            flare: 0.05,
            lobes: 4,
            cut: 0.01,
            tentacles: 60,
            arms: 0,
            long: 1.1,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "helmet jelly",
        after: "Periphylla periphylla",
        homes: &[(SeaFloor, 0.80)],
        depth: [180.0, 380.0, 2500.0, 6000.0],
        form: Form::Jelly,
        colours: [
            [0.360, 0.040, 0.050],
            [0.300, 0.030, 0.040],
            [0.400, 0.060, 0.070],
        ],
        tip: [0.300, 0.600, 0.950],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        glow: Glow::Wave,
        way: Way::Hunt,
        medusa: Some(Medusa {
            across: 0.22,
            fine: 0.85,
            flare: 0.1,
            crown: 0.55,
            lobes: 16,
            cut: 0.12,
            tentacles: 12,
            arms: 0,
            long: 1.9,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "alarm jelly",
        after: "Atolla wyvillei",
        homes: &[(SeaFloor, 1.00)],
        depth: [400.0, 700.0, 4500.0, 6500.0],
        form: Form::Jelly,
        colours: [
            [0.420, 0.050, 0.040],
            [0.360, 0.040, 0.050],
            [0.460, 0.080, 0.060],
        ],
        tip: [0.120, 0.420, 0.950],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        glow: Glow::Ring,
        way: Way::Hunt,
        medusa: Some(Medusa {
            across: 0.14,
            fine: 0.36,
            flare: 0.55,
            crown: 0.2,
            lobes: 16,
            cut: 0.18,
            tentacles: 20,
            arms: 0,
            long: 1.6,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "fried-egg jelly",
        after: "Cotylorhiza tuberculata",
        homes: &[(SeaFloor, 0.40)],
        warmth: [15.0, 18.0, 28.0, 31.0],
        depth: [0.8, 2.0, 25.0, 50.0],
        form: Form::Jelly,
        colours: [
            [0.560, 0.460, 0.240],
            [0.540, 0.420, 0.200],
            [0.580, 0.500, 0.320],
        ],
        tip: [0.400, 0.240, 0.460],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Bubbles,
        frill_traits: Skin::Bubbles.usual(),
        glow: Glow::None,
        way: Way::Garden,
        medusa: Some(Medusa {
            across: 0.3,
            fine: 0.32,
            flare: 0.45,
            crown: 0.6,
            lobes: 16,
            cut: 0.06,
            tentacles: 0,
            arms: 8,
            arm_long: 0.45,
            arm_wide: 0.3,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "flower hat jelly",
        after: "Olindias formosus",
        homes: &[(SeaFloor, 0.30)],
        warmth: [13.0, 16.0, 25.0, 28.0],
        depth: [1.0, 2.0, 20.0, 35.0],
        form: Form::Jelly,
        colours: [
            [0.400, 0.340, 0.400],
            [0.440, 0.360, 0.360],
            [0.380, 0.340, 0.440],
        ],
        tip: [0.140, 0.660, 0.440],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        glow: Glow::Steady,
        way: Way::Hunt,
        medusa: Some(Medusa {
            across: 0.13,
            fine: 0.45,
            flare: 0.2,
            lobes: 8,
            cut: 0.03,
            tentacles: 64,
            seat: Seat::Bunches,
            arms: 0,
            long: 0.7,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "phantom jelly",
        after: "Stygiomedusa gigantea",
        homes: &[(SeaFloor, 0.12)],
        depth: [500.0, 900.0, 5000.0, 7000.0],
        form: Form::Jelly,
        colours: [
            [0.170, 0.035, 0.045],
            [0.130, 0.030, 0.050],
            [0.200, 0.040, 0.040],
        ],
        tip: [0.100, 0.020, 0.030],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Blade,
        frill_traits: Skin::Blade.usual(),
        glow: Glow::None,
        way: Way::Hunt,
        medusa: Some(Medusa {
            across: 1.1,
            fine: 0.4,
            flare: 0.05,
            lobes: 16,
            cut: 0.03,
            tentacles: 0,
            arms: 4,
            arm_long: 8.5,
            arm_wide: 0.42,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "bag jelly",
        after: "Deepstaria enigmatica",
        homes: &[(SeaFloor, 0.18)],
        depth: [400.0, 700.0, 1700.0, 2600.0],
        form: Form::Jelly,
        colours: [
            [0.300, 0.200, 0.260],
            [0.260, 0.180, 0.260],
            [0.340, 0.240, 0.280],
        ],
        tip: [0.440, 0.220, 0.220],
        skin: Skin::Net,
        traits: Skin::Net.usual(),
        frill: Skin::Gills,
        frill_traits: Skin::Gills.usual(),
        glow: Glow::None,
        way: Way::Hunt,
        medusa: Some(Medusa {
            plan: Plan::Bag,
            across: 0.75,
            fine: 1.2,
            flare: 0.0,
            lobes: 4,
            cut: 0.02,
            tentacles: 0,
            arms: 4,
            arm_long: 0.25,
            arm_wide: 0.1,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "big red",
        after: "Tiburonia granrojo",
        homes: &[(SeaFloor, 0.15)],
        depth: [550.0, 750.0, 1500.0, 2300.0],
        form: Form::Jelly,
        colours: [
            [0.380, 0.030, 0.030],
            [0.320, 0.025, 0.030],
            [0.420, 0.040, 0.040],
        ],
        tip: [0.300, 0.020, 0.030],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        glow: Glow::None,
        way: Way::Hunt,
        medusa: Some(Medusa {
            across: 0.75,
            fine: 0.52,
            flare: 0.05,
            lobes: 4,
            cut: 0.02,
            tentacles: 0,
            arms: 8,
            arm_long: 0.65,
            arm_wide: 0.22,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "man o' war",
        after: "Physalia physalis",
        homes: &[(SeaFloor, 0.50)],
        warmth: [17.0, 20.0, 999.0, 1000.0],
        depth: [0.1, 0.2, 9.0, 10.0],
        form: Form::Jelly,
        colours: [
            [0.340, 0.380, 0.580],
            [0.420, 0.360, 0.560],
            [0.300, 0.420, 0.560],
        ],
        tip: [0.420, 0.120, 0.440],
        skin: Skin::Bubbles,
        traits: Skin::Bubbles.usual(),
        frill: Skin::Bubbles,
        frill_traits: Skin::Bubbles.usual(),
        glow: Glow::None,
        way: Way::Hunt,
        medusa: Some(Medusa {
            plan: Plan::Float,
            across: 0.28,
            fine: 0.55,
            tentacles: 14,
            arms: 4,
            long: 34.0,
            arm_long: 1.1,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "by-the-wind sailor",
        after: "Velella velella",
        homes: &[(SeaFloor, 0.80)],
        warmth: [12.0, 15.0, 999.0, 1000.0],
        depth: [0.1, 0.2, 9.0, 10.0],
        form: Form::Jelly,
        colours: [
            [0.160, 0.260, 0.580],
            [0.200, 0.300, 0.600],
            [0.140, 0.220, 0.540],
        ],
        tip: [0.080, 0.120, 0.480],
        skin: Skin::Plates,
        traits: Skin::Plates.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        glow: Glow::None,
        way: Way::Hunt,
        medusa: Some(Medusa {
            plan: Plan::Sailor,
            across: 0.07,
            fine: 0.6,
            tentacles: 16,
            arms: 4,
            long: 0.5,
            arm_long: 0.35,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "giant siphonophore",
        after: "Praya dubia",
        homes: &[(SeaFloor, 0.08)],
        depth: [200.0, 350.0, 900.0, 1300.0],
        form: Form::Jelly,
        colours: [
            [0.380, 0.440, 0.520],
            [0.360, 0.420, 0.540],
            [0.400, 0.440, 0.480],
        ],
        tip: [0.100, 0.420, 0.920],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Bell,
        frill_traits: Skin::Bell.usual(),
        glow: Glow::Wave,
        way: Way::Hunt,
        medusa: Some(Medusa {
            plan: Plan::Chain,
            across: 0.5,
            long: 64.0,
            members: 26,
            winds: 0.15,
            tentacles: 0,
            arms: 0,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "fire-string",
        after: "Marrus orthocanna",
        homes: &[(SeaFloor, 0.40)],
        depth: [200.0, 400.0, 1800.0, 2300.0],
        form: Form::Jelly,
        colours: [
            [0.440, 0.400, 0.400],
            [0.460, 0.380, 0.340],
            [0.420, 0.400, 0.440],
        ],
        tip: [0.800, 0.200, 0.030],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Bell,
        frill_traits: Skin::Bell.usual(),
        glow: Glow::Points,
        way: Way::Hunt,
        medusa: Some(Medusa {
            plan: Plan::Chain,
            across: 0.09,
            long: 24.0,
            members: 22,
            winds: 0.5,
            tentacles: 0,
            arms: 0,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "sea walnut",
        after: "Mnemiopsis / Bolinopsis",
        homes: &[(SeaFloor, 0.80)],
        warmth: [1.0, 4.0, 27.0, 30.0],
        depth: [0.8, 2.0, 300.0, 900.0],
        form: Form::Jelly,
        colours: [
            [0.380, 0.440, 0.480],
            [0.400, 0.460, 0.500],
            [0.360, 0.420, 0.480],
        ],
        tip: [0.300, 0.620, 0.560],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        glow: Glow::Wave,
        way: Way::Hunt,
        medusa: Some(Medusa {
            plan: Plan::Comb,
            across: 0.07,
            fine: 1.45,
            tentacles: 0,
            arms: 0,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "bloody-belly comb jelly",
        after: "Lampocteis cruentiventer",
        homes: &[(SeaFloor, 0.60)],
        depth: [250.0, 400.0, 1500.0, 2500.0],
        form: Form::Jelly,
        colours: [
            [0.420, 0.020, 0.050],
            [0.360, 0.020, 0.060],
            [0.300, 0.020, 0.100],
        ],
        tip: [0.300, 0.600, 0.900],
        skin: Skin::Bell,
        traits: Skin::Bell.usual(),
        frill: Skin::Plain,
        frill_traits: Skin::Plain.usual(),
        glow: Glow::Wave,
        way: Way::Hunt,
        medusa: Some(Medusa {
            plan: Plan::Comb,
            across: 0.1,
            fine: 1.6,
            tentacles: 0,
            arms: 0,
            ..MEDUSA
        }),
        ..SWIMMER
    },
    Dweller {
        name: "nautilus",
        after: "Nautilus pompilius",
        homes: &[(SeaFloor, 0.50)],
        warmth: [8.0, 10.0, 25.0, 28.0],
        depth: [60.0, 110.0, 480.0, 700.0],
        size: Size::Swims,
        tallest: 0.22,
        form: Form::Nautilus,
        many: 22,
        wide: 3.1,
        thick: 0.42,
        colours: [
            [0.620, 0.570, 0.480],
            [0.640, 0.600, 0.520],
            [0.600, 0.540, 0.440],
        ],
        tip: [0.360, 0.110, 0.045],
        skin: Skin::Shell,
        traits: Traits {
            count: 0,
            ..Skin::Shell.usual()
        },
        frill: Skin::Warts,
        frill_traits: Skin::Warts.usual(),
        way: Way::Hunt,
        ..SWIMMER
    },
    // ======== Not of this Earth: the glow garden's own.
    Dweller {
        name: "lantern whip",
        after: "none; the light of Pennatula on the stalk of Umbellula",
        homes: &[(GlowGarden, 1.2)],
        depth: [4.0, 9.0, 300.0, 520.0],
        size: Size::Large,
        tallest: 3.4,
        form: Form::Palm,
        many: 8,
        wide: 0.10,
        thick: 0.006,
        colours: [
            [0.090, 0.060, 0.130],
            [0.060, 0.070, 0.120],
            [0.110, 0.050, 0.110],
        ],
        tip: [0.080, 0.720, 0.600],
        glow: Glow::Steady,
        skin: Skin::Thorns,
        traits: Skin::Thorns.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
    Dweller {
        name: "ember cups",
        after: "none; Tubastraea, lit from within",
        homes: &[(GlowGarden, 1.0)],
        depth: [4.0, 9.0, 300.0, 520.0],
        size: Size::Small,
        tallest: 0.24,
        form: Form::Plumes,
        many: 6,
        wide: 0.70,
        thick: 0.09,
        colours: [
            [0.070, 0.050, 0.080],
            [0.060, 0.060, 0.090],
            [0.080, 0.050, 0.060],
        ],
        tip: [0.860, 0.330, 0.060],
        glow: Glow::Steady,
        way: Way::Hunt,
        skin: Skin::Honeycomb,
        traits: Skin::Honeycomb.usual(),
        frill: Skin::Barbs,
        frill_traits: Skin::Barbs.usual(),
        ..BASE
    },
];

/// Every kind there is: the table, and after it the exotic jellies.
pub fn kinds() -> &'static [Dweller] {
    static ALL: std::sync::LazyLock<Vec<Dweller>> = std::sync::LazyLock::new(|| {
        let mut all: Vec<Dweller> = DWELLERS.to_vec();
        all.iter_mut()
            .filter(|d| d.medusa.is_some())
            .for_each(|d| d.tallest = d.medusa.map_or(1.0, |m| m.tall()));
        all.extend_from_slice(super::medusa::exotics());
        all
    });
    &ALL
}

pub(crate) fn share(span: Span, x: f32) -> f32 {
    let step = |a: f32, b: f32| crate::ground::smoothstep(a, b, x);
    step(span[0], span[1]) * (1.0 - step(span[2], span[3]))
}

impl Dweller {
    /// How well it stands a place, from 0 to 1, whatever the ground there.
    pub fn suits(&self, warmth: f32, food: f32, depth: f32) -> f32 {
        share(self.warmth, warmth) * share(self.food, food) * share(self.depth, depth)
    }

    /// How common it is on a cover of the sea floor.
    pub fn on(&self, cover: Cover) -> f32 {
        self.homes
            .iter()
            .find(|h| h.0 == cover)
            .map_or(0.0, |h| h.1)
    }

    /// How it gives light in a world. Most kinds that can are known; of the
    /// others some have found it there. Light has been invented again and
    /// again: in open water three of four animals have it, on the deep
    /// floor one in three, along coasts one in forty.
    pub fn glow_in(&self, world: u64, row: usize) -> Glow {
        if self.glow != Glow::None || !self.is_animal() {
            return self.glow;
        }
        let deep = ((self.depth[2].max(1.0).log10() - 1.9) / 1.0).clamp(0.0, 1.0);
        let chance = if self.size == Size::Swims {
            0.25 + 0.50 * deep
        } else {
            0.025 + 0.30 * deep
        };
        let lot = crate::seed::mix(world ^ crate::seed::mix(0x676c_6f77 + row as u64));
        if (lot >> 40) as f32 / (1u64 << 24) as f32 > chance {
            return Glow::None;
        }
        [Glow::Wave, Glow::Points, Glow::Wave, Glow::Ring][(lot % 4) as usize]
    }

    pub fn is_animal(&self) -> bool {
        self.way != Way::Light
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sea::{BEDS, daylight};

    #[test]
    fn there_are_kinds_enough_and_all_are_told_apart() {
        println!(
            "{} kinds, {} of them animals",
            DWELLERS.len(),
            DWELLERS.iter().filter(|d| d.is_animal()).count()
        );
        assert!(DWELLERS.len() >= 50);
        for (i, d) in DWELLERS.iter().enumerate() {
            assert!(!d.after.is_empty() && !d.homes.is_empty(), "{}", d.name);
            for s in [d.warmth, d.food, d.depth] {
                assert!(s[0] < s[1] && s[1] <= s[2] && s[2] < s[3], "{}", d.name);
            }
            assert!(DWELLERS[..i].iter().all(|o| o.name != d.name));
        }
    }

    #[test]
    fn every_bed_has_dwellers_and_nothing_green_lives_in_the_dark() {
        for l in BEDS {
            let cover = l.cover.expect("a name");
            let n = DWELLERS.iter().filter(|d| d.on(cover) > 0.0).count();
            println!("{}: {n} kinds", l.name);
            assert!(n >= 3, "{}", l.name);
        }
        for d in DWELLERS {
            if matches!(d.way, Way::Light | Way::Garden) {
                assert!(daylight(d.depth[2], 0.1) > 0.01, "{}", d.name);
                assert!(d.depth[3] <= 85.0, "{}", d.name);
            }
        }
    }
}
