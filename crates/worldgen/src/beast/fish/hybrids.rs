//! Forty-eight that never were, in three sizes: thirteen here, put together
//! of parts of the first twelve, twelve in `across.rs`, of parts of all, and
//! thirteen of the climates in `climes.rs`; ten whose parents are hybrids
//! themselves in `second.rs`; and the kinds of living light, of which they have some.
//!
//! Each says in a few lines whose trunk, jaw, fins and skin it has, and only
//! what had to be fitted is fitted. They are as good parents as any.

mod across;
mod climes;
mod second;

use super::super::nature::Hours;
use super::climate::{Place, from_to};
use super::stock::ink;
use super::{Coat, Fin, Genes, Glow, Rare, Slot, Stock, Way};
use glam::Vec3;

/// Ways to make light, each as some living thing does it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    /// Rows of lanterns under the belly, that hide its shadow from below.
    Lanternfish,
    /// One lamp, held out before the mouth.
    Angler,
    /// Red under the eyes, which only it can see, and a dim band.
    Dragonfish,
    /// Blue all over, and brightest at the ends of its arms, in flashes.
    FireflySquid,
    /// Waves that run along it.
    CombJelly,
    /// Green, in the rays of its fins, as sea pens have it.
    SeaPen,
}

impl Light {
    pub const ALL: [Light; 6] = [
        Light::Lanternfish,
        Light::Angler,
        Light::Dragonfish,
        Light::FireflySquid,
        Light::CombJelly,
        Light::SeaPen,
    ];

    pub fn glow(self) -> Glow {
        let none = Glow {
            ink: Vec3::new(0.10, 0.62, 1.0),
            rows: 0.0,
            strewn: 0.0,
            veins: 0.0,
            band: 0.0,
            lamp: 0.0,
            beat: 0.25,
            ebbs: 0.3,
            runs: 0.0,
        };
        match self {
            Light::Lanternfish => Glow {
                rows: 15.0,
                beat: 0.15,
                ebbs: 0.35,
                runs: 0.6,
                ..none
            },
            Light::Angler => Glow {
                ink: Vec3::new(0.30, 1.0, 0.62),
                lamp: 0.022,
                beat: 0.35,
                ebbs: 0.45,
                ..none
            },
            Light::Dragonfish => Glow {
                ink: Vec3::new(1.0, 0.10, 0.045),
                lamp: 0.013,
                band: 0.55,
                beat: 0.12,
                ebbs: 0.4,
                runs: 0.4,
                ..none
            },
            Light::FireflySquid => Glow {
                ink: Vec3::new(0.12, 0.36, 1.0),
                strewn: 84.0,
                lamp: 0.012,
                veins: 0.25,
                beat: 0.7,
                ebbs: 0.75,
                runs: 0.3,
                ..none
            },
            Light::CombJelly => Glow {
                ink: Vec3::new(0.62, 0.22, 1.0),
                rows: 20.0,
                band: 0.7,
                veins: 0.3,
                beat: 0.6,
                ebbs: 0.9,
                runs: 2.0,
                ..none
            },
            Light::SeaPen => Glow {
                ink: Vec3::new(0.35, 1.0, 0.24),
                veins: 0.85,
                strewn: 24.0,
                beat: 0.3,
                ebbs: 0.55,
                runs: 1.0,
                ..none
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hybrid {
    Glimmerling,
    Candlewing,
    Thimblemaw,
    Silkpod,
    Mournveil,
    Thornlamp,
    Moonray,
    Bristlecod,
    Falsefin,
    Helmkraken,
    Drownedsaint,
    Ribbonmaw,
    Gravebell,
    Emberlobe,
    Fanlit,
    Hornbox,
    Whorlpike,
    Veilmanta,
    Shieldcat,
    Oarlure,
    Lacewalker,
    Gallowneck,
    Hammerjaw,
    Thornlance,
    Palanquin,
    Rimewarden,
    Floeveil,
    Brinefox,
    Kelpwraith,
    Saddleray,
    Cinderkraken,
    Gildlance,
    Convictmaw,
    Mazequid,
    Ringserpent,
    RimeLacewalker,
    KelpWhorlpike,
    ReefHammerjaw,
    Choirling,
    Blightbell,
    Hearthshield,
    Novaveil,
    Sunderling,
    Bellringer,
    Hoarmaw,
    Almsfin,
    Steeplejaw,
    Gantlet,
}

impl Hybrid {
    pub const ALL: [Hybrid; 48] = [
        Hybrid::Glimmerling,
        Hybrid::Candlewing,
        Hybrid::Thimblemaw,
        Hybrid::Silkpod,
        Hybrid::Mournveil,
        Hybrid::Thornlamp,
        Hybrid::Moonray,
        Hybrid::Bristlecod,
        Hybrid::Falsefin,
        Hybrid::Helmkraken,
        Hybrid::Drownedsaint,
        Hybrid::Ribbonmaw,
        Hybrid::Gravebell,
        Hybrid::Emberlobe,
        Hybrid::Fanlit,
        Hybrid::Hornbox,
        Hybrid::Whorlpike,
        Hybrid::Veilmanta,
        Hybrid::Shieldcat,
        Hybrid::Oarlure,
        Hybrid::Lacewalker,
        Hybrid::Gallowneck,
        Hybrid::Hammerjaw,
        Hybrid::Thornlance,
        Hybrid::Palanquin,
        Hybrid::Rimewarden,
        Hybrid::Floeveil,
        Hybrid::Brinefox,
        Hybrid::Kelpwraith,
        Hybrid::Saddleray,
        Hybrid::Cinderkraken,
        Hybrid::Gildlance,
        Hybrid::Convictmaw,
        Hybrid::Mazequid,
        Hybrid::Ringserpent,
        Hybrid::RimeLacewalker,
        Hybrid::KelpWhorlpike,
        Hybrid::ReefHammerjaw,
        Hybrid::Choirling,
        Hybrid::Blightbell,
        Hybrid::Hearthshield,
        Hybrid::Novaveil,
        Hybrid::Sunderling,
        Hybrid::Bellringer,
        Hybrid::Hoarmaw,
        Hybrid::Almsfin,
        Hybrid::Steeplejaw,
        Hybrid::Gantlet,
    ];

    pub fn size(self) -> Size {
        match self.genes().long {
            0.0..0.4 => Size::Small,
            0.4..1.5 => Size::Medium,
            _ => Size::Large,
        }
    }

    /// Whose parts it has.
    pub fn of(self) -> &'static [Stock] {
        use Stock::{
            Angelfish, Anomalocaris, ArcticChar, Barracuda, BlueMarlin, Cephalaspis, Clownfish,
            Cod, Cowfish, Dunkleosteus, Elasmosaurus, FightingFish, FlyingFish, FrilledShark,
            Garibaldi, GiantSquid, GreenlandShark, Hammerhead, Helicoprion, HumboldtSquid, Icefish,
            LeopardShark, Lionfish, Lumpsucker, MahiMahi, Mandarin, Manta, Monkfish, MoorishIdol,
            Muskellunge, Oarfish, Opah, PeacockFlounder, Pike, Porbeagle, Puffer, Redfish,
            RibbonEel, Salmon, Sardine, Sheepshead, Stethacanthus, Sturgeon, Sunfish, Swordfish,
            Tarpon, Tiktaalik, Tylosaurus, Wels, WolfEel,
        };
        match self {
            Hybrid::Glimmerling => &[Sardine, FightingFish],
            Hybrid::Candlewing => &[FlyingFish, Cod],
            Hybrid::Thimblemaw => &[Puffer, Monkfish, FrilledShark],
            Hybrid::Silkpod => &[GiantSquid, FightingFish],
            Hybrid::Mournveil => &[FrilledShark, FightingFish],
            Hybrid::Thornlamp => &[Monkfish, Puffer],
            Hybrid::Moonray => &[Opah, FlyingFish, Tarpon],
            Hybrid::Bristlecod => &[Cod, Salmon, Dunkleosteus],
            Hybrid::Falsefin => &[GiantSquid, Tarpon],
            Hybrid::Helmkraken => &[Dunkleosteus, GiantSquid],
            Hybrid::Drownedsaint => &[Tarpon, FrilledShark, Monkfish],
            Hybrid::Ribbonmaw => &[FrilledShark, Dunkleosteus, FlyingFish],
            Hybrid::Gravebell => &[Opah, GiantSquid, Puffer],
            Hybrid::Emberlobe => &[Anomalocaris, Clownfish],
            Hybrid::Fanlit => &[MoorishIdol, Lionfish],
            Hybrid::Hornbox => &[Cowfish, Stethacanthus],
            Hybrid::Whorlpike => &[Pike, Helicoprion],
            Hybrid::Veilmanta => &[Manta, FightingFish],
            Hybrid::Shieldcat => &[Cephalaspis, Wels],
            Hybrid::Oarlure => &[Oarfish, Monkfish, FrilledShark],
            Hybrid::Lacewalker => &[Tiktaalik, Lionfish],
            Hybrid::Gallowneck => &[Elasmosaurus, FrilledShark],
            Hybrid::Hammerjaw => &[Dunkleosteus, Hammerhead],
            Hybrid::Thornlance => &[Sturgeon, Swordfish, Tylosaurus],
            Hybrid::Palanquin => &[Sunfish, GiantSquid],
            Hybrid::Rimewarden => &[GreenlandShark, Icefish],
            Hybrid::Floeveil => &[ArcticChar, FightingFish],
            Hybrid::Brinefox => &[Porbeagle, Redfish],
            Hybrid::Kelpwraith => &[WolfEel, Lumpsucker, Lionfish],
            Hybrid::Saddleray => &[Manta, LeopardShark],
            Hybrid::Cinderkraken => &[HumboldtSquid, Garibaldi],
            Hybrid::Gildlance => &[BlueMarlin, MahiMahi],
            Hybrid::Convictmaw => &[Barracuda, Sheepshead, PeacockFlounder],
            Hybrid::Mazequid => &[GiantSquid, Mandarin],
            Hybrid::Ringserpent => &[RibbonEel, Angelfish, Mandarin],
            Hybrid::RimeLacewalker => &[Tiktaalik, Lionfish, Icefish],
            Hybrid::KelpWhorlpike => &[Pike, Helicoprion, Muskellunge],
            Hybrid::ReefHammerjaw => &[Dunkleosteus, Hammerhead],
            // Those of which both parents have most.
            Hybrid::Choirling => &[Sardine, FightingFish, GiantSquid, Tarpon],
            Hybrid::Blightbell => &[HumboldtSquid, Garibaldi, Monkfish, Puffer],
            Hybrid::Hearthshield => &[Cephalaspis, Wels, Anomalocaris, Clownfish],
            Hybrid::Novaveil => &[Manta, FightingFish, GiantSquid],
            Hybrid::Sunderling => &[RibbonEel, Angelfish, WolfEel, Lumpsucker],
            Hybrid::Bellringer => &[Sturgeon, Swordfish, Opah, FlyingFish],
            Hybrid::Hoarmaw => &[Puffer, Monkfish, GreenlandShark, Icefish],
            Hybrid::Almsfin => &[MoorishIdol, Lionfish, ArcticChar, FightingFish],
            Hybrid::Steeplejaw => &[Elasmosaurus, FrilledShark, Oarfish, Monkfish],
            Hybrid::Gantlet => &[Porbeagle, Redfish, Barracuda, Sheepshead],
        }
    }

    /// Which two hybrids it is a child of, if it is.
    pub fn parents(self) -> Option<[Hybrid; 2]> {
        second::parents(self)
    }

    pub fn genes(self) -> Genes {
        let g = self.put_together();
        Genes {
            habits: g.habits.and(super::stock::habits::besides(self)),
            way: self.moved(g.way),
            ..g
        }
        .kept()
    }

    /// Some live deeper than the one whose body they have, and so in colder
    /// water.
    fn moved(self, way: Way) -> Way {
        let (least, most) = match self {
            Hybrid::Thimblemaw => (3.0, 14.0),
            Hybrid::Helmkraken => (4.0, 18.0),
            Hybrid::Drownedsaint => (4.0, 20.0),
            _ => return way,
        };
        Way {
            warmth: from_to(least, most),
            place: Place::Deep,
            ..way
        }
    }

    fn put_together(self) -> Genes {
        if let Some(g) = across::genes(self)
            .or_else(|| climes::genes(self))
            .or_else(|| second::genes(self))
        {
            return g;
        }
        let of = |s: Stock| s.genes();
        let fin = |s: Stock, at: Slot| s.genes().fins[at as usize];
        // A fin of another, in other colours.
        let dyed = |f: Option<Fin>, root: Vec3, tip: Vec3| f.map(|f| Fin { root, tip, ..f });
        match self {
            // A shoal of these is a cloud of sparks by night.
            Hybrid::Glimmerling => {
                let g = of(Stock::Sardine);
                let veil = of(Stock::FightingFish);
                let mut fins = g.fins;
                let (dark, clear) = (ink(30, 60, 90), ink(120, 210, 220));
                fins[3] = dyed(veil.fins[3], dark, clear).map(|f| Fin { long: 0.24, ..f });
                fins[0] = dyed(veil.fins[0], dark, clear).map(|f| Fin { long: 0.26, ..f });
                Genes {
                    long: 0.11,
                    tail: super::Tail {
                        long: 0.42,
                        spread: 0.85,
                        root: dark,
                        tip: clear,
                        ..veil.tail
                    },
                    fins,
                    coat: Coat {
                        back: ink(18, 34, 54),
                        flank: ink(58, 96, 120),
                        belly: ink(150, 180, 190),
                        head: ink(34, 60, 80),
                        strewn: 0.0,
                        ..g.coat
                    },
                    glow: Some(Glow {
                        veins: 0.25,
                        ..Light::Lanternfish.glow()
                    }),
                    way: Way {
                        shoals: 40.0,
                        close: 0.8,
                        mills: 0.5,
                        day: [150.0, 500.0],
                        night: [10.0, 120.0],
                        hours: Hours::Nocturnal,
                        ..g.way
                    },
                    ..g
                }
            }
            // It flies out over the water with lit wings.
            Hybrid::Candlewing => {
                let g = of(Stock::FlyingFish);
                let mut fins = g.fins;
                let (smoke, wax) = (ink(46, 40, 60), ink(196, 160, 110));
                for f in fins.iter_mut().flatten() {
                    (f.root, f.tip) = (smoke, wax);
                }
                fins[1] = fin(Stock::Cod, Slot::Dorsal).map(|f| Fin {
                    from: 0.42,
                    to: 0.56,
                    root: smoke,
                    tip: wax,
                    ..f
                });
                Genes {
                    long: 0.33,
                    tail: super::Tail {
                        root: smoke,
                        tip: wax,
                        ..g.tail
                    },
                    fins,
                    coat: Coat {
                        back: ink(60, 40, 66),
                        flank: ink(150, 96, 90),
                        belly: ink(226, 190, 150),
                        head: ink(96, 56, 70),
                        ..g.coat
                    },
                    rare: Rare {
                        barbel: 0.14,
                        ..g.rare
                    },
                    glow: Some(Glow {
                        ink: Vec3::new(1.0, 0.52, 0.12),
                        lamp: 0.014,
                        ..Light::SeaPen.glow()
                    }),
                    way: Way {
                        day: [0.0, 15.0],
                        night: [0.0, 15.0],
                        shoals: 6.0,
                        hours: Hours::Crepuscular,
                        ..g.way
                    },
                    ..g
                }
            }
            // A ball with a mouth, no larger than a fist.
            Hybrid::Thimblemaw => {
                let g = of(Stock::Puffer);
                let monk = of(Stock::Monkfish);
                let teeth = of(Stock::FrilledShark).jaw;
                let mut fins = g.fins;
                for f in fins.iter_mut().flatten() {
                    (f.root, f.tip) = (ink(20, 18, 26), ink(92, 60, 96));
                }
                Genes {
                    long: 0.14,
                    jaw: super::Jaw {
                        long: 0.17,
                        line: 0.05,
                        teeth: 0.036,
                        many: 9.0,
                        front: 0.4,
                        lips: 0.008,
                        ..teeth
                    },
                    eye: super::Eye {
                        at: 0.17,
                        high: 0.37,
                        half: 0.019,
                        iris: ink(180, 210, 210),
                        stalk: 0.0,
                        both: 0.0,
                    },
                    tail: super::Tail {
                        root: ink(20, 18, 26),
                        tip: ink(92, 60, 96),
                        ..g.tail
                    },
                    fins,
                    coat: Coat {
                        back: ink(28, 24, 34),
                        flank: ink(56, 42, 62),
                        belly: ink(98, 74, 92),
                        head: ink(40, 32, 48),
                        spots: ink(150, 110, 150),
                        strewn: 60.0,
                        ..g.coat
                    },
                    rare: Rare {
                        spines: 0.05,
                        puffs: 1.0,
                        lure: 0.30,
                        ..monk.rare
                    },
                    glow: Some(Glow {
                        veins: 0.5,
                        lamp: 0.030,
                        ..Light::Angler.glow()
                    }),
                    way: Way {
                        hunts: 0.8,
                        day: [300.0, 800.0],
                        night: [200.0, 600.0],
                        floor: 0.0,
                        ..g.way
                    },
                    ..g
                }
            }
            // A squid in a skirt.
            Hybrid::Silkpod => {
                let g = of(Stock::GiantSquid);
                let veil = of(Stock::FightingFish);
                let (rose, milk) = (ink(150, 40, 96), ink(240, 206, 224));
                let mut fins = g.fins;
                fins[5] = fins[5].map(|f| Fin {
                    from: 0.40,
                    long: 0.26,
                    veil: 0.75,
                    fringe: 0.07,
                    root: rose,
                    tip: milk,
                    ..f
                });
                Genes {
                    long: 0.16,
                    fins,
                    coat: Coat {
                        back: ink(150, 60, 110),
                        flank: ink(206, 130, 166),
                        belly: ink(236, 206, 220),
                        head: ink(176, 84, 130),
                        gloss: 0.7,
                        ..g.coat
                    },
                    rare: Rare {
                        arms: 0.62,
                        ..g.rare
                    },
                    glow: Some(Light::FireflySquid.glow()),
                    way: Way {
                        shoals: 7.0,
                        close: 1.5,
                        lines: 0.95,
                        day: [100.0, 400.0],
                        night: [10.0, 100.0],
                        hunts: 0.15,
                        shy: 0.9,
                        ..g.way
                    },
                    eye: super::Eye {
                        iris: veil.eye.iris,
                        ..g.eye
                    },
                    ..g
                }
            }
            // Old teeth in a mourning dress.
            Hybrid::Mournveil => {
                let g = of(Stock::FrilledShark);
                let veil = of(Stock::FightingFish);
                let (black, ash) = (ink(18, 14, 20), ink(120, 108, 128));
                let mut fins = g.fins;
                fins[0] = dyed(veil.fins[0], black, ash).map(|f| Fin {
                    from: 0.30,
                    to: 0.86,
                    long: 0.20,
                    ..f
                });
                fins[3] = dyed(veil.fins[3], black, ash).map(|f| Fin {
                    from: 0.46,
                    long: 0.22,
                    ..f
                });
                fins[5] = dyed(veil.fins[5], black, ash).map(|f| Fin {
                    from: 0.20,
                    to: 0.235,
                    long: 0.17,
                    high: 0.16,
                    stands: 0.3,
                    ..f
                });
                Genes {
                    long: 0.95,
                    tail: super::Tail {
                        long: 0.44,
                        root: black,
                        tip: ash,
                        ..veil.tail
                    },
                    fins,
                    coat: Coat {
                        back: ink(26, 22, 30),
                        flank: ink(54, 46, 60),
                        belly: ink(110, 98, 112),
                        head: ink(40, 32, 42),
                        lined: 0.0,
                        ..g.coat
                    },
                    glow: Some(Glow {
                        ink: Vec3::new(0.10, 0.85, 0.80),
                        veins: 0.45,
                        band: 0.0,
                        rows: 18.0,
                        ..Light::CombJelly.glow()
                    }),
                    way: Way {
                        day: [250.0, 700.0],
                        night: [100.0, 300.0],
                        waves: 1.25,
                        ..g.way
                    },
                    ..g
                }
            }
            // It lies there like a mine, and has a lamp.
            Hybrid::Thornlamp => {
                let g = of(Stock::Monkfish);
                let ball = of(Stock::Puffer);
                let mut fins = g.fins;
                for f in fins.iter_mut().flatten() {
                    (f.root, f.tip) = (ink(36, 26, 24), ink(150, 74, 44));
                }
                Genes {
                    long: 0.75,
                    tail: super::Tail {
                        root: ink(36, 26, 24),
                        tip: ink(150, 74, 44),
                        ..g.tail
                    },
                    fins,
                    coat: Coat {
                        back: ink(66, 40, 34),
                        flank: ink(120, 66, 48),
                        belly: ink(170, 130, 104),
                        head: ink(84, 50, 38),
                        ..g.coat
                    },
                    rare: Rare {
                        spines: 0.075,
                        puffs: 0.55,
                        tags: 0.0,
                        lure: 0.34,
                        ..ball.rare
                    },
                    glow: Some(Glow {
                        ink: Vec3::new(1.0, 0.62, 0.16),
                        lamp: 0.024,
                        veins: 0.35,
                        ..Light::Angler.glow()
                    }),
                    way: Way {
                        day: [400.0, 900.0],
                        night: [400.0, 900.0],
                        ..g.way
                    },
                    ..g
                }
            }
            // The moon, with wings, seen through water.
            Hybrid::Moonray => {
                let g = of(Stock::Opah);
                let (night, silver) = (ink(30, 40, 80), ink(206, 220, 240));
                let mut fins = g.fins;
                for f in fins.iter_mut().flatten() {
                    (f.root, f.tip) = (night, silver);
                }
                fins[5] =
                    dyed(fin(Stock::FlyingFish, Slot::Pectoral), night, silver).map(|f| Fin {
                        from: 0.32,
                        to: 0.40,
                        long: 0.62,
                        high: 0.25,
                        ..f
                    });
                fins[0] = fins[0].map(|f| Fin {
                    long: 0.26,
                    rays: [1.0, 0.7, 0.45, 0.3, 0.2],
                    ..f
                });
                Genes {
                    long: 0.70,
                    tail: super::Tail {
                        root: night,
                        tip: silver,
                        ..of(Stock::Tarpon).tail
                    },
                    fins,
                    coat: Coat {
                        back: ink(64, 80, 130),
                        flank: ink(170, 190, 220),
                        belly: ink(230, 236, 244),
                        head: ink(120, 136, 176),
                        spots: ink(40, 50, 96),
                        strewn: 80.0,
                        gloss: 1.0,
                        ..g.coat
                    },
                    glow: Some(Glow {
                        ink: Vec3::new(0.55, 0.75, 1.0),
                        veins: 0.4,
                        strewn: 70.0,
                        rows: 0.0,
                        band: 0.0,
                        ebbs: 0.6,
                        runs: 0.9,
                        beat: 0.2,
                        ..Light::CombJelly.glow()
                    }),
                    way: Way {
                        day: [60.0, 250.0],
                        night: [10.0, 120.0],
                        shoals: 3.0,
                        close: 1.8,
                        mills: 0.3,
                        hours: Hours::Nocturnal,
                        ..g.way
                    },
                    ..g
                }
            }
            // A cod that grew a helmet.
            Hybrid::Bristlecod => {
                let g = of(Stock::Cod);
                let armour = of(Stock::Dunkleosteus);
                let mut trunk = g.trunk;
                for (k, r) in trunk.back.iter_mut().enumerate() {
                    *r = 0.45 * *r + 0.55 * armour.trunk.back[k] * 0.9;
                }
                let mut fins = g.fins;
                for f in fins.iter_mut().take(5).flatten() {
                    f.long *= 1.45;
                    f.fringe = 0.12;
                }
                Genes {
                    long: 0.60,
                    trunk,
                    jaw: super::Jaw {
                        long: 0.13,
                        ..of(Stock::Salmon).jaw
                    },
                    fins,
                    coat: Coat {
                        back: ink(70, 82, 62),
                        flank: ink(140, 134, 96),
                        belly: ink(206, 196, 160),
                        head: ink(96, 88, 74),
                        spots: ink(40, 50, 40),
                        ..g.coat
                    },
                    rare: Rare {
                        armour: 0.30,
                        barbel: 0.11,
                        ..Rare::default()
                    },
                    way: Way {
                        day: [60.0, 180.0],
                        night: [40.0, 150.0],
                        ..g.way
                    },
                    ..g
                }
            }
            // From afar it is a fish that swims by. It is a squid that swims
            // backwards, with a fin on its head and an eye where it has none.
            Hybrid::Falsefin => {
                let g = of(Stock::GiantSquid);
                let fish = of(Stock::Tarpon);
                let mut fins = g.fins;
                let (steel, pale) = (ink(70, 86, 100), ink(170, 182, 190));
                fins[0] = dyed(fish.fins[0], steel, pale).map(|f| Fin {
                    from: 0.42,
                    to: 0.60,
                    long: 0.20,
                    // It leans the other way, for so does it.
                    rays: [0.35, 0.5, 0.8, 1.0, 0.8],
                    lean: [-0.9, -0.35],
                    ..f
                });
                fins[1] = dyed(fish.fins[0], steel, pale).map(|f| Fin {
                    from: 0.10,
                    to: 0.17,
                    long: 0.15,
                    rays: [0.5, 0.8, 1.0, 0.9, 0.6],
                    lean: [-0.8, -0.2],
                    ..f
                });
                fins[3] = dyed(fish.fins[3], steel, pale).map(|f| Fin {
                    from: 0.22,
                    to: 0.33,
                    long: 0.13,
                    rays: [0.5, 0.7, 0.9, 1.0, 0.7],
                    lean: [-0.8, -0.3],
                    ..f
                });
                // What were its fins are now the breast fins of the other.
                fins[5] = dyed(fins[5], steel, pale).map(|f| Fin {
                    from: 0.72,
                    to: 0.80,
                    long: 0.16,
                    high: 0.20,
                    ..f
                });
                let mut trunk = g.trunk;
                for (k, f) in super::STATIONS.iter().enumerate() {
                    // Deeper than it is wide, and blunt behind.
                    let deep = 1.0 + 0.55 * super::smooth(0.18, 0.4, *f);
                    trunk.back[k] = (trunk.back[k] * deep).max(0.035);
                    trunk.belly[k] = (trunk.belly[k] * deep).max(0.035);
                    trunk.side[k] = trunk.side[k].max(0.026);
                }
                Genes {
                    long: 0.85,
                    trunk,
                    fins,
                    coat: Coat {
                        back: ink(60, 78, 96),
                        flank: ink(186, 202, 218),
                        belly: ink(226, 234, 240),
                        head: ink(130, 140, 150),
                        masked: 0.3,
                        strewn: 0.0,
                        down: 0.45,
                        gloss: 0.9,
                        ..g.coat
                    },
                    rare: Rare {
                        arms: 0.70,
                        decoy: 1.0,
                        ..g.rare
                    },
                    way: Way {
                        day: [40.0, 200.0],
                        night: [10.0, 100.0],
                        hours: Hours::Diurnal,
                        ..g.way
                    },
                    ..g
                }
            }
            // A skull with arms for teeth.
            Hybrid::Helmkraken => {
                let g = of(Stock::Dunkleosteus);
                let squid = of(Stock::GiantSquid);
                let mut fins = g.fins;
                fins[0] = None;
                fins[6] = None;
                Genes {
                    long: 2.6,
                    jaw: squid.jaw,
                    eye: super::Eye {
                        at: 0.13,
                        half: 0.026,
                        iris: ink(214, 150, 50),
                        ..g.eye
                    },
                    fins,
                    coat: Coat {
                        back: ink(50, 40, 44),
                        flank: ink(104, 74, 70),
                        belly: ink(186, 160, 140),
                        head: ink(82, 74, 72),
                        ..g.coat
                    },
                    rare: Rare {
                        armour: 0.37,
                        arms: 0.75,
                        ..Rare::default()
                    },
                    way: Way {
                        day: [200.0, 600.0],
                        night: [120.0, 400.0],
                        jets: 0.35,
                        ..g.way
                    },
                    ..g
                }
            }
            // It comes slowly, and all in white.
            Hybrid::Drownedsaint => {
                let g = of(Stock::Tarpon);
                let shark = of(Stock::FrilledShark);
                let (bone, gold) = (ink(180, 168, 140), ink(236, 214, 150));
                let mut fins = g.fins;
                for f in fins.iter_mut().flatten() {
                    (f.root, f.tip) = (bone, gold);
                    f.long *= 1.5;
                    f.veil = 0.5;
                    f.fringe = 0.06;
                }
                Genes {
                    long: 2.2,
                    fins,
                    tail: super::Tail {
                        veil: 0.5,
                        long: 0.44,
                        root: bone,
                        tip: gold,
                        ..g.tail
                    },
                    coat: Coat {
                        back: ink(150, 146, 130),
                        flank: ink(214, 208, 190),
                        belly: ink(240, 236, 222),
                        head: ink(196, 180, 150),
                        ..g.coat
                    },
                    rare: Rare {
                        frills: 0.055,
                        lure: 0.36,
                        ..shark.rare
                    },
                    glow: Some(Glow {
                        ink: Vec3::new(1.0, 0.82, 0.42),
                        lamp: 0.016,
                        veins: 0.35,
                        ..Light::Angler.glow()
                    }),
                    way: Way {
                        hunts: 0.35,
                        shoals: 1.0,
                        day: [120.0, 400.0],
                        night: [60.0, 250.0],
                        ..g.way
                    },
                    ..g
                }
            }
            // Four metres of throat.
            Hybrid::Ribbonmaw => {
                let g = of(Stock::FrilledShark);
                let helm = of(Stock::Dunkleosteus);
                let mut trunk = g.trunk;
                for (k, f) in super::STATIONS.iter().enumerate() {
                    let head = 1.0 + 1.1 * (1.0 - super::smooth(0.10, 0.34, *f));
                    trunk.back[k] *= head;
                    trunk.belly[k] *= head * 1.05;
                    trunk.side[k] *= head * 0.95;
                }
                let mut fins = g.fins;
                let red = (ink(40, 16, 16), ink(150, 40, 30));
                fins[0] = dyed(fin(Stock::Opah, Slot::Dorsal), red.0, red.1).map(|f| Fin {
                    from: 0.24,
                    to: 0.95,
                    long: 0.10,
                    rays: [1.0, 0.8, 0.7, 0.6, 0.5],
                    ..f
                });
                fins[5] = dyed(fin(Stock::FlyingFish, Slot::Pelvic), red.0, red.1).map(|f| Fin {
                    from: 0.21,
                    to: 0.245,
                    long: 0.15,
                    ..f
                });
                Genes {
                    long: 3.6,
                    trunk,
                    jaw: super::Jaw {
                        long: 0.15,
                        teeth: 0.021,
                        many: 10.0,
                        front: 0.9,
                        lips: 0.010,
                        blade: 0.0,
                        ..helm.jaw
                    },
                    eye: super::Eye {
                        at: 0.075,
                        half: 0.0095,
                        iris: ink(230, 60, 30),
                        ..g.eye
                    },
                    fins,
                    coat: Coat {
                        back: ink(26, 14, 16),
                        flank: ink(62, 30, 30),
                        belly: ink(110, 66, 58),
                        head: ink(40, 20, 20),
                        lined: 0.0,
                        ..g.coat
                    },
                    rare: Rare::default(),
                    glow: Some(Light::Dragonfish.glow()),
                    way: Way {
                        day: [500.0, 950.0],
                        night: [300.0, 800.0],
                        ..g.way
                    },
                    ..g
                }
            }
            // A bell that hangs in the deep, and what hangs out of it.
            Hybrid::Gravebell => {
                let g = of(Stock::GiantSquid);
                let disc = of(Stock::Opah);
                let mut trunk = g.trunk;
                for (k, f) in super::STATIONS.iter().enumerate() {
                    let bell = 1.0 + 1.0 * super::smooth(0.14, 0.40, *f);
                    trunk.back[k] *= bell;
                    trunk.belly[k] *= bell;
                    trunk.side[k] *= bell;
                }
                let (deep, pale) = (ink(24, 40, 52), ink(130, 190, 190));
                let mut fins = g.fins;
                fins[5] = fins[5].map(|f| Fin {
                    from: 0.45,
                    to: 0.98,
                    long: 0.20,
                    veil: 0.6,
                    fringe: 0.08,
                    root: deep,
                    tip: pale,
                    ..f
                });
                Genes {
                    long: 1.9,
                    trunk,
                    fins,
                    coat: Coat {
                        back: ink(24, 36, 48),
                        flank: ink(52, 84, 96),
                        belly: ink(120, 160, 160),
                        head: ink(36, 56, 66),
                        spots: ink(140, 200, 200),
                        gloss: 0.7,
                        ..disc.coat
                    },
                    rare: Rare {
                        arms: 1.45,
                        spines: 0.03,
                        ..Rare::default()
                    },
                    glow: Some(Glow {
                        ink: Vec3::new(0.20, 0.95, 0.85),
                        rows: 0.0,
                        band: 0.0,
                        strewn: 60.0,
                        veins: 0.7,
                        lamp: 0.013,
                        runs: 1.6,
                        ..Light::CombJelly.glow()
                    }),
                    way: Way {
                        day: [600.0, 950.0],
                        night: [400.0, 900.0],
                        shy: 0.1,
                        ..g.way
                    },
                    ..g
                }
            }
            _ => unreachable!("it is in one of the other files"),
        }
    }
}
