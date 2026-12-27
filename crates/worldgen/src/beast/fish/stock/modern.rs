//! Twenty that live now, sixteen of the sea and four of rivers. Lengths, depths and
//! hours are rounded from what is commonly given of them.

use super::super::super::nature::Hours;
use super::{PLAIN, body, coat, fin, ink, tail};
use crate::beast::fish::{Coat, Eye, Fin, Genes, Jaw, Rare, Way};

/// All muscle, and warm; it folds its fins into slots and never stands still.
pub(super) fn bluefin_tuna() -> Genes {
    let mut g = body(
        2.0,
        [
            0.012, 0.042, 0.076, 0.104, 0.128, 0.143, 0.144, 0.126, 0.095, 0.058, 0.028, 0.011,
        ],
        [
            0.012, 0.04, 0.072, 0.101, 0.128, 0.146, 0.148, 0.126, 0.092, 0.055, 0.026, 0.011,
        ],
        [
            0.01, 0.032, 0.056, 0.079, 0.097, 0.106, 0.104, 0.087, 0.062, 0.037, 0.018, 0.012,
        ],
    );
    g.jaw = Jaw {
        long: 0.092,
        line: -0.22,
        teeth: 0.003,
        many: 16.0,
        front: 0.1,
        lips: 0.003,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.108,
        high: 0.285,
        half: 0.0155,
        iris: ink(190, 190, 180),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.245,
        [1.0, 0.62, 0.32, 0.18, 0.32, 0.62, 1.0],
        1.12,
        (ink(26, 32, 44), ink(60, 68, 82)),
    );
    g.fins[0] = Some(fin(
        0.325,
        0.545,
        0.12,
        [1.0, 0.74, 0.5, 0.36, 0.28],
        [0.2, 0.75],
        (ink(96, 84, 52), ink(170, 150, 80)),
    ));
    g.fins[1] = Some(fin(
        0.575,
        0.65,
        0.14,
        [1.0, 0.62, 0.36, 0.24, 0.18],
        [0.72, 1.22],
        (ink(196, 150, 30), ink(236, 196, 50)),
    ));
    g.fins[2] = Some(Fin {
        fringe: 0.05,
        ..fin(
            0.68,
            0.955,
            0.02,
            [1.0, 1.0, 0.9, 0.8, 0.7],
            [0.6, 0.7],
            (ink(196, 150, 30), ink(236, 196, 50)),
        )
    });
    g.fins[3] = Some(fin(
        0.64,
        0.71,
        0.13,
        [1.0, 0.62, 0.36, 0.24, 0.18],
        [0.72, 1.22],
        (ink(196, 150, 30), ink(236, 196, 50)),
    ));
    g.fins[4] = Some(Fin {
        fringe: 0.05,
        ..fin(
            0.735,
            0.955,
            0.018,
            [1.0, 1.0, 0.9, 0.8, 0.7],
            [0.6, 0.7],
            (ink(196, 150, 30), ink(236, 196, 50)),
        )
    });
    g.fins[5] = Some(Fin {
        high: 0.27,
        ..fin(
            0.265,
            0.315,
            0.205,
            [1.0, 0.84, 0.58, 0.34, 0.18],
            [0.95, 1.4],
            (ink(26, 32, 44), ink(60, 68, 82)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.06,
        ..fin(
            0.315,
            0.345,
            0.09,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.55, 1.1],
            (ink(120, 116, 110), ink(170, 168, 160)),
        )
    });
    g.coat = Coat {
        down: 0.2,
        up: -0.12,
        masked: 0.45,
        gloss: 1.0,
        ..coat(
            ink(20, 34, 62),
            ink(96, 122, 152),
            ink(226, 232, 236),
            ink(52, 66, 92),
        )
    };
    g.way = Way {
        waves: 0.55,
        loose: 0.05,
        shoals: 5.0,
        day: [0.0, 250.0],
        night: [0.0, 100.0],
        hunts: 1.0,
        shy: 0.35,
        close: 1.6,
        lines: 0.95,
        hours: Hours::Cathemeral,
        ..super::EASY
    };
    g
}

/// A third of it is sword, and it slashes with that. It warms its eyes and its
/// brain, to see in the cold below.
pub(super) fn swordfish() -> Genes {
    let mut g = body(
        2.1,
        [
            0.03, 0.054, 0.076, 0.094, 0.104, 0.102, 0.092, 0.076, 0.057, 0.039, 0.024, 0.013,
        ],
        [
            0.028, 0.054, 0.076, 0.094, 0.104, 0.104, 0.094, 0.078, 0.058, 0.038, 0.023, 0.012,
        ],
        [
            0.028, 0.044, 0.058, 0.07, 0.076, 0.076, 0.07, 0.058, 0.043, 0.029, 0.018, 0.014,
        ],
    );
    g.jaw = Jaw {
        long: 0.1,
        line: -0.25,
        lips: 0.003,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.075,
        high: 0.3,
        half: 0.023,
        iris: ink(70, 110, 150),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.27,
        [1.0, 0.62, 0.32, 0.18, 0.32, 0.62, 1.0],
        1.05,
        (ink(48, 42, 40), ink(92, 80, 72)),
    );
    g.fins[0] = Some(fin(
        0.15,
        0.25,
        0.2,
        [1.0, 0.72, 0.44, 0.26, 0.16],
        [0.35, 1.05],
        (ink(48, 42, 40), ink(92, 80, 72)),
    ));
    g.fins[1] = Some(fin(
        0.905,
        0.935,
        0.03,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.6, 1.1],
        (ink(48, 42, 40), ink(92, 80, 72)),
    ));
    g.fins[3] = Some(fin(
        0.665,
        0.755,
        0.12,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.45, 1.15],
        (ink(48, 42, 40), ink(92, 80, 72)),
    ));
    g.fins[4] = Some(fin(
        0.905,
        0.935,
        0.03,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.6, 1.1],
        (ink(48, 42, 40), ink(92, 80, 72)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.1,
        ..fin(
            0.23,
            0.285,
            0.215,
            [1.0, 0.86, 0.6, 0.36, 0.2],
            [0.7, 1.3],
            (ink(48, 42, 40), ink(92, 80, 72)),
        )
    });
    g.coat = Coat {
        down: 0.15,
        up: -0.25,
        masked: 0.35,
        gloss: 0.8,
        ..coat(
            ink(58, 52, 54),
            ink(122, 112, 110),
            ink(206, 202, 198),
            ink(82, 74, 72),
        )
    };
    g.rare = Rare {
        bill: 0.5,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.6,
        loose: 0.07,
        day: [250.0, 600.0],
        night: [0.0, 90.0],
        hunts: 1.0,
        shy: 0.1,
        hours: Hours::Cathemeral,
        ..super::EASY
    };
    g
}

/// Grey above and white below, with a hard line between.
pub(super) fn great_white() -> Genes {
    let mut g = body(
        4.0,
        [
            0.034, 0.05, 0.066, 0.086, 0.104, 0.116, 0.111, 0.092, 0.066, 0.042, 0.024, 0.017,
        ],
        [
            0.012, 0.036, 0.066, 0.092, 0.11, 0.118, 0.11, 0.088, 0.061, 0.038, 0.022, 0.015,
        ],
        [
            0.04, 0.052, 0.066, 0.082, 0.094, 0.099, 0.092, 0.074, 0.05, 0.031, 0.021, 0.019,
        ],
    );
    g.trunk.nose = 0.006;
    g.jaw = Jaw {
        long: 0.11,
        line: -0.42,
        teeth: 0.0195,
        many: 11.0,
        front: 0.35,
        lips: 0.003,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.078,
        high: 0.3,
        half: 0.0088,
        iris: ink(16, 16, 20),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.25,
        [1.0, 0.68, 0.36, 0.26, 0.36, 0.62, 0.82],
        0.96,
        (ink(66, 72, 78), ink(98, 104, 110)),
    );
    g.fins[0] = Some(fin(
        0.395,
        0.51,
        0.165,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.45, 1.1],
        (ink(66, 72, 78), ink(98, 104, 110)),
    ));
    g.fins[1] = Some(fin(
        0.86,
        0.885,
        0.024,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.6, 1.1],
        (ink(66, 72, 78), ink(98, 104, 110)),
    ));
    g.fins[3] = Some(fin(
        0.88,
        0.905,
        0.024,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.6, 1.1],
        (ink(66, 72, 78), ink(98, 104, 110)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.15,
        ..fin(
            0.25,
            0.335,
            0.245,
            [1.0, 0.8, 0.56, 0.34, 0.18],
            [0.6, 1.3],
            (ink(66, 72, 78), ink(98, 104, 110)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.66,
            0.71,
            0.065,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.55, 1.15],
            (ink(66, 72, 78), ink(98, 104, 110)),
        )
    });
    g.coat = Coat {
        down: 0.16,
        up: -0.02,
        masked: 0.1,
        gloss: 0.45,
        ..coat(
            ink(82, 88, 92),
            ink(176, 180, 180),
            ink(240, 240, 236),
            ink(88, 94, 98),
        )
    };
    g.rare = Rare {
        bill: 0.062,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.75,
        loose: 0.1,
        sinks: 0.012,
        day: [0.0, 250.0],
        night: [0.0, 150.0],
        hunts: 1.0,
        shy: 0.0,
        hours: Hours::Crepuscular,
        ..super::EASY
    };
    g
}

/// Its head is a wing, and all along its edge it feels the current of what
/// lies hidden in the sand.
pub(super) fn hammerhead() -> Genes {
    let mut g = body(
        2.5,
        [
            0.012, 0.026, 0.042, 0.062, 0.08, 0.092, 0.09, 0.076, 0.056, 0.037, 0.022, 0.015,
        ],
        [
            0.012, 0.026, 0.044, 0.064, 0.08, 0.088, 0.085, 0.071, 0.052, 0.034, 0.02, 0.014,
        ],
        [
            0.02, 0.034, 0.046, 0.058, 0.068, 0.073, 0.07, 0.058, 0.042, 0.027, 0.018, 0.014,
        ],
    );
    g.jaw = Jaw {
        long: 0.105,
        line: -0.62,
        teeth: 0.009,
        many: 13.0,
        front: 0.2,
        lips: 0.003,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.05,
        high: 0.26,
        half: 0.01,
        iris: ink(190, 170, 110),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.3,
        [1.0, 0.66, 0.34, 0.22, 0.26, 0.42, 0.5],
        0.88,
        (ink(84, 78, 76), ink(120, 112, 106)),
    );
    g.fins[0] = Some(fin(
        0.3,
        0.4,
        0.185,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.3, 1.0],
        (ink(84, 78, 76), ink(120, 112, 106)),
    ));
    g.fins[1] = Some(fin(
        0.83,
        0.865,
        0.036,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.6, 1.2],
        (ink(84, 78, 76), ink(120, 112, 106)),
    ));
    g.fins[3] = Some(fin(
        0.815,
        0.86,
        0.048,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.5, 1.15],
        (ink(84, 78, 76), ink(120, 112, 106)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.12,
        ..fin(
            0.255,
            0.325,
            0.165,
            [1.0, 0.8, 0.56, 0.36, 0.22],
            [0.55, 1.25],
            (ink(84, 78, 76), ink(120, 112, 106)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.61,
            0.66,
            0.062,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.5, 1.1],
            (ink(84, 78, 76), ink(120, 112, 106)),
        )
    });
    g.coat = Coat {
        down: 0.35,
        up: -0.2,
        masked: 0.2,
        gloss: 0.4,
        ..coat(
            ink(104, 96, 92),
            ink(142, 132, 124),
            ink(230, 224, 214),
            ink(112, 104, 98),
        )
    };
    g.rare = Rare {
        hammer: 0.148,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.85,
        loose: 0.15,
        sinks: 0.012,
        shoals: 6.0,
        close: 1.4,
        lines: 0.8,
        day: [10.0, 120.0],
        night: [20.0, 275.0],
        hunts: 0.8,
        shy: 0.3,
        hours: Hours::Nocturnal,
        ..super::EASY
    };
    g
}

/// It flies. Two horns that are no horns lead the water into its mouth, and it
/// sifts that for what is hardly there.
pub(super) fn manta() -> Genes {
    let mut g = body(
        1.75,
        [
            0.026, 0.042, 0.058, 0.074, 0.084, 0.084, 0.074, 0.058, 0.042, 0.029, 0.018, 0.009,
        ],
        [
            0.028, 0.04, 0.052, 0.06, 0.066, 0.064, 0.056, 0.044, 0.032, 0.022, 0.014, 0.008,
        ],
        [
            0.135, 0.155, 0.172, 0.19, 0.2, 0.196, 0.176, 0.14, 0.098, 0.06, 0.032, 0.009,
        ],
    );
    g.jaw = Jaw {
        long: 0.055,
        line: 0.02,
        lips: 0.006,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.06,
        high: 0.262,
        half: 0.0125,
        iris: ink(40, 34, 30),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.8,
        [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        0.012,
        (ink(22, 22, 28), ink(34, 34, 42)),
    );
    g.fins[0] = Some(fin(
        0.885,
        0.935,
        0.05,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.6, 1.1],
        (ink(22, 22, 28), ink(34, 34, 42)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.255,
        fringe: 0.0,
        veil: 0.05,
        ..fin(
            0.135,
            0.79,
            0.9,
            [0.62, 1.0, 0.6, 0.34, 0.16],
            [0.32, 0.72],
            (ink(22, 22, 28), ink(34, 34, 42)),
        )
    });
    g.coat = Coat {
        down: 0.1,
        up: -0.1,
        masked: 0.2,
        spots: ink(226, 230, 232),
        spot: 0.03,
        strewn: 0.0,
        gloss: 0.35,
        ..coat(
            ink(26, 26, 32),
            ink(30, 30, 36),
            ink(232, 234, 232),
            ink(24, 24, 30),
        )
    };
    g.rare = Rare {
        horns: 0.125,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.4,
        loose: 0.03,
        flaps: 1.0,
        sinks: 0.008,
        shoals: 2.0,
        day: [0.0, 40.0],
        night: [5.0, 120.0],
        hunts: 0.0,
        shy: 0.2,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// It keeps its mouth open to breathe, not to threaten. A second pair of jaws
/// in its throat pulls down what the first has.
pub(super) fn moray() -> Genes {
    let mut g = body(
        1.9,
        [
            0.016, 0.028, 0.036, 0.044, 0.05, 0.048, 0.045, 0.042, 0.038, 0.032, 0.024, 0.012,
        ],
        [
            0.018, 0.03, 0.038, 0.044, 0.048, 0.046, 0.043, 0.04, 0.036, 0.03, 0.022, 0.012,
        ],
        [
            0.013, 0.022, 0.028, 0.033, 0.035, 0.034, 0.032, 0.03, 0.027, 0.021, 0.014, 0.006,
        ],
    );
    g.jaw = Jaw {
        long: 0.074,
        line: 0.02,
        teeth: 0.006,
        many: 14.0,
        front: 0.4,
        lips: 0.004,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.04,
        high: 0.32,
        half: 0.007,
        iris: ink(150, 130, 190),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.05,
        [0.8, 0.92, 1.0, 1.0, 1.0, 0.92, 0.8],
        0.6,
        (ink(104, 84, 36), ink(66, 54, 28)),
    );
    g.fins[0] = Some(fin(
        0.12,
        0.975,
        0.032,
        [0.55, 1.0, 1.0, 0.95, 0.8],
        [0.9, 0.9],
        (ink(104, 84, 36), ink(66, 54, 28)),
    ));
    g.fins[3] = Some(fin(
        0.46,
        0.975,
        0.02,
        [0.5, 1.0, 1.0, 0.95, 0.8],
        [0.9, 0.9],
        (ink(104, 84, 36), ink(66, 54, 28)),
    ));
    g.coat = Coat {
        down: 0.3,
        up: -0.6,
        masked: 0.5,
        spots: ink(48, 36, 20),
        spot: 0.0062,
        strewn: 230.0,
        reach: -0.7,
        gloss: 0.35,
        ..coat(
            ink(126, 104, 48),
            ink(150, 122, 62),
            ink(178, 150, 90),
            ink(128, 122, 56),
        )
    };
    g.way = Way {
        waves: 1.6,
        loose: 0.45,
        sinks: 0.015,
        day: [2.0, 50.0],
        night: [2.0, 50.0],
        floor: 0.8,
        hunts: 0.9,
        shy: 0.15,
        hours: Hours::Nocturnal,
        ..super::EASY
    };
    g
}

/// It drives small fish into a corner with its fans. The spines before its
/// back fin are full of poison.
pub(super) fn lionfish() -> Genes {
    let mut g = body(
        0.27,
        [
            0.034, 0.066, 0.096, 0.122, 0.138, 0.14, 0.13, 0.112, 0.088, 0.064, 0.048, 0.042,
        ],
        [
            0.04, 0.07, 0.098, 0.12, 0.132, 0.134, 0.126, 0.108, 0.084, 0.062, 0.046, 0.04,
        ],
        [
            0.034, 0.056, 0.074, 0.088, 0.094, 0.092, 0.083, 0.069, 0.052, 0.036, 0.025, 0.018,
        ],
    );
    g.jaw = Jaw {
        long: 0.095,
        line: 0.12,
        teeth: 0.004,
        many: 10.0,
        front: 0.1,
        lips: 0.007,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.105,
        high: 0.355,
        half: 0.021,
        iris: ink(196, 150, 90),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.27,
        [0.8, 0.92, 1.0, 1.0, 1.0, 0.92, 0.8],
        0.5,
        (ink(176, 150, 120), ink(236, 224, 200)),
    );
    g.fins[0] = Some(Fin {
        fringe: 0.62,
        veil: 0.1,
        ..fin(
            0.17,
            0.56,
            0.3,
            [0.78, 1.0, 1.0, 0.9, 0.62],
            [-0.1, 0.55],
            (ink(116, 34, 24), ink(236, 214, 190)),
        )
    });
    g.fins[1] = Some(fin(
        0.6,
        0.8,
        0.22,
        [0.8, 1.0, 0.95, 0.75, 0.5],
        [0.35, 0.95],
        (ink(170, 130, 100), ink(236, 224, 200)),
    ));
    g.fins[3] = Some(fin(
        0.64,
        0.8,
        0.21,
        [0.8, 1.0, 0.95, 0.75, 0.5],
        [0.35, 0.95],
        (ink(150, 110, 84), ink(230, 214, 190)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.2,
        stands: 0.45,
        fringe: 0.6,
        veil: 0.2,
        ..fin(
            0.24,
            0.33,
            0.52,
            [0.86, 1.0, 0.98, 0.84, 0.6],
            [-0.15, 1.3],
            (ink(116, 34, 24), ink(236, 214, 190)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        fringe: 0.1,
        ..fin(
            0.27,
            0.33,
            0.3,
            [0.9, 1.0, 0.9, 0.7, 0.5],
            [0.35, 1.05],
            (ink(116, 34, 24), ink(236, 214, 190)),
        )
    });
    g.coat = Coat {
        down: 0.0,
        up: -0.7,
        masked: 0.2,
        bands: 8.0,
        banded: 0.52,
        band: ink(116, 34, 26),
        gloss: 0.3,
        ..coat(
            ink(150, 58, 40),
            ink(228, 204, 180),
            ink(238, 224, 206),
            ink(160, 70, 50),
        )
    };
    g.rare = Rare {
        tags: 0.02,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.8,
        loose: 0.1,
        flaps: 0.55,
        shoals: 2.0,
        day: [2.0, 50.0],
        night: [2.0, 50.0],
        hunts: 0.9,
        shy: 0.05,
        hours: Hours::Crepuscular,
        ..super::EASY
    };
    g
}

/// The heaviest of all fish with bones, and it looks like a head that swims.
/// It has no tail, and sculls with the two tall fins.
pub(super) fn sunfish() -> Genes {
    let mut g = body(
        1.8,
        [
            0.075, 0.125, 0.185, 0.245, 0.292, 0.322, 0.334, 0.332, 0.322, 0.306, 0.288, 0.27,
        ],
        [
            0.08, 0.125, 0.18, 0.235, 0.282, 0.319, 0.336, 0.34, 0.33, 0.314, 0.294, 0.272,
        ],
        [
            0.04, 0.056, 0.074, 0.09, 0.1, 0.104, 0.1, 0.09, 0.074, 0.054, 0.034, 0.014,
        ],
    );
    g.jaw = Jaw {
        long: 0.038,
        line: 0.0,
        teeth: 0.004,
        many: 8.0,
        front: 0.1,
        lips: 0.006,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.135,
        high: 0.3,
        half: 0.0165,
        iris: ink(60, 70, 80),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.115,
        [0.82, 1.0, 0.92, 1.0, 0.92, 1.0, 0.82],
        0.1,
        (ink(86, 94, 102), ink(120, 130, 138)),
    );
    g.tail.fringe = 0.05;
    g.fins[0] = Some(fin(
        0.79,
        0.955,
        0.6,
        [0.8, 1.0, 0.72, 0.42, 0.22],
        [0.05, 0.42],
        (ink(86, 94, 102), ink(120, 130, 138)),
    ));
    g.fins[3] = Some(fin(
        0.79,
        0.955,
        0.56,
        [0.8, 1.0, 0.72, 0.42, 0.22],
        [0.05, 0.42],
        (ink(86, 94, 102), ink(120, 130, 138)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.27,
        stands: 0.8,
        ..fin(
            0.325,
            0.375,
            0.12,
            [0.8, 0.92, 1.0, 1.0, 1.0],
            [0.5, 1.3],
            (ink(86, 94, 102), ink(120, 130, 138)),
        )
    });
    g.coat = Coat {
        down: 0.2,
        up: -0.45,
        masked: 0.2,
        spots: ink(206, 212, 214),
        spot: 0.013,
        strewn: 52.0,
        reach: -0.6,
        gloss: 0.4,
        ..coat(
            ink(92, 104, 114),
            ink(146, 158, 164),
            ink(206, 212, 210),
            ink(112, 124, 132),
        )
    };
    g.way = Way {
        waves: 0.35,
        loose: 0.02,
        flaps: 0.85,
        day: [5.0, 300.0],
        night: [5.0, 60.0],
        hunts: 0.1,
        shy: 0.2,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// It is born upright like any fish. Then one eye wanders over to the other,
/// and it lies down on its side for good.
pub(super) fn halibut() -> Genes {
    let mut g = body(
        1.6,
        [
            0.026, 0.064, 0.104, 0.146, 0.182, 0.202, 0.202, 0.182, 0.144, 0.1, 0.06, 0.034,
        ],
        [
            0.028, 0.064, 0.102, 0.144, 0.18, 0.2, 0.2, 0.18, 0.142, 0.098, 0.058, 0.034,
        ],
        [
            0.014, 0.026, 0.035, 0.041, 0.044, 0.044, 0.041, 0.035, 0.028, 0.02, 0.013, 0.008,
        ],
    );
    g.jaw = Jaw {
        long: 0.095,
        line: -0.1,
        teeth: 0.008,
        many: 14.0,
        front: 0.2,
        lips: 0.005,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.1,
        high: 0.32,
        half: 0.015,
        iris: ink(226, 150, 40),
        stalk: 0.0,
        both: 1.0,
    };
    g.tail = tail(
        0.19,
        [1.0, 0.86, 0.62, 0.46, 0.62, 0.86, 1.0],
        0.62,
        (ink(84, 74, 54), ink(116, 104, 78)),
    );
    g.fins[0] = Some(fin(
        0.125,
        0.93,
        0.085,
        [0.3, 0.62, 1.0, 0.86, 0.36],
        [0.75, 0.75],
        (ink(84, 74, 54), ink(116, 104, 78)),
    ));
    g.fins[3] = Some(fin(
        0.29,
        0.93,
        0.085,
        [0.35, 0.72, 1.0, 0.84, 0.36],
        [0.75, 0.75],
        (ink(84, 74, 54), ink(116, 104, 78)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.25,
        ..fin(
            0.25,
            0.28,
            0.11,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.7, 1.3],
            (ink(84, 74, 54), ink(116, 104, 78)),
        )
    });
    g.coat = Coat {
        down: 0.2,
        up: -0.9,
        masked: 0.2,
        spots: ink(48, 44, 34),
        spot: 0.018,
        strewn: 110.0,
        reach: -1.0,
        gloss: 0.2,
        ..coat(
            ink(96, 86, 62),
            ink(104, 94, 68),
            ink(120, 108, 80),
            ink(98, 88, 64),
        )
    };
    g.way = Way {
        waves: 0.95,
        loose: 0.1,
        sinks: 0.012,
        day: [30.0, 400.0],
        night: [30.0, 300.0],
        floor: 0.85,
        tips: 1.45,
        hunts: 0.9,
        shy: 0.15,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// As long as a finger. It lives in the arms of an anemone; here it has none.
pub(super) fn clownfish() -> Genes {
    let mut g = body(
        0.078,
        [
            0.05, 0.094, 0.13, 0.16, 0.184, 0.194, 0.186, 0.166, 0.136, 0.104, 0.08, 0.07,
        ],
        [
            0.05, 0.09, 0.124, 0.152, 0.176, 0.186, 0.18, 0.16, 0.13, 0.1, 0.078, 0.068,
        ],
        [
            0.044, 0.066, 0.08, 0.09, 0.094, 0.092, 0.084, 0.072, 0.056, 0.042, 0.031, 0.024,
        ],
    );
    g.jaw = Jaw {
        long: 0.05,
        line: 0.05,
        lips: 0.008,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.11,
        high: 0.31,
        half: 0.026,
        iris: ink(200, 110, 40),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.23,
        [0.8, 0.92, 1.0, 1.0, 1.0, 0.92, 0.8],
        0.5,
        (ink(230, 104, 28), ink(26, 20, 20)),
    );
    g.fins[0] = Some(fin(
        0.27,
        0.58,
        0.11,
        [0.7, 1.0, 0.95, 0.8, 0.6],
        [0.3, 0.9],
        (ink(226, 92, 22), ink(24, 18, 18)),
    ));
    g.fins[1] = Some(fin(
        0.6,
        0.84,
        0.15,
        [0.7, 0.95, 1.0, 0.9, 0.6],
        [0.35, 0.95],
        (ink(226, 92, 22), ink(24, 18, 18)),
    ));
    g.fins[3] = Some(fin(
        0.62,
        0.83,
        0.15,
        [0.7, 0.95, 1.0, 0.9, 0.6],
        [0.35, 0.95],
        (ink(226, 92, 22), ink(24, 18, 18)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.22,
        stands: 0.85,
        ..fin(
            0.3,
            0.36,
            0.22,
            [0.8, 0.95, 1.0, 0.95, 0.8],
            [0.3, 1.3],
            (ink(226, 92, 22), ink(24, 18, 18)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.31,
            0.36,
            0.18,
            [1.0, 0.95, 0.85, 0.7, 0.5],
            [0.4, 1.1],
            (ink(226, 92, 22), ink(24, 18, 18)),
        )
    });
    g.coat = Coat {
        down: 0.3,
        up: -0.7,
        masked: 0.2,
        bands: 3.0,
        banded: 0.42,
        band: ink(240, 240, 236),
        gloss: 0.35,
        ..coat(
            ink(222, 84, 18),
            ink(236, 104, 26),
            ink(240, 140, 60),
            ink(226, 92, 22),
        )
    };
    g.way = Way {
        waves: 0.8,
        loose: 0.14,
        flaps: 0.45,
        shoals: 5.0,
        close: 1.8,
        lines: 0.3,
        day: [1.0, 15.0],
        night: [1.0, 15.0],
        hunts: 0.0,
        shy: 0.7,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// A disc with a snout, and a white thread longer than itself.
pub(super) fn moorish_idol() -> Genes {
    let mut g = body(
        0.155,
        [
            0.02, 0.046, 0.094, 0.19, 0.296, 0.345, 0.334, 0.268, 0.176, 0.1, 0.062, 0.052,
        ],
        [
            0.022, 0.046, 0.08, 0.16, 0.26, 0.319, 0.322, 0.264, 0.174, 0.098, 0.06, 0.05,
        ],
        [
            0.018, 0.032, 0.046, 0.062, 0.072, 0.072, 0.066, 0.055, 0.041, 0.028, 0.019, 0.014,
        ],
    );
    g.jaw = Jaw {
        long: 0.04,
        line: 0.0,
        lips: 0.007,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.15,
        high: 0.37,
        half: 0.02,
        iris: ink(50, 40, 36),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.17,
        [1.0, 0.94, 0.86, 0.82, 0.86, 0.94, 1.0],
        0.5,
        (ink(22, 20, 22), ink(28, 26, 28)),
    );
    g.fins[0] = Some(Fin {
        veil: 0.35,
        ..fin(
            0.3,
            0.88,
            0.86,
            [1.0, 0.3, 0.17, 0.13, 0.08],
            [1.02, 0.62],
            (ink(236, 214, 80), ink(240, 238, 226)),
        )
    });
    g.fins[3] = Some(fin(
        0.5,
        0.88,
        0.23,
        [0.5, 1.0, 0.7, 0.4, 0.2],
        [0.55, 0.7],
        (ink(236, 214, 80), ink(240, 238, 226)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.24,
        stands: 0.7,
        ..fin(
            0.3,
            0.34,
            0.17,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.6, 1.35],
            (ink(60, 56, 50), ink(200, 196, 180)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.31,
            0.35,
            0.17,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.4, 1.0],
            (ink(24, 22, 24), ink(24, 22, 24)),
        )
    });
    g.coat = Coat {
        down: 0.55,
        up: -0.55,
        masked: 0.85,
        bands: 3.0,
        banded: 0.62,
        band: ink(22, 20, 22),
        gloss: 0.3,
        ..coat(
            ink(240, 238, 226),
            ink(240, 220, 96),
            ink(238, 234, 222),
            ink(238, 236, 226),
        )
    };
    g.way = Way {
        waves: 0.7,
        loose: 0.05,
        flaps: 0.6,
        shoals: 4.0,
        close: 1.7,
        lines: 0.5,
        day: [3.0, 60.0],
        night: [3.0, 60.0],
        floor: 0.3,
        hunts: 0.0,
        shy: 0.7,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// Older than most, and armoured in rows. It feels the ground with its barbels
/// and puts out its mouth like a hose.
pub(super) fn sturgeon() -> Genes {
    let mut g = body(
        2.4,
        [
            0.012, 0.02, 0.032, 0.052, 0.066, 0.071, 0.069, 0.061, 0.048, 0.035, 0.024, 0.016,
        ],
        [
            0.01, 0.018, 0.03, 0.048, 0.06, 0.064, 0.062, 0.054, 0.043, 0.031, 0.021, 0.014,
        ],
        [
            0.018, 0.026, 0.038, 0.05, 0.056, 0.058, 0.055, 0.047, 0.037, 0.026, 0.017, 0.01,
        ],
    );
    g.trunk.nose = 0.01;
    g.jaw = Jaw {
        long: 0.052,
        line: -0.75,
        lips: 0.007,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.115,
        high: 0.3,
        half: 0.0078,
        iris: ink(170, 170, 150),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.24,
        [1.0, 0.66, 0.36, 0.24, 0.28, 0.36, 0.42],
        0.72,
        (ink(48, 52, 54), ink(84, 88, 88)),
    );
    g.fins[0] = Some(fin(
        0.79,
        0.885,
        0.085,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.4, 1.05],
        (ink(48, 52, 54), ink(84, 88, 88)),
    ));
    g.fins[3] = Some(fin(
        0.86,
        0.91,
        0.07,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.55, 1.15],
        (ink(48, 52, 54), ink(84, 88, 88)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.08,
        ..fin(
            0.215,
            0.27,
            0.13,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.6, 1.25],
            (ink(48, 52, 54), ink(84, 88, 88)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.06,
        ..fin(
            0.7,
            0.735,
            0.06,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.6, 1.2],
            (ink(48, 52, 54), ink(84, 88, 88)),
        )
    });
    g.coat = Coat {
        down: 0.15,
        up: -0.4,
        masked: 0.3,
        gloss: 0.35,
        ..coat(
            ink(56, 62, 64),
            ink(92, 98, 94),
            ink(212, 210, 196),
            ink(74, 78, 76),
        )
    };
    g.rare = Rare {
        barbel: 0.05,
        scutes: 0.03,
        bill: 0.055,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.95,
        loose: 0.16,
        sinks: 0.008,
        shoals: 2.0,
        day: [10.0, 160.0],
        night: [5.0, 100.0],
        floor: 0.7,
        hunts: 0.35,
        shy: 0.3,
        hours: Hours::Nocturnal,
        ..super::EASY
    };
    g
}

/// A tube of muscle with knives in it. It hangs still, and then it is there.
pub(super) fn barracuda() -> Genes {
    let mut g = body(
        1.15,
        [
            0.016, 0.027, 0.038, 0.05, 0.06, 0.064, 0.064, 0.062, 0.055, 0.045, 0.034, 0.024,
        ],
        [
            0.02, 0.032, 0.043, 0.054, 0.062, 0.066, 0.066, 0.062, 0.054, 0.044, 0.033, 0.023,
        ],
        [
            0.014, 0.023, 0.031, 0.039, 0.045, 0.048, 0.048, 0.045, 0.038, 0.029, 0.02, 0.013,
        ],
    );
    g.jaw = Jaw {
        long: 0.128,
        line: 0.12,
        teeth: 0.019,
        many: 11.0,
        front: 0.6,
        lips: 0.003,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.125,
        high: 0.33,
        half: 0.014,
        iris: ink(200, 200, 170),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.185,
        [1.0, 0.86, 0.62, 0.46, 0.62, 0.86, 1.0],
        0.66,
        (ink(60, 74, 80), ink(120, 136, 140)),
    );
    g.fins[0] = Some(fin(
        0.435,
        0.5,
        0.075,
        [1.0, 0.85, 0.65, 0.45, 0.3],
        [0.35, 1.0],
        (ink(60, 74, 80), ink(120, 136, 140)),
    ));
    g.fins[1] = Some(fin(
        0.735,
        0.82,
        0.09,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.4, 1.05],
        (ink(60, 74, 80), ink(120, 136, 140)),
    ));
    g.fins[3] = Some(fin(
        0.735,
        0.82,
        0.09,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.4, 1.05],
        (ink(60, 74, 80), ink(120, 136, 140)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.2,
        ..fin(
            0.265,
            0.295,
            0.1,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.7, 1.3],
            (ink(60, 74, 80), ink(120, 136, 140)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.39,
            0.42,
            0.075,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.6, 1.15],
            (ink(60, 74, 80), ink(120, 136, 140)),
        )
    });
    g.coat = Coat {
        down: 0.28,
        up: -0.3,
        masked: 0.35,
        scales: 0.011,
        spots: ink(34, 40, 42),
        spot: 0.0115,
        strewn: 18.0,
        reach: -0.35,
        gloss: 1.0,
        ..coat(
            ink(66, 84, 92),
            ink(168, 184, 188),
            ink(232, 236, 234),
            ink(116, 130, 132),
        )
    };
    g.way = Way {
        waves: 0.8,
        loose: 0.1,
        shoals: 3.0,
        close: 1.4,
        lines: 0.7,
        day: [1.0, 40.0],
        night: [1.0, 60.0],
        hunts: 1.0,
        shy: 0.05,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// A box of bone with a fish in it: only its fins, its mouth and its eyes can
/// move. Frightened, it gives off poison.
pub(super) fn cowfish() -> Genes {
    let mut g = body(
        0.21,
        [
            0.034, 0.072, 0.122, 0.16, 0.166, 0.16, 0.153, 0.146, 0.112, 0.056, 0.03, 0.024,
        ],
        [
            0.036, 0.066, 0.098, 0.118, 0.126, 0.128, 0.128, 0.124, 0.094, 0.048, 0.027, 0.022,
        ],
        [
            0.032, 0.056, 0.084, 0.104, 0.116, 0.12, 0.119, 0.106, 0.074, 0.037, 0.022, 0.014,
        ],
    );
    g.jaw = Jaw {
        long: 0.036,
        line: -0.3,
        teeth: 0.01,
        many: 4.0,
        front: 0.1,
        lips: 0.011,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.13,
        high: 0.385,
        half: 0.026,
        iris: ink(120, 140, 190),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.42,
        [0.8, 0.94, 1.0, 1.0, 1.0, 0.94, 0.8],
        0.2,
        (ink(110, 104, 40), ink(90, 86, 34)),
    );
    g.fins[0] = Some(fin(
        0.7,
        0.77,
        0.17,
        [0.8, 1.0, 1.0, 0.8, 0.6],
        [0.4, 1.1],
        (ink(110, 104, 40), ink(170, 160, 80)),
    ));
    g.fins[3] = Some(fin(
        0.735,
        0.8,
        0.15,
        [0.8, 1.0, 1.0, 0.8, 0.6],
        [0.4, 1.1],
        (ink(110, 104, 40), ink(170, 160, 80)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.22,
        stands: 0.8,
        ..fin(
            0.3,
            0.35,
            0.16,
            [0.8, 1.0, 1.0, 0.85, 0.6],
            [0.3, 1.3],
            (ink(110, 104, 40), ink(170, 160, 80)),
        )
    });
    g.coat = Coat {
        down: 0.2,
        up: -0.6,
        masked: 0.2,
        spots: ink(150, 190, 206),
        spot: 0.012,
        strewn: 78.0,
        reach: -0.6,
        gloss: 0.35,
        ..coat(
            ink(136, 130, 52),
            ink(176, 168, 78),
            ink(216, 206, 130),
            ink(150, 142, 62),
        )
    };
    g.rare = Rare {
        armour: 0.45,
        horns: 0.105,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.6,
        loose: 0.04,
        flaps: 0.95,
        sinks: 0.005,
        day: [2.0, 50.0],
        night: [2.0, 50.0],
        floor: 0.55,
        hunts: 0.1,
        shy: 0.4,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// The longest of all fish with bones. It hangs upright in the dark, and those
/// who saw one at the top told of serpents.
pub(super) fn oarfish() -> Genes {
    let mut g = body(
        5.2,
        [
            0.013, 0.024, 0.03, 0.034, 0.036, 0.035, 0.033, 0.03, 0.026, 0.02, 0.013, 0.005,
        ],
        [
            0.014, 0.024, 0.03, 0.033, 0.035, 0.034, 0.032, 0.029, 0.025, 0.019, 0.012, 0.004,
        ],
        [
            0.007, 0.011, 0.013, 0.014, 0.014, 0.013, 0.012, 0.011, 0.009, 0.007, 0.005, 0.002,
        ],
    );
    g.jaw = Jaw {
        long: 0.022,
        line: 0.1,
        lips: 0.002,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.024,
        high: 0.3,
        half: 0.0056,
        iris: ink(210, 210, 200),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.0,
        [0.8, 0.92, 1.0, 1.0, 1.0, 0.92, 0.8],
        0.4,
        (ink(190, 28, 36), ink(232, 60, 60)),
    );
    g.fins[0] = Some(Fin {
        fringe: 0.3,
        veil: 0.35,
        ..fin(
            0.1,
            0.125,
            0.13,
            [1.0, 0.92, 0.8, 0.64, 0.46],
            [0.05, 0.75],
            (ink(190, 28, 36), ink(232, 60, 60)),
        )
    });
    g.fins[1] = Some(Fin {
        fringe: 0.05,
        ..fin(
            0.13,
            0.985,
            0.044,
            [1.0, 1.0, 0.95, 0.8, 0.5],
            [0.7, 0.7],
            (ink(190, 28, 36), ink(232, 60, 60)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.04,
        veil: 0.4,
        ..fin(
            0.1,
            0.108,
            0.19,
            [1.0, 0.9, 0.5, 0.25, 0.1],
            [0.95, 1.15],
            (ink(190, 28, 36), ink(232, 60, 60)),
        )
    });
    g.coat = Coat {
        down: 0.4,
        up: -0.7,
        masked: 0.4,
        spots: ink(46, 52, 66),
        spot: 0.0042,
        strewn: 90.0,
        reach: -0.7,
        gloss: 1.0,
        ..coat(
            ink(110, 124, 140),
            ink(180, 190, 198),
            ink(208, 214, 216),
            ink(92, 98, 112),
        )
    };
    g.way = Way {
        waves: 1.25,
        loose: 0.18,
        day: [250.0, 800.0],
        night: [150.0, 600.0],
        hunts: 0.0,
        shy: 0.4,
        hours: Hours::Cathemeral,
        ..super::EASY
    };
    g
}

/// Its teeth have grown together to a beak, and with that it bites off coral.
/// Much white sand has been through one of these.
pub(super) fn parrotfish() -> Genes {
    let mut g = body(
        0.44,
        [
            0.04, 0.076, 0.108, 0.134, 0.154, 0.162, 0.158, 0.142, 0.114, 0.083, 0.06, 0.05,
        ],
        [
            0.044, 0.078, 0.106, 0.13, 0.148, 0.156, 0.152, 0.136, 0.108, 0.079, 0.057, 0.048,
        ],
        [
            0.036, 0.056, 0.071, 0.082, 0.088, 0.088, 0.082, 0.071, 0.055, 0.039, 0.027, 0.02,
        ],
    );
    g.jaw = Jaw {
        long: 0.042,
        line: -0.02,
        teeth: 0.017,
        many: 5.0,
        front: 0.25,
        lips: 0.006,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.125,
        high: 0.345,
        half: 0.0155,
        iris: ink(230, 170, 60),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.22,
        [1.0, 0.8, 0.66, 0.6, 0.66, 0.8, 1.0],
        0.56,
        (ink(90, 170, 170), ink(60, 130, 190)),
    );
    g.fins[0] = Some(fin(
        0.26,
        0.88,
        0.072,
        [0.8, 1.0, 1.0, 0.95, 0.8],
        [0.75, 0.75],
        (ink(206, 92, 110), ink(70, 150, 190)),
    ));
    g.fins[3] = Some(fin(
        0.6,
        0.88,
        0.072,
        [0.8, 1.0, 1.0, 0.95, 0.8],
        [0.75, 0.75],
        (ink(206, 92, 110), ink(70, 150, 190)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.24,
        stands: 0.35,
        ..fin(
            0.265,
            0.31,
            0.2,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.55, 1.3],
            (ink(60, 130, 180), ink(90, 160, 200)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.3,
            0.335,
            0.12,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.5, 1.1],
            (ink(206, 92, 110), ink(70, 150, 190)),
        )
    });
    g.coat = Coat {
        down: 0.25,
        up: -0.45,
        masked: 0.5,
        scales: 0.038,
        line: ink(226, 120, 120),
        lined: 0.7,
        gloss: 0.45,
        ..coat(
            ink(46, 148, 142),
            ink(82, 176, 152),
            ink(150, 196, 160),
            ink(60, 156, 168),
        )
    };
    g.way = Way {
        waves: 0.8,
        loose: 0.08,
        flaps: 0.75,
        shoals: 5.0,
        close: 1.8,
        lines: 0.4,
        day: [2.0, 25.0],
        night: [2.0, 25.0],
        floor: 0.35,
        hunts: 0.1,
        shy: 0.6,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// All its fins to drive it are at the back, so it goes off like an arrow.
pub(super) fn pike() -> Genes {
    let mut g = body(
        0.95,
        [
            0.016, 0.028, 0.038, 0.05, 0.064, 0.072, 0.075, 0.075, 0.07, 0.057, 0.038, 0.027,
        ],
        [
            0.02, 0.034, 0.044, 0.054, 0.066, 0.073, 0.075, 0.074, 0.068, 0.055, 0.036, 0.026,
        ],
        [
            0.026, 0.034, 0.038, 0.044, 0.05, 0.053, 0.054, 0.052, 0.046, 0.036, 0.023, 0.013,
        ],
    );
    g.jaw = Jaw {
        long: 0.12,
        line: -0.02,
        teeth: 0.0095,
        many: 16.0,
        front: 0.4,
        lips: 0.004,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.118,
        high: 0.365,
        half: 0.012,
        iris: ink(222, 190, 70),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.16,
        [1.0, 0.86, 0.62, 0.46, 0.62, 0.86, 1.0],
        0.66,
        (ink(96, 72, 36), ink(176, 120, 52)),
    );
    g.fins[0] = Some(fin(
        0.785,
        0.89,
        0.105,
        [0.7, 1.0, 0.96, 0.8, 0.6],
        [0.35, 1.0],
        (ink(96, 72, 36), ink(176, 120, 52)),
    ));
    g.fins[3] = Some(fin(
        0.8,
        0.895,
        0.095,
        [0.7, 1.0, 0.96, 0.8, 0.6],
        [0.35, 1.0],
        (ink(96, 72, 36), ink(176, 120, 52)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.09,
        ..fin(
            0.245,
            0.28,
            0.105,
            [0.8, 1.0, 0.95, 0.8, 0.6],
            [0.6, 1.25],
            (ink(96, 72, 36), ink(176, 120, 52)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.545,
            0.58,
            0.09,
            [0.8, 1.0, 0.95, 0.8, 0.6],
            [0.6, 1.2],
            (ink(96, 72, 36), ink(176, 120, 52)),
        )
    });
    g.coat = Coat {
        down: 0.25,
        up: -0.4,
        masked: 0.25,
        scales: 0.009,
        spots: ink(206, 204, 140),
        spot: 0.0088,
        strewn: 120.0,
        reach: -0.3,
        gloss: 0.5,
        ..coat(
            ink(56, 66, 38),
            ink(92, 100, 54),
            ink(214, 206, 156),
            ink(76, 82, 46),
        )
    };
    g.way = Way {
        waves: 0.85,
        loose: 0.12,
        day: [0.0, 15.0],
        night: [0.0, 15.0],
        hunts: 1.0,
        shy: 0.05,
        hours: Hours::Crepuscular,
        ..super::EASY
    };
    g
}

/// As heavy as a man, and hardly any eyes: it tastes with its whiskers and
/// hears with its bladder.
pub(super) fn wels() -> Genes {
    let mut g = body(
        1.7,
        [
            0.018, 0.034, 0.05, 0.063, 0.072, 0.073, 0.069, 0.062, 0.054, 0.045, 0.034, 0.02,
        ],
        [
            0.026, 0.042, 0.058, 0.072, 0.08, 0.08, 0.072, 0.062, 0.052, 0.043, 0.032, 0.019,
        ],
        [
            0.052, 0.072, 0.086, 0.092, 0.088, 0.079, 0.066, 0.053, 0.04, 0.028, 0.017, 0.007,
        ],
    );
    g.jaw = Jaw {
        long: 0.074,
        line: 0.05,
        teeth: 0.004,
        many: 14.0,
        front: 0.0,
        lips: 0.009,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.058,
        high: 0.35,
        half: 0.006,
        iris: ink(180, 170, 120),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.085,
        [0.8, 0.92, 1.0, 1.0, 1.0, 0.92, 0.8],
        0.62,
        (ink(52, 50, 46), ink(84, 80, 70)),
    );
    g.fins[0] = Some(fin(
        0.27,
        0.295,
        0.055,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.4, 1.0],
        (ink(52, 50, 46), ink(84, 80, 70)),
    ));
    g.fins[3] = Some(fin(
        0.42,
        0.97,
        0.066,
        [0.7, 1.0, 1.0, 0.95, 0.8],
        [0.75, 0.75],
        (ink(52, 50, 46), ink(84, 80, 70)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.1,
        ..fin(
            0.2,
            0.24,
            0.135,
            [0.9, 1.0, 0.9, 0.7, 0.5],
            [0.5, 1.25],
            (ink(52, 50, 46), ink(84, 80, 70)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.395,
            0.42,
            0.06,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.5, 1.1],
            (ink(52, 50, 46), ink(84, 80, 70)),
        )
    });
    g.coat = Coat {
        down: 0.2,
        up: -0.45,
        masked: 0.4,
        spots: ink(130, 122, 92),
        spot: 0.014,
        strewn: 80.0,
        reach: -0.2,
        gloss: 0.55,
        ..coat(
            ink(54, 56, 54),
            ink(92, 90, 78),
            ink(204, 196, 172),
            ink(60, 60, 56),
        )
    };
    g.rare = Rare {
        whiskers: 0.29,
        ..Rare::default()
    };
    g.way = Way {
        waves: 1.25,
        loose: 0.28,
        sinks: 0.01,
        day: [0.0, 30.0],
        night: [0.0, 30.0],
        floor: 0.75,
        hunts: 0.9,
        shy: 0.1,
        hours: Hours::Nocturnal,
        ..super::EASY
    };
    g
}

/// A carp that people have painted, by choosing, for two hundred years.
pub(super) fn koi() -> Genes {
    let mut g = body(
        0.55,
        [
            0.032, 0.06, 0.086, 0.108, 0.126, 0.134, 0.13, 0.114, 0.088, 0.062, 0.044, 0.036,
        ],
        [
            0.036, 0.062, 0.084, 0.104, 0.12, 0.126, 0.122, 0.106, 0.081, 0.057, 0.04, 0.033,
        ],
        [
            0.036, 0.056, 0.071, 0.083, 0.09, 0.092, 0.087, 0.074, 0.056, 0.039, 0.027, 0.019,
        ],
    );
    g.jaw = Jaw {
        long: 0.045,
        line: -0.25,
        lips: 0.009,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.105,
        high: 0.325,
        half: 0.014,
        iris: ink(60, 50, 46),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.27,
        [1.0, 0.86, 0.62, 0.46, 0.62, 0.86, 1.0],
        0.66,
        (ink(238, 226, 216), ink(244, 238, 232)),
    );
    g.fins[0] = Some(fin(
        0.36,
        0.68,
        0.125,
        [1.0, 0.8, 0.62, 0.52, 0.44],
        [0.35, 0.8],
        (ink(238, 226, 216), ink(244, 238, 232)),
    ));
    g.fins[3] = Some(fin(
        0.745,
        0.8,
        0.11,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.4, 1.05],
        (ink(238, 226, 216), ink(244, 238, 232)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.1,
        veil: 0.25,
        ..fin(
            0.24,
            0.285,
            0.165,
            [0.8, 1.0, 0.96, 0.8, 0.6],
            [0.5, 1.25],
            (ink(238, 226, 216), ink(244, 238, 232)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.43,
            0.475,
            0.125,
            [0.8, 1.0, 0.96, 0.8, 0.6],
            [0.5, 1.15],
            (ink(238, 226, 216), ink(244, 238, 232)),
        )
    });
    g.coat = Coat {
        down: 0.3,
        up: -0.5,
        masked: 0.75,
        scales: 0.03,
        spots: ink(222, 72, 26),
        spot: 0.062,
        strewn: 24.0,
        reach: 0.05,
        gloss: 0.7,
        ..coat(
            ink(242, 236, 228),
            ink(244, 238, 230),
            ink(246, 240, 234),
            ink(236, 122, 60),
        )
    };
    g.rare = Rare {
        barbel: 0.028,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.9,
        loose: 0.16,
        shoals: 6.0,
        close: 1.7,
        lines: 0.4,
        day: [0.0, 10.0],
        night: [0.0, 10.0],
        floor: 0.2,
        hunts: 0.05,
        shy: 0.3,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// Its teeth fit into each other like the blades of shears. Mostly it is
/// afraid.
pub(super) fn piranha() -> Genes {
    let mut g = body(
        0.24,
        [
            0.05, 0.1, 0.144, 0.18, 0.206, 0.214, 0.202, 0.172, 0.128, 0.084, 0.054, 0.044,
        ],
        [
            0.066, 0.112, 0.15, 0.18, 0.2, 0.204, 0.192, 0.162, 0.118, 0.076, 0.049, 0.04,
        ],
        [
            0.044, 0.062, 0.074, 0.082, 0.085, 0.082, 0.075, 0.062, 0.046, 0.031, 0.021, 0.015,
        ],
    );
    g.jaw = Jaw {
        long: 0.098,
        line: 0.1,
        teeth: 0.019,
        many: 11.0,
        front: 0.25,
        lips: 0.005,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.1,
        high: 0.32,
        half: 0.023,
        iris: ink(206, 60, 40),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.24,
        [1.0, 0.86, 0.62, 0.46, 0.62, 0.86, 1.0],
        0.72,
        (ink(60, 58, 62), ink(96, 92, 96)),
    );
    g.fins[0] = Some(fin(
        0.44,
        0.61,
        0.12,
        [0.8, 1.0, 0.8, 0.55, 0.35],
        [0.4, 1.0],
        (ink(60, 58, 62), ink(96, 92, 96)),
    ));
    g.fins[1] = Some(fin(
        0.78,
        0.81,
        0.04,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.6, 1.1],
        (ink(60, 58, 62), ink(96, 92, 96)),
    ));
    g.fins[3] = Some(fin(
        0.64,
        0.85,
        0.115,
        [1.0, 0.72, 0.52, 0.42, 0.34],
        [0.45, 0.95],
        (ink(190, 70, 40), ink(80, 70, 72)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.12,
        ..fin(
            0.29,
            0.33,
            0.13,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.6, 1.3],
            (ink(206, 96, 50), ink(150, 110, 90)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.46,
            0.49,
            0.08,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.5, 1.1],
            (ink(210, 80, 40), ink(180, 90, 60)),
        )
    });
    g.coat = Coat {
        down: 0.3,
        up: -0.3,
        masked: 0.35,
        scales: 0.013,
        spots: ink(214, 220, 206),
        spot: 0.0055,
        strewn: 60.0,
        reach: -0.1,
        gloss: 1.0,
        ..coat(
            ink(86, 92, 84),
            ink(146, 148, 122),
            ink(232, 96, 36),
            ink(110, 108, 92),
        )
    };
    g.way = Way {
        waves: 0.8,
        loose: 0.08,
        shoals: 12.0,
        close: 1.2,
        lines: 0.5,
        balls: 0.4,
        day: [0.0, 15.0],
        night: [0.0, 15.0],
        hunts: 0.95,
        shy: 0.45,
        hours: Hours::Crepuscular,
        ..super::EASY
    };
    g
}
