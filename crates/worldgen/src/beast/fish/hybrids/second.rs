//! Ten whose parents are hybrids themselves.
//!
//! What is new in them is not a part. Each has something that neither parent
//! does, and that follows from what both are: whoever has a shield and
//! whoever keeps a home are, in one body, a home that swims. Those are habits
//! like all others (`habits.rs`), so they are handed down like all others;
//! what they come to is in `life/risen.rs`.

use super::climes::at_home;
use super::{Hybrid, Light};
use crate::beast::fish::climate::Place;
use crate::beast::fish::stock::ink;
use crate::beast::fish::{Coat, Fin, Genes, Glow, Rare, Slot, Tail, Way};
use crate::beast::nature::Hours;
use glam::Vec3;

fn dye(g: &mut Genes, root: Vec3, tip: Vec3) {
    for f in g.fins.iter_mut().flatten() {
        (f.root, f.tip) = (root, tip);
    }
    (g.tail.root, g.tail.tip) = (root, tip);
}

/// Whose child each is.
pub(super) fn parents(which: Hybrid) -> Option<[Hybrid; 2]> {
    use Hybrid as H;
    Some(match which {
        H::Choirling => [H::Glimmerling, H::Falsefin],
        H::Blightbell => [H::Cinderkraken, H::Thornlamp],
        H::Hearthshield => [H::Shieldcat, H::Emberlobe],
        H::Novaveil => [H::Veilmanta, H::Silkpod],
        H::Sunderling => [H::Ringserpent, H::Kelpwraith],
        H::Bellringer => [H::Thornlance, H::Moonray],
        H::Hoarmaw => [H::Thimblemaw, H::Rimewarden],
        H::Almsfin => [H::Fanlit, H::Floeveil],
        H::Steeplejaw => [H::Gallowneck, H::Oarlure],
        H::Gantlet => [H::Brinefox, H::Convictmaw],
        _ => return None,
    })
}

pub(super) fn genes(which: Hybrid) -> Option<Genes> {
    use Place::{Ice, Kelp, Open, Reef, Shelf};
    let [a, b] = parents(which)?.map(Hybrid::genes);
    Some(match which {
        Hybrid::Choirling => at_home(choirling(a, &b), 8.0, 27.0, Open),
        Hybrid::Blightbell => at_home(blightbell(a, &b), 10.0, 24.0, Shelf),
        Hybrid::Hearthshield => at_home(hearthshield(a, &b), 12.0, 30.0, Shelf),
        Hybrid::Novaveil => at_home(novaveil(a, &b), 16.0, 30.0, Open),
        Hybrid::Sunderling => at_home(sunderling(a, &b), 18.0, 31.0, Reef),
        Hybrid::Bellringer => at_home(bellringer(a, &b), 6.0, 22.0, Open),
        Hybrid::Hoarmaw => at_home(hoarmaw(a, &b), -1.8, 5.0, Ice),
        Hybrid::Almsfin => at_home(almsfin(a, &b), 3.0, 26.0, Shelf),
        Hybrid::Steeplejaw => at_home(steeplejaw(a, &b), 6.0, 18.0, Kelp),
        Hybrid::Gantlet => at_home(gantlet(a, &b), 4.0, 19.0, Open),
        _ => return None,
    })
}

/// Sparks that keep in step, and the wish to pass for another: together they
/// pass for something large.
fn choirling(mut g: Genes, other: &Genes) -> Genes {
    g.long = 0.13;
    g.coat = Coat {
        back: ink(44, 30, 78),
        flank: ink(150, 120, 196),
        belly: ink(232, 214, 236),
        head: ink(70, 46, 110),
        gloss: other.coat.gloss,
        ..g.coat
    };
    dye(&mut g, ink(60, 34, 110), ink(240, 190, 120));
    g.glow = Some(Glow {
        ink: Vec3::new(1.0, 0.72, 0.28),
        rows: 13.0,
        veins: 0.45,
        beat: 0.4,
        ebbs: 0.5,
        ..Light::Lanternfish.glow()
    });
    g.way = Way {
        day: [10.0, 120.0],
        night: [5.0, 90.0],
        balls: 1.0,
        lines: 1.0,
        hours: Hours::Diurnal,
        ..g.way
    };
    g
}

/// Ink on one side, poison on the other.
fn blightbell(mut g: Genes, other: &Genes) -> Genes {
    g.long = 0.70;
    g.rare = Rare {
        spines: 0.050,
        ..g.rare
    };
    g.coat = Coat {
        back: ink(58, 30, 70),
        flank: ink(126, 96, 46),
        belly: ink(206, 190, 96),
        head: ink(80, 40, 84),
        spots: ink(214, 220, 70),
        spot: 0.016,
        strewn: 44.0,
        reach: -0.8,
        rings: 1.0,
        ring: ink(44, 20, 56),
        ..g.coat
    };
    dye(&mut g, ink(70, 30, 84), ink(206, 200, 70));
    g.eye.iris = other.eye.iris;
    g.glow = Some(Glow {
        ink: Vec3::new(0.80, 1.0, 0.12),
        lamp: 0.020,
        veins: 0.5,
        strewn: 40.0,
        ..Light::FireflySquid.glow()
    });
    g
}

/// A shield, and lobes like curtains under its edge.
fn hearthshield(mut g: Genes, other: &Genes) -> Genes {
    g.long = 1.35;
    g.rare.lobes = 0.20;
    for v in g.trunk.side.iter_mut().take(7) {
        *v *= 1.25;
    }
    g.coat = Coat {
        back: ink(96, 50, 34),
        flank: ink(206, 104, 50),
        belly: ink(246, 222, 190),
        head: ink(120, 66, 44),
        bands: 5.0,
        banded: 0.35,
        band: ink(240, 226, 204),
        ..g.coat
    };
    dye(&mut g, ink(170, 70, 34), ink(250, 200, 130));
    g.glow = other.glow.map(|l| Glow { veins: 0.9, ..l });
    // It turns over the ground for what it eats, and is afraid of nobody.
    g.way = Way {
        hunts: 0.0,
        shy: 0.0,
        shoals: 1.0,
        floor: 0.55,
        day: [5.0, 80.0],
        night: [5.0, 80.0],
        hours: Hours::Diurnal,
        ..g.way
    };
    g
}

/// All of a firefly squid's light, on as much cloth as there is.
fn novaveil(mut g: Genes, other: &Genes) -> Genes {
    g.long = 0.60;
    g.coat = Coat {
        back: ink(16, 20, 52),
        flank: ink(40, 50, 110),
        belly: ink(214, 224, 246),
        head: ink(20, 24, 60),
        gloss: other.coat.gloss,
        ..g.coat
    };
    dye(&mut g, ink(20, 24, 70), ink(150, 220, 250));
    g.glow = Some(Glow {
        ink: Vec3::new(0.35, 0.75, 1.0),
        strewn: 60.0,
        veins: 1.0,
        lamp: 0.0,
        ..Light::FireflySquid.glow()
    });
    g.way = Way {
        shoals: 3.0,
        shy: 0.8,
        day: [20.0, 150.0],
        night: [2.0, 60.0],
        ..g.way
    };
    g
}

/// A ribbon that is half its own bait.
fn sunderling(mut g: Genes, other: &Genes) -> Genes {
    g.long = 1.45;
    g.rare.tags = 0.030;
    if let Some(f) = &mut g.fins[Slot::Dorsal as usize] {
        (f.long, f.fringe) = (0.085, 0.5);
    }
    // The half that is to be looked at is the one it can spare.
    g.coat = Coat {
        back: ink(28, 34, 44),
        flank: ink(70, 84, 96),
        belly: ink(190, 200, 200),
        head: ink(36, 40, 52),
        masked: 0.5,
        stripes: 0.0,
        bands: 11.0,
        banded: 0.5,
        band: ink(232, 40, 70),
        scales: 0.0,
        ..other.coat
    };
    dye(&mut g, ink(170, 24, 60), ink(255, 150, 60));
    g.glow = Some(Glow {
        ink: Vec3::new(1.0, 0.24, 0.30),
        veins: 0.6,
        ..Light::SeaPen.glow()
    });
    g.way.shy = 0.6;
    g
}

/// Two that gulp air, one that goes round and round.
fn bellringer(mut g: Genes, other: &Genes) -> Genes {
    g.long = 2.9;
    g.trunk = g.trunk.mixed(&other.trunk, 0.30);
    g.rare = Rare {
        bill: 0.20,
        scutes: 0.026,
        ..g.rare
    };
    g.fins[Slot::Pectoral as usize] =
        other.fins[Slot::Pectoral as usize].map(|f| Fin { long: 0.34, ..f });
    g.coat = Coat {
        back: ink(52, 76, 92),
        flank: ink(150, 176, 184),
        belly: ink(240, 240, 226),
        head: ink(66, 92, 108),
        spots: ink(230, 236, 230),
        spot: 0.007,
        strewn: 90.0,
        ..g.coat
    };
    dye(&mut g, ink(50, 72, 90), ink(206, 222, 224));
    g.glow = other.glow;
    g.way = Way {
        day: [10.0, 160.0],
        night: [5.0, 120.0],
        hours: Hours::Diurnal,
        ..g.way
    };
    g
}

/// A mouth in a ball of ice.
fn hoarmaw(mut g: Genes, other: &Genes) -> Genes {
    g.long = 1.25;
    g.rare = Rare {
        spines: 0.060,
        puffs: 0.35,
        lure: 0.0,
        ..g.rare
    };
    g.coat = Coat {
        spots: ink(236, 246, 250),
        spot: 0.012,
        strewn: 50.0,
        ..other.coat
    };
    dye(&mut g, ink(110, 140, 170), ink(236, 246, 252));
    g.eye.iris = ink(170, 240, 255);
    g.glow = Some(Glow {
        ink: Vec3::new(0.45, 0.90, 1.0),
        veins: 0.7,
        strewn: 30.0,
        ..Light::SeaPen.glow()
    });
    g.way = Way {
        hunts: 0.9,
        shy: 0.1,
        shoals: 1.0,
        day: [0.0, 120.0],
        night: [0.0, 120.0],
        hours: Hours::Cathemeral,
        ..g.way
    };
    g
}

/// A nurse in white and gold.
fn almsfin(mut g: Genes, other: &Genes) -> Genes {
    g.long = 0.24;
    g.tail = Tail {
        long: 0.42,
        ..other.tail
    };
    g.coat = Coat {
        back: ink(214, 170, 60),
        flank: ink(246, 240, 226),
        belly: ink(252, 250, 244),
        head: ink(236, 200, 96),
        band: ink(40, 96, 110),
        ..g.coat
    };
    dye(&mut g, ink(222, 170, 60), ink(252, 250, 240));
    g.glow = Some(Glow {
        ink: Vec3::new(1.0, 0.90, 0.55),
        veins: 0.8,
        ..Light::CombJelly.glow()
    });
    g.way = Way {
        hunts: 0.0,
        shy: 0.3,
        shoals: 3.0,
        day: [5.0, 120.0],
        night: [5.0, 120.0],
        hours: Hours::Diurnal,
        ..g.way
    };
    g
}

/// A neck that stands still, and a lamp above it like a berry in the weed.
fn steeplejaw(mut g: Genes, other: &Genes) -> Genes {
    g.long = 3.0;
    g.rare = Rare {
        lure: 0.13,
        tags: 0.030,
        ..g.rare
    };
    g.coat = Coat {
        back: ink(62, 66, 26),
        flank: ink(104, 100, 40),
        belly: ink(158, 140, 70),
        head: ink(70, 70, 28),
        spots: ink(40, 40, 18),
        spot: 0.010,
        strewn: 60.0,
        ..g.coat
    };
    g.fins[Slot::Dorsal as usize] =
        other.fins[Slot::Dorsal as usize].map(|f| Fin { long: 0.05, ..f });
    dye(&mut g, ink(66, 66, 24), ink(150, 136, 56));
    g.glow = Some(Glow {
        ink: Vec3::new(1.0, 0.66, 0.20),
        lamp: 0.012,
        ..Light::Angler.glow()
    });
    g.way = Way {
        day: [5.0, 90.0],
        night: [5.0, 90.0],
        floor: 0.3,
        hours: Hours::Cathemeral,
        ..g.way
    };
    g
}

/// One of four, always.
fn gantlet(mut g: Genes, other: &Genes) -> Genes {
    g.long = 1.25;
    g.trunk = g.trunk.mixed(&other.trunk, 0.45);
    g.jaw = other.jaw;
    g.coat = Coat {
        back: ink(26, 26, 32),
        flank: ink(170, 164, 156),
        belly: ink(236, 232, 224),
        head: ink(150, 22, 26),
        masked: 1.0,
        bands: 9.0,
        banded: 0.42,
        band: ink(24, 24, 30),
        ..other.coat
    };
    dye(&mut g, ink(40, 16, 20), ink(190, 34, 34));
    g.way = Way {
        shoals: 4.0,
        close: 2.4,
        day: [10.0, 120.0],
        night: [5.0, 90.0],
        hours: Hours::Diurnal,
        ..g.way
    };
    g
}
