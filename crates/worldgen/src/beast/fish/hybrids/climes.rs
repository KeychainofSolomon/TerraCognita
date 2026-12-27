//! Thirteen of the climates: two or three for each, in the patterns of what
//! else lives there. The last three are kin of older hybrids in another sea.

use super::{Hybrid, Light};
use crate::beast::fish::climate::{Place, from_to};
use crate::beast::fish::stock::ink;
use crate::beast::fish::{Coat, Fin, Genes, Glow, Jaw, Rare, Slot, Stock, Tail, Way};
use crate::beast::nature::Hours;
use glam::Vec3;

fn dye(g: &mut Genes, root: Vec3, tip: Vec3) {
    for f in g.fins.iter_mut().flatten() {
        (f.root, f.tip) = (root, tip);
    }
    (g.tail.root, g.tail.tip) = (root, tip);
}

fn fin(s: Stock, at: Slot) -> Option<Fin> {
    s.genes().fins[at as usize]
}

/// At home from so cold to so warm, in such a place.
pub(super) fn at_home(g: Genes, least: f32, most: f32, place: Place) -> Genes {
    Genes {
        way: Way {
            warmth: from_to(least, most),
            place,
            ..g.way
        },
        ..g
    }
}

pub(super) fn genes(which: Hybrid) -> Option<Genes> {
    use Place::{Ice, Kelp, Open, Reef, Shelf};
    Some(match which {
        Hybrid::Rimewarden => at_home(rimewarden(), -1.8, 4.0, Ice),
        Hybrid::Floeveil => at_home(floeveil(), -1.8, 6.0, Ice),
        Hybrid::Brinefox => at_home(brinefox(), 2.0, 13.0, Open),
        Hybrid::Kelpwraith => at_home(kelpwraith(), 4.0, 16.0, Kelp),
        Hybrid::Saddleray => at_home(saddleray(), 11.0, 23.0, Kelp),
        Hybrid::Cinderkraken => at_home(cinderkraken(), 10.0, 22.0, Kelp),
        Hybrid::Gildlance => at_home(gildlance(), 19.0, 30.0, Open),
        Hybrid::Convictmaw => at_home(convictmaw(), 18.0, 28.0, Shelf),
        Hybrid::Mazequid => at_home(mazequid(), 24.0, 31.0, Reef),
        Hybrid::Ringserpent => at_home(ringserpent(), 23.0, 31.0, Reef),
        Hybrid::RimeLacewalker => at_home(rime_lacewalker(), -1.8, 5.0, Shelf),
        Hybrid::KelpWhorlpike => at_home(kelp_whorlpike(), 5.0, 17.0, Kelp),
        Hybrid::ReefHammerjaw => at_home(reef_hammerjaw(), 22.0, 31.0, Reef),
        _ => return None,
    })
}

/// A body like a log of dirty ice, that has light under it.
fn rimewarden() -> Genes {
    let mut g = Stock::GreenlandShark.genes();
    let ice = Stock::Icefish.genes();
    g.long = 3.4;
    g.coat = Coat {
        bands: 6.0,
        banded: 0.30,
        band: ink(56, 66, 92),
        strewn: 0.0,
        back: ink(120, 142, 160),
        flank: ink(180, 200, 212),
        belly: ink(228, 236, 238),
        head: ink(140, 160, 176),
        ..ice.coat
    };
    g.eye.iris = ink(190, 230, 240);
    dye(&mut g, ink(96, 114, 136), ink(200, 220, 230));
    g.glow = Some(Glow {
        ink: Vec3::new(0.35, 0.85, 1.0),
        rows: 20.0,
        ..Light::Lanternfish.glow()
    });
    g.way = Way {
        day: [0.0, 60.0],
        night: [0.0, 60.0],
        floor: 0.0,
        ..g.way
    };
    g
}

/// A char in veils with white edges, and waves of light along it.
fn floeveil() -> Genes {
    let mut g = Stock::ArcticChar.genes();
    let veil = Stock::FightingFish.genes();
    g.long = 0.40;
    g.tail = Tail {
        long: 0.46,
        spread: 1.0,
        ..veil.tail
    };
    g.fins[Slot::Dorsal as usize] =
        veil.fins[Slot::Dorsal as usize].map(|f| Fin { long: 0.24, ..f });
    g.fins[Slot::Anal as usize] = veil.fins[Slot::Anal as usize].map(|f| Fin { long: 0.24, ..f });
    dye(&mut g, ink(206, 60, 40), ink(244, 246, 248));
    g.glow = Some(Glow {
        ink: Vec3::new(0.60, 0.80, 1.0),
        ..Light::CombJelly.glow()
    });
    g.way.shoals = 3.0;
    g
}

/// A small quick shark with the eyes and the spines of a redfish.
fn brinefox() -> Genes {
    let mut g = Stock::Porbeagle.genes();
    let red = Stock::Redfish.genes();
    g.long = 1.1;
    g.eye.half = 0.021;
    g.eye.iris = red.eye.iris;
    g.fins[Slot::Dorsal as usize] = red.fins[Slot::Dorsal as usize].map(|f| Fin {
        from: 0.30,
        to: 0.62,
        long: 0.14,
        fringe: 0.5,
        ..f
    });
    dye(&mut g, ink(150, 30, 26), ink(236, 120, 80));
    g.coat = Coat {
        back: ink(150, 30, 26),
        flank: ink(206, 84, 56),
        belly: ink(240, 226, 214),
        head: ink(120, 26, 28),
        ..g.coat
    };
    g.way.shoals = 3.0;
    g
}

/// It looks like a torn leaf of kelp until it opens its mouth.
fn kelpwraith() -> Genes {
    let mut g = Stock::WolfEel.genes();
    g.long = 1.35;
    g.rare = Rare {
        tags: 0.055,
        scutes: 0.020,
        ..g.rare
    };
    if let Some(f) = &mut g.fins[Slot::Dorsal as usize] {
        (f.long, f.fringe) = (0.095, 0.55);
    }
    if let Some(f) = &mut g.fins[Slot::Anal as usize] {
        (f.long, f.fringe) = (0.070, 0.55);
    }
    dye(&mut g, ink(82, 70, 24), ink(168, 142, 52));
    g.coat = Coat {
        back: ink(86, 78, 30),
        flank: ink(130, 112, 42),
        belly: ink(176, 156, 84),
        head: ink(96, 84, 34),
        spots: ink(48, 40, 16),
        ring: ink(206, 180, 84),
        strewn: 56.0,
        ..g.coat
    };
    g.glow = Some(Glow {
        ink: Vec3::new(0.75, 1.0, 0.25),
        veins: 0.35,
        ..Light::SeaPen.glow()
    });
    g
}

/// A manta in the saddles of a leopard shark.
fn saddleray() -> Genes {
    let mut g = Stock::Manta.genes();
    let cat = Stock::LeopardShark.genes().coat;
    g.long = 0.95;
    g.coat = Coat { bands: 5.0, ..cat };
    dye(&mut g, ink(150, 138, 118), ink(74, 62, 54));
    g.fins[Slot::Dorsal as usize] = fin(Stock::LeopardShark, Slot::DorsalTwo);
    g.way.floor = 0.4;
    g.way.shoals = 2.0;
    g
}

/// A squid the colour of a garibaldi, that flashes, and has spots on its
/// arms' roots as if burnt.
fn cinderkraken() -> Genes {
    let mut g = Stock::HumboldtSquid.genes();
    let damsel = Stock::Garibaldi.genes().coat;
    g.long = 0.60;
    g.coat = Coat {
        spots: ink(50, 34, 30),
        spot: 0.015,
        strewn: 60.0,
        reach: -0.6,
        scales: 0.0,
        ..damsel
    };
    dye(&mut g, ink(226, 84, 12), ink(255, 190, 90));
    if let Some(flash) = &mut g.glow {
        flash.ink = Vec3::new(1.0, 0.42, 0.10);
    }
    g.way.day = [20.0, 120.0];
    g.way.night = [2.0, 60.0];
    g.way.hours = Hours::Crepuscular;
    g
}

/// A marlin of gold.
fn gildlance() -> Genes {
    let mut g = Stock::BlueMarlin.genes();
    let gold = Stock::MahiMahi.genes();
    g.long = 1.9;
    g.trunk = gold.trunk.mixed(&g.trunk, 0.55);
    g.fins[Slot::Dorsal as usize] = gold.fins[Slot::Dorsal as usize].map(|f| Fin {
        long: 0.18,
        from: 0.12,
        ..f
    });
    g.coat = Coat {
        bands: 7.0,
        banded: 0.22,
        band: ink(20, 96, 170),
        ..gold.coat
    };
    (g.tail.root, g.tail.tip) = (gold.tail.root, gold.tail.tip);
    g.way.shoals = 2.0;
    g
}

/// A barracuda in convict's stripes, with blue rings where those end.
fn convictmaw() -> Genes {
    let mut g = Stock::Barracuda.genes();
    let bars = Stock::Sheepshead.genes().coat;
    g.long = 1.3;
    g.coat = Coat {
        bands: 8.0,
        spots: ink(180, 190, 170),
        spot: 0.013,
        strewn: 22.0,
        reach: -0.5,
        rings: 1.0,
        ring: ink(24, 120, 220),
        scales: 0.011,
        ..bars
    };
    dye(&mut g, ink(36, 38, 44), ink(60, 130, 190));
    g
}

/// As long as a hand, all in orange mazes; whoever bites it is sorry.
fn mazequid() -> Genes {
    let mut g = Stock::GiantSquid.genes();
    let maze = Stock::Mandarin.genes().coat;
    g.long = 0.13;
    g.rare.arms = 0.55;
    if let Some(f) = &mut g.fins[Slot::Pectoral as usize] {
        (f.from, f.long, f.veil) = (0.30, 0.24, 0.4);
        (f.root, f.tip) = (ink(250, 110, 20), ink(10, 90, 200));
    }
    g.coat = maze;
    g.eye.iris = ink(240, 200, 60);
    g.way = Way {
        shoals: 6.0,
        close: 1.5,
        day: [1.0, 30.0],
        night: [1.0, 30.0],
        hunts: 0.2,
        shy: 0.7,
        hours: Hours::Diurnal,
        ..g.way
    };
    g
}

/// Two metres of ribbon in an angelfish's stripes, with a crest like a flame.
fn ringserpent() -> Genes {
    let mut g = Stock::RibbonEel.genes();
    let angel = Stock::Angelfish.genes().coat;
    g.long = 1.8;
    for v in g.trunk.back.iter_mut().chain(&mut g.trunk.belly) {
        *v *= 1.35;
    }
    g.jaw = Jaw {
        long: 0.060,
        teeth: 0.0055,
        ..Stock::Moray.genes().jaw
    };
    g.fins[Slot::DorsalTwo as usize] = fin(Stock::Mandarin, Slot::Dorsal).map(|f| Fin {
        from: 0.055,
        to: 0.13,
        long: 0.13,
        ..f
    });
    g.coat = Coat {
        stripes: 3.0,
        masked: 0.8,
        head: ink(244, 120, 20),
        ..angel
    };
    dye(&mut g, ink(250, 120, 20), ink(40, 110, 230));
    g
}

/// The walker on lace, where there is ice: glass, bars like shadows, and
/// white edges.
fn rime_lacewalker() -> Genes {
    let mut g = Hybrid::Lacewalker.genes();
    let ice = Stock::Icefish.genes();
    g.long = 0.70;
    g.coat = Coat {
        spots: ink(70, 90, 130),
        spot: 0.010,
        strewn: 30.0,
        ..ice.coat
    };
    dye(&mut g, ink(70, 104, 150), ink(236, 244, 248));
    g.eye.iris = ink(150, 220, 240);
    g.glow = Some(Glow {
        ink: Vec3::new(0.30, 0.75, 1.0),
        strewn: 0.0,
        ..Light::SeaPen.glow()
    });
    g
}

/// The pike with the saw, among kelp instead of reeds: gold and brown, in a
/// muskellunge's bars.
fn kelp_whorlpike() -> Genes {
    let mut g = Hybrid::Whorlpike.genes();
    let bars = Stock::Muskellunge.genes().coat;
    g.long = 1.4;
    g.coat = Coat {
        back: ink(104, 82, 28),
        flank: ink(190, 150, 60),
        belly: ink(236, 218, 160),
        head: ink(112, 88, 34),
        band: ink(60, 42, 18),
        ..bars
    };
    dye(&mut g, ink(96, 72, 26), ink(214, 170, 70));
    g.way.day = [2.0, 60.0];
    g.way.night = [2.0, 40.0];
    g
}

/// The blades under the hammer, dressed for a reef.
fn reef_hammerjaw() -> Genes {
    let mut g = Hybrid::Hammerjaw.genes();
    g.long = 2.2;
    g.coat = Coat {
        back: ink(10, 80, 150),
        flank: ink(20, 130, 170),
        belly: ink(220, 230, 214),
        head: ink(250, 130, 30),
        masked: 0.9,
        spots: ink(250, 210, 60),
        spot: 0.013,
        strewn: 90.0,
        reach: -0.6,
        rings: 1.0,
        ring: ink(10, 50, 120),
        ..g.coat
    };
    dye(&mut g, ink(10, 80, 160), ink(250, 150, 40));
    g
}
