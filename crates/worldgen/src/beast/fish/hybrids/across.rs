//! Twelve more, whose parents never met: beasts of dead seas, of this one and
//! of rivers in one body.

use super::{Hybrid, Light};
use crate::beast::fish::climate::from_to;
use crate::beast::fish::stock::ink;
use crate::beast::fish::{Coat, Fin, Genes, Glow, Jaw, Rare, Slot, Stock, Tail, Way};
use crate::beast::nature::Hours;
use glam::Vec3;

fn fin(s: Stock, at: Slot) -> Option<Fin> {
    s.genes().fins[at as usize]
}

/// All fins and the tail in two inks.
fn dye(g: &mut Genes, root: Vec3, tip: Vec3) {
    for f in g.fins.iter_mut().flatten() {
        (f.root, f.tip) = (root, tip);
    }
    (g.tail.root, g.tail.tip) = (root, tip);
}

pub(super) fn genes(which: Hybrid) -> Option<Genes> {
    Some(match which {
        Hybrid::Emberlobe => emberlobe(),
        Hybrid::Fanlit => fanlit(),
        Hybrid::Hornbox => hornbox(),
        Hybrid::Whorlpike => whorlpike(),
        Hybrid::Veilmanta => veilmanta(),
        Hybrid::Shieldcat => shieldcat(),
        Hybrid::Oarlure => oarlure(),
        Hybrid::Lacewalker => lacewalker(),
        Hybrid::Gallowneck => gallowneck(),
        Hybrid::Hammerjaw => hammerjaw(),
        Hybrid::Thornlance => thornlance(),
        Hybrid::Palanquin => palanquin(),
        _ => return None,
    })
}

/// The rowing lobes of the first hunter in the dress of a clownfish.
fn emberlobe() -> Genes {
    let mut g = Stock::Anomalocaris.genes();
    let clown = Stock::Clownfish.genes();
    g.long = 0.16;
    g.coat = Coat {
        bands: 4.0,
        ..clown.coat
    };
    g.rare.claws = 0.22;
    g.rare.lobes = 0.26;
    g.tail.root = clown.tail.root;
    g.tail.tip = ink(250, 220, 180);
    g.glow = Some(Glow {
        ink: Vec3::new(1.0, 0.46, 0.10),
        ..Light::SeaPen.glow()
    });
    g.way = Way {
        shoals: 6.0,
        close: 1.8,
        hunts: 0.4,
        shy: 0.6,
        hours: Hours::Nocturnal,
        ..g.way
    };
    g
}

/// An idol with the fans of a lionfish and lanterns in rows.
fn fanlit() -> Genes {
    let mut g = Stock::MoorishIdol.genes();
    let fan = fin(Stock::Lionfish, Slot::Pectoral);
    let (dark, pale) = (ink(24, 30, 60), ink(130, 190, 220));
    g.long = 0.17;
    g.fins[Slot::Pectoral as usize] = fan.map(|f| Fin { long: 0.62, ..f });
    dye(&mut g, dark, pale);
    g.coat = Coat {
        back: ink(28, 40, 84),
        flank: ink(120, 160, 190),
        belly: ink(200, 220, 226),
        head: ink(150, 180, 200),
        band: ink(16, 16, 34),
        gloss: 0.8,
        ..g.coat
    };
    g.glow = Some(Glow {
        veins: 0.5,
        ..Light::Lanternfish.glow()
    });
    g.way = Way {
        warmth: from_to(9.0, 30.0),
        day: [200.0, 500.0],
        night: [30.0, 150.0],
        hours: Hours::Nocturnal,
        ..g.way
    };
    g
}

/// A box with horns that carries a brush on its back.
fn hornbox() -> Genes {
    let mut g = Stock::Cowfish.genes();
    let brush = Stock::Stethacanthus.genes().rare.anvil;
    g.long = 0.24;
    g.rare.anvil = 1.35 * brush;
    g.rare.horns = 0.15;
    g.coat = Coat {
        back: ink(92, 54, 96),
        flank: ink(150, 92, 120),
        belly: ink(220, 180, 170),
        head: ink(110, 66, 104),
        spots: ink(236, 200, 120),
        ..g.coat
    };
    dye(&mut g, ink(84, 44, 84), ink(220, 150, 130));
    g
}

/// A pike with a spiral of teeth.
fn whorlpike() -> Genes {
    let mut g = Stock::Pike.genes();
    let old = Stock::Helicoprion.genes();
    g.long = 1.15;
    g.jaw = Jaw {
        long: 0.13,
        whorl: 0.046,
        ..g.jaw
    };
    // It takes a deeper chin than a pike has to hold that.
    for (v, by) in g.trunk.belly.iter_mut().zip([0.9, 1.5, 1.5, 1.25, 1.08]) {
        *v *= by;
    }
    g.rare.bill = 0.05;
    g.coat = Coat {
        back: ink(40, 44, 40),
        flank: ink(84, 92, 70),
        spots: old.coat.spots,
        ..g.coat
    };
    dye(&mut g, ink(60, 30, 30), ink(170, 70, 44));
    g.way = Way {
        day: [5.0, 60.0],
        night: [0.0, 40.0],
        ..g.way
    };
    g
}

/// Wings of silk.
fn veilmanta() -> Genes {
    let mut g = Stock::Manta.genes();
    let veil = Stock::FightingFish.genes();
    let (deep, thin) = (ink(70, 14, 40), ink(226, 150, 176));
    g.long = 0.85;
    if let Some(wing) = &mut g.fins[Slot::Pectoral as usize] {
        wing.veil = 0.6;
        wing.fringe = 0.07;
        wing.long = 0.80;
    }
    g.tail = Tail {
        long: 0.55,
        spread: 0.45,
        ..veil.tail
    };
    dye(&mut g, deep, thin);
    g.coat = Coat {
        back: ink(60, 16, 44),
        flank: ink(110, 30, 60),
        belly: ink(236, 206, 210),
        head: ink(70, 18, 46),
        ..g.coat
    };
    g.glow = Some(Glow {
        ink: Vec3::new(1.0, 0.20, 0.52),
        band: 0.0,
        ..Light::CombJelly.glow()
    });
    g.way.night = [2.0, 60.0];
    g
}

/// A wels in the shield of a fish without jaws.
fn shieldcat() -> Genes {
    let mut g = Stock::Cephalaspis.genes();
    let wels = Stock::Wels.genes();
    g.long = 0.90;
    g.jaw = wels.jaw;
    g.rare.whiskers = 0.34;
    g.rare.horns = -0.17;
    g.fins[Slot::Anal as usize] = wels.fins[Slot::Anal as usize];
    g.tail = Tail {
        long: 0.12,
        ..wels.tail
    };
    g.coat = Coat {
        back: ink(66, 60, 50),
        flank: ink(116, 100, 74),
        belly: ink(200, 186, 150),
        head: ink(84, 74, 58),
        ..g.coat
    };
    dye(&mut g, ink(60, 46, 36), ink(150, 110, 70));
    g.way = Way {
        hunts: 0.75,
        shy: 0.15,
        shoals: 1.0,
        day: [5.0, 90.0],
        night: [2.0, 90.0],
        hours: Hours::Nocturnal,
        ..g.way
    };
    g
}

/// A ribbon with a lamp before its mouth.
fn oarlure() -> Genes {
    let mut g = Stock::Oarfish.genes();
    let teeth = Stock::FrilledShark.genes().jaw;
    g.long = 1.25;
    for v in g.trunk.back.iter_mut().chain(&mut g.trunk.belly) {
        *v *= 1.45;
    }
    for v in &mut g.trunk.side {
        *v *= 1.6;
    }
    g.jaw = Jaw {
        long: 0.060,
        line: 0.10,
        teeth: 0.013,
        lips: 0.003,
        ..teeth
    };
    g.eye.at = 0.052;
    g.eye.half = 0.0085;
    g.rare.lure = 0.17;
    g.coat = Coat {
        back: ink(20, 20, 30),
        flank: ink(56, 56, 80),
        belly: ink(110, 110, 130),
        head: ink(26, 24, 36),
        spots: ink(120, 150, 180),
        ..g.coat
    };
    dye(&mut g, ink(30, 40, 90), ink(80, 170, 210));
    g.glow = Some(Glow {
        veins: 0.7,
        lamp: 0.020,
        ink: Vec3::new(0.16, 0.72, 1.0),
        ..Light::Angler.glow()
    });
    g.way = Way {
        hunts: 0.8,
        shy: 0.1,
        hours: Hours::Nocturnal,
        ..g.way
    };
    g
}

/// It walks over the ground on the spined fans of a lionfish.
fn lacewalker() -> Genes {
    let mut g = Stock::Tiktaalik.genes();
    let (blood, milk) = (ink(132, 30, 30), ink(236, 216, 196));
    let fan = |long: f32, to: Slot| {
        let limb = fin(Stock::Tiktaalik, to)?;
        fin(Stock::Lionfish, Slot::Pectoral).map(|f| Fin {
            from: limb.from - 0.02,
            to: limb.to + 0.02,
            long,
            high: limb.high,
            stands: 0.30,
            ..f
        })
    };
    g.long = 0.95;
    g.fins[Slot::Pectoral as usize] = fan(0.36, Slot::Pectoral);
    g.fins[Slot::Pelvic as usize] = fan(0.24, Slot::Pelvic);
    g.fins[Slot::Dorsal as usize] = fin(Stock::Lionfish, Slot::Dorsal).map(|f| Fin {
        from: 0.27,
        to: 0.80,
        long: 0.11,
        ..f
    });
    g.tail = Tail {
        long: 0.24,
        fringe: 0.45,
        ..g.tail
    };
    dye(&mut g, blood, milk);
    g.eye.iris = ink(236, 190, 60);
    g.coat = Coat {
        back: ink(150, 52, 40),
        flank: ink(214, 176, 146),
        belly: ink(240, 226, 208),
        head: ink(140, 46, 38),
        spots: ink(84, 20, 22),
        bands: 7.0,
        banded: 0.45,
        band: ink(110, 26, 26),
        ..g.coat
    };
    g.glow = Some(Glow {
        ink: Vec3::new(1.0, 0.42, 0.16),
        strewn: 0.0,
        ..Light::SeaPen.glow()
    });
    g.way = Way {
        floor: 0.85,
        day: [5.0, 90.0],
        night: [2.0, 90.0],
        hours: Hours::Nocturnal,
        ..g.way
    };
    g
}

/// A mouth full of tridents at the end of seven metres of neck.
fn gallowneck() -> Genes {
    let mut g = Stock::Elasmosaurus.genes();
    let old = Stock::FrilledShark.genes();
    g.long = 7.0;
    // Its head is larger than the real one's was, to hold that jaw.
    for side in [&mut g.trunk.back, &mut g.trunk.belly, &mut g.trunk.side] {
        for (v, by) in side.iter_mut().zip([1.7, 1.7, 1.55, 1.25]) {
            *v *= by;
        }
    }
    g.jaw = Jaw {
        long: 0.070,
        line: -0.05,
        teeth: 0.0100,
        lips: 0.002,
        ..old.jaw
    };
    g.eye.at = 0.052;
    g.eye.half = 0.0070;
    g.eye.iris = ink(230, 60, 40);
    g.coat = Coat {
        back: ink(30, 24, 30),
        flank: ink(66, 52, 58),
        belly: ink(130, 110, 106),
        head: ink(48, 30, 34),
        lined: 0.0,
        ..g.coat
    };
    dye(&mut g, ink(34, 26, 32), ink(90, 66, 70));
    g.glow = Some(Glow {
        ink: Vec3::new(1.0, 0.10, 0.045),
        lamp: 0.0,
        band: 0.0,
        rows: 24.0,
        ..Light::Dragonfish.glow()
    });
    g.way = Way {
        day: [200.0, 700.0],
        night: [20.0, 250.0],
        hunts: 1.0,
        shy: 0.0,
        hours: Hours::Nocturnal,
        ..g.way
    };
    g
}

/// The blades of the armoured one under the brow of a hammerhead.
fn hammerjaw() -> Genes {
    let mut g = Stock::Dunkleosteus.genes();
    let hammer = Stock::Hammerhead.genes();
    g.long = 3.1;
    g.rare.hammer = 0.31;
    g.fins[Slot::Dorsal as usize] = hammer.fins[Slot::Dorsal as usize];
    g.tail = hammer.tail;
    g.coat = Coat {
        back: ink(74, 60, 52),
        flank: ink(120, 98, 80),
        belly: ink(204, 188, 164),
        head: ink(110, 84, 64),
        ..g.coat
    };
    dye(&mut g, ink(64, 50, 46), ink(120, 96, 80));
    g
}

/// A sword, five rows of thorns, and four paddles.
fn thornlance() -> Genes {
    let mut g = Stock::Sturgeon.genes();
    let old = Stock::Tylosaurus.genes();
    g.long = 3.6;
    g.rare = Rare {
        bill: 0.42,
        scutes: 0.038,
        ..Rare::default()
    };
    for at in [Slot::Pectoral, Slot::Pelvic] {
        g.fins[at as usize] = old.fins[at as usize].map(|f| Fin { long: 0.17, ..f });
    }
    g.fins[Slot::Anal as usize] = None;
    g.tail = Stock::Swordfish.genes().tail;
    g.coat = Coat {
        back: ink(36, 46, 60),
        flank: ink(84, 100, 112),
        belly: ink(200, 200, 190),
        head: ink(48, 58, 72),
        gloss: 0.7,
        ..g.coat
    };
    dye(&mut g, ink(32, 40, 54), ink(90, 104, 116));
    g.way = Way {
        floor: 0.0,
        hunts: 0.95,
        shy: 0.0,
        sinks: 0.0,
        day: [100.0, 400.0],
        night: [0.0, 150.0],
        ..Stock::Swordfish.genes().way
    };
    g
}

/// A sunfish that is carried about on the arms of a squid.
fn palanquin() -> Genes {
    let mut g = Stock::Sunfish.genes();
    let kraken = Stock::GiantSquid.genes();
    g.long = 1.9;
    g.rare = Rare {
        arms: 0.85,
        ..Rare::default()
    };
    g.coat = Coat {
        back: ink(90, 70, 120),
        flank: ink(150, 120, 170),
        belly: ink(210, 190, 214),
        head: ink(100, 74, 126),
        spots: ink(216, 190, 236),
        ..g.coat
    };
    g.eye.half = 0.030;
    g.eye.iris = kraken.eye.iris;
    dye(&mut g, ink(70, 50, 104), ink(170, 130, 200));
    g.glow = Some(Light::CombJelly.glow());
    g.way = Way {
        day: [200.0, 600.0],
        night: [30.0, 200.0],
        hunts: 0.6,
        hours: Hours::Nocturnal,
        ..g.way
    };
    g
}
