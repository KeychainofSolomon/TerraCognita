//! Twenty-five of the climates: most are the nearest kin, from another sea, of
//! one that is here already, and are told by what sets them apart from it, as
//! the blue lizard people are from the green; a few are only built alike.

use super::{coat, fin, ink, tail};
use crate::beast::fish::{Coat, Eye, Fin, Genes, Jaw, Light, Rare, Slot, Stock, Tail, Way};
use crate::beast::nature::Hours;
use glam::Vec3;

const WHITE: (u8, u8, u8) = (240, 240, 234);

fn white() -> Vec3 {
    ink(WHITE.0, WHITE.1, WHITE.2)
}

fn dye(g: &mut Genes, root: Vec3, tip: Vec3) {
    for f in g.fins.iter_mut().flatten() {
        (f.root, f.tip) = (root, tip);
    }
    (g.tail.root, g.tail.tip) = (root, tip);
}

/// So much thicker, or less.
fn stout(g: &mut Genes, high: f32, wide: f32) {
    for v in g.trunk.back.iter_mut().chain(&mut g.trunk.belly) {
        *v *= high;
    }
    for v in &mut g.trunk.side {
        *v *= wide;
    }
}

fn bands(many: f32, much: f32, of: Vec3, on: Coat) -> Coat {
    Coat {
        bands: many,
        banded: much,
        band: of,
        ..on
    }
}

pub(super) fn genes(which: Stock) -> Option<Genes> {
    Some(match which {
        // Of the ice and what is round it.
        Stock::GreenlandShark => greenland_shark(),
        Stock::ArcticChar => arctic_char(),
        Stock::PolarCod => polar_cod(),
        Stock::Icefish => icefish(),
        Stock::ColossalSquid => colossal_squid(),
        // Cold.
        Stock::Wolffish => wolffish(),
        Stock::Porbeagle => porbeagle(),
        Stock::Redfish => redfish(),
        Stock::Herring => herring(),
        Stock::Lumpsucker => lumpsucker(),
        Stock::Muskellunge => muskellunge(),
        // Mild.
        Stock::Garibaldi => garibaldi(),
        Stock::LeopardShark => leopard_shark(),
        Stock::WolfEel => wolf_eel(),
        Stock::HumboldtSquid => humboldt_squid(),
        // Warm.
        Stock::MahiMahi => mahi_mahi(),
        Stock::Sheepshead => sheepshead(),
        Stock::BlueMarlin => blue_marlin(),
        Stock::PeacockFlounder => peacock_flounder(),
        // Tropical.
        Stock::RibbonEel => ribbon_eel(),
        Stock::Angelfish => angelfish(),
        Stock::YellowfinTuna => yellowfin_tuna(),
        Stock::WhiteSpottedPuffer => white_spotted_puffer(),
        Stock::Mandarin => mandarin(),
        Stock::RedtailCatfish => redtail_catfish(),
        _ => return None,
    })
}

/// The slowest of all sharks, and it may live for centuries. Small fins on a
/// body like a log.
fn greenland_shark() -> Genes {
    let mut g = Stock::GreatWhite.made();
    g.long = 4.3;
    stout(&mut g, 0.94, 0.98);
    for (at, by) in [
        (Slot::Dorsal, 0.42),
        (Slot::Pectoral, 0.52),
        (Slot::Pelvic, 0.9),
    ] {
        if let Some(f) = &mut g.fins[at as usize] {
            f.long *= by;
        }
    }
    g.fins[Slot::DorsalTwo as usize] = g.fins[Slot::Dorsal as usize].map(|f| Fin {
        from: 0.72,
        to: 0.80,
        long: 0.055,
        ..f
    });
    g.fins[Slot::Anal as usize] = None;
    g.jaw = Jaw {
        teeth: 0.006,
        many: 16.0,
        ..g.jaw
    };
    g.eye.iris = ink(170, 180, 170);
    let (dark, pale) = (ink(62, 58, 58), ink(98, 92, 88));
    dye(&mut g, dark, pale);
    g.coat = Coat {
        masked: 0.2,
        spots: ink(140, 134, 126),
        spot: 0.011,
        strewn: 80.0,
        reach: -0.4,
        gloss: 0.15,
        ..coat(
            ink(70, 66, 66),
            ink(92, 86, 84),
            ink(118, 112, 106),
            ink(74, 70, 68),
        )
    };
    g.way = Way {
        waves: 0.9,
        day: [150.0, 700.0],
        night: [0.0, 500.0],
        shy: 0.0,
        hours: Hours::Cathemeral,
        ..g.way
    };
    g
}

/// A salmon of the ice, in its autumn colours, with white edges to its fins.
fn arctic_char() -> Genes {
    let mut g = Stock::Salmon.made();
    g.long = 0.62;
    g.jaw.hook = 0.6;
    let (red, edge) = (ink(214, 66, 34), white());
    dye(&mut g, red, edge);
    (g.tail.root, g.tail.tip) = (ink(70, 74, 56), ink(150, 90, 56));
    g.coat = Coat {
        masked: 0.4,
        down: 0.25,
        up: -0.05,
        spots: ink(244, 160, 130),
        spot: 0.0075,
        strewn: 90.0,
        reach: -0.1,
        gloss: 0.6,
        ..coat(
            ink(44, 62, 54),
            ink(110, 116, 90),
            ink(222, 74, 32),
            ink(58, 68, 56),
        )
    };
    g.way = Way {
        day: [0.0, 30.0],
        night: [0.0, 20.0],
        shoals: 4.0,
        ..g.way
    };
    g
}

/// The small cod that all the north lives on, in cracks under the ice.
fn polar_cod() -> Genes {
    let mut g = Stock::Cod.made();
    g.long = 0.24;
    stout(&mut g, 0.82, 0.82);
    g.rare.barbel = 0.02;
    g.eye.half *= 1.35;
    dye(&mut g, ink(60, 60, 84), ink(150, 154, 176));
    g.coat = Coat {
        spots: ink(70, 62, 84),
        spot: 0.006,
        strewn: 60.0,
        reach: 0.2,
        gloss: 0.9,
        ..coat(
            ink(84, 78, 104),
            ink(160, 160, 184),
            ink(222, 224, 232),
            ink(104, 98, 122),
        )
    };
    g.way = Way {
        day: [0.0, 25.0],
        night: [0.0, 40.0],
        shoals: 14.0,
        close: 1.5,
        lines: 0.6,
        floor: 0.0,
        ..g.way
    };
    g
}

/// Blood without any red in it, and so a body like dirty glass. A flat snout,
/// and fins like fans, on which it sits.
fn icefish() -> Genes {
    let mut g = Stock::Pike.made();
    g.long = 0.55;
    for (k, by) in [1.25, 1.35, 1.4, 1.3, 1.1, 0.95, 0.85, 0.75, 0.70]
        .into_iter()
        .enumerate()
    {
        g.trunk.back[k] *= by;
        g.trunk.belly[k] *= by;
        g.trunk.side[k] *= by;
    }
    let (clear, grey) = (ink(150, 164, 172), ink(70, 76, 88));
    g.fins[Slot::Dorsal as usize] = Some(fin(
        0.30,
        0.42,
        0.16,
        [0.7, 1.0, 0.9, 0.6, 0.3],
        [0.2, 0.9],
        (grey, ink(30, 32, 40)),
    ));
    g.fins[Slot::DorsalTwo as usize] = Some(fin(
        0.47,
        0.92,
        0.10,
        [0.8, 1.0, 1.0, 0.9, 0.6],
        [0.5, 0.8],
        (grey, clear),
    ));
    g.fins[Slot::Anal as usize] = Some(fin(
        0.55,
        0.92,
        0.08,
        [0.8, 1.0, 1.0, 0.9, 0.6],
        [0.5, 0.8],
        (clear, clear),
    ));
    g.fins[Slot::Pectoral as usize] = Some(Fin {
        high: 0.16,
        stands: 0.5,
        ..fin(
            0.27,
            0.34,
            0.24,
            [0.8, 1.0, 1.0, 0.95, 0.75],
            [0.2, 1.2],
            (grey, clear),
        )
    });
    g.fins[Slot::Pelvic as usize] = Some(Fin {
        high: 0.05,
        ..fin(
            0.24,
            0.28,
            0.20,
            [1.0, 0.95, 0.8, 0.6, 0.4],
            [0.5, 1.2],
            (grey, clear),
        )
    });
    g.tail = tail(
        0.15,
        [0.9, 0.95, 1.0, 1.0, 1.0, 0.95, 0.9],
        0.45,
        (grey, clear),
    );
    g.eye.iris = ink(200, 206, 190);
    g.eye.half = 0.017;
    let glass = coat(
        ink(128, 140, 150),
        ink(182, 194, 200),
        ink(226, 232, 232),
        ink(150, 162, 170),
    );
    g.coat = bands(
        7.0,
        0.42,
        ink(74, 80, 96),
        Coat {
            gloss: 0.8,
            ..glass
        },
    );
    g.way = Way {
        day: [40.0, 350.0],
        night: [20.0, 200.0],
        floor: 0.8,
        sinks: 0.006,
        hunts: 0.9,
        shy: 0.2,
        hours: Hours::Cathemeral,
        ..g.way
    };
    g
}

/// Heavier than the giant one, with shorter arms, and hooks on them that turn.
fn colossal_squid() -> Genes {
    let mut g = Stock::GiantSquid.made();
    g.long = 2.6;
    stout(&mut g, 1.45, 1.45);
    g.rare.arms = 0.72;
    g.eye.half *= 1.35;
    if let Some(f) = &mut g.fins[Slot::Pectoral as usize] {
        f.long *= 1.7;
        f.from = 0.52;
    }
    dye(&mut g, ink(96, 20, 26), ink(196, 96, 84));
    g.coat = Coat {
        spots: ink(60, 8, 14),
        spot: 0.013,
        strewn: 90.0,
        reach: -0.8,
        gloss: 0.7,
        ..coat(
            ink(124, 22, 28),
            ink(170, 48, 44),
            ink(206, 110, 94),
            ink(136, 30, 32),
        )
    };
    g.way.day = [450.0, 900.0];
    g.way.night = [300.0, 800.0];
    g
}

/// A head like a dog's on a body like an eel's, and teeth to crack mussels.
fn wolffish() -> Genes {
    let mut g = Stock::Moray.made();
    g.long = 1.1;
    for (k, by) in [
        1.7, 1.75, 1.75, 1.7, 1.55, 1.45, 1.3, 1.1, 0.95, 0.85, 0.8, 0.9,
    ]
    .into_iter()
    .enumerate()
    {
        g.trunk.back[k] *= by;
        g.trunk.belly[k] *= by;
        g.trunk.side[k] *= by;
    }
    g.jaw = Jaw {
        long: 0.075,
        teeth: 0.017,
        many: 5.0,
        front: 0.5,
        lips: 0.008,
        ..g.jaw
    };
    g.eye = Eye {
        at: 0.075,
        high: 0.355,
        half: 0.0105,
        iris: ink(190, 190, 150),
        ..g.eye
    };
    let grey = (ink(76, 82, 84), ink(120, 126, 122));
    dye(&mut g, grey.0, grey.1);
    g.fins[Slot::Pectoral as usize] = Some(Fin {
        high: 0.10,
        stands: 0.55,
        ..fin(
            0.21,
            0.27,
            0.16,
            [0.8, 0.95, 1.0, 0.95, 0.8],
            [0.3, 1.3],
            grey,
        )
    });
    g.coat = Coat {
        spots: ink(30, 30, 34),
        spot: 0.013,
        strewn: 100.0,
        reach: -0.4,
        gloss: 0.3,
        ..coat(
            ink(104, 108, 104),
            ink(134, 136, 126),
            ink(170, 170, 156),
            ink(112, 114, 108),
        )
    };
    g.way = Way {
        day: [20.0, 200.0],
        night: [20.0, 200.0],
        hunts: 0.6,
        ..g.way
    };
    g
}

/// The great white of colder water: stouter, blue, with a white patch behind
/// its back fin. It plays, they say.
fn porbeagle() -> Genes {
    let mut g = Stock::GreatWhite.made();
    g.long = 2.3;
    stout(&mut g, 1.05, 1.05);
    g.eye.half *= 1.5;
    dye(&mut g, ink(44, 52, 72), ink(70, 80, 102));
    if let Some(f) = &mut g.fins[Slot::Dorsal as usize] {
        f.root = ink(160, 164, 170);
        f.tip = ink(44, 52, 72);
    }
    g.coat = Coat {
        down: 0.05,
        up: -0.30,
        masked: 0.2,
        gloss: 0.6,
        ..coat(
            ink(46, 56, 80),
            ink(120, 130, 148),
            ink(238, 238, 234),
            ink(54, 62, 84),
        )
    };
    g.way.day = [0.0, 200.0];
    g.way.night = [0.0, 100.0];
    g.way.shoals = 2.0;
    g
}

/// Of the lionfish's own family, but where it is cold and dark: no fans, one
/// colour, and black eyes that fill the head.
fn redfish() -> Genes {
    let mut g = Stock::Lionfish.made();
    g.long = 0.42;
    let (red, pale) = (ink(196, 40, 28), ink(240, 130, 96));
    g.fins[Slot::Dorsal as usize] = Some(Fin {
        fringe: 0.35,
        ..fin(
            0.22,
            0.60,
            0.15,
            [0.7, 1.0, 1.0, 0.8, 0.55],
            [0.1, 0.7],
            (red, pale),
        )
    });
    g.fins[Slot::DorsalTwo as usize] = Some(fin(
        0.62,
        0.84,
        0.13,
        [0.8, 1.0, 0.95, 0.75, 0.5],
        [0.35, 0.95],
        (red, pale),
    ));
    g.fins[Slot::Anal as usize] = Some(fin(
        0.66,
        0.82,
        0.13,
        [0.9, 1.0, 0.9, 0.7, 0.45],
        [0.4, 1.0],
        (red, pale),
    ));
    g.fins[Slot::Pectoral as usize] = Some(Fin {
        high: 0.18,
        stands: 0.3,
        ..fin(
            0.27,
            0.34,
            0.22,
            [0.85, 1.0, 0.98, 0.85, 0.6],
            [0.3, 1.2],
            (red, pale),
        )
    });
    g.fins[Slot::Pelvic as usize] = Some(Fin {
        high: 0.05,
        ..fin(
            0.32,
            0.37,
            0.16,
            [1.0, 0.95, 0.8, 0.6, 0.4],
            [0.4, 1.1],
            (red, pale),
        )
    });
    g.tail = tail(
        0.22,
        [1.0, 0.92, 0.84, 0.80, 0.84, 0.92, 1.0],
        0.58,
        (red, pale),
    );
    g.eye.half = 0.036;
    g.eye.iris = ink(30, 22, 24);
    g.jaw.line = 0.20;
    g.coat = Coat {
        scales: 0.026,
        gloss: 0.5,
        ..coat(
            ink(184, 34, 24),
            ink(224, 70, 44),
            ink(244, 170, 140),
            ink(204, 48, 32),
        )
    };
    g.rare = Rare::default();
    g.way = Way {
        flaps: 0.2,
        day: [150.0, 500.0],
        night: [80.0, 300.0],
        shoals: 6.0,
        close: 1.8,
        shy: 0.4,
        hours: Hours::Cathemeral,
        ..g.way
    };
    g
}

/// What the sardine is in cold water.
fn herring() -> Genes {
    let mut g = Stock::Sardine.made();
    g.long = 0.28;
    g.coat = Coat {
        strewn: 0.0,
        ..coat(
            ink(24, 66, 84),
            ink(170, 198, 200),
            ink(236, 240, 238),
            ink(90, 116, 116),
        )
    };
    g.coat.gloss = 1.0;
    dye(&mut g, ink(56, 84, 92), ink(130, 160, 160));
    g.way.shoals = 22.0;
    g.way.day = [30.0, 150.0];
    g.way.night = [0.0, 30.0];
    g
}

/// A ball with knobs on, that holds on to stones with its belly.
fn lumpsucker() -> Genes {
    let mut g = Stock::Puffer.made();
    g.long = 0.32;
    stout(&mut g, 1.2, 0.95);
    g.rare = Rare {
        scutes: 0.046,
        ..Rare::default()
    };
    g.eye.half = 0.020;
    g.eye.iris = ink(170, 130, 70);
    g.jaw.many = 9.0;
    g.jaw.teeth = 0.003;
    let (warm, pale) = (ink(170, 74, 40), ink(226, 140, 86));
    dye(&mut g, warm, pale);
    g.coat = coat(
        ink(64, 84, 86),
        ink(128, 122, 100),
        ink(232, 104, 50),
        ink(74, 90, 88),
    );
    g.way = Way {
        day: [2.0, 60.0],
        night: [2.0, 60.0],
        floor: 0.6,
        shoals: 1.0,
        shy: 0.3,
        ..g.way
    };
    g
}

/// The pike's cousin from over the sea: larger, and barred like a tiger.
fn muskellunge() -> Genes {
    let mut g = Stock::Pike.made();
    g.long = 1.25;
    dye(&mut g, ink(110, 60, 34), ink(196, 96, 52));
    let green = coat(
        ink(92, 96, 56),
        ink(176, 168, 108),
        ink(232, 226, 196),
        ink(104, 104, 62),
    );
    g.coat = bands(
        8.0,
        0.36,
        ink(64, 60, 34),
        Coat {
            scales: 0.009,
            gloss: 0.5,
            ..green
        },
    );
    g
}

/// A clownfish as long as a hand, without a stripe, that guards a patch of
/// red weed.
fn garibaldi() -> Genes {
    let mut g = Stock::Clownfish.made();
    g.long = 0.28;
    stout(&mut g, 1.28, 1.0);
    let (deep, bright) = (ink(226, 84, 12), ink(255, 128, 22));
    dye(&mut g, deep, bright);
    g.tail = Tail {
        rays: [1.0, 0.9, 0.7, 0.6, 0.7, 0.9, 1.0],
        spread: 0.66,
        ..g.tail
    };
    g.eye.half = 0.017;
    g.coat = Coat {
        scales: 0.030,
        gloss: 0.4,
        ..coat(
            ink(240, 100, 14),
            ink(255, 122, 20),
            ink(255, 140, 40),
            ink(244, 104, 16),
        )
    };
    g.way = Way {
        day: [2.0, 30.0],
        night: [2.0, 30.0],
        shoals: 1.0,
        shy: 0.2,
        ..g.way
    };
    g
}

/// The hammerhead's small kin of the kelp, without a hammer: dark saddles,
/// and spots between them.
fn leopard_shark() -> Genes {
    let mut g = Stock::Hammerhead.made();
    g.long = 1.3;
    g.rare.hammer = 0.0;
    g.rare.bill = 0.055;
    g.trunk.back[0] = 0.026;
    g.trunk.side[0] = 0.034;
    g.eye = Eye {
        at: 0.085,
        high: 0.335,
        half: 0.0115,
        iris: ink(200, 180, 110),
        ..g.eye
    };
    if let Some(f) = &mut g.fins[Slot::DorsalTwo as usize] {
        (f.from, f.to, f.long) = (0.66, 0.75, 0.10);
    }
    if let Some(f) = &mut g.fins[Slot::Dorsal as usize] {
        f.long = 0.13;
    }
    dye(&mut g, ink(130, 122, 108), ink(168, 158, 140));
    let sand = coat(
        ink(158, 148, 130),
        ink(190, 180, 160),
        ink(238, 234, 224),
        ink(150, 142, 126),
    );
    g.coat = bands(
        6.0,
        0.40,
        ink(62, 54, 48),
        Coat {
            spots: ink(62, 54, 48),
            spot: 0.012,
            strewn: 46.0,
            reach: 0.0,
            ..sand
        },
    );
    g.way = Way {
        day: [2.0, 40.0],
        night: [2.0, 30.0],
        floor: 0.6,
        shoals: 3.0,
        hunts: 0.5,
        shy: 0.5,
        ..g.way
    };
    g
}

/// It looks like a moray and is a wolffish: an old couple in one hole, for
/// life. Black spots with white round them.
fn wolf_eel() -> Genes {
    let mut g = wolffish();
    g.long = 1.7;
    stout(&mut g, 0.80, 0.80);
    g.coat = Coat {
        spots: ink(22, 22, 28),
        spot: 0.011,
        strewn: 90.0,
        reach: -0.5,
        rings: 1.0,
        ring: ink(214, 216, 212),
        gloss: 0.3,
        ..coat(
            ink(86, 92, 104),
            ink(118, 122, 130),
            ink(150, 152, 156),
            ink(128, 130, 134),
        )
    };
    dye(&mut g, ink(80, 86, 98), ink(128, 132, 140));
    g.way.day = [5.0, 100.0];
    g.way.night = [5.0, 80.0];
    g
}

/// The giant squid's kin of rich cold currents: a hunter in packs, that
/// flashes from red to white and back.
fn humboldt_squid() -> Genes {
    let mut g = Stock::GiantSquid.made();
    g.long = 0.95;
    stout(&mut g, 1.25, 1.25);
    g.rare.arms = 0.62;
    if let Some(f) = &mut g.fins[Slot::Pectoral as usize] {
        f.long *= 1.9;
        f.from = 0.60;
    }
    dye(&mut g, ink(170, 40, 36), ink(250, 196, 184));
    g.coat = Coat {
        gloss: 0.8,
        ..coat(
            ink(186, 34, 30),
            ink(222, 84, 70),
            ink(250, 214, 204),
            ink(196, 44, 38),
        )
    };
    let flash = Light::FireflySquid.glow();
    g.glow = Some(crate::beast::fish::Glow {
        ink: Vec3::new(1.0, 0.62, 0.50),
        strewn: 0.0,
        lamp: 0.0,
        veins: 0.4,
        band: 0.5,
        beat: 1.6,
        ebbs: 1.0,
        ..flash
    });
    g.way = Way {
        shoals: 7.0,
        close: 1.6,
        lines: 0.9,
        day: [200.0, 600.0],
        night: [10.0, 120.0],
        hunts: 1.0,
        shy: 0.1,
        ..g.way
    };
    g
}

/// Gold and green while it lives, and grey a minute after. A brow like a
/// wall, and one fin from there to its tail.
fn mahi_mahi() -> Genes {
    let mut g = Stock::Barracuda.made();
    g.long = 1.15;
    g.trunk.back = [
        0.050, 0.104, 0.124, 0.128, 0.122, 0.112, 0.100, 0.086, 0.070, 0.054, 0.036, 0.022,
    ];
    g.trunk.belly = [
        0.034, 0.066, 0.082, 0.092, 0.098, 0.096, 0.088, 0.076, 0.062, 0.048, 0.032, 0.020,
    ];
    g.trunk.side = [
        0.026, 0.042, 0.050, 0.054, 0.056, 0.054, 0.048, 0.041, 0.032, 0.023, 0.014, 0.009,
    ];
    g.jaw = Jaw {
        long: 0.075,
        line: -0.25,
        teeth: 0.003,
        many: 14.0,
        front: 0.1,
        lips: 0.004,
        ..g.jaw
    };
    g.eye = Eye {
        at: 0.085,
        high: 0.275,
        half: 0.0125,
        iris: ink(220, 200, 120),
        ..g.eye
    };
    let (blue, sea) = (ink(16, 60, 130), ink(30, 150, 170));
    g.fins = super::NONE;
    g.fins[Slot::Dorsal as usize] = Some(fin(
        0.07,
        0.93,
        0.115,
        [0.75, 1.0, 0.86, 0.68, 0.45],
        [0.6, 0.8],
        (blue, sea),
    ));
    g.fins[Slot::Anal as usize] = Some(fin(
        0.52,
        0.93,
        0.055,
        [1.0, 0.8, 0.75, 0.7, 0.5],
        [0.6, 0.8],
        (ink(210, 200, 60), ink(240, 230, 130)),
    ));
    g.fins[Slot::Pectoral as usize] = Some(Fin {
        high: 0.20,
        ..fin(
            0.22,
            0.26,
            0.15,
            [1.0, 0.8, 0.55, 0.32, 0.2],
            [0.7, 1.35],
            (ink(120, 160, 90), ink(220, 220, 130)),
        )
    });
    g.fins[Slot::Pelvic as usize] = Some(Fin {
        high: 0.04,
        ..fin(
            0.24,
            0.28,
            0.13,
            [1.0, 0.8, 0.55, 0.35, 0.2],
            [0.8, 1.3],
            (blue, sea),
        )
    });
    g.tail = tail(
        0.26,
        [1.0, 0.74, 0.44, 0.28, 0.44, 0.74, 1.0],
        0.84,
        (ink(150, 170, 50), ink(240, 220, 60)),
    );
    g.coat = Coat {
        masked: 0.3,
        down: 0.25,
        up: -0.05,
        spots: ink(20, 110, 190),
        spot: 0.0064,
        strewn: 110.0,
        reach: -0.7,
        gloss: 1.0,
        ..coat(
            ink(14, 116, 120),
            ink(120, 180, 60),
            ink(250, 214, 50),
            ink(40, 130, 110),
        )
    };
    g.way = Way {
        day: [0.0, 40.0],
        night: [0.0, 40.0],
        shoals: 4.0,
        close: 1.6,
        hunts: 1.0,
        shy: 0.2,
        ..g.way
    };
    g
}

/// A parrotfish's build and a sheep's teeth, in convict's stripes.
fn sheepshead() -> Genes {
    let mut g = Stock::Parrotfish.made();
    g.long = 0.46;
    stout(&mut g, 1.16, 0.95);
    dye(&mut g, ink(60, 60, 58), ink(130, 130, 122));
    let silver = coat(
        ink(120, 124, 116),
        ink(190, 194, 184),
        ink(228, 230, 222),
        ink(140, 142, 132),
    );
    g.coat = bands(
        6.0,
        0.46,
        ink(28, 28, 30),
        Coat {
            scales: 0.030,
            gloss: 0.7,
            ..silver
        },
    );
    g.way.night = [2.0, 20.0];
    g.way.shoals = 3.0;
    g
}

/// The swordfish's bright cousin of warm blue water: a sail on its back, and
/// pale bars that light up when it hunts.
fn blue_marlin() -> Genes {
    let mut g = Stock::Swordfish.made();
    g.long = 2.6;
    g.rare.bill = 0.30;
    g.eye.half *= 0.6;
    g.fins[Slot::Dorsal as usize] = Some(fin(
        0.14,
        0.70,
        0.17,
        [1.0, 0.62, 0.42, 0.34, 0.26],
        [0.35, 0.95],
        (ink(16, 32, 110), ink(40, 80, 190)),
    ));
    g.fins[Slot::Pelvic as usize] = Some(Fin {
        high: 0.04,
        ..fin(
            0.26,
            0.28,
            0.14,
            [1.0, 0.6, 0.35, 0.2, 0.1],
            [0.9, 1.3],
            (ink(16, 32, 90), ink(40, 60, 130)),
        )
    });
    let deep = (ink(16, 30, 84), ink(44, 70, 140));
    (g.tail.root, g.tail.tip) = deep;
    let blue = coat(
        ink(12, 40, 128),
        ink(60, 110, 190),
        ink(232, 236, 238),
        ink(24, 44, 110),
    );
    g.coat = bands(
        8.0,
        0.20,
        ink(120, 180, 226),
        Coat {
            down: 0.10,
            up: -0.20,
            gloss: 1.0,
            ..blue
        },
    );
    g.way = Way {
        day: [0.0, 100.0],
        night: [0.0, 60.0],
        hours: Hours::Diurnal,
        ..g.way
    };
    g
}

/// The halibut's kin of the warm sand, as large as a plate, with blue rings.
fn peacock_flounder() -> Genes {
    let mut g = Stock::Halibut.made();
    g.long = 0.36;
    stout(&mut g, 1.10, 0.9);
    dye(&mut g, ink(150, 126, 90), ink(120, 150, 170));
    g.coat = Coat {
        spots: ink(170, 140, 100),
        spot: 0.021,
        strewn: 46.0,
        reach: -1.0,
        rings: 1.0,
        ring: ink(24, 120, 220),
        ..coat(
            ink(176, 148, 108),
            ink(186, 158, 118),
            ink(180, 154, 116),
            ink(170, 142, 104),
        )
    };
    g.way.day = [1.0, 40.0];
    g.way.night = [1.0, 40.0];
    g
}

/// A moray as thin as a ribbon, in blue and yellow; as a young one it is
/// black.
fn ribbon_eel() -> Genes {
    let mut g = Stock::Moray.made();
    g.long = 0.95;
    stout(&mut g, 0.52, 0.46);
    let (gold, light) = (ink(248, 206, 20), ink(255, 236, 120));
    dye(&mut g, gold, light);
    if let Some(f) = &mut g.fins[Slot::Dorsal as usize] {
        f.long = 0.030;
        f.from = 0.05;
    }
    g.jaw.long = 0.052;
    g.jaw.teeth = 0.0028;
    g.eye.at = 0.030;
    g.eye.half = 0.0045;
    g.coat = Coat {
        gloss: 0.6,
        ..coat(
            ink(14, 60, 220),
            ink(18, 84, 240),
            ink(30, 100, 236),
            ink(236, 196, 30),
        )
    };
    g.coat.masked = 0.35;
    g.way.waves = 1.7;
    g
}

/// An idol's cousin with stripes along it in blue and yellow, and a mask.
fn angelfish() -> Genes {
    let mut g = Stock::MoorishIdol.made();
    g.long = 0.30;
    for (k, by) in [
        1.5, 1.7, 1.45, 1.05, 0.88, 0.82, 0.86, 0.95, 1.1, 1.2, 1.1, 1.0,
    ]
    .into_iter()
    .enumerate()
    {
        g.trunk.back[k] *= by;
        g.trunk.belly[k] *= by;
    }
    let (gold, blue) = (ink(248, 190, 30), ink(30, 70, 190));
    g.fins[Slot::Dorsal as usize] = Some(fin(
        0.28,
        0.92,
        0.15,
        [0.35, 0.6, 0.85, 1.0, 0.7],
        [0.5, 0.9],
        (gold, blue),
    ));
    g.fins[Slot::Anal as usize] = Some(fin(
        0.50,
        0.92,
        0.15,
        [0.4, 0.7, 0.95, 1.0, 0.7],
        [0.5, 0.9],
        (blue, ink(120, 190, 240)),
    ));
    g.tail = tail(
        0.20,
        [0.85, 0.95, 1.0, 1.0, 1.0, 0.95, 0.85],
        0.52,
        (gold, gold),
    );
    g.eye.iris = ink(30, 26, 30);
    g.coat = Coat {
        masked: 1.0,
        stripes: 9.0,
        stripe: ink(250, 204, 40),
        gloss: 0.4,
        ..coat(
            ink(28, 62, 160),
            ink(36, 86, 196),
            ink(30, 60, 150),
            ink(110, 170, 210),
        )
    };
    g.way.shoals = 1.0;
    g.way.day = [2.0, 60.0];
    g.way.night = [2.0, 60.0];
    g
}

/// The bluefin of warm seas, thinner, with two long yellow sickles.
fn yellowfin_tuna() -> Genes {
    let mut g = Stock::BluefinTuna.made();
    g.long = 1.45;
    stout(&mut g, 0.90, 0.90);
    let (gold, light) = (ink(248, 200, 20), ink(255, 232, 90));
    for at in [Slot::DorsalTwo, Slot::Anal] {
        if let Some(f) = &mut g.fins[at as usize] {
            f.long = 0.30;
            (f.root, f.tip) = (gold, light);
        }
    }
    for at in [Slot::DorsalThree, Slot::AnalTwo] {
        if let Some(f) = &mut g.fins[at as usize] {
            (f.root, f.tip) = (gold, light);
        }
    }
    g.coat = Coat {
        down: 0.25,
        line: ink(250, 206, 40),
        lined: 0.9,
        gloss: 1.0,
        ..coat(
            ink(14, 34, 92),
            ink(150, 170, 178),
            ink(232, 236, 234),
            ink(40, 60, 104),
        )
    };
    g.way.shoals = 6.0;
    g.way.day = [0.0, 150.0];
    g.way.night = [0.0, 70.0];
    g
}

/// The puffer of the reefs of the other ocean: white stars on dark, and lines
/// round its belly. No spines to be seen.
fn white_spotted_puffer() -> Genes {
    let mut g = Stock::Puffer.made();
    g.long = 0.34;
    g.rare.spines = 0.0;
    dye(&mut g, ink(70, 74, 70), ink(180, 180, 150));
    g.coat = Coat {
        spots: ink(240, 242, 230),
        spot: 0.010,
        strewn: 170.0,
        reach: -0.35,
        gloss: 0.2,
        ..coat(
            ink(50, 62, 58),
            ink(84, 92, 82),
            ink(230, 230, 216),
            ink(58, 68, 62),
        )
    };
    g
}

/// As long as a finger. Orange mazes on blue, and it tastes foul.
fn mandarin() -> Genes {
    let mut g = Stock::Clownfish.made();
    g.long = 0.075;
    stout(&mut g, 0.66, 1.15);
    let (blue, flame) = (ink(10, 90, 200), ink(250, 110, 20));
    dye(&mut g, flame, blue);
    g.fins[Slot::Dorsal as usize] = Some(Fin {
        fringe: 0.4,
        ..fin(
            0.26,
            0.42,
            0.34,
            [1.0, 0.8, 0.6, 0.45, 0.3],
            [0.2, 0.8],
            (flame, blue),
        )
    });
    g.fins[Slot::Pelvic as usize] = Some(Fin {
        high: 0.10,
        stands: 0.4,
        ..fin(
            0.26,
            0.33,
            0.30,
            [0.8, 1.0, 1.0, 0.9, 0.7],
            [0.2, 1.2],
            (blue, flame),
        )
    });
    g.eye.high = 0.40;
    g.eye.iris = ink(220, 60, 30);
    g.coat = Coat {
        masked: 0.5,
        spots: ink(14, 150, 150),
        spot: 0.030,
        strewn: 40.0,
        reach: -0.7,
        rings: 1.0,
        ring: ink(250, 104, 14),
        gloss: 0.5,
        ..coat(
            ink(8, 70, 190),
            ink(10, 110, 200),
            ink(30, 170, 170),
            ink(16, 140, 160),
        )
    };
    g.way = Way {
        floor: 0.7,
        shoals: 2.0,
        ..g.way
    };
    g
}

/// The wels of a warm river: black above, a white band, and a tail like fire.
fn redtail_catfish() -> Genes {
    let mut g = Stock::Wels.made();
    g.long = 1.05;
    stout(&mut g, 1.25, 1.15);
    let fire = (ink(220, 60, 20), ink(250, 110, 40));
    g.fins[Slot::Anal as usize] = Some(fin(
        0.70,
        0.82,
        0.12,
        [1.0, 0.95, 0.8, 0.6, 0.4],
        [0.4, 1.0],
        fire,
    ));
    g.fins[Slot::Dorsal as usize] = Some(fin(
        0.32,
        0.42,
        0.17,
        [1.0, 0.9, 0.7, 0.5, 0.35],
        [0.4, 1.0],
        (ink(36, 32, 32), fire.1),
    ));
    g.tail = tail(0.20, [1.0, 0.88, 0.68, 0.58, 0.68, 0.88, 1.0], 0.66, fire);
    g.coat = Coat {
        masked: 0.5,
        down: 0.10,
        up: 0.10,
        spots: ink(30, 28, 28),
        spot: 0.008,
        strewn: 40.0,
        reach: 0.5,
        gloss: 0.5,
        ..coat(
            ink(40, 36, 36),
            ink(236, 232, 216),
            ink(240, 236, 224),
            ink(50, 46, 44),
        )
    };
    g
}
