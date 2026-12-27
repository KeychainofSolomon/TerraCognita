//! The seventeen that were made by hand. Of each: the rule that it takes from
//! what people of science think of life elsewhere, the animals of the Earth
//! that show it can be done, and what the cave made of it. Read up in
//! `docs/research/cave-life.md`.

use super::{
    CUTS, Coat, Country, Foot, Genes, Glow, Goes, Head, Limb, Mouth, Quirk, Rare, SORTS, Sense,
    Skin, Sort, Trunk, Way,
};
use crate::beast::fish::ink;
use crate::gravity::Pull;
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kin {
    Lathlimb,
    Hollowmere,
    Oarwraith,
    Vesperhang,
    Quintpit,
    Tallowback,
    Weftwarden,
    Brimplume,
    Trivet,
    Kilnback,
    Hoarhusk,
    Skylurk,
    Knellwing,
    Concord,
    Lintelback,
    Gloamhart,
    Hushwing,
}

const NO: Vec3 = Vec3::ZERO;

const LIMB: Limb = Limb {
    sort: Sort::Walk,
    many: 3,
    from: 0.2,
    to: 0.6,
    high: -0.1,
    long: 0.8,
    parts: [0.10, 0.38, 0.38, 0.14],
    thick: [0.030, 0.010],
    wide: 0.62,
    fan: [0.55, -0.55],
    foot: Foot::Claw,
    thorns: 0.0,
    root: NO,
    tip: NO,
};

const PLAIN: Genes = Genes {
    long: 0.5,
    trunk: Trunk {
        cuts: [[0.08, 0.08, 0.10, 0.0]; CUTS],
        round: false,
        rings: 0.0,
        deep: 0.0,
        plates: 0.0,
    },
    limbs: [None; SORTS],
    head: Head {
        mouth: Mouth::Under,
        gape: 0.05,
        eyes: 0,
        eye: 0.012,
        sees: 0.0,
        iris: NO,
        pits: 0,
        ears: 0.0,
    },
    coat: Coat {
        skin: Skin::Wet,
        back: NO,
        flank: NO,
        belly: NO,
        head: NO,
        bands: 0.0,
        banded: 0.0,
        band: NO,
        strewn: 0.0,
        spot: 0.01,
        spots: NO,
        glass: 0.0,
        gut: NO,
        fur: 0.0,
    },
    rare: Rare {
        shell: 0.0,
        sail: 0.0,
        horns: 0.0,
        stone: 0.0,
        swarm: 0,
        mote: 0.0,
        holds: 0.0,
        spines: 0.0,
        shards: 0.0,
        vents: 0.0,
        drips: 0.0,
        fin: 0.0,
    },
    glow: None,
    way: Way {
        goes: Goes::Floor,
        sense: Sense::Touch,
        quirk: Quirk::Taps,
        cruise: 0.2,
        burst: 1.0,
        stands: 0.25,
        shy: 0.5,
        hunts: 0.0,
        together: 1,
        stride: 0.30,
        stiff: 0.7,
    },
    homes: [None; 3],
};

fn limbs(of: &[Limb]) -> [Option<Limb>; SORTS] {
    std::array::from_fn(|k| of.get(k).copied())
}

impl Kin {
    /// Whether it makes its own heat: only then its breath is warmer than
    /// the air, and can be seen.
    pub fn is_warm(self) -> bool {
        matches!(self, Kin::Kilnback | Kin::Knellwing | Kin::Gloamhart)
    }

    pub const ALL: [Kin; 17] = [
        Kin::Lathlimb,
        Kin::Hollowmere,
        Kin::Oarwraith,
        Kin::Vesperhang,
        Kin::Quintpit,
        Kin::Tallowback,
        Kin::Weftwarden,
        Kin::Brimplume,
        Kin::Trivet,
        Kin::Kilnback,
        Kin::Hoarhusk,
        Kin::Skylurk,
        Kin::Knellwing,
        Kin::Concord,
        Kin::Lintelback,
        Kin::Gloamhart,
        Kin::Hushwing,
    ];

    pub fn genes(self) -> Genes {
        let it = match self {
            Kin::Lathlimb => lathlimb(),
            Kin::Hollowmere => hollowmere(),
            Kin::Oarwraith => oarwraith(),
            Kin::Vesperhang => vesperhang(),
            Kin::Quintpit => quintpit(),
            Kin::Tallowback => tallowback(),
            Kin::Weftwarden => weftwarden(),
            Kin::Brimplume => brimplume(),
            Kin::Trivet => trivet(),
            Kin::Kilnback => kilnback(),
            Kin::Hoarhusk => hoarhusk(),
            Kin::Skylurk => skylurk(),
            Kin::Knellwing => knellwing(),
            Kin::Concord => concord(),
            Kin::Lintelback => lintelback(),
            Kin::Gloamhart => gloamhart(),
            Kin::Hushwing => hushwing(),
        };
        // Its legs are as thick as it is heavy.
        it.braced(Pull::EARTH)
    }
}

/// Feelers for eyes. A whip spider, and the reach of a harvestman: six legs
/// bear it, and the first pair has become two whips of three times its
/// length.
fn lathlimb() -> Genes {
    let (dark, pale) = (ink(78, 62, 50), ink(168, 142, 104));
    Genes {
        long: 0.34,
        trunk: Trunk {
            cuts: [
                [0.036, 0.036, 0.108, 0.000],
                [0.065, 0.050, 0.187, 0.010],
                [0.079, 0.058, 0.216, 0.020],
                [0.058, 0.043, 0.144, 0.020],
                [0.079, 0.050, 0.158, 0.020],
                [0.094, 0.058, 0.180, 0.020],
                [0.086, 0.058, 0.166, 0.010],
                [0.058, 0.043, 0.115, 0.000],
                [0.022, 0.022, 0.043, 0.000],
            ],
            rings: 9.0,
            deep: 0.10,
            plates: 0.05,
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                from: 0.18,
                to: 0.36,
                high: 0.05,
                long: 2.05,
                parts: [0.06, 0.40, 0.42, 0.12],
                thick: [0.042, 0.012],
                wide: 0.62,
                fan: [0.42, -0.60],
                thorns: 0.05,
                root: dark * 1.1,
                tip: pale * 0.8,
                ..LIMB
            },
            Limb {
                sort: Sort::Whip,
                many: 1,
                from: 0.10,
                to: 0.10,
                long: 3.0,
                thick: [0.022, 0.005],
                fan: [0.50, 0.50],
                foot: Foot::None,
                root: dark,
                tip: pale,
                ..LIMB
            },
            Limb {
                sort: Sort::Grasp,
                many: 1,
                from: 0.05,
                to: 0.05,
                high: 0.0,
                long: 1.05,
                thick: [0.060, 0.022],
                fan: [0.75, 0.75],
                foot: Foot::Claw,
                thorns: 0.10,
                root: ink(112, 60, 38),
                tip: dark,
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Fangs,
            gape: 0.08,
            eyes: 3,
            eye: 0.016,
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Shell,
            back: dark,
            flank: ink(110, 88, 66),
            belly: pale,
            head: ink(94, 66, 48),
            ..PLAIN.coat
        },
        rare: Rare {
            shards: 0.055,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Rock,
            sense: Sense::Touch,
            quirk: Quirk::Taps,
            cruise: 0.14,
            burst: 1.5,
            stands: 0.34,
            shy: 0.3,
            hunts: 0.8,
            together: 3,
            ..PLAIN.way
        },
        homes: [
            Some(Country::Dripstone),
            Some(Country::Bare),
            Some(Country::Ruins),
        ],
        ..PLAIN
    }
}

/// Never grown up. The olm keeps its gills for life, feels the current of a
/// muscle, and can go for years without a meal.
fn hollowmere() -> Genes {
    let (rose, white) = (ink(228, 176, 160), ink(240, 214, 200));
    Genes {
        long: 1.10,
        trunk: Trunk {
            cuts: [
                [0.020, 0.016, 0.034, 0.0],
                [0.036, 0.030, 0.050, 0.0],
                [0.034, 0.036, 0.036, 0.0],
                [0.034, 0.038, 0.036, 0.0],
                [0.036, 0.038, 0.037, 0.0],
                [0.033, 0.034, 0.032, 0.0],
                [0.028, 0.026, 0.020, 0.0],
                [0.021, 0.019, 0.012, 0.0],
                [0.007, 0.007, 0.004, 0.0],
            ],
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                sort: Sort::Walk,
                many: 1,
                from: 0.235,
                to: 0.235,
                high: -0.35,
                long: 0.185,
                parts: [0.10, 0.34, 0.32, 0.24],
                thick: [0.0165, 0.0075],
                wide: 0.66,
                fan: [0.35, 0.35],
                foot: Foot::Web,
                root: rose,
                tip: white,
                ..LIMB
            },
            Limb {
                sort: Sort::Walk,
                many: 1,
                from: 0.555,
                to: 0.555,
                high: -0.35,
                long: 0.210,
                parts: [0.10, 0.34, 0.30, 0.26],
                thick: [0.0210, 0.0080],
                wide: 0.64,
                fan: [-0.35, -0.35],
                foot: Foot::Web,
                root: rose,
                tip: white,
                ..LIMB
            },
            Limb {
                sort: Sort::Gill,
                many: 3,
                from: 0.150,
                to: 0.185,
                high: 0.30,
                long: 0.115,
                thick: [0.030, 0.010],
                fan: [0.1, -0.7],
                foot: Foot::None,
                root: ink(176, 40, 44),
                tip: ink(222, 74, 66),
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Jaws,
            gape: 0.035,
            eyes: 2,
            eye: 0.006,
            pits: 3,
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Wet,
            back: rose,
            flank: white,
            belly: ink(246, 226, 214),
            head: ink(232, 186, 172),
            glass: 0.55,
            gut: ink(150, 70, 74),
            ..PLAIN.coat
        },
        rare: Rare {
            fin: 0.066,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Water,
            sense: Sense::Current,
            quirk: Quirk::Fasts,
            cruise: 0.10,
            burst: 1.4,
            stands: 0.062,
            shy: 0.5,
            hunts: 0.6,
            together: 3,
            stiff: 0.04,
            ..PLAIN.way
        },
        homes: [Some(Country::LakeShore), Some(Country::FloodZone), None],
        ..PLAIN
    }
}

/// The same part many times over: the cheapest way to grow large. A
/// remipede rows on its back with all its oars, and has venom.
fn oarwraith() -> Genes {
    let (glass, edge) = (ink(196, 206, 200), ink(236, 240, 226));
    Genes {
        long: 0.85,
        trunk: Trunk {
            cuts: [
                [0.030, 0.026, 0.046, 0.0],
                [0.032, 0.030, 0.050, 0.0],
                [0.030, 0.030, 0.044, 0.0],
                [0.030, 0.030, 0.044, 0.0],
                [0.028, 0.028, 0.042, 0.0],
                [0.026, 0.026, 0.038, 0.0],
                [0.022, 0.022, 0.032, 0.0],
                [0.017, 0.017, 0.024, 0.0],
                [0.008, 0.008, 0.010, 0.0],
            ],
            rings: 18.0,
            deep: 0.16,
            plates: 0.10,
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                sort: Sort::Oar,
                many: 16,
                from: 0.14,
                to: 0.93,
                high: -0.25,
                long: 0.15,
                thick: [0.017, 0.006],
                fan: [0.1, -0.55],
                foot: Foot::None,
                root: glass,
                tip: edge,
                ..LIMB
            },
            Limb {
                sort: Sort::Whip,
                many: 2,
                from: 0.02,
                to: 0.04,
                high: 0.15,
                long: 0.42,
                thick: [0.009, 0.002],
                fan: [0.85, 0.40],
                foot: Foot::None,
                root: glass,
                tip: edge,
                ..LIMB
            },
            Limb {
                sort: Sort::Whip,
                many: 1,
                from: 0.98,
                to: 0.98,
                high: 0.0,
                long: 0.16,
                thick: [0.007, 0.002],
                fan: [-1.0, -1.0],
                foot: Foot::None,
                root: glass,
                tip: edge,
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Fangs,
            gape: 0.045,
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Shell,
            back: glass,
            flank: ink(180, 194, 190),
            belly: edge,
            head: ink(214, 204, 176),
            glass: 0.85,
            gut: ink(96, 66, 40),
            ..PLAIN.coat
        },
        rare: Rare {
            shards: 0.022,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Water,
            sense: Sense::Scent,
            quirk: Quirk::Upturned,
            cruise: 0.16,
            burst: 1.1,
            stands: 0.12,
            shy: 0.2,
            hunts: 0.9,
            together: 2,
            stiff: 0.15,
            ..PLAIN.way
        },
        homes: [Some(Country::LakeShore), Some(Country::FloodZone), None],
        ..PLAIN
    }
}

/// Light where there is no sun is always a hook. The glowworms of New
/// Zealand hang beaded threads from the roof, and there are hundreds.
fn vesperhang() -> Genes {
    let (skin, clear) = (ink(92, 104, 92), ink(150, 190, 180));
    Genes {
        long: 0.34,
        trunk: Trunk {
            cuts: [
                [0.030, 0.030, 0.034, 0.0],
                [0.050, 0.046, 0.054, 0.0],
                [0.050, 0.050, 0.056, 0.0],
                [0.052, 0.050, 0.058, 0.0],
                [0.050, 0.050, 0.058, 0.0],
                [0.050, 0.050, 0.056, 0.0],
                [0.050, 0.048, 0.054, 0.0],
                [0.056, 0.054, 0.060, 0.0],
                [0.044, 0.044, 0.048, 0.0],
            ],
            rings: 10.0,
            deep: 0.16,
            plates: 0.0,
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                sort: Sort::Thread,
                many: 14,
                from: 0.08,
                to: 0.95,
                high: 1.0,
                long: 4.2,
                thick: [0.0045, 0.0045],
                foot: Foot::None,
                root: clear,
                tip: ink(220, 250, 245),
                ..LIMB
            },
            Limb {
                sort: Sort::Stub,
                many: 4,
                from: 0.20,
                to: 0.80,
                high: -0.5,
                long: 0.10,
                thick: [0.018, 0.010],
                foot: Foot::Pad,
                root: skin,
                tip: skin * 0.8,
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Fangs,
            gape: 0.035,
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Wet,
            back: skin,
            flank: ink(120, 134, 116),
            belly: ink(150, 160, 140),
            head: ink(96, 62, 40),
            glass: 0.8,
            gut: ink(60, 50, 34),
            strewn: 0.0,
            spot: 0.045,
            spots: ink(200, 255, 250),
            ..PLAIN.coat
        },
        glow: Some(Glow {
            ink: Vec3::new(0.10, 0.78, 1.0),
            bulbs: 1.0,
            spots: 1.0,
            edges: 1.0,
            beat: 0.12,
        }),
        way: Way {
            goes: Goes::Roof,
            sense: Sense::Tremor,
            quirk: Quirk::Angles,
            cruise: 0.02,
            burst: 0.08,
            stands: 0.09,
            shy: 0.1,
            hunts: 0.5,
            together: 16,
            stiff: 0.2,
            ..PLAIN.way
        },
        homes: [
            Some(Country::LakeShore),
            Some(Country::FungusWood),
            Some(Country::FloodZone),
        ],
        ..PLAIN
    }
}

/// What the first seas tried and gave up. Opabinia had five eyes and a trunk
/// with a claw, Hallucigenia walked on soft legs. Here it lived on, and of
/// its eyes only five warm pits are left.
fn quintpit() -> Genes {
    let (plum, ash) = (ink(120, 84, 104), ink(186, 160, 158));
    Genes {
        long: 0.72,
        trunk: Trunk {
            cuts: [
                [0.036, 0.036, 0.040, 0.0],
                [0.074, 0.066, 0.078, 0.01],
                [0.068, 0.070, 0.072, 0.02],
                [0.078, 0.074, 0.080, 0.03],
                [0.080, 0.074, 0.082, 0.03],
                [0.074, 0.070, 0.076, 0.02],
                [0.062, 0.060, 0.062, 0.01],
                [0.042, 0.042, 0.042, 0.0],
                [0.014, 0.014, 0.014, 0.0],
            ],
            rings: 13.0,
            deep: 0.17,
            plates: 0.03,
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                sort: Sort::Stub,
                many: 9,
                from: 0.16,
                to: 0.90,
                high: -0.55,
                long: 0.24,
                thick: [0.028, 0.014],
                wide: 0.40,
                fan: [0.15, -0.15],
                foot: Foot::Claw,
                root: plum,
                tip: ash,
                ..LIMB
            },
            Limb {
                sort: Sort::Trunk,
                many: 1,
                from: 0.0,
                to: 0.0,
                high: -0.35,
                long: 0.52,
                thick: [0.030, 0.016],
                foot: Foot::Claw,
                root: ink(146, 100, 112),
                tip: ink(196, 120, 110),
                ..LIMB
            },
            Limb {
                sort: Sort::Oar,
                many: 11,
                from: 0.20,
                to: 0.94,
                high: 0.12,
                long: 0.105,
                thick: [0.026, 0.010],
                fan: [-0.1, -0.7],
                foot: Foot::None,
                root: ink(150, 88, 100),
                tip: ink(224, 150, 128),
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Under,
            eyes: 5,
            eye: 0.026,
            sees: 0.35,
            iris: ink(230, 150, 90),
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Wet,
            back: plum,
            flank: ink(156, 118, 128),
            belly: ash,
            head: ink(136, 90, 100),
            glass: 0.35,
            gut: ink(70, 96, 50),
            strewn: 26.0,
            spot: 0.012,
            spots: ink(226, 190, 150),
            ..PLAIN.coat
        },
        rare: Rare {
            shards: 0.050,
            spines: 0.085,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Rock,
            sense: Sense::Warmth,
            quirk: Quirk::Picks,
            cruise: 0.09,
            burst: 0.35,
            stands: 0.20,
            shy: 0.6,
            hunts: 0.0,
            together: 3,
            stiff: 0.1,
            ..PLAIN.way
        },
        homes: [
            Some(Country::Slime),
            Some(Country::FungusWood),
            Some(Country::LakeShore),
        ],
        ..PLAIN
    }
}

/// Grazing without a plant. Where slime grows on the rock something licks it
/// off, as snails do; this has grown as large as there is slime for.
fn tallowback() -> Genes {
    let (wax, olive) = (ink(206, 190, 140), ink(132, 132, 84));
    Genes {
        long: 1.25,
        trunk: Trunk {
            cuts: [
                [0.050, 0.070, 0.105, -0.02],
                [0.090, 0.080, 0.135, 0.0],
                [0.135, 0.085, 0.155, 0.01],
                [0.170, 0.085, 0.170, 0.02],
                [0.180, 0.085, 0.175, 0.02],
                [0.165, 0.085, 0.165, 0.01],
                [0.125, 0.080, 0.140, 0.0],
                [0.070, 0.070, 0.095, -0.01],
                [0.018, 0.040, 0.030, -0.03],
            ],
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                sort: Sort::Whip,
                many: 2,
                from: 0.03,
                to: 0.10,
                high: 0.75,
                long: 0.20,
                thick: [0.020, 0.007],
                fan: [0.75, 0.35],
                foot: Foot::None,
                root: wax,
                tip: ink(230, 214, 160),
                ..LIMB
            },
            Limb {
                sort: Sort::Gill,
                many: 5,
                from: 0.66,
                to: 0.84,
                high: 0.62,
                long: 0.17,
                thick: [0.038, 0.014],
                fan: [0.2, -0.8],
                foot: Foot::None,
                root: ink(166, 96, 70),
                tip: ink(224, 160, 104),
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Rasp,
            gape: 1.1,
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Wet,
            back: olive,
            flank: wax,
            belly: ink(224, 206, 160),
            head: ink(190, 164, 112),
            glass: 0.8,
            gut: ink(74, 92, 40),
            strewn: 40.0,
            spot: 0.022,
            spots: ink(104, 96, 56),
            ..PLAIN.coat
        },
        rare: Rare {
            drips: 0.085,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Floor,
            sense: Sense::Scent,
            quirk: Quirk::Smears,
            cruise: 0.035,
            burst: 0.06,
            stands: 0.075,
            shy: 0.05,
            hunts: 0.0,
            together: 3,
            stiff: 0.25,
            ..PLAIN.way
        },
        homes: [Some(Country::Slime), Some(Country::Sour), None],
        ..PLAIN
    }
}

/// Plenty makes peace. In a sulphur cave a hundred thousand spiders that
/// elsewhere live alone share one web.
fn weftwarden() -> Genes {
    let (chalk, rust) = (ink(214, 206, 184), ink(170, 104, 50));
    Genes {
        long: 0.24,
        trunk: Trunk {
            cuts: [
                [0.048, 0.048, 0.080, 0.000],
                [0.104, 0.072, 0.136, 0.000],
                [0.120, 0.080, 0.152, 0.000],
                [0.048, 0.040, 0.056, 0.000],
                [0.144, 0.104, 0.160, 0.030],
                [0.216, 0.136, 0.224, 0.060],
                [0.216, 0.136, 0.224, 0.060],
                [0.144, 0.104, 0.152, 0.030],
                [0.032, 0.032, 0.040, 0.000],
            ],
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                many: 4,
                from: 0.12,
                to: 0.33,
                high: 0.0,
                long: 1.75,
                parts: [0.08, 0.38, 0.40, 0.14],
                thick: [0.040, 0.010],
                wide: 0.60,
                fan: [0.62, -0.62],
                foot: Foot::Point,
                thorns: 0.03,
                root: rust * 0.8,
                tip: chalk,
                ..LIMB
            },
            Limb {
                sort: Sort::Grasp,
                many: 1,
                from: 0.05,
                to: 0.05,
                long: 0.50,
                thick: [0.032, 0.016],
                fan: [0.8, 0.8],
                foot: Foot::Pad,
                root: rust,
                tip: chalk,
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Fangs,
            gape: 0.11,
            eyes: 8,
            eye: 0.016,
            sees: 0.1,
            iris: ink(60, 40, 30),
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Fleece,
            back: ink(196, 150, 76),
            flank: chalk,
            belly: ink(230, 224, 204),
            head: ink(150, 96, 54),
            bands: 9.0,
            banded: 0.30,
            band: ink(108, 70, 42),
            fur: 0.09,
            ..PLAIN.coat
        },
        way: Way {
            goes: Goes::Rock,
            sense: Sense::Tremor,
            quirk: Quirk::Shares,
            cruise: 0.12,
            burst: 1.2,
            stands: 0.42,
            shy: 0.3,
            hunts: 0.7,
            together: 9,
            ..PLAIN.way
        },
        homes: [Some(Country::Sour), None, None],
        ..PLAIN
    }
}

/// Fed from within. The giant tube worms of hot vents have no mouth: they
/// bring sulphur to what lives in them. This one brings itself, on three
/// legs, between the bad air it eats by and the good air it breathes.
fn brimplume() -> Genes {
    let (bone, blood) = (ink(214, 200, 166), ink(190, 30, 34));
    Genes {
        long: 0.62,
        trunk: Trunk {
            cuts: [
                [0.056, 0.056, 0.056, 0.000],
                [0.072, 0.072, 0.072, 0.000],
                [0.059, 0.059, 0.059, 0.000],
                [0.064, 0.064, 0.064, 0.000],
                [0.077, 0.077, 0.077, 0.000],
                [0.096, 0.096, 0.096, 0.000],
                [0.117, 0.117, 0.117, 0.000],
                [0.104, 0.104, 0.104, 0.000],
                [0.040, 0.040, 0.040, 0.000],
            ],
            round: true,
            rings: 11.0,
            deep: 0.12,
            plates: 0.06,
        },
        limbs: limbs(&[
            Limb {
                many: 3,
                from: 0.76,
                to: 0.76,
                long: 0.88,
                parts: [0.10, 0.36, 0.38, 0.16],
                thick: [0.042, 0.016],
                wide: 0.62,
                foot: Foot::Pad,
                root: bone,
                tip: ink(150, 120, 80),
                ..LIMB
            },
            Limb {
                sort: Sort::Gill,
                many: 12,
                from: 0.03,
                to: 0.03,
                long: 0.46,
                thick: [0.115, 0.030],
                fan: [0.75, 0.75],
                foot: Foot::None,
                root: blood,
                tip: ink(236, 70, 50),
                ..LIMB
            },
            Limb {
                sort: Sort::Gill,
                many: 7,
                from: 0.01,
                to: 0.01,
                long: 0.34,
                thick: [0.110, 0.030],
                fan: [1.0, 1.0],
                foot: Foot::None,
                root: blood * 1.1,
                tip: ink(244, 96, 60),
                ..LIMB
            },
        ]),
        coat: Coat {
            skin: Skin::Shell,
            back: bone,
            flank: bone,
            belly: ink(196, 176, 120),
            head: ink(226, 212, 180),
            strewn: 18.0,
            spot: 0.020,
            spots: ink(222, 196, 70),
            ..PLAIN.coat
        },
        rare: Rare {
            shards: 0.060,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Floor,
            sense: Sense::Scent,
            quirk: Quirk::Commutes,
            cruise: 0.10,
            burst: 0.40,
            stands: 0.72,
            shy: 0.7,
            hunts: 0.0,
            together: 6,
            stiff: 1.0,
            ..PLAIN.way
        },
        homes: [Some(Country::Sour), None, None],
        ..PLAIN
    }
}

/// No front. Left and right are one way to be even; a starfish is even
/// round five, and what lived before the Cambrian was even round three. In
/// the dark, food may be on any side.
fn trivet() -> Genes {
    let (slate, lime) = (ink(108, 116, 122), ink(176, 174, 160));
    Genes {
        long: 0.24,
        trunk: Trunk {
            cuts: [
                [0.040, 0.040, 0.040, 0.000],
                [0.192, 0.192, 0.192, 0.000],
                [0.320, 0.320, 0.320, 0.000],
                [0.416, 0.416, 0.416, 0.000],
                [0.464, 0.464, 0.464, 0.000],
                [0.432, 0.432, 0.432, 0.000],
                [0.336, 0.336, 0.336, 0.000],
                [0.208, 0.208, 0.208, 0.000],
                [0.080, 0.080, 0.080, 0.000],
            ],
            round: true,
            rings: 5.0,
            deep: 0.07,
            plates: 0.05,
        },
        limbs: limbs(&[
            Limb {
                many: 3,
                from: 0.55,
                to: 0.55,
                long: 3.1,
                parts: [0.08, 0.40, 0.38, 0.14],
                thick: [0.15, 0.055],
                wide: 0.62,
                foot: Foot::Pad,
                thorns: 0.10,
                root: slate,
                tip: lime,
                ..LIMB
            },
            Limb {
                sort: Sort::Whip,
                many: 3,
                from: 0.40,
                to: 0.40,
                long: 2.0,
                thick: [0.035, 0.012],
                fan: [0.1, 0.1],
                foot: Foot::None,
                root: slate,
                tip: ink(210, 200, 170),
                ..LIMB
            },
        ]),
        coat: Coat {
            skin: Skin::Hide,
            back: slate,
            flank: ink(124, 128, 128),
            belly: lime,
            head: ink(94, 100, 108),
            strewn: 12.0,
            spot: 0.07,
            spots: lime,
            ..PLAIN.coat
        },
        rare: Rare {
            shards: 0.24,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Rock,
            sense: Sense::Touch,
            quirk: Quirk::Headless,
            cruise: 0.08,
            burst: 0.5,
            stands: 1.35,
            shy: 0.4,
            hunts: 0.2,
            together: 5,
            stiff: 1.0,
            ..PLAIN.way
        },
        homes: [
            Some(Country::Bare),
            Some(Country::Dripstone),
            Some(Country::Ruins),
        ],
        ..PLAIN
    }
}

/// Six legs under a backbone. That ours have four is an old accident; the
/// first to leave these seas had one more pair. It stands high off hot rock
/// as desert ants do, and gives its heat off by a sail.
fn kilnback() -> Genes {
    let (clay, sand) = (ink(62, 46, 42), ink(128, 78, 54));
    Genes {
        long: 1.55,
        trunk: Trunk {
            cuts: [
                [0.029, 0.025, 0.029, 0.050],
                [0.041, 0.037, 0.041, 0.050],
                [0.043, 0.051, 0.039, 0.020],
                [0.073, 0.076, 0.070, 0.000],
                [0.078, 0.080, 0.075, 0.000],
                [0.066, 0.066, 0.065, 0.000],
                [0.039, 0.039, 0.037, 0.000],
                [0.020, 0.020, 0.019, 0.000],
                [0.005, 0.005, 0.005, 0.000],
            ],
            ..PLAIN.trunk
        },
        limbs: limbs(&[Limb {
            many: 3,
            from: 0.32,
            to: 0.64,
            high: -0.20,
            long: 0.66,
            parts: [0.08, 0.40, 0.38, 0.14],
            thick: [0.038, 0.013],
            wide: 0.40,
            fan: [0.45, -0.50],
            foot: Foot::Claw,
            root: clay,
            tip: ink(70, 44, 34),
            ..LIMB
        }]),
        head: Head {
            mouth: Mouth::Jaws,
            gape: 0.085,
            eyes: 2,
            eye: 0.012,
            sees: 0.35,
            iris: ink(220, 170, 70),
            pits: 3,
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Scales,
            back: clay,
            flank: sand,
            belly: ink(176, 138, 100),
            head: ink(96, 72, 60),
            bands: 8.0,
            banded: 0.34,
            band: ink(172, 60, 26),
            ..PLAIN.coat
        },
        rare: Rare {
            vents: 0.050,
            sail: 0.20,
            horns: 0.0,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Floor,
            sense: Sense::Warmth,
            quirk: Quirk::Cools,
            cruise: 0.35,
            burst: 3.2,
            stands: 0.44,
            shy: 0.3,
            hunts: 0.7,
            together: 2,
            stiff: 0.35,
            ..PLAIN.way
        },
        homes: [Some(Country::HotRoom), None, None],
        ..PLAIN
    }
}

/// Slow is warm enough. Ice crawlers live at one to four degrees and die of
/// a warm hand. Many of these stand together as musk oxen do.
fn hoarhusk() -> Genes {
    let (frost, blue) = (ink(196, 200, 196), ink(96, 112, 128));
    Genes {
        long: 0.52,
        trunk: Trunk {
            cuts: [
                [0.051, 0.051, 0.076, 0.000],
                [0.102, 0.076, 0.119, 0.010],
                [0.145, 0.085, 0.145, 0.020],
                [0.170, 0.093, 0.162, 0.030],
                [0.170, 0.093, 0.162, 0.030],
                [0.153, 0.093, 0.153, 0.020],
                [0.119, 0.085, 0.128, 0.010],
                [0.076, 0.060, 0.085, 0.000],
                [0.025, 0.025, 0.034, 0.000],
            ],
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                many: 3,
                from: 0.24,
                to: 0.70,
                high: -0.35,
                long: 0.52,
                parts: [0.10, 0.36, 0.36, 0.18],
                thick: [0.045, 0.024],
                wide: 0.45,
                foot: Foot::Pad,
                root: blue,
                tip: ink(70, 84, 104),
                ..LIMB
            },
            Limb {
                sort: Sort::Whip,
                many: 1,
                from: 0.03,
                to: 0.03,
                high: 0.35,
                long: 0.62,
                thick: [0.014, 0.005],
                fan: [0.62, 0.62],
                foot: Foot::None,
                root: blue,
                tip: frost,
                ..LIMB
            },
            Limb {
                sort: Sort::Whip,
                many: 1,
                from: 0.97,
                to: 0.97,
                high: 0.2,
                long: 0.40,
                thick: [0.014, 0.005],
                fan: [-0.95, -0.95],
                foot: Foot::None,
                root: blue,
                tip: frost,
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Fangs,
            gape: 0.06,
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Fleece,
            back: frost,
            flank: ink(182, 198, 212),
            belly: blue,
            head: ink(90, 106, 130),
            fur: 0.20,
            ..PLAIN.coat
        },
        rare: Rare {
            shards: 0.13,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Rock,
            sense: Sense::Tremor,
            quirk: Quirk::Huddles,
            cruise: 0.06,
            burst: 0.30,
            stands: 0.33,
            shy: 0.4,
            hunts: 0.0,
            together: 7,
            ..PLAIN.way
        },
        homes: [Some(Country::IcePocket), None, None],
        ..PLAIN
    }
}

/// Where there is light there are eyes: they were invented some forty times.
/// It sits in the one shaft of day and takes whatever comes to it.
fn skylurk() -> Genes {
    let (moss, leaf) = (ink(66, 70, 44), ink(122, 116, 72));
    Genes {
        long: 0.50,
        trunk: Trunk {
            cuts: [
                [0.051, 0.051, 0.102, 0.000],
                [0.093, 0.076, 0.153, 0.020],
                [0.111, 0.093, 0.153, 0.030],
                [0.119, 0.111, 0.153, 0.030],
                [0.111, 0.111, 0.145, 0.010],
                [0.093, 0.093, 0.128, -0.010],
                [0.068, 0.068, 0.093, -0.030],
                [0.043, 0.043, 0.051, -0.040],
                [0.012, 0.012, 0.012, -0.050],
            ],
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                many: 1,
                from: 0.62,
                to: 0.62,
                high: -0.05,
                long: 1.10,
                parts: [0.06, 0.40, 0.40, 0.14],
                thick: [0.066, 0.020],
                wide: 0.40,
                fan: [-0.10, -0.10],
                foot: Foot::Pad,
                root: moss,
                tip: leaf,
                ..LIMB
            },
            Limb {
                many: 2,
                from: 0.26,
                to: 0.42,
                high: -0.30,
                long: 0.46,
                parts: [0.10, 0.38, 0.36, 0.16],
                thick: [0.034, 0.016],
                wide: 0.55,
                fan: [0.55, 0.0],
                foot: Foot::Pad,
                root: moss,
                tip: leaf,
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Jaws,
            gape: 0.10,
            eyes: 4,
            eye: 0.030,
            sees: 1.0,
            iris: ink(196, 120, 30),
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Wet,
            back: moss,
            flank: leaf,
            belly: ink(214, 208, 150),
            head: ink(84, 80, 52),
            strewn: 44.0,
            spot: 0.026,
            spots: ink(48, 62, 34),
            ..PLAIN.coat
        },
        rare: Rare {
            shards: 0.085,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Floor,
            sense: Sense::Sight,
            quirk: Quirk::Ambushes,
            cruise: 0.15,
            burst: 3.0,
            stands: 0.20,
            shy: 0.4,
            hunts: 0.9,
            together: 3,
            ..PLAIN.way
        },
        homes: [Some(Country::Skylight), None, None],
        ..PLAIN
    }
}

/// Flight pays wherever there is air, and was found four times over. This
/// has wings and all its legs, as an insect has, and hears the walls as a
/// bat does. What it lets fall feeds the floor.
fn knellwing() -> Genes {
    let (grey, amber, leather) = (ink(118, 116, 116), ink(206, 132, 48), ink(52, 50, 62));
    Genes {
        long: 0.30,
        trunk: Trunk {
            cuts: [
                [0.033, 0.030, 0.036, -0.010],
                [0.072, 0.062, 0.076, 0.000],
                [0.101, 0.101, 0.101, 0.000],
                [0.109, 0.109, 0.101, 0.000],
                [0.101, 0.101, 0.094, 0.000],
                [0.078, 0.078, 0.074, 0.000],
                [0.062, 0.062, 0.058, 0.000],
                [0.039, 0.039, 0.035, 0.000],
                [0.012, 0.012, 0.012, 0.000],
            ],
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                sort: Sort::Wing,
                many: 2,
                from: 0.30,
                to: 0.50,
                high: 0.35,
                long: 1.55,
                thick: [0.030, 0.008],
                fan: [0.25, -0.35],
                foot: Foot::None,
                root: leather,
                tip: ink(88, 78, 88),
                ..LIMB
            },
            Limb {
                sort: Sort::Stub,
                many: 2,
                from: 0.38,
                to: 0.60,
                high: -0.6,
                long: 0.36,
                thick: [0.018, 0.010],
                foot: Foot::Claw,
                root: leather,
                tip: ink(40, 36, 42),
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Jaws,
            gape: 0.085,
            eyes: 2,
            eye: 0.024,
            sees: 0.8,
            iris: ink(70, 34, 20),
            ears: 0.30,
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Fleece,
            back: grey,
            flank: ink(148, 144, 140),
            belly: ink(170, 160, 146),
            head: ink(136, 132, 134),
            // A ruff.
            bands: 1.0,
            banded: 0.36,
            band: amber,
            fur: 0.10,
            ..PLAIN.coat
        },
        way: Way {
            goes: Goes::Air,
            sense: Sense::Sound,
            quirk: Quirk::Calls,
            cruise: 2.6,
            burst: 4.6,
            stands: 1.5,
            shy: 0.8,
            hunts: 0.8,
            together: 9,
            ..PLAIN.way
        },
        homes: [
            Some(Country::FungusWood),
            Some(Country::Skylight),
            Some(Country::Dripstone),
        ],
        ..PLAIN
    }
}

/// One of many. Every leap in what life can be was made when many became
/// one: cells a body, ants a nest. This one is still near enough to that to
/// be able to take it back.
fn concord() -> Genes {
    let (jet, brass) = (ink(56, 50, 62), ink(150, 116, 66));
    let one = Genes {
        long: 0.95,
        trunk: Trunk {
            cuts: [
                [0.070, 0.060, 0.090, 0.06],
                [0.100, 0.080, 0.115, 0.06],
                [0.060, 0.060, 0.060, 0.03],
                [0.090, 0.085, 0.095, 0.0],
                [0.105, 0.095, 0.110, 0.0],
                [0.100, 0.090, 0.105, 0.0],
                [0.080, 0.075, 0.080, 0.0],
                [0.045, 0.045, 0.045, 0.02],
                [0.012, 0.012, 0.012, 0.05],
            ],
            ..PLAIN.trunk
        },
        limbs: limbs(&[Limb {
            many: 2,
            from: 0.34,
            to: 0.72,
            high: -0.3,
            long: 0.74,
            parts: [0.08, 0.40, 0.38, 0.14],
            thick: [0.050, 0.030],
            wide: 0.34,
            fan: [0.25, -0.30],
            foot: Foot::None,
            root: jet,
            tip: jet,
            ..LIMB
        }]),
        coat: Coat {
            skin: Skin::Shell,
            back: jet,
            flank: brass,
            belly: brass,
            head: jet,
            spots: ink(255, 190, 90),
            ..PLAIN.coat
        },
        rare: Rare {
            swarm: 480,
            // A little under four centimetres long. Were they longer, they
            // could not bear each other (`strength.rs`).
            mote: 0.018 / 0.95,
            ..PLAIN.rare
        },
        glow: Some(Glow {
            ink: Vec3::new(1.0, 0.52, 0.14),
            bulbs: 0.0,
            spots: 0.55,
            edges: 0.0,
            beat: 0.7,
        }),
        way: Way {
            goes: Goes::Floor,
            sense: Sense::Tremor,
            quirk: Quirk::Scatters,
            cruise: 0.28,
            burst: 1.1,
            stands: 0.52,
            shy: 0.9,
            hunts: 0.0,
            together: 1,
            stiff: 0.4,
            ..PLAIN.way
        },
        homes: [
            Some(Country::FungusWood),
            Some(Country::Bare),
            Some(Country::Ruins),
        ],
        ..PLAIN
    };
    one.crowd(one.rare.swarm, Pull::EARTH)
}

/// Somebody else's work. Hermit crabs wear what snails leave behind; this
/// one wears what the builders did, and their lamp still burns.
fn lintelback() -> Genes {
    let (iron, bone) = (ink(82, 78, 88), ink(178, 160, 132));
    Genes {
        long: 0.62,
        trunk: Trunk {
            cuts: [
                [0.051, 0.051, 0.085, 0.000],
                [0.093, 0.068, 0.128, 0.010],
                [0.111, 0.076, 0.153, 0.020],
                [0.102, 0.076, 0.153, 0.020],
                [0.093, 0.076, 0.145, 0.020],
                [0.093, 0.076, 0.136, 0.020],
                [0.085, 0.068, 0.119, 0.010],
                [0.068, 0.051, 0.085, 0.000],
                [0.025, 0.025, 0.034, 0.000],
            ],
            rings: 7.0,
            deep: 0.10,
            plates: 0.07,
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                many: 3,
                from: 0.24,
                to: 0.58,
                high: -0.05,
                long: 0.86,
                parts: [0.10, 0.36, 0.38, 0.16],
                thick: [0.052, 0.016],
                wide: 0.60,
                fan: [0.50, -0.55],
                foot: Foot::Point,
                thorns: 0.03,
                root: iron,
                tip: bone,
                ..LIMB
            },
            Limb {
                sort: Sort::Grasp,
                many: 1,
                from: 0.06,
                to: 0.06,
                long: 0.72,
                thick: [0.060, 0.034],
                fan: [0.8, 0.8],
                foot: Foot::Claw,
                thorns: 0.04,
                root: ink(120, 86, 70),
                tip: bone,
                ..LIMB
            },
            Limb {
                sort: Sort::Whip,
                many: 1,
                from: 0.03,
                to: 0.03,
                high: 0.4,
                long: 0.75,
                thick: [0.012, 0.004],
                fan: [0.6, 0.6],
                foot: Foot::None,
                root: iron,
                tip: bone,
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Fangs,
            gape: 0.05,
            eyes: 2,
            eye: 0.016,
            sees: 0.5,
            iris: ink(20, 18, 24),
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Shell,
            back: iron,
            flank: ink(110, 100, 104),
            belly: bone,
            head: ink(96, 82, 86),
            ..PLAIN.coat
        },
        rare: Rare {
            shards: 0.055,
            stone: 0.56,
            ..PLAIN.rare
        },
        glow: Some(Glow {
            ink: Vec3::new(1.0, 0.60, 0.20),
            bulbs: 1.0,
            spots: 0.0,
            edges: 0.0,
            beat: 0.9,
        }),
        way: Way {
            goes: Goes::Floor,
            sense: Sense::Tremor,
            quirk: Quirk::Pretends,
            cruise: 0.14,
            burst: 0.45,
            stands: 0.24,
            shy: 0.8,
            hunts: 0.1,
            together: 3,
            ..PLAIN.way
        },
        homes: [Some(Country::Ruins), None, None],
    }
}

/// The deep grazer: half deer, half beetle. Two hands and four feet, for with
/// six limbs a grazer can have both. It hears instead of seeing. What it eats
/// takes root on the flat of its shell: that keeps the mushroom damp and
/// carries it on, and a poisonous one keeps its bearer from being eaten.
fn gloamhart() -> Genes {
    let (loam, horn) = (ink(74, 62, 54), ink(118, 100, 78));
    Genes {
        long: 1.90,
        trunk: Trunk {
            cuts: [
                [0.030, 0.030, 0.034, 0.012],
                [0.046, 0.044, 0.050, 0.020],
                [0.050, 0.054, 0.056, 0.022],
                [0.062, 0.066, 0.080, 0.012],
                [0.066, 0.080, 0.096, 0.000],
                [0.064, 0.082, 0.098, 0.000],
                [0.052, 0.070, 0.084, 0.000],
                [0.032, 0.046, 0.054, -0.006],
                [0.008, 0.012, 0.016, -0.020],
            ],
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                many: 2,
                from: 0.34,
                to: 0.74,
                high: -0.30,
                long: 0.50,
                parts: [0.08, 0.40, 0.36, 0.16],
                thick: [0.062, 0.022],
                wide: 0.44,
                fan: [0.22, -0.30],
                foot: Foot::Point,
                thorns: 0.028,
                root: loam,
                tip: ink(38, 32, 32),
                ..LIMB
            },
            Limb {
                sort: Sort::Grasp,
                many: 1,
                from: 0.20,
                to: 0.20,
                high: -0.45,
                long: 0.30,
                thick: [0.030, 0.014],
                fan: [0.8, 0.8],
                foot: Foot::Claw,
                thorns: 0.016,
                root: loam,
                tip: horn,
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Jaws,
            gape: 0.052,
            eyes: 2,
            eye: 0.007,
            pits: 2,
            ears: 0.085,
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Shell,
            back: ink(66, 54, 46),
            flank: ink(96, 80, 66),
            belly: ink(134, 116, 94),
            head: ink(92, 76, 62),
            ..PLAIN.coat
        },
        rare: Rare {
            shell: 0.172,
            horns: 0.22,
            ..PLAIN.rare
        },
        way: Way {
            goes: Goes::Floor,
            sense: Sense::Sound,
            quirk: Quirk::Sows,
            cruise: 0.34,
            burst: 2.6,
            stands: 0.34,
            shy: 0.7,
            hunts: 0.0,
            together: 4,
            stiff: 0.7,
            ..PLAIN.way
        },
        homes: [Some(Country::FungusWood), Some(Country::Skylight), None],
        ..PLAIN
    }
}

/// Every weapon breeds its answer. Some tiger moths click back at the bat
/// that calls, and so fast that it no longer hears where they are.
fn hushwing() -> Genes {
    let (soot, cream) = (ink(48, 40, 44), ink(226, 208, 168));
    Genes {
        long: 0.15,
        trunk: Trunk {
            cuts: [
                [0.034, 0.034, 0.039, 0.000],
                [0.073, 0.062, 0.078, 0.000],
                [0.095, 0.084, 0.095, 0.000],
                [0.084, 0.084, 0.090, 0.000],
                [0.078, 0.078, 0.084, 0.000],
                [0.078, 0.078, 0.078, 0.000],
                [0.065, 0.065, 0.065, 0.000],
                [0.045, 0.045, 0.045, 0.000],
                [0.017, 0.017, 0.017, 0.000],
            ],
            rings: 8.0,
            deep: 0.10,
            plates: 0.04,
            ..PLAIN.trunk
        },
        limbs: limbs(&[
            Limb {
                sort: Sort::Wing,
                many: 2,
                from: 0.24,
                to: 0.42,
                high: 0.35,
                long: 1.70,
                thick: [0.034, 0.012],
                fan: [0.45, -0.30],
                foot: Foot::None,
                root: ink(214, 84, 30),
                tip: cream,
                ..LIMB
            },
            Limb {
                sort: Sort::Gill,
                many: 1,
                from: 0.05,
                to: 0.05,
                high: 0.45,
                long: 0.62,
                thick: [0.10, 0.03],
                fan: [0.95, 0.95],
                foot: Foot::None,
                root: cream,
                tip: ink(196, 150, 90),
                ..LIMB
            },
            Limb {
                sort: Sort::Stub,
                many: 3,
                from: 0.20,
                to: 0.40,
                high: -0.6,
                long: 0.42,
                thick: [0.018, 0.010],
                foot: Foot::None,
                root: soot,
                tip: soot,
                ..LIMB
            },
        ]),
        head: Head {
            mouth: Mouth::Under,
            eyes: 2,
            eye: 0.045,
            sees: 0.5,
            iris: ink(40, 34, 30),
            ..PLAIN.head
        },
        coat: Coat {
            skin: Skin::Fleece,
            back: soot,
            flank: ink(200, 78, 30),
            belly: ink(214, 120, 50),
            head: cream,
            bands: 7.0,
            banded: 0.45,
            band: ink(216, 92, 32),
            fur: 0.10,
            ..PLAIN.coat
        },
        way: Way {
            goes: Goes::Air,
            sense: Sense::Sound,
            quirk: Quirk::Jams,
            cruise: 1.5,
            burst: 3.0,
            stands: 1.0,
            shy: 0.8,
            hunts: 0.0,
            together: 5,
            ..PLAIN.way
        },
        homes: [
            Some(Country::FungusWood),
            Some(Country::Skylight),
            Some(Country::LakeShore),
        ],
        ..PLAIN
    }
}
