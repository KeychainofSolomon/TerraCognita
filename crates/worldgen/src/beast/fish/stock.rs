//! Those that were made by hand: the first twelve here, ten that died out in
//! `ancient.rs`, and twenty more that live in `modern.rs`.

mod ancient;
pub(super) mod habits;
mod homes;
mod kin;
mod modern;

use super::super::nature::Hours;
use super::{Coat, Eye, Fin, Genes, Habits, Jaw, Rare, Stock, Tail, Trunk, Way};
use crate::beast::fish::climate::{Place, from_to};
use glam::Vec3;

/// A colour as a screen shows it, from 0 to 255 each, as paint.
pub(in crate::beast) fn ink(r: u8, g: u8, b: u8) -> Vec3 {
    let one = |v: u8| (f32::from(v) / 255.0).powf(2.2) / 2.36;
    Vec3::new(one(r), one(g), one(b))
}

const NONE: [Option<Fin>; 7] = [None; 7];

/// A plain fin, which all others are told from.
fn fin(from: f32, to: f32, long: f32, rays: [f32; 5], lean: [f32; 2], inks: (Vec3, Vec3)) -> Fin {
    Fin {
        from,
        to,
        high: 0.25,
        long,
        rays,
        lean,
        fringe: 0.03,
        veil: 0.15,
        stands: 0.0,
        root: inks.0,
        tip: inks.1,
    }
}

const PLAIN: Jaw = Jaw {
    long: 0.08,
    line: -0.10,
    teeth: 0.0,
    many: 0.0,
    front: 0.0,
    hook: 0.0,
    lips: 0.004,
    blade: 0.0,
    whorl: 0.0,
};

const EASY: Way = Way {
    waves: 0.85,
    loose: 0.20,
    flaps: 0.0,
    jets: 0.0,
    sinks: 0.0,
    shoals: 1.0,
    day: [0.0, 100.0],
    night: [0.0, 100.0],
    floor: 0.0,
    tips: 0.0,
    hunts: 0.0,
    shy: 0.5,
    close: 1.0,
    lines: 0.7,
    mills: 0.0,
    balls: 0.3,
    hours: Hours::Diurnal,
    warmth: from_to(0.0, 30.0),
    place: Place::Open,
};

/// A plain body, which the later ones are told from.
fn body(long: f32, back: [f32; 12], belly: [f32; 12], side: [f32; 12]) -> Genes {
    Genes {
        long,
        trunk: Trunk {
            back,
            belly,
            side,
            nose: 0.0,
        },
        jaw: PLAIN,
        eye: Eye {
            at: 0.1,
            high: 0.3,
            half: 0.015,
            iris: ink(120, 96, 60),
            stalk: 0.0,
            both: 0.0,
        },
        tail: tail(0.0, [1.0; 7], 0.4, (ink(80, 80, 80), ink(120, 120, 120))),
        fins: NONE,
        coat: coat(
            ink(60, 60, 60),
            ink(120, 120, 120),
            ink(200, 200, 200),
            ink(80, 80, 80),
        ),
        rare: Rare::default(),
        glow: None,
        habits: Habits::NONE,
        way: EASY,
    }
}

fn tail(long: f32, rays: [f32; 7], spread: f32, inks: (Vec3, Vec3)) -> Tail {
    Tail {
        long,
        rays,
        spread,
        fringe: 0.02,
        veil: 0.08,
        root: inks.0,
        tip: inks.1,
    }
}

fn coat(back: Vec3, flank: Vec3, belly: Vec3, head: Vec3) -> Coat {
    Coat {
        back,
        flank,
        belly,
        head,
        masked: 0.4,
        down: 0.2,
        up: -0.3,
        scales: 0.0,
        spots: back,
        spot: 0.01,
        strewn: 0.0,
        reach: 0.0,
        line: back,
        lined: 0.0,
        gloss: 0.4,
        bands: 0.0,
        banded: 0.0,
        band: Vec3::ZERO,
        stripes: 0.0,
        stripe: Vec3::ZERO,
        rings: 0.0,
        ring: Vec3::ZERO,
    }
}

impl Stock {
    pub fn genes(self) -> Genes {
        let g = self.made();
        let (least, most, place) = homes::of(self);
        Genes {
            habits: Habits::NONE.and(habits::of(self)),
            way: Way {
                warmth: from_to(least, most),
                place,
                ..g.way
            },
            ..g
        }
    }

    fn made(self) -> Genes {
        if let Some(g) = kin::genes(self) {
            return g;
        }
        match self {
            Stock::Dunkleosteus => dunkleosteus(),
            Stock::FlyingFish => flying_fish(),
            Stock::Opah => opah(),
            Stock::FightingFish => fighting_fish(),
            Stock::Cod => cod(),
            Stock::Salmon => salmon(),
            Stock::Tarpon => tarpon(),
            Stock::Sardine => sardine(),
            Stock::Puffer => puffer(),
            Stock::FrilledShark => frilled_shark(),
            Stock::Monkfish => monkfish(),
            Stock::GiantSquid => giant_squid(),
            Stock::Helicoprion => ancient::helicoprion(),
            Stock::Stethacanthus => ancient::stethacanthus(),
            Stock::Xiphactinus => ancient::xiphactinus(),
            Stock::Tylosaurus => ancient::tylosaurus(),
            Stock::Ophthalmosaurus => ancient::ophthalmosaurus(),
            Stock::Elasmosaurus => ancient::elasmosaurus(),
            Stock::Endoceras => ancient::endoceras(),
            Stock::Anomalocaris => ancient::anomalocaris(),
            Stock::Cephalaspis => ancient::cephalaspis(),
            Stock::Tiktaalik => ancient::tiktaalik(),
            Stock::BluefinTuna => modern::bluefin_tuna(),
            Stock::Swordfish => modern::swordfish(),
            Stock::GreatWhite => modern::great_white(),
            Stock::Hammerhead => modern::hammerhead(),
            Stock::Manta => modern::manta(),
            Stock::Moray => modern::moray(),
            Stock::Lionfish => modern::lionfish(),
            Stock::Sunfish => modern::sunfish(),
            Stock::Halibut => modern::halibut(),
            Stock::Clownfish => modern::clownfish(),
            Stock::MoorishIdol => modern::moorish_idol(),
            Stock::Sturgeon => modern::sturgeon(),
            Stock::Barracuda => modern::barracuda(),
            Stock::Cowfish => modern::cowfish(),
            Stock::Oarfish => modern::oarfish(),
            Stock::Parrotfish => modern::parrotfish(),
            Stock::Pike => modern::pike(),
            Stock::Wels => modern::wels(),
            Stock::Koi => modern::koi(),
            Stock::Piranha => modern::piranha(),
            _ => unreachable!("it is in `kin.rs`"),
        }
    }
}

/// All head: a box of bone whose own edges are its teeth.
fn dunkleosteus() -> Genes {
    let (dark, pale) = (ink(46, 47, 50), ink(176, 168, 152));
    let fins = (ink(40, 42, 46), ink(92, 92, 94));
    let mut f = NONE;
    f[0] = Some(fin(
        0.60,
        0.74,
        0.15,
        [0.7, 1.0, 0.8, 0.5, 0.35],
        [0.70, 1.15],
        fins,
    ));
    f[5] = Some(Fin {
        high: 0.13,
        veil: 0.05,
        ..fin(
            0.40,
            0.50,
            0.36,
            [1.0, 0.97, 0.80, 0.55, 0.34],
            [0.55, 1.30],
            fins,
        )
    });
    f[6] = Some(Fin {
        high: 0.09,
        ..fin(
            0.70,
            0.77,
            0.20,
            [1.0, 0.95, 0.75, 0.5, 0.3],
            [0.60, 1.30],
            fins,
        )
    });
    Genes {
        long: 3.4,
        trunk: Trunk {
            back: [
                0.050, 0.078, 0.102, 0.126, 0.158, 0.186, 0.178, 0.150, 0.112, 0.074, 0.048, 0.032,
            ],
            belly: [
                0.066, 0.106, 0.138, 0.166, 0.180, 0.182, 0.164, 0.134, 0.094, 0.060, 0.038, 0.026,
            ],
            side: [
                0.066, 0.100, 0.124, 0.146, 0.166, 0.172, 0.158, 0.128, 0.088, 0.054, 0.032, 0.018,
            ],
            nose: 0.0,
        },
        jaw: Jaw {
            long: 0.158,
            line: -0.02,
            teeth: 0.042,
            many: 4.0,
            front: 1.35,
            hook: 0.28,
            lips: 0.0,
            blade: 0.074,
            whorl: 0.0,
        },
        eye: Eye {
            at: 0.080,
            high: 0.322,
            half: 0.0165,
            iris: ink(120, 96, 60),
            stalk: 0.0,
            both: 0.0,
        },
        // As a shark's: the upper lobe is the long one.
        tail: Tail {
            long: 0.42,
            rays: [1.0, 0.92, 0.62, 0.40, 0.36, 0.44, 0.40],
            spread: 0.62,
            fringe: 0.0,
            veil: 0.10,
            root: fins.0,
            tip: fins.1,
        },
        fins: f,
        coat: Coat {
            back: dark,
            flank: ink(96, 94, 92),
            belly: pale,
            head: ink(58, 58, 62),
            masked: 0.55,
            down: 0.30,
            up: -0.25,
            scales: 0.0,
            spots: ink(30, 31, 34),
            spot: 0.028,
            strewn: 46.0,
            reach: -0.55,
            line: dark,
            lined: 0.0,
            gloss: 0.25,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare {
            armour: 0.37,
            ..Rare::default()
        },
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.75,
            loose: 0.16,
            sinks: 0.045,
            shoals: 1.0,
            day: [5.0, 120.0],
            night: [5.0, 120.0],
            hunts: 1.0,
            shy: 0.0,
            hours: Hours::Crepuscular,
            ..EASY
        },
    }
}

/// Four wings, and a tail whose lower lobe stays in the water last.
fn flying_fish() -> Genes {
    let clear = (ink(66, 60, 78), ink(206, 194, 196));
    let mut f = NONE;
    f[0] = Some(fin(
        0.74,
        0.88,
        0.085,
        [1.0, 0.8, 0.6, 0.45, 0.35],
        [0.45, 1.05],
        clear,
    ));
    f[3] = Some(fin(
        0.76,
        0.88,
        0.060,
        [1.0, 0.8, 0.6, 0.45, 0.35],
        [0.45, 1.05],
        clear,
    ));
    f[5] = Some(Fin {
        high: 0.335,
        fringe: 0.02,
        ..fin(
            0.25,
            0.31,
            0.66,
            [1.0, 0.97, 0.86, 0.68, 0.42],
            [0.12, 1.25],
            clear,
        )
    });
    f[6] = Some(Fin {
        high: 0.10,
        ..fin(
            0.60,
            0.65,
            0.27,
            [0.85, 1.0, 0.92, 0.70, 0.45],
            [0.35, 1.30],
            clear,
        )
    });
    Genes {
        long: 0.27,
        trunk: Trunk {
            back: [
                0.024, 0.040, 0.052, 0.062, 0.068, 0.071, 0.070, 0.064, 0.054, 0.042, 0.030, 0.021,
            ],
            belly: [
                0.026, 0.044, 0.058, 0.070, 0.078, 0.082, 0.080, 0.072, 0.058, 0.042, 0.028, 0.020,
            ],
            side: [
                0.022, 0.036, 0.046, 0.054, 0.060, 0.062, 0.060, 0.054, 0.044, 0.032, 0.021, 0.012,
            ],
            nose: 0.010,
        },
        jaw: Jaw {
            long: 0.055,
            line: 0.10,
            ..PLAIN
        },
        eye: Eye {
            at: 0.105,
            high: 0.290,
            half: 0.026,
            iris: ink(120, 190, 235),
            stalk: 0.0,
            both: 0.0,
        },
        tail: Tail {
            long: 0.33,
            rays: [0.72, 0.62, 0.42, 0.28, 0.46, 0.80, 1.0],
            spread: 0.66,
            fringe: 0.02,
            veil: 0.08,
            root: ink(48, 58, 86),
            tip: ink(110, 116, 132),
        },
        fins: f,
        coat: Coat {
            back: ink(34, 42, 62),
            flank: ink(44, 122, 214),
            belly: ink(214, 230, 244),
            head: ink(70, 110, 170),
            masked: 0.3,
            down: 0.28,
            up: -0.30,
            scales: 0.022,
            spots: ink(150, 200, 240),
            spot: 0.004,
            strewn: 0.0,
            reach: 0.0,
            line: ink(120, 190, 245),
            lined: 0.0,
            gloss: 0.8,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare::default(),
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.75,
            loose: 0.15,
            shoals: 9.0,
            close: 1.1,
            lines: 0.8,
            balls: 0.0,
            day: [0.0, 12.0],
            night: [0.0, 12.0],
            shy: 0.9,
            ..EASY
        },
    }
}

/// A disc that flies through the water on its breast fins.
fn opah() -> Genes {
    let red = (ink(150, 28, 22), ink(236, 66, 30));
    let mut f = NONE;
    f[0] = Some(fin(
        0.40,
        0.93,
        0.17,
        [1.0, 0.42, 0.30, 0.30, 0.36],
        [0.55, 0.75],
        red,
    ));
    f[3] = Some(fin(
        0.66,
        0.95,
        0.075,
        [0.6, 0.8, 0.9, 1.0, 0.9],
        [0.45, 0.70],
        red,
    ));
    f[5] = Some(Fin {
        high: 0.235,
        stands: 0.25,
        veil: 0.05,
        ..fin(
            0.33,
            0.40,
            0.33,
            [1.0, 0.98, 0.86, 0.60, 0.30],
            [0.30, 0.95],
            red,
        )
    });
    f[6] = Some(Fin {
        high: 0.03,
        ..fin(
            0.60,
            0.65,
            0.29,
            [1.0, 0.90, 0.70, 0.45, 0.25],
            [0.75, 1.25],
            red,
        )
    });
    Genes {
        long: 0.95,
        trunk: Trunk {
            back: [
                0.040, 0.078, 0.120, 0.170, 0.225, 0.268, 0.280, 0.258, 0.200, 0.118, 0.052, 0.034,
            ],
            belly: [
                0.040, 0.090, 0.145, 0.206, 0.272, 0.322, 0.335, 0.306, 0.232, 0.132, 0.052, 0.034,
            ],
            side: [
                0.014, 0.034, 0.052, 0.066, 0.078, 0.084, 0.084, 0.074, 0.056, 0.036, 0.022, 0.015,
            ],
            nose: -0.030,
        },
        jaw: Jaw {
            long: 0.055,
            line: 0.0,
            lips: 0.011,
            blade: 0.0,
            ..PLAIN
        },
        eye: Eye {
            at: 0.145,
            high: 0.310,
            half: 0.034,
            iris: ink(214, 176, 96),
            stalk: 0.0,
            both: 0.0,
        },
        tail: Tail {
            long: 0.30,
            rays: [1.0, 0.72, 0.44, 0.36, 0.44, 0.72, 1.0],
            spread: 0.95,
            fringe: 0.0,
            veil: 0.06,
            root: red.1,
            tip: red.0,
        },
        fins: f,
        coat: Coat {
            back: ink(58, 56, 104),
            flank: ink(70, 118, 150),
            belly: ink(206, 112, 84),
            head: ink(120, 106, 112),
            masked: 0.45,
            down: 0.42,
            up: -0.52,
            scales: 0.0,
            spots: ink(232, 236, 244),
            spot: 0.0075,
            strewn: 220.0,
            reach: -0.95,
            line: ink(200, 200, 220),
            lined: 0.0,
            gloss: 0.55,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare::default(),
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.55,
            loose: 0.06,
            flaps: 0.85,
            shoals: 1.0,
            day: [100.0, 400.0],
            night: [50.0, 150.0],
            hunts: 0.25,
            shy: 0.3,
            hours: Hours::Cathemeral,
            ..EASY
        },
    }
}

/// Small as a thumb, and most of that is fins.
fn fighting_fish() -> Genes {
    let veil = (ink(150, 10, 26), ink(250, 238, 240));
    let mut f = NONE;
    f[0] = Some(Fin {
        veil: 0.85,
        fringe: 0.07,
        root: ink(110, 34, 92),
        ..fin(
            0.42,
            0.88,
            0.58,
            [0.55, 0.85, 1.0, 0.95, 0.80],
            [0.35, 1.15],
            veil,
        )
    });
    f[3] = Some(Fin {
        veil: 0.80,
        fringe: 0.08,
        ..fin(
            0.36,
            0.96,
            0.66,
            [0.62, 0.85, 0.98, 1.0, 0.92],
            [0.10, 0.95],
            veil,
        )
    });
    f[5] = Some(Fin {
        high: 0.235,
        stands: 0.9,
        veil: 0.55,
        fringe: 0.06,
        root: ink(196, 40, 40),
        tip: ink(244, 236, 236),
        ..fin(
            0.28,
            0.33,
            0.36,
            [0.85, 1.0, 1.0, 0.95, 0.80],
            [0.35, 1.45],
            veil,
        )
    });
    f[6] = Some(Fin {
        high: 0.05,
        veil: 0.60,
        ..fin(
            0.29,
            0.315,
            0.38,
            [1.0, 0.85, 0.45, 0.25, 0.15],
            [0.55, 0.85],
            veil,
        )
    });
    Genes {
        long: 0.045,
        trunk: Trunk {
            back: [
                0.018, 0.044, 0.068, 0.088, 0.102, 0.108, 0.108, 0.104, 0.098, 0.088, 0.080, 0.074,
            ],
            belly: [
                0.020, 0.046, 0.074, 0.098, 0.114, 0.118, 0.114, 0.104, 0.094, 0.082, 0.072, 0.066,
            ],
            side: [
                0.020, 0.038, 0.052, 0.062, 0.068, 0.068, 0.062, 0.052, 0.042, 0.032, 0.022, 0.014,
            ],
            nose: 0.020,
        },
        jaw: Jaw {
            long: 0.050,
            line: 0.25,
            lips: 0.006,
            blade: 0.0,
            ..PLAIN
        },
        eye: Eye {
            at: 0.095,
            high: 0.300,
            half: 0.022,
            iris: ink(96, 190, 200),
            stalk: 0.0,
            both: 0.0,
        },
        tail: Tail {
            long: 0.82,
            rays: [0.95, 1.0, 1.0, 1.0, 1.0, 1.0, 0.95],
            spread: 1.50,
            fringe: 0.08,
            veil: 0.90,
            root: ink(120, 20, 60),
            tip: veil.1,
        },
        fins: f,
        coat: Coat {
            back: ink(98, 74, 150),
            flank: ink(92, 104, 190),
            belly: ink(120, 60, 110),
            head: ink(196, 44, 40),
            masked: 0.9,
            down: 0.35,
            up: -0.55,
            scales: 0.045,
            spots: ink(196, 44, 40),
            spot: 0.02,
            strewn: 5.0,
            reach: 0.2,
            line: ink(60, 180, 190),
            lined: 0.0,
            gloss: 0.6,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare::default(),
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.90,
            loose: 0.25,
            flaps: 0.35,
            shoals: 1.0,
            day: [0.0, 2.0],
            night: [0.0, 2.0],
            hunts: 0.1,
            shy: 0.2,
            hours: Hours::Diurnal,
            ..EASY
        },
    }
}

/// Three fins above, two below, and a barbel to feel the ground with.
fn cod() -> Genes {
    let dun = (ink(122, 96, 70), ink(196, 178, 148));
    let sail = [0.70, 1.0, 0.86, 0.62, 0.34];
    let mut f = NONE;
    f[0] = Some(fin(0.31, 0.46, 0.125, sail, [0.55, 1.10], dun));
    f[1] = Some(fin(0.50, 0.68, 0.100, sail, [0.55, 1.10], dun));
    f[2] = Some(fin(0.72, 0.88, 0.090, sail, [0.55, 1.10], dun));
    f[3] = Some(fin(0.52, 0.69, 0.095, sail, [0.45, 1.05], dun));
    f[4] = Some(fin(0.73, 0.88, 0.085, sail, [0.45, 1.05], dun));
    f[5] = Some(Fin {
        high: 0.255,
        stands: 0.8,
        ..fin(
            0.265,
            0.30,
            0.15,
            [0.80, 1.0, 0.98, 0.85, 0.62],
            [0.55, 1.45],
            dun,
        )
    });
    f[6] = Some(Fin {
        high: 0.06,
        ..fin(
            0.21,
            0.24,
            0.12,
            [1.0, 0.85, 0.60, 0.40, 0.25],
            [0.60, 1.20],
            dun,
        )
    });
    Genes {
        long: 0.80,
        trunk: Trunk {
            back: [
                0.028, 0.048, 0.067, 0.089, 0.106, 0.112, 0.106, 0.090, 0.068, 0.046, 0.031, 0.024,
            ],
            belly: [
                0.024, 0.048, 0.074, 0.100, 0.126, 0.138, 0.128, 0.102, 0.070, 0.044, 0.029, 0.022,
            ],
            side: [
                0.026, 0.046, 0.064, 0.080, 0.088, 0.088, 0.079, 0.063, 0.045, 0.029, 0.018, 0.012,
            ],
            nose: 0.0,
        },
        jaw: Jaw {
            long: 0.105,
            line: -0.34,
            teeth: 0.004,
            many: 12.0,
            lips: 0.008,
            blade: 0.0,
            ..PLAIN
        },
        eye: Eye {
            at: 0.110,
            high: 0.355,
            half: 0.0195,
            iris: ink(196, 176, 150),
            stalk: 0.0,
            both: 0.0,
        },
        tail: Tail {
            long: 0.17,
            rays: [1.0, 0.96, 0.90, 0.88, 0.90, 0.96, 1.0],
            spread: 0.52,
            fringe: 0.03,
            veil: 0.12,
            root: dun.0,
            tip: dun.1,
        },
        fins: f,
        coat: Coat {
            back: ink(150, 116, 82),
            flank: ink(188, 160, 130),
            belly: ink(224, 220, 206),
            head: ink(176, 142, 116),
            masked: 0.5,
            down: 0.05,
            up: -0.30,
            scales: 0.0,
            spots: ink(120, 82, 46),
            spot: 0.0110,
            strewn: 170.0,
            reach: -0.10,
            line: ink(232, 226, 214),
            lined: 0.9,
            gloss: 0.15,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare {
            barbel: 0.055,
            ..Rare::default()
        },
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.95,
            loose: 0.22,
            shoals: 5.0,
            close: 1.4,
            lines: 0.35,
            day: [50.0, 180.0],
            night: [25.0, 130.0],
            floor: 0.6,
            hunts: 0.45,
            shy: 0.5,
            hours: Hours::Crepuscular,
            ..EASY
        },
    }
}

/// A leaper with a hooked jaw.
fn salmon() -> Genes {
    let grey = (ink(120, 122, 104), ink(150, 140, 122));
    let mut f = NONE;
    f[0] = Some(fin(
        0.46,
        0.59,
        0.120,
        [0.80, 1.0, 0.86, 0.68, 0.55],
        [0.35, 0.95],
        grey,
    ));
    // The small one without rays.
    f[1] = Some(fin(
        0.825,
        0.850,
        0.050,
        [0.8, 1.0, 1.0, 0.8, 0.5],
        [0.85, 1.25],
        grey,
    ));
    f[3] = Some(fin(
        0.70,
        0.82,
        0.105,
        [0.90, 1.0, 0.85, 0.65, 0.45],
        [0.35, 0.85],
        grey,
    ));
    f[5] = Some(Fin {
        high: 0.125,
        ..fin(
            0.235,
            0.265,
            0.15,
            [1.0, 0.98, 0.85, 0.65, 0.40],
            [0.75, 1.40],
            grey,
        )
    });
    f[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.55,
            0.58,
            0.115,
            [0.95, 1.0, 0.85, 0.60, 0.40],
            [0.55, 1.20],
            grey,
        )
    });
    Genes {
        long: 0.85,
        trunk: Trunk {
            back: [
                0.012, 0.032, 0.054, 0.078, 0.100, 0.114, 0.118, 0.110, 0.092, 0.070, 0.051, 0.044,
            ],
            belly: [
                0.016, 0.036, 0.062, 0.090, 0.114, 0.128, 0.128, 0.114, 0.090, 0.066, 0.050, 0.043,
            ],
            side: [
                0.016, 0.034, 0.050, 0.064, 0.074, 0.078, 0.076, 0.066, 0.051, 0.037, 0.025, 0.016,
            ],
            nose: 0.0,
        },
        jaw: Jaw {
            long: 0.155,
            line: -0.12,
            teeth: 0.009,
            many: 13.0,
            front: 0.5,
            hook: 0.6,
            lips: 0.006,
            blade: 0.0,
            whorl: 0.0,
        },
        eye: Eye {
            at: 0.105,
            high: 0.330,
            half: 0.0130,
            iris: ink(222, 150, 40),
            stalk: 0.0,
            both: 0.0,
        },
        tail: Tail {
            long: 0.23,
            rays: [1.0, 0.92, 0.80, 0.74, 0.80, 0.92, 1.0],
            spread: 0.66,
            fringe: 0.02,
            veil: 0.10,
            root: ink(186, 138, 96),
            tip: ink(92, 96, 90),
        },
        fins: f,
        coat: Coat {
            back: ink(92, 108, 66),
            flank: ink(200, 212, 216),
            belly: ink(232, 238, 240),
            head: ink(150, 160, 130),
            masked: 0.4,
            down: 0.42,
            up: -0.45,
            scales: 0.014,
            spots: ink(28, 30, 28),
            spot: 0.0052,
            strewn: 110.0,
            reach: 0.38,
            line: ink(150, 156, 150),
            lined: 0.3,
            gloss: 0.6,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare::default(),
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.85,
            loose: 0.18,
            shoals: 5.0,
            lines: 0.9,
            day: [0.0, 50.0],
            night: [10.0, 150.0],
            hunts: 0.55,
            shy: 0.4,
            hours: Hours::Crepuscular,
            ..EASY
        },
    }
}

/// All silver plate, its jaw turned up to what swims over it.
fn tarpon() -> Genes {
    let smoke = (ink(96, 88, 80), ink(150, 142, 130));
    let mut f = NONE;
    // The last ray trails.
    f[0] = Some(fin(
        0.50,
        0.60,
        0.150,
        [0.95, 0.80, 0.55, 0.42, 0.98],
        [0.50, 1.32],
        smoke,
    ));
    f[3] = Some(fin(
        0.71,
        0.84,
        0.150,
        [1.0, 0.72, 0.45, 0.32, 0.36],
        [0.35, 1.05],
        smoke,
    ));
    f[5] = Some(Fin {
        high: 0.105,
        ..fin(
            0.235,
            0.265,
            0.17,
            [1.0, 0.95, 0.82, 0.62, 0.42],
            [0.55, 1.35],
            smoke,
        )
    });
    f[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.52,
            0.55,
            0.11,
            [1.0, 0.92, 0.75, 0.55, 0.38],
            [0.45, 1.15],
            smoke,
        )
    });
    Genes {
        long: 1.65,
        trunk: Trunk {
            back: [
                0.028, 0.044, 0.060, 0.079, 0.096, 0.106, 0.108, 0.100, 0.082, 0.060, 0.043, 0.034,
            ],
            belly: [
                0.040, 0.074, 0.099, 0.119, 0.134, 0.140, 0.134, 0.114, 0.086, 0.060, 0.041, 0.033,
            ],
            side: [
                0.016, 0.034, 0.048, 0.060, 0.068, 0.070, 0.068, 0.059, 0.046, 0.032, 0.021, 0.013,
            ],
            nose: 0.030,
        },
        jaw: Jaw {
            long: 0.120,
            line: 0.12,
            lips: 0.009,
            blade: 0.0,
            ..PLAIN
        },
        eye: Eye {
            at: 0.105,
            high: 0.320,
            half: 0.0265,
            iris: ink(206, 190, 110),
            stalk: 0.0,
            both: 0.0,
        },
        tail: Tail {
            long: 0.32,
            rays: [1.0, 0.76, 0.46, 0.30, 0.46, 0.76, 1.0],
            spread: 0.78,
            fringe: 0.0,
            veil: 0.08,
            root: smoke.0,
            tip: ink(70, 66, 62),
        },
        fins: f,
        coat: Coat {
            back: ink(70, 80, 88),
            flank: ink(186, 200, 214),
            belly: ink(224, 232, 240),
            head: ink(160, 158, 140),
            masked: 0.4,
            down: 0.50,
            up: -0.50,
            scales: 0.040,
            spots: ink(150, 120, 120),
            spot: 0.02,
            strewn: 0.0,
            reach: 0.1,
            line: ink(120, 126, 132),
            lined: 0.0,
            gloss: 1.0,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare::default(),
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.80,
            loose: 0.16,
            shoals: 3.0,
            close: 1.2,
            mills: 0.9,
            day: [0.0, 30.0],
            night: [0.0, 30.0],
            hunts: 0.80,
            shy: 0.2,
            hours: Hours::Nocturnal,
            ..EASY
        },
    }
}

/// One of very many.
fn sardine() -> Genes {
    let grey = (ink(84, 98, 104), ink(150, 160, 162));
    let mut f = NONE;
    f[0] = Some(fin(
        0.42,
        0.54,
        0.090,
        [0.90, 1.0, 0.75, 0.55, 0.40],
        [0.45, 1.00],
        grey,
    ));
    f[3] = Some(fin(
        0.76,
        0.91,
        0.040,
        [1.0, 0.75, 0.60, 0.50, 0.55],
        [0.45, 1.00],
        grey,
    ));
    f[5] = Some(Fin {
        high: 0.11,
        ..fin(
            0.225,
            0.25,
            0.12,
            [1.0, 0.90, 0.75, 0.55, 0.35],
            [0.95, 1.45],
            grey,
        )
    });
    f[6] = Some(Fin {
        high: 0.04,
        ..fin(
            0.53,
            0.55,
            0.055,
            [1.0, 0.9, 0.7, 0.5, 0.3],
            [0.80, 1.30],
            grey,
        )
    });
    Genes {
        long: 0.17,
        trunk: Trunk {
            back: [
                0.024, 0.040, 0.052, 0.063, 0.072, 0.077, 0.076, 0.069, 0.056, 0.042, 0.029, 0.021,
            ],
            belly: [
                0.028, 0.050, 0.066, 0.081, 0.092, 0.098, 0.094, 0.082, 0.063, 0.043, 0.028, 0.020,
            ],
            side: [
                0.013, 0.028, 0.040, 0.049, 0.055, 0.057, 0.055, 0.048, 0.038, 0.027, 0.018, 0.010,
            ],
            nose: 0.006,
        },
        jaw: Jaw {
            long: 0.080,
            line: 0.05,
            ..PLAIN
        },
        eye: Eye {
            at: 0.105,
            high: 0.290,
            half: 0.029,
            iris: ink(226, 214, 180),
            stalk: 0.0,
            both: 0.0,
        },
        tail: Tail {
            long: 0.24,
            rays: [1.0, 0.74, 0.42, 0.26, 0.42, 0.74, 1.0],
            spread: 0.68,
            fringe: 0.0,
            veil: 0.08,
            root: ink(100, 120, 110),
            tip: ink(66, 80, 88),
        },
        fins: f,
        coat: Coat {
            back: ink(34, 74, 132),
            flank: ink(196, 214, 224),
            belly: ink(226, 236, 242),
            head: ink(150, 160, 140),
            masked: 0.35,
            down: 0.34,
            up: -0.40,
            scales: 0.026,
            spots: ink(26, 40, 64),
            spot: 0.0085,
            strewn: 16.0,
            reach: 0.30,
            line: ink(170, 180, 180),
            lined: 0.0,
            gloss: 1.0,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare::default(),
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.85,
            loose: 0.18,
            shoals: 60.0,
            close: 0.60,
            lines: 0.95,
            mills: 0.40,
            balls: 1.0,
            day: [8.0, 60.0],
            night: [30.0, 100.0],
            shy: 1.0,
            hours: Hours::Diurnal,
            ..EASY
        },
    }
}

/// Slow, and does not have to be fast.
fn puffer() -> Genes {
    let sand = (ink(150, 132, 84), ink(206, 194, 130));
    let round = [0.70, 0.94, 1.0, 0.94, 0.66];
    let mut f = NONE;
    f[0] = Some(fin(0.76, 0.86, 0.170, round, [0.15, 1.05], sand));
    f[3] = Some(fin(0.77, 0.86, 0.150, round, [0.15, 1.05], sand));
    f[5] = Some(Fin {
        high: 0.275,
        stands: 1.0,
        fringe: 0.02,
        veil: 0.35,
        ..fin(
            0.345,
            0.40,
            0.19,
            [0.86, 1.0, 1.0, 0.94, 0.80],
            [0.20, 1.40],
            sand,
        )
    });
    Genes {
        long: 0.32,
        trunk: Trunk {
            back: [
                0.062, 0.082, 0.102, 0.122, 0.138, 0.146, 0.140, 0.118, 0.086, 0.057, 0.040, 0.032,
            ],
            belly: [
                0.060, 0.078, 0.094, 0.113, 0.134, 0.146, 0.140, 0.114, 0.078, 0.048, 0.034, 0.029,
            ],
            side: [
                0.050, 0.086, 0.116, 0.142, 0.156, 0.156, 0.146, 0.118, 0.080, 0.049, 0.031, 0.020,
            ],
            nose: -0.012,
        },
        jaw: Jaw {
            long: 0.050,
            line: -0.10,
            teeth: 0.012,
            many: 4.0,
            front: 0.6,
            hook: 0.0,
            lips: 0.020,
            blade: 0.0,
            whorl: 0.0,
        },
        eye: Eye {
            at: 0.165,
            high: 0.345,
            half: 0.0340,
            iris: ink(150, 180, 190),
            stalk: 0.0,
            both: 0.0,
        },
        tail: Tail {
            long: 0.20,
            rays: [0.80, 0.94, 1.0, 1.0, 1.0, 0.94, 0.80],
            spread: 0.60,
            fringe: 0.02,
            veil: 0.18,
            root: sand.0,
            tip: sand.1,
        },
        fins: f,
        coat: Coat {
            back: ink(156, 132, 104),
            flank: ink(206, 188, 160),
            belly: ink(236, 230, 214),
            head: ink(190, 164, 140),
            masked: 0.3,
            down: 0.30,
            up: -0.35,
            scales: 0.0,
            spots: ink(30, 24, 20),
            spot: 0.0085,
            strewn: 130.0,
            reach: -0.15,
            line: ink(200, 190, 170),
            lined: 0.0,
            gloss: 0.1,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare {
            spines: 0.095,
            puffs: 1.0,
            ..Rare::default()
        },
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.50,
            loose: 0.05,
            flaps: 0.65,
            shoals: 1.0,
            day: [2.0, 50.0],
            night: [2.0, 50.0],
            floor: 0.5,
            hunts: 0.05,
            shy: 0.6,
            hours: Hours::Nocturnal,
            ..EASY
        },
    }
}

/// An eel's body with a shark's old face, and six frills for a throat.
fn frilled_shark() -> Genes {
    let brown = (ink(62, 48, 44), ink(92, 74, 66));
    let mut f = NONE;
    f[0] = Some(fin(
        0.80,
        0.90,
        0.045,
        [0.5, 0.8, 1.0, 0.9, 0.7],
        [0.75, 1.20],
        brown,
    ));
    f[3] = Some(fin(
        0.74,
        0.91,
        0.060,
        [0.4, 0.8, 1.0, 0.95, 0.7],
        [0.65, 1.15],
        brown,
    ));
    f[5] = Some(Fin {
        high: 0.13,
        ..fin(
            0.185,
            0.225,
            0.095,
            [0.90, 1.0, 0.95, 0.80, 0.60],
            [0.40, 1.25],
            brown,
        )
    });
    f[6] = Some(Fin {
        high: 0.06,
        ..fin(
            0.64,
            0.70,
            0.070,
            [0.7, 0.95, 1.0, 0.9, 0.7],
            [0.60, 1.30],
            brown,
        )
    });
    Genes {
        long: 1.45,
        trunk: Trunk {
            back: [
                0.012, 0.020, 0.028, 0.034, 0.038, 0.039, 0.039, 0.037, 0.034, 0.030, 0.025, 0.018,
            ],
            belly: [
                0.012, 0.022, 0.032, 0.040, 0.043, 0.043, 0.042, 0.040, 0.036, 0.030, 0.024, 0.017,
            ],
            side: [
                0.022, 0.034, 0.041, 0.043, 0.041, 0.038, 0.036, 0.033, 0.028, 0.022, 0.015, 0.009,
            ],
            nose: 0.0,
        },
        jaw: Jaw {
            long: 0.105,
            line: -0.10,
            teeth: 0.0085,
            many: 15.0,
            front: 0.1,
            hook: 0.0,
            lips: 0.003,
            blade: 0.0,
            whorl: 0.0,
        },
        eye: Eye {
            at: 0.060,
            high: 0.325,
            half: 0.0082,
            iris: ink(70, 130, 170),
            stalk: 0.0,
            both: 0.0,
        },
        tail: Tail {
            long: 0.24,
            rays: [1.0, 0.86, 0.62, 0.46, 0.40, 0.42, 0.36],
            spread: 0.36,
            fringe: 0.02,
            veil: 0.30,
            root: brown.0,
            tip: brown.1,
        },
        fins: f,
        coat: Coat {
            back: ink(70, 54, 48),
            flank: ink(92, 74, 66),
            belly: ink(112, 94, 84),
            head: ink(84, 66, 58),
            masked: 0.3,
            down: 0.30,
            up: -0.60,
            scales: 0.0,
            spots: ink(54, 42, 38),
            spot: 0.012,
            strewn: 30.0,
            reach: -0.5,
            line: ink(140, 120, 108),
            lined: 0.35,
            gloss: 0.3,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare {
            frills: 0.030,
            ..Rare::default()
        },
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 1.45,
            loose: 0.45,
            sinks: 0.008,
            shoals: 1.0,
            day: [200.0, 900.0],
            night: [10.0, 200.0],
            hunts: 0.85,
            shy: 0.0,
            hours: Hours::Nocturnal,
            ..EASY
        },
    }
}

/// Mouth first, and most of the rest is what hides it.
fn monkfish() -> Genes {
    let (dark, pale) = (ink(52, 44, 30), ink(196, 206, 168));
    let sail = [0.55, 0.85, 1.0, 0.95, 0.65];
    let mut f = NONE;
    f[0] = Some(Fin {
        fringe: 0.05,
        ..fin(
            0.60,
            0.86,
            0.150,
            sail,
            [0.45, 1.10],
            (dark, ink(120, 124, 84)),
        )
    });
    f[3] = Some(Fin {
        fringe: 0.04,
        ..fin(
            0.64,
            0.86,
            0.130,
            sail,
            [0.45, 1.10],
            (dark, ink(70, 96, 100)),
        )
    });
    f[5] = Some(Fin {
        high: 0.215,
        fringe: 0.06,
        veil: 0.30,
        ..fin(
            0.33,
            0.45,
            0.30,
            [0.66, 0.95, 1.0, 0.98, 0.78],
            [-0.25, 1.15],
            (ink(120, 96, 58), pale),
        )
    });
    f[6] = Some(Fin {
        high: 0.08,
        ..fin(
            0.22,
            0.26,
            0.10,
            [0.9, 1.0, 0.9, 0.7, 0.5],
            [0.40, 1.25],
            (dark, pale),
        )
    });
    Genes {
        long: 0.95,
        trunk: Trunk {
            back: [
                0.024, 0.044, 0.066, 0.092, 0.112, 0.112, 0.096, 0.076, 0.058, 0.042, 0.030, 0.024,
            ],
            belly: [
                0.036, 0.056, 0.072, 0.086, 0.094, 0.090, 0.074, 0.056, 0.042, 0.032, 0.024, 0.020,
            ],
            side: [
                0.110, 0.158, 0.196, 0.220, 0.216, 0.180, 0.128, 0.086, 0.058, 0.038, 0.024, 0.014,
            ],
            nose: 0.0,
        },
        jaw: Jaw {
            long: 0.155,
            line: 0.10,
            teeth: 0.020,
            many: 11.0,
            front: 0.5,
            hook: 0.0,
            lips: 0.009,
            blade: 0.0,
            whorl: 0.0,
        },
        eye: Eye {
            at: 0.125,
            high: 0.410,
            half: 0.0150,
            iris: ink(70, 92, 110),
            stalk: 0.0,
            both: 0.0,
        },
        tail: Tail {
            long: 0.25,
            rays: [1.0, 0.98, 0.94, 0.92, 0.94, 0.98, 1.0],
            spread: 0.62,
            fringe: 0.03,
            veil: 0.15,
            root: dark,
            tip: ink(120, 110, 96),
        },
        fins: f,
        coat: Coat {
            back: ink(140, 104, 74),
            flank: ink(176, 134, 104),
            belly: ink(190, 176, 160),
            head: ink(150, 122, 80),
            masked: 0.6,
            down: -0.05,
            up: -0.70,
            scales: 0.0,
            spots: ink(30, 24, 18),
            spot: 0.0120,
            strewn: 190.0,
            reach: -0.35,
            line: ink(220, 224, 214),
            lined: 0.0,
            gloss: 0.05,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare {
            lure: 0.26,
            tags: 0.026,
            ..Rare::default()
        },
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.80,
            loose: 0.10,
            sinks: 0.050,
            shoals: 1.0,
            day: [40.0, 350.0],
            night: [40.0, 350.0],
            floor: 1.0,
            hunts: 1.0,
            shy: 0.0,
            hours: Hours::Cathemeral,
            ..EASY
        },
    }
}

/// Ten arms on a head that is mostly eyes, and a mantle that blows it along.
fn giant_squid() -> Genes {
    let red = (ink(104, 52, 48), ink(158, 102, 92));
    let mut f = NONE;
    f[5] = Some(Fin {
        high: 0.300,
        veil: 0.30,
        fringe: 0.0,
        ..fin(
            0.74,
            0.985,
            0.170,
            [0.30, 0.80, 1.0, 0.95, 0.55],
            [0.10, 1.20],
            red,
        )
    });
    Genes {
        long: 2.5,
        trunk: Trunk {
            back: [
                0.046, 0.054, 0.062, 0.066, 0.092, 0.108, 0.112, 0.106, 0.090, 0.066, 0.038, 0.010,
            ],
            belly: [
                0.046, 0.054, 0.062, 0.066, 0.092, 0.108, 0.112, 0.106, 0.090, 0.066, 0.038, 0.010,
            ],
            side: [
                0.050, 0.062, 0.074, 0.074, 0.094, 0.110, 0.114, 0.108, 0.092, 0.068, 0.040, 0.010,
            ],
            nose: 0.0,
        },
        jaw: Jaw {
            long: 0.030,
            line: 0.0,
            teeth: 0.0,
            many: 0.0,
            front: 0.0,
            hook: 0.0,
            lips: 0.0,
            blade: 0.0,
            whorl: 0.0,
        },
        eye: Eye {
            at: 0.085,
            high: 0.255,
            half: 0.0360,
            iris: ink(206, 196, 170),
            stalk: 0.0,
            both: 0.0,
        },
        // None: it ends in the tip of its mantle.
        tail: Tail {
            long: 0.0,
            rays: [1.0; 7],
            spread: 0.3,
            fringe: 0.0,
            veil: 0.0,
            root: red.0,
            tip: red.1,
        },
        fins: f,
        coat: Coat {
            back: ink(92, 46, 42),
            flank: ink(124, 74, 66),
            belly: ink(190, 142, 128),
            head: ink(108, 58, 52),
            masked: 0.6,
            down: 0.10,
            up: -0.45,
            scales: 0.0,
            spots: ink(216, 176, 164),
            spot: 0.0060,
            strewn: 120.0,
            reach: -0.9,
            line: red.1,
            lined: 0.0,
            gloss: 0.45,
            bands: 0.0,
            banded: 0.0,
            band: Vec3::ZERO,
            stripes: 0.0,
            stripe: Vec3::ZERO,
            rings: 0.0,
            ring: Vec3::ZERO,
        },
        rare: Rare {
            arms: 1.05,
            ..Rare::default()
        },
        glow: None,
        habits: Habits::NONE,
        way: Way {
            waves: 0.30,
            loose: 0.0,
            flaps: 0.25,
            jets: 1.0,
            sinks: 0.004,
            shoals: 1.0,
            day: [500.0, 950.0],
            night: [300.0, 700.0],
            hunts: 0.8,
            shy: 0.25,
            hours: Hours::Nocturnal,
            ..EASY
        },
    }
}
